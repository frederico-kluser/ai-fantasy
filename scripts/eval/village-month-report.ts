/** Pre-registered parity checks and measurements for the first autonomous month. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";
import { hashState, compareVillageBranches, drawAddress, drawVillage } from "@ai-fantasy/engine";
import { must } from "./village-encounter-fixtures.ts";
import { monthVariants, runMonth, type MonthVariant } from "./village-first-month.ts";
import { DUE, MONTH_END } from "./village-month-calendar.ts";

type Run = ReturnType<typeof runMonth>;
type Proof = Run["proof"];

function checkLease(proof: Proof) {
  const { lease } = proof;
  const payment = proof.entries.find((row) => row.operationId === lease.payment);
  assert.ok(payment);
  assert.equal(payment.amount, lease.amount);
  assert.equal(payment.instant, 1);
  assert.equal(payment.kind, "TRANSFER");
  assert.equal(payment.resource, 0);
  assert.deepEqual(payment.from, { kind: "ACCOUNT", account: 0 });
  assert.deepEqual(payment.to, { kind: "ACCOUNT", account: 1 });
  assert.equal(proof.receipts.find((row) => row.operationId === lease.payment)?.status, "APPLIED");
  assert.equal(proof.shelter.unhousedSeconds, 0);
  assert.deepEqual(
    proof.accounts.flat().map((row) => row.free),
    [2, 14],
  );
  assert.deepEqual(
    proof.accounts.flat().map((row) => row.reserved),
    [0, 0],
  );
  assert.equal(lease.grant, 901);
  assert.equal(lease.title, 4);
  assert.equal(lease.user, 0);
  assert.deepEqual(lease.occupants, [0, 1, 2, 3]);
  assert.equal(proof.plans[14]?.household.journal[0]?.refused[0]?.reason, "ENTRY_DENIED");
  assert.equal(proof.plans[14].time.work, 14_400);
  assert.equal(proof.plans[15]?.time.leisure, 3600);
}

function checkCash(run: Run, late: boolean) {
  const { cut, proof } = run;
  assert.deepEqual(cut.balances, late ? [0, 16] : [2, 14]);
  assert.equal(cut.pending, Number(late));
  assert.equal(cut.debt, late ? 7 : 0);
  assert.deepEqual(proof.balances, [2, 14]);
  assert.equal(proof.debt, 0);
  assert.equal(proof.arrears.length, Number(late));
  assert.equal(proof.arrears[0]?.at, late ? DUE : undefined);
  const paid = proof.receipts.filter(
    (item) => item.kind === "PAYMENT" && item.status === "APPLIED",
  );
  assert.equal(paid.length, 1);
  assert.equal(paid[0]?.instant, DUE + Number(late));
  assert.equal(
    proof.receipts.find((row) => row.operationId === 1003)?.status,
    late ? "REFUSED" : "APPLIED",
  );
}

function checkRun(run: Run, variant: MonthVariant) {
  checkLease(run.proof);
  checkCash(run, variant.late);
  const { proof } = run;
  assert.equal(proof.days, 30);
  assert.equal(proof.clock, MONTH_END);
  assert.deepEqual(proof.timeline.at(-1)?.pending, []);
  assert.equal(run.rolledBack, true);
  assert.equal(run.reads, variant.read === "off" ? 0 : proof.timeline.length);
  assert.equal(run.failedReads, variant.read === "fault" ? run.reads : 0);
  const speech = proof.encounter;
  assert.ok(speech);
  assert.deepEqual(
    proof.receivers.map((row) => row.informed),
    [[0, 1], []],
  );
  assert.ok(proof.publishedAt !== null && proof.publishedAt >= speech.finalAt);
  assert.deepEqual(speech.beliefs[1]?.offenders, variant.delivered ? [0, 2] : []);
  assert.deepEqual(speech.beliefs[2]?.receipts, []);
  assert.equal(speech.interruption.completedSeconds, 5);
  assert.equal(speech.interruption.bodySeconds, 2);
}

function confirmParity(a: Run, b: Run, variant: MonthVariant) {
  if (isDeepStrictEqual(a.proof, b.proof) && a.snapshot === b.snapshot) return;
  const index = a.proof.plans.findIndex((day, i) => !isDeepStrictEqual(day, b.proof.plans[i]));
  const section = Object.keys(a.proof).find(
    (key) => !isDeepStrictEqual(Reflect.get(a.proof, key), Reflect.get(b.proof, key)),
  );
  throw new Error(
    JSON.stringify({ variant, day: index < 0 ? null : index + 1, section: section ?? "snapshot" }),
  );
}

function traceOf(proof: Proof) {
  const { lease, accounts, shelter, entries, receipts, receivers, encounter, plans, clock } = proof;
  assert.ok(encounter);
  const { at, prefixAt, finalAt, facts, receipts: news, interruption } = encounter;
  const {
    plannedSeconds,
    completedSeconds,
    bodySeconds,
    cancelledTicks,
    at: interruptedAt,
  } = interruption;
  return {
    clock,
    lease,
    shelter,
    accounts,
    entries,
    payments: receipts.map(({ operationId, kind, instant, status }) => ({
      operationId,
      kind,
      instant,
      status,
    })),
    lateEvents: proof.arrears,
    work: plans.reduce((sum, day) => sum + day.time.work, 0),
    leisure: plans.reduce((sum, day) => sum + day.time.leisure, 0),
    shift: plans[14]?.journal[0],
    access: plans[14]?.household.journal[0]?.refused,
    meeting: { at, prefixAt, finalAt, publishedAt: proof.publishedAt, facts, news, receivers },
    interruption: { plannedSeconds, completedSeconds, bodySeconds, cancelledTicks, interruptedAt },
  };
}

/** Assign each case a reproducible rank independent of the simulated choices. */
export function trialOrder(): number[] {
  const key = { low: 7, high: 96 };
  const ranked = monthVariants().map((_, index) => {
    const address = drawAddress({
      domain: "DIRECT_CHOICE",
      instant: 0,
      purpose: 7,
      entity: index,
      cause: 2025,
      position: 0,
    });
    const rank = must(drawVillage(key, address, { kind: "UNIFORM", bound: 1_000_000 })).receipt
      .outcome;
    return { index, rank };
  });
  return ranked.toSorted((a, b) => a.rank - b.rank || a.index - b.index).map((row) => row.index);
}

