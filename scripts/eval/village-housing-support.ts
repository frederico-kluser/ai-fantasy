/**
 * Fixture loading and small observation helpers of the reproducible housing
 * case for LAR-05. Every id, instant and cost is synthetic; no clock,
 * randomness, network or model is used.
 */
import { readFileSync } from "node:fs";

import {
  houseSummary,
  parseVillageFoundation,
  parseVillageHousingOpening,
  rightsAt,
  type HousingError,
  type HousingRight,
  type HousingRightKind,
  type Instant,
  type ResidentId,
  type VillageFactId,
  type VillageFoundation,
  type VillageHousing,
  type VillageHousingOpening,
  type VillagePlaceId,
} from "@ai-fantasy/engine";

const FOUNDATION_URL = new URL("../../eval/village/foundation/two-families.json", import.meta.url);
const OPENING_URL = new URL("../../eval/village/housing/domestic.json", import.meta.url);

type Outcome<T, E> =
  { readonly ok: true; readonly value: T } | { readonly ok: false; readonly error: E };

export function residentId(value: number): ResidentId {
  return value as ResidentId;
}

export function placeId(value: number): VillagePlaceId {
  return value as VillagePlaceId;
}

export function factId(value: number): VillageFactId {
  return value as VillageFactId;
}

export function instant(seconds: number): Instant {
  return seconds as Instant;
}

export function unwrap<T>(result: Outcome<T, { readonly code: string }>): T {
  if (!result.ok) throw new Error(`housing case failed: ${result.error.code}`);
  return result.value;
}

export function failureOf<T>(result: Outcome<T, HousingError>): HousingError {
  if (result.ok) throw new Error("expected a housing failure");
  return result.error;
}

export function activeRight(
  housing: VillageHousing,
  holder: number,
  kind: HousingRightKind,
  at: number,
): HousingRight {
  const right = rightsAt(housing, instant(at)).find(
    (candidate) => candidate.holder === residentId(holder) && candidate.kind === kind,
  );
  if (right === undefined) throw new Error(`no active ${kind} right for resident ${holder}`);
  return right;
}

export function houseFields(
  foundation: VillageFoundation,
  housing: VillageHousing,
  place: number,
  at: number,
) {
  const summary = houseSummary(foundation, housing, placeId(place), instant(at));
  if (summary === null) throw new Error(`no house ${place}`);
  return {
    owner: summary.owner,
    occupants: summary.occupants,
    cost: summary.cost,
    capacity: summary.capacity,
  };
}

/** Raw JSON document of the LAR-01 foundation fixture. */
export function loadFoundationRaw(): unknown {
  return JSON.parse(readFileSync(FOUNDATION_URL, "utf8"));
}

/** Raw JSON document of the domestic housing opening. */
export function loadOpeningRaw(): unknown {
  return JSON.parse(readFileSync(OPENING_URL, "utf8"));
}

/** Parses the LAR-01 foundation; an invalid fixture throws as broken input. */
export function loadFoundation(): VillageFoundation {
  const parsed = parseVillageFoundation(loadFoundationRaw());
  if (!parsed.ok) throw new Error(`invalid foundation fixture: ${parsed.error.code}`);
  return parsed.value;
}

/** Parses the domestic housing opening; an invalid fixture throws as broken input. */
export function loadOpening(): VillageHousingOpening {
  const parsed = parseVillageHousingOpening(loadOpeningRaw());
  if (!parsed.ok) throw new Error(`invalid housing opening fixture: ${parsed.error.code}`);
  return parsed.value;
}
