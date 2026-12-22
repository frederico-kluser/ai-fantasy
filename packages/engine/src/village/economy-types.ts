/** Public property views and private replay state (ECO-01). */
import type { Instant } from "./calendar.ts";
import type { EconomyEvent, EconomyRegistry, EventOf } from "./economy-schema.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { HousingRight, VillageHousing } from "./housing-types.ts";
import type { ResidentId, VillageFactId } from "./ids.ts";
import type { LedgerHolder, VillageLedger } from "./ledger-types.ts";
import type { OperationId } from "./transaction-types.ts";

/** Validated records of the same campaign. Only the opening ledger is needed. */
export interface EconomyContext {
  readonly foundation: VillageFoundation;
  readonly ledger: VillageLedger;
  readonly housing: VillageHousing;
}

/** Every root is a lot in the reconciled opening. */
export interface LotPortion {
  readonly root: number;
  readonly amount: number;
}

/** Physical stock with a ledger owner and a partition by root. */
export type EconomyLot = Readonly<EconomyRegistry["lots"][number]> & {
  readonly unit: EconomyRegistry["catalog"][number]["unit"];
  readonly holder: LedgerHolder;
  readonly origins: readonly LotPortion[];
};

/** A physical exit and the material it removed, including pieces used in repairs. */
export interface EconomyLoss {
  readonly cause: "LOSS" | "REPAIR";
  readonly fact: VillageFactId;
  readonly operationId: OperationId;
  readonly lot: number;
  readonly origins: readonly LotPortion[];
}

/** One tool, independently held shares and at most one current borrower. */
export type EconomyTool = Omit<Readonly<EconomyRegistry["tools"][number]>, "holder"> & {
  readonly shares: readonly { readonly holder: ResidentId; readonly amount: number }[];
  readonly use: {
    readonly holder: ResidentId;
    readonly from: Instant;
    readonly until: Instant;
  } | null;
};

/** The place id is the asset id. Future endings stay in the housing registry. */
export type EconomyBuilding = Readonly<EconomyRegistry["buildings"][number]> & {
  readonly rights: readonly Pick<
    HousingRight,
    "id" | "kind" | "holder" | "scope" | "from" | "until"
  >[];
};

/** Canonical projection at a second, with only the effective event prefix. */
export interface VillageEconomy {
  readonly formatVersion: EconomyRegistry["formatVersion"];
  readonly at: Instant;
  readonly catalog: readonly EconomyRegistry["catalog"][number][];
  readonly ledger: VillageLedger;
  readonly lots: readonly EconomyLot[];
  readonly losses: readonly EconomyLoss[];
  readonly tools: readonly EconomyTool[];
  readonly buildings: readonly EconomyBuilding[];
  readonly events: readonly EconomyEvent[];
}

/** Smallest failing fact, when an event caused the failure. */
export interface EconomyError {
  readonly code:
    | "INVALID_REGISTRY"
    | "INVALID_CONTEXT"
    | "INVALID_INSTANT"
    | "INVALID_CATALOG"
    | "UNKNOWN_REFERENCE"
    | "STOCK_MISMATCH"
    | "DUPLICATE_ASSET"
    | "DUPLICATE_FACT"
    | "INCOMPATIBLE_LOTS"
    | "INVALID_AMOUNT"
    | "LEDGER_REFUSED"
    | "INVALID_AUTHORIZATION"
    | "STALE_AUTHORIZATION"
    | "INSUFFICIENT_SHARES"
    | "INVALID_USE"
    | "INVALID_REPAIR";
  readonly fact?: VillageFactId;
}

export type Failure = EconomyError["code"] | null;
export type Grant = EventOf<"AUTHORIZE_LOT" | "AUTHORIZE_SHARE">;

/** Mutable work confined to one replay. None of the input records is edited. */
export interface Inventory {
  readonly foundation: VillageFoundation;
  ledger: VillageLedger;
  readonly lots: Map<number, EconomyLot>;
  readonly availableFrom: Map<number, Instant>;
  readonly losses: EconomyLoss[];
  readonly tools: Map<number, EconomyTool>;
  readonly repairEnds: Map<ResidentId, Instant>;
  readonly toolBusyUntil: Map<number, Instant>;
  readonly grants: Map<VillageFactId, { readonly grant: Grant; readonly lot?: EconomyLot }>;
}
