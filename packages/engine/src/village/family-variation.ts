/** Synthetic initial sensitivities with addressed draws (VID-04, ADR 0050). */
import { BP_MAX, toBp, type Bp } from "../domain/bp.ts";
import { itemAt } from "../domain/lookup.ts";
import { div } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { drawAddress, drawVillage, type DrawKey } from "./draws.ts";
import type { ParentGraph } from "./family-graph.ts";
import type { FamilyError, FamilySensitivity, FamilyVariation } from "./family-types.ts";
import { knownBirthInstant } from "./life-birth.ts";
import type { ResidentLife } from "./life-types.ts";

const PURPOSE = { novelty: 40, rhythm: 41 } as const;
const NEUTRAL = div(BP_MAX, 2);

function mean(first: number, second: number): Bp {
  return toBp(div(first + second, 2));
}

function drawSensitivity(
  key: DrawKey,
  person: ResidentLife,
  axis: keyof typeof PURPOSE,
  parents: readonly FamilyVariation[],
): Result<FamilySensitivity, FamilyError> {
  const resident = person.resident;
  const address = drawAddress({
    domain: "DIRECT_CHOICE",
    purpose: PURPOSE[axis],
    entity: resident,
    instant: Math.max(0, knownBirthInstant(person.birth) ?? 0),
    cause: 0,
    position: 0,
  });
  const draw = drawVillage(key, address, { kind: "UNIFORM", bound: BP_MAX + 1 });
  if (!draw.ok) return err({ code: "INVALID_DRAW", resident, draw: draw.error });
  const origin = mean(parents[0]?.[axis].value ?? NEUTRAL, parents[1]?.[axis].value ?? NEUTRAL);
  return ok({ origin, receipt: draw.value.receipt, value: mean(origin, draw.value.outcome) });
}

function compareBirths(a: ResidentLife, b: ResidentLife): number {
  const first = knownBirthInstant(a.birth) ?? 0;
  const second = knownBirthInstant(b.birth) ?? 0;
  return first - second || a.resident - b.resident;
}

/**
 * Earlier births come first because every validated parent predates the child.
 * Readers receive the dense resident order even when ids were issued in reverse.
 */
export function familyVariation(
  key: DrawKey,
  residents: readonly ResidentLife[],
  graph: ParentGraph,
): Result<readonly FamilyVariation[], FamilyError> {
  const profiles: FamilyVariation[] = [];
  for (const person of [...residents].sort(compareBirths)) {
    const resident = person.resident;
    const ids = graph.ancestry.get(resident) ?? [];
    const parents = ids.map((parent) => itemAt(profiles, parent));
    const novelty = drawSensitivity(key, person, "novelty", parents);
    if (!novelty.ok) return novelty;
    const rhythm = drawSensitivity(key, person, "rhythm", parents);
    if (!rhythm.ok) return rhythm;
    profiles[resident] = { resident, novelty: novelty.value, rhythm: rhythm.value };
  }
  return ok(profiles);
}
