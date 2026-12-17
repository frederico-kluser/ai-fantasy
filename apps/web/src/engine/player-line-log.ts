import {
  actLabelSchema,
  canonicalize,
  recordAiCall,
  type ActLabel,
  type AiCallEntry,
  type FactId,
  type LogEntry,
  type Session,
  type SessionLog,
  type SessionStep,
} from "@ai-fantasy/engine";
import { z } from "zod";

import {
  directCandidate,
  playerLineCallRecordSchema,
  playerLineOutcomeSchema,
  playerLinePresentationSchema,
  recordPlayerLineSchema,
  type PlayerLinePresentation,
  type PlayerLineReference,
  type RecordPlayerLine,
} from "./player-line-protocol.ts";

/** One typed line in the denominator of the SOM metric, including fallbacks. */
export const playerLineReadSchema = recordPlayerLineSchema.omit({ point: true }).extend({
  kind: z.literal("PLAYER_LINE_READ"),
  readingId: z.int().min(0),
  response: playerLineOutcomeSchema,
  record: playerLineCallRecordSchema,
});

/** How one input reached the engine after a reading or a fallback. */
export const playerLineApplicationModeSchema = z.enum(["DIRECT", "CONFIRMED", "CORRECTED", "MENU"]);

/** One typed-line attempt as stored in the session log under the systemOne role. */
export type PlayerLineRead = z.infer<typeof playerLineReadSchema>;

/** A later step uses this payload to link the accepted label to the original reading. */
export const playerLineAppliedSchema = z.strictObject({
  kind: z.literal("PLAYER_LINE_APPLIED"),
  readingId: z.int().min(0),
  mode: playerLineApplicationModeSchema,
  act: actLabelSchema,
  fact: z.int().min(0).nullable(),
});

/** Combined display and evaluation data for a player line; independent of the step hash. */
export const playerLineLogSchema = z.discriminatedUnion("kind", [
  playerLineReadSchema,
  playerLineAppliedSchema,
]);

/** A reading or a linked application as stored in the presentation log. */
export type PlayerLineLog = z.infer<typeof playerLineLogSchema>;

/** Appends a reading at the current step and gives it a stable index in this log. */
export function recordRead(session: Session, input: RecordPlayerLine) {
  const {
    point,
    line,
    response: { record, ...response },
  } = input;
  const readingId = session.log.entries.length;
  const reading: PlayerLineRead = { kind: "PLAYER_LINE_READ", readingId, line, response, record };
  return {
    session: recordAiCall(session, "systemOne", reading),
    reference: { point, readingId } satisfies PlayerLineReference,
  };
}

function readingAt(log: SessionLog, readingId: number, step: number): PlayerLineRead | undefined {
  const entry = log.entries[readingId];
  if (entry?.kind !== "ai" || entry.role !== "systemOne" || entry.step !== step) {
    return undefined;
  }
  const record = playerLineReadSchema.safeParse(entry.call);
  return record.success && record.data.readingId === readingId ? record.data : undefined;
}

/** Reads back a recorded player line belonging to this decision step. */
export function readingFor(session: Session, readingId: number): PlayerLineRead | undefined {
  return readingAt(session.log, readingId, session.steps);
}

function keptOriginal(mode: z.infer<typeof playerLineApplicationModeSchema>): boolean {
  return mode === "DIRECT" || mode === "CONFIRMED";
}

function spokenLine(log: SessionLog, entry: AiCallEntry): PlayerLinePresentation | undefined {
  if (entry.role !== "systemOne") {
    return undefined;
  }
  const applied = playerLineAppliedSchema.safeParse(entry.call).data;
  if (applied === undefined || !keptOriginal(applied.mode)) {
    return undefined;
  }
  const read = readingAt(log, applied.readingId, entry.step - 1);
  return read?.response.outcome === "READ"
    ? playerLinePresentationSchema.safeParse({ fact: applied.fact, line: read.line }).data
    : undefined;
}

const speechEvent = z.object({
  kind: z.literal("RenderRequested"),
  fact: playerLinePresentationSchema.shape.fact,
});

function factSpokenBy(entry: LogEntry): FactId | undefined {
  return entry.kind === "event" && entry.event.kind === "RenderRequested"
    ? speechEvent.safeParse(entry.event).data?.fact
    : undefined;
}

/** Rebuilds typed presentation from the log even when it has no transcript snapshot. */
export function spokenLinesThrough(log: SessionLog, through: number) {
  const spoken = new Set<FactId>();
  const lines = new Map<FactId, PlayerLinePresentation>();
  for (const entry of log.entries) {
    if (entry.step > through) {
      continue;
    }
    const fact = factSpokenBy(entry);
    if (fact !== undefined) {
      spoken.add(fact);
    }
    if (entry.kind !== "ai") {
      continue;
    }
    const authored = spokenLine(log, entry);
    if (authored !== undefined && spoken.has(authored.fact)) {
      lines.set(authored.fact, authored);
    }
  }
  return lines;
}

function modeOf(response: PlayerLineRead["response"], act: ActLabel) {
  if (response.outcome === "MENU") {
    return "MENU";
  }
  if (canonicalize(response.reading.candidate) !== canonicalize(act)) {
    return "CORRECTED";
  }
  return directCandidate(response.reading) === null ? "CONFIRMED" : "DIRECT";
}

/** Appends the applied label after the engine has accepted the step. */
function recordApplied(session: Session, read: PlayerLineRead, act: ActLabel, fact: FactId | null) {
  const mode = modeOf(read.response, act);
  const record = { kind: "PLAYER_LINE_APPLIED", readingId: read.readingId, mode, act, fact };
  return {
    session: recordAiCall(session, "systemOne", record),
    unchanged: keptOriginal(mode),
  };
}

/** Wraps an accepted engine step with its linked presentation and evaluation records. */
export function finishPlayerLine(
  step: SessionStep,
  read: PlayerLineRead | null,
  act: ActLabel | null,
) {
  const { result, session } = step;
  if (read === null || act === null) {
    return { session };
  }
  const resolved = result.events.find((event) => event.kind === "ActResolved");
  const fact = resolved?.fact ?? null;
  const recorded = recordApplied(session, read, act, fact);
  const speaks = result.events.some(
    (event) => event.kind === "RenderRequested" && event.fact === fact,
  );
  return {
    session: recorded.session,
    playerLine:
      recorded.unchanged && speaks && fact !== null ? { fact, line: read.line } : undefined,
  };
}
