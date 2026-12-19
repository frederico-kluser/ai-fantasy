import { describe, expect, it } from "vitest";

import { parseCalendarSet, parseIdentityRegistry } from "./schema.ts";
import {
  addHousehold,
  addResident,
  identityRegistry,
  REFERENCE_MONTHS,
} from "../../test/support/village.ts";

const validVersion = {
  id: 1,
  validFrom: 0,
  anchor: { year: 1, month: 1, day: 1 },
  months: REFERENCE_MONTHS,
  suppressedBirthday: "NEXT_VALID_DAY",
};

const validCalendar = {
  epoch: { date: { year: 1, month: 1, day: 1 }, calendarVersion: 1 },
  versions: [validVersion],
};

describe("village time and identity schemas (TEM-01)", () => {
  it("given a valid calendar document when parsing then it is accepted", () => {
    expect(parseCalendarSet(validCalendar).ok).toBe(true);
  });

  it.each([
    [
      "the first version not starting at the epoch",
      { ...validCalendar, versions: [{ ...validVersion, validFrom: 1 }] },
    ],
    [
      "an anchor that differs from the epoch",
      { ...validCalendar, versions: [{ ...validVersion, anchor: { year: 1, month: 1, day: 2 } }] },
    ],
    ["an empty month list", { ...validCalendar, versions: [{ ...validVersion, months: [] }] }],
    [
      "an unaligned reform",
      {
        ...validCalendar,
        versions: [
          validVersion,
          {
            ...validVersion,
            id: 2,
            validFrom: 100,
            anchor: { year: 1, month: 4, day: 1 },
          },
        ],
      },
    ],
    [
      "a reform that repeats dates",
      {
        ...validCalendar,
        versions: [
          validVersion,
          {
            ...validVersion,
            id: 2,
            validFrom: 365 * 86_400,
            anchor: { year: 1, month: 12, day: 31 },
          },
        ],
      },
    ],
    [
      "two versions with the same id",
      {
        ...validCalendar,
        versions: [
          validVersion,
          {
            ...validVersion,
            validFrom: 365 * 86_400,
            anchor: { year: 2, month: 1, day: 1 },
          },
        ],
      },
    ],
    [
      "an unknown suppressed-birthday rule",
      { ...validCalendar, versions: [{ ...validVersion, suppressedBirthday: "SKIP" }] },
    ],
  ])("given a calendar with %s when parsing then it is INVALID_CALENDAR", (_label, raw) => {
    expect(parseCalendarSet(raw)).toEqual({ ok: false, error: "INVALID_CALENDAR" });
  });

  it("given a registry with identities when parsing its saved document then it reads back equal", () => {
    const base = identityRegistry();
    const family = addHousehold(base);
    const resident = addResident(family.registry, { household: family.id, ordinal: 1 });
    const saved: unknown = JSON.parse(JSON.stringify(resident.registry));

    expect(parseIdentityRegistry(saved)).toEqual({ ok: true, value: resident.registry });
  });

  it("given a registry whose next counter disagrees with its residents when parsing then it is refused", () => {
    const base = identityRegistry();
    const family = addHousehold(base);
    const resident = addResident(family.registry, { household: family.id, ordinal: 1 });
    const raw = { ...resident.registry, nextResident: 2 };

    expect(parseIdentityRegistry(raw)).toEqual({
      ok: false,
      error: "INVALID_IDENTITY_REGISTRY",
    });
  });

  it("given a registry with a creation event never allocated when parsing then it is refused", () => {
    const base = identityRegistry();
    const family = addHousehold(base);
    const resident = addResident(family.registry, { household: family.id, ordinal: 1 });
    const raw = {
      ...resident.registry,
      residents: [{ ...resident.registry.residents[0], createdBy: 99 }],
    };

    expect(parseIdentityRegistry(raw)).toEqual({
      ok: false,
      error: "INVALID_IDENTITY_REGISTRY",
    });
  });

  it("given two residents with the same family ordinal when parsing then it is refused", () => {
    const base = identityRegistry();
    const family = addHousehold(base);
    const first = addResident(family.registry, { household: family.id, ordinal: 1 });
    const second = addResident(first.registry, { household: family.id, ordinal: 2 });
    const raw = {
      ...second.registry,
      residents: [
        second.registry.residents[0],
        { ...second.registry.residents[1], childOrdinal: 1 },
      ],
    };

    expect(parseIdentityRegistry(raw)).toEqual({
      ok: false,
      error: "INVALID_IDENTITY_REGISTRY",
    });
  });
});
