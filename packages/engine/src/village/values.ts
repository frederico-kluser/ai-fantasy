/** Personal importance is independent of current price or possession (PSI-05, ADR 0065). */
import { BP_SCALE, div, clampInt } from "../domain/math.ts";
import { err, ok } from "../domain/result.ts";
import { parseVillageArchive } from "./archive-schema.ts";
import type { Instant } from "./calendar.ts";
import type { VillageFormation } from "./formation.ts";
import { stimulusAt } from "./value-evidence.ts";
import {
  personalSchema,
  targetSchema,
  type Experience,
  type ValueTarget,
  type PersonalValue,
  type VillageValueContext,
  type VillageValues,
  type Valuation,
} from "./value-schema.ts";

export { scoreVillageBenefits } from "./value-benefits.ts";
export type {
  BenefitLine,
  BenefitScore,
  PersonalValue,
  PersonalValueError,
  ValueChange,
  ValueTarget,
  VillageBenefitRequest,
  VillageValueContext,
  VillageValueRequest,
  VillageValues,
} from "./value-schema.ts";

const KEYS = {
  EXCHANGE: "exchange",
  UTILITY: "utility",
  DUTY: "duty",
  IDENTITY: "identity",
  ATTACHMENT: "attachment",
  TRUST: "trust",
  ANGER: "anger",
} as const;

function initial(target: ValueTarget): PersonalValue {
  return {
    target,
    exchange: null,
    utility: 0,
    attachment: 0,
    duty: 0,
    identity: 0,
    trust: 0,
    anger: 0,
    history: [],
  };
}

function compare(a: ValueTarget, b: ValueTarget) {
  if (a.kind === b.kind) return a.id - b.id;
  return a.kind < b.kind ? -1 : 1;
}

function lastingEmpathy(formation: VillageFormation, row: Experience) {
  if (row.axis !== "DUTY" || row.target.kind !== "PERSON") return 0;
  return formation.tracks.empathy.changes.findLast((step) => step.at <= row.at)?.after ?? 0;
}

function revise(
  prior: PersonalValue,
  row: Experience,
  stimulus: number,
  priorTrait: number,
): PersonalValue {
  const axis = KEYS[row.axis];
  const before = prior[axis];
  const durable = axis === "attachment" || axis === "identity" || axis === "duty";
  const aim = clampInt(stimulus + div(priorTrait, 10), 0, BP_SCALE);
  const start = before ?? 0;
  const after = durable ? start + div(aim - start, 4) : stimulus;
  const change = { ...row, before, stimulus, priorTrait, after };
  return { ...prior, [axis]: after, history: [...prior.history, change] };
}

function journal(ctx: VillageValueContext, rows: Experience[]): Valuation<PersonalValue[]> {
  const archive = parseVillageArchive(ctx.archive);
  if (!archive.ok) return err({ code: "INVALID_EVIDENCE" });
  const seen = new Set<number>();
  const targets = new Map<string, PersonalValue>();
  for (const row of rows.sort((a, b) => a.at - b.at || a.alias - b.alias)) {
    if (row.at < ctx.formation.since) return err({ code: "INVALID_EVIDENCE" });
    const stimulus = stimulusAt(archive.value, ctx.formation.resident, row);
    if (stimulus === null) return err({ code: "INVALID_EVIDENCE" });
    if (seen.has(row.cause)) return err({ code: "DUPLICATE_EXPERIENCE" });
    seen.add(row.cause);
    const key = row.target.kind + String(row.target.id);
    const prior = targets.get(key) ?? initial(row.target);
    targets.set(key, revise(prior, row, stimulus, lastingEmpathy(ctx.formation, row)));
  }
  return ok([...targets.values()].sort((a, b) => compare(a.target, b.target)));
}

/** Reconstruct valuations from personal receipts and lasting traits effective at each receipt.
 * Neither legal ownership nor another person's view is needed for this projection.
 */
export function villageValuesAt(
  ctx: VillageValueContext,
  raw: unknown,
  at: Instant,
): Valuation<VillageValues> {
  const parsed = personalSchema.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_VALUES" });
  const { resident, experiences } = parsed.data;
  if (
    ctx.formation.resident !== resident ||
    !Number.isSafeInteger(at) ||
    at < ctx.formation.since ||
    at > ctx.formation.at
  )
    return err({ code: "INVALID_VALUES" });
  const targets = journal(
    ctx,
    experiences.filter((row) => row.at <= at),
  );
  if (!targets.ok) return targets;
  return ok({ formatVersion: 1, resident, at, targets: targets.value });
}

/** Read a single remembered subject. An unobserved price is null, including after a sale. */
export function valueOfTarget(state: VillageValues, target: unknown): PersonalValue | null {
  const parsed = targetSchema.safeParse(target);
  if (!parsed.success) return null;
  return state.targets.find((row) => compare(row.target, parsed.data) === 0) ?? null;
}