type Trial = { reference: Run; variants: MonthVariant[] };
type Sample = { duration: number; calendar: string; restore: boolean };
function groupOf(v: MonthVariant) {
  return Number(v.late) * 2 + Number(v.delivered);
}

// Retain just the four references and one trial, never 96 full histories.
function runTrials(variants: MonthVariant[]) {
  const trials = new Map<number, Trial>();
  const samples: Sample[] = [];
  for (const variant of variants) {
    const start = performance.now();
    const observed = runMonth(variant);
    samples.push({
      duration: performance.now() - start,
      calendar: variant.calendar,
      restore: variant.restore,
    });
    checkRun(observed, variant);
    const key = groupOf(variant);
    const trial = trials.get(key);
    if (!trial) trials.set(key, { reference: observed, variants: [variant] });
    else {
      confirmParity(trial.reference, observed, variant);
      trial.variants.push(variant);
    }
  }
  return { trials, samples };
}

/** Compare the exact observations of one intervention pair in isolation. */
export function verifyMonthGroup(late: boolean, delivered: boolean) {
  const variants = monthVariants().filter((v) => v.late === late && v.delivered === delivered);
  const trial = runTrials(variants).trials.values().next().value;
  assert.ok(trial);
  return summaryOf(trial);
}

function summaryOf({ reference, variants }: Trial) {
  const selected = variants[0];
  assert.ok(selected);
  const { late, delivered } = selected;
  const { proof } = reference;
  return {
    late,
    delivered,
    size: variants.length,
    restores: variants.filter((v) => v.restore).length,
    readers: variants.filter((v) => v.read !== "off").length,
    brokenReaders: variants.filter((v) => v.read === "fault").length,
    initial: reference.initial,
    prefix: reference.prefix,
    final: proof.final,
    cut: reference.cut,
    balances: proof.balances,
    arrears: proof.arrears.length,
    receiptHash: hashState(proof.receipts),
    agendaHash: hashState(proof.visits),
    beliefs: proof.encounter?.beliefs,
    firstSpeech: proof.encounter?.prefix,
    next: proof.next,
    evidence: traceOf(proof),
  };
}

