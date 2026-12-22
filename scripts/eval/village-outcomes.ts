/** R08 apprentice, new information and replay of two private worlds (MEN-03). */
import {
  SECONDS_PER_DAY,
  hashState,
  projectVillageOutcomes,
  villageGoalsAt,
  type VillageOutcomeRequest,
  type VillageGoalRequest,
} from "@ai-fantasy/engine";
import { instantOf, must } from "./village-encounter-fixtures.ts";
import { goalReviews } from "./village-goals.ts";
import { inferentialContext } from "./village-inference.ts";
import {
  accessReports,
  disclose,
  reopen,
  vacancy,
  type Journal,
} from "./village-inference-records.ts";

const START = SECONDS_PER_DAY;
const LATER = START + 60;
const project = { at: START, deadline: START + 8 * 3600, delayPerHour: 0, topic: 7 };
const agenda: VillageGoalRequest = {
  formatVersion: 1,
  resident: 0,
  projects: [
    { ...project, id: 1, cause: 17, importance: 0, motive: "STUDY" },
    { ...project, id: 2, cause: 18, importance: 3, motive: "VOCATION" },
  ],
  offers: [START, LATER].flatMap((at) => [
    { id: 10, goals: [2], at, money: 3, seconds: 120 },
    { id: 20, goals: [1], at, money: 3, seconds: 120 },
  ]),
  reservations: [],
  changes: [],
};
const access = { proposition: 7, version: 1, path: [], loss: 0 };
const profile: VillageOutcomeRequest = {
  formatVersion: 1,
  resident: 0,
  at: START,
  importance: 10000,
  stress: 0,
  intelligence: 10000,
  perceptiveness: 8000,
  selfConfidence: 5000,
  limit: 64,
  detail: false,
  plans: [
    {
      source: "TASK",
      id: 20,
      steps: [
        { id: 1, seconds: 120, gain: -2, gate: null },
        { id: 2, seconds: 600, gain: 10, gate: access },
      ],
    },
  ],
};
const work: VillageOutcomeRequest = {
  ...profile,
  plans: [
    {
      source: "TASK",
      id: 10,
      steps: [{ id: 3, seconds: 120, gain: 0, gate: { ...access, loss: -3 } }],
    },
  ],
};

function restored(value: unknown) {
  return JSON.parse(JSON.stringify(value)) as unknown;
}

function context(journal: Journal, at: number, replay = false) {
  const view = inferentialContext(journal, { resident: 0, at });
  const snapshot = goalReviews(1500, true);
  const document = replay ? restored(agenda) : agenda;
  const list = must(villageGoalsAt(snapshot, document, instantOf(at)));
  return { view: { ...view, agenda: list }, snapshot };
}

function workshop(version: number, replay: boolean) {
  const prefix = vacancy(START, 7, version);
  const events = disclose(replay ? reopen(prefix) : prefix, 7, LATER);
  const journal = replay ? reopen(events) : events;
  const first = context(journal, START, replay);
  const second = context(journal, LATER, replay);
  const before = hashState({ journal, source: first.snapshot, agenda: first.view.agenda });
  const prior = must(projectVillageOutcomes(first.view, replay ? restored(work) : work));
  const request = { ...work, at: LATER };
  const current = must(
    projectVillageOutcomes({ ...second.view, prior }, replay ? restored(request) : request),
  );
  const after = hashState({ journal, source: first.snapshot, agenda: first.view.agenda });
  return {
    archive: hashState(journal.archive),
    initial: hashState(prior),
    final: hashState(current),
    errors: current.errors,
    unchanged: before === after,
    stop: current.options[0]?.stop,
  };
}

function apprenticeship() {
  const reports = accessReports(START, 7, 3);
  const { view } = context(reports, START);
  const complete = must(projectVillageOutcomes(view, profile));
  const limited = must(projectVillageOutcomes(view, { ...profile, limit: 5 }));
  const expanded = must(projectVillageOutcomes(view, { ...profile, detail: true }));
  const negative = context(accessReports(START, 7, 2), START);
  const lower = must(projectVillageOutcomes(negative.view, profile));
  const enumeration = [8, 8, 8, -2, -2];
  const exact = enumeration.reduce((sum, value) => sum + value, 0) / enumeration.length;
  return {
    exact,
    projected: complete.best.value,
    limited: limited.best.value,
    regret: exact - limited.best.value,
    work: complete.baseline,
    choice: complete.best,
    lower: lower.best,
    fullCost: complete.cost,
    limitedCost: limited.cost,
    recipes: profile.plans.length,
    outcomes: complete.options[1]?.outcomes,
    diagnosticSame: hashState(complete) === hashState({ ...expanded, trace: [] }),
  };
}

type Trial = ReturnType<typeof workshop>;
function divergence(first: Trial, second: Trial) {
  if (first.initial !== second.initial) return [START, START];
  return first.final === second.final ? null : [START, LATER];
}

/** Compare independently enumerated values, received evidence and a restored suffix. */
export function observeVillageOutcomes() {
  const open = workshop(1, false);
  const closed = workshop(2, false);
  const a = workshop(1, true);
  const b = workshop(2, true);
  return {
    ...apprenticeship(),
    initialSame: open.initial === closed.initial,
    divergence: divergence(open, closed),
    replayDivergence: divergence(a, open) ?? divergence(b, closed),
    initial: closed.initial,
    open: open.final,
    final: closed.final,
    reopened: b.final,
    openArchive: open.archive,
    closedArchive: closed.archive,
    errors: closed.errors.length,
    contradictions: closed.errors,
    stop: closed.stop,
    unchanged: [open, closed, a, b].every((result) => result.unchanged),
  };
}

function measured() {
  const result = observeVillageOutcomes();
  const durations = Array.from({ length: 20 }, () => {
    const before = performance.now();
    if (hashState(observeVillageOutcomes()) !== hashState(result))
      throw new Error("MEN-03 replay mismatch");
    return performance.now() - before;
  }).sort((a, b) => a - b);
  const meanMs = durations.reduce((sum, value) => sum + value, 0) / durations.length;
  return { ...result, runs: durations.length, meanMs, p95Ms: durations.at(18) };
}

if (import.meta.main) console.log(JSON.stringify(measured(), null, 2));
