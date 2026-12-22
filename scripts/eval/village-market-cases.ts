/** Four R10 input books, with independent opening cash and physical grain. */
import { readFileSync } from "node:fs";

import {
  createVillageHousing,
  createVillageLedger,
  economyAt,
  parseVillageLedgerFoundation,
  type VillageMarketRequest,
} from "@ai-fantasy/engine";
import { z } from "zod";

import { instant, loadFoundation, loadOpening, unwrap } from "./village-housing-support.ts";

const price = z.int().positive().max(14);
const book = z.strictObject({
  asks: z.array(price).max(3),
  bids: z.tuple([price, price, price]),
  price: price.nullable(),
  pairs: z.array(z.tuple([z.int(), z.int()])),
});
const data = z.strictObject({ formatVersion: z.literal(1), cases: z.array(book).length(4) });
const file = new URL("../../eval/village/economy/market.json", import.meta.url);

export const cases = data.parse(JSON.parse(readFileSync(file, "utf8"))).cases;
export type MarketCase = z.output<typeof book>;
export type Order = VillageMarketRequest["orders"][number];

const sellers = [0, 1, 2];
const buyers = [3, 4, 5];

export const marketDay = {
  formatVersion: 1,
  round: 1,
  pricing: "AUCTION",
  advertised: 10,
  currency: 0,
  grain: 1,
  place: 4,
  lotKg: 1,
  opensAt: 28800,
  at: 36000,
  drawKey: { low: 101, high: 202 },
} as const;

function marketAccounts() {
  return unwrap(
    parseVillageLedgerFoundation({
      formatVersion: 1,
      accounts: [...sellers, ...buyers].map((resident) => ({
        account: resident,
        holder: { kind: "RESIDENT", resident },
      })),
      resources: [
        { resource: 0, kind: "CURRENCY" },
        { resource: 1, kind: "GOODS" },
      ],
      balances: [
        ...sellers.map((account) => ({ account, resource: 1, amount: 1 })),
        ...buyers.map((account) => ({ account, resource: 0, amount: 20 })),
      ],
    }),
  );
}

export function openMarketDay() {
  const foundation = loadFoundation();
  const housing = unwrap(createVillageHousing(foundation, loadOpening()));
  const ledger = unwrap(createVillageLedger(foundation, marketAccounts()));
  const inventory = {
    formatVersion: 1,
    catalog: [{ resource: 1, unit: "KILOGRAM" }],
    lots: sellers.map((id) => ({
      id,
      author: id,
      place: 4,
      account: id,
      resource: 1,
      amount: 1,
      quality: 10000,
      condition: 10000,
      until: null,
    })),
    tools: [],
    buildings: [],
    events: [],
  };
  const stock = unwrap(economyAt({ foundation, housing, ledger }, inventory, instant(0)));
  return { foundation, stock };
}

// In R10 the participant key already denotes priority. One second per rank encodes it.
function proposal(id: number, limit: number) {
  return {
    id,
    account: id,
    agent: id,
    limit,
    submittedAt: marketDay.opensAt + id,
    until: marketDay.at + 1,
    expected: 7,
  };
}

export function offers(entry: MarketCase): Order[] {
  const asks = entry.asks.map(
    (limit, id) => ({ ...proposal(id, limit), side: "SELL", lot: id }) as const,
  );
  const bids = entry.bids.map((limit, i) => ({ ...proposal(3 + i, limit), side: "BUY" }) as const);
  return [...asks, ...bids];
}
