import { expect, it } from "vitest";

import {
  attemptBridge30,
  backwardBridge30,
  bridge30ConditionalDay16,
  bridge30Day16CareCount,
  bridge30Denominator,
  bridge30SupportCount,
  candidateOf,
  forwardBridge30,
  minimalBridgeCore,
  verifyMinimalBridgeCore,
  type BridgeMargins,
} from "./bridge30.ts";
import { formatPercent, formatRational, rational } from "./rational.ts";

it("given the standard margins when counting support then 16,378,752 patterns exist over 4^30", () => {
  expect(bridge30SupportCount()).toBe(16378752n);
  expect(bridge30Day16CareCount()).toBe(7126912n);
  expect(bridge30Denominator).toBe(1152921504606846976n);
  expect(16378752n * 2n ** 33n).toBe(140692408378589184n);
});

it("given the no-retraction variant when comparing forward and reverse then exact masses and day-16 chance agree", () => {
  const forward = forwardBridge30("no-retraction");
  const backward = backwardBridge30("no-retraction");
  expect(forward.acceptedNumerator).toBe(40703631919100928n);
  expect(backward.acceptedNumerator).toBe(40703631919100928n);
  expect(forward.acceptedCount).toBe(16378752n);
  expect(backward.acceptedCount).toBe(16378752n);
  expect(forward.day16CareNumerator).toBe(15931614326658048n);
  expect(backward.day16CareNumerator).toBe(15931614326658048n);
  expect(forward.day16CareCount).toBe(7126912n);
  expect(backward.day16CareCount).toBe(7126912n);
  expect(formatRational(rational(backward.day16CareNumerator, backward.acceptedNumerator))).toBe(
    "263479773/673163653",
  );
  expect(formatRational(bridge30ConditionalDay16("no-retraction"))).toBe("263479773/673163653");
  expect(formatPercent(rational(forward.acceptedNumerator, bridge30Denominator), 4)).toBe(
    "3.5305%",
  );
});

it("given the retraction variant when comparing forward and reverse then exact masses and day-16 chance agree", () => {
  const forward = forwardBridge30("retraction");
  const backward = backwardBridge30("retraction");
  expect(forward.acceptedNumerator).toBe(263193393090714624n);
  expect(backward.acceptedNumerator).toBe(263193393090714624n);
  expect(forward.acceptedCount).toBe(16378752n);
  expect(backward.acceptedCount).toBe(16378752n);
  expect(forward.day16CareNumerator).toBe(166822573841717760n);
  expect(backward.day16CareNumerator).toBe(166822573841717760n);
  expect(forward.day16CareCount).toBe(7126912n);
  expect(backward.day16CareCount).toBe(7126912n);
  expect(formatRational(rational(backward.day16CareNumerator, backward.acceptedNumerator))).toBe(
    "36202815503845/57116621764478",
  );
  expect(formatRational(bridge30ConditionalDay16("retraction"))).toBe(
    "36202815503845/57116621764478",
  );
  expect(formatPercent(rational(forward.acceptedNumerator, bridge30Denominator), 4)).toBe(
    "22.8284%",
  );
  expect(formatPercent(bridge30ConditionalDay16("retraction"), 4)).toBe("63.3840%");
});

it("given the uniform control when comparing forward and reverse then exact masses and day-16 chance agree", () => {
  const forward = forwardBridge30("uniform");
  const backward = backwardBridge30("uniform");
  expect(forward.acceptedNumerator).toBe(140692408378589184n);
  expect(backward.acceptedNumerator).toBe(140692408378589184n);
  expect(forward.acceptedCount).toBe(16378752n);
  expect(backward.acceptedCount).toBe(16378752n);
  expect(forward.day16CareNumerator).toBe(61219707922939904n);
  expect(backward.day16CareNumerator).toBe(61219707922939904n);
  expect(forward.day16CareCount).toBe(7126912n);
  expect(backward.day16CareCount).toBe(7126912n);
  expect(formatRational(rational(backward.day16CareNumerator, backward.acceptedNumerator))).toBe(
    "4283/9843",
  );
  expect(formatRational(bridge30ConditionalDay16("uniform"))).toBe("4283/9843");
  expect(formatPercent(rational(forward.acceptedNumerator, bridge30Denominator), 4)).toBe(
    "12.2031%",
  );
  expect(formatPercent(bridge30ConditionalDay16("uniform"), 4)).toBe("43.5132%");
});

it("given the standard margins when finding a witness then the published routine has all thirty days", () => {
  const outcome = attemptBridge30("retraction", { careTotal: 12, minWorkThroughDay20: 8 }, 10000);
  expect(outcome).toMatchObject({ kind: "valid-candidate", published: true });
  const candidate = candidateOf(outcome);
  expect(candidate?.routine).toHaveLength(30);
  expect(candidate?.careTotal).toBe(12);
  expect(candidate?.workThroughDay20).toBeGreaterThanOrEqual(8);
  expect(candidate?.weightNumerator).toBeGreaterThan(0n);
});

it("given impossible margins when exhausting the search then proof, budget exhaustion and contract errors stay distinct", () => {
  const margins: BridgeMargins = { careTotal: 20, minWorkThroughDay20: 8 };
  const proved = attemptBridge30("no-retraction", margins, 10000);
  expect(proved).toMatchObject({
    kind: "proved-impossible",
    published: false,
    core: ["care-total:20", "min-work-through-day-20:8"],
  });
  expect(proved).not.toHaveProperty("candidate");
  expect(minimalBridgeCore(margins)).toEqual(["care-total:20", "min-work-through-day-20:8"]);
  expect(verifyMinimalBridgeCore(margins)).toMatchObject({
    minimal: true,
    removals: [
      { removed: "care-total:20", satisfiable: true },
      { removed: "min-work-through-day-20:8", satisfiable: true },
    ],
  });
  const cut = attemptBridge30("no-retraction", margins, 3);
  expect(cut).toMatchObject({ kind: "inconclusive", published: false, budget: 3 });
  expect(cut).not.toHaveProperty("candidate");
  const malformed = attemptBridge30("uniform", { careTotal: 31, minWorkThroughDay20: 8 }, 100);
  expect(malformed).toMatchObject({
    kind: "contract-error",
    published: false,
    code: "INVALID_MARGINS",
  });
  expect(malformed).not.toHaveProperty("candidate");
});
