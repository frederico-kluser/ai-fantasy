/** Exposure clock in rate-seconds. The persistent state contains safe integers only. */
import { itemAt } from "../domain/lookup.ts";
import { div } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { SECONDS_PER_DAY, type Instant } from "./calendar.ts";
import { drawAddress, drawVillage, type DrawSpec } from "./draws.ts";
import { advanceLife, type LifeTransition, type VillageLifeState } from "./life.ts";
import type { Plan } from "./mortality-schema.ts";
import type {
  DeathEvent,
  MortalityError,
  MortalityRisk,
  Rates,
  RiskSegment,
} from "./mortality-types.ts";

const SCALE = 10_000_000;
const YEAR = 365 * SECONDS_PER_DAY;
const QUANTILES = 16_777_216;
const ONE = 1n << 64n;
const LN_TWO = 12_786_308_645_202_655_659n;
const BACKGROUND = [
  120000, 20000, 18000, 15000, 15000, 18000, 25000, 40000, 40000, 100000, 240000, 400000, 660000,
  1100000, 1800000, 3000000,
];
const CAUSES = ["AGE", "ILLNESS", "INJURY", "INCAPACITY"] as const;

type Outcome<T> = Result<T, MortalityError>;

/** Negative log of the selected midpoint, rounded upward once for the episode.
 * Normalize to [1,2), then extract 48 fractional bits of log2 by squaring.
 * Big integers are temporary and never reach a save, receipt or event.
 */
export function exposureThreshold(index: number): number {
  let x = BigInt(2 * index + 1) << 39n;
  let exponent = 0n;
  while (x < ONE) {
    x <<= 1n;
    exponent += 1n;
  }
  let fraction = 0n;
  for (let bit = 0; bit < 48; bit += 1) {
    x = (x * x) >> 64n;
    fraction <<= 1n;
    if (x >= 2n * ONE) {
      x >>= 1n;
      fraction += 1n;
    }
  }
  const log = ((exponent << 48n) - fraction) * LN_TWO * BigInt(SCALE);
  const units = (log + (1n << 112n) - 1n) >> 112n;
  return Number(units) * YEAR;
}

/** First whole second that can consume the remaining exposure, capped at the boundary. */
export function exposedSeconds(balance: number, rate: number, duration: number): number {
  return rate === 0 ? duration : Math.min(duration, 1 + div(balance - 1, rate));
}

function sample(plan: Plan, instant: Instant, purpose: number, spec: DrawSpec) {
  const domain = purpose === 62 ? "TIE_BREAK" : "SHARED_SHOCK";
  const address = drawAddress({
    domain,
    purpose,
    entity: plan.resident,
    instant,
    cause: 1,
    position: 0,
  });
  return drawVillage(plan.key, address, spec);
}

function ratesAt(plan: Plan, step: number, at: Instant): Rates {
  const active = plan.episodes.filter((row) => row.from <= at && at < row.until);
  const causes = new Set(active.map((row) => row.cause));
  return [
    itemAt(BACKGROUND, step),
    causes.has("ILLNESS") ? 200000 : 0,
    causes.has("INJURY") ? 350000 : 0,
    causes.has("INCAPACITY") ? 500000 : 0,
  ];
}

function limits(plan: Plan, changes: readonly LifeTransition[], from: Instant, to: Instant) {
  const cuts = [
    ...changes.map((row) => row.effectiveAt),
    ...plan.episodes.flatMap((row) => [row.from, row.until]),
  ];
  return [...new Set([...cuts.filter((t) => t > from && t < to), to])].sort((a, b) => a - b);
}

function expose(life: VillageLifeState, plan: Plan, to: Instant, threshold: number) {
  const segments: RiskSegment[] = [];
  const end = advanceLife(life, to);
  if (!end.ok) return null;
  const changes = itemAt(end.value.residents, plan.resident).transitions;
  let step = itemAt(life.residents, plan.resident).position.step;
  let from = life.instant;
  let remaining = threshold;
  for (const limit of limits(plan, changes, from, to)) {
    if (from === limit) break;
    step = changes.find((t) => t.effectiveAt === from)?.step ?? step;
    const rates = ratesAt(plan, step, from);
    const rate = rates.reduce((sum, x) => sum + x, 0);
    const elapsed = exposedSeconds(remaining, rate, limit - from);
    const until = (from + elapsed) as Instant;
    segments.push({ from, until, step, rates });
    remaining = Math.max(0, remaining - rate * elapsed);
    from = until;
    if (remaining === 0) break;
  }
  return { segments, remaining, seconds: from - life.instant };
}

/** Exposure ceases at the first crossing or external exit, whichever comes first. */
export function mortalityRisk(
  life: VillageLifeState,
  plan: Plan,
  at: Instant,
): Outcome<MortalityRisk> {
  const result = sample(plan, life.instant, 61, { kind: "UNIFORM", bound: QUANTILES });
  if (!result.ok) return err({ code: "DRAW_FAILURE" });
  const threshold = exposureThreshold(result.value.outcome);
  const to = plan.shocks.reduce((t, row) => (row.at < t ? row.at : t), at);
  const elapsed = expose(life, plan, to, threshold);
  if (elapsed === null) return err({ code: "INVALID_OPENING" });
  return ok({ ...elapsed, threshold, draw: result.value.receipt });
}

function shockExit(plan: Plan, at: Instant, rows: Plan["shocks"]): Outcome<DeathEvent> {
  const { resident, fact } = plan;
  const result = sample(plan, at, 62, { kind: "UNIFORM", bound: rows.length });
  if (!result.ok) return err({ code: "DRAW_FAILURE" });
  const winner = itemAt(rows, result.value.outcome);
  const contenders = rows.map((row) => row.fact);
  return ok({
    resident,
    fact,
    at,
    cause: winner.cause,
    source: winner.fact,
    contenders,
    draw: result.value.receipt,
  });
}

/** Explicit shocks win exact ties with the background. The last interval owns a crossing. */
export function firstExit(
  plan: Plan,
  from: Instant,
  risk: MortalityRisk,
): Outcome<DeathEvent | null> {
  const at = (from + risk.seconds) as Instant;
  const rows = plan.shocks.filter((row) => row.at === at).sort((a, b) => a.fact - b.fact);
  if (rows.length > 0) return shockExit(plan, at, rows);
  if (risk.remaining > 0) return ok(null);
  const weights = itemAt(risk.segments, risk.segments.length - 1).rates;
  const result = sample(plan, at, 63, { kind: "WEIGHTED", weights });
  if (!result.ok) return err({ code: "DRAW_FAILURE" });
  const cause = itemAt(CAUSES, result.value.outcome);
  return ok({
    resident: plan.resident,
    fact: plan.fact,
    at,
    cause,
    source: null,
    contenders: [],
    draw: result.value.receipt,
  });
}
