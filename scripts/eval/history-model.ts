/** Versioned shapes of the historical harmonization manifest (HIS-02). */
import { z } from "zod";

/** Protocol version shared by the manifest and its converters. */
export const HARMONIZATION_PROTOCOL = "historical-harmonization-v1";

/** Scale blocks stay separate: village, nation (including power and conflicts) and planet. */
export const SCALE_BLOCKS = ["village", "nation", "planet"] as const;

/** Roles of each partition; the reserve is sealed until its own validation task. */
export const PARTITION_ROLES = ["calibration", "validation", "reserve"] as const;

/** Absence labels of BASE-04 §2.2; `observed-zero` is a value, never a missing code. */
export const ABSENCE_TYPES = [
  "observed",
  "observed-zero",
  "gap",
  "under-registration",
  "structural-absence",
  "incompatible-universe",
  "inferred",
  "censored",
  "suppressed",
  "exposure-zero",
] as const;

/** Sources catalogued by HIS-01. */
export const HISTORY_SOURCES = [
  "S-01",
  "S-02",
  "S-03",
  "S-04",
  "S-05",
  "S-06",
  "S-07",
  "S-08",
  "S-09",
  "S-10",
] as const;

/** Variables catalogued by HIS-01; every one gets an observation mask. */
export const HISTORY_VARIABLES = [
  "INV-01",
  "INV-02",
  "INV-03",
  "INV-04",
  "INV-05",
  "INV-EX1",
  "POP-01",
  "POP-02",
  "POP-03",
  "POP-04",
  "POP-05",
  "POP-06",
  "POP-07",
  "POP-08",
  "POP-09",
  "POP-10",
  "POP-11",
  "POP-12",
  "POP-13",
  "POP-14",
  "POP-15",
  "POP-16",
  "POP-17",
  "POP-18",
  "POP-19",
  "WORK-01",
  "WORK-02",
  "WORK-03",
  "WORK-04",
  "WORK-05",
  "WORK-06",
  "WORK-07",
  "ECON-01",
  "ECON-02",
  "POL-01",
  "POL-02",
  "POL-03",
  "POL-04",
  "POL-05",
  "POL-06",
  "POL-07",
  "POL-08",
  "POL-09",
] as const;

/** Version of every converter recorded in the manifest. */
export const CONVERTER_VERSIONS = [
  { id: "region-alias", version: "1" },
  { id: "age-band", version: "1" },
  { id: "money-deflator", version: "1" },
  { id: "observation-mask", version: "1" },
  { id: "partition-manifest", version: "1" },
] as const;

const sourceIdSchema = z.string().regex(/^S-\d{2}$/);
const permissionSchema = z.enum(["P1", "P2", "P3", "P4", "P5", "P6", "P7"]);
const absenceSchema = z.enum(ABSENCE_TYPES);
const scaleBlockSchema = z.enum(SCALE_BLOCKS);
const partitionRoleSchema = z.enum(PARTITION_ROLES);

/** Absence label of one observation. */
export type AbsenceType = z.output<typeof absenceSchema>;
/** Scale block of a source or group. */
export type ScaleBlock = z.output<typeof scaleBlockSchema>;
/** Partition role of a group. */
export type PartitionRole = z.output<typeof partitionRoleSchema>;

const periodSchema = z.strictObject({
  id: z.string().min(1),
  sourceId: sourceIdSchema,
  basis: z.enum([
    "census-date",
    "occurrence-year",
    "inventory-window",
    "reference-week",
    "base-year",
    "series-window",
    "cohort-window",
    "polity-period",
    "release",
  ]),
  coverage: z.string().min(1),
  reference: z.string().min(1),
  note: z.string().min(1),
});

const ageBandSchema = z.strictObject({
  id: z.string().min(1),
  min: z.number().int().nonnegative(),
  max: z.number().int().nonnegative().nullable(),
  note: z.string().min(1),
});

const workCategoryIdSchema = z.enum([
  "formal-bond",
  "formal-remuneration",
  "occupation-declared",
  "paid-hours",
  "informal-work",
  "unpaid-domestic",
  "unpaid-care",
  "own-consumption",
  "volunteer",
]);

const workCategorySchema = z.strictObject({
  id: workCategoryIdSchema,
  label: z.string().min(1),
  definition: z.string().min(1),
  unit: z.string().min(1),
  sources: z.array(sourceIdSchema),
  variables: z.array(z.string().min(1)),
  coverage: z.string().min(1),
  rule: z.string().min(1),
});

const placeAliasSchema = z.strictObject({
  canonical: z.string().min(1),
  names: z.array(z.string().min(1)).min(1),
  scope: z.string().min(1),
  synthetic: z.boolean(),
  note: z.string().min(1),
});

const deflatorSchema = z.strictObject({
  id: z.string().min(1),
  sourceId: z.string().min(1),
  version: z.string().min(1),
  currency: z.string().min(1),
  fromPriceBase: z.string().min(1),
  toPriceBase: z.string().min(1),
  numerator: z.number().positive(),
  denominator: z.number().positive(),
  synthetic: z.boolean(),
  note: z.string().min(1),
});

const exclusionSchema = z.strictObject({
  reason: z.string().min(1),
  alternative: z.string().min(1),
});

const ageCutSchema = z.strictObject({
  from: z.number().int().nonnegative().nullable(),
  to: z.number().int().nonnegative().nullable(),
  note: z.string().min(1),
});

