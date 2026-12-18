/** Builds `thirty-day-bridge.json` from the 30-day bridge oracle. */
import {
  backwardBridge30,
  bridge30Day16CareCount,
  bridge30Denominator,
  bridge30SupportCount,
  forwardBridge30,
  type BridgeMassResult,
  type BridgeVariant,
} from "./bridge30.ts";
import { formatPercent, formatRational, rational } from "./rational.ts";
import { ORACLE_DATE, ORACLE_TASK, ORACLE_VERSION } from "./reports-common.ts";

const VARIANTS: readonly BridgeVariant[] = ["no-retraction", "retraction", "uniform"];

function resultRecord(result: BridgeMassResult): Record<string, unknown> {
  return {
    acceptedNumerator: result.acceptedNumerator.toString(),
    acceptedCount: result.acceptedCount.toString(),
    day16CareNumerator: result.day16CareNumerator.toString(),
    day16CareCount: result.day16CareCount.toString(),
    visitedStates: result.visitedStates,
  };
}

function directionsAgree(forward: BridgeMassResult, backward: BridgeMassResult): boolean {
  return (
    forward.acceptedNumerator === backward.acceptedNumerator &&
    forward.acceptedCount === backward.acceptedCount &&
    forward.day16CareNumerator === backward.day16CareNumerator &&
    forward.day16CareCount === backward.day16CareCount
  );
}

function variantRecord(variant: BridgeVariant): Record<string, unknown> {
  const forward = forwardBridge30(variant);
  const backward = backwardBridge30(variant);
  const accepted = rational(forward.acceptedNumerator, bridge30Denominator);
  const conditional = rational(forward.day16CareNumerator, forward.acceptedNumerator);
  return {
    acceptedNumerator: forward.acceptedNumerator.toString(),
    acceptedCount: forward.acceptedCount.toString(),
    acceptedProbability: formatRational(accepted),
    acceptedPercent: formatPercent(accepted, 4),
    day16CareNumerator: forward.day16CareNumerator.toString(),
    day16CareCount: forward.day16CareCount.toString(),
    day16Conditional: formatRational(conditional),
    day16Percent: formatPercent(conditional, 4),
    forward: resultRecord(forward),
    backward: resultRecord(backward),
    directionsAgree: directionsAgree(forward, backward),
  };
}

/** Complete 30-day bridge report with both directions per variant. */
export function buildBridgeReport(): Record<string, unknown> {
  const variants: Record<string, unknown> = {};
  for (const variant of VARIANTS) {
    variants[variant] = variantRecord(variant);
  }
  return {
    oracle: ORACLE_VERSION,
    task: ORACLE_TASK,
    date: ORACLE_DATE,
    source: "R14 (AI-Fantasy-Pesquisa.md) and ROADMAP E3",
    parameters: bridgeParameters(),
    support: supportRecord(),
    variants,
    directions: directionsRecord(),
  };
}

function bridgeParameters(): Record<string, unknown> {
  return {
    days: 30,
    travelDays: [10, 11, 12],
    homeDays: 27,
    reportBeforeDay: 6,
    retractionBeforeDay: 16,
    careTotal: 12,
    minWorkThroughDay20: 8,
    homeDaysThroughDay20: 17,
    denominator: "4^30",
    denominatorValue: bridge30Denominator.toString(),
    careWeight: "1/4 if cared yesterday or rumor persists without retraction; 3/4 otherwise",
    travelWeight: "4/4",
    workWeight: "complement over four",
    state: "day, care count and yesterday's choice",
  };
}

function supportRecord(): Record<string, unknown> {
  return {
    patterns: bridge30SupportCount().toString(),
    day16CarePatterns: bridge30Day16CareCount().toString(),
    formula: "sum_{c=2}^{9} C(17,c) * C(10,12-c)",
    day16Formula: "sum_{c=2}^{9} C(16,c-1) * C(10,12-c)",
    variantsAcceptedCount: Object.fromEntries(
      VARIANTS.map((variant) => [variant, forwardBridge30(variant).acceptedCount.toString()]),
    ),
  };
}

function directionsRecord(): Record<string, unknown> {
  return {
    forward: "independent forward propagation over the state space",
    backward: "memoized reverse recurrence h(day, care, yesterday)",
    exactAgreement: VARIANTS.every((variant) =>
      directionsAgree(forwardBridge30(variant), backwardBridge30(variant)),
    ),
  };
}
