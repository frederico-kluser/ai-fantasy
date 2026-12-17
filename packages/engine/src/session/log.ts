/**
 * The session log (overview §8, simulation-model §15): a JSONL text, one JSON
 * object per line, ending with a line break. The first line is the header
 * (format, engine and presets versions, the setup with its seeds, the hashes
 * of the world and of tick 0); then, for each step `n` (1, 2, 3…), its line
 * (the input and the hash after it) followed by its draws and events, and the
 * calls to the models recorded meanwhile. The draws of the creation come
 * right after the header, as step 0.
 *
 * The log is data from outside when it is read back, so every line is checked
 * by a schema, and a bad line is refused with its number.
 */
import { z } from "zod";

import type { CharacterId } from "../domain/ids.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { DrawRecord } from "../rng/drawer.ts";
import { STREAMS } from "../rng/state.ts";
import { EVENT_KINDS, type EngineEvent } from "../scene/events.ts";
import { engineInputSchema, type EngineInput } from "../scene/input.ts";

/** The version of the log format (overview §8: `formatVersion` in the header). */
export const SESSION_FORMAT_VERSION = 1;

/** The roles of the models whose calls a log records (ai-integration §6). */
export const AI_ROLES = ["systemOne", "textModel"] as const;

/** The role of a model call. */
export type AiRole = (typeof AI_ROLES)[number];

/** The first line of a log. */
export interface SessionHeader {
  readonly kind: "header";
  readonly formatVersion: typeof SESSION_FORMAT_VERSION;
  readonly engineVersion: string;
  readonly presetsVersion: string;
  /** The setup the scene was created from (seeds included; names are presentation, out of the hash). */
  readonly setup: Readonly<Record<string, unknown>>;
  /** Optional presentation data, preserved by replay and excluded from simulation. */
  readonly presentation?: Readonly<Record<string, unknown>> | undefined;
  /** The hash of the world (see `worldHash`). */
  readonly worldHash: string;
  /** The hash of the state of tick 0. */
  readonly hash: string;
}

/** A step: its input (or none) and the hash of the state after it. */
export interface StepEntry {
  readonly kind: "step";
  /** 1 for the first step. */
  readonly step: number;
  readonly input: EngineInput | null;
  readonly hash: string;
}

/** A draw of a step (0: the creation of the scene). */
export interface DrawEntry {
  readonly kind: "draw";
  readonly step: number;
  readonly draw: DrawRecord;
}

/** An event as the log keeps it: its kind and tick are checked, the rest kept as written. */
export interface LoggedEvent {
  readonly kind: EngineEvent["kind"];
  readonly tick: number;
}

/** An event of a step. */
export interface EventEntry {
  readonly kind: "event";
  readonly step: number;
  readonly event: LoggedEvent;
}

/**
 * A call to a model (ai-integration §6), recorded after `step` steps: the
 * request without the key, the raw answer, the reading, the validation, the
 * time and the cost, as the caller wrote them. The engine never reads it.
 */
export interface AiCallEntry {
  readonly kind: "ai";
  readonly step: number;
  readonly role: AiRole;
  readonly call: Readonly<Record<string, unknown>>;
}

/** A line of the log after the header. */
export type LogEntry = StepEntry | DrawEntry | EventEntry | AiCallEntry;

/** A session log: the header and the lines after it, in order. */
export interface SessionLog {
  readonly header: SessionHeader;
  readonly entries: readonly LogEntry[];
}

/** Why a log text could not be read. */
export interface LogError {
  readonly code: "MALFORMED_LINE";
  /** The number of the line, from 1. */
  readonly line: number;
  readonly message: string;
}

const hashSchema = z.string().regex(/^[0-9a-f]{16}$/);
const countSchema = z.int().min(0);
const objectSchema = z.record(z.string(), z.unknown());

const headerSchema = z.strictObject({
  kind: z.literal("header"),
  formatVersion: z.literal(SESSION_FORMAT_VERSION),
  engineVersion: z.string().min(1),
  presetsVersion: z.string().min(1),
  setup: objectSchema,
  presentation: objectSchema.optional(),
  worldHash: hashSchema,
  hash: hashSchema,
});

