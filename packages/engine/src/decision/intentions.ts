/** Short repair intentions derived from acts the author perceived in this slice. */
import type { ActLabel } from "../acts/label.ts";
import { effectiveTrait } from "../character/traits.ts";
import type { CharacterId, FactId } from "../domain/ids.ts";
import { clampInt, div } from "../domain/math.ts";
import type { ActFact } from "../memory/fact.ts";
import { canSee } from "../space/sight.ts";
import { hearsAt, presentOther, type DecisionScene } from "./scene.ts";

/** Maximum time available to resume a repair within this slice. */
const REPAIR_TICKS = 60;

/** A strategy as of the decision point, with its source, deadline and latest cue. */
export interface RepairIntention {
  readonly origin: FactId;
  readonly target: CharacterId;
  readonly expires: number;
  readonly cue: FactId;
  readonly strategy: "RESUME" | "DEFER" | "CLARIFY" | "WAIT" | "STOP";
}

function aimsAt(label: ActLabel, target: CharacterId): boolean {
  return label.targets !== "GROUP" && label.targets.length === 1 && label.targets[0] === target;
}

function concernsEpisode(label: ActLabel, origin: FactId): boolean {
  return "fact" in label.topic && label.topic.fact === origin;
}

function witnessedActs(scene: DecisionScene, tick: number): ActFact[] {
  const direct = new Set(
    scene.author.memories
      .filter(({ perspective }) => perspective === "DIRECT")
      .map(({ fact }) => fact),
  );
  return scene.facts.filter(
    (fact): fact is ActFact =>
      fact.kind === "ACT" &&
      fact.id >= scene.sliceStart &&
      fact.tick <= tick &&
      direct.has(fact.id),
  );
}

function privateOpportunity(scene: DecisionScene, target: CharacterId): boolean {
  const listener = presentOther(scene, target);
  if (listener === undefined || !hearsAt(scene, listener, "NORMAL")) return false;
  const { author, grid } = scene;
  return !scene.others.some(
    (witness) =>
      witness.id !== target &&
      hearsAt(scene, witness, "NORMAL") &&
      canSee(grid, author.cell, witness.cell, scene.now.vision),
  );
}

function responseState(
  acts: readonly ActFact[],
  author: CharacterId,
  target: CharacterId,
  apology: ActFact,
  origin: FactId,
): Pick<RepairIntention, "cue" | "strategy"> {
  const response = acts.find(
    (fact) => fact.id > apology.id && fact.author === target && aimsAt(fact.label, author),
  );
  if (response === undefined || !concernsEpisode(response.label, origin)) {
    return { cue: apology.id, strategy: "WAIT" };
  }
  switch (response.label.act) {
    case "ACCEPT":
    case "REFUSE":
      return { cue: response.id, strategy: "STOP" };
    case "ASK":
      return { cue: response.id, strategy: "CLARIFY" };
    default:
      return { cue: apology.id, strategy: "WAIT" };
  }
}

function latestOffence(acts: readonly ActFact[], author: CharacterId, tick: number) {
  const fact = acts.findLast((each) => each.author === author && each.offenders.includes(author));
  if (fact === undefined) return null;
  const { targets } = fact.label;
  const expires = fact.tick + REPAIR_TICKS;
  if (targets === "GROUP" || targets.length !== 1 || tick >= expires) return null;
  const target = targets[0];
  return target === undefined ? null : { origin: fact.id, target, expires };
}

function firstApology(
  acts: readonly ActFact[],
  author: CharacterId,
  episode: Pick<RepairIntention, "origin" | "target">,
) {
  return acts.find(
    ({ id, author: speaker, label }) =>
      id > episode.origin &&
      speaker === author &&
      label.act === "APOLOGIZE" &&
      !label.isFalse &&
      aimsAt(label, episode.target) &&
      concernsEpisode(label, episode.origin),
  );
}

/** Reconstructs one current intention from the latest own witnessed offence. */
export function repairIntention(scene: DecisionScene, tick: number): RepairIntention | null {
  const author = scene.author.id;
  const acts = witnessedActs(scene, tick);
  const episode = latestOffence(acts, author, tick);
  if (episode === null) return null;
  const { origin, target } = episode;
  const apology = firstApology(acts, author, episode);
  const privateTurn = privateOpportunity(scene, target);
  if (apology === undefined) {
    return { ...episode, cue: origin, strategy: privateTurn ? "RESUME" : "DEFER" };
  }
  const response = responseState(acts, author, target, apology, origin);
  const strategy = response.strategy === "CLARIFY" && !privateTurn ? "DEFER" : response.strategy;
  return { ...episode, cue: response.cue, strategy };
}

function resumeAdjustment(scene: DecisionScene): number {
  const { emotions, traits, tendencies } = scene.author;
  const selfControl = effectiveTrait(traits, tendencies, "selfControl");
  return clampInt(500 + div(selfControl, 40) - div(emotions.shame + emotions.fear, 40), 0, 750);
}

function repairableLabel(label: ActLabel): boolean {
  return (
    !label.isFalse && "fact" in label.topic && (label.act === "APOLOGIZE" || label.act === "ASK")
  );
}

/** A bounded incentive for repair of this episode, in the author's current strategy. */
export function intentionAdjustment(scene: DecisionScene, label: ActLabel): number {
  if (scene.tick === undefined || !repairableLabel(label)) return 0;
  const value = repairIntention(scene, scene.tick);
  if (value === null || !aimsAt(label, value.target) || !concernsEpisode(label, value.origin))
    return 0;
  if (value.strategy === "CLARIFY" && label.act === "ASK") return 250;
  if (label.act !== "APOLOGIZE") return 0;
  return value.strategy === "RESUME" ? resumeAdjustment(scene) : -350;
}
