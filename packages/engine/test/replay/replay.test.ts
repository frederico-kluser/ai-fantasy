import { describe, expect, it } from "vitest";

import type { EngineInput } from "../../src/scene/input.ts";
import { parseSessionLog } from "../../src/session/log.ts";
import { replay } from "../../src/session/replay.ts";
import { valueOf } from "../support/cast.ts";
import { idOf, PRESETS } from "../support/scene.ts";
import {
  forkWith,
  lastHash,
  logText,
  noInputs,
  readFixture,
  recordSession,
  replayText,
  stepHashes,
  withStepHash,
} from "../support/session.ts";

const RECORDED = "three-characters.session.jsonl";

/** From step 4 on, every tone that character 1 reads is misread (simulation-model §15). */
const FORCED: readonly (EngineInput | null)[] = [
  ...noInputs(3),
  {
    kind: "FORCE_DRAW",
    selector: { kind: "PURPOSE", purpose: "TONE_MISREAD", target: idOf(1) },
    outcome: 1,
  },
  ...noInputs(6),
];

describe("replay (simulation-model §15, testing-strategy §7)", () => {
  it("given a recorded session when replaying then every step hash matches", () => {
    const log = valueOf(parseSessionLog(readFixture(RECORDED)));

    const replayed = valueOf(replay(PRESETS, log));

    expect({ steps: replayed.steps, hash: lastHash(replayed.log) }).toStrictEqual({
      steps: stepHashes(log).length,
      hash: lastHash(log),
    });
  });

  it("given a log whose hash at step 5 was changed when replaying then it stops at step 5", () => {
    const log = valueOf(parseSessionLog(readFixture(RECORDED)));

    const replayed = replay(PRESETS, withStepHash(log, 5, "0000000000000000"));

    expect(replayed).toMatchObject({ ok: false, error: { code: "HASH_MISMATCH", step: 5 } });
  });

  it("given the same seed and the same inputs when recording twice then the logs are identical (invariant 1)", () => {
    expect(logText(recordSession(noInputs(10)))).toBe(logText(recordSession(noInputs(10))));
  });

  it("given a forced draw input when replaying then the same divergent session is reproduced (invariant 8)", () => {
    const natural = recordSession(noInputs(10));
    const forced = recordSession(FORCED);

    const replayed = valueOf(replayText(logText(forced)));

    expect({
      reproduced: lastHash(replayed.log),
      diverged: lastHash(forced.log) !== lastHash(natural.log),
    }).toStrictEqual({ reproduced: lastHash(forced.log), diverged: true });
  });

  it("given a fork at step 10 when stepping with a different input then the fork diverges and the original stays intact", () => {
    const original = recordSession(noInputs(12));
    const before = logText(original);

    const forked = forkWith(original.log, 10, [{ kind: "SET_DRAW_MODE", mode: "MOST_LIKELY" }]);

    expect({
      shared: stepHashes(forked.log).slice(0, 10),
      diverged: stepHashes(forked.log)[10] !== stepHashes(original.log)[10],
      original: logText(original),
    }).toStrictEqual({
      shared: stepHashes(original.log).slice(0, 10),
      diverged: true,
      original: before,
    });
  });
});
