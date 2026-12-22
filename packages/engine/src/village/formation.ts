/** Childhood experience, sustained tendencies and effective traits (PSI-04, ADR 0059). */
import { err, ok } from "../domain/result.ts";
import type { TraitId } from "../presets/traits.ts";
import { readVillageEmotions, type VillageEmotionState } from "./emotions.ts";
import { parseVillageFamily } from "./family.ts";
import { practicesOf } from "./formation-evidence.ts";
import {
  formationDocument,
  type FormationResult,
  type VillageFormation,
  type VillageFormationContext,
} from "./formation-profile.ts";
import { replayTrait } from "./formation-track.ts";
import { knownBirthInstant } from "./life-birth.ts";

export type {
  FormationWindow,
  TraitChange,
  VillageFormation,
  VillageFormationContext,
  VillageFormationError,
  VillageFormationRequest,
  VillageTraitTrack,
} from "./formation-profile.ts";

function axes<T>(read: (id: TraitId) => T): Record<TraitId, T> {
  return {
    courage: read("courage"),
    trustInOthers: read("trustInOthers"),
    temper: read("temper"),
    sociability: read("sociability"),
    selfControl: read("selfControl"),
    empathy: read("empathy"),
    pride: read("pride"),
    honesty: read("honesty"),
    humor: read("humor"),
    romanticBoldness: read("romanticBoldness"),
  };
}

/**
 * Rebuild one person's private, auditable trait history up to the closed family cut.
 * The coordinator supplies the corresponding life, family and authorized episode index.
 * Invalid exercises or a mismatched revision refuse the whole projection.
 */
export function formVillageTraits(
  context: VillageFormationContext,
  document: unknown,
): FormationResult<VillageFormation> {
  const parsed = formationDocument.safeParse(document);
  if (!parsed.success) return err({ code: "INVALID_FORMATION" });
  const { resident, experiences } = parsed.data;
  const { life } = context;
  const checked = parseVillageFamily(context.family, life);
  if (!checked.ok || checked.value.instant !== life.instant)
    return err({ code: "INVALID_CONTEXT" });
  const family = checked.value;
  const variation = family.variation[resident];
  const person = life.residents[resident];
  if (variation === undefined || person === undefined) return err({ code: "UNKNOWN_RESIDENT" });
  const birth = knownBirthInstant(person.birth);
  if (birth === null) return err({ code: "UNVERIFIED_AGE" });
  const journal = practicesOf({ ...context, family, birth, variation }, experiences);
  if (!journal.ok) return journal;
  const at = life.instant;
  const tracks = axes((id) =>
    replayTrait(
      journal.value.filter((row) => row.trait === id),
      at,
    ),
  );
  const sensitivities = { novelty: variation.novelty.value, rhythm: variation.rhythm.value };
  return ok({
    formatVersion: 1,
    profile: 1,
    resident,
    since: family.since,
    at,
    sensitivities,
    tracks,
  });
}

/** Current effective traits and transient emotional response, without the training journal. */
export interface VillageDisposition extends ReturnType<typeof readVillageEmotions> {
  readonly traits: Readonly<Record<TraitId, number>>;
}

/** Read two engine projections from the same personal cut. Pressure never writes a trait. */
export function readVillageDisposition(
  formation: VillageFormation,
  emotions: VillageEmotionState,
): FormationResult<VillageDisposition> {
  if (formation.resident !== emotions.resident || formation.at !== emotions.at)
    return err({ code: "INVALID_DISPOSITION" });
  const traits = axes((id) => formation.tracks[id].effective);
  return ok({ traits, ...readVillageEmotions(emotions) });
}
