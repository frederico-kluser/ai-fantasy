/** Validation of persisted continuity and the next slice's settings (overview §3.2 and §8). */
import { z } from "zod";

import { DIRECTED_DRIVE_IDS, isDirected } from "../character/drives.ts";
import { MAX_COMMITMENTS } from "../character/commitments.ts";
import { MEMORIES_MAX, MEMORY_IMPORTANCE } from "../domain/constants.ts";
import { CAST_MAX } from "../generation/input.ts";
import { BOND_AXIS_IDS, BOND_LABEL_IDS } from "../presets/bonds.ts";
import { DAY_STATE_IDS } from "../presets/day-states.ts";
import { DRIVE_IDS } from "../presets/drives.ts";
import { EMOTION_IDS } from "../presets/emotions.ts";
import { HISTORY_EVENT_IDS } from "../presets/history-events.ts";
import { bipolarSchema, bpSchema, type DeepReadonly } from "../presets/primitives.ts";
import { ASSOCIATION_TAG_IDS } from "../presets/tags.ts";
import { APTITUDE_IDS, TRAIT_IDS } from "../presets/traits.ts";
import { BANDS } from "../acts/requests.ts";
import { actLabelSchema, characterIdSchema, factIdSchema, thingIdSchema } from "../scene/input.ts";
import { sceneSettings, seedSchema } from "../scene/setup.ts";
import type { CampaignCharacter } from "./character.ts";

/** The version of the engine-owned campaign document. */
export const CAMPAIGN_FORMAT_VERSION = 1;

const counter = z.int().min(0);
const traits = z.record(z.enum(TRAIT_IDS), bipolarSchema);
const directedDeficit = z.strictObject({ target: characterIdSchema, deficit: bpSchema });

const drives = z.strictObject({
  weights: z.record(z.enum(DRIVE_IDS), bpSchema),
  deficits: z.record(z.enum(DRIVE_IDS.filter((id) => !isDirected(id))), bpSchema),
  directed: z.record(z.enum(DIRECTED_DRIVE_IDS), z.array(directedDeficit)),
});

const association = z.strictObject({
  subject: z.discriminatedUnion("kind", [
    z.strictObject({ kind: z.literal("TAG"), tag: z.enum(ASSOCIATION_TAG_IDS) }),
    z.strictObject({ kind: z.literal("THING"), thing: thingIdSchema }),
    z.strictObject({ kind: z.literal("PERSON"), person: characterIdSchema }),
  ]),
  valence: bipolarSchema,
});

const bond = z.strictObject({
  target: characterIdSchema,
  axes: z.record(z.enum(BOND_AXIS_IDS), bpSchema),
  labels: z.array(z.enum(BOND_LABEL_IDS)),
});

const claim = z
  .strictObject({
    origin: characterIdSchema.nullable(),
    version: factIdSchema,
    heardFrom: characterIdSchema,
    heardAt: factIdSchema,
    offenders: z.array(characterIdSchema).max(CAST_MAX).refine(increasing),
    strength: bpSchema,
  })
  .refine(({ version, heardAt }) => version <= heardAt);

const belief = z.strictObject({
  evidence: z
    .array(claim)
    .min(1)
    .max(8)
    .refine((list) => {
      if (list.length === 1) return true;
      return increasing(list.map(({ origin }) => (origin ?? -1) + 1));
    }),
  standing: z.enum(["DOUBT", "ACCEPTED"]),
  offenders: z.array(characterIdSchema).max(CAST_MAX).refine(increasing),
  strength: bpSchema,
});

const memory = z
  .strictObject({
    fact: factIdSchema,
    perspective: z.enum(["DIRECT", "FRAGMENT", "SEEN", "TOLD"]),
    fidelity: bpSchema,
    peakFidelity: bpSchema,
    importance: bpSchema.refine((value) => value >= MEMORY_IMPORTANCE),
    falseOffenders: z.array(characterIdSchema).nullable(),
    reportedBy: characterIdSchema.optional(),
    belief: belief.optional(),
    detailsFaded: z.literal(true).optional(),
  })
  .refine((copy) => copy.fidelity <= copy.peakFidelity)
  .refine(
    (copy) =>
      copy.perspective === "TOLD" || (copy.reportedBy === undefined && copy.belief === undefined),
  )
  .refine(
    (copy) =>
      copy.detailsFaded !== true || (copy.falseOffenders === null && copy.belief === undefined),
  )
  .transform(({ reportedBy, belief: ownBelief, detailsFaded, ...copy }) => ({
    ...copy,
    ...(reportedBy === undefined ? {} : { reportedBy }),
    ...(ownBelief === undefined ? {} : { belief: ownBelief }),
    ...(detailsFaded === undefined ? {} : { detailsFaded }),
  }));

function increasing(values: readonly number[]): boolean {
  return values.every((value, index) => value > (values[index - 1] ?? -1));
}

const evidence = z.strictObject({
  acts: z.int().min(1),
  slices: z.array(counter).min(1).refine(increasing),
});

