/** Run-wide spending guard for a single dedicated evaluation process. */
export interface EvaluationLimits {
  readonly maxCalls: number;
  readonly budgetUsd: number;
  readonly reserveUsd: number;
}

export interface EvaluationLedger {
  readonly calls: number;
  readonly spentUsd: number;
  readonly uncertain: boolean;
}

const USD_SCALE = 1_000_000;

function normalizedLimits(limits: EvaluationLimits) {
  const bound = Math.floor(limits.budgetUsd * USD_SCALE);
  const reserve = Math.ceil(limits.reserveUsd * USD_SCALE);
  if (
    !Number.isSafeInteger(limits.maxCalls) ||
    limits.maxCalls <= 0 ||
    !Number.isSafeInteger(bound) ||
    !Number.isSafeInteger(reserve) ||
    reserve <= 0 ||
    reserve > bound
  ) {
    throw new RangeError("invalid evaluation limits");
  }
  return { bound, reserve };
}

/** Admission and settlement are sequential. An uncertain charge halts the run. */
export function evaluationBudget(limits: EvaluationLimits) {
  const { bound, reserve } = normalizedLimits(limits);
  let calls = 0;
  let spentMicros = 0;
  let inFlight = false;
  let uncertain = false;
  let stopped = false;

  return {
    reserve() {
      if (
        inFlight ||
        uncertain ||
        stopped ||
        calls >= limits.maxCalls ||
        spentMicros + reserve > bound
      ) {
        return false;
      }
      calls += 1;
      inFlight = true;
      return true;
    },
    settle(cost: number | undefined, stop = false) {
      uncertain = cost === undefined;
      stopped = stop;
      spentMicros += Math.ceil((cost ?? 0) * USD_SCALE);
      inFlight = false;
    },
    snapshot(this: void): EvaluationLedger {
      return { calls, spentUsd: spentMicros / USD_SCALE, uncertain };
    },
  };
}
