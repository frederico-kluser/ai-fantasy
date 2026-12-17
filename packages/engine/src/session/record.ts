/**
 * Recording a session (overview §8, simulation-model §15): the scene and its
 * log grow together, step by step. The log keeps the header, every input with
 * the hash after its step, every draw, every event and the calls to the models
 * the caller records; a replay rebuilds the same states from it.
 */
import { type Result, err, ok } from "../domain/result.ts";
import { createSlice } from "../continuity/create.ts";
import { ENGINE_VERSION } from "../meta.ts";
import type { Presets } from "../presets/catalogs.ts";
import { PRESETS_VERSION } from "../presets/version.ts";
import { createScene, type InitialScene, type SceneError } from "../scene/create.ts";
import type { EngineInput } from "../scene/input.ts";
import { worldHash, type SceneState } from "../scene/state.ts";
import { step, stepWithTrace, type StepError, type StepResult } from "../scene/step.ts";
import type { DecisionTrace } from "../scene/trace.ts";
import {
  SESSION_FORMAT_VERSION,
  type AiRole,
  type LogEntry,
  type SessionHeader,
  type SessionLog,
} from "./log.ts";

/** A session being played: the current state, the log so far and the steps done. */
export interface Session {
  readonly state: SceneState;
  readonly log: SessionLog;
  /** The number of the last step recorded: 0 right after the creation. */
  readonly steps: number;
}

/** A session after one more step, with the result of that step. */
export interface SessionStep {
  readonly session: Session;
  readonly result: StepResult;
}

/** One recorded session step plus a separate passive diagnostic. */
export interface ObservedSessionStep extends SessionStep {
  readonly trace: DecisionTrace;
}

/**
 * Creates the scene of `setup` (see `createScene`) and starts its log: the
 * header with the versions, the setup and the hashes, then the draws of the
 * creation as step 0.
 *
 * @returns the session at tick 0, or why the setup cannot open a scene.
 */
export function startSession(presets: Presets, setup: unknown): Result<Session, SceneError> {
  return recordOpening(createScene(presets, setup));
}

/** Opens a continuation and records a complete starting point for independent replay. */
export function startSliceSession(
  presets: Presets,
  campaign: unknown,
  setup: unknown,
  sceneSeed: number,
): Result<Session, SceneError> {
  return recordOpening(createSlice(presets, campaign, setup, sceneSeed));
}

function recordOpening(
  created: Result<InitialScene & { readonly setup: Readonly<Record<string, unknown>> }, SceneError>,
): Result<Session, SceneError> {
  if (!created.ok) {
    return created;
  }
  const { state, draws, hash } = created.value;
  const header: SessionHeader = {
    kind: "header",
    formatVersion: SESSION_FORMAT_VERSION,
    engineVersion: ENGINE_VERSION,
    presetsVersion: PRESETS_VERSION,
    setup: created.value.setup,
    worldHash: worldHash(state.world),
    hash,
  };
  const entries = draws.map((draw): LogEntry => ({ kind: "draw", step: 0, draw }));
  return ok({ state, log: { header, entries }, steps: 0 });
}

/**
 * Runs one step of the session (see `step`) and records it: the step line,
 * then its draws and its events.
 *
 * @returns the session one step further with the step's result, or why the
 * input was refused (the session stays as it was).
 */
export function advanceSession(
  session: Session,
  input: EngineInput | null = null,
): Result<SessionStep, StepError> {
  const stepped = step(session.state, input);
  if (!stepped.ok) {
    return err(stepped.error);
  }
  return ok(appendStep(session, input, stepped.value));
}

/** Records the same canonical step and exposes its trace independently of the log. */
export function advanceObservedSession(
  session: Session,
  input: EngineInput | null = null,
): Result<ObservedSessionStep, StepError> {
  const stepped = stepWithTrace(session.state, input);
  if (!stepped.ok) {
    return err(stepped.error);
  }
  const { result, trace } = stepped.value;
  return ok({ ...appendStep(session, input, result), trace });
}

function appendStep(session: Session, input: EngineInput | null, result: StepResult): SessionStep {
  const number = session.steps + 1;
  const entries: LogEntry[] = [
    ...session.log.entries,
    { kind: "step", step: number, input, hash: result.hash },
    ...result.draws.map((draw): LogEntry => ({ kind: "draw", step: number, draw })),
    ...result.events.map((event): LogEntry => ({ kind: "event", step: number, event })),
  ];
  const log = { header: session.log.header, entries };
  return { session: { state: result.state, log, steps: number }, result };
}

/**
 * Records a call to a model after the steps done so far (ai-integration §6):
 * the caller passes the request without the key, the raw answer, the reading,
 * the validation, the time and the cost. The engine never reads it back.
 */
export function recordAiCall(
  session: Session,
  role: AiRole,
  call: Readonly<Record<string, unknown>>,
): Session {
  const entry: LogEntry = { kind: "ai", step: session.steps, role, call };
  return { ...session, log: { ...session.log, entries: [...session.log.entries, entry] } };
}
