/** Checked requests for one workshop day, in seconds, kilograms and full minutes. */
import { z } from "zod";

import type { Instant } from "./calendar.ts";
import { economySchema } from "./economy-schema.ts";
import type { VillageFactId, VillagePlaceId } from "./ids.ts";
import { routineDaySchema } from "./routine-schema.ts";
import { TRANSACTION_INT_MAX, type AccountId, type ResourceId } from "./transaction-types.ts";

/** Version of the recipes, allocation rules and input document. */
export const PRODUCTION_FORMAT_VERSION = 1;

const uint = z.int().min(0).max(TRANSACTION_INT_MAX);

function id<T extends number>() {
  return uint.transform((n) => (n + 0) as T);
}

const resource = id<ResourceId>();
const fact = id<VillageFactId>();
const instant = id<Instant>();
const source = z
  .strictObject({
    id: uint,
    account: id<AccountId>(),
    place: id<VillagePlaceId>(),
    from: instant,
    until: instant,
    quantity: uint,
    yield: uint.max(10),
  })
  .refine((row) => row.from < row.until);

const order = {
  work: fact,
  requested: uint.min(1),
  output: uint,
  resume: fact.optional(),
  stop: z.strictObject({ at: instant, loss: uint }).optional(),
};
const process = { ...order, lot: uint, tool: uint };
const request = z.discriminatedUnion("recipe", [
  z.strictObject({ ...order, recipe: z.literal("HARVEST") }),
  z.strictObject({
    ...process,
    recipe: z.literal("MILL"),
    output: uint.max(TRANSACTION_INT_MAX - 1),
  }),
  z.strictObject({ ...process, recipe: z.literal("BAKE") }),
]);

export const productionSchema = z.strictObject({
  formatVersion: z.literal(PRODUCTION_FORMAT_VERSION),
  drawKey: z.strictObject({ low: uint, high: uint }),
  resources: z.strictObject({ grain: resource, flour: resource, bran: resource, food: resource }),
  inventory: economySchema,
  source,
  routines: z.array(routineDaySchema).min(1),
  orders: z.array(request),
});

/** Physical document shared by an opportunity schedule and by confirmed employment. */
export const workshopSchema = productionSchema.omit({ routines: true });
export type WorkshopPlan = z.output<typeof workshopSchema>;

/** External request before identifier branding. */
export type ProductionRequest = z.input<typeof productionSchema>;
export type Plan = z.output<typeof productionSchema>;
export type WorkOrder = z.output<typeof request>;

/** Closed rule table. Each material quantity is a whole kilogram. */
export const RECIPES = {
  HARVEST: { input: 10, minutes: 30, cause: 1 },
  MILL: { input: 10, minutes: 60, cause: 2 },
  BAKE: { input: 8, minutes: 30, cause: 3 },
} as const;
