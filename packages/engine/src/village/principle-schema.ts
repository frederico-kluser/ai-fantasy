/** Strict loyalty profile, private comparison and durable record (MEN-05, ADR 0080). */
import { z } from "zod";
import { BP_SCALE } from "../domain/math.ts";
import type { DeepReadonly } from "../presets/primitives.ts";
import type { Instant } from "./calendar.ts";
import type { DrawReceipt } from "./draws.ts";
import type { ResidentId } from "./ids.ts";
import {
  riskSchema,
  type Action,
  type VillageRiskContext,
  type VillageRiskPanel,
} from "./risk-schema.ts";

const id = z.uint32();
const positive = id.positive();
export const principleSchema = z
  .strictObject({
    formatVersion: z.literal(1),
    id: positive,
    since: id,
    resident: id.transform((n) => n as ResidentId),
    friend: id,
    conviction: id.max(BP_SCALE),
  })
  .refine((word) => word.friend !== word.resident);
export const conductSchema = z
  .strictObject({
    formatVersion: z.literal(1),
    principle: principleSchema,
    risk: riskSchema,
    keep: positive,
    violate: positive,
  })
  .refine((row) => row.keep !== row.violate && row.principle.resident === row.risk.resident);
export type Word = z.output<typeof principleSchema>;
export type Plan = z.output<typeof conductSchema>;
export type VillagePrinciple = z.input<typeof principleSchema>;
export type VillagePrincipleRequest = z.input<typeof conductSchema>;

export interface Repair {
  attempt: number;
  at: Instant;
  answer: "ACCEPTED" | "REJECTED" | null;
  answeredAt: Instant | null;
}
export interface Breach {
  cause: number;
  task: number;
  actedAt: Instant;
  at: Instant;
  alias: number;
  guilt: number;
  before: number;
  after: number;
  repair: Repair | null;
}
export interface Threat {
  dependent: number;
  loss: number;
  at: Instant;
}
interface Appraisal {
  formatVersion: 1;
  resident: number;
  at: Instant;
  appraisals: { alias: number; signal: "REMORSE" }[];
}
export type VillageConscience = DeepReadonly<
  Word & {
    opening: number;
    at: Instant;
    threat: Threat | null;
    breaches: Breach[];
    appraisal: Appraisal | null;
  }
>;

export interface Conflict {
  keep: number;
  violate: number;
  group: number | null;
  advantage: number | null;
  resistance: number;
  difference: number | null;
  verdict: "BLOCKED" | "RESIST" | "PREFER_VIOLATION" | "TIED";
}

/** Counterfactual first action with its values and one isolated change to utility. */
export interface VillagePrinciplePanel {
  readonly conscience: VillageConscience;
  readonly conflict: Readonly<Conflict>;
  readonly panel: VillageRiskPanel;
}
export interface VillageConductProposal extends VillagePrinciplePanel {
  readonly selected: Action;
  readonly receipt: DrawReceipt;
  readonly violates: boolean;
}

/** The coordinator supplies genuine previous proposals and the archive revision. */
export interface VillageConscienceContext {
  readonly archive: unknown;
  readonly impressions?: unknown;
  readonly proposals?: readonly VillageConductProposal[];
}
export type VillagePrincipleContext = VillageRiskContext & VillageConscienceContext;
export interface VillagePrincipleError {
  readonly code:
    "INVALID_PRINCIPLE" | "INVALID_HISTORY" | "INVALID_VIEW" | "INVALID_RISK" | "INVALID_DRAW";
}
