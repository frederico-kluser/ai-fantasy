import { describe, expect, it } from "vitest";

import { recordAiCall } from "../../src/session/record.ts";
import { continueSession, logText, recordSession, transcript } from "../support/session.ts";
import { PLAYER_SCENE, SCRIPT_AFTER_LINE, SCRIPT_BEFORE_LINE, TEXT_MODEL_CALL } from "./script.ts";

describe("golden transcripts (testing-strategy §6)", () => {
  it("given the scene of three with a fixed seed when running 30 steps then the symbolic events match the golden transcript byte by byte", async () => {
    await expect(transcript({}, 30)).toMatchFileSnapshot(
      "./fixtures/three-characters.golden.jsonl",
    );
  });

  it("given the scripted session of the player when recording then the log matches the recorded session byte by byte", async () => {
    const before = recordSession(SCRIPT_BEFORE_LINE, PLAYER_SCENE);
    const session = continueSession(
      recordAiCall(before, "textModel", TEXT_MODEL_CALL),
      SCRIPT_AFTER_LINE,
    );

    await expect(logText(session)).toMatchFileSnapshot("./fixtures/three-characters.session.jsonl");
  });
});
