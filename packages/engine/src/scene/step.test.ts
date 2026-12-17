import { describe, expect, it } from "vitest";

import type { Obligation } from "../acts/obligations.ts";
import { toBp } from "../domain/bp.ts";
import type { FactId } from "../domain/ids.ts";
import { aLabel, ids } from "../../test/support/acts.ts";
import { errorOf, valueOf } from "../../test/support/cast.ts";
import { aSceneState, characterIn, idOf, withCharacter } from "../../test/support/scene.ts";
import { leavingOnExit, leftIn, obligationsOf, stepUntil } from "../../test/support/session.ts";
import { step } from "./step.ts";

const PLAYER_SCENE = { player: 0, control: "MANUAL" };
const TAKE_TURN = { kind: "TAKE_TURN", characterId: idOf(0) } as const;

/** Character 2 owes character 0 an answer to an `ASK`. */
const OWED: Obligation = {
  debtor: idOf(2),
  creditor: idOf(0),
  fact: 0 as FactId,
  act: "ASK",
  topic: { type: "SMALL_TALK" },
  tick: 0,
};

describe("step (simulation-model §16)", () => {
  it("given the player in MANUAL taking the turn when stepping then the engine waits for its act and the world waits (invariant 9)", () => {
    const result = valueOf(step(aSceneState(PLAYER_SCENE), TAKE_TURN));

    expect({
      awaiting: result.awaiting,
      events: result.events,
      tick: result.state.tick,
    }).toStrictEqual({ awaiting: { kind: "PLAYER_ACT", characterId: 0 }, events: [], tick: 0 });
  });

  it("given the engine waiting for the player when stepping without input then it keeps waiting and nothing changes", () => {
    const waiting = valueOf(step(aSceneState(PLAYER_SCENE), TAKE_TURN));

    const again = valueOf(step(waiting.state));

    expect({ awaiting: again.awaiting, hash: again.hash }).toStrictEqual({
      awaiting: waiting.awaiting,
      hash: waiting.hash,
    });
  });

  it("given a player act that is not valid here when stepping then it is refused with the reason (invariant 10)", () => {
    const waiting = valueOf(step(aSceneState(PLAYER_SCENE), TAKE_TURN));

    const refused = errorOf(
      step(waiting.state, { kind: "PLAYER_ACT", act: aLabel({ targets: ids(7) }) }),
    );

    expect(refused).toStrictEqual({
      code: "INVALID_ACT",
      error: { code: "TARGET_ABSENT", target: 7 },
    });
  });

  it("given a manual turn when resolving an aggressive threat then the author's temper tendency rises", () => {
    const state = aSceneState(PLAYER_SCENE);
    const waiting = valueOf(step(state, TAKE_TURN)).state;
    const act = aLabel({
      act: "THREATEN",
      tone: "AGGRESSIVE",
      volume: "SHOUT",
      targets: ids(1),
      topic: { type: "PERSON", person: idOf(1) },
    });

    const result = valueOf(step(waiting, { kind: "PLAYER_ACT", act }));

    expect(characterIn(result.state, 0).tendencies.temper).toBe(1000);
  });

  it("given an NPC with bladder 9500 and a path to an exit when stepping then it leaves the slice within a finite number of decision points (invariant 7)", () => {
    const urgent = withCharacter(aSceneState(), 2, (character) => ({
      ...character,
      body: { ...character.body, bladder: toBp(9500) },
    }));

    const run = stepUntil(urgent, leftIn(2), 40);

    expect(run.events).toContainEqual(
      expect.objectContaining({ kind: "CharacterLeft", character: 2 }),
    );
  });

  it("given a character that leaves while it owes an answer when it reaches the exit then its obligations end with it", () => {
    const leaving = leavingOnExit({ ...aSceneState(), obligations: [OWED] }, 2);

    const result = valueOf(step(leaving));

    expect(obligationsOf(result.state, 2)).toStrictEqual([]);
  });
});
