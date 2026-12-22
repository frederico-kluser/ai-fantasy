import { describe, expect, it } from "vitest";

import { value } from "../../test/support/village.ts";
import { OPENING } from "../../test/support/village-emotions.ts";
import { START } from "../../test/support/village-needs.ts";
import {
  emotionalBody,
  exercises,
  upbringing,
  type Exercise,
} from "../../test/support/village-traits.ts";
import { hashState } from "../session/hash.ts";
import { SECONDS_PER_DAY as DAY } from "./calendar.ts";
import { advanceVillageEmotions, createVillageEmotions } from "./emotions.ts";
import { formVillageTraits, readVillageDisposition } from "./formation.ts";

function form(rows: readonly Exercise[], at: number, resident = 0) {
  const { context, document } = upbringing(rows, at, resident);
  return value(formVillageTraits(context, document));
}

const lesson = { at: START, channel: "LESSON", teacher: 2 };
const later = 15 * 365 * DAY;

describe("experience and lasting formation (PSI-04)", () => {
  it("given one childhood exercise when reaching adulthood then the response was temporary", () => {
    const single = [{ at: START }];
    const immediate = form(single, START).tracks.empathy;
    expect(immediate.fixed).toBe(0);
    expect(immediate.tendency).toBeGreaterThan(0);
    expect(immediate.effective).toBeGreaterThan(0);
    expect(form(single, later).tracks.empathy).toMatchObject({
      fixed: 0,
      tendency: 0,
      effective: 0,
      pending: null,
      changes: [],
    });
  });

  it("given repeated practice when a second day closes then one bounded change survives to adulthood", () => {
    const rows = exercises();
    const before = form(rows, 2 * DAY - 1).tracks.empathy;
    const closed = form(rows, 2 * DAY).tracks.empathy;
    const adult = form(rows, later).tracks.empathy;
    expect(before.fixed).toBe(0);
    expect(before.pending?.count).toBeGreaterThanOrEqual(30);
    expect(closed.changes).toMatchObject([
      { at: 2 * DAY, before: 0, after: 500, window: before.pending },
    ]);
    expect(closed.pending).toBeNull();
    expect(adult).toMatchObject({
      tendency: 0,
      fixed: 500,
      effective: 500,
      changes: closed.changes,
    });
    expect(adult.samples.at(-1)).toMatchObject({ at: START + DAY + 49, exercise: 50 });
  });

  it("given many exercises near midnight when two calendar days end then seconds alone cannot fix a trait", () => {
    const burst = Array.from({ length: 50 }, (_, i) => ({ at: DAY - 25 + i }));
    const short = form(burst, 2 * DAY).tracks.empathy;
    expect(short.pending?.count).toBeGreaterThanOrEqual(30);
    expect(short.changes).toEqual([]);
    expect(form(exercises(50, 0), DAY).tracks.empathy.changes).toEqual([]);
  });

  it("given a maintained pattern when a contrary signal arrives before close then the window resets", () => {
    const rows = [...exercises(), { at: START + DAY + 60, signal: -10000 }];
    expect(form(rows, 2 * DAY).tracks.empathy).toMatchObject({
      fixed: 0,
      pending: null,
      changes: [],
    });
  });

  it("given negative and weak signals when repeating them then direction and strength bound the result", () => {
    const negative = exercises().map((row) => ({ ...row, signal: -10000 }));
    const weak = exercises().map((row) => ({ ...row, signal: 5000 }));
    expect(form(negative, later).tracks.empathy.fixed).toBe(-500);
    expect(form(weak, later).tracks.empathy.fixed).toBe(0);
  });

  it("given siblings in the same exercise when responding then distinct rates depend on their own sensitivities", () => {
    const left = form([{ at: START }], START);
    const right = form([{ at: START }], START, 1);
    expect(left.sensitivities.rhythm).not.toBe(right.sensitivities.rhythm);
    expect(left.tracks.empathy.tendency).not.toBe(right.tracks.empathy.tendency);
    expect(form([], START).tracks.empathy).toMatchObject({ fixed: 0, tendency: 0, samples: [] });
  });

  it("given the same teacher when the eighteenth birthday starts then the adult rate applies", () => {
    const birthday = 13 * 365 * DAY;
    const before = { ...lesson, at: birthday - 1, teacher: 3 };
    const after = { ...before, at: birthday };
    const track = form([before, after], birthday).tracks.empathy;

    expect(track.samples).toMatchObject([
      { age: 17, caregiver: true },
      { age: 18, caregiver: true },
    ]);
    expect(track.samples[0]?.rate).toBeGreaterThan(2 * (track.samples[1]?.rate ?? 0));
  });

  it("given a change of caregiver when lessons continue then only the current known teacher gets support", () => {
    const change = START + DAY;
    const rows = [lesson, { ...lesson, at: change }, { ...lesson, at: change + 1, teacher: 3 }];
    const track = form(rows, change + 1).tracks.empathy;
    expect(track.samples).toMatchObject([
      { person: 2, caregiver: true },
      { person: 2, caregiver: false },
      { person: 3, caregiver: true },
    ]);
    expect(track.samples[0]?.rate).toBeGreaterThan(track.samples[1]?.rate ?? 0);
    expect(track.samples[2]?.rate).toBe(track.samples[0]?.rate);
  });

  it("given an observed model and direct experience when opening a reversed journal then history is canonical", () => {
    const rows = [
      { at: START, channel: "MODEL", visible: true },
      { at: START + 1, channel: "EXPERIENCE" },
    ];
    const { context, document } = upbringing(rows, DAY);
    const reverse = { ...document, experiences: document.experiences.toReversed() };
    const first = value(formVillageTraits(context, document));
    const second = value(formVillageTraits(context, JSON.parse(JSON.stringify(reverse))));
    expect(first.tracks.empathy.samples).toMatchObject([
      { channel: "MODEL" },
      { channel: "EXPERIENCE" },
    ]);
    expect(hashState(second)).toBe(hashState(first));
  });

  it("given a current emotional shock when reading a disposition then its pressure cannot set a permanent trait", () => {
    const { body, life, family } = emotionalBody();
    const {
      context: { episodes },
      document,
    } = upbringing([{ at: START, channel: "EXPERIENCE" }], START);
    const formation = value(formVillageTraits({ life, family, episodes }, document));
    const open = value(createVillageEmotions(body, OPENING));
    const appraisal = {
      formatVersion: 1,
      resident: 0,
      at: START,
      appraisals: [{ alias: 1, signal: "THREAT" }],
    };
    const shock = value(advanceVillageEmotions(open, body, { document: appraisal, episodes }));
    const reading = value(readVillageDisposition(formation, shock));
    expect(reading.pressure).toBe(5000);
    expect(reading.emotions.fear).toBe(10000);
    expect(reading.traits.empathy).toBe(formation.tracks.empathy.effective);
    expect(formation.tracks.empathy.fixed).toBe(0);
    expect(readVillageDisposition(formation, { ...shock, at: START + 1 }).ok).toBe(false);
    expect(readVillageDisposition(formation, { ...shock, resident: 1 }).ok).toBe(false);
  });
});

