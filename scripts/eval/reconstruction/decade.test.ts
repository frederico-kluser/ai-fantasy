import { expect, it } from "vitest";

import {
  attemptDecade,
  candidateOf,
  decadeConditionedMasses,
  decadePolicyMasses,
  decadeRawMasses,
  decadeSampleCollision,
  decadeTotalVariation,
  enumerateDecade,
  minimalDecadeCore,
  verifyMinimalDecadeCore,
  type UnionPair,
} from "./decade.ts";
import { formatRational } from "./rational.ts";

it("given the free decade when enumerating then six ordered alternatives leave four valid paths", () => {
  const enumeration = enumerateDecade();
  expect(enumeration.alternatives.map((alternative) => alternative.label)).toEqual([
    "BC",
    "BD",
    "CC",
    "CD",
    "DC",
    "DD",
  ]);
  expect(enumeration.alternatives.map((alternative) => alternative.weight)).toEqual([
    4, 12, 3, 9, 1, 3,
  ]);
  expect(enumeration.alternatives.map((alternative) => alternative.valid)).toEqual([
    false,
    false,
    true,
    true,
    true,
    true,
  ]);
  expect(enumeration.support).toEqual(["CC", "CD", "DC", "DD"]);
  expect(enumeration.supportCount).toBe(4);
  expect(enumeration.validWeight).toBe(16);
  expect(enumeration.rawTotal).toBe(32);
});

it("given the free decade when taking raw and conditioned masses then the table matches R14", () => {
  const raw = decadeRawMasses();
  const conditioned = decadeConditionedMasses();
  expect(formatRational(raw.CC)).toBe("3/32");
  expect(formatRational(raw.CD)).toBe("9/32");
  expect(formatRational(raw.DC)).toBe("1/32");
  expect(formatRational(raw.DD)).toBe("3/32");
  expect(formatRational(conditioned.CC)).toBe("3/16");
  expect(formatRational(conditioned.CD)).toBe("9/16");
  expect(formatRational(conditioned.DC)).toBe("1/16");
  expect(formatRational(conditioned.DD)).toBe("3/16");
});

it("given the union A-C and death of D certificates when enumerating then only CD remains", () => {
  const enumeration = enumerateDecade({ unionCertificate: "AC", deathCertificate: "D" });
  expect(enumeration.support).toEqual(["CD"]);
  expect(enumeration.supportCount).toBe(1);
  expect(enumeration.alternatives.map((alternative) => alternative.valid)).toEqual([
    false,
    false,
    false,
    true,
    false,
    false,
  ]);
  expect(
    formatRational(decadeConditionedMasses({ unionCertificate: "AC", deathCertificate: "D" }).CD),
  ).toBe("1");
});

it("given the union A-B certificate when enumerating then zero paths remain and the minimal core is proved", () => {
  const enumeration = enumerateDecade({ unionCertificate: "AB" });
  expect(enumeration.support).toEqual([]);
  expect(enumeration.supportCount).toBe(0);
  expect(enumeration.validWeight).toBe(0);
  expect(minimalDecadeCore({ unionCertificate: "AB" })).toEqual([
    "union-certificate:AB",
    "unique-union-year1",
    "separation-year5",
    "separation-requires-both-present-in-Vale",
    "B-absent-from-Vale-year5",
  ]);
  expect(verifyMinimalDecadeCore({ unionCertificate: "AB" })).toMatchObject({
    minimal: true,
    removals: [
      { removed: "union-certificate:AB", satisfiable: true },
      { removed: "unique-union-year1", satisfiable: true },
      { removed: "separation-year5", satisfiable: true },
      { removed: "separation-requires-both-present-in-Vale", satisfiable: true },
      { removed: "B-absent-from-Vale-year5", satisfiable: true },
    ],
  });
});

it("given the free decade when finding one candidate then only a complete ten-year history is published", () => {
  const outcome = attemptDecade({}, 6);
  expect(outcome).toMatchObject({ kind: "valid-candidate", published: true });
  const candidate = candidateOf(outcome);
  expect(candidate?.label).toBe("CC");
  expect(candidate?.union).toBe("AC");
  expect(candidate?.death).toBe("C");
  expect(candidate?.years).toHaveLength(11);
  expect(candidate?.years.map((year) => year.populationVale)).toEqual([
    4, 4, 5, 4, 4, 4, 5, 5, 4, 4, 4,
  ]);
  expect(candidate?.finalVale).toBe(4);
  expect(candidate?.finalBoth).toBe(5);
});

it("given the impossible decade when exhausting the search then proof, budget exhaustion and contract errors stay distinct", () => {
  const proved = attemptDecade({ unionCertificate: "AB" }, 6);
  expect(proved).toMatchObject({
    kind: "proved-impossible",
    published: false,
    core: [
      "union-certificate:AB",
      "unique-union-year1",
      "separation-year5",
      "separation-requires-both-present-in-Vale",
      "B-absent-from-Vale-year5",
    ],
  });
  expect(proved).not.toHaveProperty("candidate");
  const cut = attemptDecade({ unionCertificate: "AB" }, 2);
  expect(cut).toMatchObject({ kind: "inconclusive", published: false, budget: 2 });
  expect(cut).not.toHaveProperty("candidate");
  const malformed = attemptDecade({ unionCertificate: "AZ" as UnionPair }, 6);
  expect(malformed).toMatchObject({
    kind: "contract-error",
    published: false,
    code: "INVALID_CERTIFICATE",
  });
  expect(malformed).not.toHaveProperty("candidate");
});

it("given the uniform and modal policies when measuring total variation then the published fractions hold", () => {
  expect(formatRational(decadePolicyMasses("proportional").CD)).toBe("9/16");
  expect(formatRational(decadePolicyMasses("uniform").CC)).toBe("1/4");
  expect(formatRational(decadePolicyMasses("always-modal").CD)).toBe("1");
  expect(formatRational(decadePolicyMasses("always-modal").CC)).toBe("0");
  expect(formatRational(decadeTotalVariation("uniform"))).toBe("5/16");
  expect(formatRational(decadeTotalVariation("always-modal"))).toBe("7/16");
  expect(formatRational(decadeSampleCollision())).toBe("25/64");
});
