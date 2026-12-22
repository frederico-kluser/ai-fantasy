/** Real currency moves through LAR-04. An accepted meal debits vendor stock through ECO-05. */
import { div } from "../domain/math.ts";
import { itemAt } from "../domain/lookup.ts";
import { err, ok } from "../domain/result.ts";
import { runVillageBudget } from "./budget.ts";
import type { Instant } from "./calendar.ts";
import type { VillageFactId } from "./ids.ts";
import { runLedgerOrders, type VillageLedger } from "./ledger.ts";
import type { VillagePopulation } from "./population.ts";
import type { AccountId, OperationId, ResourceId } from "./transaction-types.ts";
import type { Attempt, Clock, Purchase, Settlement, YearDensity } from "./year-types.ts";

export function fund(world: VillagePopulation, density: YearDensity): Attempt<VillageLedger> {
  const length = density === "CRISIS" ? 5 : 1;
  const orders = Array.from({ length }, (_, i) => ({
    kind: "LOAN" as const,
    operationId: (100 + i) as OperationId,
    creditor: (i + 5) as AccountId,
    debtor: i as AccountId,
    resource: 0 as ResourceId,
    amount: 4,
    fact: (10000 + i) as VillageFactId,
    dueDate: { year: 1, month: 4, day: 30 },
  }));
  const result = runLedgerOrders(world.ledger, { instant: 0 as Instant, orders });
  return result.ok
    ? ok(result.value.ledger)
    : err({ code: "INVALID_BOOKS", detail: result.error.code });
}

function repay(clock: Clock): Attempt<VillageLedger> {
  const { ledger } = clock.state;
  if (clock.overdue === 0) return ok(ledger);
  const orders = ledger.obligations.map(({ id, outstanding }, i) => ({
    kind: "PAYMENT" as const,
    operationId: (200 + i) as OperationId,
    obligation: id,
    amount: outstanding,
  }));
  const result = runLedgerOrders(ledger, { instant: clock.at, orders });
  return result.ok
    ? ok(result.value.ledger)
    : err({ code: "INVALID_BOOKS", detail: result.error.code });
}

function queueSize(clock: Clock) {
  if (clock.state.density === "QUIET") return 0;
  if (clock.fair) return 6;
  return clock.state.day % 3 === 2 ? 1 : 0;
}

function proposal(world: VillagePopulation, clock: Clock, index: number) {
  const { day, people } = clock.state;
  const size = world.foundation.households.length;
  const household = (div(day, 3) + index) % size;
  const vendor = (household + 1) % size;
  const candidates = people.filter((p) => itemAt(world.people, p.resident).household === household);
  const adults = candidates.filter((p) => itemAt(world.people, p.resident).occupation !== "CHILD");
  if (adults.length === 0) return null;
  const buyer = itemAt(adults, 0).resident;
  const resident = itemAt(candidates, day % candidates.length).resident;
  const price = 1 + Number(clock.fair);
  const eventId = 200000 + day * 100 + index * 10;
  const portions = [{ resident, units: 1, importance: 10, halfSat: 1 }];
  const offer = {
    kind: "MEAL",
    price,
    eventId,
    operationId: eventId,
    vendor,
    portions,
    proposer: buyer,
  };
  return {
    formatVersion: 1,
    household,
    account: household,
    from: clock.at,
    at: clock.at,
    currency: 0,
    food: 4,
    housing: null,
    payments: [],
    authorizations: [{ resident: buyer, limit: 2 }],
    offers: [offer],
  };
}

export function settle(world: VillagePopulation, clock: Clock): Attempt<Settlement> {
  const paid = repay(clock);
  if (!paid.ok) return paid;
  let ledger = paid.value;
  const purchases: Purchase[] = [];
  for (let i = 0; i < queueSize(clock); i++) {
    const plan = proposal(world, clock, i);
    if (!plan) continue;
    const result = runVillageBudget({ foundation: world.foundation, ledger }, plan);
    if (!result.ok) return err({ code: "INVALID_BOOKS", detail: result.error.code });
    const { score, cash } = result.value;
    const { eventId, vendor, proposer: buyer } = itemAt(plan.offers, 0);
    purchases.push({
      eventId,
      household: plan.household,
      vendor,
      buyer,
      cost: cash.consumption,
      score,
    });
    ledger = result.value.ledger;
  }
  return ok({ ledger, purchases, payments: clock.overdue });
}
