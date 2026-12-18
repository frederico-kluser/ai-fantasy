/**
 * Closed outcomes of a reconstruction attempt (R14, village §7.5 and §8.3).
 *
 * Only a validated witness is published, and it is always the whole interval.
 * Proved impossibility, inconclusive exhaustion and contract errors never carry
 * a partial interval or a candidate.
 */

/** A complete interval whose constraints were checked and whose mass is positive. */
export interface ValidCandidate<T> {
  readonly kind: "valid-candidate";
  readonly published: true;
  readonly candidate: T;
}

/** The whole searched domain was exhausted with zero valid continuations. */
export interface ProvedImpossible {
  readonly kind: "proved-impossible";
  readonly published: false;
  readonly core: readonly string[];
}

/** The budget ended before the domain was exhausted and no candidate was found. */
export interface Inconclusive {
  readonly kind: "inconclusive";
  readonly published: false;
  readonly explored: number;
  readonly budget: number;
}

/** The input violates the contract; it is not an anchor conflict. */
export interface ContractError {
  readonly kind: "contract-error";
  readonly published: false;
  readonly code: string;
  readonly detail: string;
}

/** The four disjoint outcomes of an attempt. */
export type Attempt<T> = ValidCandidate<T> | ProvedImpossible | Inconclusive | ContractError;

/** Returns the complete candidate only for a valid witness. */
export function candidateOf<T>(attempt: Attempt<T>): T | undefined {
  return attempt.kind === "valid-candidate" ? attempt.candidate : undefined;
}

/** Returns the minimal conflict core only for a proved impossibility. */
export function coreOf<T>(attempt: Attempt<T>): readonly string[] | undefined {
  return attempt.kind === "proved-impossible" ? attempt.core : undefined;
}

/** Builds a contract-error outcome with no candidate or core. */
export function contractError<T>(code: string, detail: string): Attempt<T> {
  return { kind: "contract-error", published: false, code, detail };
}
