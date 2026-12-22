import { describe, expect, it } from "vitest";

import { value } from "../../test/support/village.ts";
import {
  awake,
  HOUR,
  inbox,
  OPENING,
  perception,
  shock,
} from "../../test/support/village-emotions.ts";
import { needsState, REST, SHIFT, START, through } from "../../test/support/village-needs.ts";
import { hashState } from "../session/hash.ts";
import {
  advanceVillageEmotions,
  advanceVillageJusticeControl,
  createVillageEmotions,
  observeVillageTension,
  readVillageEmotions,
} from "./emotions.ts";
import { startVillageActivity, type VillageNeedsState } from "./needs.ts";

function startled(needs: VillageNeedsState) {
  const initial = value(createVillageEmotions(needs, OPENING));
  return value(advanceVillageEmotions(initial, needs, shock("THREAT")));
}

describe("anchored village emotion profiles (PSI-03)", () => {
  it("given fear before sleep when resting three hours then the same half-life takes six hours awake", () => {
    const waiting = awake();
    const sleep = value(startVillageActivity(needsState(), { ...REST, until: START + 3 * HOUR }));
    const rested = through(sleep, 3 * HOUR);
    const start = startled(waiting);
    const resting = value(advanceVillageEmotions(startled(sleep), rested));
    const half = value(advanceVillageEmotions(start, through(waiting, 6 * HOUR)));
    const full = value(advanceVillageEmotions(start, through(waiting, 12 * HOUR)));

    expect(readVillageEmotions(start).emotions.fear).toBe(9000);
    expect(readVillageEmotions(resting).emotions.fear).toBe(5000);
    expect(readVillageEmotions(half).emotions.fear).toBe(5000);
    expect(readVillageEmotions(full).emotions.fear).toBe(3000);
    expect(readVillageEmotions(full).pressure).toBe(2828);
  });

  it("given irregular cuts and a reload during work when switching to rest then the same body and anchors survive", () => {
    const shift = value(startVillageActivity(needsState(), SHIFT));
    const start = startled(shift);
    const midway = through(shift, 601);
    const partial = value(advanceVillageEmotions(start, midway));
    const sleeping = value(
      startVillageActivity(through(midway, HOUR), { ...REST, until: START + 2 * HOUR }),
    );
    const body = through(sleeping, HOUR + 2, 2 * HOUR);
    const before = hashState(body);
    const resumed = value(advanceVillageEmotions(JSON.parse(JSON.stringify(partial)), body));
    const direct = value(advanceVillageEmotions(start, body));

    expect(resumed).toStrictEqual(direct);
    expect(direct.tracks.fear).toMatchObject({ changedAt: START, age: 5 * HOUR, level: 9000 });
    expect(value(advanceVillageEmotions(resumed, body))).toStrictEqual(direct);
    expect(hashState(body)).toBe(before);
    expect(body.levels.fatigue).toBe(400);
  });

  it("given a conflict with one of three residents when somebody notices tension then only the resident remembers the speaker", () => {
    const needs = needsState();
    const initial = value(createVillageEmotions(needs, OPENING));
    const input = perception(
      START,
      [{ alias: 1, signal: "OFFENSE" }],
      [{ at: START, importance: 10000, speaker: 2 }],
    );
    const state = value(advanceVillageEmotions(initial, needs, input));

    expect(state.tracks.anger.causes).toEqual([{ alias: 1, signal: "OFFENSE", person: 2 }]);
    expect(readVillageEmotions(state)).toMatchObject({
      emotions: { anger: 8000 },
      pressure: 4000,
      overloaded: false,
    });
    expect(observeVillageTension(state)).toStrictEqual({ tension: "TENSE" });
    expect(observeVillageTension(initial)).toStrictEqual({ tension: "NONE" });
  });

  it("given a hidden speaker when only the identity changes then the reaction has the same situational cause", () => {
    const needs = needsState();
    const initial = value(createVillageEmotions(needs, OPENING));
    const one = perception(
      START,
      [{ alias: 1, signal: "OFFENSE" }],
      [{ at: START, importance: 10000, speaker: 1, hidden: true }],
    );
    const two = {
      ...one,
      episodes: inbox([{ at: START, importance: 10000, speaker: 2, hidden: true }]),
    };
    const state = value(advanceVillageEmotions(initial, needs, one));

    expect(state.tracks.anger.causes).toEqual([{ alias: 1, signal: "OFFENSE", person: null }]);
    expect(value(advanceVillageEmotions(initial, needs, two))).toStrictEqual(state);
  });

  it("given another offense during recovery when pressure accumulates then overload eventually subsides", () => {
    const needs = awake(15);
    const initial = value(createVillageEmotions(needs, OPENING));
    const first = value(advanceVillageEmotions(initial, needs, shock("OFFENSE", 10000)));
    const later = through(needs, 3 * HOUR);
    const second = perception(
      later.life.instant,
      [{ alias: 2, signal: "OFFENSE" }],
      [
        { at: START, importance: 10000 },
        { at: later.life.instant, importance: 10000 },
      ],
    );
    const final = value(advanceVillageEmotions(first, later, second));
    const recovered = value(advanceVillageEmotions(final, through(later, 15 * HOUR)));

    expect(final.tracks.anger).toMatchObject({ level: 10000, changedAt: START + 3 * HOUR, age: 0 });
    expect(final.tracks.fear.changedAt).toBe(START);
    expect(readVillageEmotions(final)).toMatchObject({ pressure: 9585, overloaded: true });
    expect(observeVillageTension(final)).toEqual({ tension: "MARKED" });
    expect(readVillageEmotions(recovered).overloaded).toBe(false);
    expect(readVillageEmotions(recovered).emotions.anger).toBe(2500);
  });

  it("given a zero impact after some recovery when reading the curve then the old reference survives", () => {
    const needs = awake();
    const start = startled(needs);
    const current = through(needs, 2701);
    const noEffect = perception(
      current.life.instant,
      [{ alias: 2, signal: "THREAT" }],
      [
        { at: START, importance: 8000 },
        { at: current.life.instant, importance: 0 },
      ],
    );
    const changed = value(advanceVillageEmotions(start, current, noEffect));
    const end = value(advanceVillageEmotions(changed, through(current, 6 * HOUR)));

    expect(changed.tracks.fear).toEqual({ ...start.tracks.fear, age: 5402 });
    expect(readVillageEmotions(end).emotions.fear).toBe(5000);
  });

  it("given opposing simultaneous signals when their order changes then there is one clamp and one anchor", () => {
    const needs = needsState();
    const initial = value(createVillageEmotions(needs, OPENING));
    const a = { alias: 1, signal: "THREAT" };
    const b = { alias: 2, signal: "SAFETY" };
    const messages = [
      { at: START, importance: 10000 },
      { at: START, importance: 3000 },
    ];
    const forward = value(
      advanceVillageEmotions(initial, needs, perception(START, [a, b], messages)),
    );
    const reverse = value(
      advanceVillageEmotions(initial, needs, perception(START, [b, a], messages)),
    );

    expect(forward).toStrictEqual(reverse);
    expect(readVillageEmotions(forward).emotions.fear).toBe(8000);
  });

  it("given a baseline change with relief when the emotion is below baseline then recovery runs upward", () => {
    const needs = awake();
    const initial = value(createVillageEmotions(needs, OPENING));
    const relief = perception(
      START,
      [{ alias: 1, signal: "SAFETY", baselineShift: 2000 }],
      [{ at: START, importance: 8500 }],
    );
    const state = value(advanceVillageEmotions(initial, needs, relief));
    const after = value(advanceVillageEmotions(state, through(needs, 6 * HOUR)));

    expect(state.tracks.fear).toMatchObject({ level: 0, base: 3000 });
    expect(readVillageEmotions(after).emotions.fear).toBe(1500);
  });

  it("given a threat before interrupted sleep when thirst wakes the resident then only actual rest counts", () => {
    const body = value(startVillageActivity(needsState({ thirst: 7499 }), REST));
    const awakeAgain = through(body, HOUR);
    const current = value(advanceVillageEmotions(startled(body), awakeAgain));

    expect(current.at).toBe(START + 10);
    expect(current.tracks.fear.age).toBe(40);
    expect(awakeAgain.history[0]?.urgent).toEqual(["thirst"]);
  });

  it("given missing or stale receipts when appraising then an unauthorized cause cannot create a reaction", () => {
    const needs = awake();
    const initial = value(createVillageEmotions(needs, OPENING));
    const entry = { alias: 1, signal: "THREAT" };
    const absent = perception(START, [entry], [{ at: START, importance: 10000, recipient: 2 }]);
    const stale = perception(START + 1, [entry], [{ at: START, importance: 10000 }]);
    const problem = { ok: false, error: { code: "INVALID_APPRAISAL" } };

    expect(advanceVillageEmotions(initial, needs, absent)).toEqual(problem);
    expect(advanceVillageEmotions(initial, through(needs, 1), stale)).toEqual(problem);
    expect(advanceVillageEmotions(initial, through(needs, 1), shock("THREAT"))).toEqual(problem);
  });

  it("given duplicate appraisals when delivering twice then repeated receipts cannot amplify fear", () => {
    const needs = needsState();
    const initial = value(createVillageEmotions(needs, OPENING));
    const entry = { alias: 1, signal: "THREAT" };
    const duplicate = perception(START, [entry, entry], [{ at: START, importance: 1000 }]);
    const invalid = { ok: false, error: { code: "INVALID_APPRAISAL" } };

    expect(advanceVillageEmotions(initial, needs, duplicate)).toEqual(invalid);
    expect(advanceVillageEmotions(startled(needs), needs, shock("THREAT"))).toEqual(invalid);
    expect(advanceVillageEmotions(initial, needs, shock("SET_PRIVATE_FEAR"))).toEqual(invalid);
  });

  it("given an invalid continuation or a calendar gap when advancing then the original remains intact", () => {
    const needs = awake();
    const state = startled(needs);
    const before = hashState(state);
    const future = through(needs, 14);
    const after = value(advanceVillageEmotions(state, future));
    const refused = { ok: false, error: { code: "INVALID_EMOTION_STATE" } };

    expect(advanceVillageEmotions({ ...state, formatVersion: 2 }, needs)).toEqual(refused);
    expect(
      advanceVillageEmotions({ ...state, pressure: { ...state.pressure, age: -1 } }, needs),
    ).toEqual(refused);
    expect(advanceVillageEmotions(after, needs)).toMatchObject({
      ok: false,
      error: { code: "INVALID_CALENDAR" },
    });
    expect(advanceVillageEmotions(state, { ...future, active: null })).toMatchObject({
      ok: false,
      error: { code: "INVALID_CALENDAR" },
    });
    expect(createVillageEmotions(needs, { ...OPENING, baselines: { anger: 3001 } })).toMatchObject({
      ok: false,
    });
    expect(hashState(state)).toBe(before);
  });

  it("given pressure attributed to a signal without stress when restoring then the impossible cause is refused", () => {
    const needs = needsState();
    const state = startled(needs);
    const pressure = { ...state.pressure, causes: [{ alias: 1, signal: "IDLE", person: null }] };

    expect(advanceVillageEmotions({ ...state, pressure }, needs)).toEqual({
      ok: false,
      error: { code: "INVALID_EMOTION_STATE" },
    });
  });

  it.each([
    { alias: 1, signal: "OFFENSE", person: null },
    { alias: 1, signal: "THREAT", person: 2 },
  ])(
    "given inconsistent pressure cause %# when restoring the same receipt then the state is refused",
    (cause) => {
      const needs = needsState();
      const state = startled(needs);
      const pressure = { ...state.pressure, causes: [cause] };

      expect(advanceVillageEmotions({ ...state, pressure }, needs)).toEqual({
        ok: false,
        error: { code: "INVALID_EMOTION_STATE" },
      });
    },
  );

  it("given two emotions citing one receipt when restoring then their conflicting signals are refused", () => {
    const needs = needsState();
    const state = startled(needs);
    const initial = value(createVillageEmotions(needs, OPENING));
    const offense = value(advanceVillageEmotions(initial, needs, shock("OFFENSE")));
    const tracks = { ...state.tracks, anger: offense.tracks.anger };

    expect(advanceVillageEmotions({ ...state, tracks }, needs)).toEqual({
      ok: false,
      error: { code: "INVALID_EMOTION_STATE" },
    });
  });

  it("given a saved state with a reset age when the instant already advanced then the impossible calendar is refused", () => {
    const needs = awake();
    const at = through(needs, 7);
    const saved = value(advanceVillageEmotions(startled(needs), at));
    const fear = { ...saved.tracks.fear, age: 0 };
    const changed = { ...saved, tracks: { ...saved.tracks, fear } };

    expect(advanceVillageEmotions(changed, at)).toEqual({
      ok: false,
      error: { code: "INVALID_EMOTION_STATE" },
    });
  });

  it("given two severe simultaneous threats when fourteen days pass then even maximum pressure returns to baseline", () => {
    const saturated = needsState({ fatigue: 9000, hunger: 9000, thirst: 9000, hygiene: 9000 });
    const duration = 14 * 24 * HOUR;
    const needs = value(
      startVillageActivity(saturated, { activity: "WAIT", until: START + duration }),
    );
    const initial = value(createVillageEmotions(needs, OPENING));
    const messages = [
      { at: START, importance: 10000 },
      { at: START, importance: 10000 },
    ];
    const input = perception(
      START,
      [
        { alias: 1, signal: "THREAT" },
        { alias: 2, signal: "THREAT" },
      ],
      messages,
    );
    const peak = value(advanceVillageEmotions(initial, needs, input));
    const cooled = value(advanceVillageEmotions(peak, through(needs, duration)));

    expect(readVillageEmotions(peak)).toMatchObject({
      pressure: 10000,
      overloaded: true,
      emotions: { fear: 10000 },
    });
    expect(readVillageEmotions(cooled)).toMatchObject({
      pressure: 0,
      overloaded: false,
      emotions: { fear: 1000 },
    });
    expect(observeVillageTension(cooled)).toEqual({ tension: "NONE" });
  });

  it("given a separate daily justice control when dividing a day then the carried seconds preserve the ten percent reduction", () => {
    const initial = { formatVersion: 1, deficit: 1000, remainderSeconds: 0 };
    const first = value(advanceVillageJusticeControl(initial, 12 * HOUR));
    const split = value(advanceVillageJusticeControl(first, 12 * HOUR));

    expect(first).toEqual({ ...initial, remainderSeconds: 12 * HOUR });
    expect(split).toEqual({ ...initial, deficit: 900 });
    expect(value(advanceVillageJusticeControl(initial, 24 * HOUR))).toEqual(split);
    expect(advanceVillageJusticeControl(first, -1)).toMatchObject({ ok: false });
    expect(advanceVillageJusticeControl({ ...first, remainderSeconds: 86400 }, 0)).toMatchObject({
      ok: false,
    });
  });
});
