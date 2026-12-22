/** Independent mass audit and paired replays of the synthetic workshop (ECO-02). */
import { readFileSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";

import {
  checkVillageLedger,
  createVillageHousing,
  createVillageLedger,
  economyAt,
  freeBalanceOf,
  hashState,
  parseVillageLedgerFoundation,
  runLedgerOrders,
  runVillageProduction,
  type EconomyContext,
  type OperationId,
  type ProductionRecord,
  type VillageProduction,
} from "@ai-fantasy/engine";
import { z } from "zod";

import { instant, loadFoundation, loadOpening, unwrap } from "./village-housing-support.ts";

const file = new URL("../../eval/village/economy/production.json", import.meta.url);
const envelope = z.strictObject({
  opening: z.unknown(),
  plan: z.looseObject({
    source: z.looseObject({ quantity: z.int() }),
    routines: z.array(z.looseObject({ offers: z.array(z.looseObject({ eventId: z.int() })) })),
    orders: z.array(z.looseObject({ work: z.int() })),
  }),
});
type Case = z.output<typeof envelope>["plan"];

function workshop() {
  const { opening, plan } = envelope.parse(JSON.parse(readFileSync(file, "utf8")));
  const foundation = loadFoundation();
  const housing = unwrap(createVillageHousing(foundation, loadOpening()));
  const ledger = unwrap(
    createVillageLedger(foundation, unwrap(parseVillageLedgerFoundation(opening))),
  );
  return { ctx: { foundation, housing, ledger }, plan };
}

function variations(plan: Case) {
  const [harvest, mill] = plan.orders;
  const worker = plan.routines[0];
  const shift = worker?.offers.find((row) => row.eventId === 101);
  if (!harvest || !mill || !worker || !shift) throw new Error("Incomplete workshop fixture");
  const stop = { ...mill, stop: { at: 32_400, loss: 0 } };
  const again = { ...mill, work: 102, resume: 101, output: 14 };
  const second = { ...mill, work: 105, tool: 51, output: 16 };
  const payment = { counterparty: 2, operationId: 105, amount: 1, at: 86_400 };
  const offers = [{ ...shift, eventId: 105, payment }];
  const pair = [worker, { ...worker, account: 1, resident: 4, offers }];
  return {
    chain: plan,
    poorHarvest: { ...plan, source: { ...plan.source, yield: 6 } },
    interrupted: { ...plan, orders: [harvest, stop] },
    resumed: { ...plan, orders: [harvest, stop, again] },
    contest: { ...plan, orders: [harvest, mill, second], routines: pair },
    spill: { ...plan, orders: [harvest, { ...mill, stop: { at: 32_400, loss: 3 } }] },
  };
}

function reversed(plan: Case) {
  const routines = [...plan.routines]
    .reverse()
    .map((row) => ({ ...row, offers: [...row.offers].reverse() }));
  return { ...plan, routines, orders: [...plan.orders].reverse() };
}

function stock(state: VillageProduction, resource: number) {
  return state.lots
    .filter((row) => row.resource === resource)
    .reduce((sum, row) => sum + row.amount, 0);
}

function waste(state: VillageProduction) {
  return state.journal.reduce((sum, row) => sum + row.waste + row.discarded, 0);
}

function closed(row: ProductionRecord) {
  const outputs = row.outputs.reduce((sum, item) => sum + item.amount, 0);
  const debit = row.origins.reduce((sum, item) => sum + item.amount, 0);
  return (
    row.waste >= 0 &&
    row.reserved === row.released + row.consumed + row.discarded &&
    row.consumed === outputs + row.waste &&
    (row.recipe === "HARVEST" || debit === row.consumed + row.discarded)
  );
}

function balances(state: VillageProduction, quantity: number) {
  const physical = state.ledger.resources.filter((row) => row.kind === "GOODS");
  const material = state.lots.reduce((sum, row) => sum + row.amount, 0);
  const owner = state.ledger.accounts.find((row) => row.account === 2);
  if (!owner || state.ledger.reservations.length > 0) return false;
  return (
    state.journal.every(closed) &&
    material + waste(state) + state.sourceRemaining === quantity &&
    physical.every(
      ({ resource }) =>
        freeBalanceOf(state.ledger, owner.account, resource) === stock(state, resource),
    )
  );
}

function observe(ctx: EconomyContext, sample: Case) {
  const normal = unwrap(runVillageProduction(ctx, sample));
  const reverse = unwrap(runVillageProduction(ctx, reversed(sample)));
  const same = isDeepStrictEqual(normal, reverse);
  const balanced = balances(normal, sample.source.quantity);
  return { normal, same, balanced, hash: hashState(normal) };
}

function cases(ctx: EconomyContext, plan: Case) {
  const data = variations(plan);
  const pairs = {
    chain: observe(ctx, data.chain),
    poorHarvest: observe(ctx, data.poorHarvest),
    interrupted: observe(ctx, data.interrupted),
    resumed: observe(ctx, data.resumed),
    contest: observe(ctx, data.contest),
    spill: observe(ctx, data.spill),
  };
  const results = Object.entries(pairs);
  const failed = results.find(([, row]) => !row.same);
  return {
    pairs,
    balanced: results.every(([, row]) => row.balanced),
    hashes: Object.fromEntries(results.map(([key, row]) => [key, row.hash])),
    divergence: failed?.[0] ?? null,
  };
}

function outcome(state: VillageProduction) {
  return {
    grain: stock(state, 1),
    flour: stock(state, 2),
    bran: stock(state, 3),
    food: stock(state, 4),
    waste: waste(state),
  };
}

function summary(pairs: ReturnType<typeof cases>["pairs"]) {
  const contest = pairs.contest.normal;
  const interrupted = pairs.interrupted.normal;
  const resumed = pairs.resumed.normal;
  const grain = interrupted.lots.find((row) => row.resource === 1);
  if (!grain) throw new Error("Missing retained grain");
  return {
    chain: outcome(pairs.chain.normal),
    poorHarvest: outcome(pairs.poorHarvest.normal),
    interrupted: {
      batches: interrupted.journal[1]?.batches,
      progress: interrupted.journal[1]?.progress,
      free: freeBalanceOf(interrupted.ledger, grain.account, grain.resource),
    },
    resumed: { batches: resumed.journal[2]?.batches, flour: stock(resumed, 2) },
    contest: {
      completed: contest.journal.filter((row) => row.recipe === "MILL" && row.batches === 1).length,
      refused: contest.refused.length,
      draws: contest.draws.length,
      winner: contest.journal[1]?.work,
    },
    spill: outcome(pairs.spill.normal),
  };
}

function auditPrefix(interrupted: VillageProduction, resumed: VillageProduction) {
  const previous = interrupted.ledger.receipts;
  return (
    isDeepStrictEqual(interrupted.journal, resumed.journal.slice(0, interrupted.journal.length)) &&
    isDeepStrictEqual(previous, resumed.ledger.receipts.slice(0, previous.length))
  );
}

function counterfeit(state: VillageProduction, quantity: number) {
  const food = state.lots.find((lot) => lot.resource === 4);
  if (!food) throw new Error("Missing food");
  const { account, resource } = food;
  const operationId = 1000 as OperationId;
  const { ledger } = unwrap(
    runLedgerOrders(state.ledger, {
      instant: state.ledger.instant,
      orders: [{ kind: "PRODUCTION", operationId, account, resource, amount: 1 }],
    }),
  );
  const lots = state.lots.map((lot) =>
    lot.id === food.id ? { ...lot, amount: lot.amount + 1 } : lot,
  );
  const altered = { ...state, ledger, lots };
  const counterfeitStockReconciles =
    checkVillageLedger(ledger).ok &&
    freeBalanceOf(ledger, account, resource) === stock(altered, resource);
  return { counterfeitStockReconciles, falseCreditDetected: !balances(altered, quantity) };
}

/** Compare six paired plans and check that a counterfeit kilogram breaks conservation. */
export function observeVillageProduction() {
  const { ctx, plan } = workshop();
  const { pairs, balanced, hashes, divergence } = cases(ctx, plan);
  const final = pairs.chain.normal;
  const initial = unwrap(economyAt(ctx, plan.inventory, instant(0)));
  const prefixPreserved = auditPrefix(pairs.interrupted.normal, pairs.resumed.normal);
  return {
    formatVersion: final.formatVersion,
    initial: hashState({ initial, source: plan.source }),
    hashes,
    divergence,
    balanced,
    prefixPreserved,
    ...counterfeit(final, plan.source.quantity),
    ...summary(pairs),
    lastSecond: final.ledger.instant,
    operations: final.ledger.receipts.length,
  };
}

if (import.meta.main) console.log(JSON.stringify(observeVillageProduction(), null, 2));
