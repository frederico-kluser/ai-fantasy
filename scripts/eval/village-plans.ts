/** MEN-06. The reference arithmetic, diagnostics and clock stay outside the planner. */
import {
  advanceVillagePlan,
  composeVillagePlan,
  reserveVillagePlan,
  ledgerReport,
  drawAddress,
  drawVillage,
  hashState,
  parseVillageLedger,
  type VillagePlanContext,
  type VillagePlanUpdate,
} from "@ai-fantasy/engine";
import { must } from "./village-encounter-fixtures.ts";
import {
  accessReports,
  disclose,
  reopen,
  vacancy,
  type Journal,
} from "./village-inference-records.ts";
import {
  funds,
  LATER,
  lesson,
  NOW,
  order,
  perspective,
  proposal,
  start,
} from "./village-plans-fixtures.ts";

function think(journal: Journal, limit = 64) {
  const context = perspective(journal);
  const decision = must(composeVillagePlan(context, { ...proposal, limit }));
  return { context, decision };
}

function compareVoices(positive: number) {
  const { decision } = think(accessReports(NOW, 7, positive));
  const expected = (positive * 8 + (5 - positive) * -2) / 5;
  const recommendation = expected > 3 ? 20 : 10;
  if (decision.trace[0]?.expected !== expected || decision.selected.id !== recommendation)
    throw new Error("Mismatch against direct enumeration");
  return { expected, choice: decision.selected.id };
}

function compareCosts() {
  const grid = Array.from({ length: 6 }, (_, i) => compareVoices(i));
  const journal = accessReports(NOW, 7, 3);
  const full = think(journal, 6).decision;
  const short = think(journal, 5).decision;
  return {
    expected: grid.map((row) => row.expected),
    choices: grid.map((row) => row.choice),
    full: full.cost,
    short: short.cost,
    discardedOf: short.trace.length,
    regret: full.selected.value - short.selected.value,
  };
}

function book({ decision }: ReturnType<typeof think>) {
  return must(reserveVillagePlan(funds(), decision, { ...start, expected: hashState(decision) }));
}

function proceed(context: VillagePlanContext, previous: VillagePlanUpdate, action: object) {
  const { claims } = context;
  return must(
    advanceVillagePlan({ ...previous, claims }, { ...action, expected: hashState(previous.state) }),
  );
}

function news(version: number) {
  const journal = disclose(vacancy(NOW, 7, version), 7, LATER);
  const thought = think(journal);
  const accepted = book(thought);
  const review = { ...start, kind: "NEWS", operation: 110, at: LATER };
  const before = proceed(thought.context, accepted, { ...review, at: LATER - 1 });
  const after = proceed(thought.context, before, review);
  const prefix = [thought.decision, accepted, before].map(hashState);
  return { prefix, after, journal };
}

function disclosure() {
  const open = news(1);
  const shut = news(2);
  const privateDivergence = open.prefix.findIndex((hash, i) => shut.prefix[i] !== hash);
  const { state, ledger } = shut.after;
  const context = { ...perspective(shut.journal, LATER), previous: state };
  const review = must(composeVillagePlan(context, { ...proposal, at: LATER }));
  const same = hashState(open.after) === hashState(shut.after);
  return {
    prefix: open.prefix,
    privateDivergence: privateDivergence < 0 ? null : privateDivergence,
    firstDivergence: same ? null : [open.after.state.at, state.at],
    interruption: state.lastAbandoned,
    released: ledger.reservations.length === 0,
    newGoal: review.route?.goal ?? null,
    active: open.after.state.status,
  };
}

function tuition(journal: Journal) {
  const thought = think(journal);
  const booked = book(thought);
  const taught = proceed(thought.context, booked, lesson);
  return { taught, context: thought.context, accepted: hashState(booked) };
}

function summary({ ledger, state }: VillagePlanUpdate) {
  return {
    status: state.status,
    paid: state.paid,
    held: ledger.reservations.length,
    closes: ledgerReport(ledger).closes,
    last: state.lastAbandoned,
  };
}

function encounter() {
  const open = tuition(vacancy(NOW, 7, 1));
  const shut = tuition(vacancy(NOW, 7, 2));
  const samePrefix =
    open.accepted === shut.accepted && hashState(open.taught) === hashState(shut.taught);
  const available = proceed(open.context, open.taught, order);
  const closed = proceed(shut.context, shut.taught, { ...order, access: "CLOSED" });
  const at = hashState(available) === hashState(closed) ? null : closed.state.at;
  return { samePrefix, at, available: summary(available), closed: summary(closed) };
}

function execution() {
  const journal = accessReports(NOW, 7, 3);
  const { context, taught, accepted } = tuition(journal);
  const denied = proceed(context, taught, { ...order, access: "DENIED" });
  const done = proceed(context, taught, order);
  const saved = JSON.parse(JSON.stringify(taught.ledger)) as unknown;
  const replay = tuition(reopen(journal));
  const reopened = { state: replay.taught.state, ledger: must(parseVillageLedger(saved)) };
  const restored = proceed(replay.context, reopened, order);
  const path = [accepted, hashState(taught), hashState(done)];
  const other = [replay.accepted, hashState(reopened), hashState(restored)];
  const index = path.findIndex((hash, i) => hash !== other[i]);
  return {
    accepted,
    afterLesson: hashState(taught),
    denied: summary(denied),
    done: summary(done),
    final: hashState(done),
    restored: hashState(restored),
    replayDivergence: index < 0 ? null : index,
  };
}

function probe() {
  const address = drawAddress({
    domain: "DIRECT_CHOICE",
    instant: NOW,
    purpose: 84,
    entity: 0,
    cause: 17,
    position: 0,
  });
  return hashState(
    must(drawVillage({ low: 123, high: 456 }, address, { kind: "UNIFORM", bound: 10000 })).receipt,
  );
}

/** Stable observation of the registered controls, including the private and real cuts. */
export function observeVillagePlans() {
  const before = probe();
  const comparison = compareCosts();
  const revision = disclosure();
  const steps = execution();
  return { ...comparison, ...revision, ...steps, attempt: encounter(), before, after: probe() };
}

function benchmark(repetitions: number) {
  const control = observeVillagePlans();
  const reference = hashState(control);
  const durations = Array.from({ length: repetitions }, () => {
    const startMs = performance.now();
    const run = observeVillagePlans();
    const elapsed = performance.now() - startMs;
    if (hashState(run) !== reference) throw new Error("Divergence on repetition");
    return elapsed;
  }).sort((a, b) => a - b);
  const meanMs = durations.reduce((sum, n) => sum + n, 0) / repetitions;
  const p95Ms = durations[Math.ceil(0.95 * repetitions) - 1];
  return { node: process.version, repetitions, meanMs, p95Ms, reference, control };
}

if (import.meta.main) process.stdout.write(JSON.stringify(benchmark(10), null, 2) + "\n");