const commitment = z
  .strictObject({
    offer: factIdSchema,
    accepted: factIdSchema,
    promisor: characterIdSchema,
    beneficiary: characterIdSchema,
    object: z.literal("PROMISE"),
    dueSlice: counter,
    status: z.enum(["ACTIVE", "FULFILLED", "WITHDRAWN", "EXPIRED"]),
    resolved: factIdSchema.nullable(),
  })
  .refine(
    ({ offer, accepted, promisor, beneficiary, resolved, status }) =>
      offer < accepted &&
      promisor !== beneficiary &&
      (status === "ACTIVE" || status === "EXPIRED"
        ? resolved === null
        : resolved !== null && resolved > accepted),
  );

const campaignCharacter: z.ZodType<CampaignCharacter> = z
  .strictObject({
    id: characterIdSchema,
    traits,
    tendencies: traits,
    crystallization: z.partialRecord(z.enum(TRAIT_IDS), evidence),
    aptitudes: z.record(z.enum(APTITUDE_IDS), bpSchema),
    baselineShifts: z.record(z.enum(EMOTION_IDS), bipolarSchema),
    drives,
    bonds: z.array(bond).refine((list) => increasing(list.map(({ target }) => target))),
    associations: z.array(association),
    memories: z
      .array(memory)
      .max(MEMORIES_MAX)
      .refine((list) => increasing(list.map(({ fact }) => fact))),
    historyApplied: z.array(factIdSchema).refine(increasing),
    commitments: z
      .array(commitment)
      .max(MAX_COMMITMENTS)
      .refine((list) => increasing(list.map(({ accepted }) => accepted)))
      .optional(),
  })
  .refine(
    ({ id, commitments }) =>
      commitments?.every(({ promisor, beneficiary }) => id === promisor || id === beneficiary) ??
      true,
  )
  .transform(({ commitments, ...person }) =>
    commitments === undefined ? person : { ...person, commitments },
  );

const factFields = {
  id: factIdSchema,
  author: characterIdSchema,
  offenders: z.array(characterIdSchema).refine(increasing),
  secret: z.boolean(),
};

const fact = z.discriminatedUnion("kind", [
  z.strictObject({
    kind: z.literal("HISTORY"),
    ...factFields,
    event: z.enum(HISTORY_EVENT_IDS),
    subject: characterIdSchema,
  }),
  z.strictObject({
    kind: z.literal("ACT"),
    ...factFields,
    tick: counter,
    label: actLabelSchema,
    band: z.enum(BANDS).nullable(),
  }),
]);

const campaignData = z.strictObject({
  formatVersion: z.literal(CAMPAIGN_FORMAT_VERSION),
  castSeed: seedSchema,
  nextSlice: z.int().positive(),
  nextFact: factIdSchema,
  characters: z.array(campaignCharacter).min(1).max(CAST_MAX),
  facts: z.array(fact).refine((list) => increasing(list.map(({ id }) => id))),
});

type CampaignData = z.output<typeof campaignData>;

function knownCommitments(
  character: CampaignCharacter,
  known: ReadonlySet<z.output<typeof factIdSchema>>,
  castSize: number,
): boolean {
  return (
    character.commitments?.every(
      (record) =>
        record.promisor < castSize &&
        record.beneficiary < castSize &&
        known.has(record.offer) &&
        known.has(record.accepted) &&
        (record.resolved === null || known.has(record.resolved)),
    ) ?? true
  );
}

function coherent(campaign: CampaignData): boolean {
  const { characters, facts, nextFact, nextSlice } = campaign;
  const known = new Set(facts.map(({ id }) => id));
  return (
    (facts.at(-1)?.id ?? -1) < nextFact &&
    characters.every(
      (character, id) =>
        character.id === id &&
        character.memories.every((copy) => known.has(copy.fact)) &&
        knownCommitments(character, known, characters.length) &&
        Object.values(character.crystallization).every(
          (each) => (each.slices.at(-1) ?? -1) < nextSlice,
        ),
    )
  );
}

/** The strict shape of a saved campaign, shared by reopening and replay. */
export const campaignSchema = campaignData.refine(coherent, {
  error: "inconsistent character ids, memories, or continuity counters",
});

/** The continuing cast and remembered facts after a gap (simulation-model §14). */
export type CampaignState = DeepReadonly<z.output<typeof campaignSchema>>;

/** Interval of whole, nonnegative hours and explicit groups that stayed together. */
export const timeGapSchema = z.strictObject({
  hours: counter,
  together: z.array(z.array(characterIdSchema).max(CAST_MAX)),
});

/** Input to the deterministic passage of time between slices. */
export type TimeGap = DeepReadonly<z.input<typeof timeGapSchema>>;

/** Setting and participating characters of a continuing slice. */
export const sliceSetupSchema = z.strictObject({
  ...sceneSettings,
  participants: z.array(characterIdSchema).min(1).max(CAST_MAX).optional(),
  dayStates: z
    .array(z.enum(DAY_STATE_IDS))
    .max(CAST_MAX)
    .default(() => []),
});

/** Options a caller supplies for the next slice, with optional defaults. */
export type SliceSetup = DeepReadonly<z.input<typeof sliceSetupSchema>>;

/** What a continuation records in its JSONL header to open and replay independently. */
export const continuationSetupSchema = z.strictObject({
  kind: z.literal("CONTINUATION"),
  campaign: campaignSchema,
  slice: sliceSetupSchema,
  sceneSeed: seedSchema,
});

/** A validated starting point of a continuation. */
export type ContinuationSetup = DeepReadonly<z.output<typeof continuationSetupSchema>>;
