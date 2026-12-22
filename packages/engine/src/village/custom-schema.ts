/** The v1 custom journal describes opportunities. Only the engine resolves the response. */
import { z } from "zod";
import type { DeepReadonly } from "../presets/primitives.ts";
import type { VillageFamily } from "./family.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { ResidentId } from "./ids.ts";
import type { VillageRelationship } from "./relationships.ts";
import type { VillageRepertoire, VillageSkillReplay } from "./skills.ts";
import type { VillageVisits } from "./visits.ts";

const key = z.uint32();
const positive = key.positive();
const practice = z.strictObject({
  id: positive,
  kind: z.enum(["GESTURE", "RECONCILE"]),
  technique: positive,
  index: positive.max(8),
  gesture: positive,
});
const interval = { id: positive, group: positive, until: key.nullable() };
const membership = z.strictObject({ ...interval, resident: key, from: key });
const norm = z.strictObject({
  ...interval,
  practice: positive,
  founder: key,
  since: key,
  expected: z.enum(["DO", "REFUSE"]),
});
const occasion = z.strictObject({
  id: positive,
  at: key,
  practice: positive,
  meeting: key,
  other: key.nullable(),
});
export const journal = z.strictObject({
  formatVersion: z.literal(1),
  resident: key.transform((n) => n as ResidentId),
  practices: z.array(practice).min(1).max(64),
  memberships: z.array(membership).max(512),
  norms: z.array(norm).max(128),
  occasions: z.array(occasion).max(512),
});
export const question = z.strictObject({ observer: key, at: key });
export const warning = z.strictObject({
  norm: positive,
  issuer: key,
  cost: key.max(10),
  cause: positive,
});

/** The coordinator authenticates one revision of the underlying contact and learning histories. */
export interface VillageCustomContext {
  readonly foundation: VillageFoundation;
  readonly visits: VillageVisits;
  readonly family: VillageFamily;
  readonly archive: unknown;
  readonly skills: VillageSkillReplay;
  readonly relationships: readonly VillageRelationship[];
}
export interface VillageCustomError {
  readonly code: "INVALID_CUSTOMS" | "INVALID_CONTEXT" | "INVALID_EVIDENCE" | "INVALID_READ";
}
/** Memberships and norms occupy half-open intervals, with a separate id for each admission. */
export type VillageCustomRequest = z.input<typeof journal>;
export type Journal = z.output<typeof journal>;
export type Member = z.output<typeof membership>;
export type Norm = z.output<typeof norm>;
export type Practice = z.output<typeof practice>;
export type Occasion = z.output<typeof occasion>;
export type Skill = VillageRepertoire["skills"][number];
export type Exposure = Skill["history"][number];
export type Experience = Pick<Skill["attempts"][number], "quality" | "at" | "operation">;
export interface Example extends Pick<
  Exposure,
  "source" | "meeting" | "by" | "via" | "at" | "receivedAt"
> {
  groups: number[];
  caregiver: boolean;
  prestige: number;
}
export interface Notice extends z.output<typeof warning> {
  at: number;
  group: number;
  practice: number;
  founder: number;
  since: number;
  expected: Norm["expected"];
  membership: number;
  senderMembership: number;
}
export interface Audience extends Notice {
  stance: "CONFORM" | "DISSENT" | "IDLE";
}
export interface Decision extends Occasion {
  action: Norm["expected"] | "WAIT";
  cause: "INFLUENCE" | "COERCION" | "EXPERIENCE" | "UNDECIDED" | "UNAVAILABLE";
  approval: number;
  example: Example | null;
  experience: Experience | null;
  pressure: number;
  influence: number;
  score: number;
  norms: Audience[];
  witnesses: number[];
}
/** Coordinator-only reconstruction. Witnesses get the separate conduct projection. */
export type VillageCustomHistory = DeepReadonly<{
  formatVersion: 1;
  resident: number;
  at: number;
  memberships: Member[];
  notices: Notice[];
  decisions: Decision[];
}>;
/** The public gesture includes neither motives nor other observers. */
export interface VillageCustomConduct {
  readonly at: number;
  readonly meeting: number;
  readonly resident: number;
  readonly practice: number;
  readonly action: Norm["expected"];
}
export interface Scope {
  context: VillageCustomContext;
  input: Journal;
  person: VillageRepertoire;
  links: Map<string, VillageRelationship>;
  departures: Map<number, number>;
  members: Map<string, Member[]>;
  norms: Map<number, Norm>;
}
