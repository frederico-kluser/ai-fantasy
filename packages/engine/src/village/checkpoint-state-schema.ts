/**
 * Zod shapes of the closed village state and replay log records (ARQ-02).
 * The schemas describe the outside data read from disk or another process;
 * semantic rules (canonical order, counters, signatures) are checked by the
 * checkpoint codec after the shape passes.
 */
import { z } from "zod";

import type { Instant } from "./calendar.ts";
import type { PassiveCounterId, VillageDecision } from "./advance-types.ts";
import type {
  AccountId,
  EffectId,
  OperationId,
  ReservationId,
  ResourceId,
} from "./transaction-types.ts";
import type { VillageFactId } from "./ids.ts";
import { DRAW_DOMAINS } from "./draws.ts";
import { SCHEDULE_PHASES } from "./schedule.ts";
import { TRANSACTION_INT_MAX } from "./transaction-types.ts";

const nonNegInt = z.int().min(0);
const u32 = z.int().min(0).max(TRANSACTION_INT_MAX);
const positiveInt = z.int().min(1);
const digestSchema = z.string().regex(/^[0-9a-f]{16}$/);
const instantNonNeg = nonNegInt.transform((value) => value as Instant);
const instantU32 = u32.transform((value) => value as Instant);

function branded<T extends number>(schema: z.ZodNumber) {
  return schema.transform((value) => value as T);
}

const factIdSchema = branded<VillageFactId>(u32);
const accountIdSchema = branded<AccountId>(u32);
const effectIdSchema = branded<EffectId>(u32);
const operationIdSchema = branded<OperationId>(u32);
const reservationIdSchema = branded<ReservationId>(u32);
const resourceIdSchema = branded<ResourceId>(u32);
const counterIdSchema = branded<PassiveCounterId>(nonNegInt);

const phaseSchema = z.enum(SCHEDULE_PHASES);
const domainSchema = z.enum(DRAW_DOMAINS);

/** TEM-02 key shared by checkpoint and family records. */
export const drawKeySchema = z.strictObject({ low: u32, high: u32 });
const drawAddressSchema = z.strictObject({
  version: z.int().min(1),
  domain: domainSchema,
  purpose: nonNegInt,
  entity: u32,
  instant: u32,
  cause: nonNegInt,
  position: nonNegInt,
});
const drawSpecSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("UNIFORM"), bound: positiveInt }),
  z.strictObject({ kind: z.literal("WEIGHTED"), weights: z.array(nonNegInt) }),
]);
const drawSupportSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("UNIFORM"), count: positiveInt }),
  z.strictObject({ kind: z.literal("WEIGHTED"), indices: z.array(nonNegInt) }),
]);
/** TEM-02 receipt shared by checkpoint and family records. */
export const drawReceiptSchema = z.strictObject({
  key: drawKeySchema,
  address: drawAddressSchema,
  spec: drawSpecSchema,
  rejectionLimit: z.int().min(1),
  attempt: nonNegInt,
  ceiling: z.int().min(1).max(4_294_967_296),
  value: u32,
  outcome: nonNegInt,
  support: drawSupportSchema,
  mass: positiveInt,
  nextAddress: drawAddressSchema.nullable(),
});
const drawLedgerSchema = z.strictObject({ receipts: z.array(drawReceiptSchema) });

const scheduleCauseSchema = z.strictObject({
  eventId: factIdSchema,
  revision: positiveInt,
});
const scheduleEntrySchema = z.strictObject({
  eventId: factIdSchema,
  revision: positiveInt,
  instant: instantNonNeg,
  wave: nonNegInt,
  phase: phaseSchema,
  cause: scheduleCauseSchema.nullable(),
});
const cancelledScheduleSchema = z.strictObject({
  eventId: factIdSchema,
  revision: positiveInt,
});
const scheduleAgendaSchema = z.strictObject({
  entries: z.array(scheduleEntrySchema),
  cancelled: z.array(cancelledScheduleSchema),
});
const scheduleActionSchema = z.discriminatedUnion("kind", [
  z.strictObject({
    kind: z.literal("SCHEDULE"),
    eventId: factIdSchema,
    instant: instantNonNeg,
    phase: phaseSchema,
  }),
  z.strictObject({
    kind: z.literal("RESCHEDULE"),
    eventId: factIdSchema,
    expectedRevision: positiveInt,
    instant: instantNonNeg,
    phase: phaseSchema,
  }),
  z.strictObject({
    kind: z.literal("CANCEL"),
    eventId: factIdSchema,
    expectedRevision: positiveInt,
  }),
]);

