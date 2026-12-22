/** Serialized catalogue, opening and effective property facts (ECO-01, ADR 0054). */
import { z } from "zod";

import { BP_SCALE } from "../domain/math.ts";
import type { Instant } from "./calendar.ts";
import type { ResidentId, VillageFactId, VillagePlaceId } from "./ids.ts";
import {
  TRANSACTION_INT_MAX,
  type AccountId,
  type OperationId,
  type ResourceId,
} from "./transaction-types.ts";

/** Version of the inventory registry and of its projection. */
export const ECONOMY_FORMAT_VERSION = 1;

const uint = z.int().min(0).max(TRANSACTION_INT_MAX);
const amount = uint.min(1);
const bp = uint.max(BP_SCALE);

function id<T extends number>() {
  return uint.transform((n) => (n + 0) as T);
}

const resident = id<ResidentId>();
const account = id<AccountId>();
const resource = id<ResourceId>();
const operationId = id<OperationId>();
const fact = id<VillageFactId>();
const at = id<Instant>();
const physical = { author: resident, place: id<VillagePlaceId>(), quality: bp, condition: bp };
const stamp = { fact, at };

const catalogueEntry = z.strictObject({
  resource,
  unit: z.enum(["SACK", "KILOGRAM", "LITRE", "PIECE"]),
});
const lot = z.strictObject({
  ...physical,
  id: uint,
  account,
  resource,
  amount,
  until: at.nullable(),
});
const tool = z.strictObject({ ...physical, id: uint, holder: resident, custodian: resident });

const event = z.discriminatedUnion("kind", [
  z.strictObject({ ...stamp, kind: z.literal("SPLIT"), lot: uint, child: uint, amount }),
  z.strictObject({ ...stamp, kind: z.literal("MERGE"), source: uint, target: uint }),
  z.strictObject({ ...stamp, kind: z.literal("LOSS"), lot: uint, amount, operationId }),
  z.strictObject({
    ...stamp,
    kind: z.literal("AUTHORIZE_LOT"),
    lot: uint,
    from: account,
    to: account,
    operationId,
  }),
  z.strictObject({
    ...stamp,
    kind: z.literal("AUTHORIZE_SHARE"),
    tool: uint,
    from: resident,
    to: resident,
    amount: amount.max(BP_SCALE),
    cause: z.enum(["GIFT", "INHERITANCE"]),
  }),
  z.strictObject({ ...stamp, kind: z.literal("SETTLE"), authorization: fact }),
  z.strictObject({
    ...stamp,
    kind: z.literal("GRANT_USE"),
    tool: uint,
    by: resident,
    to: resident,
    until: at,
  }),
  z.strictObject({
    ...stamp,
    kind: z.literal("REPAIR"),
    tool: uint,
    by: resident,
    started: at,
    condition: bp,
    lot: uint,
    operationId,
  }),
]);

/** Only the external inventory request crosses this boundary. Contexts are prevalidated. */
export const economySchema = z.strictObject({
  formatVersion: z.literal(ECONOMY_FORMAT_VERSION),
  catalog: z.array(catalogueEntry),
  lots: z.array(lot),
  tools: z.array(tool),
  buildings: z.array(z.strictObject(physical)),
  events: z.array(event),
});

/** Opening assignments together with the journal to replay. */
export type EconomyRegistry = z.infer<typeof economySchema>;
/** One event with its effective time and stable fact id. */
export type EconomyEvent = z.infer<typeof event>;
export type EventOf<K extends EconomyEvent["kind"]> = Extract<EconomyEvent, { kind: K }>;
