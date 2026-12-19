import { describe, expect, it } from "vitest";

import { hashState } from "../session/hash.ts";
import {
  advanceLife,
  checkVillageLifeState,
  createVillageLifeState,
  lifeAgeAt,
  lifeCalendarEvents,
  lifePositionOf,
  parseVillageLifeState,
} from "./life.ts";
import {
  advanceMany,
  createLife,
  lifeFixture,
  lifeValue,
  positionOfStep,
  type LifeCampaignFixture,
} from "../../test/support/village-life.ts";
import {
  instant,
  REFORM_INSTANT,
  reformedCalendar,
  referenceCalendar,
  startOfDay,
  value,
} from "../../test/support/village.ts";
import type { CalendarSet } from "./calendar.ts";
import type { ResidentId } from "./ids.ts";
import type { LifeBirthInput, VillageLifeState } from "./life-types.ts";

const RESIDENT = 0 as ResidentId;

const exactBirthDay = 68;
const exactFixture = (calendar: CalendarSet = referenceCalendar()): LifeCampaignFixture =>
  lifeFixture([{ kind: "EXACT", instant: startOfDay(exactBirthDay) }], calendar);
const exactLife = (calendar: CalendarSet = referenceCalendar()): VillageLifeState =>
  createLife(exactFixture(calendar), startOfDay(exactBirthDay));

const approximateCentre = startOfDay(-14_600);
const approximateFixture = (): LifeCampaignFixture =>
  lifeFixture([
    {
      kind: "APPROXIMATE",
      interval: {
        earliest: instant(approximateCentre - 100),
        latest: instant(approximateCentre + 100),
      },
    },
  ]);

const progression = [
  {
    age: 0,
    expected: {
      step: 0,
      stage: "INFANT",
      care: "FULL",
      capabilities: { selfCare: 0, mobility: 0, work: 0, cognition: 1000 },
    },
  },
  {
    age: 1,
    expected: {
      step: 1,
      stage: "CHILD",
      care: "FULL",
      capabilities: { selfCare: 1500, mobility: 3500, work: 0, cognition: 2500 },
    },
  },
  {
    age: 2,
    expected: {
      step: 2,
      stage: "CHILD",
      care: "PARTIAL",
      capabilities: { selfCare: 3500, mobility: 6000, work: 0, cognition: 4500 },
    },
  },
  {
    age: 6,
    expected: {
      step: 3,
      stage: "CHILD",
      care: "PARTIAL",
      capabilities: { selfCare: 6000, mobility: 9000, work: 1000, cognition: 6500 },
    },
  },
  {
    age: 12,
    expected: {
      step: 4,
      stage: "CHILD",
      care: "PARTIAL",
      capabilities: { selfCare: 7500, mobility: 10_000, work: 2000, cognition: 7500 },
    },
  },
  {
    age: 13,
    expected: {
      step: 5,
      stage: "ADOLESCENT",
      care: "NONE",
      capabilities: { selfCare: 8000, mobility: 10_000, work: 3000, cognition: 8000 },
    },
  },
  {
    age: 16,
    expected: {
      step: 6,
      stage: "ADOLESCENT",
      care: "NONE",
      capabilities: { selfCare: 9000, mobility: 10_000, work: 5000, cognition: 9000 },
    },
  },
  {
    age: 18,
    expected: {
      step: 7,
      stage: "ADULT",
      care: "NONE",
      capabilities: { selfCare: 10_000, mobility: 10_000, work: 8000, cognition: 10_000 },
    },
  },
  {
    age: 25,
    expected: {
      step: 8,
      stage: "ADULT",
      care: "NONE",
      capabilities: { selfCare: 10_000, mobility: 10_000, work: 10_000, cognition: 10_000 },
    },
  },
  {
    age: 50,
    expected: {
      step: 9,
      stage: "ADULT",
      care: "NONE",
      capabilities: { selfCare: 10_000, mobility: 9800, work: 9500, cognition: 10_000 },
    },
  },
  {
    age: 65,
    expected: {
      step: 10,
      stage: "ELDER",
      care: "NONE",
      capabilities: { selfCare: 9500, mobility: 9000, work: 5000, cognition: 9500 },
    },
  },
  {
    age: 70,
    expected: {
      step: 11,
      stage: "ELDER",
      care: "NONE",
      capabilities: { selfCare: 9000, mobility: 8000, work: 2000, cognition: 9000 },
    },
  },
  {
    age: 75,
    expected: {
      step: 12,
      stage: "ELDER",
      care: "PARTIAL",
      capabilities: { selfCare: 7500, mobility: 6500, work: 0, cognition: 8500 },
    },
  },
  {
    age: 80,
    expected: {
      step: 13,
      stage: "ELDER",
      care: "PARTIAL",
      capabilities: { selfCare: 5000, mobility: 4000, work: 0, cognition: 8000 },
    },
  },
  {
    age: 85,
    expected: {
      step: 14,
      stage: "ELDER",
      care: "FULL",
      capabilities: { selfCare: 2500, mobility: 2000, work: 0, cognition: 7000 },
    },
  },
  {
    age: 90,
    expected: {
      step: 15,
      stage: "ELDER",
      care: "FULL",
      capabilities: { selfCare: 1000, mobility: 1000, work: 0, cognition: 6000 },
    },
  },
] as const;

