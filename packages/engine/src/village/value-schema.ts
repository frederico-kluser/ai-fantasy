/** Private appraisals and candidate benefits (PSI-05, ADR 0065). */
import { z } from "zod";
import type { Result } from "../domain/result.ts";
import { BP_SCALE } from "../domain/math.ts";
import type { Instant } from "./calendar.ts";
import type { VillageFormation } from "./formation.ts";
import type { ResidentId } from "./ids.ts";

const integer = z.uint32().transform((n) => n + 0);
const bp = z
  .int()
  .min(0)
  .max(BP_SCALE)
  .transform((n) => n + 0);
const instant = integer.transform((n) => n as Instant);
const resident = integer.transform((n) => n as ResidentId);
export const targetSchema = z.strictObject({
  kind: z.enum(["PERSON", "OBJECT", "IDEAL", "HOME"]),
  id: integer,
});
const axis = z.enum(["EXCHANGE", "UTILITY", "ATTACHMENT", "DUTY", "IDENTITY", "TRUST", "ANGER"]);
const appraisal = z.strictObject({
  at: instant,
  alias: z.int().positive(),
  axis,
  target: targetSchema,
  cause: integer,
});

export const personalSchema = z.strictObject({
  formatVersion: z.literal(1),
  resident,
  experiences: z.array(appraisal),
});
const dimension = z.enum([
  "FOOD",
  "REST",
  "WATER",
  "SHELTER",
  "PRIVACY",
  "STABILITY",
  "AUTONOMY",
  "PRESTIGE",
  "CARE",
  "COMPANY",
  "LEISURE",
  "SKILL",
  "IDENTITY",
]);
const benefit = z.strictObject({
  beneficiary: resident,
  dimension,
  cause: integer,
  before: bp,
  after: bp,
  weight: bp,
});
const commitment = z.strictObject({ cause: integer, broken: z.boolean(), cost: integer });
export const benefitSchema = z
  .strictObject({
    formatVersion: z.literal(1),
    from: instant,
    until: instant,
    available: z.boolean(),
    lowerDeficit: bp,
    floor: bp,
    curve: z.enum(["LINEAR", "SQUARED"]),
    cost: integer,
    promise: commitment.nullable(),
    benefits: z.array(benefit).max(4096),
  })
  .refine((value) => value.from < value.until);

export type Experience = z.output<typeof appraisal>;
export type Benefit = z.output<typeof benefit>;
export type Policy = z.output<typeof benefitSchema>;
export type ValueTarget = z.output<typeof targetSchema>;
export type VillageValueRequest = z.input<typeof personalSchema>;
export type VillageBenefitRequest = z.input<typeof benefitSchema>;

/** Only the requested resident's formation and receipts may support a change. */
export interface VillageValueContext {
  readonly formation: VillageFormation;
  readonly archive: unknown;
}

export interface ValueChange extends Experience {
  readonly priorTrait: number;
  readonly stimulus: number;
  readonly before: number | null;
  readonly after: number;
}

export interface PersonalValue {
  readonly target: ValueTarget;
  readonly exchange: number | null;
  readonly utility: number;
  readonly attachment: number;
  readonly duty: number;
  readonly identity: number;
  readonly trust: number;
  readonly anger: number;
  readonly history: readonly ValueChange[];
}

export interface VillageValues {
  readonly formatVersion: 1;
  readonly resident: ResidentId;
  readonly at: Instant;
  readonly targets: readonly PersonalValue[];
}

/** All causes in one beneficiary and dimension share a horizon and opening deficit. */
export interface BenefitLine extends Omit<Benefit, "cause"> {
  readonly causes: readonly number[];
  readonly raw: number;
  readonly retained: number;
  readonly points: number;
}

export interface BenefitScore {
  readonly from: Instant;
  readonly until: Instant;
  readonly lines: readonly BenefitLine[];
  readonly duplicates: number;
  readonly cost: number;
  readonly promiseCause: number | null;
  readonly promiseCost: number;
  readonly total: number;
}

export interface PersonalValueError {
  readonly code:
    | "INVALID_VALUES"
    | "INVALID_EVIDENCE"
    | "DUPLICATE_EXPERIENCE"
    | "INVALID_BENEFIT"
    | "BENEFIT_CONFLICT"
    | "UNAVAILABLE";
}
export type Valuation<T> = Result<T, PersonalValueError>;
