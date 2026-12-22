/** CUL-01 paired controls, with a fixed grid crossing satisfaction and sanctions. */
import {
  hashState,
  readVillageCustomConduct,
  villageCustomsAt,
  type VillageCustomHistory,
} from "@ai-fantasy/engine";
import {
  FIRST_CHOICE,
  SECOND_CHOICE,
  course,
  input,
  messages,
  rival,
  saved,
  threat,
  withdrawal,
} from "./village-customs-fixtures.ts";
import { instantOf, must } from "./village-encounter-fixtures.ts";
import { NOW } from "./village-plans-fixtures.ts";

type Class = ReturnType<typeof course>;
type Notice = typeof threat;
function read(scene: Class, notes: Notice[], request: unknown = input, at = NOW, reopen = false) {
  const context = { ...scene, archive: messages(notes, reopen) };
  return must(villageCustomsAt(context, request, instantOf(at)));
}
function first(history: VillageCustomHistory) {
  const row = history.decisions[0];
  if (!row) throw new Error("Missing occasion");
  return row;
}
function witnessed(history: VillageCustomHistory) {
  return hashState(must(readVillageCustomConduct(history, { observer: 0, at: FIRST_CHOICE })));
}
function one(scene: Class, approval: number, note: Notice) {
  const decision = first(read(scene, [note], input, FIRST_CHOICE));
  const expected = approval + (note.norm === 1 ? note.cost : -note.cost);
  const sign = decision.action === "DO" ? 1 : decision.action === "REFUSE" ? -1 : 0;
  if (decision.approval !== approval || Math.sign(expected) !== sign)
    throw new Error("Unexpected individual response");
  const reason =
    sign === 0 ? "UNDECIDED" : Math.sign(approval) === sign ? "EXPERIENCE" : "COERCION";
  if (decision.cause !== reason) throw new Error("Unexpected attribution");
  return decision;
}
function grid() {
  const counts = { cases: 0, DO: 0, REFUSE: 0, WAIT: 0, COERCION: 0, EXPERIENCE: 0 };
  const costs = Array.from({ length: 11 }, (_, cost) => [
    { ...threat, cost },
    { ...rival, cost },
  ]).flat();
  for (let approval = -5; approval <= 5; approval++) {
    const scene = course(5000 + approval * 1000);
    for (const note of costs) {
      const row = one(scene, approval, note);
      counts.cases += 1;
      counts[row.action] += 1;
      if (row.cause === "EXPERIENCE" || row.cause === "COERCION") counts[row.cause] += 1;
    }
  }
  return counts;
}
function control() {
  const expectant = course(null);
  const neutral = course(null, 0);
  const isolated = { ...input, memberships: input.memberships.slice(1) };
  const both = [threat, rival];
  const controls = [read(neutral, both, isolated), read(neutral, both)];
  return {
    models: [first(read(expectant, [])).action, first(read(neutral, [])).action],
    scope: controls.map((row) => first(row).action),
  };
}
function move(scene: Class) {
  const memberships = input.memberships.map((row) =>
    row.id === 1 ? { ...row, until: withdrawal.at } : row,
  );
  const changed = { ...input, memberships };
  const prior = hashState(read(scene, [threat], input, FIRST_CHOICE));
  const after = read(scene, [threat], changed);
  const samePrefix = prior === hashState(read(scene, [threat], changed, FIRST_CHOICE));
  if (!samePrefix || after.decisions[1]?.pressure !== 0)
    throw new Error("Departure rewrites a decision");
  return samePrefix;
}
function savedHistory() {
  const reversed = {
    ...input,
    norms: input.norms.toReversed(),
    memberships: input.memberships.toReversed(),
    occasions: input.occasions.toReversed(),
  };
  return read(course(2000, 4000, true), [threat, withdrawal], saved(reversed), NOW, true);
}
function checked() {
  const scene = course(2000);
  const notes = [threat, withdrawal];
  const history = read(scene, notes);
  const saved = savedHistory();
  const opening = hashState(read(scene, notes, input, threat.at - 1));
  const final = hashState(history);
  const restored = hashState(saved);
  const difference = history.decisions.findIndex(
    (row, i) => hashState(row) !== hashState(saved.decisions[i]),
  );
  if (final !== restored || difference >= 0) throw new Error("Replay differs");
  const samePublicAct = witnessed(history) === witnessed(read(course(8000), []));
  const samePrefix = move(scene);
  const retained = read(scene, [threat]);
  const changed = history.decisions.find((r, i) => r.action !== retained.decisions[i]?.action);
  if (!samePublicAct || changed?.at !== SECOND_CHOICE)
    throw new Error("Witness or withdrawal control differs");
  return {
    compliance: history.decisions.map((row) => row.action),
    motives: history.decisions.map((row) => row.cause),
    approval: history.decisions.map((row) => row.approval),
    pressure: history.decisions.map((row) => row.pressure),
    samePublicAct,
    samePrefix,
    opening,
    final,
    restored,
    divergence: null,
    intervention: { notice: withdrawal.at, conduct: changed.at },
  };
}

/** The comparison is deterministic and contains only aggregate controls and synthetic outcomes. */
export function observeVillageCustoms() {
  return { ...checked(), ...control(), grid: grid() };
}
function benchmark(repetitions: number) {
  const result = observeVillageCustoms();
  const reference = hashState(result);
  const samples = Array.from({ length: repetitions }, () => {
    const start = performance.now();
    const observed = observeVillageCustoms();
    const elapsed = performance.now() - start;
    if (hashState(observed) !== reference) throw new Error("Repetition differs");
    return elapsed;
  }).sort((a, b) => a - b);
  const meanMs = samples.reduce((total, d) => total + d, 0) / repetitions;
  const p95Ms = samples[Math.ceil(repetitions * 0.95) - 1];
  return { node: process.version, repetitions, meanMs, p95Ms, reference, result };
}
if (import.meta.main) process.stdout.write(JSON.stringify(benchmark(10), null, 2) + "\n");
