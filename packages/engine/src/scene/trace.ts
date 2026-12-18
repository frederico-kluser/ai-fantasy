/** Optional detail from a decision point, outside the simulation's events and hash. */
import type { ActLabel } from "../acts/label.ts";
import type { Choice } from "../decision/choice.ts";
import type { DirectedHistory } from "../decision/directed-history.ts";
import { repairIntention, type RepairIntention } from "../decision/intentions.ts";
import type { WitnessMediation } from "../decision/mediation-evidence.ts";
import type { DecisionScene } from "../decision/scene.ts";
import { pressureOf, type SocialPressure } from "../decision/social-pressure.ts";
import { topicProgress, type TopicProgress } from "../decision/topic-progress.ts";
import { explainUtility, type Candidate, type UtilityTerms } from "../decision/utility.ts";
import { URGE_THRESHOLD } from "../domain/constants.ts";
import type { CharacterId } from "../domain/ids.ts";
import { itemAt } from "../domain/lookup.ts";
import { opportunitiesOf, urges, type ActorPick, type TurnInput } from "../turns/actor.ts";
import type { SpeakingOpportunity } from "../turns/opportunity.ts";
import type { StepResult } from "./step.ts";

export type DecisionRoute = "TURN" | "SILENCE" | "DEPARTURE" | "MANUAL" | "WAIT";

/** The eligibility of someone present, with unavailable scores kept explicit. */
export interface TurnTrace {
  readonly character: CharacterId;
  readonly urge: number | null;
  readonly opportunity: SpeakingOpportunity | null;
  readonly reason: "LEAVING" | "BELOW_THRESHOLD" | "SELECTED" | "LOST_DRAW" | "OVERRIDDEN";
}

/** One scored alternative in the same order as the choice draw. */
export interface CandidateTrace {
  readonly label: ActLabel;
  readonly utility: number;
  readonly weight: number;
  readonly terms: UtilityTerms;
}

/** Context for one action alternative draw. */
export interface ChoiceTrace {
  readonly actor: CharacterId;
  readonly chosen: ActLabel;
  readonly candidateCount: number;
  /** Contact labels admitted before the choice ranks its finalists. */
  readonly contactCandidates: { readonly total: number; readonly aggressive: number };
  /** The deciding character's own repair context at this decision. */
  readonly repair: RepairIntention | null;
  /** Body load and the actor's own episode when choosing the act. */
  readonly pressure: SocialPressure;
  /** What the speaker could establish about the chosen report's audience. */
  readonly topicProgress: TopicProgress;
  /** The actor's own evidence and directed longing at this opportunity. */
  readonly directedHistory: readonly DirectedHistory[];
  /** The witness's evidence and available audience for a possible intervention. */
  readonly mediation: WitnessMediation | null;
  readonly finalists: readonly CandidateTrace[];
}

/** A passive snapshot for evaluation callers. Draws and effects are in the bundled normal result. */
export interface DecisionTrace {
  readonly version: 1;
  readonly tick: number;
  readonly route: DecisionRoute;
  readonly turn: readonly TurnTrace[];
  readonly choice: ChoiceTrace | null;
}

/** The regular step and its out-of-band diagnosis. */
export interface ObservedStep {
  readonly result: StepResult;
  readonly trace: DecisionTrace;
}

/** Internal accumulator owned by one traced step. */
export interface Capture {
  route: DecisionRoute;
  turn: readonly TurnTrace[];
  choice: ChoiceTrace | null;
}

function reason(
  input: TurnInput,
  id: CharacterId,
  score: number | null,
  actor: CharacterId | null,
): TurnTrace["reason"] {
  if (id === actor) return "SELECTED";
  if (score === null) return "LEAVING";
  if (input.turns.requested !== null) return "OVERRIDDEN";
  return score >= URGE_THRESHOLD ? "LOST_DRAW" : "BELOW_THRESHOLD";
}

/** Classifies absences using the same state and eligibility rule as the turn draw. */
export function captureTurn(trace: Capture, input: TurnInput, pick: ActorPick): void {
  trace.route =
    pick.kind === "SILENCE" ? "SILENCE" : pick.kind === "AWAIT_PLAYER" ? "WAIT" : "TURN";
  const actor =
    pick.kind === "ACT" ? pick.actor : pick.kind === "AWAIT_PLAYER" ? pick.player : null;
  const scores = new Map(urges(input).map(({ id, urge }) => [id, urge]));
  trace.turn = input.characters.map((character) => {
    const { id } = character;
    const urge = scores.get(id) ?? null;
    const opportunity = urge === null ? null : opportunitiesOf(input, character);
    return { character: id, urge, opportunity, reason: reason(input, id, urge, actor) };
  });
}

/** Records the actual finalists without drawing again. */
export function captureChoice(
  trace: Capture,
  scene: DecisionScene,
  picked: Choice,
  candidates: readonly Candidate[],
): void {
  const contacts = candidates.filter(({ label }) => label.act === "TOUCH");
  trace.choice = {
    actor: scene.author.id,
    chosen: picked.chosen.candidate.label,
    candidateCount: candidates.length,
    contactCandidates: {
      total: contacts.length,
      aggressive: contacts.filter(({ label }) => label.tone === "AGGRESSIVE").length,
    },
    repair: scene.tick === undefined ? null : repairIntention(scene, scene.tick),
    pressure: pressureOf(scene, picked.chosen.candidate),
    topicProgress: topicProgress(scene, picked.chosen.candidate.label),
    directedHistory: scene.directedHistory ?? [],
    mediation: scene.mediation ?? null,
    finalists: picked.top.map(({ candidate, utility }, index) => ({
      label: candidate.label,
      utility,
      weight: itemAt(picked.weights, index),
      terms: explainUtility(scene, candidate),
    })),
  };
}