/** The shape of a draw in the log (simulation-model §15). */
export const drawRecordSchema: z.ZodType<DrawRecord> = z
  .strictObject({
    seq: countSchema,
    tick: countSchema,
    stream: z.enum(STREAMS),
    kind: z.enum(["RAW", "CHANCE", "WEIGHTED"]),
    purpose: z.string().min(1),
    target: countSchema.optional(),
    bound: z.int().min(1),
    value: countSchema,
    p: countSchema.optional(),
    outcome: countSchema,
    forced: z.literal(true).optional(),
    mode: z.literal("MOST_LIKELY").optional(),
  })
  .transform(({ target, p, forced, mode, ...draw }) => ({
    ...draw,
    // The target was just checked as a safe integer ≥ 0: a character id.
    ...(target === undefined ? {} : { target: target as CharacterId }),
    ...(p === undefined ? {} : { p }),
    ...(forced === undefined ? {} : { forced }),
    ...(mode === undefined ? {} : { mode }),
  }));

const entrySchema: z.ZodType<LogEntry> = z.discriminatedUnion("kind", [
  z.strictObject({
    kind: z.literal("step"),
    step: z.int().min(1),
    input: engineInputSchema.nullable(),
    hash: hashSchema,
  }),
  z.strictObject({ kind: z.literal("draw"), step: countSchema, draw: drawRecordSchema }),
  z.strictObject({
    kind: z.literal("event"),
    step: z.int().min(1),
    event: z.looseObject({ kind: z.enum(EVENT_KINDS), tick: countSchema }),
  }),
  z.strictObject({
    kind: z.literal("ai"),
    step: countSchema,
    role: z.enum(AI_ROLES),
    call: objectSchema,
  }),
]);

function malformed(line: number, message: string): LogError {
  return { code: "MALFORMED_LINE", line, message };
}

/** The value of one line through `schema`, or why the line is malformed. */
function readLine<T>(text: string, line: number, schema: z.ZodType<T>): Result<T, LogError> {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return err(malformed(line, "not a JSON value"));
  }
  const parsed = schema.safeParse(value);
  if (parsed.success) {
    return ok(parsed.data);
  }
  const [issue] = parsed.error.issues;
  const where = issue === undefined || issue.path.length === 0 ? "" : `${issue.path.join(".")}: `;
  return err(malformed(line, `${where}${issue?.message ?? "invalid"}`));
}

/** Whether `entry` comes in order: steps one after the other, the rest under the last step. */
function inOrder(entry: LogEntry, steps: number): boolean {
  return entry.kind === "step" ? entry.step === steps + 1 : entry.step === steps;
}

/** The lines after the header, each checked and in order. */
function readEntries(lines: readonly string[]): Result<LogEntry[], LogError> {
  const entries: LogEntry[] = [];
  let steps = 0;
  for (const [index, text] of lines.entries()) {
    const line = index + 2;
    const read = readLine(text, line, entrySchema);
    if (!read.ok) {
      return read;
    }
    if (!inOrder(read.value, steps)) {
      return err(malformed(line, `out of order: expected a line of step ${steps}`));
    }
    steps = read.value.kind === "step" ? read.value.step : steps;
    entries.push(read.value);
  }
  return ok(entries);
}

/**
 * Reads a session log written by {@link serializeSessionLog} (or saved by the
 * server, overview §8). Each line must be a JSON object of its kind, the
 * steps numbered 1, 2, 3… in order, and every draw, event or model call must
 * follow the line of its step.
 *
 * @returns the log, or the first malformed line with its number (from 1).
 * @example
 * const log = parseSessionLog(text); // { ok: false, error: { code: "MALFORMED_LINE", line: 3, … } }
 */
export function parseSessionLog(text: string): Result<SessionLog, LogError> {
  const lines = text.split("\n");
  const last = lines.pop();
  if (last !== "") {
    return err(malformed(lines.length + 1, "the log must end with a line break"));
  }
  const [first = "", ...rest] = lines;
  const header = readLine(first, 1, headerSchema);
  if (!header.ok) {
    return header;
  }
  const entries = readEntries(rest);
  return entries.ok ? ok({ header: header.value, entries: entries.value }) : entries;
}

/**
 * Writes a session log as JSONL: one JSON object per line, the header first,
 * each line ending with `\n`. The same log always gives the same text.
 */
export function serializeSessionLog(log: SessionLog): string {
  return [log.header, ...log.entries].map((line) => `${JSON.stringify(line)}\n`).join("");
}
