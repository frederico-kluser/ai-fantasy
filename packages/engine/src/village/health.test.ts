import { describe, expect, it } from "vitest";

import { value } from "../../test/support/village.ts";
import { foundationWithPlace, residentId } from "../../test/support/village-foundation.ts";
import {
  CARE,
  INJURY,
  observedState,
  registry,
  waitUntil,
} from "../../test/support/village-health.ts";
import { accountId, resourceId } from "../../test/support/village-ledgers.ts";
import {
  DRINK,
  EAT,
  OPEN,
  REST,
  SHIFT,
  START,
  WASH,
  needsContext,
  needsState,
  through,
} from "../../test/support/village-needs.ts";
import {
  moveRequest,
  planMoveOk,
  planStays,
  stayRequest,
} from "../../test/support/village-visits.ts";
import { hashState } from "../session/hash.ts";
import { healthSignalFor, projectVillageHealth, startVillageHealthActivity } from "./health.ts";
import { balanceOf } from "./ledger.ts";
import { createVillageNeeds, nextNeedsWake } from "./needs.ts";

describe("functional limits over the needs clock", () => {
  it("given a new injury during a shift when advancing then the unpaid interval stops at the same second", () => {
    const book = registry([{ ...INJURY, from: START + 7 }]);
    const work = value(startVillageHealthActivity(needsState(), book, SHIFT));
    expect(nextNeedsWake(work)).toMatchObject({ at: START + 7, restriction: "HEALTH" });
    const end = through(work, 3600);
    expect(end.history).toMatchObject([
      { until: START + 7, completed: false, restriction: "HEALTH" },
    ]);
    expect(end.visits.stays).toMatchObject([{ eventId: 34, until: START + 7 }]);
    expect(end.ledger.receipts).toEqual([]);
    expect(hashState(through(work, 1, 6, 7))).toBe(hashState(end));
    expect(value(projectVillageHealth(end, book)).habits.workSeconds).toBe(7);
  });

  it("given a same-day appointment when the restriction expires then the worker can earn again", () => {
    const healthy = needsState();
    const book = registry([{ ...INJURY, until: START + 120 }]);
    const earlier = waitUntil(healthy, 119);
    expect(startVillageHealthActivity(earlier, book, SHIFT)).toMatchObject({
      ok: false,
      error: { code: "HEALTH_RESTRICTION" },
    });
    const ready = waitUntil(healthy, 120);
    expect(value(projectVillageHealth(ready, book)).active).toEqual([]);
    const shift = value(startVillageHealthActivity(ready, book, SHIFT));
    expect(balanceOf(through(shift, 3600).ledger, accountId(0), resourceId(0))).toBe(29);
  });

  it("given two overlapping episodes when the first resolves then the other still limits social activity", () => {
    const other = { ...INJURY, fact: 61, cause: "ILLNESS", until: START + 180 };
    const book = registry([{ ...INJURY, until: START + 60 }, other]);
    const day = waitUntil(needsState(), 60);
    const leisure = { activity: "LEISURE", place: 4, eventId: 64, until: START + 900 };
    expect(value(projectVillageHealth(day, book)).active).toMatchObject([{ fact: 61 }]);
    expect(startVillageHealthActivity(day, book, leisure)).toMatchObject({
      ok: false,
      error: { code: "HEALTH_RESTRICTION" },
    });
    expect(startVillageHealthActivity(waitUntil(day, 180), book, leisure).ok).toBe(true);
  });

  it("given urgent fatigue when sleep brings relief then habit time and restored ability agree", () => {
    const book = registry();
    const tired = needsState({ fatigue: 7500 });
    expect(value(projectVillageHealth(tired, book)).limits.canWork).toBe(false);
    const rest = value(startVillageHealthActivity(tired, book, { ...REST, until: START + 120 }));
    const awake = through(rest, 30, 120);
    expect(value(projectVillageHealth(awake, book))).toMatchObject({
      habits: { restSeconds: 120 },
      limits: { canWork: true },
    });
  });

  it("given three consumption events when reading habits then the inventory determines each count", () => {
    const book = registry();
    const drink = value(startVillageHealthActivity(needsState(), book, DRINK));
    const eat = value(startVillageHealthActivity(through(drink, 20), book, EAT));
    const wash = value(startVillageHealthActivity(through(eat, 60), book, WASH));
    expect(value(projectVillageHealth(through(wash, 90), book)).habits).toMatchObject({
      portions: 1,
      drinks: 1,
      washes: 1,
    });
  });
});

describe("observable signal and private causes", () => {
  it("given two hidden causes when another resident pays attention then they see the same signal", () => {
    const state = observedState();
    const injury = registry([INJURY]);
    const illness = registry([{ ...INJURY, cause: "ILLNESS" }]);
    const signal = value(healthSignalFor(state, injury, 1));
    expect(signal).toEqual({ resident: 0, at: START, signal: "REDUCED_ACTIVITY" });
    expect(value(healthSignalFor(state, illness, 1))).toEqual(signal);
    expect(value(projectVillageHealth(state, illness)).active).not.toEqual(
      value(projectVillageHealth(state, injury)).active,
    );
  });

  it("given a bystander and a recovered resident when reading symptoms then no signal leaks", () => {
    const state = observedState();
    const book = registry([{ ...INJURY, until: START + 60 }]);
    expect(value(healthSignalFor(state, book, 3))).toBeNull();
    expect(value(healthSignalFor(waitUntil(state, 60), book, 1))).toBeNull();
    expect(healthSignalFor(state, book, 999).ok).toBe(false);
  });
});

