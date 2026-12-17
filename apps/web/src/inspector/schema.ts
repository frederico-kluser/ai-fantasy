/** Validated view of the engine data shown in the inspector. */
import { AI_ROLES, drawRecordSchema } from "@ai-fantasy/engine";
import { z } from "zod";

const count = z.int().min(0);
const row = z.strictObject({ label: z.string(), value: z.int() });
const group = z.strictObject({ name: z.string(), values: z.array(row) });

const person = z.strictObject({
  id: count,
  urge: z.int().nullable(),
  leave: z.int(),
  stay: z.int(),
  layers: z.array(group),
  bonds: z.array(
    z.strictObject({
      target: count,
      labels: z.array(z.string()),
      values: z.array(row),
    }),
  ),
  perceptions: z.array(z.strictObject({ target: count, values: z.array(row) })),
});

/** Only the details that can be presented safely as text leave the worker. */
export const inspectionSchema = z.strictObject({
  mode: z.enum(["NORMAL", "MOST_LIKELY"]),
  nextDraw: count,
  draws: z.array(drawRecordSchema),
  characters: z.array(person),
  calls: z.array(
    z.strictObject({
      role: z.enum(AI_ROLES),
      step: count,
      data: z.json(),
    }),
  ),
});

/** The view read on demand by the inspector. */
export type Inspection = z.infer<typeof inspectionSchema>;
/** Status, bonds and current perceptions of a present character. */
export type InspectedCharacter = z.infer<typeof person>;
