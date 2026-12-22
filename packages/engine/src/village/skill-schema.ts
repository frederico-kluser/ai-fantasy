/** Authenticated opportunities and personal skill projections for MEN-07 (ADR 0085). */
import { z } from "zod";
import type { DeepReadonly } from "../presets/primitives.ts";
import type { VillageEpisodeIndex } from "./episodes.ts";
import type { VillageFormation } from "./formation.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { VillageLedger } from "./ledger.ts";
import { method, planning } from "./plan-schema.ts";
import type { VillageVisits } from "./visits.ts";

const id = z.uint32();
const positive = id.positive();
const quality = id.max(10000);
const technique = z.strictObject({
  id: positive,
  steps: z.array(positive).min(1).max(8),
  seconds: positive.max(3600),
  tool: id.nullable(),
  material: id,
  amount: positive,
  retention: positive.max(31536000),
  prerequisites: z.array(positive).max(16),
});
const part = z.strictObject({ index: positive.max(8), understood: positive });
const witness = z.strictObject({
  student: id,
  meeting: id,
  parts: z.array(part).min(1).max(8),
  quality,
});
const header = { id: positive, at: id, actor: id };
const record = { ...header, technique: positive };
const attempt = z.strictObject({
  ...record,
  kind: z.enum(["IMITATE", "PRACTICE", "USE"]),
  account: id,
  quality,
  observers: z.array(witness).max(32),
});
const teach = witness.extend({ ...record, kind: z.literal("TEACH") });
const read = part.extend({ ...record, kind: z.literal("READ"), alias: positive, quality });
const event = z.discriminatedUnion("kind", [
  attempt,
  teach,
  read,
  z.strictObject({ ...header, kind: z.literal("LEAVE") }),
]);
export const journal = z.strictObject({
  formatVersion: z.literal(1),
  at: id,
  catalog: z.array(technique).min(1).max(128),
  events: z.array(event).max(4096),
});

const offer = method.omit({ owner: true, learnedAt: true, cause: true });
export const learned = planning.extend({ actions: z.array(offer).max(6) });
export type SkillInput = z.output<typeof journal>;
export type Technique = z.output<typeof technique>;
export type Event = z.output<typeof event>;
export type Copy = z.output<typeof part>;
export type Student = z.output<typeof witness>;
export type Read = z.output<typeof read>;
export type Teaching = z.output<typeof teach>;
export type Trial = z.output<typeof attempt>;
export type MethodOffer = z.output<typeof offer>;

/** One bounded scenario over a validated opening and a closed opportunity schedule. */
export type VillageSkillRequest = z.input<typeof journal>;
/** Personal offers without the learning proofs, which come only from the repertoire. */
export type VillageLearnedPlanRequest = z.input<typeof learned>;
/** The coordinator supplies matching revisions, including authorizations and initial balances. */
export interface VillageSkillContext {
  readonly foundation: VillageFoundation;
  readonly visits: VillageVisits;
  readonly ledger: VillageLedger;
  readonly episodes: Pick<VillageEpisodeIndex, "read">;
  readonly formations: readonly VillageFormation[];
}

export interface Exposure extends Copy {
  via: "READ" | "SEEN" | "TAUGHT";
  by: number | null;
  source: number;
  receivedAt: number;
  at: number;
  quality: number;
  meeting: number | null;
  alias: number | null;
  observed: number;
  expiresAt: number;
}
export interface Exercise {
  kind: Trial["kind"];
  operation: number;
  at: number;
  quality: number;
  correct: boolean;
  sources: number[];
  before: number;
  after: number;
}
export interface Note {
  id: number;
  history: Exposure[];
  parts: Exposure[];
  attempts: Exercise[];
  learnedAt: number | null;
  cause: number | null;
  lastUse: number | null;
  dexterity: number;
}
export type Mastery = "PARTIAL" | "READY" | "KNOWN" | "LOST" | "BLOCKED";
interface Capability extends Note {
  status: Mastery;
  canTeach: boolean;
  tool: number | null;
}

/** Personal record. Other residents' scores, schedules, hidden gestures and plans stay outside. */
export type VillageRepertoire = DeepReadonly<{
  formatVersion: 1;
  at: number;
  resident: number;
  active: boolean;
  skills: Capability[];
}>;

export type Refusal =
  | "LEFT"
  | "NO_CONTACT"
  | "BUSY"
  | "ABSENT"
  | "UNQUALIFIED"
  | "PREREQUISITE"
  | "INCOMPLETE"
  | "TOOL"
  | "ACCOUNT"
  | "MATERIAL";
export interface Receipt {
  event: number;
  kind: Event["kind"];
  actor: number;
  at: number;
  reason: Refusal | null;
  seconds: number;
  material: number;
  units: number;
  correct: boolean | null;
  audience: number[];
}

/** Publish the replay and the resulting ledger together, retaining receipts only in the coordinator. */
export interface VillageSkillReplay {
  readonly formatVersion: 1;
  readonly at: number;
  readonly ledger: VillageLedger;
  readonly people: readonly VillageRepertoire[];
  readonly receipts: DeepReadonly<Receipt[]>;
}
export interface VillageSkillError {
  readonly code: "INVALID_SKILLS" | "INVALID_CONTEXT" | "INVALID_SOURCE" | "INVALID_LEDGER";
}
export interface Learner {
  formation: VillageFormation;
  active: boolean;
  until: number;
  seen: Set<number>;
  notes: Map<number, Note>;
}
export interface Workshop {
  context: VillageSkillContext;
  ledger: VillageLedger;
  people: Map<number, Learner>;
  methods: Map<number, Technique>;
}
export interface Session {
  world: Workshop;
  person: Learner;
  method: Technique;
}
