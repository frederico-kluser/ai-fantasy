/** Opportunities a character can recognize before the draw for the next turn. */
import { topicInterests } from "../acts/appraisal-context.ts";
import type { CharacterState } from "../character/state.ts";
import { div } from "../domain/math.ts";
import type { CharacterId } from "../domain/ids.ts";
import type { ActFact, Fact } from "../memory/fact.ts";

export interface OpportunityContext {
  readonly tick: number;
  readonly sliceStart: number;
  readonly silentTicks: number;
  readonly facts: readonly Fact[];
  readonly perceived: readonly CharacterId[];
}

/** Separate integer contributions to the urge. Their sum is a choice input. */
export interface SpeakingOpportunity {
  readonly opening: number;
  readonly pause: number;
  readonly familiarity: number;
  readonly risk: number;
  readonly hierarchy: number;
}

const CUE_TICKS = 12;
const PAUSE_TICKS = 4;

function lastPublicCue(character: CharacterState, input: OpportunityContext): ActFact | undefined {
  const direct = new Set(
    character.memories.filter((copy) => copy.perspective === "DIRECT").map((copy) => copy.fact),
  );
  return input.facts.findLast(
    (fact): fact is ActFact =>
      fact.kind === "ACT" &&
      fact.id >= input.sliceStart &&
      fact.tick <= input.tick &&
      input.tick - fact.tick <= CUE_TICKS &&
      direct.has(fact.id),
  );
}

function recognisedHierarchy(character: CharacterState, perceived: readonly CharacterId[]): number {
  const pressure = character.bonds
    .filter(
      (bond) =>
        perceived.includes(bond.target) &&
        (bond.labels.includes("BOSS") || bond.labels.includes("MENTOR")),
    )
    .map((bond) => div(bond.axes.dependence + bond.axes.fearOf, 20));
  return 0 - Math.max(0, ...pressure);
}

function perceivedRisk(character: CharacterState, perceived: readonly CharacterId[]): number {
  const threat = character.perceptions
    .filter(({ target }) => perceived.includes(target))
    .map(({ perceivedThreat }) => perceivedThreat);
  return 0 - div(Math.max(0, ...threat), 12);
}

function allowsParticipation(cue: ActFact | undefined, character: CharacterState): boolean {
  if (cue === undefined || cue.author === character.id || cue.label.act !== "ASK") return false;
  return cue.label.volume !== "WHISPER" && cue.label.topic.type !== "SECRET";
}

/** An invitation, a pause and familiarity can compete with individually perceived risk. */
export function speakingOpportunity(
  character: CharacterState,
  input: OpportunityContext,
): SpeakingOpportunity {
  const { perceived } = input;
  const cue = lastPublicCue(character, input);
  const opening = allowsParticipation(cue, character) ? 550 : 0;
  const familiar = cue !== undefined && topicInterests(character, cue.label.topic, perceived);
  return {
    opening,
    pause: input.silentTicks >= PAUSE_TICKS ? 250 : 0,
    familiarity: familiar ? 350 : 0,
    risk: perceivedRisk(character, perceived),
    hierarchy: recognisedHierarchy(character, perceived),
  };
}
