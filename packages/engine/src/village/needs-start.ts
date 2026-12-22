/** Personal activity admission over VID-01, LAR-06 and LAR-02. */
import { err, ok } from "../domain/result.ts";
import { SECONDS_PER_DAY, type Instant } from "./calendar.ts";
import { knowsPlaceOffer } from "./foundation-query.ts";
import type { TransferOrder } from "./ledger-types.ts";
import { lifePositionOf } from "./life-state.ts";
import { alreadyUsed, consume } from "./needs-book.ts";
import { needsWindow } from "./needs-open.ts";
import { needsActivity, type NeedsActivity } from "./needs-schema.ts";
import type { NeedsResult, VillageNeedsError, VillageNeedsState } from "./needs-types.ts";
import { allocateVillageDay } from "./routine-day.ts";
import { planStay } from "./visits-plan.ts";
import { agendaOfResident } from "./visits-query.ts";
import type { AgendaStay } from "./visits-types.ts";

interface Plan {
  readonly stay: AgendaStay | null;
  readonly wage: TransferOrder | null;
  readonly alarm: Instant | null;
}

function admissible(
  state: VillageNeedsState,
  action: NeedsActivity,
  assisted: boolean,
): VillageNeedsError | null {
  if (action.until <= state.life.instant) return { code: "INVALID_INSTANT" };
  const position = lifePositionOf(state.life, state.resident);
  if (position === null) return { code: "INVALID_LIFE" };
  if (!assisted && "operationId" in action && position.care === "FULL")
    return { code: "CARE_REQUIRED" };
  if (action.activity !== "WORK") return null;
  if (position.capabilities.work === 0) return { code: "UNFIT_FOR_WORK" };
  if (alreadyUsed(state, action.payment.operationId)) return { code: "DUPLICATE_OPERATION" };
  return null;
}

function alarmFor(state: VillageNeedsState, action: NeedsActivity): Instant | null {
  if (action.activity !== "REST") return null;
  const next = agendaOfResident(state.visits, state.resident).find(
    (stay) => stay.from >= state.life.instant,
  );
  if (next === undefined) return null;
  const at = next.from - action.lead;
  return at <= action.until ? (at as Instant) : null;
}

type WaterUse = Extract<NeedsActivity, { activity: "WASH" | "DRINK" }>;

function planWater(state: VillageNeedsState, action: WaterUse): NeedsResult<Plan> {
  if (!knowsPlaceOffer(state.foundation, state.resident, action.place, "SHELTER")) {
    return err({ code: "NO_ACCESS" });
  }
  const stay = planStay(state.foundation, state.visits, {
    eventId: action.eventId,
    resident: state.resident,
    place: action.place,
    from: state.life.instant,
    until: action.until,
    activity: "VISIT",
  });
  if (!stay.ok) return stay;
  return ok({ stay: stay.value.stay, wage: null, alarm: null });
}

type Routine = Exclude<NeedsActivity, WaterUse | { activity: "WAIT" }>;

function routineOffer(state: VillageNeedsState, action: Routine, until: Instant) {
  const day = needsWindow(state);
  const midnight = (day.day + 1) * SECONDS_PER_DAY;
  const offer = {
    activity: action.activity,
    eventId: action.eventId,
    place: action.place,
    from: state.life.instant,
    preference: action.preference,
    until: action.activity === "REST" ? Math.min(until, midnight) : until,
    ...(action.activity === "WORK" ? { payment: action.payment } : {}),
  };
  return { ...day, offers: [offer] };
}

/** Preview only. The actual wage waits for the end of the shift. */
function preview(state: VillageNeedsState, action: Routine, until: Instant): NeedsResult<Plan> {
  const result = allocateVillageDay(state, routineOffer(state, action, until));
  if (!result.ok) return result;
  const entry = result.value.journal[0];
  if (entry === undefined) return err({ code: "NO_ACCESS" });
  if (entry.chosen.eventId === null)
    return err({ code: entry.refused[0]?.reason ?? "WAIT_PREFERRED" });
  const stay = result.value.visits.stays.find((row) => row.eventId === action.eventId);
  if (stay === undefined) return err({ code: "INVALID_STAY" });
  if (stay.until === until) return ok({ stay, wage: entry.chosen.order, alarm: null });
  const sleep = planStay(state.foundation, state.visits, { ...stay, until });
  if (!sleep.ok) return sleep;
  return ok({ stay: sleep.value.stay, wage: null, alarm: null });
}

function plan(
  state: VillageNeedsState,
  action: NeedsActivity,
  assisted: boolean,
): NeedsResult<Plan> {
  const failure = admissible(state, action, assisted);
  if (failure !== null) return err(failure);
  if (action.activity === "WAIT") return ok({ stay: null, wage: null, alarm: null });
  if (action.activity === "DRINK" || action.activity === "WASH") return planWater(state, action);
  const alarm = alarmFor(state, action);
  if (alarm !== null && alarm <= state.life.instant) return err({ code: "AGENDA_CONFLICT" });
  const selected = preview(state, action, alarm ?? action.until);
  if (!selected.ok) return selected;
  return ok({ ...selected.value, alarm });
}

/** Admit exactly one activity and spend household goods only after all access checks. */
export function startVillageActivity(
  state: VillageNeedsState,
  request: unknown,
): NeedsResult<VillageNeedsState> {
  if (state.active !== null) return err({ code: "BUSY" });
  const parsed = needsActivity.safeParse(request);
  if (!parsed.success) return err({ code: "INVALID_ACTIVITY" });
  return admitActivity(state, parsed.data, false);
}

/** Internal admission after validating the request and any VID-03 care evidence. */
export function admitActivity(
  state: VillageNeedsState,
  action: NeedsActivity,
  assisted: boolean,
): NeedsResult<VillageNeedsState> {
  const prepared = plan(state, action, assisted);
  if (!prepared.ok) return prepared;
  const charged = consume(state, action);
  if (!charged.ok) return charged;
  return ok({
    ...charged.value.state,
    active: {
      ...prepared.value,
      from: state.life.instant,
      until: action.until,
      activity: action.activity,
      eventId: prepared.value.stay?.eventId ?? null,
      consumption: charged.value.consumption,
    },
  });
}
