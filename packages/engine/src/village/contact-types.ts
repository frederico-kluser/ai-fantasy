/** Private decision and diagnostic types for the disposable VIL-02 index. */
import { z } from "zod";
import type { Result } from "../domain/result.ts";
import type { VillageEpisodeIndex } from "./episodes.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { VillageVisits } from "./visits-types.ts";
import type { ScheduleAgenda } from "./schedule.ts";
import { drawKeySchema } from "./checkpoint-state-schema.ts";
import type { DrawReceipt } from "./draws.ts";
import type { Instant } from "./calendar.ts";

const id = z
  .int()
  .min(0)
  .max(4294967295)
  .transform((n) => n + 0);
const link = z.strictObject({ resident: id, contact: id, since: id });
export const cutSchema = z.strictObject({
  formatVersion: z.literal(1),
  at: id,
  kin: z.array(link),
  tasks: z.array(link.extend({ eventId: id, revision: z.int().min(1).max(4294967295) })),
});
export const querySchema = z.strictObject({
  resident: id,
  key: drawKeySchema,
  cause: z.int().min(0).max(16777215),
});
export type Cut = z.output<typeof cutSchema>;
export type Query = z.output<typeof querySchema>;
export type Link = z.output<typeof link>;
export type Assignment = Cut["tasks"][number];

/** A binding is directional. The caller supplies only ties and work actually disclosed. */
export type ContactPlan = z.input<typeof cutSchema>;
/** Closed and validated inputs of the coordinator. Never passed to a decision rule. */
export interface VillageContactContext {
  readonly foundation: VillageFoundation;
  readonly visits: VillageVisits;
  readonly agenda: ScheduleAgenda;
  readonly episodes: VillageEpisodeIndex;
}

export interface Work {
  readonly contact: number;
  readonly resident: number;
  readonly eventId: number;
  readonly due: number;
}
export interface Peer {
  readonly resident: number;
  readonly contact: number;
}
export interface Tables {
  readonly at: Instant;
  readonly people: ReadonlySet<number>;
  readonly presence: readonly { resident: number; place: number }[];
  readonly busy: ReadonlySet<number>;
  readonly kin: readonly Peer[];
  readonly reports: readonly Peer[];
  readonly tasks: readonly Work[];
}
export interface Links {
  readonly locals: readonly number[];
  readonly family: readonly number[];
  readonly news: readonly number[];
  readonly due: readonly Work[];
  readonly next: number | null;
  readonly inspected: number;
}

/** One feasible or rejected intention. A null contact means wait. */
export interface ContactOption {
  readonly contact: number | null;
  readonly present: boolean;
  readonly family: boolean;
  readonly news: number;
  readonly work: readonly number[];
  readonly reason: "AWAY" | "OCCUPIED" | null;
  readonly weight: number;
}

/** One private choice, including ties, rejected bids and the addressed receipt. */
export interface ContactDecision {
  readonly at: Instant;
  readonly next: number | null;
  readonly options: readonly ContactOption[];
  readonly draw: DrawReceipt;
  readonly fact: {
    readonly resident: number;
    readonly contact: number | null;
    readonly kind: "WAIT" | "APPROACH" | "REMIND";
  };
}

export interface ContactError {
  readonly code:
    | "INVALID_CUT"
    | "INVALID_KIN"
    | "INVALID_TASK"
    | "INVALID_VIEW"
    | "INVALID_OBSERVER"
    | "INVALID_DRAW";
}
export type Attempt<T> = Result<T, ContactError>;

/** Rebuild for each change of revision or time. Counts are for the inspector only. */
export interface VillageContactIndex {
  readonly counts: {
    readonly residents: number;
    readonly presences: number;
    readonly family: number;
    readonly news: number;
    readonly tasks: number;
  };
  readonly choose: (request: unknown) => Attempt<{
    readonly decision: ContactDecision;
    readonly inspected: number;
  }>;
}
