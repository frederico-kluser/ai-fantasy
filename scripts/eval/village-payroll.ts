/** Two-household workshop shifts with a separate household and employer cash audit. */
import { readFileSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";

import {
  checkVillageLedger,
  createVillageHousing,
  createVillageLedger,
  hashState,
  parseVillageLedgerFoundation,
  runVillagePayroll,
  type VillageLedger,
  type VillagePayroll,
} from "@ai-fantasy/engine";
import { z } from "zod";

import { loadFoundation, loadOpening, unwrap } from "./village-housing-support.ts";
import { openHousehold } from "./village-needs.ts";

const file = new URL("../../eval/village/economy/payroll.json", import.meta.url);
const entry = z.looseObject({});
const fixture = z.strictObject({
  opening: z.looseObject({
    balances: z.array(
      z.strictObject({ account: z.uint32(), resource: z.uint32(), amount: z.uint32() }),
    ),
  }),
  request: z.looseObject({
    offers: z.array(entry),
    shifts: z.array(entry),
    workshop: z.looseObject({ orders: z.array(entry) }),
  }),
});
type Case = z.output<typeof fixture>;

function funding(data: Case, amount: number) {
  const balances = data.opening.balances
    .map((row) => (row.account === 2 && row.resource === 0 ? { ...row, amount } : row))
    .filter((row) => row.amount > 0);
  return { ...data.opening, balances };
}

function variants(data: Case) {
  const { request } = data;
  const [offer] = request.offers;
  const [first] = request.shifts;
  const [mill] = request.workshop.orders;
  if (!offer || !first || !mill) throw new Error("Missing payroll baseline");
  const episode = { fact: 203, resident: 0, cause: "ILLNESS", from: 32_400, until: 34_200 };
  const health = { formatVersion: 1, episodes: [episode], care: [] };
  const exits = [{ fact: 202, contract: 201, at: 32_417, kind: "DISMISSAL" }];
  const offers = [{ ...offer, kind: "FAMILY", perMinute: 0 }];
  const next = { ...first, work: 102, from: 34_200, until: 36_000 };
  const again = { ...mill, work: 102, resume: 101, output: 14 };
  const workshop = { ...request.workshop, orders: [mill, again] };
  return {
    normal: data,
    illness: { ...data, request: { ...request, health } },
    insolvent: { ...data, opening: funding(data, 0) },
    family: { opening: funding(data, 0), request: { ...request, offers } },
    dismissal: { opening: funding(data, 10), request: { ...request, exits } },
    resumed: { ...data, request: { ...request, health, shifts: [first, next], workshop } },
    absent: { ...data, request: { ...request, shifts: [{ ...first, present: false }] } },
  };
}

function reverse(data: Case) {
  const restored = fixture.parse(JSON.parse(JSON.stringify(data)));
  const { shifts, workshop } = restored.request;
  shifts.reverse();
  workshop.orders.reverse();
  return restored;
}

function totals(result: VillagePayroll) {
  const { activity, wages, outstanding, production } = result;
  return {
    seconds: activity.reduce((sum, row) => sum + row.seconds, 0),
    minutes: activity.reduce((sum, row) => sum + row.minutes, 0),
    batches: production.journal.reduce((sum, row) => sum + row.batches, 0),
    earned: wages.reduce((sum, row) => sum + row.earned, 0),
    paid: wages.reduce((sum, row) => sum + row.paid, 0),
    arrears: wages.reduce((sum, row) => sum + row.arrears, 0),
    payable: outstanding.reduce((sum, row) => sum + row.payable, 0),
    receivable: outstanding.reduce((sum, row) => sum + row.receivable, 0),
  };
}

function cash(ledger: VillageLedger, account: number) {
  return ledger.balances.find((row) => row.account === account && row.resource === 0)?.amount ?? 0;
}

function serviceMatches(result: VillagePayroll) {
  const served = result.production.journal.reduce((sum, row) => sum + row.minutes, 0);
  const terms = result.contracts[0];
  if (!terms || new Set(result.wages.map((row) => row.work)).size !== result.wages.length)
    return false;
  const summary = totals(result);
  return served === summary.minutes && served * terms.perMinute === summary.earned;
}

function balanced(result: VillagePayroll) {
  const { ledger, production } = result;
  const { paid, earned, arrears, payable, receivable } = totals(result);
  return (
    checkVillageLedger(ledger).ok &&
    serviceMatches(result) &&
    paid + arrears === earned &&
    arrears === payable &&
    payable === receivable &&
    cash(ledger, 0) - cash(production.ledger, 0) === paid &&
    cash(production.ledger, 2) - cash(ledger, 2) === paid
  );
}

function open(data: Case) {
  const foundation = loadFoundation();
  const housing = unwrap(createVillageHousing(foundation, loadOpening()));
  const { life, visits } = openHousehold();
  const opening = unwrap(parseVillageLedgerFoundation(data.opening));
  const ledger = unwrap(createVillageLedger(foundation, opening));
  return { foundation, housing, ledger, life, visits };
}

function run(data: Case) {
  return unwrap(runVillagePayroll(open(data), data.request));
}

function observe(data: Case) {
  const result = run(data);
  return {
    result,
    initial: hashState(data),
    final: hashState(result),
    totals: totals(result),
    balanced: balanced(result),
    same: isDeepStrictEqual(result, run(reverse(data))),
  };
}

function cases() {
  const raw: unknown = JSON.parse(readFileSync(file, "utf8"));
  return variants(fixture.parse(raw));
}

/** Rebuild the opening ledger before any claim or payment enters the books. */
export function openDismissalPayroll() {
  return open(cases().dismissal);
}

/** Expose the 1,817-second cutoff and its one wage record to estate reconciliation. */
export function runDismissalPayroll(): VillagePayroll {
  return run(cases().dismissal);
}

/** Reopen and reorder all seven input pairs. Remove a receivable as the negative control. */
export function observeVillagePayroll() {
  const data = cases();
  const results = {
    normal: observe(data.normal),
    illness: observe(data.illness),
    insolvent: observe(data.insolvent),
    family: observe(data.family),
    dismissal: observe(data.dismissal),
    resumed: observe(data.resumed),
    absent: observe(data.absent),
  };
  const entries = Object.entries(results);
  const closing = results.insolvent.result;
  const outstanding = closing.outstanding.filter((row) => row.receivable === 0);
  const lostClaimDetected = !balanced({ ...closing, outstanding });
  return {
    formatVersion: closing.formatVersion,
    payday: closing.payday,
    balanced: entries.every(([, row]) => row.balanced),
    lostClaimDetected,
    divergence: entries.find(([, row]) => !row.same)?.[0] ?? null,
    hashes: Object.fromEntries(entries.map(([key, row]) => [key, [row.initial, row.final]])),
    ...Object.fromEntries(entries.map(([key, row]) => [key, row.totals])),
  };
}

if (import.meta.main) console.log(JSON.stringify(observeVillagePayroll(), null, 2));
