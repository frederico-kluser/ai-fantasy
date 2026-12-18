import { expect, it } from "vitest";

import {
  binaryPathProbability,
  binaryReflectionReport,
  reflectionProbability,
  reflectionTargetReport,
  runReflectionClosure,
} from "./reflection.ts";
import { formatRational, rational } from "./rational.ts";
import { candidateOf } from "./outcome.ts";

it("given the binary reflection control when enumerating one to nine days then 1,022 paths close each class", () => {
  const report = binaryReflectionReport();
  expect(report.totalPaths).toBe(1022);
  expect(report.perDay.map((entry) => entry.paths)).toEqual([2, 4, 8, 16, 32, 64, 128, 256, 512]);
  expect(report.classCount).toBe(54);
  expect(report.allPathsInverseBinomial).toBe(true);
  expect(report.allClassSumsOne).toBe(true);
});

it("given specific binary paths when evaluating then each path has the inverse binomial mass", () => {
  expect(formatRational(binaryPathProbability("10"))).toBe("1/2");
  expect(formatRational(binaryPathProbability("1100"))).toBe("1/6");
  expect(formatRational(binaryPathProbability("0000"))).toBe("1");
  expect(formatRational(binaryPathProbability("1111"))).toBe("1");
});

it("given the 3,650-day target when reading the reflection report then the binomial has 1,097 digits", () => {
  const report = reflectionTargetReport();
  expect(report.days).toBe(3650);
  expect(report.required).toBe(1825);
  expect(report.binomialDigits).toBe(1097);
  expect(report.directRejectionDecimal).toBe("0.013206");
});

it("given the 3,650-day target when closing the binary control then the total closes inside the support", () => {
  const zero = runReflectionClosure(3650, 1825, "zero");
  const max = runReflectionClosure(3650, 1825, "max");
  const seeded = runReflectionClosure(3650, 1825, "seeded");
  expect([zero.totalReflections, max.totalReflections, seeded.totalReflections]).toEqual([
    1825, 1825, 1825,
  ]);
  expect([zero.remaining, max.remaining, seeded.remaining]).toEqual([0, 0, 0]);
  expect([zero.supportGuardOk, max.supportGuardOk, seeded.supportGuardOk]).toEqual([
    true,
    true,
    true,
  ]);
  expect([
    zero.lastDecisionInSupport,
    max.lastDecisionInSupport,
    seeded.lastDecisionInSupport,
  ]).toEqual([true, true, true]);
  expect(zero.lastDecision).toBe("failure");
  expect(max.lastDecision).toBe("success");
  expect([zero.forcedDecisions, max.forcedDecisions]).toEqual([1825, 1825]);
});

it("given the r/n rule when days are not permutable then it is refused instead of published", () => {
  const refused = reflectionProbability(1n, 2n, false);
  expect(refused).toMatchObject({
    kind: "contract-error",
    published: false,
    code: "NON_PERMUTABLE_DAYS",
  });
  expect(refused).not.toHaveProperty("candidate");
  const allowed = reflectionProbability(1n, 2n, true);
  expect(allowed).toMatchObject({ kind: "valid-candidate", published: true });
  const candidate = candidateOf(allowed);
  expect(formatRational(candidate ?? rational(0n, 1n))).toBe("1/2");
  const malformed = reflectionProbability(3n, 2n, true);
  expect(malformed).toMatchObject({
    kind: "contract-error",
    published: false,
    code: "INVALID_REFLECTION_STATE",
  });
});
