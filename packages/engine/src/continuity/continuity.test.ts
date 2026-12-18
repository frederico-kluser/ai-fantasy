import { describe, expect, it } from "vitest";

import { aHistoryFact, aLabel, aboutFact, ids } from "../../test/support/acts.ts";
import { valueOf } from "../../test/support/cast.ts";
import { aBond, someDrives } from "../../test/support/character.ts";
import {
  aSceneState,
  characterIn,
  idOf,
  PRESETS,
  withCharacter,
} from "../../test/support/scene.ts";
import { lastHash, leavingOnExit, logText, replayText } from "../../test/support/session.ts";
import { directedDeficit } from "../character/drives.ts";
import { toBp } from "../domain/bp.ts";
import { hasFactDetails, historyCopy } from "../memory/copy.ts";
import { sceneHash, type SceneState } from "../scene/state.ts";
import { step } from "../scene/step.ts";
import { advanceSession, startSliceSession } from "../session/record.ts";
import { createSlice } from "./create.ts";
import { endSlice } from "./end.ts";
import { campaignSchema } from "./schema.ts";

const NEXT = { place: "social_interior", weather: "clear", startMinute: 660 };
const SEED = 190;
const NO_GAP = { hours: 0, together: [] };
const THREE_DAYS = { hours: 72, together: [] };
const TAKE_TURN = { kind: "TAKE_TURN", characterId: idOf(0) } as const;

function lovedPair(): SceneState {
  return withCharacter(aSceneState(), 0, (character) => ({
    ...character,
    drives: someDrives(),
    bonds: character.bonds.map((bond) => ({
      ...bond,
      axes: { ...bond.axes, closeness: toBp(6000) },
    })),
  }));
}

function withFacts(state: SceneState, count: number): SceneState {
  const facts = Array.from({ length: count }, (_, id) => aHistoryFact(id, 0, 1));
  const memories = facts.map((fact) => historyCopy(fact.id, toBp(6000)));
  const experienced = withCharacter(state, 0, (character) => ({ ...character, memories }));
  return { ...experienced, facts };
}

describe("continuity between slices (simulation-model §14)", () => {
  it("given a loved pair apart for three days when ending then directed intimacy rises 1500", () => {
    const campaign = valueOf(endSlice(lovedPair(), THREE_DAYS));
    const opened = valueOf(createSlice(PRESETS, campaign, NEXT, SEED));

    expect(directedDeficit(characterIn(opened.state, 0).drives, "intimacy", idOf(1))).toBe(1500);
  });

  it("given a loved pair together for three days when ending then directed intimacy stays", () => {
    const campaign = valueOf(endSlice(lovedPair(), { hours: 72, together: [[0, 1]] }));
    const opened = valueOf(createSlice(PRESETS, campaign, NEXT, SEED));

    expect(directedDeficit(characterIn(opened.state, 0).drives, "intimacy", idOf(1))).toBe(0);
  });

  it("given a reunion with a third person when the close pair spends the gap apart then only their directed longing differs", () => {
    const scene = withCharacter(lovedPair(), 0, (actor) => ({
      ...actor,
      bonds: [aBond(1, { closeness: 6000 }), aBond(2, { closeness: 0 })],
    }));
    const apart = valueOf(endSlice(scene, THREE_DAYS));
    const together = valueOf(endSlice(scene, { hours: 72, together: [[0, 1]] }));
    const opened = [apart, together].map(
      (campaign) => valueOf(createSlice(PRESETS, campaign, NEXT, SEED)).state,
    );
    const measured = opened.map((state) => {
      const { drives } = characterIn(state, 0);
      return [
        directedDeficit(drives, "intimacy", idOf(1)),
        directedDeficit(drives, "intimacy", idOf(2)),
      ];
    });
    expect(measured).toEqual([
      [1500, 0],
      [0, 0],
    ]);
  });

  it("given 51 important memories when ending then the oldest at the lowest importance is forgotten", () => {
    const campaign = valueOf(endSlice(withFacts(aSceneState(), 51), NO_GAP));
    const next = valueOf(createSlice(PRESETS, campaign, NEXT, SEED));

    expect(characterIn(next.state, 0).memories.map(({ fact }) => fact)).toStrictEqual(
      Array.from({ length: 50 }, (_, id) => id + 1),
    );
  });

  it("given a remembered fact faded over a gap when retold then fidelity returns to its previous peak", () => {
    const scene = withFacts(aSceneState(), 1);
    const campaign = valueOf(endSlice(scene, THREE_DAYS));
    const opening = {
      ...NEXT,
      player: 0,
      positions: [
        { x: 3, y: 3 },
        { x: 4, y: 3 },
      ],
    };
    const { state } = valueOf(createSlice(PRESETS, campaign, opening, SEED));
    const waiting = valueOf(step(state, TAKE_TURN)).state;
    const act = aLabel({ act: "TELL", targets: ids(1), topic: aboutFact("EVENT", 0) });
    const result = valueOf(step(waiting, { kind: "PLAYER_ACT", act })).state;

    expect(characterIn(result, 0).memories[0]?.fidelity).toBe(8000);
    expect(characterIn(state, 0).memories[0]?.fidelity).toBeLessThan(8000);
  });

  it("given a lasting but weak recollection when its details fade then the impression can still be persisted", () => {
    const scene = withCharacter(withFacts(aSceneState(), 1), 0, (character) => ({
      ...character,
      memories: character.memories.map((copy) => ({ ...copy, fidelity: toBp(2900) })),
    }));
    const campaign = valueOf(endSlice(scene, THREE_DAYS));
    const reloaded = campaignSchema.parse(JSON.parse(JSON.stringify(campaign)) as unknown);
    const { state } = valueOf(createSlice(PRESETS, reloaded, NEXT, SEED));
    const held = characterIn(state, 0).memories[0];
    expect(held).toMatchObject({ fact: 0, importance: 6000, detailsFaded: true });
    expect(hasFactDetails(held)).toBe(false);
  });

  it("given a character who left when reopening a saved campaign then its bonds and lasting memories survive", () => {
    const ready = withFacts(aSceneState(), 1);
    const leaving = leavingOnExit(ready, 0);
    const first = valueOf(step(leaving)).state;
    const persisted = valueOf(endSlice(first, NO_GAP));
    const reloaded = campaignSchema.parse(JSON.parse(JSON.stringify(persisted)) as unknown);
    const next = valueOf(createSlice(PRESETS, reloaded, { ...NEXT, participants: [2, 0] }, SEED));

    expect(next.state.characters.map(({ id }) => id)).toStrictEqual([0, 2]);
    expect(characterIn(next.state, 0).bonds).toStrictEqual(characterIn(ready, 0).bonds);
    expect(characterIn(next.state, 0).memories.map(({ fact }) => fact)).toContain(0);
    expect(reloaded).toStrictEqual(persisted);
  });

  it("given a recorded continuation when replaying then it restores the same state hash", () => {
    const campaign = valueOf(endSlice(withFacts(aSceneState(), 1), THREE_DAYS));
    const opened = valueOf(startSliceSession(PRESETS, campaign, NEXT, SEED));
    const { session } = valueOf(advanceSession(opened));
    const replayed = valueOf(replayText(logText(session)));

    expect(sceneHash(replayed.state)).toBe(lastHash(session.log));
  });

  it("given a gap with negative hours when ending then the invalid gap is refused", () => {
    const ended = endSlice(aSceneState(), { hours: -1, together: [] });

    expect(ended).toMatchObject({ ok: false, error: { code: "INVALID_GAP" } });
  });
});
