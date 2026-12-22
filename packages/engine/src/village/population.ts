/** Public opening and private observation of the founding village (VIL-01, ADR 0070). */
import { z } from "zod";
import { err, ok, type Result } from "../domain/result.ts";
import { ENGINE_VERSION } from "../meta.ts";
import { PRESETS_VERSION } from "../presets/version.ts";
import { canonicalize } from "../session/canonical.ts";
import { hashState } from "../session/hash.ts";
import { emptyVillageArchive } from "./archive-core.ts";
import { allocateFounders } from "./population-allocation.ts";
import { foundingBooks } from "./population-books.ts";
import { foundingPlaces } from "./population-foundation.ts";
import { readPopulationRequest } from "./population-request.ts";
import type { PopulationError, PopulationView, VillagePopulation } from "./population-types.ts";
import { emptyVillageVisits } from "./visits-plan.ts";

export type * from "./population-types.ts";
export { populationPreset } from "./population-request.ts";
export { measureVillagePopulation } from "./population-census.ts";

type Opening = Result<VillagePopulation, PopulationError>;

/** Generate the complete inspector document at instant zero, without advancing the schedule. */
export function generateVillagePopulation(raw: unknown): Opening {
  const request = readPopulationRequest(raw);
  if (!request.ok) return request;
  const plan = allocateFounders(request.value);
  if (!plan.ok) return plan;
  const foundation = foundingPlaces(plan.value);
  if (!foundation.ok) return err({ code: "INVALID_FOUNDATION", field: foundation.error.code });
  const books = foundingBooks(plan.value, foundation.value);
  if (!books.ok) return books;
  const header = {
    formatVersion: 1,
    profile: 1,
    engineVersion: ENGINE_VERSION,
    presetsVersion: PRESETS_VERSION,
    request: request.value,
  } as const;
  const { people, square, workshops, draws } = plan.value;
  return ok({
    ...header,
    block: hashState(header),
    foundation: foundation.value,
    ...books.value,
    visits: emptyVillageVisits(),
    archive: emptyVillageArchive(),
    people,
    square,
    workshops,
    draws,
  });
}

const openingProbe = z.object({ request: z.unknown() });

/** Validate a serialized opening against every regenerated field, including receipts. */
export function parseVillagePopulation(raw: unknown): Opening {
  const probe = openingProbe.safeParse(raw);
  if (!probe.success) return err({ code: "OPENING_MISMATCH" });
  const result = generateVillagePopulation(probe.data.request);
  if (!result.ok) return result;
  try {
    if (canonicalize(raw) === canonicalize(result.value)) return result;
  } catch {
    return err({ code: "OPENING_MISMATCH" });
  }
  return err({ code: "OPENING_MISMATCH" });
}

/** Copy only that person's own record and their explicitly known founding offers. */
export function populationView(
  world: VillagePopulation,
  resident: number,
): Result<PopulationView, PopulationError> {
  const self = world.people[resident];
  if (!Number.isSafeInteger(resident) || self === undefined)
    return err({ code: "UNKNOWN_RESIDENT" });
  const offers = world.foundation.places.flatMap(({ id: place, offers }) =>
    offers
      .filter((offer) => offer.knownBy.includes(self.resident))
      .map(({ kind }) => ({ place, kind, at: 0, source: "FOUNDATION", fidelity: 10000 }) as const),
  );
  return ok({ self: { ...self }, offers });
}
