/** Restore the opening and bind requests to unique, chosen LAR-06 work intervals. */
import { itemAt } from "../domain/lookup.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { SECONDS_PER_DAY, type Instant } from "./calendar.ts";
import { economyAt, type EconomyContext, type VillageEconomy } from "./economy.ts";
import { occupiedFacts } from "./economy-opening.ts";
import { placeExists } from "./foundation-shared.ts";
import { productionSchema, type Plan, type WorkshopPlan } from "./production-schema.ts";
import type { ProductionError, ProductionSchedule, Shift, Workshop } from "./production-types.ts";
import { allocateVillageDay } from "./routine-day.ts";
import type { RoutinePending } from "./routine-schema.ts";
import { emptyVillageVisits } from "./visits-plan.ts";
import type { VillageVisits } from "./visits-types.ts";

interface Schedule {
  readonly day: number;
  readonly visits: VillageVisits;
  readonly schedules: readonly ProductionSchedule[];
  readonly pending: readonly RoutinePending[];
}

interface Prepared extends Schedule {
  readonly state: Workshop;
  readonly shifts: Shift[];
}

function validLots(plan: WorkshopPlan) {
  const occupied = new Set(plan.inventory.lots.map((row) => row.id));
  for (const event of plan.inventory.events) {
    if (event.kind === "SPLIT") occupied.add(event.child);
  }
  for (const order of plan.orders) {
    if (occupied.has(order.output)) return false;
    occupied.add(order.output);
    if (order.recipe !== "MILL") continue;
    if (occupied.has(order.output + 1)) return false;
    occupied.add(order.output + 1);
  }
  return true;
}

function validMaterials(ctx: EconomyContext, plan: WorkshopPlan) {
  const { grain, flour, bran, food } = plan.resources;
  const ids = new Set([grain, flour, bran, food]);
  const kg = plan.inventory.catalog.filter((row) => row.unit === "KILOGRAM");
  return (
    ids.size === 4 &&
    kg.filter((row) => ids.has(row.resource)).length === 4 &&
    placeExists(ctx.foundation, plan.source.place) &&
    ctx.ledger.accounts.some((row) => row.account === plan.source.account) &&
    validLots(plan)
  );
}

function uniqueIds(ctx: EconomyContext, plan: Plan) {
  const offers = plan.routines.flatMap((day) => day.offers);
  const used = occupiedFacts(ctx);
  for (const row of plan.inventory.events) used.add(row.fact);
  const payments = new Set(ctx.ledger.receipts.map((row) => row.operationId));
  for (const row of offers) {
    if (!row.payment || used.has(row.eventId) || payments.has(row.payment.operationId))
      return false;
    used.add(row.eventId);
    payments.add(row.payment.operationId);
  }
  return new Set(plan.orders.map((row) => row.work)).size === plan.orders.length;
}

function validShifts(plan: Plan, day: number) {
  if (new Set(plan.routines.map((row) => row.resident)).size !== plan.routines.length) return false;
  const midnight = (day + 1) * SECONDS_PER_DAY;
  return plan.routines.every(
    (row) =>
      row.day === day &&
      row.offers.every(
        (offer) => offer.activity === "WORK" && (offer.payment?.at ?? offer.until) === midnight,
      ),
  );
}

function agenda(ctx: EconomyContext, plan: Plan, day: number): Schedule | null {
  if (!validShifts(plan, day) || !uniqueIds(ctx, plan)) return null;
  const schedules: ProductionSchedule[] = [];
  const pending: RoutinePending[] = [];
  let visits = emptyVillageVisits();
  for (const routine of plan.routines.sort((a, b) => a.resident - b.resident)) {
    const result = allocateVillageDay({ ...ctx, visits }, routine);
    if (!result.ok) return null;
    const row = result.value;
    visits = row.visits;
    schedules.push({ resident: row.resident, journal: row.journal });
    pending.push(...row.pending);
  }
  return { day, visits, schedules, pending };
}

function bind(plan: Plan, schedule: Schedule): Shift[] | null {
  const stays = new Map(schedule.visits.stays.map((row) => [row.eventId, row]));
  const sponsors = new Map(schedule.pending.map((row) => [row.eventId, row.order.from]));
  const shifts: Shift[] = [];
  for (const order of plan.orders) {
    const stay = stays.get(order.work);
    const account = sponsors.get(order.work);
    if (stay?.activity !== "WORK" || account === undefined) return null;
    const { from, resident: worker, place } = stay;
    const until = order.stop?.at ?? stay.until;
    if (until <= from || until > stay.until) return null;
    shifts.push({ order, from, until, worker, place, account });
  }
  return shifts.sort((a, b) => a.from - b.from || a.order.work - b.order.work);
}

function afterOffers(plan: Plan) {
  const offers = plan.routines.flatMap((row) => row.offers);
  return offers.reduce((n, row) => Math.max(n, row.payment?.operationId ?? 0), 0) + 1;
}

function open(plan: WorkshopPlan, view: VillageEconomy, minimum: number): Workshop {
  return {
    plan,
    ledger: view.ledger,
    nextOperation: view.ledger.receipts.reduce(
      (n, row) => Math.max(n, row.operationId + 1),
      minimum,
    ),
    sourceRemaining: plan.source.quantity,
    lots: new Map(view.lots.map((row) => [row.id, row])),
    tools: new Map(view.tools.map((row) => [row.id, row])),
    active: new Map(),
    progress: new Map(),
    journal: [],
    refused: [],
    draws: [],
  };
}

/** Open a checked material journal at the start of an independent replay. */
export function openWorkshop(
  ctx: EconomyContext,
  plan: WorkshopPlan,
  start: Instant,
  minimum = 1,
): Result<Workshop, ProductionError> {
  const opening = economyAt(ctx, plan.inventory, start);
  if (
    !opening.ok ||
    opening.value.events.length !== plan.inventory.events.length ||
    !validMaterials(ctx, plan)
  )
    return err({ code: "INVALID_INVENTORY" });
  return ok(open(plan, opening.value, minimum));
}

/** Reject any delayed inventory mutation before allocating a single work interval. */
export function prepareWorkshop(
  ctx: EconomyContext,
  raw: unknown,
): Result<Prepared, ProductionError> {
  const parsed = productionSchema.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_PLAN" });
  const plan = parsed.data;
  const day = itemAt(plan.routines, 0).day;
  const start = (day * SECONDS_PER_DAY) as Instant;
  const state = openWorkshop(ctx, plan, start, afterOffers(plan));
  if (!state.ok) return state;
  const schedule = agenda({ ...ctx, ledger: state.value.ledger }, plan, day);
  if (!schedule) return err({ code: "INVALID_SHIFT" });
  const shifts = bind(plan, schedule);
  if (!shifts) return err({ code: "INVALID_SHIFT" });
  return ok({ ...schedule, shifts, state: state.value });
}
