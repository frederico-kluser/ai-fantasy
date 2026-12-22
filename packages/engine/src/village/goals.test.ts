import { describe, expect, it } from "vitest";
import { instant, value } from "../../test/support/village.ts";
import {
  agenda,
  BASE,
  CARE,
  HOUR,
  LESSON,
  PAUSE,
  RESERVE,
  START,
  STUDY,
  VOCATION,
  valueOfFirst,
} from "../../test/support/village-goals.ts";
import { hashState } from "../session/hash.ts";
import { villageGoalsAt } from "./goals.ts";

function read(ctx: ReturnType<typeof agenda>, request: unknown = BASE, offset = 0) {
  return value(villageGoalsAt(ctx, request, instant(START + offset)));
}

describe("private competing goals (MEN-02)", () => {
  it("given the same hour for studying and buying a home when ranking then even waiting retains its weight and cost", () => {
    const ctx = agenda();
    const before = hashState(ctx);
    const result = read(ctx);
    expect(result.options).toMatchObject([
      {
        source: "TASK",
        id: 40,
        seconds: 3600,
        money: 3,
        priority: 5000,
        delay: 0,
        score: 5000,
        weight: 5301,
        reason: null,
      },
      {
        source: "MATERIAL",
        id: 11,
        priority: 9198,
        delay: 300,
        score: 8898,
        weight: 9199,
        reason: null,
      },
      { source: "WAIT", seconds: 0, delay: 300, score: -300, weight: 1, reason: null },
    ]);
    expect(result.totalWeight).toBe(14501);
    expect(hashState(ctx)).toBe(before);
  });

  it("given a weak but possible obligation when comparing all options then none are pruned or reordered by insertion", () => {
    const weak = { ...STUDY, id: 3, cause: 19, importance: 0, delayPerHour: 0 };
    const second = { ...LESSON, id: 41, goals: [3] };
    const ctx = agenda();
    const first = read(ctx, { ...BASE, projects: [weak, STUDY], offers: [second, LESSON] });
    const next = read(ctx, { ...BASE, projects: [STUDY, weak], offers: [LESSON, second] });
    expect(first).toStrictEqual(next);
    expect(first.options[1]).toMatchObject({ id: 41, score: -300, weight: 1, reason: null });
    expect(first.totalWeight).toBe(14502);
  });

  it("given an accepted afternoon visit when thirst becomes urgent then the visit is preserved with its actual refusal", () => {
    const normal = agenda([0], { leisure: true });
    const urgent = agenda([0], { leisure: true, urgent: true });
    const before = hashState(urgent);
    const open = read(normal);
    const stopped = read(urgent);
    expect(open.options.find((option) => option.id === 24)).toMatchObject({
      source: "LEISURE",
      reason: null,
      priority: 5000,
    });
    expect(stopped.options.find((option) => option.id === 24)).toMatchObject({
      reason: "URGENT",
      weight: 0,
    });
    expect(stopped.options.find((option) => option.id === 20)).toMatchObject({
      reason: "BUDGET_LIMIT",
      weight: 0,
    });
    expect(stopped.options.find((option) => option.source === "NEED")).toMatchObject({
      need: "thirst",
      priority: 18000,
      reason: null,
    });
    expect(stopped.options.at(-1)).toMatchObject({ source: "WAIT", weight: 1 });
    expect(hashState(urgent)).toBe(before);
    expect(stopped.reservations).toEqual([]);
  });

  it("given a declined invitation when reviewing leisure then no hidden score is inferred for the unavailable visit", () => {
    const result = read(agenda([0], { leisure: true, absent: true }));
    expect(result.options.find((row) => row.id === 24)).toMatchObject({
      source: "LEISURE",
      reason: "INVITATION_DECLINED",
      weight: 0,
      score: null,
    });
  });

  it("given a spouse's death when only someone else learns then the vocation stays paused until the personal notice", () => {
    const cuts = [0, HOUR - 1, HOUR];
    const received = agenda(cuts, { privateNotice: 0 });
    const hidden = agenda(cuts, { privateNotice: 1 });
    const request = {
      ...BASE,
      projects: [VOCATION, CARE],
      changes: [PAUSE],
      offers: [{ ...LESSON, at: START + HOUR }],
    };
    const before = read(received, request, HOUR - 1);
    const known = read(received, request, HOUR);
    expect(before).toStrictEqual(read(hidden, request, HOUR - 1));
    expect(read(hidden, request, HOUR)).toStrictEqual(read(agenda(cuts), request, HOUR));
    expect(before.projects[0]?.status).toBe("SUSPENDED");
    expect(known.projects).toMatchObject([
      { id: 1, at: START, motive: "VOCATION", cause: 17, status: "ACTIVE", postponed: 300 },
      { id: 2, status: "COMPLETED", end: { at: START + HOUR, reason: "BEREAVEMENT" } },
    ]);
    expect(known.history).toContainEqual(
      expect.objectContaining({ id: 1, at: START + HOUR, reason: "RESUME" }),
    );
  });

  it("given one obligation serving two projects when reserved then one hour buys both benefits and the cost of waiting is explicit", () => {
    const ctx = agenda([0, HOUR]);
    const request = {
      ...BASE,
      projects: [STUDY, CARE],
      offers: [{ ...LESSON, goals: [2, 1] }],
      reservations: [RESERVE],
    };
    const start = read(ctx, request);
    const end = read(ctx, request, HOUR);
    expect(start.options[0]).toMatchObject({ priority: 10500, delay: 0, seconds: HOUR, money: 3 });
    expect(start.options.at(-1)?.delay).toBe(400);
    expect(end.reservedSeconds).toBe(HOUR);
    expect(end.reservations).toMatchObject([
      { source: "TASK", id: 40, from: START, until: START + HOUR, goals: [1, 2] },
    ]);
    expect(end.postponed).toBe(0);
    expect(end.projects).toMatchObject([
      { id: 1, end: null },
      { id: 2, end: null },
    ]);
  });

  it("given a completed reservation when the same obligation reappears then even a later attempt is refused", () => {
    const ctx = agenda([0, HOUR]);
    const at = START + HOUR;
    const replay = { ...BASE, offers: [LESSON, { ...LESSON, at }], reservations: [RESERVE] };
    const result = read(ctx, replay, HOUR);
    expect(result.options[0]).toMatchObject({ reason: "ALREADY_RESERVED", weight: 0 });
    expect(
      villageGoalsAt(ctx, { ...replay, reservations: [{ ...RESERVE, at }, RESERVE] }, instant(at)),
    ).toMatchObject({ ok: false, error: { code: "INVALID_RESERVATION" } });
  });

  it("given another obligation inside the hour when requests are reversed then the same overlap fails and the endpoint is free", () => {
    const at = START + 100;
    const first = { ...LESSON, id: 41, at };
    const other = { ...RESERVE, id: 41, at };
    const ctx = agenda([0, 100]);
    const a = { ...BASE, offers: [first, LESSON], reservations: [other, RESERVE] };
    const b = { ...a, offers: [LESSON, first], reservations: [RESERVE, other] };
    expect(villageGoalsAt(ctx, a, instant(at))).toMatchObject({
      ok: false,
      error: { code: "INVALID_RESERVATION" },
    });
    expect(villageGoalsAt(ctx, b, instant(at))).toEqual(villageGoalsAt(ctx, a, instant(at)));
    const next = START + HOUR;
    const accepted = {
      ...BASE,
      offers: [{ ...first, at: next }, LESSON],
      reservations: [{ ...other, at: next }, RESERVE],
    };
    expect(read(agenda([HOUR, 0]), accepted, HOUR).reservedSeconds).toBe(2 * HOUR);
  });

  it("given an earlier booking when the next frame reveals conflicting personal use then replay rejects the collision", () => {
    const first = agenda();
    const later = valueOfFirst(agenda([HOUR], { occupied: true }));
    const request = { ...BASE, reservations: [RESERVE] };
    const reopened = { ...first, frames: [later, valueOfFirst(first)] };
    expect(villageGoalsAt(reopened, request, instant(START + HOUR))).toMatchObject({
      ok: false,
      error: { code: "INVALID_RESERVATION" },
    });
    expect(read(reopened, request)).toStrictEqual(read(first, request));
  });

  it("given the same hour for two uses when booking leisure then the shared agenda also prevents material and private commitments", () => {
    const ctx = agenda([0, 100], { leisure: true });
    const first = { ...RESERVE, id: 24, source: "LEISURE" };
    const request = {
      ...BASE,
      reservations: [first],
      offers: [LESSON, { ...LESSON, at: START + 100 }],
    };
    const cut = read(ctx, request, 100);
    expect(cut.reservedSeconds).toBe(HOUR);
    expect(cut.options.find((row) => row.source === "TASK")?.reason).toBe("BUSY");
    expect(cut.options.find((row) => row.source === "MATERIAL")?.reason).toBe("BUSY");
    expect(cut.options.find((row) => row.id === 24)?.reason).toBe("ALREADY_RESERVED");
  });

  it("given a study slot still running when a new review arrives then the served project remains active", () => {
    const ctx = agenda([0, 1200]);
    const request = { ...BASE, reservations: [RESERVE] };
    const cut = read(ctx, request, 1200);
    expect(cut.projects[0]).toMatchObject({ status: "ACTIVE", postponed: 0 });
    expect(cut.nextReview).toBe(START + HOUR);
  });

  it("given eight of twenty units committed when an adjacent opportunity asks for fifteen then only twelve remain in this day's plan", () => {
    const ctx = agenda([0, HOUR]);
    const request = { ...BASE, offers: [{ ...LESSON, money: 8 }], reservations: [RESERVE] };
    const cut = read(ctx, request, HOUR);
    expect(cut.reservations).toMatchObject([{ id: 40, money: 8 }]);
    expect(cut.options.find((row) => row.source === "MATERIAL")).toMatchObject({
      reason: "FUNDS",
      weight: 0,
    });
    expect(cut.options.at(-1)?.weight).toBe(1);
  });

  it("given activity and scheduled stays when the project is still pending then the next opportunity restores it", () => {
    const ctx = agenda([0, HOUR], { work: true });
    const request = { ...BASE, offers: [LESSON, { ...LESSON, at: START + HOUR }] };
    expect(read(ctx, request).options[0]?.reason).toBe("BUSY");
    const next = read(ctx, request, HOUR);
    expect(next.projects[0]).toMatchObject({ status: "ACTIVE", at: START, postponed: 300 });
    expect(next.options[0]?.reason).toBeNull();
    expect(read(agenda([0], { occupied: true })).options[0]?.reason).toBe("BUSY");
  });

  it("given a brief visit blocking the full hour when the stay ends then that endpoint is the next review", () => {
    const ctx = agenda([0, 700], { occupied: true });
    const request = { ...BASE, offers: [LESSON, { ...LESSON, at: START + 700 }] };
    expect(read(ctx, request).nextReview).toBe(START + 700);
    expect(read(ctx, request, 700).options[0]?.reason).toBeNull();
  });

  it("given service finishing exactly at the deadline when the resident confirms completion then completion wins the tie", () => {
    const ctx = agenda([0, HOUR]);
    const request = {
      ...BASE,
      projects: [{ ...STUDY, deadline: START + HOUR }],
      reservations: [RESERVE],
      changes: [{ id: 1, at: START + HOUR, cause: 19, kind: "COMPLETE" }],
    };
    expect(villageGoalsAt(ctx, request, instant(START + HOUR))).toMatchObject({
      ok: true,
      value: { projects: [{ status: "COMPLETED", end: { reason: "COMPLETE", cause: 19 } }] },
    });
  });

  it("given an entire hour in transit when the destination stay begins at its end then the trip alone occupies the window", () => {
    expect(read(agenda([0], { transit: true })).options[0]?.reason).toBe("BUSY");
  });

  it("given a real private reflection when the minute is active then the task waits and the cause helps only once after completion", () => {
    const ctx = agenda([0, 60, 720], { reflect: true });
    const request = {
      ...BASE,
      offers: [LESSON, { ...LESSON, at: START + 60 }, { ...LESSON, at: START + 720 }],
    };
    const first = read(ctx, request);
    expect(first.options[0]).toMatchObject({ reason: "REFLECTION", weight: 0, priority: 5000 });
    expect(first.nextReview).toBe(START + 60);
    expect(read(ctx, request, 60).options[0]).toMatchObject({ reason: null, priority: 5500 });
    expect(read(ctx, request, 720).options[0]?.priority).toBe(5500);
    expect(villageGoalsAt(ctx, { ...request, reservations: [RESERVE] }, instant(START)).ok).toBe(
      false,
    );
  });

  it("given unavailable study when time passes then the opportunity cost carries fractional hours and the exact deadline closes it", () => {
    const goal = { ...STUDY, deadline: START + HOUR, delayPerHour: 301 };
    const request = { ...BASE, projects: [goal], offers: [] };
    const ctx = agenda([0, 1200, 2 * HOUR]);
    const initial = read(ctx, request);
    expect(initial.projects[0]).toMatchObject({
      status: "DEFERRED",
      reason: "NO_OPPORTUNITY",
      nextReview: START + HOUR,
      priority: 6000,
    });
    expect(initial.options[0]).toMatchObject({ source: "MATERIAL", reason: null });
    expect(read(ctx, request, 1200).projects[0]).toMatchObject({ postponed: 100, remainder: 1200 });
    const end = read(ctx, request, 2 * HOUR);
    expect(end.projects[0]).toMatchObject({
      status: "EXPIRED",
      postponed: 301,
      end: { at: START + HOUR, reason: "DEADLINE" },
    });
    expect(end.postponed).toBe(read(agenda([0, 2 * HOUR]), request, 2 * HOUR).postponed);
  });

  it("given poor access when the offer exceeds the available cash then waiting is still possible", () => {
    const request = { ...BASE, offers: [{ ...LESSON, money: 21 }] };
    const result = read(agenda([0], { noMaterial: true }), request);
    expect(result.options).toMatchObject([
      { source: "TASK", reason: "FUNDS", weight: 0 },
      { source: "WAIT", reason: null, weight: 1 },
    ]);
  });

  it("given explicit changes when one goal replaces another then replay keeps each terminal reason", () => {
    const ctx = agenda([0, HOUR, 2 * HOUR]);
    const second = { ...VOCATION, id: 3, at: START + HOUR, cause: 21 };
    const replace = { at: START + HOUR, kind: "REPLACE", id: 1, cause: 22, successor: 3 };
    const abandon = { at: START + 2 * HOUR, kind: "ABANDON", id: 3, cause: 23 };
    const request = { ...BASE, projects: [second, STUDY], changes: [abandon, replace] };
    const direct = read(ctx, request, 2 * HOUR);
    expect(direct.projects).toMatchObject([
      { id: 1, status: "REPLACED", end: { reason: "REPLACE", cause: 22 } },
      { id: 3, status: "ABANDONED", end: { reason: "ABANDON", cause: 23 } },
    ]);
    expect(read(ctx, JSON.parse(JSON.stringify(request)), 2 * HOUR)).toStrictEqual(direct);
  });

  it("given a satisfied project when reopening then a later abandonment or missing service cannot be substituted", () => {
    const ctx = agenda([0, HOUR, 2 * HOUR]);
    const done = { id: 1, kind: "COMPLETE", at: START + HOUR, cause: 19 };
    const request = { ...BASE, reservations: [RESERVE], changes: [done] };
    expect(read(ctx, request, HOUR).projects[0]?.status).toBe("COMPLETED");
    expect(villageGoalsAt(ctx, { ...request, reservations: [] }, instant(START + HOUR)).ok).toBe(
      false,
    );
    const late = { id: 1, kind: "ABANDON", at: START + 2 * HOUR, cause: 25 };
    expect(
      villageGoalsAt(ctx, { ...request, changes: [done, late] }, instant(START + 2 * HOUR)).ok,
    ).toBe(false);
  });

  it("given one manual pause when an opportunity opens then resumption preserves its original cause and deadline", () => {
    const ctx = agenda([0, HOUR]);
    const resume = { kind: "RESUME", id: 1, cause: 24, at: START + HOUR };
    const request = {
      ...BASE,
      changes: [resume, { ...PAUSE, blockedBy: null }],
      offers: [LESSON, { ...LESSON, at: START + HOUR }],
    };
    expect(read(ctx, request).options[0]?.reason).toBe("SUSPENDED");
    expect(read(ctx, request, HOUR).projects[0]).toMatchObject({
      status: "ACTIVE",
      cause: 17,
      deadline: STUDY.deadline,
    });
  });

  it("given a circular deferral or duplicate cause when reopening then neither is a valid diary", () => {
    const ctx = agenda();
    const cycle = {
      ...BASE,
      projects: [STUDY, CARE],
      changes: [PAUSE, { ...PAUSE, id: 2, blockedBy: 1, cause: 24 }],
    };
    const duplicate = { ...BASE, changes: [{ ...PAUSE, blockedBy: null, cause: 17 }] };
    expect(villageGoalsAt(ctx, cycle, instant(START)).ok).toBe(false);
    expect(villageGoalsAt(ctx, duplicate, instant(START)).ok).toBe(false);
  });

  it("given an inconsistent context when reading one person's cut then no other calendar or future projection is accepted", () => {
    const ctx = agenda();
    const sample = valueOfFirst(ctx);
    const other = { ...sample.material, resident: 1 as typeof sample.material.resident };
    const future = { ...sample.reflections, at: START + 1 };
    expect(
      villageGoalsAt({ ...ctx, frames: [{ ...sample, material: other }] }, BASE, instant(START)).ok,
    ).toBe(false);
    expect(
      villageGoalsAt({ ...ctx, frames: [{ ...sample, reflections: future }] }, BASE, instant(START))
        .ok,
    ).toBe(false);
    expect(villageGoalsAt(ctx, { ...BASE, projects: [STUDY, STUDY] }, instant(START)).ok).toBe(
      false,
    );
    expect(
      villageGoalsAt(ctx, { ...BASE, offers: [{ ...LESSON, goals: [1, 1] }] }, instant(START)).ok,
    ).toBe(false);
    expect(
      villageGoalsAt(ctx, { ...BASE, reservations: [RESERVE, RESERVE] }, instant(START)).ok,
    ).toBe(false);
    expect(villageGoalsAt(ctx, { ...BASE, formatVersion: 2 }, instant(START)).ok).toBe(false);
    expect(villageGoalsAt(ctx, { ...BASE, otherPlans: [] }, instant(START)).ok).toBe(false);
  });
});
