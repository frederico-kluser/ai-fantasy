/** Validate the workshop roster and bind the offers to their two ledger accounts. */
import { itemAt } from "../domain/lookup.ts";
import { div } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { SECONDS_PER_DAY, type Instant } from "./calendar.ts";
import { occupiedFacts } from "./economy-opening.ts";
import { knowsPlaceOffer } from "./foundation-query.ts";
import { readHealth } from "./health-schema.ts";
import type { ResidentId, VillageFactId } from "./ids.ts";
import { isLedgerInt } from "./ledger-shared.ts";
import { createVillageNeeds } from "./needs-open.ts";
import type { VillageNeedsState } from "./needs-types.ts";
import { payrollSchema, type JobOffer, type PayrollPlan, type Unit } from "./payroll-schema.ts";
import type {
  EmploymentContract,
  PayrollContext,
  PayrollDraft,
  PayrollError,
} from "./payroll-types.ts";
import { openWorkshop } from "./production-plan.ts";
import type { AccountId } from "./transaction-types.ts";

function compareFacts(a: { at: number; fact: number }, b: { at: number; fact: number }) {
  return a.at - b.at || a.fact - b.fact;
}

function distinct(ctx: PayrollContext, plan: PayrollPlan) {
  const prior = occupiedFacts(ctx);
  const { stays, moves, meetings } = ctx.visits;
  const facts = [
    ...[...stays, ...moves, ...meetings].map((row) => row.eventId),
    ...plan.workshop.inventory.events.map((row) => row.fact),
    ...[...plan.offers, ...plan.replies, ...plan.exits, ...plan.health.episodes].map(
      (row) => row.fact,
    ),
    ...plan.health.care.flatMap((row) => [row.fact, row.helperStay, row.dependentStay]),
    ...plan.shifts.map((row) => row.work),
  ];
  return facts.every((id) => !prior.has(id)) && new Set(facts).size === facts.length;
}

function holder(ctx: PayrollContext, account: AccountId) {
  return ctx.ledger.accounts.find((row) => row.account === account)?.holder;
}

function unitsOf(ctx: PayrollContext, plan: PayrollPlan) {
  const units = new Map<number, Unit>();
  const accounts = new Set<AccountId>();
  for (const row of plan.units.sort((a, b) => a.id - b.id)) {
    if (units.has(row.id) || accounts.has(row.account)) return null;
    if (holder(ctx, row.account)?.kind !== "RESIDENT") return null;
    if (ctx.foundation.places.find((place) => place.id === row.place)?.kind !== "WORKSHOP")
      return null;
    units.set(row.id, row);
    accounts.add(row.account);
  }
  return units;
}

function workersOf(ctx: PayrollContext, plan: PayrollPlan) {
  const members = new Map<ResidentId, VillageNeedsState>();
  for (const row of plan.workers.sort((a, b) => a.resident - b.resident)) {
    if (members.has(row.resident) || holder(ctx, row.account)?.kind !== "HOUSEHOLD") return null;
    const result = createVillageNeeds(ctx, row);
    if (!result.ok) return null;
    members.set(row.resident, result.value);
  }
  return members;
}

function isFamily(ctx: PayrollContext, unit: Unit, account: AccountId) {
  const owner = holder(ctx, unit.account);
  const home = holder(ctx, account);
  if (owner?.kind !== "RESIDENT" || home?.kind !== "HOUSEHOLD") return false;
  return ctx.foundation.residences.some(
    (row) => row.resident === owner.resident && row.household === home.household,
  );
}

function validOffer(ctx: PayrollContext, draft: PayrollDraft, offer: JobOffer) {
  const unit = draft.units.get(offer.unit);
  const member = draft.members.get(offer.worker);
  if (!member || !unit || offer.at >= draft.payday) return false;
  if (!knowsPlaceOffer(ctx.foundation, offer.worker, unit.place, "WORK")) return false;
  return offer.kind === "PAID" || isFamily(ctx, unit, member.account);
}

function employment(draft: PayrollDraft, row: PayrollPlan["replies"][number], offer: JobOffer) {
  const { worker, unit, kind, perMinute } = offer;
  const shop = draft.units.get(unit);
  const member = draft.members.get(worker);
  if (!shop || !member) return null;
  const contract: EmploymentContract = {
    id: row.fact,
    at: row.at,
    offer: offer.fact,
    worker,
    unit,
    kind,
    perMinute,
    employer: shop.account,
    household: member.account,
    currency: member.currency,
    exit: null,
  };
  return contract;
}

function contractsOf(draft: PayrollDraft) {
  const { offers, replies, exits } = draft.plan;
  const open = new Map(offers.map((offer) => [offer.fact, offer]));
  for (const reply of replies.sort(compareFacts)) {
    const offer = open.get(reply.offer);
    if (!offer || reply.at < offer.at || reply.at >= draft.payday) return false;
    open.delete(reply.offer);
    if (!reply.accepted) continue;
    const contract = employment(draft, reply, offer);
    if (!contract) return false;
    draft.contracts.set(contract.id, contract);
  }
  return departures(draft, exits);
}

function departures(draft: PayrollDraft, exits: PayrollPlan["exits"]) {
  for (const row of exits.sort(compareFacts)) {
    const contract = draft.contracts.get(row.contract);
    if (!contract || contract.exit || row.at < contract.at || row.at > draft.payday) return false;
    draft.contracts.set(contract.id, { ...contract, exit: row });
  }
  return true;
}

function register(ctx: PayrollContext, draft: PayrollDraft): Result<PayrollDraft, PayrollError> {
  if (!distinct(ctx, draft.plan)) return err({ code: "DUPLICATE_FACT" });
  const offers = draft.plan.offers.sort(compareFacts);
  if (!offers.every((offer) => validOffer(ctx, draft, offer)))
    return err({ code: "INVALID_OFFER" });
  if (!contractsOf(draft)) return err({ code: "INVALID_CONTRACT" });
  return ok(draft);
}

/** A contract is constituted at acceptance. A declined offer never gets a service key. */
export function openPayroll(ctx: PayrollContext, raw: unknown): Result<PayrollDraft, PayrollError> {
  const parsed = payrollSchema.safeParse(raw);
  const start = ctx.life.instant;
  if (!parsed.success || !isLedgerInt(start)) return err({ code: "INVALID_PAYROLL" });
  const plan = parsed.data;
  const payday = (div(start, SECONDS_PER_DAY) + 1) * SECONDS_PER_DAY;
  if (!isLedgerInt(payday)) return err({ code: "INVALID_PAYROLL" });
  const opened = openWorkshop(ctx, plan.workshop, start);
  if (!opened.ok) return opened;
  const units = unitsOf(ctx, plan);
  if (!units) return err({ code: "INVALID_UNIT" });
  const members = workersOf({ ...ctx, ledger: opened.value.ledger }, plan);
  if (!members) return err({ code: "INVALID_WORKER" });
  const health = readHealth(itemAt([...members.values()], 0), plan.health);
  if (!health.ok) return err({ code: "INVALID_HEALTH" });
  return register(ctx, {
    plan,
    shop: opened.value,
    payday: payday as Instant,
    members,
    health: health.value,
    units,
    contracts: new Map<VillageFactId, EmploymentContract>(),
    activity: [],
    shifts: [],
  });
}
