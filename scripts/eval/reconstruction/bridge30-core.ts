/**
 * Shared definitions of the 30-day bridge of R14: travel on days 10 to 12,
 * twelve care days, at least eight workdays through day 20, and daily weights
 * with denominator four (travel counts 4/4).
 */
import { binomial } from "./rational.ts";

/** Days of the bridge. */
export const BRIDGE30_DAYS = 30;

/** Travel days, fixed and without care or work. */
export const BRIDGE30_TRAVEL_DAYS: readonly number[] = [10, 11, 12];

/** Home days in the month (30 − 3 travel days). */
export const BRIDGE30_HOME_DAYS = 27;

/** Home days available up to and including day 20. */
export const BRIDGE30_HOME_DAYS_THROUGH_20 = 17;

/** Common denominator of every daily weight. */
export const BRIDGE30_DENOMINATOR = 4n ** 30n;

/** The three rules compared by the bridge. */
export type BridgeVariant = "no-retraction" | "retraction" | "uniform";

/** Daily routine choice. */
export type BridgeDecision = "care" | "work" | "travel";

/** Margins fixed for the bridge. */
export interface BridgeMargins {
  readonly careTotal: number;
  readonly minWorkThroughDay20: number;
}

/** Margins of the published case. */
export const BRIDGE30_MARGINS: BridgeMargins = { careTotal: 12, minWorkThroughDay20: 8 };

/** Exact masses produced by one direction. */
export interface BridgeMassResult {
  readonly acceptedNumerator: bigint;
  readonly acceptedCount: bigint;
  readonly day16CareNumerator: bigint;
  readonly day16CareCount: bigint;
  readonly visitedStates: number;
}

/** Whether the day is one of the fixed travel days. */
export function isTravelDay(day: number): boolean {
  return BRIDGE30_TRAVEL_DAYS.includes(day);
}

/** Care and work numerators over four for one home day. */
export interface BridgeWeights {
  readonly care: number;
  readonly work: number;
}

/** Direct weights of a home day under one variant. */
export function bridgeWeights(
  variant: BridgeVariant,
  day: number,
  caredYesterday: boolean,
): BridgeWeights {
  if (variant === "uniform") return { care: 2, work: 2 };
  const rumor = variant === "no-retraction" ? day >= 6 : day >= 6 && day <= 15;
  const care = caredYesterday || rumor ? 1 : 3;
  return { care, work: 4 - care };
}

/** Weight numerator of one daily decision; zero means outside the support. */
export function bridgeChoiceWeight(
  variant: BridgeVariant,
  day: number,
  caredYesterday: boolean,
  decision: BridgeDecision,
): number {
  if (isTravelDay(day)) return decision === "travel" ? 4 : 0;
  if (decision === "travel") return 0;
  const weights = bridgeWeights(variant, day, caredYesterday);
  return decision === "care" ? weights.care : weights.work;
}

/** Home days from `fromDay` through day 30. */
export function remainingHomeDays(fromDay: number): number {
  let total = 0;
  for (let day = fromDay; day <= BRIDGE30_DAYS; day += 1) {
    if (!isTravelDay(day)) total += 1;
  }
  return total;
}

/** Number of routine patterns accepted by the two standard margins. */
export function bridge30SupportCount(): bigint {
  let total = 0n;
  for (let careThrough20 = 2; careThrough20 <= 9; careThrough20 += 1) {
    total +=
      binomial(BRIDGE30_HOME_DAYS_THROUGH_20, careThrough20) * binomial(10, 12 - careThrough20);
  }
  return total;
}

/** Number of accepted patterns with care on day 16. */
export function bridge30Day16CareCount(): bigint {
  let total = 0n;
  for (let careThrough20 = 2; careThrough20 <= 9; careThrough20 += 1) {
    total +=
      binomial(BRIDGE30_HOME_DAYS_THROUGH_20 - 1, careThrough20 - 1) *
      binomial(10, 12 - careThrough20);
  }
  return total;
}

/** Integer weight numerator of a complete 30-day routine; zero when invalid. */
export function bridgePathWeight(
  variant: BridgeVariant,
  routine: readonly BridgeDecision[],
): bigint {
  if (routine.length !== BRIDGE30_DAYS) return 0n;
  let weight = 1n;
  let caredYesterday = false;
  for (let index = 0; index < routine.length; index += 1) {
    const decision = routine[index];
    if (decision === undefined) return 0n;
    const numerator = bridgeChoiceWeight(variant, index + 1, caredYesterday, decision);
    if (numerator === 0) return 0n;
    weight *= BigInt(numerator);
    caredYesterday = decision === "care";
  }
  return weight;
}

function marginsSatisfiable(
  careTotal: number | undefined,
  minWorkThroughDay20: number | undefined,
): boolean {
  if (minWorkThroughDay20 !== undefined && minWorkThroughDay20 > BRIDGE30_HOME_DAYS_THROUGH_20) {
    return false;
  }
  if (careTotal === undefined) return true;
  if (careTotal < 0 || careTotal > BRIDGE30_HOME_DAYS) return false;
  const lowCareThrough20 = Math.max(0, careTotal - 10);
  const workLimit =
    minWorkThroughDay20 === undefined
      ? BRIDGE30_HOME_DAYS_THROUGH_20
      : BRIDGE30_HOME_DAYS_THROUGH_20 - minWorkThroughDay20;
  const highCareThrough20 = Math.min(BRIDGE30_HOME_DAYS_THROUGH_20, careTotal, workLimit);
  return lowCareThrough20 <= highCareThrough20;
}

function bridgeConstraintIds(margins: BridgeMargins): readonly string[] {
  return [
    `care-total:${margins.careTotal}`,
    `min-work-through-day-20:${margins.minWorkThroughDay20}`,
  ];
}

function bridgeSubsetSatisfiable(margins: BridgeMargins, active: ReadonlySet<string>): boolean {
  const careTotal = active.has(`care-total:${margins.careTotal}`) ? margins.careTotal : undefined;
  const minWork = active.has(`min-work-through-day-20:${margins.minWorkThroughDay20}`)
    ? margins.minWorkThroughDay20
    : undefined;
  return marginsSatisfiable(careTotal, minWork);
}

/** Minimal conflict core of impossible bridge margins, or empty when satisfiable. */
export function minimalBridgeCore(margins: BridgeMargins): readonly string[] {
  const active = new Set(bridgeConstraintIds(margins));
  if (bridgeSubsetSatisfiable(margins, active)) return [];
  const core = new Set(active);
  for (const id of bridgeConstraintIds(margins)) {
    const trial = new Set(core);
    trial.delete(id);
    if (!bridgeSubsetSatisfiable(margins, trial)) core.delete(id);
  }
  return bridgeConstraintIds(margins).filter((id) => core.has(id));
}

/** Evidence that removing any single member of the core restores satisfiability. */
export interface MinimalBridgeCoreCheck {
  readonly core: readonly string[];
  readonly minimal: boolean;
  readonly removals: readonly { readonly removed: string; readonly satisfiable: boolean }[];
}

/** Checks a minimal bridge core by deletion. */
export function verifyMinimalBridgeCore(margins: BridgeMargins): MinimalBridgeCoreCheck {
  const core = minimalBridgeCore(margins);
  const removals = core.map((removed) => {
    const trial = new Set(core);
    trial.delete(removed);
    return { removed, satisfiable: bridgeSubsetSatisfiable(margins, trial) };
  });
  return { core, minimal: removals.every((removal) => removal.satisfiable), removals };
}
