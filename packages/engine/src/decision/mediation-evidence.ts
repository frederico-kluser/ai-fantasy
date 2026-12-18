/** A witness considers intervention only after personally hearing a conflict. */
import type { ActLabel, Topic } from "../acts/label.ts";
import { bondToward } from "../character/bonds.ts";
import { effectiveTrait } from "../character/traits.ts";
import { toBp } from "../domain/bp.ts";
import type { CharacterId, FactId } from "../domain/ids.ts";
import { div } from "../domain/math.ts";
import type { ActFact } from "../memory/fact.ts";
import type { ActId } from "../presets/acts.ts";
import { mediationAdjustment, type MediationEvidence } from "./mediation.ts";
import { hearsAt, presentOther, type DecisionScene } from "./scene.ts";

const WINDOW_TICKS = 18;
const COOL_OFF_TICKS = 12;
const LOOKBACK_ACTS = 12;

export interface WitnessMediation {
  readonly fact: FactId;
  readonly source: CharacterId;
  readonly recipient: CharacterId;
  readonly evidence: MediationEvidence;
  readonly adjustment: number;
  readonly canAddress: readonly CharacterId[];
  readonly coolingDown: boolean;
}

function heardConflict(scene: DecisionScene, fact: ActFact): boolean {
  const { act, targets } = fact.label;
  if (targets === "GROUP" || targets.length !== 1 || fact.author === scene.author.id) return false;
  if (targets.includes(scene.author.id)) return false;
  if (act !== "THREATEN" && act !== "ACCUSE") return false;
  return scene.author.memories.some(
    ({ fact: id, perspective }) => id === fact.id && perspective === "DIRECT",
  );
}

function recentActs(scene: DecisionScene, tick: number): ActFact[] {
  return scene.facts
    .slice(-LOOKBACK_ACTS)
    .filter(
      (fact): fact is ActFact =>
        fact.kind === "ACT" && fact.id >= scene.sliceStart && tick - fact.tick <= WINDOW_TICKS,
    );
}

function warmth(scene: DecisionScene, other: CharacterId): number {
  const { axes } = bondToward(scene.author.bonds, other);
  return Math.max(axes.affection, axes.respect, axes.trust);
}

function danger(scene: DecisionScene, other: CharacterId): number {
  return scene.author.perceptions.find(({ target }) => target === other)?.perceivedThreat ?? 0;
}

function witnessEvidence(
  scene: DecisionScene,
  fact: ActFact,
  recipient: CharacterId,
  opportunities: number,
): MediationEvidence {
  const { author } = scene;
  return {
    tension: toBp(fact.label.act === "THREATEN" ? 7500 : 5500),
    relationship: toBp(Math.max(warmth(scene, fact.author), warmth(scene, recipient))),
    opportunity: toBp(
      scene.obligations.some(({ debtor }) => debtor === author.id)
        ? 2500
        : 3000 + 3000 * opportunities,
    ),
    perceivedSafety: toBp(10000 - Math.max(author.threat, danger(scene, fact.author))),
    selfControl: toBp(
      div(effectiveTrait(author.traits, author.tendencies, "selfControl") + 10000, 2),
    ),
  };
}

function recentAttempt(
  fact: ActFact,
  who: CharacterId,
  people: readonly CharacterId[],
  tick: number,
): boolean {
  const { act, targets } = fact.label;
  return (
    fact.author === who &&
    tick - fact.tick <= COOL_OFF_TICKS &&
    targets !== "GROUP" &&
    (act === "ASK" || act === "OFFER") &&
    people.some((person) => targets.includes(person))
  );
}

/** Computes the witness's local context once for the turn and its diagnostic. */
export function mediationContext(scene: DecisionScene): WitnessMediation | null {
  if (scene.tick === undefined) return null;
  const tick = scene.tick;
  const recent = recentActs(scene, tick);
  const conflict = recent.findLast((fact) => heardConflict(scene, fact));
  if (conflict === undefined || conflict.label.targets === "GROUP") return null;
  const recipient = conflict.label.targets[0];
  if (recipient === undefined) return null;
  const people = [conflict.author, recipient];
  if (people.some((id) => presentOther(scene, id) === undefined)) return null;
  const canAddress = people.filter((id) =>
    scene.others.some((person) => person.id === id && hearsAt(scene, person, "NORMAL")),
  );
  const evidence = witnessEvidence(scene, conflict, recipient, canAddress.length);
  const coolingDown = recent.some((fact) => recentAttempt(fact, scene.author.id, people, tick));
  return {
    fact: conflict.id,
    source: conflict.author,
    recipient,
    evidence,
    canAddress,
    coolingDown,
    adjustment: mediationAdjustment(evidence),
  };
}

function verbalTerm(context: WitnessMediation, label: ActLabel, target: CharacterId): number {
  if (label.act === "OFFER" && label.object === "HELP" && target === context.recipient)
    return context.adjustment > 0 ? 1200 + context.adjustment : context.adjustment;
  if (!isClarification(label.act, label.topic, context) || label.tone === "AGGRESSIVE") return 0;
  if (context.adjustment > 0) return 850 + div(context.adjustment, 2);
  return context.adjustment;
}

function isClarification(act: ActId, topic: Topic, context: WitnessMediation): boolean {
  return canClarify(act) && topic.type === "EVENT" && topic.fact === context.fact;
}

function canClarify(act: ActId): boolean {
  return act === "ASK" || act === "CHAT";
}

/** The observed incident may become a concrete topic for an admissible question. */
export function clarificationTopic(
  context: WitnessMediation | null | undefined,
  act: ActId,
  target: CharacterId | undefined,
): Topic | null {
  if (context === null || context === undefined || target === undefined || !canClarify(act))
    return null;
  return readyToAddress(context, target) ? { type: "EVENT", fact: context.fact } : null;
}

/** A willing witness can offer help to the participant whose conflict it heard. */
export function canOfferSupport(
  context: WitnessMediation | null | undefined,
  target: CharacterId | undefined,
): boolean {
  if (context === null || context === undefined || target === undefined) return false;
  return target === context.recipient && readyToAddress(context, target);
}

function readyToAddress(context: WitnessMediation, target: CharacterId): boolean {
  return !context.coolingDown && context.adjustment > 0 && context.canAddress.includes(target);
}

/** Applies a bounded preference among existing acts without forcing a witness turn. */
export function mediationTerm(context: WitnessMediation | null, label: ActLabel): number {
  if (context === null || label.targets === "GROUP") return 0;
  const target = label.targets[0];
  if (label.act === "WITHDRAW" && target === context.source)
    return Math.max(0, -context.adjustment);
  if (context.coolingDown || target === undefined || !context.canAddress.includes(target)) return 0;
  return verbalTerm(context, label, target);
}
