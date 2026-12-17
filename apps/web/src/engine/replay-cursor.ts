/** Incremental playback of a checked recording, separate from the running scene. */
import {
  err,
  fork,
  ok,
  replayRecordedStep,
  type Presets,
  type ReplayError,
  type Result,
  type Session,
  type SessionLog,
  type StepEntry,
} from "@ai-fantasy/engine";

/** Walks through the source without changing or replacing the live session. */
export class ReplayCursor {
  readonly log: SessionLog;
  readonly entries: readonly StepEntry[];
  current: Session;
  private readonly presets: Presets;

  constructor(presets: Presets, log: SessionLog, initial: Session) {
    this.presets = presets;
    this.log = log;
    this.entries = log.entries.filter((entry) => entry.kind === "step");
    this.current = initial;
  }

  get lastStep(): number {
    return this.entries.length;
  }

  get hash(): string {
    return this.entries[this.current.steps - 1]?.hash ?? this.log.header.hash;
  }

  /** Verifies one more recorded transition and keeps the current point on failure. */
  next(): Result<Session, ReplayError> {
    const entry = this.entries[this.current.steps];
    if (entry === undefined) {
      return err({ code: "STEP_OUT_OF_RANGE", step: this.current.steps + 1, steps: this.lastStep });
    }
    return this.accept(replayRecordedStep(this.current, entry));
  }

  /** Returns to any recorded point using the engine's checked replay. */
  seek(step: number): Result<Session, ReplayError> {
    return this.accept(fork(this.presets, this.log, step));
  }

  private accept(result: Result<Session, ReplayError>): Result<Session, ReplayError> {
    if (!result.ok) {
      return result;
    }
    this.current = result.value;
    return ok(this.current);
  }
}
