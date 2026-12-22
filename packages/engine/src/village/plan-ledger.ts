/** Real reservations and payments for one accepted personal plan. */
import type { Instant } from "./calendar.ts";
import {
  freeBalanceOf,
  runLedgerOrders,
  type LedgerOrder,
  type LedgerReservation,
  type VillageLedger,
} from "./ledger.ts";
import type { VillagePlanState } from "./plan-schema.ts";
import type { AccountId, OperationId, ResourceId } from "./transaction-types.ts";

type Route = VillagePlanState["route"];
type Step = Route["steps"][number];

interface Item {
  account: AccountId;
  resource: ResourceId;
  quantity: number;
}

function owns(ledger: VillageLedger, route: Route) {
  const row = ledger.accounts.find((a) => a.account === route.account);
  if (row?.holder.kind !== "RESIDENT" || row.holder.resident !== route.resident) return null;
  return row.account;
}

function stock(ledger: VillageLedger, route: Route, paid = 0) {
  const account = owns(ledger, route);
  const currency = ledger.resources.find((r) => r.resource === route.currency);
  if (account === null || currency?.kind !== "CURRENCY") return null;
  const price = route.steps.reduce((sum, step) => sum + step.price, 0) - paid;
  if (price < 0) return null;
  const items: Item[] = [];
  if (price) items.push({ account, resource: currency.resource, quantity: price });
  const tools = route.steps.flatMap((step) => (step.tool === null ? [] : [step.tool]));
  for (const tool of [...new Set(tools)].sort((a, b) => a - b)) {
    const good = ledger.resources.find((r) => r.resource === tool);
    if (good?.kind !== "GOODS") return null;
    items.push({ account, resource: good.resource, quantity: 1 });
  }
  return items;
}

// A uint32-checked base leaves room for up to four releases and a transfer.
function operation(base: number, index: number) {
  return (base + index) as OperationId;
}

function issue(ledger: VillageLedger, at: number, orders: LedgerOrder[]) {
  // Both the authorization instant and the attempt instant crossed the uint32 schema.
  const batch = runLedgerOrders(ledger, { instant: at as Instant, orders });
  if (!batch.ok || batch.value.replayed.length) return null;
  if (batch.value.issued.some((row) => row.status !== "APPLIED")) return null;
  return batch.value.ledger;
}

export function reserve(ledger: VillageLedger, route: Route, base: number) {
  const items = stock(ledger, route);
  if (!items) return null;
  const orders = items.map((item, i) => ({
    ...item,
    kind: "RESERVE" as const,
    operationId: operation(base, i),
  }));
  if (items.some((item) => freeBalanceOf(ledger, item.account, item.resource) < item.quantity))
    return "RESOURCE";
  const next = issue(ledger, route.at, orders);
  if (!next) return null;
  const holds = next.reservations.filter((row) => row.id >= ledger.nextReservation);
  return { ledger: next, holds };
}

// Compare the coordinator's retained record with the entire obligation before
// consulting current stock. A damaged record is different from a real loss.
function consistent(ledger: VillageLedger, state: VillagePlanState) {
  const expected = stock(ledger, state.route, state.paid);
  const { holds } = state;
  if (!expected || expected.length !== holds.length) return false;
  return expected.every((item) =>
    holds.some(
      (hold) =>
        hold.account === item.account &&
        hold.resource === item.resource &&
        hold.quantity === item.quantity,
    ),
  );
}

/** An externally released quantity is lost. A different account's hold can never be released. */
export function inspect(ledger: VillageLedger, state: VillagePlanState) {
  if (!consistent(ledger, state)) return null;
  const holds: LedgerReservation[] = [];
  let missing = false;
  for (const hold of state.holds) {
    const actual = ledger.reservations.find((row) => row.id === hold.id);
    if (!actual) {
      missing = true;
      continue;
    }
    if (
      actual.account !== state.route.account ||
      actual.resource !== hold.resource ||
      actual.operationId !== hold.operationId ||
      actual.quantity > hold.quantity
    )
      return null;
    if (actual.quantity !== hold.quantity) missing = true;
    holds.push(actual);
  }
  return { holds, missing };
}

interface Settlement {
  at: number;
  operation: number;
  holds: readonly LedgerReservation[];
  end: boolean;
}
function releases(route: Route, settlement: Settlement, price: number) {
  const { operation: base, holds, end } = settlement;
  const orders: LedgerOrder[] = [];
  for (const hold of holds) {
    const due = hold.resource === route.currency ? price : 0;
    const quantity = end ? hold.quantity : due;
    if (quantity > 0)
      orders.push({
        kind: "RELEASE",
        operationId: operation(base, orders.length),
        reservation: hold.id,
        quantity,
      });
  }
  return orders;
}

function charge(
  ledger: VillageLedger,
  route: Route,
  holds: Settlement["holds"],
  step: Step,
  id: OperationId,
): LedgerOrder | null {
  const coin = holds.find((row) => row.resource === route.currency);
  const target = ledger.accounts.find((row) => row.account === step.payee);
  if (!coin || !target || coin.quantity < step.price) return null;
  return {
    kind: "TRANSFER",
    operationId: id,
    from: coin.account,
    to: target.account,
    resource: coin.resource,
    amount: step.price,
  };
}

/** All ledger effects publish together. Refused or repeated orders invalidate the draft. */
export function settle(
  ledger: VillageLedger,
  route: Route,
  settlement: Settlement,
  step: Step | null,
) {
  const { at, holds, operation: base } = settlement;
  const orders = releases(route, settlement, step?.price ?? 0);
  if (step?.price) {
    const order = charge(ledger, route, holds, step, operation(base, orders.length));
    if (!order) return null;
    orders.push(order);
  }
  const next = issue(ledger, at, orders);
  if (!next) return null;
  const own = new Set(holds.map((row) => row.id));
  const remaining = next.reservations.filter((row) => own.has(row.id));
  const payment = orders.find((row) => row.kind === "TRANSFER")?.operationId ?? null;
  return { ledger: next, remaining, payment };
}
