/** Study, a home purchase, free time and thirst at an individual review (MEN-02). */
import {
  SECONDS_PER_DAY,
  advanceLife,
  advanceVillageReflections,
  chooseVillageLeisure,
  createVillageEmotions,
  createVillageNeeds,
  createVillageReflections,
  hashState,
  startVillageActivity,
  villageGoalsAt,
  type VillageGoalRequest,
} from "@ai-fantasy/engine";
import { instantOf, must } from "./village-encounter-fixtures.ts";
import { purchaseAtOpening } from "./village-material-goals.ts";
import { openHousehold } from "./village-needs.ts";
import { report } from "./village-reflections.ts";

const START = SECONDS_PER_DAY;
const END = START + 3600;
const PLAN: VillageGoalRequest = {
  formatVersion: 1,
  resident: 0,
  projects: [
    {
      id: 1,
      motive: "STUDY",
      at: START,
      cause: 17,
      importance: 5000,
      deadline: START + 8 * 3600,
      delayPerHour: 300,
      topic: 7,
    },
  ],
  changes: [],
  offers: [{ at: START, id: 40, seconds: 3600, money: 3, goals: [1] }],
  reservations: [{ at: START, id: 40, source: "TASK" }],
};

function mind(thirst: number) {
  const base = openHousehold();
  const { resident, account, currency, food, water } = base;
  const life = must(advanceLife(base.life, instantOf(START)));
  const opening = must(
    createVillageNeeds(
      { ...base, life },
      {
        formatVersion: 1,
        resident,
        account,
        currency,
        food,
        water,
        levels: { fatigue: 1000, hunger: 3000, thirst, hygiene: 2000 },
        charges: [],
      },
    ),
  );
  const body = must(startVillageActivity(opening, { activity: "WAIT", until: START + 6 * 3600 }));
  const emotions = must(createVillageEmotions(body, { formatVersion: 1, baselines: {} }));
  const { claims } = report(START);
  const context = { body, emotions, claims };
  const state = must(
    createVillageReflections(context, {
      formatVersion: 1,
      key: { low: 17, high: 23 },
      style: "RUMINATIVE",
      topics: [{ proposition: 7, motive: "RUMOR", salience: 0, pending: false }],
      changes: [],
    }),
  );
  return { state, context };
}

/** Reopen day one for a full decision or the isolated MEN-03 apprenticeship. */
export function goalReviews(thirst: number, training = false) {
  const { state, context } = mind(thirst);
  const { archive, material, values } = purchaseAtOpening(!training);
  const frames = [START, training ? START + 60 : END].map((from) => {
    const step = must(advanceVillageReflections(state, context, from));
    const { foundation, visits, ledger } = step.body;
    const leisure = must(
      chooseVillageLeisure(
        { foundation, visits, ledger, values },
        {
          formatVersion: 1,
          resident: 0,
          account: 0,
          currency: 0,
          from,
          until: from + 3600,
          budget: 10,
          boredom: 10000,
          loneliness: 10000,
          lowerDeficit: 0,
          offers: training ? [] : [{ eventId: 23, place: 4, pursuit: { kind: "WALK" } }],
        },
      ),
    );
    return { body: step.body, leisure, material, reflections: step.state };
  });
  return { archive, frames };
}

function trace(reopen: boolean) {
  const original = goalReviews(1500);
  const archive: unknown = reopen ? JSON.parse(JSON.stringify(original.archive)) : original.archive;
  const request: unknown = reopen ? JSON.parse(JSON.stringify(PLAN)) : PLAN;
  const context = { archive, frames: original.frames };
  const first = must(villageGoalsAt(context, request, instantOf(START)));
  const second = must(villageGoalsAt(context, request, instantOf(END)));
  return { first, second, initial: hashState(first), final: hashState(second) };
}

function divergence(a: ReturnType<typeof trace>, b: ReturnType<typeof trace>) {
  if (a.initial !== b.initial) return START;
  return a.final === b.final ? null : END;
}

/** Two cuts, the same decisions after JSON and a control with a single deficit changed. */
export function observeVillageGoals() {
  const run = trace(false);
  const replay = trace(true);
  const urgent = must(
    villageGoalsAt(goalReviews(8000), { ...PLAN, reservations: [] }, instantOf(START)),
  );
  return {
    from: START,
    until: END,
    initial: run.initial,
    final: run.final,
    reopened: replay.final,
    divergence: divergence(run, replay),
    options: run.first.options,
    totalWeight: run.first.totalWeight,
    reservedSeconds: run.second.reservedSeconds,
    postponed: run.second.postponed,
    urgentRefusal: urgent.options.find((row) => row.source === "LEISURE")?.reason,
    wait: urgent.options.some((row) => row.source === "WAIT" && row.reason === null),
    urgentCount: urgent.options.length,
  };
}

function measured() {
  const result = observeVillageGoals();
  const durations = Array.from({ length: 20 }, () => {
    const before = performance.now();
    if (hashState(observeVillageGoals()) !== hashState(result))
      throw new Error("MEN-02 replay mismatch");
    return performance.now() - before;
  }).sort((a, b) => a - b);
  const meanMs = durations.reduce((sum, row) => sum + row, 0) / durations.length;
  return { ...result, runs: durations.length, meanMs, p95Ms: durations.at(18) };
}

if (import.meta.main) console.log(JSON.stringify(measured(), null, 2));
