/** Pure play and replay helpers shared by the two control cases (BASE-05). */
import { isDeepStrictEqual } from "node:util";

import {
  advanceSession,
  fork,
  parseSessionLog,
  replayRecordedStep,
  serializeSessionLog,
  stepsOf,
  type EngineInput,
  type Presets,
  type Result,
  type Session,
  type SessionLog,
} from "@ai-fantasy/engine";

import type { Harness } from "./independence-harness.ts";
import type { LegacyGoldenReceipt } from "./legacy-model.ts";
import type { SceneInput, SceneScript } from "./scenes.ts";

/** The session after a played or replayed segment, its hashes and next opportunity. */
export interface SlicePlay {
  readonly session: Session;
  readonly hashes: readonly string[];
  readonly nextOpportunity: number;
}

/** The hashes and versions one slice recorded for the frozen golden comparison. */
export interface SceneSliceReceipt {
  readonly engineVersion: string;
  readonly presetsVersion: string;
  readonly worldHash: string;
  readonly hash: string;
  readonly steps: number;
  readonly finalHash: string;
}

/** Unwraps an engine result or fails with the preserved diagnostic. */
export function unwrap<T, E>(result: Result<T, E>, what: string): T {
  if (!result.ok) {
    throw new Error(
      `Erro: ${what} falhou (${JSON.stringify(result.error)}) — Solução: preserve a entrada e repita o caso.`,
    );
  }
  return result.value;
}

function visit(
  observer: Harness["observer"],
  opportunity: number,
  session: Session,
  hashes: readonly string[],
): void {
  try {
    observer.at(opportunity, session, hashes);
  } catch {
    return;
  }
}

function engineInputOf(input: SceneInput | null): EngineInput | null {
  if (input === null) return null;
  if (input.kind === "PLAYER_LINE") return { kind: "PLAYER_ACT", act: input.act };
  return input;
}

function inputsOf(script: SceneScript): readonly (SceneInput | null)[] {
  return [...script.inputs, ...Array.from({ length: script.autoSteps }, () => null)];
}

function stopped(session: Session, index: number, declared: number): boolean {
  return session.state.ended !== null || (index >= declared && session.state.awaiting !== null);
}

/** Plays a validated script with typed engine inputs, visiting the passive observer. */
export function playSlice(
  presets: Presets,
  opened: Session,
  script: SceneScript,
  harness: Harness,
  startOpportunity: number,
): SlicePlay {
  let session = opened;
  let hashes = [opened.log.header.hash];
  let opportunity = startOpportunity;
  visit(harness.observer, opportunity, session, hashes);
  for (const [index, input] of inputsOf(script).entries()) {
    if (stopped(session, index, script.inputs.length)) break;
    const stepped = unwrap(advanceSession(session, engineInputOf(input)), "passo da cena");
    session = stepped.session;
    hashes = [...hashes, stepped.result.hash];
    harness.narrator.swap();
    opportunity += 1;
    visit(harness.observer, opportunity, session, hashes);
  }
  return { session, hashes, nextOpportunity: opportunity + 1 };
}

/** Replays a recording step by step, with the hashes checked and no model call. */
export function replayLog(
  presets: Presets,
  log: SessionLog,
  harness: Harness,
  startOpportunity: number,
): SlicePlay {
  let session = unwrap(fork(presets, log, 0), "abertura do replay");
  let hashes = [log.header.hash];
  let opportunity = startOpportunity;
  visit(harness.observer, opportunity, session, hashes);
  for (const entry of log.entries) {
    if (entry.kind !== "step") continue;
    session = unwrap(replayRecordedStep(session, entry), "passo do replay");
    hashes = [...hashes, entry.hash];
    harness.narrator.swap();
    opportunity += 1;
    visit(harness.observer, opportunity, session, hashes);
  }
  return { session, hashes, nextOpportunity: opportunity + 1 };
}

/** Serializes and parses a log, exercising the exact recording boundary. */
export function roundTrip(log: SessionLog): SessionLog {
  return unwrap(parseSessionLog(serializeSessionLog(log)), "serialização da sessão");
}

/**
 * Adds presentation prose, a reading cache and extra recorded narrator calls.
 * None of it is a typed input: the replay must ignore it and keep the receipt.
 */
export function decorateLog(log: SessionLog, prose: string): SessionLog {
  const presentation = {
    prose,
    caption: prose,
    cache: { warm: true, answer: prose },
    providerKey: "test-only-not-a-secret",
  };
  const entries = log.entries.map((entry) =>
    entry.kind === "ai"
      ? { ...entry, call: { ...entry.call, answer: prose, cached: true, caption: prose } }
      : entry,
  );
  return {
    header: { ...log.header, presentation },
    entries: [
      ...entries,
      {
        kind: "ai",
        step: stepsOf(log),
        role: "textModel",
        call: { answer: prose, cached: true, caption: prose },
      },
    ],
  };
}

/** The hashes, versions and ticks of one played slice. */
export function sliceReceiptOf(session: Session, hashes: readonly string[]): SceneSliceReceipt {
  return {
    engineVersion: session.log.header.engineVersion,
    presetsVersion: session.log.header.presetsVersion,
    worldHash: session.log.header.worldHash,
    hash: session.log.header.hash,
    steps: session.steps,
    finalHash: hashes.at(-1) ?? session.log.header.hash,
  };
}

/** Whether the played slices repeat the frozen golden receipts exactly. */
export function goldenMatches(
  golden: LegacyGoldenReceipt,
  receipts: readonly SceneSliceReceipt[],
): boolean {
  const expected = golden.slices.map(
    ({ slice, engineVersion, presetsVersion, worldHash, hash, steps, finalHash }) => ({
      slice,
      engineVersion,
      presetsVersion,
      worldHash,
      hash,
      steps,
      finalHash,
    }),
  );
  const actual = receipts.map(
    ({ engineVersion, presetsVersion, worldHash, hash, steps, finalHash }, slice) => ({
      slice,
      engineVersion,
      presetsVersion,
      worldHash,
      hash,
      steps,
      finalHash,
    }),
  );
  return isDeepStrictEqual(actual, expected);
}
