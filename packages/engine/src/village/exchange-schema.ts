/** Only the additional semantic fields cross the input boundary. The label comes from LAR-03. */
import { z } from "zod";
import type { TopicType } from "../acts/label.ts";
import type { Result } from "../domain/result.ts";
import { ACT_IDS, type ActId } from "../presets/acts.ts";
import type { RequestObjectId } from "../presets/request-objects.ts";
import type { ToneId } from "../presets/tones.ts";
import type { ArchiveNewsId } from "./archive-types.ts";
import type { Instant } from "./calendar.ts";
import type { EncounterDecisionResult } from "./encounter-types.ts";
import type { VillageGoalAgenda } from "./goals.ts";
import type { ResidentId, VillageFactId } from "./ids.ts";
import type { VillageInference } from "./inference.ts";
import { instantSchema } from "./schema.ts";

const key = z
  .int()
  .nonnegative()
  .transform((n) => n + 0);
const amount = z.uint32().positive();
const resource = { resource: key, quantity: amount };
const terms = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("LOAN"), ...resource, days: amount }),
  z.strictObject({ kind: z.literal("PAYMENT"), ...resource }),
  z.strictObject({ kind: z.literal("ITEM"), ...resource }),
]);

const intent = z.strictObject({
  motive: z.enum([
    "BORROW",
    "LEND",
    "COLLECT",
    "INFORM",
    "HELP",
    "PROTECT",
    "DEFER",
    "REPAIR",
    "OTHER",
  ]),
  alternative: z.enum(ACT_IDS),
  project: key.optional(),
  query: key.optional(),
  charge: key.optional(),
});

const omission = z.strictObject({
  kind: z.enum(["OTHER_DEBT", "RESERVE", "PURPOSE"]),
  value: key,
});

export const exchangeSchema = z.strictObject({
  formatVersion: z.literal(1),
  meeting: key,
  archiveFact: key,
  intention: intent.optional(),
  omission: omission.optional(),
  signed: z.boolean().optional(),
  terms: terms.optional(),
});

export const reading = z.strictObject({ resident: key, at: instantSchema });
export const proof = z.strictObject({ operationId: key, at: instantSchema });
export type VillageExchangeRequest = z.input<typeof exchangeSchema>;
export type Supplement = z.output<typeof exchangeSchema>;
export type Intent = z.output<typeof intent>;
export type Terms = z.output<typeof terms>;

/** Trusted outputs from the same revision of the encounter and the author's personal agenda. */
export interface VillageExchangeContext {
  readonly decision: EncounterDecisionResult;
  readonly goals?: VillageGoalAgenda;
  readonly inference?: VillageInference;
}
export interface ExchangeError {
  readonly code:
    "INVALID_EXCHANGE" | "INVALID_EMISSION" | "INVALID_INTENT" | "INVALID_VIEW" | "UNPROVEN_LOAN";
}
export type ExchangeResult<T> = Result<T, ExchangeError>;

export interface ExchangeContent {
  readonly kind:
    "REQUEST" | "OFFER" | "PROMISE" | "REPORT" | "ACCEPTANCE" | "REFUSAL" | "SILENCE" | "ACT";
  readonly act: ActId | null;
  readonly object: RequestObjectId | null;
  readonly topic: TopicType | null;
  readonly subject: ResidentId | null;
  readonly terms: Terms | null;
}

export interface ExchangeReceipt {
  readonly id: number;
  readonly emission: 4;
  readonly resident: ResidentId;
  readonly source: ArchiveNewsId | null;
  readonly at: Instant;
  readonly perspective: "DIRECT" | "FRAGMENT" | "SEEN" | "SILENCE";
}

export interface ExchangeInterpretation {
  readonly id: number;
  readonly receipt: number;
  readonly content: 2 | null;
  readonly tone: ToneId | null;
  readonly signature: true | null;
}

/** Internal audit record, scoped to a meeting and the archive fact of a single emission. */
export interface VillageExchange {
  readonly formatVersion: 1;
  readonly meeting: VillageFactId;
  readonly archiveFact: VillageFactId;
  readonly at: Instant;
  readonly author: ResidentId | null;
  readonly targets: readonly ResidentId[] | "GROUP";
  readonly intention: { readonly id: 1; readonly value: Intent | null };
  readonly content: { readonly id: 2; readonly value: ExchangeContent };
  readonly omission: { readonly id: 3; readonly value: z.output<typeof omission> | null };
  readonly emission: {
    readonly id: 4;
    readonly intention: 1;
    readonly content: 2;
    readonly omission: 3;
    readonly legacyFact: number | null;
    readonly signed: boolean;
  };
  readonly receipts: readonly ExchangeReceipt[];
  readonly interpretations: readonly ExchangeInterpretation[];
}

/** Recipient-scoped card without the internal ids, private diagnosis, or anyone else's beliefs. */
export interface VillageExchangeView {
  readonly at: Instant;
  readonly author: ResidentId | null;
  readonly targets: VillageExchange["targets"];
  readonly perspective: ExchangeReceipt["perspective"];
  readonly signature: true | null;
  readonly content: ExchangeContent | null;
  readonly tone: ToneId | null;
}
