/**
 * The scripted session of the recorded fixture `three-characters.session.jsonl`
 * (testing-strategy §7): the scene of three with the player at character 0 in
 * `MANUAL`, and one input of each kind. A call to the text model is recorded
 * after the player's act; a replay never reads it.
 */
import type { ActLabel } from "../../src/acts/label.ts";
import type { EngineInput } from "../../src/scene/input.ts";
import { aLabel } from "../support/acts.ts";
import { idOf } from "../support/scene.ts";

/** The scene fields of the session: the player plays character 0 by hand. */
export const PLAYER_SCENE = { player: 0, control: "MANUAL" };

const GREETING: ActLabel = aLabel({ act: "GREET", tone: "WARM", targets: "GROUP" });

/** The inputs up to the player's act (steps 1 to 4). */
export const SCRIPT_BEFORE_LINE: readonly (EngineInput | null)[] = [
  null,
  null,
  { kind: "TAKE_TURN", characterId: idOf(0) },
  { kind: "PLAYER_ACT", act: GREETING },
];

/**
 * The inputs after it (steps 5 to 12): every tone that character 1 reads is
 * misread from step 6 on, the player hands its character to the engine, and
 * the draws turn to the most likely outcome.
 */
export const SCRIPT_AFTER_LINE: readonly (EngineInput | null)[] = [
  null,
  {
    kind: "FORCE_DRAW",
    selector: { kind: "PURPOSE", purpose: "TONE_MISREAD", target: idOf(1) },
    outcome: 1,
  },
  null,
  { kind: "SET_CONTROL", characterId: idOf(0), mode: "AUTO" },
  null,
  { kind: "SET_DRAW_MODE", mode: "MOST_LIKELY" },
  null,
  null,
];

/** A fake call to the text model, as the server records it (ai-integration §6). */
export const TEXT_MODEL_CALL = {
  request: { act: "GREET", tone: "WARM", targets: "GROUP" },
  answer: "Boa noite a todos!",
  valid: true,
  ms: 0,
};
