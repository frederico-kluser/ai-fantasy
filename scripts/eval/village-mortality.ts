/** A deterministic death before payday plus an independent clock comparison (VID-06). */
import { readFileSync } from "node:fs";
import {
  createVillageFamily,
  createVillageHousing,
  createVillageLedger,
  emptyVillageArchive,
  hashState,
  mortalityAt,
  parseVillageLedgerFoundation,
  projectVillageArchive,
  recordFamilyEvents,
  runLedgerOrders,
  type AccountId,
  type OperationId,
  type ResourceId,
  type MortalityContext,
  type VillageFoundation,
  type VillageMortality,
} from "@ai-fantasy/engine";
import { z } from "zod";
import { factId, instant, loadOpening, residentId, unwrap } from "./village-housing-support.ts";
import { loadOpening as domestic } from "./village-ledgers.ts";
import { openHousehold } from "./village-needs.ts";

const openingFile = new URL("../../eval/village/mortality/payday.json", import.meta.url);
const outline = z.looseObject({ shocks: z.array(z.unknown()), activities: z.array(z.unknown()) });

function firstDebt(foundation: VillageFoundation) {
  const stock = unwrap(
    parseVillageLedgerFoundation({
      ...domestic(),
      accounts: [
        { account: 0, holder: { kind: "RESIDENT", resident: 0 } },
        { account: 1, holder: { kind: "HOUSEHOLD", household: 1 } },
      ],
    }),
  );
  const ledger = unwrap(createVillageLedger(foundation, stock));
  const order = {
    kind: "LOAN",
    operationId: 21 as OperationId,
    creditor: 1 as AccountId,
    debtor: 0 as AccountId,
    resource: 0 as ResourceId,
    amount: 7,
    fact: factId(15),
    dueDate: { year: 1, month: 1, day: 16 },
  } as const;
  return unwrap(runLedgerOrders(ledger, { instant: instant(1), orders: [order] })).ledger;
}

function opening(): MortalityContext {
  const { foundation, life } = openHousehold();
  const start = unwrap(createVillageFamily(life, { key: { low: 11, high: 23 }, ancestry: [] }));
  const family = unwrap(
    recordFamilyEvents(life, start, [
      {
        fact: factId(717),
        at: life.instant,
        kind: "CARE",
        source: residentId(0),
        target: residentId(2),
      },
    ]),
  );
  const housing = unwrap(createVillageHousing(foundation, loadOpening()));
  return {
    foundation,
    life,
    family,
    housing,
    ledger: firstDebt(foundation),
    archive: emptyVillageArchive(),
  };
}

function copies(result: VillageMortality, at: number): number {
  const observer = { kind: "RESIDENT", resident: residentId(3) } as const;
  return unwrap(projectVillageArchive(result.archive, { observer, at: instant(at) })).news.length;
}

/** Reopen the books from disk, including the same committed debt, then permute input order. */
export function runMortalityCase() {
  const plan = outline.parse(JSON.parse(readFileSync(openingFile, "utf8")));
  const cut = instant(86400);
  const ctx = opening();
  const initial = hashState(ctx);
  const result = unwrap(mortalityAt(ctx, plan, cut));
  const replay = unwrap(mortalityAt(opening(), JSON.parse(JSON.stringify(plan)), cut));
  const reverse = {
    ...plan,
    activities: plan.activities.toReversed(),
    shocks: plan.shocks.toReversed(),
  };
  const inverted = unwrap(mortalityAt(opening(), reverse, cut));
  return {
    initial,
    digest: hashState(result),
    replay: hashState(replay),
    inverted: hashState(inverted),
    time: result.terminal?.at,
    cause: result.terminal?.cause,
    seconds: result.risk.seconds,
    expires: result.agenda.map((row) => row.seconds),
    payments: result.estate?.payments.map((row) => row.order.operationId),
    balances: result.estate?.balances.map((row) => row.amount),
    outstanding: result.estate?.obligations.map((row) => row.outstanding),
    dependents: result.estate?.dependents,
    copies: [copies(result, 36119), copies(result, 36120)],
    facts: result.archive.facts.length,
  };
}

/** IEEE logarithms are an external reference only. They never enter the engine. */
export function checkMortalityClock(samples: number) {
  const ctx = opening();
  const fixed = {
    formatVersion: 1,
    resident: 0,
    fact: 720,
    episodes: [],
    shocks: [],
    activities: [],
    messages: [],
    witnesses: [],
    payments: [],
  };
  let errors = 0;
  let invalid = 0;
  let deaths = 0;
  const year = 31536000;
  const hashes = [];
  for (let low = 0; low < samples; low += 1) {
    const key = { low, high: 23 };
    const result = unwrap(mortalityAt(ctx, { ...fixed, key }, instant(ctx.life.instant + year)));
    const { threshold, draw, seconds, remaining } = result.risk;
    const reference = Math.ceil(-Math.log((draw.outcome + 0.5) / 16777216) * 10000000) * year;
    if (threshold !== reference) errors += 1;
    if (
      seconds !== Math.min(year, Math.ceil(reference / 40000)) ||
      remaining !== Math.max(0, reference - 40000 * seconds)
    )
      invalid += 1;
    if (result.terminal !== null) deaths += 1;
    hashes.push([low, threshold, seconds, remaining]);
  }
  return { samples, errors, invalid, deaths, digest: hashState(hashes) };
}

if (import.meta.main) {
  const result = runMortalityCase();
  const control = checkMortalityClock(1024);
  const durations = Array.from({ length: 20 }, () => {
    const start = performance.now();
    const sample = runMortalityCase();
    if (sample.digest !== result.digest || sample.initial !== result.initial)
      throw new Error("Repetition diverged");
    return performance.now() - start;
  }).sort((a, b) => a - b);
  const meanMs = durations.reduce((total, x) => total + x, 0) / durations.length;
  console.log(
    JSON.stringify({ result, control, runs: durations.length, meanMs, p95Ms: durations[18] }),
  );
  if (
    result.digest !== result.replay ||
    result.digest !== result.inverted ||
    control.invalid + control.errors > 0
  )
    process.exitCode = 1;
}
