import { describe, expect, it } from "vitest";

import { instantOfDate } from "./calendar.ts";
import {
  ageInYears,
  birthdayInYear,
  contractDeadline,
  emptyOccurrences,
  processBirthday,
  processDeadline,
} from "./events.ts";
import {
  BIRTH_INSTANT,
  instant,
  REFORM_INSTANT,
  reformedCalendar,
  referenceCalendar,
  value,
} from "../../test/support/village.ts";
import type { ResidentId, VillageFactId } from "./ids.ts";

const resident = 0 as ResidentId;

describe("village birthdays, ages and deadlines (TEM-01)", () => {
  it("given a birthday day when its first second starts then the chronological age turns and one second before it does not", () => {
    const calendar = referenceCalendar();
    const birthday = value(instantOfDate(calendar, { year: 2, month: 3, day: 10 }));
    const birth = instant(BIRTH_INSTANT);

    expect(ageInYears(calendar, birth, instant(birthday - 1))).toEqual({ ok: true, value: 0 });
    expect(ageInYears(calendar, birth, birthday)).toEqual({ ok: true, value: 1 });
    expect(birthdayInYear(calendar, birth, resident, 2)).toEqual({
      ok: true,
      value: {
        resident,
        year: 2,
        date: { year: 2, month: 3, day: 10 },
        instant: birthday,
        suppressed: false,
      },
    });
  });

  it("given an instant before the birth when aging then it is BEFORE_BIRTH", () => {
    const birth = instant(BIRTH_INSTANT);

    expect(ageInYears(referenceCalendar(), birth, instant(BIRTH_INSTANT - 1))).toEqual({
      ok: false,
      error: "BEFORE_BIRTH",
    });
  });

  it("given the birth year when asking for a birthday then no anniversary has happened yet", () => {
    expect(birthdayInYear(referenceCalendar(), instant(BIRTH_INSTANT), resident, 1)).toEqual({
      ok: true,
      value: null,
    });
  });

  it("given a reform that suppresses the birthday when resuming before and after then it falls on the next existing day once", () => {
    const calendar = reformedCalendar();
    const birth = instant(BIRTH_INSTANT);

    expect(birthdayInYear(calendar, birth, resident, 4)).toEqual({
      ok: true,
      value: {
        resident,
        year: 4,
        date: { year: 4, month: 3, day: 15 },
        instant: instant(REFORM_INSTANT),
        suppressed: true,
      },
    });
    expect(ageInYears(calendar, birth, instant(REFORM_INSTANT - 1))).toEqual({
      ok: true,
      value: 2,
    });
    expect(ageInYears(calendar, birth, instant(REFORM_INSTANT))).toEqual({ ok: true, value: 3 });
  });

  it("given the next year after the reform when asking for the birthday then it returns to its nominal date", () => {
    const calendar = reformedCalendar();
    const birth = instant(BIRTH_INSTANT);
    const next = value(instantOfDate(calendar, { year: 5, month: 3, day: 10 }));

    expect(birthdayInYear(calendar, birth, resident, 5)).toEqual({
      ok: true,
      value: {
        resident,
        year: 5,
        date: { year: 5, month: 3, day: 10 },
        instant: next,
        suppressed: false,
      },
    });
  });

  it("given the same birthday claimed twice around the reform when processing then only the first claim passes", () => {
    const first = processBirthday(emptyOccurrences(), resident, 4);
    const second = processBirthday(first.ledger, resident, 4);

    expect([first.first, second.first, second.ledger]).toEqual([true, false, first.ledger]);
  });

  it("given a contract made before the reform when resolving its due date then the rule then in force fixes the instant", () => {
    const calendar = reformedCalendar();
    const contractedAt = value(instantOfDate(calendar, { year: 3, month: 1, day: 1 }));
    const deadline = value(
      contractDeadline(calendar, {
        id: 0 as VillageFactId,
        contractedAt,
        dueDate: { year: 4, month: 3, day: 10 },
      }),
    );

    expect(deadline).toEqual({
      id: 0,
      contractedAt,
      ruleVersion: 1,
      dueDate: { year: 4, month: 3, day: 10 },
      due: instant(REFORM_INSTANT),
    });
  });

  it("given a contract made after the reform when resolving its due date then the new rule is captured", () => {
    const calendar = reformedCalendar();
    const contractedAt = instant(REFORM_INSTANT);
    const due = value(instantOfDate(calendar, { year: 5, month: 3, day: 10 }));
    const deadline = value(
      contractDeadline(calendar, {
        id: 1 as VillageFactId,
        contractedAt,
        dueDate: { year: 5, month: 3, day: 10 },
      }),
    );

    expect(deadline.ruleVersion).toBe(2);
    expect(deadline.due).toBe(due);
  });

  it("given a due date before the contract when scheduling then it is BEFORE_CONTRACT", () => {
    const calendar = referenceCalendar();
    const contractedAt = value(instantOfDate(calendar, { year: 3, month: 1, day: 1 }));

    expect(
      contractDeadline(calendar, {
        id: 0 as VillageFactId,
        contractedAt,
        dueDate: { year: 2, month: 1, day: 1 },
      }),
    ).toEqual({ ok: false, error: "BEFORE_CONTRACT" });
  });

  it("given an impossible due date when scheduling then it is NONEXISTENT_DATE", () => {
    const calendar = referenceCalendar();
    const contractedAt = value(instantOfDate(calendar, { year: 1, month: 1, day: 1 }));

    expect(
      contractDeadline(calendar, {
        id: 0 as VillageFactId,
        contractedAt,
        dueDate: { year: 2, month: 2, day: 30 },
      }),
    ).toEqual({ ok: false, error: "NONEXISTENT_DATE" });
  });

  it("given the same deadline claimed twice when processing then only the first claim passes", () => {
    const first = processDeadline(emptyOccurrences(), 0 as VillageFactId);
    const second = processDeadline(first.ledger, 0 as VillageFactId);

    expect([first.first, second.first, second.ledger]).toEqual([true, false, first.ledger]);
  });

  it("given an instant before the epoch when aging then negative instants are valid campaign time", () => {
    const bornBefore = instant(-10 * 86_400);
    const at = instant(0);

    expect(ageInYears(referenceCalendar(), bornBefore, at)).toEqual({
      ok: true,
      value: 0,
    });
  });
});
