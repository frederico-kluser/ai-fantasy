/** Personal leisure opportunities, confirmed practice and decision records (ADR 0069). */
import { z } from "zod";

import { BP_SCALE, div } from "../domain/math.ts";
import type { Result } from "../domain/result.ts";
import { SECONDS_PER_DAY, type Instant } from "./calendar.ts";
import type { ResidentId, VillageFactId, VillagePlaceId } from "./ids.ts";
import type {
  RoutineContext,
  RoutineDayOutcome,
  RoutineError,
  RoutineRefusal,
} from "./routine-types.ts";
import type { BenefitScore, VillageValues } from "./value-schema.ts";

const integer = z.uint32().transform((n) => n + 0);
const bp = z
  .int()
  .min(0)
  .max(BP_SCALE)
  .transform((n) => n + 0);
const resident = integer.transform((n) => n as ResidentId);
const fact = integer.transform((n) => n as VillageFactId);
const instant = integer.transform((n) => n as Instant);
const pursuit = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("WALK") }),
  z.strictObject({ kind: z.literal("HOBBY"), topic: integer, variation: integer }),
  z.strictObject({ kind: z.literal("VISIT"), resident, accepted: z.boolean(), meeting: fact }),
]);
const activity = { eventId: fact, place: integer.transform((n) => n as VillagePlaceId), pursuit };
const ticket = z.strictObject({
  counterparty: integer,
  operationId: integer,
  amount: z.uint32().positive(),
});
const offer = z
  .strictObject({ ...activity, payment: ticket.optional() })
  .refine((row) => row.pursuit.kind !== "WALK" || row.payment === undefined);

export const leisureSchema = z
  .strictObject({
    formatVersion: z.literal(1),
    resident,
    account: integer,
    currency: integer,
    budget: integer,
    from: instant,
    until: instant,
    boredom: bp,
    loneliness: bp,
    lowerDeficit: bp,
    offers: z.array(offer),
  })
  .refine(
    ({ from, until }) =>
      from < until && div(from, SECONDS_PER_DAY) === div(until - 1, SECONDS_PER_DAY),
  );

export const reportSchema = z.strictObject({
  formatVersion: z.literal(1),
  resident,
  eventId: fact,
  at: instant,
  practiceSeconds: integer,
});
const experience = z.strictObject({
  ...activity,
  resident,
  from: instant,
  until: instant,
  practiceSeconds: integer,
});
export const historySchema = z.array(experience);

export type VillageLeisureRequest = z.input<typeof leisureSchema>;
export type VillageLeisureReport = z.input<typeof reportSchema>;
export type Request = z.output<typeof leisureSchema>;
export type Offer = z.output<typeof offer>;
export type LeisureExperience = Readonly<z.output<typeof experience>>;

export interface VillageLeisureContext extends RoutineContext {
  /** The participant's personal projection, no later than the choice. */
  readonly values: VillageValues;
  /** Stored confirmations. The coordinator authenticates the revision and the engine validates each stay. */
  readonly history?: unknown;
  /** Expected state reference kept separately by the coordinator after the first confirmation. */
  readonly historyHash?: string;
}

export interface LeisureOption extends Pick<Offer, "eventId" | "place" | "pursuit"> {
  readonly interest: number;
  readonly pleasure: number;
  readonly friendship: number;
  readonly skill: number;
  readonly price: number;
  /** Before the single cash charge applied by LAR-06. */
  readonly benefit: BenefitScore;
  /** Personal choice points after the cash term. */
  readonly score: number;
}

export interface LeisureRefusal {
  readonly eventId: VillageFactId;
  readonly reason: RoutineRefusal | "BUDGET_LIMIT";
}

/** Private decision and the one day draft that may be committed by the coordinator. */
export interface VillageLeisure {
  readonly formatVersion: 1;
  readonly from: Instant;
  readonly until: Instant;
  readonly budget: number;
  readonly day: RoutineDayOutcome;
  readonly history: readonly LeisureExperience[];
  readonly historyHash: string;
  readonly chosen: LeisureOption | null;
  readonly options: readonly LeisureOption[];
  readonly refused: readonly LeisureRefusal[];
}

export interface LeisureLearning {
  readonly history: readonly LeisureExperience[];
  readonly historyHash: string;
  readonly change: {
    readonly eventId: VillageFactId;
    readonly interestBefore: number;
    readonly interestAfter: number;
    readonly skillBefore: number;
    readonly skillAfter: number;
  };
}

export interface LeisureError {
  readonly code:
    | RoutineError["code"]
    | "INVALID_LEISURE"
    | "INVALID_HISTORY"
    | "INVALID_VALUES"
    | "INVALID_BENEFIT"
    | "INVALID_REPORT";
}
export type LeisureResult<T> = Result<T, LeisureError>;
