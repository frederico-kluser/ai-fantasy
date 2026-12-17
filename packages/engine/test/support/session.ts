/**
 * Test support for sessions: scripted sessions recorded from a list of
 * inputs, the symbolic transcript of a scene, the recorded fixtures on disk,
 * and the loops the `*.test.ts` files may not have. Every scene starts from
 * {@link aSceneSetup}, so the seeds are fixed.
 */
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import type { Obligation } from "../../src/acts/obligations.ts";
import type { CharacterId } from "../../src/domain/ids.ts";
import { err, ok, type Result } from "../../src/domain/result.ts";
import type { EngineEvent } from "../../src/scene/events.ts";
import type { EngineInput } from "../../src/scene/input.ts";
import { sceneHash, type SceneState } from "../../src/scene/state.ts";
import { step, type StepResult } from "../../src/scene/step.ts";
import {
  parseSessionLog,
  serializeSessionLog,
  type LogError,
  type SessionLog,
} from "../../src/session/log.ts";
import { advanceSession, startSession, type Session } from "../../src/session/record.ts";
import { fork, replay, type ReplayError } from "../../src/session/replay.ts";
import { valueOf } from "./cast.ts";
import { aSceneSetup, PRESETS } from "./scene.ts";

/** The folder of the recorded sessions and golden transcripts (testing-strategy §6 and §7). */
export const FIXTURES = join(dirname(fileURLToPath(import.meta.url)), "..", "replay", "fixtures");

/** The text of a fixture file. */
export function readFixture(name: string): string {
  return readFileSync(join(FIXTURES, name), "utf8");
}

/** A session of {@link aSceneSetup} with `fields`, advanced once per input, in order. */
export function recordSession(
  inputs: readonly (EngineInput | null)[],
  fields: Readonly<Record<string, unknown>> = {},
): Session {
  return inputs.reduce(
    (session, input) => valueOf(advanceSession(session, input)).session,
    valueOf(startSession(PRESETS, aSceneSetup(fields))),
  );
}

/** The session advanced once per input, in order. */
export function continueSession(
  session: Session,
  inputs: readonly (EngineInput | null)[],
): Session {
  return inputs.reduce(
    (current, input) => valueOf(advanceSession(current, input)).session,
    session,
  );
}

/** `count` steps without input. */
export function noInputs(count: number): null[] {
  return Array.from({ length: count }, () => null);
}

/** The text of a session log. */
export function logText(session: Session): string {
  return serializeSessionLog(session.log);
}

/** Reads a log text and replays it. */
export function replayText(text: string): Result<Session, LogError | ReplayError> {
  const log = parseSessionLog(text);
  return log.ok ? replay(PRESETS, log.value) : log;
}

/** Forks a log at step `at` and goes on with `inputs`. */
export function forkWith(
  log: SessionLog,
  at: number,
  inputs: readonly (EngineInput | null)[],
): Session {
  return continueSession(valueOf(fork(PRESETS, log, at)), inputs);
}

/** The hashes the log recorded after each step, from step 1. */
export function stepHashes(log: SessionLog): string[] {
  return log.entries.flatMap((entry) => (entry.kind === "step" ? [entry.hash] : []));
}

/** The hash recorded after the last step of the log. */
export function lastHash(log: SessionLog): string {
  return stepHashes(log).at(-1) ?? log.header.hash;
}

/** The log with the hash recorded for step `at` replaced by `hash`. */
export function withStepHash(log: SessionLog, at: number, hash: string): SessionLog {
  const entries = log.entries.map((entry) =>
    entry.kind === "step" && entry.step === at ? { ...entry, hash } : entry,
  );
  return { ...log, entries };
}

/** The log text with line `line` (from 1) replaced by `text`. */
export function withLine(logText: string, line: number, text: string): string {
  const lines = logText.split("\n");
  lines[line - 1] = text;
  return lines.join("\n");
}

/**
 * The symbolic transcript of an NPC scene (testing-strategy §6): every event
 * of `steps` steps without input (fewer if the slice ends), one JSON object per
 * line with the number of its step first.
 */
export function transcript(fields: Readonly<Record<string, unknown>>, steps: number): string {
  const session = recordSession([], fields);
  let state = session.state;
  const lines: string[] = [];
  for (let number = 1; number <= steps && state.ended === null; number += 1) {
    const result = valueOf(step(state));
    lines.push(...result.events.map((event) => `${JSON.stringify({ step: number, ...event })}\n`));
    state = result.state;
  }
  return lines.join("");
}

/** What happened until `done` held or `max` steps ran: the steps taken and the events. */
export interface StepRun {
  readonly state: SceneState;
  readonly steps: number;
  readonly events: readonly EngineEvent[];
}

/** Steps `state` without input until `done(result)` or `max` steps. */
export function stepUntil(
  state: SceneState,
  done: (result: StepResult) => boolean,
  max: number,
): StepRun {
  let current = state;
  const events: EngineEvent[] = [];
  for (let steps = 1; steps <= max; steps += 1) {
    const result = valueOf(step(current));
    events.push(...result.events);
    current = result.state;
    if (done(result) || result.ended) {
      return { state: current, steps, events };
    }
  }
  return { state: current, steps: max, events };
}

/** Whether character `id` left the slice in this step. */
export function leftIn(id: number): (result: StepResult) => boolean {
  return (result) =>
    result.events.some((event) => event.kind === "CharacterLeft" && event.character === id);
}

/** The obligations of the state that involve character `id`, as debtor or creditor. */
export function obligationsOf(state: SceneState, id: number): Obligation[] {
  return state.obligations.filter((owed) => owed.debtor === id || owed.creditor === id);
}

/** The state with character `id` leaving and standing on the first exit of the grid. */
export function leavingOnExit(state: SceneState, id: number): SceneState {
  const exit = state.world.scene.grid.exits.indexOf(true);
  const leaving = [...state.turns.leaving, id as CharacterId];
  return {
    ...state,
    characters: state.characters.map((character) =>
      character.id === id ? { ...character, cell: exit } : character,
    ),
    turns: { ...state.turns, leaving },
  };
}

/** The result of a step, or its error, as plain data for one assertion. */
export function stepOutcome(state: SceneState, input: EngineInput | null): Result<string, string> {
  const result = step(state, input);
  return result.ok ? ok(sceneHash(result.value.state)) : err(result.error.code);
}