describe("care time and actual attendance", () => {
  it("given a fifty-minute booking when care is delivered then eighty required leaves thirty unmet", () => {
    const state = needsState();
    const book = registry([INJURY], [CARE]);
    expect(value(projectVillageHealth(state, book)).care).toEqual({
      required: 80,
      reserved: 50,
      received: 0,
      missing: 80,
    });
    const middle = waitUntil(state, 1259);
    expect(value(projectVillageHealth(middle, book)).care.received).toBe(20);
    const end = waitUntil(middle, 3000);
    expect(value(projectVillageHealth(end, book)).care).toEqual({
      required: 80,
      reserved: 50,
      received: 50,
      missing: 30,
    });
  });

  it("given a no-show and a helper denied entry when care is due then neither supplies any minutes", () => {
    const other = { ...CARE, fact: 93, helper: 4, helperStay: 94, dependentStay: 95 };
    const book = registry([INJURY], [other, { ...CARE, received: null }]);
    const report = value(projectVillageHealth(waitUntil(needsState(), 3000), book));
    expect(report.appointments).toMatchObject([
      { fact: 90, refusal: null, received: 0 },
      { fact: 93, refusal: "ENTRY_DENIED" },
    ]);
    expect(report.care).toEqual({ required: 80, reserved: 50, received: 0, missing: 80 });
  });

  it("given partial attendance when the helper becomes unavailable then credit ends at that second", () => {
    const episode = { ...INJURY, resident: 1, fact: 61, from: START + 1200 };
    const partial = { ...CARE, received: { from: START + 300, until: START + 2700 } };
    const book = registry([INJURY, episode], [partial]);
    const report = value(projectVillageHealth(waitUntil(needsState(), 3000), book));
    expect(report.care).toEqual({ required: 80, reserved: 50, received: 15, missing: 65 });
  });

  it("given an unavailable helper when booking then their own restriction takes precedence", () => {
    const episode = { ...INJURY, resident: 1, fact: 61 };
    const report = value(projectVillageHealth(needsState(), registry([INJURY, episode], [CARE])));
    expect(report.appointments).toMatchObject([{ refusal: "HELPER_UNAVAILABLE" }]);
    expect(report.care.reserved).toBe(0);
  });

  it("given scheduled work when offering care then the same seconds cannot be reserved again", () => {
    const state = needsState();
    const visits = planStays(state.foundation, [
      stayRequest(45, 1, 0, "WORK", [START, START + 60]),
    ]);
    const book = registry([INJURY], [CARE]);
    const report = value(projectVillageHealth({ ...state, visits }, book));
    expect(report.appointments).toMatchObject([{ refusal: "AGENDA_CONFLICT" }]);
    expect(report.care).toMatchObject({ reserved: 0, missing: 80 });
  });

  it("given a live shift when a later booking arrives then the helper is already occupied", () => {
    const later = {
      ...CARE,
      helper: 0,
      dependent: 1,
      bookedAt: START + 30,
      from: START + 60,
      received: null,
    };
    const book = registry([{ ...INJURY, resident: 1 }], [later]);
    const active = value(startVillageHealthActivity(needsState(), book, SHIFT));
    const atBooking = value(projectVillageHealth(through(active, 30), book));
    expect(atBooking.appointments).toMatchObject([{ refusal: "AGENDA_CONFLICT", reserved: 0 }]);
    expect(value(projectVillageHealth(through(active, 3600), book)).appointments).toEqual(
      atBooking.appointments,
    );
  });

  it.each([60, 120])(
    "given a known care appointment when an injury stops work at second %i then the reservation stays visible",
    (second) => {
      const state = needsState();
      const care = { ...CARE, from: START + 120, received: null };
      const book = registry([{ ...INJURY, from: START + second }], [care]);
      const before = value(projectVillageHealth(state, book));
      const active = value(startVillageHealthActivity(state, book, SHIFT));
      const stopped = through(active, second);
      expect(before.care.reserved).toBe(48);
      expect(value(projectVillageHealth(active, book)).appointments).toEqual(before.appointments);
      expect(value(projectVillageHealth(stopped, book)).appointments).toEqual(before.appointments);
      expect(stopped.history).toMatchObject([{ until: START + second, restriction: "HEALTH" }]);
    },
  );

  it("given an unseen future injury when a new booking arrives then it sees the same occupied shift", () => {
    const state = needsState();
    const later = { ...CARE, bookedAt: START + 30, from: START + 120, received: null };
    const plain = registry([], [later]);
    const privateBook = registry([{ ...INJURY, from: START + 60 }], [later]);
    const normal = value(startVillageHealthActivity(state, plain, SHIFT));
    const injured = value(startVillageHealthActivity(state, privateBook, SHIFT));
    const visible = value(projectVillageHealth(through(normal, 30), plain));
    expect(visible.appointments).toMatchObject([{ refusal: "AGENDA_CONFLICT", reserved: 0 }]);
    expect(value(projectVillageHealth(through(injured, 30), privateBook))).toEqual(visible);
  });

  it("given care starting at the alarm when sleep ends then both causes reach the history", () => {
    const context = needsContext();
    const visits = planStays(context.foundation, [
      stayRequest(55, 0, 0, "VISIT", [START + 2100, START + 2500]),
    ]);
    const state = value(createVillageNeeds({ ...context, visits }, OPEN));
    const care = { ...CARE, from: START + 1800, until: START + 2100, received: null };
    const book = registry([], [care]);
    const sleep = value(startVillageHealthActivity(state, book, { ...REST, lead: 300 }));
    expect(through(sleep, 3600).history).toMatchObject([
      { until: START + 1800, alarm: true, restriction: "CARE" },
    ]);
  });

  it("given logical transit when the helper is absent then an otherwise free block is refused", () => {
    const state = needsState();
    const arrival = planStays(state.foundation, [
      stayRequest(45, 1, 4, "VISIT", [START + 3600, START + 3900]),
    ]);
    const visits = planMoveOk(
      state.foundation,
      arrival,
      moveRequest(46, 1, [0, 4], 21_600, 10_800),
    );
    const report = value(projectVillageHealth({ ...state, visits }, registry([INJURY], [CARE])));
    expect(report.appointments).toMatchObject([{ refusal: "AGENDA_CONFLICT" }]);
  });

  it("given two dependents when their bookings overlap then the first reserves the helper once", () => {
    const other = { ...CARE, dependent: 3, fact: 89, helperStay: 88, dependentStay: 87 };
    const episodes = [INJURY, { ...INJURY, resident: 3, fact: 62 }];
    const state = needsState();
    const a = value(projectVillageHealth(state, registry(episodes, [CARE, other])));
    const b = value(projectVillageHealth(state, registry(episodes, [other, CARE])));
    expect(a.care).toMatchObject({ reserved: 0, missing: 80 });
    expect(a.appointments).toMatchObject([{ fact: 90, refusal: "AGENDA_CONFLICT" }]);
    expect(hashState(a)).toBe(hashState(b));
  });

  it("given a full care position when enough help is delivered then drinking still consumes stock", () => {
    const base = needsContext();
    const foundation = foundationWithPlace(base.foundation, 0, {
      offers: [{ kind: "SHELTER", knownBy: [residentId(0), residentId(2)] }],
    });
    const dependent = value(createVillageNeeds({ ...base, foundation }, { ...OPEN, resident: 2 }));
    const booking = {
      ...CARE,
      dependent: 2,
      until: START + 4800,
      received: { from: START, until: START + 4800 },
    };
    const book = registry([], [booking]);
    const drink = { ...DRINK, until: START + 4900 };
    expect(startVillageHealthActivity(dependent, registry(), drink)).toMatchObject({
      ok: false,
      error: { code: "CARE_REQUIRED" },
    });
    const supported = waitUntil(dependent, 4800);
    expect(value(projectVillageHealth(supported, book))).toMatchObject({
      care: { required: 80, received: 80, missing: 0 },
      limits: { canSelfCare: false, assisted: true },
    });
    const active = value(startVillageHealthActivity(supported, book, drink));
    expect(balanceOf(active.ledger, accountId(0), resourceId(2))).toBe(1);
  });

  it("given a care reservation when the helper starts a shift then the booking interrupts work", () => {
    const later = { ...CARE, helper: 0, dependent: 1, from: START + 120, received: null };
    const book = registry([{ ...INJURY, resident: 1 }], [later]);
    const active = value(startVillageHealthActivity(needsState(), book, SHIFT));
    expect(through(active, 3600).history).toMatchObject([
      { until: START + 120, restriction: "CARE" },
    ]);
    expect(startVillageHealthActivity(through(active, 120), book, SHIFT)).toMatchObject({
      ok: false,
      error: { code: "CARE_COMMITMENT" },
    });
  });
});

describe("closed functional records", () => {
  it.each([
    registry([{ ...INJURY, until: START }]),
    registry([{ ...INJURY, until: null }]),
    registry([{ ...INJURY, resident: 999 }]),
    registry([INJURY, INJURY]),
    registry([], [{ ...CARE, until: START + 1 }]),
    registry([], [{ ...CARE, helper: 0 }]),
    { ...registry(), formatVersion: 2 },
    { ...registry(), diagnosis: "external" },
  ])("given malformed case %# when opening then all state stays unchanged", (book) => {
    const state = needsState();
    const before = hashState(state);
    expect(projectVillageHealth(state, book).ok).toBe(false);
    expect(hashState(state)).toBe(before);
  });
});