function unsolicited(seed: number) {
  const { proof } = runMonth({ late: true, restore: true }, seed);
  const { cash, balances, social, help, encounter, arrears } = proof;
  assert.equal(cash, 2 + help);
  assert.ok(!social.accepted || social.asked);
  assert.equal(arrears.length, Number(help === 0));
  assert.equal(encounter !== null, social.consent);
  assert.equal(balances[0] ?? -1, cash);
  return {
    seed,
    asked: social.asked,
    accepted: social.accepted,
    help,
    consent: social.consent,
    met: encounter !== null,
    arrears: arrears.length,
    balances,
    final: proof.final,
  };
}

/** A separate seed series, including refusals. No prescribed rate of help. */
export function spontaneousSeries() {
  const runs = Array.from({ length: 16 }, (_, i) => unsolicited(i + 1));
  const conserved = runs.filter((run) => run.balances.reduce((a, b) => a + b, 0) === 16).length;
  assert.equal(conserved, runs.length);
  return {
    runs,
    conserved,
    asks: runs.filter((row) => row.asked).length,
    gifts: runs.filter((row) => row.help > 0).length,
    voluntaryMeetings: runs.filter((row) => row.met).length,
    acceptedInvitations: runs.filter((row) => row.consent).length,
  };
}

function costs(times: number[]) {
  const sorted = times.toSorted((a, b) => a - b);
  const mean = times.reduce((a, b) => a + b, 0) / times.length;
  return { samples: times.length, meanMs: mean, p95Ms: sorted[Math.ceil(0.95 * times.length) - 1] };
}

function measured(samples: Sample[]) {
  const durations = (rows: Sample[]) => costs(rows.map((row) => row.duration));
  return {
    ...durations(samples),
    grid: durations(samples.filter((row) => row.calendar === "grid")),
    queue: durations(samples.filter((row) => row.calendar === "queue")),
    direct: durations(samples.filter((row) => !row.restore)),
    restored: durations(samples.filter((row) => row.restore)),
  };
}

/** Generate the evidence only after every invariant of each equivalence class succeeds. */
export function collectMonthReport() {
  const order = trialOrder();
  const variants = monthVariants();
  const ordered = order.map((index) => {
    const variant = variants[index];
    assert.ok(variant);
    return variant;
  });
  const { trials, samples } = runTrials(ordered);
  const groups = [...trials].toSorted(([a], [b]) => a - b).map(([, trial]) => summaryOf(trial));
  const timely = trials.get(1)?.reference;
  const late = trials.get(3)?.reference;
  assert.ok(timely && late);
  const comparison = must(compareVillageBranches(timely.index, late.index));
  assert.equal(new Set(order).size, 96);
  assert.equal(order.length, 96);
  assert.deepEqual(comparison, { commonThrough: 1, firstDifference: 2 });
  assert.equal(timely.prefix, late.prefix);
  assert.equal(new Set(groups.map((row) => row.firstSpeech)).size, 1);
  assert.equal(new Set(monthVariants().map((v) => JSON.stringify(v))).size, 96);
  assert.equal(new Set(groups.map((row) => row.final)).size, 4);
  return {
    formatVersion: 1,
    groups,
    comparison,
    order,
    cost: measured(samples),
    spontaneous: spontaneousSeries(),
  };
}

/** Compare every deterministic field. Runtime is the only excluded observation. */
export function matchesReference(report: Readonly<Record<string, unknown>>, text: string) {
  const evidence = Object.fromEntries(Object.entries(report).filter(([field]) => field !== "cost"));
  const expected: unknown = JSON.parse(text);
  return isDeepStrictEqual(evidence, expected);
}

if (import.meta.main) {
  const path = new URL("../../eval/village/first-month/reference.json", import.meta.url);
  const report = collectMonthReport();
  assert.ok(matchesReference(report, readFileSync(path, "utf8")), "E1 reference mismatch");
  console.log(JSON.stringify(report));
}
