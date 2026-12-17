/**
 * Replay and fork (overview §9, simulation-model §15): a session is rebuilt
 * from its log alone (the setup, then each input in order), and the hash of
 * the state is checked after every step. The calls to the models are never
 * repeated: their recorded answers already became inputs. A fork replays the
 * log up to a step and continues from there; there are no state snapshots.
 */
import { openContinuation } from "../continuity/create.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { ENGINE_VERSION } from "../meta.ts";
import type { Presets } from "../presets/catalogs.ts";
import { PRESETS_VERSION } from "../presets/version.ts";
import { createScene, type SceneError } from "../scene/create.ts";
import { worldHash } from "../scene/state.ts";
import { step, type StepError } from "../scene/step.ts";
import type { SessionHeader, SessionLog, StepEntry } from "./log.ts";
import type { Session } from "./record.ts";

/** Why a log does not replay. */
export type ReplayError =
  | {
      readonly code: "ENGINE_VERSION" | "PRESETS_VERSION";
      readonly recorded: string;
      readonly current: string;
    }
  | { readonly code: "SETUP_REJECTED"; readonly error: SceneError }
  /** The world built from the setup is not the recorded one (other presets or grids). */
  | { readonly code: "WORLD_MISMATCH"; readonly expected: string; readonly actual: string }
  | { readonly code: "STEP_REJECTED"; readonly step: number; readonly error: StepError }
  /** The state after `step` (0: the creation) is not the recorded one. */
  | {
      readonly code: "HASH_MISMATCH";
      readonly step: number;
      readonly expected: string;
      readonly actual: string;
    }
  | { readonly code: "STEP_OUT_OF_RANGE"; readonly step: number; readonly steps: number };

function checkVersions(header: SessionHeader): Result<SessionHeader, ReplayError> {
  if (header.engineVersion !== ENGINE_VERSION) {
    return err({ code: "ENGINE_VERSION", recorded: header.engineVersion, current: ENGINE_VERSION });
  }
  if (header.presetsVersion !== PRESETS_VERSION) {
    return err({
      code: "PRESETS_VERSION",
      recorded: header.presetsVersion,
      current: PRESETS_VERSION,
    });
  }
  return ok(header);
}

/** The session of tick 0 rebuilt from the header, with its world and hash checked. */
function recreate(presets: Presets, header: SessionHeader): Result<Session, ReplayError> {
  const created =
    header.setup["kind"] === "CONTINUATION"
      ? openContinuation(presets, header.setup)
      : createScene(presets, header.setup);
  if (!created.ok) {
    return err({ code: "SETUP_REJECTED", error: created.error });
  }
  const { state, hash } = created.value;
  const world = worldHash(state.world);
  if (world !== header.worldHash) {
    return err({ code: "WORLD_MISMATCH", expected: header.worldHash, actual: world });
  }
  if (hash !== header.hash) {
    return err({ code: "HASH_MISMATCH", step: 0, expected: header.hash, actual: hash });
  }
  return ok({ state, log: { header, entries: [] }, steps: 0 });
}

/**
 * Replays the next entry of an already opened recording and checks its hash.
 * The source log remains with the caller, so playback can advance without rebuilding the prefix.
 */
export function replayRecordedStep(
  session: Session,
  entry: StepEntry,
): Result<Session, ReplayError> {
  const stepped = step(session.state, entry.input);
  if (!stepped.ok) {
    return err({ code: "STEP_REJECTED", step: entry.step, error: stepped.error });
  }
  const { hash, state } = stepped.value;
  if (hash !== entry.hash) {
    return err({ code: "HASH_MISMATCH", step: entry.step, expected: entry.hash, actual: hash });
  }
  return ok({ ...session, state, steps: entry.step });
}

/** The log replayed through step `last`, with the lines of those steps. */
function replayThrough(
  presets: Presets,
  log: SessionLog,
  last: number,
): Result<Session, ReplayError> {
  const versions = checkVersions(log.header);
  let replayed = versions.ok ? recreate(presets, log.header) : versions;
  for (const entry of log.entries) {
    if (!replayed.ok) {
      return replayed;
    }
    if (entry.kind === "step" && entry.step <= last) {
      replayed = replayRecordedStep(replayed.value, entry);
    }
  }
  if (!replayed.ok) {
    return replayed;
  }
  const entries = log.entries.filter((entry) => entry.step <= last);
  return ok({ ...replayed.value, log: { header: log.header, entries } });
}

/** The number of steps a log records. */
export function stepsOf(log: SessionLog): number {
  return log.entries.filter((entry) => entry.kind === "step").length;
}

/**
 * Replays a session from its log (simulation-model §15): the scene is created
 * again from the setup, every recorded input is stepped in order, and the hash
 * is checked at the creation and after every step. Same engine, presets, setup
 * and inputs give the same states, on any machine.
 *
 * @returns the session at its last step (ready to go on), or the first
 * difference: another engine or presets version, a refused setup or input, or
 * the first step whose hash is not the recorded one.
 */
export function replay(presets: Presets, log: SessionLog): Result<Session, ReplayError> {
  return replayThrough(presets, log, stepsOf(log));
}

/**
 * Forks a session at step `at` (0: right after the creation): the log is
 * replayed through that step, hashes checked, and the session continues from
 * there with whatever input comes next. The log given is not changed.
 *
 * @returns the session at step `at`, with the lines through it, or why it
 * cannot be rebuilt (`STEP_OUT_OF_RANGE` when the log has fewer steps).
 */
export function fork(presets: Presets, log: SessionLog, at: number): Result<Session, ReplayError> {
  const steps = stepsOf(log);
  if (!Number.isSafeInteger(at) || at < 0 || at > steps) {
    return err({ code: "STEP_OUT_OF_RANGE", step: at, steps });
  }
  return replayThrough(presets, log, at);
}
