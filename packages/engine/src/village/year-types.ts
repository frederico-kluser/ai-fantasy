/** Complete boundaries of the development workload. The observer and timer live elsewhere. */
import { z } from "zod";
import type { Result } from "../domain/result.ts";
import type { VillageArchive } from "./archive.ts";
import type { Instant } from "./calendar.ts";
import type { ContactDecision, VillageContactIndex } from "./contacts.ts";
import type { DrawReceipt } from "./draws.ts";
import type { VillageHousing } from "./housing.ts";
import type { ResidentId } from "./ids.ts";
import type { VillageLedger } from "./ledger.ts";
import type { DeathEvent, VillageEstate } from "./mortality.ts";
import type { ScheduleAgenda } from "./schedule.ts";

export const pilotProfile = z.strictObject({
  formatVersion: z.literal(1),
  density: z.enum(["QUIET", "ROUTINE", "FAIR", "CRISIS"]),
});
/** Workload density independent of the founding size. */
export type YearDensity = z.output<typeof pilotProfile>["density"];
export type YearCode =
  | "INVALID_YEAR"
  | "END_OF_YEAR"
  | "INVALID_CLOCK"
  | "INVALID_CONTACTS"
  | "INVALID_BOOKS"
  | "INVALID_SHOCK"
  | "INVALID_CENSUS";
export type Attempt<T> = Result<T, { readonly code: YearCode; readonly detail?: string }>;

export interface DailyMemory {
  readonly resident: ResidentId;
  readonly work: number;
  readonly rest: number;
  readonly care: number;
  readonly streak: number;
  readonly visits: number;
  readonly last: number | null;
}
export interface YearTotals {
  readonly turns: number;
  readonly work: number;
  readonly pairs: number;
  readonly encounters: number;
  readonly meals: number;
  readonly operations: number;
  readonly rejected: number;
  readonly rows: number;
  readonly peak: number;
  readonly statements: number;
  readonly maxOperations: number;
}

/** Only this closed state and the pinned founding input are needed to restart the workload. */
export interface YearState {
  readonly formatVersion: 1;
  readonly block: string;
  readonly density: YearDensity;
  readonly day: number;
  readonly people: readonly DailyMemory[];
  readonly ledger: VillageLedger;
  readonly archive: VillageArchive;
  readonly housing: VillageHousing;
  readonly agenda: ScheduleAgenda;
  readonly deaths: readonly DeathEvent[];
  readonly estates: readonly VillageEstate[];
  readonly totals: YearTotals;
}

export interface Clock {
  readonly state: YearState;
  readonly at: Instant;
  readonly fair: boolean;
  readonly count: number;
  readonly roll: DrawReceipt;
  readonly start: number;
  readonly agenda: ScheduleAgenda;
  readonly overdue: number;
  readonly evictions: readonly string[];
  readonly phases: readonly number[];
}

export interface Panel {
  readonly group: readonly ResidentId[];
  readonly index: VillageContactIndex | null;
}
export type Meeting = readonly [number, number];
export interface Intentions {
  readonly choices: readonly ContactDecision[];
  readonly encounters: readonly Meeting[];
  readonly rejected: number;
  readonly inspected: number;
  readonly turns: readonly number[];
}
export interface Purchase {
  readonly household: number;
  readonly buyer: number;
  readonly vendor: number;
  readonly cost: number;
  readonly score: number;
  readonly eventId: number;
}
export interface Settlement {
  readonly ledger: VillageLedger;
  readonly purchases: readonly Purchase[];
  readonly payments: number;
}
