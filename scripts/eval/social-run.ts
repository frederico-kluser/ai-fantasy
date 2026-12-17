/** Symbolic execution of an independent pair. The worker owns every session it opens. */
import assert from "node:assert/strict";

import {
  advanceObservedSession,
  endSlice,
  loadPresets,
  replay,
  sceneHash,
  startSession,
  startSliceSession,
  type DecisionTrace,
  type Presets,
  type Session,
  type SessionLog,
  type SliceEnd,
} from "@ai-fantasy/engine";

import { valueOf } from "./run.ts";
import type { GoldenScene } from "./scenes.ts";
import { materializeSocialPairs } from "./social-scenes.ts";

import type { SocialJob } from "./social-plan.ts";

/** One observed fatia with its canonical replay log and separate decision diagnostics. */
export interface SocialSlice {
  readonly log: SessionLog;
  readonly traces: readonly DecisionTrace[];
  readonly stop: SliceEnd | "CUT";
  readonly finalHash: string;
}

/** The completed symbolic output. Duration of a worker is excluded from the artifact. */
export interface SocialRun {
  readonly version: 1;
  readonly job: SocialJob;
  readonly a: readonly SocialSlice[];
  readonly b: readonly SocialSlice[];
}

interface CapturedSlice {
  readonly session: Session;
  readonly report: SocialSlice;
}

function simulate(presets: Presets, opening: Session, maxSteps: number): CapturedSlice {
  let session = opening;
  const traces: DecisionTrace[] = [];
  for (let step = 0; step < maxSteps && session.state.ended === null; step += 1) {
    const next = valueOf(advanceObservedSession(session), "autonomous decision");
    assert(next.result.awaiting === null, "an autonomous slice must not request a player");
    traces.push(next.trace);
    session = next.session;
  }
  const replayed = valueOf(replay(presets, session.log), "canonical replay");
  const finalHash = sceneHash(session.state);
  assert.equal(sceneHash(replayed.state), finalHash, "replay must preserve the final state");
  return {
    session,
    report: { log: session.log, traces, stop: session.state.ended ?? "CUT", finalHash },
  };
}

function continueScene(presets: Presets, scene: GoldenScene, first: CapturedSlice): SocialSlice[] {
  if (scene.next === undefined) {
    return [first.report];
  }
  const { gap, setup, sceneSeed, script } = scene.next;
  const campaign = valueOf(endSlice(first.session.state, gap), "autonomous gap");
  const second = valueOf(
    startSliceSession(presets, campaign, setup, sceneSeed),
    "autonomous reunion",
  );
  return [first.report, simulate(presets, second, script.autoSteps).report];
}

function firstSlice(presets: Presets, scene: GoldenScene): CapturedSlice {
  const opening = valueOf(startSession(presets, scene.setup), "autonomous opening");
  return simulate(presets, opening, scene.script.autoSteps);
}

/** Runs A and B independently. The reunion control reuses the exact same first slice. */
export function runSocialPair(
  job: SocialJob,
  presets = valueOf(loadPresets(), "presets"),
): SocialRun {
  const pair = materializeSocialPairs(job.castSeed, job.sceneSeed).find(
    ({ id }) => id === job.family,
  );
  assert(pair !== undefined, `missing social scenario ${job.family}`);
  const a = firstSlice(presets, pair.a);
  const b = job.family === "S02" ? a : firstSlice(presets, pair.b);
  if (job.family === "S02") {
    assert.deepEqual(pair.a.setup, pair.b.setup, "the reunion must share the same opening");
  }
  return {
    version: 1,
    job,
    a: continueScene(presets, pair.a, a),
    b: continueScene(presets, pair.b, b),
  };
}
