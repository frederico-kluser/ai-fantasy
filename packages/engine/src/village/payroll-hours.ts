/** Bind contracted stays to private functional limits and exact service seconds. */
import { URGENT } from "../domain/constants.ts";
import { div } from "../domain/math.ts";
import type { Instant } from "./calendar.ts";
import { currentHealth, scheduledInterval } from "./health-read.ts";
import type { VillageHealth } from "./health-types.ts";
import { nextNeedsWake, stepNeeds } from "./needs-clock.ts";
import {
  NEED_IDS,
  type ActiveNeedsInterval,
  type NeedsWake,
  type VillageNeedsState,
} from "./needs-types.ts";
import type { Assignment } from "./payroll-schema.ts";
import type { EmploymentContract, PayrollActivity, PayrollDraft } from "./payroll-types.ts";
import type { WorkOrder } from "./production-schema.ts";
import { sortVisits } from "./visits-common.ts";
import { planStay } from "./visits-plan.ts";
import type { AgendaStay, VillageVisits } from "./visits-types.ts";

interface Opening {
  readonly row: Assignment;
  readonly contract: EmploymentContract;
  readonly order: WorkOrder;
  readonly stay: AgendaStay;
  readonly member: VillageNeedsState;
}

interface Cut {
  readonly at: Instant;
  readonly reason: PayrollActivity["reason"];
  readonly reservedUntil?: Instant;
}

function booking(draft: PayrollDraft, visits: VillageVisits, row: Assignment, order: WorkOrder) {
  const contract = draft.contracts.get(row.contract);
  if (!contract || row.from < contract.at || row.until > draft.payday) return null;
  const member = draft.members.get(contract.worker);
  const unit = draft.units.get(contract.unit);
  if (!member || !unit || row.from < member.life.instant) return null;
  const scheduled = planStay(member.foundation, visits, {
    eventId: row.work,
    resident: contract.worker,
    activity: "WORK",
    place: unit.place,
    from: row.from,
    until: row.until,
  });
  if (!scheduled.ok) return null;
  const { stay, visits: next } = scheduled.value;
  return { next, opening: { row, contract, order, stay, member } };
}

function contractCut({ row, contract, order }: Opening): Cut {
  const end = contract.exit?.at ?? row.until;
  if (end <= row.from) return { at: row.from, reason: "TERMINATED" };
  if (!row.present) return { at: row.from, reason: "ABSENT" };
  const stop = order.stop?.at ?? row.until;
  if (end <= stop && end < row.until) return { at: end, reason: "TERMINATED" };
  return { at: stop, reason: stop < row.until ? "INTERRUPTED" : "COMPLETED" };
}

function unavailable(member: VillageNeedsState, health: VillageHealth): Cut | null {
  const { at } = health;
  const care = health.appointments.some(
    (row) => row.refusal === null && row.from <= at && at < row.until,
  );
  if (care) return { at, reason: "CARE" };
  if (!health.limits.canWork) return { at, reason: "UNAVAILABLE" };
  if (NEED_IDS.some((need) => member.levels[need] >= URGENT)) return { at, reason: "URGENT" };
  return null;
}

function workInterval(stay: AgendaStay, until: Instant): ActiveNeedsInterval {
  return {
    activity: "WORK",
    eventId: stay.eventId,
    from: stay.from,
    until,
    stay: { ...stay, until },
    consumption: null,
    alarm: null,
    wage: null,
  };
}

function functionalCut(restriction: NeedsWake["restriction"]): Cut["reason"] {
  return restriction === "HEALTH" ? "UNAVAILABLE" : (restriction ?? "URGENT");
}

// WAIT and WORK have the same passive rates. Evaluate each start from the opening
// without forecasting a paycheck or publishing the cause of a health restriction.
function service(draft: PayrollDraft, opening: Opening, visits: VillageVisits): Cut | null {
  const cut = contractCut(opening);
  const { stay, member } = opening;
  if (cut.at === stay.from) return cut;
  const advanced = stepNeeds({ ...member, visits }, stay.from);
  if (!advanced.ok) return null;
  const status = currentHealth(advanced.value, draft.health);
  if (!status.ok) return null;
  const absent = unavailable(advanced.value, status.value);
  if (absent) return absent;
  const active = scheduledInterval(status.value, draft.health, workInterval(stay, cut.at));
  const wake = nextNeedsWake({ ...advanced.value, active });
  if (!wake) return null;
  if (wake.at === cut.at) return cut;
  const reservedUntil = active.stay?.until ?? stay.until;
  const reason = functionalCut(wake.restriction);
  return { at: wake.at, reason, reservedUntil };
}

function record(draft: PayrollDraft, opening: Opening, cut: Cut) {
  const { row, contract, order, stay } = opening;
  const { worker, unit, employer: account } = contract;
  const seconds = cut.at - row.from;
  draft.activity.push({
    ...row,
    worker,
    unit,
    seconds,
    minutes: div(seconds, 60),
    workedUntil: cut.at,
    reason: cut.reason,
  });
  if (seconds === 0) return;
  // A loss declared for a later interruption is not spent at an earlier cutoff.
  const effective =
    order.stop && order.stop.at > cut.at ? { ...order, stop: { at: cut.at, loss: 0 } } : order;
  draft.shifts.push({
    order: effective,
    from: row.from,
    until: cut.at,
    worker,
    place: stay.place,
    account,
  });
}

function matches(row: Assignment, order: WorkOrder) {
  const { stop } = order;
  if (!stop) return true;
  return stop.at > row.from && stop.at <= row.until && stop.loss <= order.requested;
}

interface Occupation {
  readonly stay: AgendaStay;
  readonly cut: Cut;
}

// A later booking sees the occupied interval. Do not disclose a future health
// interruption as available time before the interruption has actually occurred.
function visible(prior: VillageVisits, busy: Occupation[], now: Instant) {
  const stays = busy.map(({ stay, cut }) => {
    const until = cut.at <= now ? cut.at : (cut.reservedUntil ?? stay.until);
    return { ...stay, until };
  });
  return sortVisits({ ...prior, stays: [...prior.stays, ...stays] });
}

/** Every shift consumes a distinct agenda key, even when attendance fails. */
export function planService(draft: PayrollDraft, prior: VillageVisits): boolean {
  const { workshop, shifts } = draft.plan;
  const orders = new Map(workshop.orders.map((order) => [order.work, order]));
  if (orders.size !== workshop.orders.length || orders.size !== shifts.length) return false;
  let visits = prior;
  const busy: Occupation[] = [];
  for (const row of shifts.sort((a, b) => a.from - b.from || a.work - b.work)) {
    const order = orders.get(row.work);
    if (!order || !matches(row, order)) return false;
    const assigned = booking(draft, visits, row, order);
    if (!assigned) return false;
    const cut = service(draft, assigned.opening, visible(prior, busy, row.from));
    if (!cut) return false;
    record(draft, assigned.opening, cut);
    if (cut.at > row.from) busy.push({ stay: assigned.opening.stay, cut });
    visits = assigned.next;
  }
  return true;
}
