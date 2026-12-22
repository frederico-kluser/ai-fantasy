/** One directed history, rebuilt from authoritative receipts. DIL-02, ADR 0084. */
import { z } from "zod";
import { BIPOLAR_MIN, BP_MAX } from "../domain/bp.ts";
import type { DeepReadonly } from "../presets/primitives.ts";
import type { Instant } from "./calendar.ts";
import type { VillageClaimIndex, VillageClaimReview } from "./claims.ts";
import type { VillageExchange, VillageExchangeView } from "./exchanges.ts";
import type { ResidentId } from "./ids.ts";
import type { VillageLedger } from "./ledger-types.ts";
import type { VillageConscience } from "./principles.ts";

const key = z.int().nonnegative();
const resident = key.transform((n) => (n + 0) as ResidentId);
const dispute = z.strictObject({
  proposition: key.positive(),
  adverse: key.positive(),
  injured: resident,
});
const promise = z.strictObject({
  id: key.positive(),
  meeting: key,
  archiveFact: key,
  proposition: key.positive().nullable(),
});
const profile = z.strictObject({
  formatVersion: z.literal(1),
  resident,
  other: resident,
  since: key,
  trust: z.int().min(BIPOLAR_MIN).max(BP_MAX),
  disputes: z.array(dispute),
  promises: z.array(promise),
});

function coherent(pair: z.output<typeof profile>) {
  const topics = new Set(pair.disputes.map((item) => item.proposition));
  const ids = new Set(pair.promises.map((item) => item.id));
  const speech = new Set(pair.promises.map((item) => [item.meeting, item.archiveFact].join(":")));
  if (pair.resident === pair.other || topics.size !== pair.disputes.length) return false;
  if (ids.size !== pair.promises.length || speech.size !== ids.size) return false;
  return pair.promises.every(({ proposition }) => proposition === null || topics.has(proposition));
}
export const relationshipSchema = profile.refine(coherent);
export type Pair = z.output<typeof profile>;
export type Topic = Pair["disputes"][number];
export type VillageRelationshipRequest = z.input<typeof profile>;

/** The coordinator supplies the same revision of the claims, acts and books. */
export interface VillageRelationshipContext {
  readonly archive: unknown;
  readonly claims: Pick<VillageClaimIndex, "read" | "revisionTimes">;
  readonly exchanges: readonly VillageExchange[];
  readonly ledger?: VillageLedger;
  readonly conscience?: VillageConscience;
}

type Answer = "ACCEPTED" | "REJECTED" | null;
export interface Commitment {
  id: number;
  proposition: number | null;
  at: Instant;
  resource: number;
  quantity: number;
  answer: Answer;
  answeredAt: Instant | null;
  settledAt: Instant | null;
  operation: number | null;
}
export interface Dispute {
  proposition: number;
  version: number | null;
  hurtAt: Instant | null;
  flaredAt: Instant | null;
  debt: "OPEN" | "SETTLED" | null;
  forgivenAt: Instant | null;
  witnesses: number[];
  revisions: { at: Instant; version: number | null }[];
}
export interface OwnRepair {
  cause: number;
  at: Instant;
  attempt: number | null;
  offeredAt: Instant | null;
  answer: Answer;
  answeredAt: Instant | null;
}
export interface Contact {
  contact: "DIRECT" | "CLOSED" | "MEDIATED";
  mediator: number | null;
  mediatedAt: Instant | null;
}
export type VillageRelationship = DeepReadonly<
  Contact & {
    formatVersion: 1;
    resident: ResidentId;
    other: ResidentId;
    at: Instant;
    trust: number;
    reputation: number;
    conflict: boolean;
    disputes: Dispute[];
    promises: Commitment[];
    ownRepairs: OwnRepair[];
    options: ("WAIT" | "SPEAK" | "ANSWER_MEDIATOR")[];
  }
>;
export interface VillageRelationshipError {
  readonly code: "INVALID_RELATIONSHIP" | "INVALID_HISTORY";
}

export interface Book extends Contact {
  pair: Pair;
  trust: number;
  promises: Map<number, Commitment>;
  disputes: Map<number, Dispute>;
  operations: Set<number>;
  ledger: VillageLedger | undefined;
}
export interface Notice {
  kind: "DECISION";
  at: Instant;
  observedAt: Instant;
  flag: number;
  key: number;
  code: number;
}
export interface Hearing {
  kind: "HEARD";
  at: Instant;
  key: number;
  code: number;
  view: VillageExchangeView;
}
export interface Review {
  kind: "BELIEF";
  at: Instant;
  key: number;
  code: number;
  topic: Topic;
  review: VillageClaimReview;
}
export type Event = Notice | Hearing | Review;