const balanceSchema = z.strictObject({ account: accountIdSchema, amount: nonNegInt });
const resourceSchema = z.strictObject({ resource: resourceIdSchema, capacity: positiveInt });
const reservationSchema = z.strictObject({
  id: reservationIdSchema,
  resource: resourceIdSchema,
  holder: accountIdSchema,
  quantity: positiveInt,
  start: instantNonNeg,
  end: instantNonNeg,
  operationId: operationIdSchema,
  line: nonNegInt,
  createdBy: effectIdSchema,
});
const conflictSchema = z.discriminatedUnion("code", [
  z.strictObject({
    code: z.literal("OPERATION_CONFLICT"),
    existingContentHash: z.string().nullable(),
  }),
  z.strictObject({ code: z.literal("NO_RIGHT") }),
  z.strictObject({ code: z.literal("DEADLINE_PASSED"), deadline: instantNonNeg }),
  z.strictObject({
    code: z.literal("INVALID_INTERVAL"),
    line: nonNegInt,
    resource: resourceIdSchema,
  }),
  z.strictObject({
    code: z.literal("UNKNOWN_RESOURCE"),
    line: nonNegInt,
    resource: resourceIdSchema,
  }),
  z.strictObject({
    code: z.literal("SLOT_UNAVAILABLE"),
    line: nonNegInt,
    resource: resourceIdSchema,
    required: nonNegInt,
    available: nonNegInt,
    blockingReservation: reservationIdSchema.nullable(),
    blockingOperation: operationIdSchema.nullable(),
  }),
  z.strictObject({
    code: z.literal("INSUFFICIENT_BALANCE"),
    line: nonNegInt,
    account: accountIdSchema,
    required: nonNegInt,
    available: nonNegInt,
  }),
  z.strictObject({
    code: z.literal("SELF_TRANSFER"),
    line: nonNegInt,
    account: accountIdSchema,
  }),
  z.strictObject({
    code: z.literal("AMOUNT_OVERFLOW"),
    line: nonNegInt,
    account: accountIdSchema,
    required: nonNegInt,
    available: nonNegInt,
  }),
]);
const receiptSchema = z.strictObject({
  operationId: operationIdSchema,
  contentHash: digestSchema,
  kind: z.enum(["SHOCK", "CONTRACT", "INTENTION"]),
  status: z.enum(["APPLIED", "REFUSED", "OVERDUE", "CONFLICT"]),
  instant: instantNonNeg,
  effects: z.array(effectIdSchema),
  conflict: conflictSchema.nullable(),
});
const effectHeaderFields = {
  id: effectIdSchema,
  instant: instantNonNeg,
  phase: phaseSchema,
  operationId: operationIdSchema.nullable(),
  line: nonNegInt.nullable(),
  causes: z.array(effectIdSchema),
};
const effectSchema = z.discriminatedUnion("kind", [
  z.strictObject({
    ...effectHeaderFields,
    kind: z.literal("BALANCE"),
    account: accountIdSchema,
    delta: z.int(),
  }),
  z.strictObject({
    ...effectHeaderFields,
    kind: z.literal("RESERVE"),
    resource: resourceIdSchema,
    holder: accountIdSchema,
    quantity: positiveInt,
    start: instantNonNeg,
    end: instantNonNeg,
    reservation: reservationIdSchema,
  }),
  z.strictObject({
    ...effectHeaderFields,
    kind: z.literal("RELEASE"),
    resource: resourceIdSchema,
    holder: accountIdSchema,
    quantity: positiveInt,
    start: instantNonNeg,
    end: instantNonNeg,
    reservation: reservationIdSchema,
  }),
  z.strictObject({
    ...effectHeaderFields,
    kind: z.literal("OVERDUE"),
    debtor: accountIdSchema,
    creditor: accountIdSchema,
    amount: nonNegInt,
  }),
]);
const transactionStateSchema = z.strictObject({
  instant: instantU32,
  drawKey: drawKeySchema,
  balances: z.array(balanceSchema),
  resources: z.array(resourceSchema),
  reservations: z.array(reservationSchema),
  nextReservation: u32,
  draws: drawLedgerSchema,
  receipts: z.array(receiptSchema),
  effects: z.array(effectSchema),
  nextEffect: u32,
});

