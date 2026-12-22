/** Fixed loyalty, emergency and delayed repair controls from R07. No act is applied by a forecast. */
import {
  advanceVillageEmotions,
  assessVillagePrinciple,
  createVillageEmotions,
  hashState,
  indexVillageEpisodes,
  proposeVillageConduct,
  readVillageEmotions,
  villageConscienceAt,
  type VillagePrincipleContext,
} from "@ai-fantasy/engine";
import { instantOf, must } from "./village-encounter-fixtures.ts";
import { goalReviews } from "./village-goals.ts";
import {
  DANGER,
  HIDDEN,
  HISTORY,
  ORDINARY,
  WORD,
  opportunities,
  reopened,
  request,
} from "./village-principles-fixtures.ts";
import { DRAW, START } from "./village-risk-fixtures.ts";

type Build = ReturnType<typeof opportunities>;
function assess(context: VillagePrincipleContext, conviction = 80) {
  return must(assessVillagePrinciple(context, request(conviction)));
}
function row(build: Build, reward: number, threat: boolean, conviction: number) {
  const context = build(threat ? DANGER : ORDINARY, reward);
  const { panel, conflict } = assess(context, conviction);
  const mass = panel.groups.reduce((sum, group) => sum + group.weight, 0);
  const weight = panel.options[1]?.weight;
  return { reward, threat, conviction, difference: conflict.difference, weight, mass };
}
function curve(build: Build) {
  return [1, 25].flatMap((reward) =>
    [false, true].flatMap((threat) =>
      [0, 25, 80, 130].map((conviction) => row(build, reward, threat, conviction)),
    ),
  );
}

function after(context: VillagePrincipleContext) {
  const body = goalReviews(1500, true).frames[0]?.body;
  if (!body) throw new Error("Missing opening body");
  const initial = must(createVillageEmotions(body, { formatVersion: 1, baselines: {} }));
  const episodes = must(indexVillageEpisodes(context.archive, context.impressions));
  const state = must(villageConscienceAt(context, WORD, instantOf(START)));
  const batch = { episodes, document: state.appraisal };
  const changed = must(advanceVillageEmotions(initial, body, batch));
  const pending = must(villageConscienceAt(context, WORD, instantOf(START + 29)));
  const closed = must(villageConscienceAt(context, WORD, instantOf(START + 30)));
  const late = must(villageConscienceAt(context, WORD, instantOf(START + 900000000)));
  return {
    guilt: readVillageEmotions(changed).emotions.guilt,
    resistance: late.conviction,
    pending: pending.breaches[0]?.repair?.answer,
    answer: closed.breaches[0]?.repair?.answer,
    reactions: state.appraisal?.appraisals.length,
    closing: hashState(closed),
    enduring: hashState(late),
  };
}

function conduct(build: Build, replay: boolean) {
  const input = build(DANGER);
  const before = hashState(input);
  const choice = must(
    proposeVillageConduct(input, reopened(request(80), replay), reopened(DRAW, replay)),
  );
  const record = build(HISTORY);
  const source = hashState(record);
  const response = after({ ...record, proposals: [choice] });
  return {
    ...response,
    selected: choice.selected,
    receipt: choice.receipt,
    proposal: hashState(choice),
    initial: before,
    unchanged: before === hashState(input) && source === hashState(record),
  };
}

function divergence(first: unknown, last: unknown) {
  return hashState(first) === hashState(last) ? null : [START, START];
}

/** Replay both the proposal and independent private evidence, comparing the first different panel. */
export function observeVillagePrinciples() {
  const build = opportunities();
  const ordinary = assess(build(ORDINARY));
  const hidden = assess(build(HIDDEN));
  const danger = assess(build(DANGER));
  const deep = assess(build(DANGER), 130);
  const emergency = assess(opportunities(false, true)(DANGER));
  const result = conduct(build, false);
  const repeated = conduct(opportunities(true), true);
  const differences = [ordinary, danger, deep].map((item) => item.conflict.difference);
  return {
    ...result,
    differences,
    initialPanel: hashState(ordinary),
    threatenedPanel: hashState(danger),
    urgentWeight: emergency.panel.options[1]?.weight,
    hiddenDivergence: divergence(ordinary, hidden),
    divergence: divergence(ordinary, danger),
    replayDivergence: divergence(result, repeated),
    final: hashState(result),
    restored: hashState(repeated),
    curve: curve(build),
  };
}

function measured() {
  const result = observeVillagePrinciples();
  const durations = Array.from({ length: 20 }, () => {
    const before = performance.now();
    if (hashState(observeVillagePrinciples()) !== hashState(result))
      throw new Error("MEN-05 replay mismatch");
    return performance.now() - before;
  }).sort((a, b) => a - b);
  const meanMs = durations.reduce((sum, value) => sum + value, 0) / durations.length;
  return { ...result, runs: durations.length, meanMs, p95Ms: durations.at(18) };
}
if (import.meta.main) console.log(JSON.stringify(measured(), null, 2));
