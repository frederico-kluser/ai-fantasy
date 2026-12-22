/** Compare 2,166 input permutations with the frozen R10 pairs and real LAR-04 postings. */
import { isDeepStrictEqual } from "node:util";

import {
  hashState,
  runVillageMarket,
  type VillageMarket,
  type VillageMarketContext,
} from "@ai-fantasy/engine";

import { unwrap } from "./village-housing-support.ts";
import {
  cases,
  marketDay,
  offers,
  openMarketDay,
  type MarketCase,
  type Order,
} from "./village-market-cases.ts";

function* permutations(orders: readonly Order[]): Generator<Order[]> {
  if (orders.length === 0) {
    yield [];
    return;
  }
  for (const [i, first] of orders.entries()) {
    for (const rest of permutations(orders.toSpliced(i, 1))) yield [first, ...rest];
  }
}

function observed(market: VillageMarket) {
  return {
    price: market.realized,
    pairs: market.trades.map(({ buyer, seller }) => [buyer, seller]),
  };
}

// Synthetic willingness, cost and income are visible to this evaluator only.
const buyers = new Map([
  [3, 12],
  [4, 14],
  [5, 11],
]);
const costs = new Map([
  [0, 5],
  [1, 9],
  [2, 12],
]);
const income = new Map([
  [3, 11],
  [4, 19],
  [5, 14],
]);

function surplus(buyer: number, seller: number): number {
  const benefit = buyers.get(buyer);
  const cost = costs.get(seller);
  if (benefit === undefined || cost === undefined) throw new Error("unknown evaluator participant");
  return benefit - cost;
}

// Enumerate all legal disjoint pairs including leaving each buyer out.
function maximum(bids: Order[], asks: Order[]): number {
  const [bid, ...remaining] = bids;
  if (!bid) return 0;
  let best = maximum(remaining, asks);
  for (const [i, ask] of asks.entries()) {
    if (bid.limit < ask.limit) continue;
    best = Math.max(best, surplus(bid.id, ask.id) + maximum(remaining, asks.toSpliced(i, 1)));
  }
  return best;
}

function efficiency(orders: Order[], market: VillageMarket) {
  const bids = orders.filter((row) => row.side === "BUY");
  const asks = orders.filter((row) => row.side === "SELL");
  const possible = maximum(bids, asks);
  const realized = market.trades.reduce((sum, row) => sum + surplus(row.buyer, row.seller), 0);
  const queue = bids.map((bid) => ({
    buyer: bid.id,
    income: income.get(bid.id) ?? null,
    waited: market.at - bid.submittedAt,
    served: market.trades.some((pair) => pair.buyer === bid.id),
  }));
  return { realized, possible, efficiency: possible === 0 ? null : [realized, possible], queue };
}

function inspect(context: VillageMarketContext, entry: MarketCase) {
  const orders = offers(entry);
  const reference = unwrap(runVillageMarket(context, { ...marketDay, orders }));
  const expected = { price: entry.price, pairs: entry.pairs };
  let count = 0;
  let firstMismatch: number | null = null;
  for (const input of permutations(orders)) {
    const document = { ...marketDay, orders: input };
    const sorted = unwrap(runVillageMarket(context, document, "SORT"));
    const indexed = unwrap(runVillageMarket(context, document, "INDEX"));
    const same =
      isDeepStrictEqual(observed(sorted), expected) &&
      isDeepStrictEqual(sorted, reference) &&
      isDeepStrictEqual(indexed, reference);
    if (!same && firstMismatch === null) firstMismatch = count;
    count++;
  }
  return {
    count,
    firstMismatch,
    ...observed(reference),
    rejected: reference.refused.length,
    final: hashState(reference),
    ...efficiency(orders, reference),
  };
}

/** No external valuation or status enters the clearing call. */
export function observeMarket() {
  const context = openMarketDay();
  const first = cases[0];
  if (!first) throw new Error("Missing first grain market");
  const orders = offers(first);
  const outcomes = cases.map((entry) => inspect(context, entry));
  const index = outcomes.findIndex((entry) => entry.firstMismatch !== null);
  const posted = unwrap(runVillageMarket(context, { ...marketDay, pricing: "POSTED", orders }));
  const rounded = unwrap(
    runVillageMarket(context, { ...marketDay, pricing: "ALTERNATE", round: 2, orders }),
  );
  const empty = unwrap(runVillageMarket(context, { ...marketDay, orders: [] }));
  const prices = outcomes.flatMap((row) => (row.price === null ? [] : [row.price]));
  return {
    initial: hashState(context.stock),
    cases: outcomes,
    divergence: index < 0 ? null : { book: index, permutation: outcomes[index]?.firstMismatch },
    posted: posted.realized,
    roundedUp: rounded.realized,
    empty: empty.realized,
    noQuote: outcomes.length - prices.length,
    spread: prices.length > 0 ? Math.max(...prices) - Math.min(...prices) : null,
  };
}

if (import.meta.main) console.log(JSON.stringify(observeMarket(), null, 2));
