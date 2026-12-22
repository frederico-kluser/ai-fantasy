/** Independent exposure arithmetic for R09. Floating-point probabilities stay in evaluation. */
import type { MortalityRisk } from "@ai-fantasy/engine";
import { instant } from "./village-housing-support.ts";
import { openBirthHousehold } from "./village-births.ts";
import { DAY, YEAR, expose } from "./village-demography-open.ts";

const SCALE = 10_000_000;
const QUANTILES = 2 ** 24;
const BOUND = 1 / (2 * QUANTILES) + 1 / SCALE;
const PARTS = [1, 2, 12, 365];

function continuous(parts: number) {
  let survival = 1;
  let death = 0;
  let migration = 0;
  const exits = -Math.expm1(-0.12 / parts);
  for (let i = 0; i < parts; i += 1) {
    death += (survival * exits) / 3;
    migration += (survival * exits * 2) / 3;
    survival *= 1 - exits;
  }
  const final = Math.exp(-0.12);
  const errors = [survival - final, death - (1 - final) / 3, migration - ((1 - final) * 2) / 3];
  return { survival, death, migration, error: Math.max(...errors.map(Math.abs)) };
}

function mass(parts: number) {
  const seconds = YEAR / parts;
  const rate = 400_000 + 800_000;
  let accrued = 0;
  for (let i = 0; i < parts; i += 1) accrued += seconds * rate;
  const grid = Math.floor(accrued / YEAR) / SCALE;
  const exits = Math.round(-Math.expm1(-grid) * QUANTILES) / QUANTILES;
  return { accrued, exits, error: Math.abs(exits + Math.expm1(-0.12)) };
}

function splitRisk(risk: MortalityRisk, parts: number) {
  let seconds = 0;
  let remaining = risk.threshold;
  for (let i = 0; i < parts; i += 1) {
    const start = (i * YEAR) / parts;
    const end = ((i + 1) * YEAR) / parts;
    for (const row of risk.segments) {
      const elapsed = Math.max(0, Math.min(end, row.until) - Math.max(start, row.from));
      seconds += elapsed;
      remaining -= elapsed * row.rates.reduce((sum, value) => sum + value, 0);
    }
  }
  return seconds === risk.seconds && Math.max(0, remaining) === risk.remaining;
}

const START = 97 * DAY + 17;
const RECOVERY = 232 * DAY + 13;
const ACCIDENT = 311 * DAY + 7;

/** Fixed threshold from the pilot and VID-06 rates for age 30 and temporary incapacity. */
export function matchesExposure(risk: Pick<MortalityRisk, "seconds" | "remaining">) {
  const used = ACCIDENT * 40_000 + (RECOVERY - START) * 500_000;
  const threshold = 16_157_790 * YEAR;
  return risk.seconds === ACCIDENT && risk.remaining === threshold - used;
}

function matchesDates(risk: MortalityRisk) {
  const dates = [0, START, RECOVERY, ACCIDENT];
  return (
    risk.segments.length === 3 &&
    risk.segments.every((row, i) => row.from === dates[i] && row.until === dates[i + 1])
  );
}

/** Intersect the prototype partitions with real changes of exposure and an absorbing exit. */
export function compareExposure() {
  const from = START;
  const until = RECOVERY;
  const episodes = [{ fact: 690, resident: 0, cause: "INCAPACITY", from, until }] as const;
  const shocks = [{ fact: 710, cause: "ACCIDENT" as const, at: ACCIDENT }];
  const { risk } = expose(openBirthHousehold(), 0, YEAR, { episodes: [...episodes], shocks });
  const reference = PARTS.map(continuous);
  const integer = PARTS.map(mass);
  const segments = risk.segments.map((row) =>
    row.until === risk.seconds ? { ...row, until: instant(row.until + 1) } : row,
  );
  const corrupted = {
    ...risk,
    segments,
    seconds: risk.seconds + 1,
    remaining: risk.remaining - 40_000,
  };
  const exact =
    matchesExposure(risk) && matchesDates(risk) && PARTS.every((n) => splitRisk(risk, n));
  return {
    parts: PARTS,
    reference,
    integer,
    bound: BOUND,
    sameMass: reference.every((row) => row.error <= 1e-12),
    withinBound: integer.every((row) => row.error <= BOUND && row.accrued === 1_200_000 * YEAR),
    exact,
    seconds: risk.seconds,
    remaining: risk.remaining,
    segments: risk.segments,
    posthumousDetected:
      !matchesExposure(corrupted) &&
      !matchesDates(corrupted) &&
      PARTS.every((n) => splitRisk(corrupted, n)),
  };
}
