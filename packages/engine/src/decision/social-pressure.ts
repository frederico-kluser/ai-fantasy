/** Bodily urgency and short reactions toward an observable social episode. */
import type { ActLabel } from "../acts/label.ts";
import { greatestNeed, needBand, type NeedBand } from "../character/body.ts";
import { bondToward } from "../character/bonds.ts";
import { DISCOMFORT } from "../domain/constants.ts";
import type { CharacterId, FactId } from "../domain/ids.ts";
import { clampInt, div, mulBp } from "../domain/math.ts";
import type { ActFact } from "../memory/fact.ts";
import { canonicalize } from "../session/canonical.ts";
import { isDirectedTo } from "./facts.ts";
import type { DecisionScene } from "./scene.ts";
import type { Candidate } from "./utility.ts";

export interface SocialPressure {
  readonly band: NeedBand;
  readonly physical: number;
  readonly episode: FactId | null;
  readonly emotion: number;
}

const INITIATES_TOPIC = new Set<ActLabel["act"]>(["CHAT", "TELL", "ASK"]);
const RECOVERY_TICKS = { THREATEN: 12, TEASE: 24, ACCUSE: 48, OFFER: 18 } as const;
type CueAct = keyof typeof RECOVERY_TICKS;

interface Cue {
  readonly fact: ActFact;
  readonly act: CueAct;
  readonly age: number;
}

function wasHeard(scene: DecisionScene, fact: FactId): boolean {
  return scene.author.memories.some((copy) => copy.fact === fact && copy.perspective === "DIRECT");
}

function newSubject(scene: DecisionScene, label: ActLabel): boolean {
  const prior = scene.facts.findLast(
    (fact): fact is ActFact =>
      fact.kind === "ACT" && fact.id >= scene.sliceStart && wasHeard(scene, fact.id),
  );
  return prior === undefined || canonicalize(prior.label.topic) !== canonicalize(label.topic);
}

function bodyAdjustment(scene: DecisionScene, candidate: Candidate, need: number): number {
  const pressure = clampInt(div(need - DISCOMFORT, 5), 0, 900);
  if (pressure === 0) return 0;
  if (candidate.answers || candidate.label.act === "WITHDRAW") return div(pressure, 2);
  return INITIATES_TOPIC.has(candidate.label.act) && newSubject(scene, candidate.label)
    ? 0 - pressure
    : 0;
}

function episodeFor(scene: DecisionScene, target: CharacterId, tick: number): ActFact | undefined {
  return scene.facts.findLast(
    (fact): fact is ActFact =>
      fact.kind === "ACT" &&
      fact.id >= scene.sliceStart &&
      fact.author === target &&
      fact.tick <= tick &&
      isDirectedTo(fact, scene.author) &&
      wasHeard(scene, fact.id),
  );
}

function recognisedCue(scene: DecisionScene, label: ActLabel): Cue | null {
  const { targets } = label;
  const tick = scene.tick;
  if (tick === undefined || targets === "GROUP" || targets.length !== 1) return null;
  const target = targets[0];
  if (target === undefined) return null;
  const fact = episodeFor(scene, target, tick);
  if (fact === undefined || !(fact.label.act in RECOVERY_TICKS)) return null;
  const act = fact.label.act as CueAct;
  const age = tick - fact.tick;
  return age < RECOVERY_TICKS[act] ? { fact, act, age } : null;
}

function reaction(scene: DecisionScene, cue: Cue): number {
  const { emotions, bonds } = scene.author;
  const toward = bondToward(bonds, cue.fact.author).axes;
  const effect = {
    THREATEN: 0 - div(emotions.surprise + emotions.fear, 50),
    TEASE: 0 - div(emotions.shame, 30),
    ACCUSE: 0 - div(toward.resentment, 40),
    OFFER: div(toward.trust, 40),
  }[cue.act];
  const recovery = RECOVERY_TICKS[cue.act];
  return mulBp(clampInt(effect, -400, 400), div((recovery - cue.age) * 10000, recovery));
}

/** Decomposes pre-departure pressure and a bounded reaction to the current target. */
export function pressureOf(scene: DecisionScene, candidate: Candidate): SocialPressure {
  const need = greatestNeed(scene.author.body);
  const cue = recognisedCue(scene, candidate.label);
  return {
    band: needBand(need),
    physical: bodyAdjustment(scene, candidate, need),
    episode: cue?.fact.id ?? null,
    emotion: cue === null ? 0 : reaction(scene, cue),
  };
}
