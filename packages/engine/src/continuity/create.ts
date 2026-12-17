/** Opens a new slice from the unchanged ids and evolved state of a campaign. */
import { compareIds } from "../domain/ids.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { Presets } from "../presets/catalogs.ts";
import { createRngState } from "../rng/state.ts";
import { issuesOf, openInitialScene, type InitialScene, type SceneError } from "../scene/create.ts";
import { restoreCharacter } from "./character.ts";
import { continuationSetupSchema, type ContinuationSetup } from "./schema.ts";

/** A continuing slice with the exact setup written to its independent replay log. */
export interface SliceCreation extends InitialScene {
  readonly setup: ContinuationSetup;
}

/** Opens a validated continuation header, used for recording and replay. */
export function openContinuation(
  presets: Presets,
  raw: unknown,
): Result<SliceCreation, SceneError> {
  const parsed = continuationSetupSchema.safeParse(raw);
  if (!parsed.success) {
    return err({ code: "INVALID_SETUP", issues: issuesOf(parsed.error) });
  }
  const { campaign, slice, sceneSeed } = parsed.data;
  const { characters, facts, castSeed } = campaign;
  const participants = [...(slice.participants ?? characters.map(({ id }) => id))].sort(compareIds);
  const selected = new Set(participants);
  if (selected.size !== participants.length || participants.some((id) => id >= characters.length)) {
    const issues = [
      { path: "slice.participants", message: "expected distinct ids in the campaign" },
    ];
    return err({ code: "INVALID_SETUP", issues });
  }
  const present = characters.filter(({ id }) => selected.has(id)).map(restoreCharacter);
  const offstage = characters.filter(({ id }) => !selected.has(id));
  const opened = openInitialScene(presets, {
    settings: slice,
    cast: { characters: present, offstage, facts, rng: createRngState({ castSeed, sceneSeed }) },
    dayStates: slice.dayStates,
    continuity: { castSeed, slice: campaign.nextSlice, sliceStart: campaign.nextFact },
  });
  const setup = { ...parsed.data, slice: { ...slice, participants } };
  return opened.ok ? ok({ ...opened.value, setup }) : opened;
}

/** Starts the next slice with the carried cast and fresh draws from its scene seed. */
export function createSlice(
  presets: Presets,
  campaign: unknown,
  setup: unknown,
  sceneSeed: number,
): Result<SliceCreation, SceneError> {
  return openContinuation(presets, { kind: "CONTINUATION", campaign, slice: setup, sceneSeed });
}
