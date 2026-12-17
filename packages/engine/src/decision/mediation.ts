/** Integer scoring for feasible interventions by a witness (social evaluation §7). */
import { toBp, type Bp } from "../domain/bp.ts";
import { div } from "../domain/math.ts";

/** Factors computed from the witness's own observations and state. */
export interface MediationEvidence {
  readonly tension: Bp;
  readonly relationship: Bp;
  readonly opportunity: Bp;
  readonly perceivedSafety: Bp;
  readonly selfControl: Bp;
}

/** Relative convenience of intervening after the act has passed all eligibility rules. */
export function mediationOpportunity(evidence: MediationEvidence): Bp {
  const { tension, relationship, opportunity, perceivedSafety, selfControl } = evidence;
  return toBp(
    div(3 * tension + 2 * relationship + 2 * opportunity + 2 * perceivedSafety + selfControl, 10),
  );
}

/** Bounded additive comparison term on the engine's utility scale. */
export function mediationAdjustment(evidence: MediationEvidence): number {
  return div(mediationOpportunity(evidence) - 5000, 5);
}
