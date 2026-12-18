/** Freezes the campaign at the close of a slice and applies the chosen gap. */
import { compareIds, type FactId } from "../domain/ids.ts";
import { div } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { Fact } from "../memory/fact.ts";
import { nextFactId } from "../memory/record.ts";
import { issuesOf, type SetupIssue } from "../scene/create.ts";
import type { SceneState } from "../scene/state.ts";
import { restoreCharacter, type CampaignCharacter } from "./character.ts";
import { carryOver } from "./gap.ts";
import { CAMPAIGN_FORMAT_VERSION, timeGapSchema, type CampaignState } from "./schema.ts";

/** Why an interval could not be applied. */
export interface ContinuityError {
  readonly code: "INVALID_GAP";
  readonly issues: readonly SetupIssue[];
}

const HOURS_PER_DAY = 24;

function rememberedIds(character: CampaignCharacter): FactId[] {
  const memories = character.memories.flatMap(({ fact, belief }) => [
    fact,
    ...(belief?.evidence.flatMap(({ version, heardAt }) => [version, heardAt]) ?? []),
  ]);
  const agreements = character.commitments?.flatMap(({ offer, accepted, resolved }) =>
    resolved === null ? [offer, accepted] : [offer, accepted, resolved],
  );
  return [...memories, ...(agreements ?? [])];
}

/** Earlier facts still named by a remembered fact belong to its context. */
function retainedFacts(facts: readonly Fact[], characters: readonly CampaignCharacter[]): Fact[] {
  const named = new Set(characters.flatMap(rememberedIds));
  const retained: Fact[] = [];
  for (const fact of [...facts].reverse()) {
    if (fact.kind !== "HISTORY" && !named.has(fact.id)) {
      continue;
    }
    if (fact.kind === "ACT" && "fact" in fact.label.topic) {
      named.add(fact.label.topic.fact);
    }
    retained.push(fact);
  }
  return retained.reverse();
}

/** Finishes the current slice and carries the entire cast across the gap, without drawing. */
export function endSlice(state: SceneState, gap: unknown): Result<CampaignState, ContinuityError> {
  const parsed = timeGapSchema.safeParse(gap);
  if (!parsed.success) {
    return err({ code: "INVALID_GAP", issues: issuesOf(parsed.error) });
  }
  const cast = [...state.characters, ...state.offstage.map(restoreCharacter)];
  const absent = parsed.data.together.flat().find((id) => !cast.some((who) => who.id === id));
  if (absent !== undefined) {
    const issues = [{ path: "together", message: `unknown character ${String(absent)}` }];
    return err({ code: "INVALID_GAP", issues });
  }
  const interval = {
    days: div(parsed.data.hours, HOURS_PER_DAY),
    together: parsed.data.together,
    nextSlice: state.world.slice + 1,
  };
  const characters = cast
    .sort((a, b) => compareIds(a.id, b.id))
    .map((who) => carryOver(who, interval));
  return ok({
    formatVersion: CAMPAIGN_FORMAT_VERSION,
    castSeed: state.world.castSeed,
    nextSlice: state.world.slice + 1,
    nextFact: nextFactId(state.facts, state.world.sliceStart),
    characters,
    facts: retainedFacts(state.facts, characters),
  });
}