describe("formation evidence boundaries", () => {
  it.each([
    { rows: [lesson, { ...lesson, serial: 1 }], code: "DUPLICATE_EXERCISE" },
    { rows: [{ ...lesson, hidden: true }], code: "INVALID_EXPERIENCE" },
    { rows: [{ at: START, channel: "MODEL" }], code: "INVALID_EXPERIENCE" },
    { rows: [{ at: START, channel: "HABIT", visible: true }], code: "INVALID_EXPERIENCE" },
    { rows: [{ at: START, importance: 0 }], code: "INVALID_EXPERIENCE" },
    { rows: [{ at: START, signal: 123 }], code: "INVALID_FORMATION" },
    { rows: [{ at: START + 1 }], code: "INVALID_EXPERIENCE" },
  ])(
    "given unsupported history %# when forming traits then no partial result escapes",
    ({ rows, code }) => {
      const { context, document } = upbringing(rows, START);
      expect(formVillageTraits(context, document)).toEqual({ ok: false, error: { code } });
    },
  );

  it("given one personal receipt when a caller reuses it or changes the owner then the request fails intact", () => {
    const { context, document } = upbringing([lesson], START + 1);
    const before = hashState(document);
    const duplicate = [...document.experiences, ...document.experiences];
    const stale = { ...document.experiences[0], at: START + 1 };
    expect(formVillageTraits(context, { ...document, experiences: duplicate }).ok).toBe(false);
    expect(formVillageTraits(context, { ...document, experiences: [stale] }).ok).toBe(false);
    expect(formVillageTraits(context, { ...document, resident: 1 }).ok).toBe(false);
    expect(formVillageTraits(context, { ...document, resident: 4 }).ok).toBe(false);
    expect(formVillageTraits(context, { ...document, resident: 9 }).ok).toBe(false);
    expect(formVillageTraits(context, { ...document, formatVersion: 2 }).ok).toBe(false);
    expect(formVillageTraits(context, { ...document, fixed: 9000 }).ok).toBe(false);
    expect(hashState(document)).toBe(before);
  });
});
