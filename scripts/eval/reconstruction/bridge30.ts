/**
 * Public surface of the 30-day bridge oracle.
 */
import { BRIDGE30_DENOMINATOR, type BridgeVariant } from "./bridge30-core.ts";
import { backwardBridge30 } from "./bridge30-backward.ts";
import { forwardBridge30 } from "./bridge30-forward.ts";
import type { BridgeMassResult } from "./bridge30-core.ts";
import { candidateOf } from "./outcome.ts";
import { rational, type Rational } from "./rational.ts";

export {
  BRIDGE30_DAYS,
  BRIDGE30_DENOMINATOR,
  BRIDGE30_HOME_DAYS,
  BRIDGE30_HOME_DAYS_THROUGH_20,
  BRIDGE30_MARGINS,
  BRIDGE30_TRAVEL_DAYS,
  bridge30Day16CareCount,
  bridge30SupportCount,
  bridgePathWeight,
  minimalBridgeCore,
  verifyMinimalBridgeCore,
  type BridgeDecision,
  type BridgeMargins,
  type BridgeMassResult,
  type BridgeVariant,
  type MinimalBridgeCoreCheck,
} from "./bridge30-core.ts";
export { backwardBridge30 } from "./bridge30-backward.ts";
export { forwardBridge30 } from "./bridge30-forward.ts";
export { attemptBridge30, type BridgeCandidate } from "./bridge30-attempt.ts";
export { candidateOf };

/** Denominator of the bridge masses, as 4^30. */
export const bridge30Denominator = BRIDGE30_DENOMINATOR;

/** Direct probability of satisfying the margins over 4^30. */
export function bridge30Probability(variant: BridgeVariant): Rational {
  const forward = forwardBridge30(variant);
  return rational(forward.acceptedNumerator, BRIDGE30_DENOMINATOR);
}

/** Exact conditional chance of care on day 16 given the margins. */
export function bridge30ConditionalDay16(variant: BridgeVariant): Rational {
  const forward = forwardBridge30(variant);
  return rational(forward.day16CareNumerator, forward.acceptedNumerator);
}

/** Both directions, for reports and cross-checks. */
export function bridge30Directions(variant: BridgeVariant): {
  readonly forward: BridgeMassResult;
  readonly backward: BridgeMassResult;
} {
  return { forward: forwardBridge30(variant), backward: backwardBridge30(variant) };
}