const sourceMaskSchema = z.strictObject({
  sourceId: sourceIdSchema,
  sourceVersion: z.string().min(1),
  scale: scaleBlockSchema,
  usageRights: z.array(permissionSchema).min(1),
  periodIds: z.array(z.string().min(1)).min(1),
  coverage: z.string().min(1),
  universe: z.string().min(1),
  observationRule: z.string().min(1),
  uncertainty: z.string().min(1),
  redistribution: z.string().min(1),
  missingTypes: z.array(absenceSchema).min(1),
  exclusions: z.array(exclusionSchema).min(1),
});

const variableMaskSchema = z.strictObject({
  variableId: z.string().min(1),
  sourceId: sourceIdSchema,
  description: z.string().min(1),
  unit: z.string().min(1),
  exposure: z.string().min(1),
  evidence: z.enum(["observation", "approximation"]),
  workCategory: workCategoryIdSchema.nullable(),
  age: ageCutSchema,
  rule: z.string().min(1).optional(),
  exclusions: z.array(exclusionSchema),
});

const partitionSchema = z.strictObject({
  role: partitionRoleSchema,
  sealed: z.boolean(),
  note: z.string().min(1),
});

const blockSchema = z.strictObject({
  scale: scaleBlockSchema,
  description: z.string().min(1),
  partitions: z.array(partitionSchema).length(3),
});

const groupSchema = z.strictObject({
  id: z.string().min(1),
  family: z.string().min(1),
  sample: z.string().min(1),
  block: scaleBlockSchema,
  partition: partitionRoleSchema,
  sources: z.array(sourceIdSchema).min(1),
  places: z.array(z.string().min(1)).min(1),
  periodIds: z.array(z.string().min(1)).min(1),
  variables: z.array(z.string().min(1)).min(1),
  editions: z.array(z.string().min(1)),
  derivatives: z.array(z.string().min(1)),
  note: z.string().min(1),
});

/** Money value with its currency and price base; comparability requires a documented deflator. */
export const moneyValueSchema = z.strictObject({
  id: z.string().min(1),
  amount: z.number(),
  currency: z.string().min(1),
  priceBase: z.string().min(1),
  year: z.number().int(),
  synthetic: z.boolean(),
});

/** Observation before applying its variable mask. */
export const rawObservationSchema = z.strictObject({
  id: z.string().min(1),
  variableId: z.string().min(1),
  sourceId: sourceIdSchema,
  sourceVersion: z.string().min(1),
  unit: z.string().min(1),
  place: z.string().min(1),
  periodId: z.string().min(1),
  absence: absenceSchema,
  value: z.number().nullable(),
  exposure: z.number().nonnegative().nullable(),
  exclusionReason: z.string().min(1).optional(),
  synthetic: z.boolean(),
});

/** Machine-readable manifest of masks, converter versions and sealed partitions. */
export const harmonizationManifestSchema = z.strictObject({
  protocol: z.literal(HARMONIZATION_PROTOCOL),
  version: z.literal(1),
  date: z.iso.date(),
  activeRules: z.literal(false),
  calibration: z.literal("not-run"),
  converters: z.array(z.strictObject({ id: z.string().min(1), version: z.string().min(1) })),
  periods: z.array(periodSchema).min(1),
  ageBands: z.array(ageBandSchema).min(1),
  workCategories: z.array(workCategorySchema).min(1),
  placeAliases: z.array(placeAliasSchema).min(1),
  deflators: z.array(deflatorSchema),
  sourceMasks: z.array(sourceMaskSchema).min(1),
  variableMasks: z.array(variableMaskSchema).min(1),
  blocks: z.array(blockSchema).length(3),
  groups: z.array(groupSchema).min(1),
  examples: z.strictObject({
    deflators: z.array(deflatorSchema),
    money: z.array(moneyValueSchema),
    observations: z.array(rawObservationSchema),
  }),
});

/** Parsed harmonization manifest. */
export type HarmonizationManifest = z.output<typeof harmonizationManifestSchema>;
/** Parsed raw observation. */
export type RawObservation = z.output<typeof rawObservationSchema>;
/** Parsed money observation. */
export type MoneyValue = z.output<typeof moneyValueSchema>;
/** Parsed deflator. */
export type Deflator = z.output<typeof deflatorSchema>;
/** Parsed variable mask. */
export type VariableMask = z.output<typeof variableMaskSchema>;
/** Parsed source mask. */
export type SourceMask = z.output<typeof sourceMaskSchema>;
/** Parsed partition group. */
export type Group = z.output<typeof groupSchema>;

function valueIssue(observation: RawObservation): string | null {
  const { absence, value } = observation;
  if (absence === "observed" || absence === "inferred") {
    return value === null ? "observação valiosa exige valor numérico" : null;
  }
  if (absence === "observed-zero") {
    return value === 0 ? null : "zero observado exige valor 0";
  }
  return value === null ? null : `ausência ${absence} deve ter valor nulo`;
}

function exposureIssue(observation: RawObservation): string | null {
  if (observation.absence === "observed-zero") {
    return observation.exposure !== null && observation.exposure > 0
      ? null
      : "zero observado exige exposição maior que zero";
  }
  if (observation.absence === "exposure-zero") {
    return observation.exposure === 0 ? null : "exposição zero exige exposição igual a zero";
  }
  return null;
}

function exclusionIssue(observation: RawObservation): string | null {
  const requiresReason =
    observation.absence === "structural-absence" || observation.absence === "incompatible-universe";
  return requiresReason && observation.exclusionReason === undefined
    ? `ausência ${observation.absence} exige motivo de exclusão`
    : null;
}

/**
 * Checks the invariant that a missing label never carries a numeric value:
 * only observed, observed-zero and inferred observations have a value.
 */
export function observationIssue(observation: RawObservation): string | null {
  return valueIssue(observation) ?? exposureIssue(observation) ?? exclusionIssue(observation);
}
