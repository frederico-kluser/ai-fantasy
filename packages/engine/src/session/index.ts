/**
 * Public part of the session module (overview §3.1 and §8, simulation-model
 * §15): the canonical serialization and the hash of the state, the session
 * log in JSONL, recording a session, replaying it with the hash checked at
 * every step, and forking it at any step.
 */
export { canonicalize } from "./canonical.ts";
export { hashState } from "./hash.ts";
export {
  AI_ROLES,
  drawRecordSchema,
  parseSessionLog,
  serializeSessionLog,
  SESSION_FORMAT_VERSION,
  type AiCallEntry,
  type AiRole,
  type DrawEntry,
  type EventEntry,
  type LogEntry,
  type LogError,
  type LoggedEvent,
  type SessionHeader,
  type SessionLog,
  type StepEntry,
} from "./log.ts";
export {
  advanceObservedSession,
  advanceSession,
  recordAiCall,
  startSession,
  startSliceSession,
  type ObservedSessionStep,
  type Session,
  type SessionStep,
} from "./record.ts";
export { fork, replay, replayRecordedStep, stepsOf, type ReplayError } from "./replay.ts";
