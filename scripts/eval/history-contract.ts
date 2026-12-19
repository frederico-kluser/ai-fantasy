/** Public value shapes of the HIS-02 converters. */
import type { AbsenceType, Deflator, MoneyValue, ScaleBlock } from "./history-model.ts";

/** One failed conversion; the original input stays recoverable. */
export interface ConversionError<Original> {
  readonly code: string;
  readonly message: string;
  readonly original: Original;
}

/** Expected refusal as a value, never as an exception. */
export type ConversionResult<T, Original = unknown> =
  | { readonly ok: true; readonly value: T }
  | { readonly ok: false; readonly error: ConversionError<Original> };

/** Trace of one versioned transformation. */
export interface TransformStep {
  readonly id: string;
  readonly version: string;
  readonly input: string;
  readonly output: string;
}

/** Effective observation mask of one variable (source mask plus variable details). */
export interface ResolvedMask {
  readonly variableId: string;
  readonly sourceId: string;
  readonly sourceVersion: string;
  readonly scale: ScaleBlock;
  readonly description: string;
  readonly unit: string;
  readonly exposure: string;
  readonly evidence: "observation" | "approximation";
  readonly workCategory: string | null;
  readonly periodIds: readonly string[];
  readonly age: {
    readonly from: number | null;
    readonly to: number | null;
    readonly note: string;
  };
  readonly universe: string;
  readonly rule: string;
  readonly uncertainty: string;
  readonly usageRights: readonly string[];
  readonly coverage: string;
  readonly redistribution: string;
  readonly missingTypes: readonly AbsenceType[];
  readonly exclusions: readonly { readonly reason: string; readonly alternative: string }[];
}

/** Observation after its variable mask; origin, unit, exposure and absence travel with it. */
export interface MaskedObservation {
  readonly id: string;
  readonly variableId: string;
  readonly value: number | null;
  readonly absence: AbsenceType;
  readonly unit: string;
  readonly exposure: number | null;
  readonly origin: {
    readonly sourceId: string;
    readonly sourceVersion: string;
    readonly variableId: string;
    readonly scale: ScaleBlock;
    readonly unit: string;
    readonly place: string;
    readonly canonicalPlace: string;
    readonly periodId: string;
    readonly absence: AbsenceType;
    readonly missingType: AbsenceType;
    readonly value: number | null;
    readonly exposure: number | null;
    readonly usageRights: readonly string[];
    readonly exclusionReason: string | null;
    readonly synthetic: boolean;
  };
  readonly mask: ResolvedMask;
  readonly transforms: readonly TransformStep[];
}

/** Target unit of a money conversion. */
export interface MoneyTarget {
  readonly currency: string;
  readonly priceBase: string;
}

/** Canonical region resolved from a documented name. */
export interface ResolvedPlace {
  readonly canonical: string;
  readonly original: string;
  readonly transform: TransformStep;
}

/** Money converted to a target price base with its origin and deflator. */
export interface ConvertedMoney {
  readonly converted: {
    readonly amount: number;
    readonly currency: string;
    readonly priceBase: string;
  };
  readonly origin: MoneyValue;
  readonly deflator: Deflator | null;
  readonly transform: TransformStep;
}
