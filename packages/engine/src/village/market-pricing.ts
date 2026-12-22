/** Homogeneous unit auctions. Each method consumes the same recorded priorities. */
import { itemAt } from "../domain/lookup.ts";
import { div } from "../domain/math.ts";
import { drawAddress, drawVillage } from "./draws.ts";
import {
  MAX_PRICE,
  type Book,
  type Desk,
  type MarketAuthorization,
  type MarketMethod,
  type Proposal,
} from "./market-profile.ts";

type Compare = (a: Proposal, b: Proposal) => number;

function shuffle(desk: Desk, group: Proposal[]): boolean {
  const { place, at, round, drawKey } = desk.book;
  for (let i = group.length - 1; i > 0; i--) {
    const address = drawAddress({
      domain: "TIE_BREAK",
      purpose: 63,
      entity: place,
      instant: at,
      cause: round,
      position: desk.draws.length,
    });
    const draw = drawVillage(drawKey, address, { kind: "UNIFORM", bound: i + 1 });
    if (!draw.ok) return false;
    const { outcome, receipt } = draw.value;
    desk.draws.push(receipt);
    const previous = itemAt(group, i);
    group[i] = itemAt(group, outcome);
    group[outcome] = previous;
  }
  return true;
}

// Only exact ties need a permutation. Traverse them by their smallest order id.
function tiedGroups(participants: readonly Proposal[]): Proposal[][] {
  const groups = new Map<string, Proposal[]>();
  for (const row of participants) {
    const key = [row.side, row.limit, row.submittedAt].join("/");
    const group = groups.get(key) ?? [];
    group.push(row);
    groups.set(key, group);
  }
  const ties = [...groups.values()].filter((group) => group.length > 1);
  for (const group of ties) group.sort((a, b) => a.id - b.id);
  return ties.sort((a, b) => itemAt(a, 0).id - itemAt(b, 0).id);
}

function priorities(desk: Desk, participants: readonly Proposal[]): Compare | null {
  const ranks = new Map<number, number>();
  for (const group of tiedGroups(participants)) {
    if (!shuffle(desk, group)) return null;
    for (const [place, row] of group.entries()) ranks.set(row.id, place);
  }
  return (a, b) => a.submittedAt - b.submittedAt || (ranks.get(a.id) ?? 0) - (ranks.get(b.id) ?? 0);
}

function ordered(rows: Proposal[], direction: 1 | -1, tie: Compare, method: MarketMethod) {
  if (method === "SORT") return rows.sort((a, b) => direction * (a.limit - b.limit) || tie(a, b));
  const prices: Proposal[][] = Array.from({ length: MAX_PRICE }, () => []);
  for (const row of rows) itemAt(prices, row.limit - 1).push(row);
  if (direction < 0) prices.reverse();
  return prices.flatMap((group) => group.sort(tie));
}

function crossing(book: Book, bid: number, ask: number): boolean {
  if (book.pricing === "POSTED") return ask <= book.advertised && book.advertised <= bid;
  return ask <= bid;
}

function unitPrice(book: Book, bid: number, ask: number): number {
  if (book.pricing === "POSTED") return book.advertised;
  const ceil = book.pricing === "ALTERNATE" && book.round % 2 === 0;
  return ask + div(bid - ask + (ceil ? 1 : 0), 2);
}

/** The marginal pair sets the price. An empty authorization list carries no quotation. */
export function authorize(desk: Desk, method: MarketMethod): MarketAuthorization[] | null {
  const { book, held } = desk;
  const participants = book.orders.filter((order) => held.has(order.id));
  const tie = priorities(desk, participants);
  if (!tie) return null;
  const bids = ordered(
    participants.filter((row) => row.side === "BUY"),
    -1,
    tie,
    method,
  );
  const asks = ordered(
    participants.filter((row) => row.side === "SELL"),
    1,
    tie,
    method,
  );
  const pairs = [];
  let price = 0;
  for (let i = 0; i < Math.min(bids.length, asks.length); i++) {
    const buyer = itemAt(bids, i);
    const seller = itemAt(asks, i);
    if (seller.side !== "SELL" || !crossing(book, buyer.limit, seller.limit)) break;
    price = unitPrice(book, buyer.limit, seller.limit);
    pairs.push({ buyer: buyer.id, seller: seller.id, lot: seller.lot });
  }
  return pairs.map((pair) => ({ ...pair, price }));
}
