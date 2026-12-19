import { describe, expect, it } from "vitest";

import {
  dateOfInstant,
  instantOfDate,
  toInstant,
  HORIZON_DAYS,
  HORIZON_SECONDS,
  SECONDS_PER_DAY,
  type Instant,
} from "./calendar.ts";
import {
  instant,
  REFORM_INSTANT,
  reformedCalendar,
  referenceCalendar,
  roundTripsDay,
  startOfDay,
} from "../../test/support/village.ts";

describe("village civil calendar (TEM-01)", () => {
  it("given the reference calendar when converting every day of the 50-year horizon then dates and instants round-trip", () => {
    const calendar = referenceCalendar();
    const results = Array.from({ length: HORIZON_DAYS }, (_, day) => roundTripsDay(calendar, day));

    expect(results.every(Boolean)).toBe(true);
  });

  it("given the last second of the horizon when converting then it is year 50, month 12, day 31", () => {
    const calendar = referenceCalendar();

    expect(dateOfInstant(calendar, instant(HORIZON_SECONDS - 1))).toEqual({
      ok: true,
      value: { year: 50, month: 12, day: 31 },
    });
  });

  it("given the start of the next year when resolving its date then it is the end of the 50-year horizon", () => {
    const calendar = referenceCalendar();

    expect(instantOfDate(calendar, { year: 51, month: 1, day: 1 })).toEqual({
      ok: true,
      value: instant(HORIZON_SECONDS),
    });
  });

  it("given a year turn when converting the last and first second then the date changes at midnight", () => {
    const calendar = referenceCalendar();

    expect(dateOfInstant(calendar, instant(365 * SECONDS_PER_DAY - 1))).toEqual({
      ok: true,
      value: { year: 1, month: 12, day: 31 },
    });
    expect(dateOfInstant(calendar, instant(365 * SECONDS_PER_DAY))).toEqual({
      ok: true,
      value: { year: 2, month: 1, day: 1 },
    });
  });

  it("given the first and last second of a day when converting then both stay on the same date", () => {
    const calendar = referenceCalendar();
    const start = startOfDay(68);

    expect(dateOfInstant(calendar, start)).toEqual({
      ok: true,
      value: { year: 1, month: 3, day: 10 },
    });
    expect(dateOfInstant(calendar, instant(start + SECONDS_PER_DAY - 1))).toEqual({
      ok: true,
      value: { year: 1, month: 3, day: 10 },
    });
    expect(dateOfInstant(calendar, instant(start + SECONDS_PER_DAY))).toEqual({
      ok: true,
      value: { year: 1, month: 3, day: 11 },
    });
  });

  it.each([
    ["a fraction", 1.5],
    ["NaN", Number.NaN],
    ["infinity", Number.POSITIVE_INFINITY],
    ["a value beyond safe integers", Number.MAX_SAFE_INTEGER + 1],
  ])(
    "given %s as an instant when validating then it is an INVALID_INSTANT error",
    (_label, value) => {
      expect(toInstant(value)).toEqual({ ok: false, error: "INVALID_INSTANT" });
    },
  );

  it("given an invalid instant when converting then the calendar returns a typed error", () => {
    expect(dateOfInstant(referenceCalendar(), 1.5 as Instant)).toEqual({
      ok: false,
      error: "INVALID_INSTANT",
    });
  });

  it("given a date whose year overflows the safe integers when resolving it then it is OUT_OF_RANGE", () => {
    expect(instantOfDate(referenceCalendar(), { year: 1e15, month: 1, day: 1 })).toEqual({
      ok: false,
      error: "OUT_OF_RANGE",
    });
  });

  it("given the reformed calendar when converting every day of the 50-year horizon then it round-trips", () => {
    const calendar = reformedCalendar();
    const results = Array.from({ length: HORIZON_DAYS }, (_, day) => roundTripsDay(calendar, day));

    expect(results.every(Boolean)).toBe(true);
  });

  it("given the reform instant when resuming one second before and after then the date jumps over the suppressed days", () => {
    const calendar = reformedCalendar();

    expect(dateOfInstant(calendar, instant(REFORM_INSTANT - 1))).toEqual({
      ok: true,
      value: { year: 4, month: 3, day: 9 },
    });
    expect(dateOfInstant(calendar, instant(REFORM_INSTANT))).toEqual({
      ok: true,
      value: { year: 4, month: 3, day: 15 },
    });
  });

  it("given a date suppressed by the reform when resolving it then it is NONEXISTENT_DATE", () => {
    expect(instantOfDate(reformedCalendar(), { year: 4, month: 3, day: 10 })).toEqual({
      ok: false,
      error: "NONEXISTENT_DATE",
    });
  });

  it("given a malformed date when resolving it then it is INVALID_DATE", () => {
    expect(instantOfDate(referenceCalendar(), { year: 1, month: 0, day: 10 })).toEqual({
      ok: false,
      error: "INVALID_DATE",
    });
  });
});
