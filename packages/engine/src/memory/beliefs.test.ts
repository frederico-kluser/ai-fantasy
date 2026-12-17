import { expect, it } from "vitest";

import { factIdOf, ids } from "../../test/support/acts.ts";
import { idOf } from "../../test/support/space.ts";
import { toBp } from "../domain/bp.ts";
import { mergeClaim, type ClaimEvidence } from "./beliefs.ts";

function report(source: number, sequence: number, named: number, strength = 4000): ClaimEvidence {
  return {
    origin: idOf(source),
    version: factIdOf(sequence),
    heardFrom: idOf(source),
    heardAt: factIdOf(sequence),
    offenders: ids(named),
    strength: toBp(strength),
  };
}

it("given competing claims with equal support when their order changes then the retained versions and doubt are identical", () => {
  const a = report(1, 10, 3);
  const b = report(2, 11, 4);
  const first = mergeClaim(mergeClaim([], a).evidence, b);
  const second = mergeClaim(mergeClaim([], b).evidence, a);
  expect(first).toEqual(second);
  expect(first.standing).toBe("DOUBT");
});

it("given a claim relayed twice when hearing adds no independent origin then its strength is counted once", () => {
  const initial = report(1, 10, 3);
  const forwarded = { ...initial, heardAt: factIdOf(12), heardFrom: idOf(2), strength: toBp(2500) };
  const merged = mergeClaim(mergeClaim([], initial).evidence, forwarded);
  expect(merged.evidence).toEqual([initial]);
  expect(merged.strength).toBe(4000);
});

it("given a conflict when the original source changes its account then the earlier version loses its support", () => {
  const a = report(1, 10, 3);
  const b = report(2, 11, 4);
  const correction = report(1, 14, 4);
  const result = mergeClaim(mergeClaim(mergeClaim([], a).evidence, b).evidence, correction);
  expect(result).toMatchObject({ offenders: ids(4), standing: "ACCEPTED", strength: 8000 });
});