const reserveLineSchema = z.strictObject({
  kind: z.literal("RESERVE"),
  resource: resourceIdSchema,
  holder: accountIdSchema,
  quantity: positiveInt,
  start: instantNonNeg,
  end: instantNonNeg,
});
const transferLineSchema = z.strictObject({
  kind: z.literal("TRANSFER"),
  from: accountIdSchema,
  to: accountIdSchema,
  amount: nonNegInt,
});
const lineSchema = z.discriminatedUnion("kind", [reserveLineSchema, transferLineSchema]);
const shockSchema = z.strictObject({
  operationId: operationIdSchema,
  account: accountIdSchema,
  delta: z.int(),
  cause: effectIdSchema.nullable(),
});
const contractSchema = z.strictObject({
  operationId: operationIdSchema,
  debtor: accountIdSchema,
  creditor: accountIdSchema,
  amount: nonNegInt,
  cause: effectIdSchema.nullable(),
});
const intentionSchema = z.strictObject({
  operationId: operationIdSchema,
  right: nonNegInt,
  urgency: nonNegInt,
  deadline: instantNonNeg.nullable(),
  waiting: nonNegInt,
  cause: effectIdSchema.nullable(),
  lines: z.array(lineSchema),
});

const thresholdSchema = z.strictObject({
  level: z.int(),
  direction: z.enum(["RISE", "FALL"]),
});
const counterSchema = z.strictObject({
  id: counterIdSchema,
  level: z.int(),
  remainder: z.int(),
  rate: z.int(),
  scale: z.int().min(1),
  min: z.int(),
  max: z.int(),
  thresholds: z.array(thresholdSchema),
});
const crossingSchema = z.strictObject({
  counterId: counterIdSchema,
  level: z.int(),
  direction: z.enum(["RISE", "FALL"]),
});

const decisionShapeSchema = z.strictObject({
  actions: z.array(scheduleActionSchema).optional(),
  shocks: z.array(shockSchema).optional(),
  contracts: z.array(contractSchema).optional(),
  intentions: z.array(intentionSchema).optional(),
  counters: z.array(counterSchema).optional(),
});
type DecisionShape = z.infer<typeof decisionShapeSchema>;

function buildDecision(raw: DecisionShape): VillageDecision {
  const decision: { -readonly [K in keyof VillageDecision]: VillageDecision[K] } = {};
  if (raw.actions !== undefined) decision.actions = raw.actions;
  if (raw.shocks !== undefined) decision.shocks = raw.shocks;
  if (raw.contracts !== undefined) decision.contracts = raw.contracts;
  if (raw.intentions !== undefined) decision.intentions = raw.intentions;
  if (raw.counters !== undefined) decision.counters = raw.counters;
  return decision;
}

const decisionSchema = decisionShapeSchema.transform(buildDecision);
const outcomeSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("REACHED"), instant: instantNonNeg }),
  z.strictObject({ kind: z.literal("IDLE"), instant: instantNonNeg }),
  z.strictObject({
    kind: z.literal("THRESHOLD"),
    instant: instantNonNeg,
    crossings: z.array(crossingSchema),
  }),
  z.strictObject({ kind: z.literal("PAUSED"), instant: instantNonNeg }),
]);
const advanceRecordSchema = z.strictObject({
  instant: instantNonNeg,
  processed: z.array(scheduleEntrySchema),
  issued: z.array(receiptSchema),
  replayed: z.array(receiptSchema),
  effects: z.array(effectSchema),
  draws: z.array(drawReceiptSchema),
  crossings: z.array(crossingSchema),
});
const wakeSchema = z.strictObject({
  instant: instantNonNeg,
  entry: scheduleEntrySchema.nullable(),
  counterIds: z.array(counterIdSchema),
});
const commandSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("ADVANCE"), target: instantU32 }),
  z.strictObject({ kind: z.literal("PAUSE"), paused: z.boolean() }),
]);
const recordedDecisionSchema = z.strictObject({
  entry: scheduleEntrySchema,
  decision: decisionSchema,
});
const logRecordSchema = z.strictObject({
  command: commandSchema,
  decisions: z.array(recordedDecisionSchema),
  outcome: outcomeSchema.nullable(),
  history: z.array(advanceRecordSchema),
  nextWake: wakeSchema.nullable(),
  stateHash: digestSchema,
});

export {
  counterSchema,
  digestSchema,
  drawLedgerSchema,
  logRecordSchema,
  scheduleAgendaSchema,
  scheduleEntrySchema,
  transactionStateSchema,
};
