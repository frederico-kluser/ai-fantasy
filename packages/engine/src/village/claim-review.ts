/** Integer evidence competition using only clues available to one hearer (R07). */
import { toBp } from "../domain/bp.ts";
import { div, mulBp } from "../domain/math.ts";
import type { ClaimSignal } from "./claim-history.ts";
import type {
  VillageClaimAlternative,
  VillageClaimEvidence,
  VillageClaimReview,
} from "./claims.ts";
import type { ResidentId } from "./ids.ts";

// Same credibility and acceptance calibration as the conversation rules (ADR 0028).
const BASE_CREDIBILITY = 6500;
const TRUST_DIVISOR = 4;
const MIN_SUPPORT = 3000;
const MIN_LEAD = 1000;
const MAX_BLOCKS = 16;

interface Vote {
  readonly version: number;
  readonly evidence: VillageClaimEvidence;
}

function voteOf(signal: ClaimSignal): Vote {
  const { observed, origin, reportedBy, receivedAt, fidelity, version } = signal;
  const credibility = BASE_CREDIBILITY + div(signal.trust, TRUST_DIVISOR);
  const strength = toBp(observed ? fidelity : mulBp(fidelity, credibility));
  return {
    version,
    evidence: {
      channel: observed ? "OBSERVATION" : "REPORT",
      origin,
      reportedBy,
      receivedAt,
      strength,
    },
  };
}

function countOnce<K>(known: Map<K, Vote>, id: K, vote: Vote): void {
  const prior = known.get(id);
  if (
    prior !== undefined &&
    prior.version === vote.version &&
    prior.evidence.strength >= vote.evidence.strength
  )
    return;
  known.set(id, vote);
}

function byOrigin(first: Vote, second: Vote): number {
  const a = first.evidence.origin ?? -1;
  const b = second.evidence.origin ?? -1;
  return a - b || first.version - second.version;
}

function independentVotes(signals: readonly ClaimSignal[]): Vote[] {
  // A witness with a detailed account keeps it even if a story circulates back.
  const own = signals.findLast((signal) => signal.observed);
  if (own !== undefined) return [voteOf(own)];
  const named = new Map<ResidentId, Vote>();
  const uncertain = new Map<number, Vote>();
  for (const signal of signals) {
    const vote = voteOf(signal);
    if (signal.origin === null) countOnce(uncertain, signal.version, vote);
    else countOnce(named, signal.origin, vote);
  }
  const votes = [...named.values()].sort(byOrigin);
  for (const known of votes) uncertain.delete(known.version);
  return [...votes, ...uncertain.values()].sort(byOrigin);
}

function alternativesOf(votes: readonly Vote[]): VillageClaimAlternative[] {
  const groups = Map.groupBy(votes, (vote) => vote.version);
  return [...groups]
    .map(([version, block]) => {
      const evidence = block.map((vote) => vote.evidence);
      const support = evidence.reduce((total, entry) => total + entry.strength, 0);
      return { version, support, evidence };
    })
    .sort((a, b) => b.support - a.support || a.version - b.version);
}

function reasonFor(alternatives: readonly VillageClaimAlternative[]): VillageClaimReview["reason"] {
  const [first, second] = alternatives;
  if (first === undefined) return "NO_EVIDENCE";
  const lead = first.support - (second?.support ?? 0);
  if (lead === 0) return "TIE";
  if (first.support < MIN_SUPPORT) return "WEAK";
  return lead < MIN_LEAD ? "NARROW_LEAD" : "CLEAR";
}

/** Return a reproducible score and reasons, never a probability or a hidden ground truth. */
export function reviewSignals(
  signals: readonly ClaimSignal[],
): Pick<VillageClaimReview, "standing" | "acceptedVersion" | "reason" | "alternatives"> {
  const votes = independentVotes(signals);
  const overflow = votes.length > MAX_BLOCKS;
  const alternatives = overflow ? [] : alternativesOf(votes);
  const reason = overflow ? "TOO_MANY_SOURCES" : reasonFor(alternatives);
  const acceptedVersion = reason === "CLEAR" ? (alternatives[0]?.version ?? null) : null;
  return {
    standing: acceptedVersion === null ? "DOUBT" : "ACCEPTED",
    acceptedVersion,
    reason,
    alternatives,
  };
}
