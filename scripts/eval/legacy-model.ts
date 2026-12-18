/** Versioned shapes of the frozen conversation reference (BASE-02). */
import { engineInputSchema, STREAMS } from "@ai-fantasy/engine";
import { z } from "zod";

const hashSchema = z.string().regex(/^[0-9a-f]{16}$/);
const sha256Schema = z.string().regex(/^[0-9a-f]{64}$/);
const streamWordsSchema = z.array(z.int().min(0).max(4294967295)).length(4);

const streamStateSchema = z.strictObject({
  generation: streamWordsSchema,
  setup: streamWordsSchema,
  turn: streamWordsSchema,
  choice: streamWordsSchema,
  signal: streamWordsSchema,
  perception: streamWordsSchema,
  resolution: streamWordsSchema,
  leave: streamWordsSchema,
});

/** The seeds and versions fixed by a recording. */
export const legacySeedSchema = z.strictObject({
  castSeed: z.int().min(0).max(4294967295),
  sceneSeed: z.int().min(0).max(4294967295),
});

/** The engine, presets and format versions of a recording. */
export const legacyVersionSchema = z.strictObject({
  formatVersion: z.literal(1),
  engineVersion: z.string().min(1),
  presetsVersion: z.string().min(1),
});

const evidenceSchema = z.looseObject({
  origin: z.int().min(0).nullable(),
  version: z.int().min(0),
  heardAt: z.int().min(0),
  heardFrom: z.int().min(0),
  offenders: z.array(z.int().min(0)),
  strength: z.int(),
});

const beliefSchema = z.looseObject({
  evidence: z.array(evidenceSchema).min(1),
  standing: z.enum(["DOUBT", "ACCEPTED"]),
  offenders: z.array(z.int().min(0)),
  strength: z.int(),
});

const memorySchema = z.looseObject({
  fact: z.int().min(0),
  perspective: z.enum(["DIRECT", "FRAGMENT", "SEEN", "TOLD"]),
  reportedBy: z.int().min(0).optional(),
  belief: beliefSchema.optional(),
  detailsFaded: z.literal(true).optional(),
  falseOffenders: z.array(z.int().min(0)).nullable().optional(),
});

const commitmentSchema = z.looseObject({
  offer: z.int().min(0),
  accepted: z.int().min(0),
  promisor: z.int().min(0),
  beneficiary: z.int().min(0),
  object: z.literal("PROMISE"),
  dueSlice: z.int().min(0),
  status: z.enum(["ACTIVE", "FULFILLED", "WITHDRAWN", "EXPIRED"]),
  resolved: z.int().min(0).nullable(),
});

const typedCommandSchema = z.strictObject({
  step: z.int().min(1),
  input: engineInputSchema.nullable(),
  tick: z.int().min(0),
});

const privateCopiesSchema = z.array(
  z.strictObject({ id: z.int().min(0), memories: z.array(memorySchema) }),
);

const commitmentsSchema = z.array(
  z.strictObject({ id: z.int().min(0), commitments: z.array(commitmentSchema) }),
);

/** The receipts produced by the frozen session reader for one recording. */
export const legacySessionReceiptSchema = z.strictObject({
  version: legacyVersionSchema,
  seeds: legacySeedSchema,
  steps: z.int().min(0),
  finalTick: z.int().min(0),
  typedCommands: z.array(typedCommandSchema),
  streams: z.strictObject({ initial: streamStateSchema, final: streamStateSchema }),
  receipts: z.strictObject({
    headerHash: hashSchema,
    worldHash: hashSchema,
    stepHashes: z.array(hashSchema),
    finalHash: hashSchema,
    privateCopies: privateCopiesSchema,
    commitments: commitmentsSchema,
  }),
});

/** A case receipt file: the frozen output of one reader. */
export const legacyReceiptFileSchema = z.strictObject({
  case: z.string().min(1),
  reader: z.string().min(1),
  tickSeconds: z.literal(5),
  receipt: legacySessionReceiptSchema,
});

const goldenSliceSchema = z.strictObject({
  slice: z.int().min(0),
  engineVersion: z.string().min(1),
  presetsVersion: z.string().min(1),
  worldHash: hashSchema,
  hash: hashSchema,
  steps: z.int().min(0),
  finalHash: hashSchema,
});

/** The receipts read from one symbolic golden transcript. */
export const legacyGoldenReceiptSchema = z.strictObject({
  slices: z.array(goldenSliceSchema).min(1),
});

const versionValueSchema = z.union([
  z.string(),
  z.number(),
  z.null(),
  z.array(z.union([z.string(), z.number()])),
]);