describe("village life stages and calendar events (VID-01)", () => {
  it("given an open encounter spanning the eighteenth birthday when life advances at the birthday and at the encounter end then the transition is recorded once and the stored position is adult", () => {
    const fixture = lifeFixture([{ kind: "EXACT", instant: startOfDay(-17 * 365) }]);
    const state = createLife(fixture, instant(0));
    const events = lifeValue(lifeCalendarEvents(state, startOfDay(360), startOfDay(370)));

    expect(events).toEqual([
      {
        kind: "BIRTHDAY",
        resident: RESIDENT,
        year: 2,
        date: { year: 2, month: 1, day: 1 },
        instant: startOfDay(365),
        suppressed: false,
        certainty: "EXACT",
      },
      {
        kind: "TRANSITION",
        resident: RESIDENT,
        step: 7,
        instant: startOfDay(365),
        stage: "ADULT",
        care: "NONE",
        capabilities: { selfCare: 10_000, mobility: 10_000, work: 8000, cognition: 10_000 },
        certainty: "EXACT",
      },
    ]);

    const before = lifeValue(advanceLife(state, instant(startOfDay(365) - 1)));
    expect(lifePositionOf(before, RESIDENT)?.stage).toBe("ADOLESCENT");
    const during = lifeValue(advanceLife(before, startOfDay(365)));
    expect(during.residents.map(({ transitions }) => transitions.length)).toEqual([1]);
    expect(lifePositionOf(during, RESIDENT)).toEqual(positionOfStep(7));
    const after = lifeValue(advanceLife(during, startOfDay(370)));
    expect(after.residents.map(({ transitions }) => transitions)).toEqual(
      during.residents.map(({ transitions }) => transitions),
    );
    expect(lifePositionOf(after, RESIDENT)).toEqual(lifePositionOf(during, RESIDENT));
  });

  it("given a resident past the thirteenth birthday when the state is reopened and advances to eighteen then only the later transitions are added and the stored position is adult", () => {
    const fixture = exactFixture();
    const created = createLife(fixture, startOfDay(exactBirthDay));
    const atThirteen = lifeValue(advanceLife(created, startOfDay(exactBirthDay + 13 * 365)));

    expect(lifePositionOf(atThirteen, RESIDENT)).toEqual(positionOfStep(5));
    const reopened = value(parseVillageLifeState(JSON.parse(JSON.stringify(atThirteen))));
    expect(reopened).toEqual(atThirteen);

    const atEighteen = lifeValue(advanceLife(reopened, startOfDay(exactBirthDay + 18 * 365)));
    expect(
      atEighteen.residents.map(({ transitions }) => transitions.map(({ step }) => step)),
    ).toEqual([[1, 2, 3, 4, 5, 6, 7]]);
    expect(lifePositionOf(atEighteen, RESIDENT)).toEqual(positionOfStep(7));
    expect(lifeAgeAt(atEighteen, RESIDENT, startOfDay(exactBirthDay + 18 * 365))).toEqual({
      ok: true,
      value: { years: 18, certainty: "EXACT" },
    });
    expect(lifeValue(advanceLife(atEighteen, startOfDay(exactBirthDay + 18 * 365)))).toEqual(
      atEighteen,
    );
  });

  it("given a founder without a detailed date when seeded with an explicit interval then the interval and one midpoint imputation are recorded and approximate events are identified", () => {
    const fixture = approximateFixture();
    const state = createLife(fixture, instant(0));

    expect(state.residents.map(({ birth }) => birth)).toEqual([
      {
        certainty: "APPROXIMATE",
        interval: {
          earliest: instant(approximateCentre - 100),
          latest: instant(approximateCentre + 100),
        },
        imputation: { method: "MIDPOINT", at: approximateCentre },
      },
    ]);
    expect(lifePositionOf(state, RESIDENT)).toEqual(positionOfStep(8));
    expect(lifeAgeAt(state, RESIDENT, instant(0))).toEqual({
      ok: true,
      value: { years: 40, certainty: "APPROXIMATE" },
    });

    const events = lifeValue(lifeCalendarEvents(state, startOfDay(3649), startOfDay(3651)));
    expect(events).toEqual([
      {
        kind: "BIRTHDAY",
        resident: RESIDENT,
        year: 11,
        date: { year: 11, month: 1, day: 1 },
        instant: startOfDay(3650),
        suppressed: false,
        certainty: "APPROXIMATE",
      },
      {
        kind: "TRANSITION",
        resident: RESIDENT,
        step: 9,
        instant: startOfDay(3650),
        stage: "ADULT",
        care: "NONE",
        capabilities: { selfCare: 10_000, mobility: 9800, work: 9500, cognition: 10_000 },
        certainty: "APPROXIMATE",
      },
    ]);
    expect(hashState(createLife(approximateFixture(), instant(0)))).toBe(hashState(state));
    expect(JSON.stringify(state)).not.toContain("ageBand");
  });

  it("given an undated founder with an explicit position when life advances for decades then no birthday, age or transition is invented", () => {
    const state = createLife(lifeFixture([{ kind: "UNKNOWN", step: 7 }]), instant(0));

    expect(state.residents.map(({ birth }) => birth)).toEqual([{ certainty: "UNKNOWN" }]);
    expect(lifePositionOf(state, RESIDENT)).toEqual(positionOfStep(7));
    expect(lifeAgeAt(state, RESIDENT, instant(0))).toEqual({ ok: true, value: null });
    expect(lifeValue(lifeCalendarEvents(state, instant(0), startOfDay(365 * 50)))).toEqual([]);
    const future = lifeValue(advanceLife(state, startOfDay(365 * 50)));
    expect(
      future.residents.map(({ position, transitions }) => [position.step, transitions.length]),
    ).toEqual([[7, 0]]);
  });

  it.each(progression)(
    "given an exact birth when life advances to age $age then the stored stage, care and capabilities follow the scenario",
    ({ age, expected }) => {
      const state = lifeValue(
        advanceLife(
          createLife(exactFixture(), startOfDay(exactBirthDay)),
          startOfDay(exactBirthDay + age * 365),
        ),
      );

      expect(lifePositionOf(state, RESIDENT)).toEqual(expected);
    },
  );

  it("given one continuous advance and the same range cut at birthdays when comparing then every transition, position and hash matches", () => {
    const created = exactLife();
    const end = startOfDay(exactBirthDay + 90 * 365);
    const continuous = lifeValue(advanceLife(created, end));
    const parted = advanceMany(created, [
      startOfDay(exactBirthDay + 1 * 365),
      startOfDay(exactBirthDay + 6 * 365),
      startOfDay(exactBirthDay + 12 * 365),
      startOfDay(exactBirthDay + 13 * 365),
      startOfDay(exactBirthDay + 18 * 365),
      startOfDay(exactBirthDay + 50 * 365),
      startOfDay(exactBirthDay + 65 * 365),
      startOfDay(exactBirthDay + 75 * 365),
      end,
    ]);

    expect(parted).toEqual(continuous);
    expect(hashState(parted)).toBe(hashState(continuous));
    expect(
      continuous.residents.map(({ transitions }) => transitions.map(({ step }) => step)),
    ).toEqual([[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]]);
    expect(lifeValue(advanceLife(continuous, end))).toEqual(continuous);
  });

  it("given the written life state when checking and parsing it then the same canonical state is returned", () => {
    const state = exactLife();
    const advanced = lifeValue(advanceLife(state, startOfDay(exactBirthDay + 18 * 365)));

    expect(checkVillageLifeState(advanced)).toEqual({ ok: true, value: advanced });
    expect(parseVillageLifeState(JSON.parse(JSON.stringify(advanced)))).toEqual({
      ok: true,
      value: advanced,
    });
  });

  it("given a calendar reform that suppresses the birthday when listing life events then the observed birthday is reported on the next valid day once", () => {
    const state = exactLife(reformedCalendar());
    const events = lifeValue(lifeCalendarEvents(state, startOfDay(1150), startOfDay(1170)));

    expect(events).toEqual([
      {
        kind: "BIRTHDAY",
        resident: RESIDENT,
        year: 4,
        date: { year: 4, month: 3, day: 15 },
        instant: instant(REFORM_INSTANT),
        suppressed: true,
        certainty: "EXACT",
      },
    ]);
    expect(lifeAgeAt(state, RESIDENT, instant(REFORM_INSTANT - 1))).toEqual({
      ok: true,
      value: { years: 2, certainty: "EXACT" },
    });
    expect(lifeAgeAt(state, RESIDENT, instant(REFORM_INSTANT))).toEqual({
      ok: true,
      value: { years: 3, certainty: "EXACT" },
    });
  });

  it("given an identity whose birth instant differs or lacks one when seeding an exact date then the seed is refused as INVALID_BIRTH", () => {
    const fixture = exactFixture();
    const mismatch = {
      ...fixture,
      seed: {
        residents: [
          {
            resident: RESIDENT,
            birth: { certainty: "EXACT" as const, instant: startOfDay(exactBirthDay + 1) },
          },
        ],
      },
    };

    expect(
      createVillageLifeState(
        mismatch.calendar,
        mismatch.identities,
        mismatch.seed,
        startOfDay(exactBirthDay),
      ),
    ).toMatchObject({ ok: false, error: { code: "INVALID_BIRTH", resident: RESIDENT } });

    const approximate = approximateFixture();
    const invented = {
      ...approximate,
      seed: {
        residents: [
          { resident: RESIDENT, birth: { certainty: "EXACT" as const, instant: instant(0) } },
        ],
      },
    };
    expect(
      createVillageLifeState(invented.calendar, invented.identities, invented.seed, instant(0)),
    ).toMatchObject({ ok: false, error: { code: "INVALID_BIRTH", resident: RESIDENT } });
  });

  it("given an approximate founder with an inverted interval when seeding then it is refused as INVALID_BIRTH", () => {
    const fixture = lifeFixture([
      {
        kind: "APPROXIMATE",
        interval: { earliest: instant(100), latest: instant(50) },
      },
    ]);

    expect(
      createVillageLifeState(fixture.calendar, fixture.identities, fixture.seed, instant(1000)),
    ).toMatchObject({ ok: false, error: { code: "INVALID_BIRTH", resident: RESIDENT } });
  });

  it("given seeds missing a resident or naming an unknown one when creating then the typed identity errors are returned", () => {
    const fixture = exactFixture();
    const missing = { ...fixture, seed: { residents: [] } };
    const extra = {
      ...fixture,
      seed: {
        residents: [
          ...fixture.seed.residents,
          {
            resident: 99 as ResidentId,
            birth: { certainty: "UNKNOWN" } satisfies LifeBirthInput,
            position: positionOfStep(0),
          },
        ],
      },
    };

    expect(
      createVillageLifeState(
        missing.calendar,
        missing.identities,
        missing.seed,
        startOfDay(exactBirthDay),
      ),
    ).toMatchObject({ ok: false, error: { code: "MISSING_RESIDENT", resident: RESIDENT } });
    expect(
      createVillageLifeState(
        extra.calendar,
        extra.identities,
        extra.seed,
        startOfDay(exactBirthDay),
      ),
    ).toMatchObject({ ok: false, error: { code: "UNKNOWN_RESIDENT", resident: 99 } });
  });

  it("given an undated founder without a position or with a mismatched position when creating then it is refused", () => {
    const fixture = lifeFixture([{ kind: "UNKNOWN", step: 7 }]);
    const withoutPosition = {
      ...fixture,
      seed: { residents: [{ resident: RESIDENT, birth: { certainty: "UNKNOWN" as const } }] },
    };
    const badPosition = {
      ...fixture,
      seed: {
        residents: [
          {
            resident: RESIDENT,
            birth: { certainty: "UNKNOWN" as const },
            position: { ...positionOfStep(7), care: "FULL" as const },
          },
        ],
      },
    };
    const exactWithPosition = {
      ...exactFixture(),
      seed: {
        residents: [
          {
            resident: RESIDENT,
            birth: { certainty: "EXACT" as const, instant: startOfDay(exactBirthDay) },
            position: positionOfStep(0),
          },
        ],
      },
    };

    expect(
      createVillageLifeState(
        withoutPosition.calendar,
        withoutPosition.identities,
        withoutPosition.seed,
        instant(0),
      ),
    ).toMatchObject({
      ok: false,
      error: { code: "MISSING_POSITION", resident: RESIDENT },
    });
    expect(
      createVillageLifeState(
        badPosition.calendar,
        badPosition.identities,
        badPosition.seed,
        instant(0),
      ),
    ).toMatchObject({
      ok: false,
      error: { code: "INVALID_POSITION", resident: RESIDENT },
    });
    expect(
      createVillageLifeState(
        exactWithPosition.calendar,
        exactWithPosition.identities,
        exactWithPosition.seed,
        startOfDay(exactBirthDay),
      ),
    ).toMatchObject({
      ok: false,
      error: { code: "UNEXPECTED_POSITION", resident: RESIDENT },
    });
  });

  it("given a state with a presentation field, an unknown version or a tampered timeline when parsing then it is refused without partial reading", () => {
    const advanced = lifeValue(advanceLife(exactLife(), startOfDay(exactBirthDay + 18 * 365)));
    const saved: unknown = JSON.parse(JSON.stringify(advanced));

    expect(parseVillageLifeState({ ...(saved as object), formatVersion: 2 })).toEqual({
      ok: false,
      error: { code: "UNSUPPORTED_LIFE_VERSION" },
    });
    expect(parseVillageLifeState({ ...(saved as object), ageBand: "ADULT" })).toEqual({
      ok: false,
      error: { code: "INVALID_LIFE_STATE" },
    });
    expect(
      parseVillageLifeState({
        ...advanced,
        residents: advanced.residents.map((resident) => ({
          ...resident,
          transitions: resident.transitions.slice(0, -1),
        })),
      }),
    ).toMatchObject({ ok: false, error: { code: "INVALID_LIFE_STATE" } });
  });

  it("given an approximate state whose imputation was altered when parsing then it is refused as INVALID_LIFE_STATE", () => {
    const state = createLife(approximateFixture(), instant(0));
    const alteredBirth = {
      certainty: "APPROXIMATE",
      interval: {
        earliest: instant(approximateCentre - 100),
        latest: instant(approximateCentre + 100),
      },
      imputation: { method: "MIDPOINT", at: instant(approximateCentre + 1) },
    } as const;
    const altered = {
      ...state,
      residents: state.residents.map((resident) => ({
        ...resident,
        birth: alteredBirth,
      })),
    };

    expect(parseVillageLifeState(altered)).toMatchObject({
      ok: false,
      error: { code: "INVALID_LIFE_STATE" },
    });
  });

  it("given a capability above the unipolar scale when parsing a life state then the strict schema refuses it", () => {
    const state = exactLife();
    const raw = {
      ...state,
      residents: state.residents.map((resident) => ({
        ...resident,
        position: {
          ...resident.position,
          capabilities: { ...resident.position.capabilities, selfCare: 10_001 },
        },
      })),
    };

    expect(parseVillageLifeState(raw)).toEqual({
      ok: false,
      error: { code: "INVALID_LIFE_STATE" },
    });
  });

  it("given a query before the closed instant, an inverted range, an unknown resident or a birth in the future then the typed errors are returned", () => {
    const state = exactLife();
    const advanced = lifeValue(advanceLife(state, startOfDay(exactBirthDay + 1 * 365)));

    expect(lifeCalendarEvents(advanced, startOfDay(0), startOfDay(1000))).toMatchObject({
      ok: false,
      error: { code: "PAST_INSTANT" },
    });
    expect(lifeCalendarEvents(state, startOfDay(1000), startOfDay(999))).toMatchObject({
      ok: false,
      error: { code: "INVALID_RANGE" },
    });
    expect(lifeAgeAt(state, 99 as ResidentId, startOfDay(1000))).toMatchObject({
      ok: false,
      error: { code: "UNKNOWN_RESIDENT" },
    });
    expect(lifeAgeAt(state, RESIDENT, instant(startOfDay(exactBirthDay) - 1))).toMatchObject({
      ok: false,
      error: { code: "TIME_ERROR", timeError: "BEFORE_BIRTH" },
    });
    expect(lifePositionOf(state, 99 as ResidentId)).toBeNull();
    expect(advanceLife(advanced, startOfDay(0))).toMatchObject({
      ok: false,
      error: { code: "PAST_INSTANT" },
    });
  });
});
