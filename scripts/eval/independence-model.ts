/** Versioned shapes of the preregistered independence control (BASE-05). */
import {
  CAMPAIGN_FORMAT_VERSION,
  ENGINE_VERSION,
  PRESETS_VERSION,
  SESSION_FORMAT_VERSION,
  STREAMS,
  TICK_SECONDS,
} from "@ai-fantasy/engine";
import { isDeepStrictEqual } from "node:util";
import { z } from "zod";

const seedSchema = z.int().min(0).max(4294967295);
const streamsSchema = z.enum(STREAMS);

const seedsSchema = z.strictObject({
  castSeed: seedSchema,
  sceneSeed: seedSchema,
});

const legacyCaseSchema = z.strictObject({
  id: z.literal("manual"),
  kind: z.literal("legacy-session"),
  fixture: z.string().min(1),
  receipt: z.string().min(1),
  seeds: seedsSchema,
});

const sceneCaseSchema = z.strictObject({
  id: z.literal("scene-05"),
  kind: z.literal("scene-continuation"),
  scene: z.string().min(1),
  golden: z.string().min(1),
  seeds: seedsSchema,
  nextSceneSeed: seedSchema,
});

const referenceSchema = z.strictObject({
  name: z.string().min(1),
  revision: z.string().min(1),
  engineVersion: z.string().min(1),
  presetsVersion: z.string().min(1),
  sessionFormatVersion: z.literal(1),
  campaignFormatVersion: z.literal(1),
  presentationFormatVersion: z.literal(1),
  streams: z.array(streamsSchema),
  clock: z.strictObject({ tickSeconds: z.literal(5) }),
});

const controlsSchema = z.strictObject({
  modelPorts: z.literal("fail-if-consulted"),
  narrator: z.literal("swap-fakes-during-replay"),
  caption: z.literal("reject-as-action"),
  providerKey: z.array(z.enum(["absent", "imposed"])).min(1),
  observer: z.strictObject({
    modes: z.array(z.enum(["absent", "active", "failing"])).min(1),
    frequencies: z.array(z.int().min(1)).min(1),
  }),
});

const metricsSchema = z.strictObject({
  modelCalls: z.strictObject({
    expected: z.literal(0),
    scope: z.array(z.enum(["creation", "evolution", "reproduction", "write"])).min(1),
  }),
  comparison: z.strictObject({
    hashes: z.literal("exact"),
    logicalAgenda: z.literal("exact"),
    nextDraw: z.literal("exact"),
  }),
  legacyRecordings: z.literal("accepted"),
  forbiddenDependency: z.literal("detected"),
});

/** The executable manifest in eval/independence/manifest.json. */
export const independenceManifestSchema = z.strictObject({
  format: z.literal(1),
  task: z.literal("BASE-05"),
  date: z.literal("2026-12-18"),
  reference: referenceSchema,
  cases: z.array(z.discriminatedUnion("kind", [legacyCaseSchema, sceneCaseSchema])).min(1),
  controls: controlsSchema,
  metrics: metricsSchema,
});

/** The frozen manifest and its inferred types. */
export type IndependenceManifest = z.infer<typeof independenceManifestSchema>;
export type IndependenceCase = IndependenceManifest["cases"][number];
export type LegacySessionCase = Extract<IndependenceCase, { readonly kind: "legacy-session" }>;
export type SceneContinuationCase = Extract<
  IndependenceCase,
  { readonly kind: "scene-continuation" }
>;
export type ObserverMode = IndependenceManifest["controls"]["observer"]["modes"][number];

/** One way the passive reader may be configured. */
export interface ObserverConfig {
  readonly mode: ObserverMode;
  readonly frequency: number;
}

/**
 * The fields compared between an outbound trajectory and its return (replay or
 * reconstruction): the chain of state hashes, the canonical logical agenda and
 * the next draws. Presentation, prose and cache are outside the signature.
 */
export interface TrajectorySignature {
  readonly hashes: readonly string[];
  readonly agenda: string;
  readonly nextDraw: string;
}

/** The first differing field of two trajectory signatures. */
export interface TrajectoryDifference {
  readonly field: "hashes" | "agenda" | "nextDraw";
  readonly message: string;
}

function differs(actual: number, expected: number): boolean {
  return actual !== expected;
}

/** Fields where the manifest's fixed reference differs from the current engine. */
export function referenceMismatches(manifest: IndependenceManifest): string[] {
  const mismatches: string[] = [];
  if (manifest.reference.engineVersion !== ENGINE_VERSION) mismatches.push("engineVersion");
  if (manifest.reference.presetsVersion !== PRESETS_VERSION) mismatches.push("presetsVersion");
  if (differs(manifest.reference.sessionFormatVersion, SESSION_FORMAT_VERSION)) {
    mismatches.push("sessionFormatVersion");
  }
  if (differs(manifest.reference.campaignFormatVersion, CAMPAIGN_FORMAT_VERSION)) {
    mismatches.push("campaignFormatVersion");
  }
  if (!isDeepStrictEqual(manifest.reference.streams, [...STREAMS])) mismatches.push("streams");
  if (differs(manifest.reference.clock.tickSeconds, TICK_SECONDS)) mismatches.push("tickSeconds");
  return mismatches;
}