const inventoryEntrySchema = z.strictObject({
  path: z.string().min(1),
  kind: z.enum([
    "golden-scene",
    "golden-transcript",
    "engine-session-fixture",
    "engine-golden-fixture",
    "social-catalog",
    "social-openings",
    "social-observation",
    "social-benchmark",
    "decision-set",
    "decision-reference",
  ]),
  format: z.string().min(1),
  versions: z.record(z.string(), versionValueSchema),
  seeds: z.record(z.string(), versionValueSchema).optional(),
  sha256: sha256Schema,
  golden: legacyGoldenReceiptSchema.optional(),
  counts: z.record(z.string(), z.int().min(0)).optional(),
});

const referenceGroupSchema = z.strictObject({
  id: z.string().min(1),
  paths: z.array(z.string().min(1)).min(1),
  note: z.string().min(1),
  status: z.enum(["measured", "pending"]).optional(),
});

const themeSchema = z.enum([
  "manual",
  "recorded",
  "secret",
  "perspective",
  "retraction",
  "promise",
  "version",
  "previous-reader",
]);

const refusalSchema = z.strictObject({
  code: z.literal("ENGINE_VERSION"),
  recorded: z.string().min(1),
  current: z.string().min(1),
});

const caseSchema = z
  .strictObject({
    id: z.string().min(1),
    title: z.string().min(1),
    themes: z.array(themeSchema).min(1),
    supported: z.boolean(),
    reader: z.string().min(1),
    fixture: z.string().min(1),
    fixtureSha256: sha256Schema,
    receipt: z.string().min(1),
    receiptSha256: sha256Schema,
    version: legacyVersionSchema,
    seeds: legacySeedSchema,
    steps: z.int().min(0),
    finalTick: z.int().min(0),
    tickSeconds: z.literal(5),
    refusal: refusalSchema.optional(),
  })
  .refine((item) => item.supported || item.refusal !== undefined, {
    error: "unsupported case needs a refusal diagnostic",
  });

const toleranceSchema = z.strictObject({
  sameVersion: z.strictObject({
    stateHashPerStep: z.literal("exact"),
    finalHash: z.literal("exact"),
    typedCommands: z.literal("exact"),
    privateCopies: z.literal("exact"),
    streams: z.literal("exact"),
    tick: z.literal("exact"),
    presentation: z.literal("outside-hash"),
    aiCalls: z.literal("recorded-never-replayed"),
  }),
  otherVersion: z.strictObject({
    reading: z.literal("refuse-before-write"),
    stateTolerance: z.literal("none"),
    receipts: z.literal("independent-per-version"),
  }),
  stepVsTick: z.string().min(1),
});

const readerSchema = z.strictObject({
  id: z.string().min(1),
  format: z.string().min(1),
  status: z.enum(["supported", "frozen-previous"]),
  engineVersion: z.string().min(1),
  presetsVersion: z.string().min(1),
  cases: z.array(z.string().min(1)).min(1),
  refuses: z.array(z.string().min(1)),
});

/** The executable manifest in eval/legacy/manifest.json. */
export const legacyManifestSchema = z.strictObject({
  format: z.literal(1),
  task: z.literal("BASE-02"),
  date: z.literal("2026-12-18"),
  reference: z.strictObject({
    name: z.string().min(1),
    revision: z.string().min(1),
    engineVersion: z.string().min(1),
    presetsVersion: z.string().min(1),
    sessionFormatVersion: z.literal(1),
    campaignFormatVersion: z.literal(1),
    presentationFormatVersion: z.literal(1),
    streams: z.array(z.enum(STREAMS)),
    clock: z.strictObject({
      step: z.string().min(1),
      tickSeconds: z.literal(5),
    }),
  }),
  tolerance: toleranceSchema,
  versions: z.array(
    z.strictObject({
      engineVersion: z.string().min(1),
      presetsVersion: z.string().min(1),
      formatVersion: z.literal(1),
      status: z.enum(["supported", "frozen-previous"]),
      reader: z.string().min(1),
    }),
  ),
  readers: z.array(readerSchema),
  controls: z.array(referenceGroupSchema),
  exploratoryMetrics: z.array(referenceGroupSchema),
  cases: z.array(caseSchema),
  inventory: z.array(inventoryEntrySchema),
});

/** A diagnostic that preserves the first divergence. */
export interface LegacyDiagnostic {
  readonly code: string;
  readonly message: string;
  readonly recorded?: string | number | undefined;
  readonly current?: string | number | undefined;
  readonly step?: number | undefined;
  readonly expected?: string | undefined;
  readonly actual?: string | undefined;
  readonly field?: string | undefined;
  readonly path?: string | undefined;
}

/** The frozen manifest and its inferred types. */
export type LegacyManifest = z.infer<typeof legacyManifestSchema>;
export type LegacyManifestCase = z.infer<typeof caseSchema>;
export type LegacySessionReceipt = z.infer<typeof legacySessionReceiptSchema>;
export type LegacyReceiptFile = z.infer<typeof legacyReceiptFileSchema>;
export type LegacyGoldenReceipt = z.infer<typeof legacyGoldenReceiptSchema>;
