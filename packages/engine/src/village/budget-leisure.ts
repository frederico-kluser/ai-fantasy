/** Check the originating PSI-07 draft, then combine only the authorized stays. */
import { canonicalize } from "../session/canonical.ts";
import type { Candidate, Plan, VillageBudgetContext } from "./budget-schema.ts";
import { runLedgerOrders } from "./ledger-orders.ts";
import type { TransferOrder, VillageLedger } from "./ledger-types.ts";
import type { LeisureOption, VillageLeisure } from "./leisure-schema.ts";
import { leisureCovers } from "./routine-day.ts";
import { planMeeting, planStay } from "./visits-plan.ts";
import type { VillageVisits } from "./visits-types.ts";

function sameBook(ledger: VillageLedger, trial: VillageLeisure, chosen: LeisureOption) {
  const { day } = trial;
  const decision = day.journal[0]?.chosen;
  if (decision?.eventId !== chosen.eventId || day.pending.length > 0) return false;
  const order = decision.order;
  if (!order) return chosen.price === 0 && canonicalize(day.ledger) === canonicalize(ledger);
  return matchesDebit(ledger, trial, chosen, order);
}

function matchesDebit(
  ledger: VillageLedger,
  trial: VillageLeisure,
  chosen: LeisureOption,
  order: TransferOrder,
) {
  const { day, until } = trial;
  if (
    order.amount !== chosen.price ||
    order.from !== day.account ||
    order.resource !== day.currency
  )
    return false;
  const batch = runLedgerOrders(ledger, { instant: until, orders: [order] });
  if (!batch.ok || batch.value.issued[0]?.status !== "APPLIED") return false;
  return canonicalize(batch.value.ledger) === canonicalize(day.ledger);
}

function addVisit(
  ctx: VillageBudgetContext,
  visits: VillageVisits,
  trial: VillageLeisure,
): VillageVisits | null {
  const { from, until, chosen, day } = trial;
  if (!chosen) return null;
  const { eventId, place, pursuit } = chosen;
  const resident = day.resident;
  const stay = planStay(ctx.foundation, visits, {
    eventId,
    place,
    resident,
    from,
    until,
    activity: "LEISURE",
  });
  if (!stay.ok) return null;
  if (pursuit.kind !== "VISIT") return stay.value.visits;
  const next = stay.value.visits;
  if (!pursuit.accepted || !leisureCovers(next, pursuit.resident, { from, until, place }))
    return null;
  const meeting = planMeeting(ctx.foundation, next, {
    eventId: pursuit.meeting,
    place,
    from,
    until,
    attention: [resident, pursuit.resident],
  });
  return meeting.ok ? meeting.value.visits : null;
}

/** A stale personal draft cannot authorize a payment or a calendar insertion. */
export function leisureOption(
  ctx: VillageBudgetContext,
  plan: Plan,
  trial: VillageLeisure,
): Candidate | null {
  const { day, from, chosen } = trial;
  if (!ctx.visits || !chosen || from !== plan.at) return null;
  if (day.account !== plan.account || day.currency !== plan.currency) return null;
  if (!sameBook(ctx.ledger, trial, chosen)) return null;
  const visits = addVisit(ctx, ctx.visits, trial);
  if (!visits || canonicalize(day.visits) !== canonicalize(visits)) return null;
  return activity(trial, chosen);
}

function activity(trial: VillageLeisure, chosen: LeisureOption): Candidate {
  const { day } = trial;
  const order = day.journal[0]?.chosen.order;
  return {
    kind: "LEISURE",
    eventId: chosen.eventId,
    proposer: day.resident,
    price: chosen.price,
    operationId: order?.operationId ?? null,
    vendor: order?.to ?? null,
    resource: null,
    quantity: 0,
    portions: [],
    leisure: trial,
  };
}

/** Even two valid personal outings may compete for the same place or attention. */
export function jointVisits(ctx: VillageBudgetContext, activities: readonly VillageLeisure[]) {
  let visits = ctx.visits ?? null;
  for (const activity of activities) {
    if (!visits) return null;
    visits = addVisit(ctx, visits, activity);
  }
  return visits;
}
