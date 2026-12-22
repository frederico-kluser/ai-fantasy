/** Wire format and private material assessments (PSI-06, ADR 0068). */
import { z } from "zod";
import type { Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import type { RoutineContext, RoutineDayOutcome } from "./routines.ts";
import { personalSchema, type VillageValueContext } from "./value-schema.ts";

const signal = z.strictObject({
  at: z.uint32().transform((at) => at as Instant),
  alias: z.uint32().positive(),
});
const request = z.strictObject({
  formatVersion: z.literal(1),
  resident: z.uint32(),
  values: personalSchema,
  signals: z.array(signal),
  offers: z.array(signal.extend({ features: z.uint32().positive().nullable() })),
});
export const materialSchema = request.refine((row) => row.resident === row.values.resident);
export type MaterialInput = z.output<typeof request>;
export type Alias = Readonly<z.output<typeof signal>>;
export type OfferRow = MaterialInput["offers"][number];

/** Closing resources and the resident's own value history at the cut. */
export interface VillageMaterialContext extends VillageValueContext {
  readonly foundation: RoutineContext["foundation"];
  readonly routine: Pick<
    RoutineDayOutcome,
    "resident" | "day" | "currency" | "money" | "visits" | "account" | "ledger"
  >;
}

/** Material input v1. Every alias belongs to the same private revision. */
export type VillageMaterialRequest = z.input<typeof request>;

/** A rejection never discloses an alternative person's history. */
export interface VillageMaterialError {
  readonly code: "INVALID_MATERIAL_INPUT" | "INVALID_EVIDENCE" | "INVALID_BUDGET";
}

export type MaterialResult<T> = Result<T, VillageMaterialError>;

export interface Residence extends Alias {
  readonly kind: "HOME";
  readonly home: number | null;
  readonly tenure: "RENT" | "SHARE" | "BUY" | "NONE";
  readonly privacy: number;
  readonly autonomy: number;
  readonly stability: number;
  readonly prestige: number;
}

export interface Reference extends Alias {
  readonly kind: "PEER";
  readonly resident: number;
  readonly standard: number;
}

export type Signal =
  | Residence
  | Reference
  | (Alias &
      (
        | { readonly kind: "FEAR"; readonly home: number; readonly fear: number }
        | { readonly kind: "ITEM"; readonly item: number; readonly owned: boolean }
        | { readonly kind: "WITHDRAW"; readonly offer: number; readonly reason: number }
        | { readonly kind: "CREDIT"; readonly amount: number; readonly until: number }
      ));

export interface Target extends Alias {
  readonly kind: "RENT" | "SHARE" | "BUY" | "LEAVE" | "ACQUIRE";
  readonly target: number;
  readonly cost: { readonly money: number; readonly seconds: number; readonly currency: number };
  readonly features: Residence | null;
}

export interface Memory {
  readonly current: Residence;
  readonly fear: Extract<Signal, { kind: "FEAR" }> | null;
  readonly reference: Reference | null;
  readonly credit: Extract<Signal, { kind: "CREDIT" }> | null;
  readonly signals: readonly Signal[];
  readonly targets: readonly Target[];
}
