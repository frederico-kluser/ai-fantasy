/** MEN-07. Paired, synthetic tests of exposure, practice and the planner's admission rule. */
import {
  composeLearnedVillagePlan,
  hashState,
  ledgerReport,
  replayVillageSkills,
  type VillageSkillReplay,
} from "@ai-fantasy/engine";
import { must } from "./village-encounter-fixtures.ts";
import { accessReports } from "./village-inference-records.ts";
import { proposal, perspective, NOW } from "./village-plans-fixtures.ts";
import { classroomCase, FIRST, type Case } from "./village-skills-fixtures.ts";

function person(replay: VillageSkillReplay, resident: number) {
  const row = replay.people.find((p) => p.resident === resident);
  if (!row) throw new Error("Missing participant");
  return row;
}

type Scene = ReturnType<typeof classroomCase>;

function assignment(replay: VillageSkillReplay, scene: Scene) {
  const formation = scene.context.formations.find((row) => row.resident === 0);
  if (!formation) throw new Error("Missing formation at the decision cut");
  const context = perspective(accessReports(NOW, 7, 3));
  const work = {
    id: 10,
    goal: 2,
    requires: null,
    grants: null,
    seconds: 120,
    price: 0,
    payee: null,
    tool: 1,
    gain: 0,
    gate: null,
  };
  return must(
    composeLearnedVillagePlan({ ...context, formation }, person(replay, 0), {
      ...proposal,
      actions: [work],
    }),
  ).selected.id;
}

function teaching(replay: VillageSkillReplay, scene: Scene) {
  const { student } = scene;
  const child = person(replay, student).skills.find((s) => s.id === 10);
  const practice = child?.attempts.find((e) => e.kind === "PRACTICE");
  const first = child?.learnedAt;
  const used = child?.lastUse;
  const start = FIRST + 140;
  const participants = [person(replay, 2), person(replay, 8)];
  const learners = participants
    .filter((p) => p.skills.some((s) => s.status === "KNOWN"))
    .map((p) => p.resident);
  const available = replay.people.filter((p) => p.skills.some((s) => s.status === "KNOWN")).length;
  return {
    learners,
    available,
    skill: practice?.after ?? null,
    errors: Number(practice?.correct === false),
    firstSuccess: first ? first - start : null,
    firstUse: used ? used - start : null,
    work: assignment(replay, scene),
  };
}

function costs(replay: VillageSkillReplay) {
  if (!ledgerReport(replay.ledger).closes) throw new Error("Ledger did not balance");
  const samples = replay.receipts.reduce((sum, r) => sum + r.units, 0);
  const material = replay.receipts.reduce((sum, r) => sum + r.material, 0);
  const seconds = replay.receipts.reduce((sum, r) => sum + r.seconds, 0);
  const instruction = replay.receipts.filter((r) => r.kind === "TEACH");
  const teacherSeconds = instruction.reduce((sum, r) => sum + r.seconds, 0);
  return { samples, material, seconds, teacherSeconds };
}

function trial(mode: Case, reopen = false, id = 10) {
  const scene = classroomCase(mode, reopen, id);
  const replay = must(replayVillageSkills(scene.context, scene.input));
  const summary = { ...teaching(replay, scene), ...costs(replay) };
  return { scene, replay, summary };
}

// Independent full scan of the dated practice receipts. The only prerequisite is 10 (or 45).
function scan(replay: VillageSkillReplay) {
  const requires = [4, 7];
  const training = [5, 6];
  const direct = requires.map((event) =>
    replay.receipts.some(
      (r) => training.includes(r.event) && r.event < event && r.correct === true,
    ),
  );
  const indexed = requires.map(
    (event) => replay.receipts.find((r) => r.event === event)?.reason === null,
  );
  return hashState(direct) === hashState(indexed) && !indexed[0] && indexed[1] === true;
}

function prefix(scene: Scene, at: number) {
  const { context, journal } = scene;
  const events = journal.events.filter((row) => row.at < at);
  return hashState(must(replayVillageSkills(context, { ...journal, events })));
}

function intervention(reference: ReturnType<typeof trial>, other: ReturnType<typeof trial>) {
  const entry = reference.replay.receipts.find(
    (r, i) => hashState(r) !== hashState(other.replay.receipts[i] ?? null),
  );
  if (!entry) throw new Error("Missing change at instruction");
  const { event, at } = entry;
  return { event, at, identicalBefore: prefix(reference.scene, at) === prefix(other.scene, at) };
}

function compare() {
  const reference = trial("TAUGHT");
  const { scene, replay, summary: taught } = reference;
  const incorrect = trial("ERROR");
  const correction = intervention(reference, incorrect);
  const saved = trial("TAUGHT", true);
  const renamed = trial("TAUGHT", false, 45);
  const matches = [scan(replay), scan(renamed.replay)];
  if (!matches.every(Boolean)) throw new Error("Prerequisite scan differs");
  const opening = hashState(scene.context.ledger);
  const final = hashState(replay);
  const restored = hashState(saved.replay);
  const divergence = replay.receipts.findIndex(
    (r, i) => hashState(r) !== hashState(saved.replay.receipts[i]),
  );
  if (final !== restored || opening !== hashState(saved.scene.context.ledger))
    throw new Error("Replay differs");
  const { parents, adopters } = scene;
  return {
    taught,
    correction,
    mistake: incorrect.summary,
    parents,
    adopters,
    matches,
    opening,
    final,
    restored,
    divergence: divergence < 0 ? null : divergence,
  };
}

/** Measure availability, independently of whether a later observer chose to imitate. */
export function observeVillageSkills() {
  return {
    ...compare(),
    partial: trial("LATE").summary,
    seen: trial("SEEN").summary,
    switched: trial("SWAP").summary,
    left: trial("LEFT").summary,
  };
}

function benchmark(repetitions: number) {
  const control = observeVillageSkills();
  const reference = hashState(control);
  const samples = Array.from({ length: repetitions }, () => {
    const start = performance.now();
    const observed = observeVillageSkills();
    const elapsed = performance.now() - start;
    if (hashState(observed) !== reference) throw new Error("Repetition differs");
    return elapsed;
  }).sort((a, b) => a - b);
  const meanMs = samples.reduce((total, d) => total + d, 0) / repetitions;
  const p95Ms = samples[Math.ceil(repetitions * 0.95) - 1];
  return { node: process.version, repetitions, meanMs, p95Ms, reference, control };
}

if (import.meta.main) process.stdout.write(JSON.stringify(benchmark(10), null, 2) + "\n");
