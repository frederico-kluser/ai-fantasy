import { describe, expect, it } from "vitest";

import { instant, value } from "../../test/support/village.ts";
import { factId, foundationWithPlace } from "../../test/support/village-foundation.ts";
import {
  accountId,
  paymentOrder,
  reserveOrder,
  resourceId,
  runLedgerOk,
  transferOrder,
} from "../../test/support/village-ledgers.ts";
import {
  INVITATION,
  LEISURE,
  MEAL,
  REST,
  WORK,
  claim,
  payday,
  paydayContext,
  queue,
  routineContext,
  routineDay,
  slot,
} from "../../test/support/village-routines.ts";
import {
  meetingRequest,
  moveRequest,
  planMeetingOk,
  planMoveOk,
  planStays,
  stayRequest,
} from "../../test/support/village-visits.ts";
import { hashState } from "../session/hash.ts";
import { balanceOf } from "./ledger.ts";
import { allocateVillageDay, runRoutineQueue } from "./routines.ts";

describe("personal time and money", () => {
  it("given a trip and three activities when the day closes then all seconds and money reconcile", () => {
    const ctx = routineContext();
    const stays = planStays(ctx.foundation, [stayRequest(15, 0, 3, "VISIT", [22_200, 24_000])]);
    const visits = planMoveOk(ctx.foundation, stays, moveRequest(16, 0, [0, 3], 21_600, 600));
    const day = value(allocateVillageDay({ ...ctx, visits }, routineDay(WORK, MEAL, LEISURE)));
    expect(day.time).toEqual({
      prior: 23_400,
      transit: 600,
      work: 7200,
      rest: 0,
      meal: 1800,
      leisure: 3600,
      free: 49_800,
    });
    expect(day.money).toEqual({ opening: 20, accrued: 9, income: 9, expenses: 3, closing: 26 });
    expect(balanceOf(day.ledger, accountId(1), resourceId(0))).toBe(124);
    expect(day.ledger.receipts).toMatchObject([
      { operationId: 10, instant: WORK.until },
      { operationId: 11, instant: MEAL.until },
    ]);
  });

  it("given two facts for one transit when closing time then the duplicate trip is rejected", () => {
    const ctx = routineContext();
    const stays = planStays(ctx.foundation, [stayRequest(15, 0, 3, "VISIT", [22_200, 24_000])]);
    const moves = [
      { ...moveRequest(16, 0, [0, 3], 21_600, 600), arriveAt: instant(22_200) },
      { ...moveRequest(17, 0, [0, 3], 21_600, 600), arriveAt: instant(22_200) },
    ];
    const result = allocateVillageDay({ ...ctx, visits: { ...stays, moves } }, routineDay());
    expect(result).toMatchObject({ ok: false, error: { code: "INVALID_CONTEXT" } });
  });

  it("given a day off when a friend is absent then only the solo visit is booked", () => {
    const day = value(allocateVillageDay(routineContext(), routineDay(INVITATION, LEISURE)));
    expect(day.visits.stays).toMatchObject([{ eventId: LEISURE.eventId }]);
    expect(day.visits.meetings).toEqual([]);
    expect(day.journal[0]?.refused).toEqual([{ eventId: 24, reason: "COMPANION_ABSENT" }]);
    expect(day.money.income).toBe(0);
  });

  it("given a friend present throughout when both agree then both commit their attention", () => {
    const ctx = routineContext();
    const visits = planStays(ctx.foundation, [stayRequest(15, 1, 4, "LEISURE", [37_800, 41_400])]);
    const day = value(allocateVillageDay({ ...ctx, visits }, routineDay(INVITATION)));
    expect(day.visits.meetings).toEqual([meetingRequest(25, 4, 37_800, 41_400, [0, 1])]);
    expect(day.time.leisure).toBe(3600);
  });

  it("given adjacent leisure stays when a friend accepts then continuous presence qualifies", () => {
    const ctx = routineContext();
    const visits = planStays(ctx.foundation, [
      stayRequest(15, 1, 4, "LEISURE", [37_800, 39_600]),
      stayRequest(16, 1, 4, "LEISURE", [39_600, 41_400]),
    ]);
    const day = value(allocateVillageDay({ ...ctx, visits }, routineDay(INVITATION)));
    expect(day.visits.meetings).toEqual([meetingRequest(25, 4, 37_800, 41_400, [0, 1])]);
  });

  it("given a friend already busy when invited then no partial stay or meeting remains", () => {
    const ctx = routineContext();
    const stays = planStays(ctx.foundation, [
      stayRequest(15, 1, 4, "LEISURE", [37_800, 41_400]),
      stayRequest(16, 4, 4, "LEISURE", [37_800, 41_400]),
    ]);
    const visits = planMeetingOk(
      ctx.foundation,
      stays,
      meetingRequest(17, 4, 38_000, 39_000, [1, 4]),
    );
    const day = value(allocateVillageDay({ ...ctx, visits }, routineDay(INVITATION)));
    expect(day.journal[0]?.refused).toEqual([{ eventId: 24, reason: "MEETING_CONFLICT" }]);
    expect(day.visits).toEqual(visits);
  });

  it("given overtime when fatigue grows then the diary records the foregone wage and duration", () => {
    const ctx = routineContext();
    const request = routineDay(WORK, REST);
    const fresh = value(allocateVillageDay(ctx, request));
    const tired = value(allocateVillageDay(ctx, { ...request, fatigue: 12 }));
    expect(fresh.journal[0]?.chosen).toMatchObject({ eventId: 20, score: 19 });
    expect(tired.journal[0]).toMatchObject({
      chosen: { eventId: 21, score: 17, seconds: 3600, net: 0 },
      foregone: { eventId: 20, score: 7, seconds: 7200, net: 9 },
    });
    expect(tired.money.income).toBe(0);
    expect(tired.time.rest).toBe(3600);
  });

  it("given a public square when access is denied then leisure is refused even if known", () => {
    const ctx = routineContext();
    const foundation = foundationWithPlace(ctx.foundation, 4, { allowed: [] });
    const day = value(allocateVillageDay({ ...ctx, foundation }, routineDay(LEISURE)));
    expect(day.journal[0]?.refused).toEqual([{ eventId: 23, reason: "ENTRY_DENIED" }]);
    expect(day.visits).toEqual(ctx.visits);
  });

  it("given an unknown opportunity when alternatives are ranked then the diary reveals nothing", () => {
    const ctx = routineContext();
    const foundation = foundationWithPlace(ctx.foundation, 4, { offers: [] });
    const hidden = value(allocateVillageDay({ ...ctx, foundation }, routineDay(LEISURE)));
    expect(hidden).toEqual(value(allocateVillageDay({ ...ctx, foundation }, routineDay())));
  });

  it("given an unaffordable meal when hungry then no money or time is spent", () => {
    const ctx = routineContext();
    const meal = { ...MEAL, payment: { ...MEAL.payment, amount: 21 } };
    const day = value(allocateVillageDay(ctx, { ...routineDay(meal), hunger: 200 }));
    expect(day.journal[0]?.refused).toEqual([{ eventId: 22, reason: "INSUFFICIENT_BALANCE" }]);
    expect(day.ledger).toEqual(ctx.ledger);
    expect(day.time.meal).toBe(0);
  });

  it("given a deferred wage when buying before receipt then future money cannot fund the meal", () => {
    const paidLater = { ...WORK, payment: { ...WORK.payment, at: 86_400 } };
    const expensive = { ...MEAL, payment: { ...MEAL.payment, amount: 23 } };
    const request = { ...routineDay(paidLater, expensive), hunger: 100 };
    const day = value(allocateVillageDay(routineContext(), request));
    expect(day.journal[1]?.refused).toEqual([{ eventId: 22, reason: "INSUFFICIENT_BALANCE" }]);
    expect(day.money).toMatchObject({ accrued: 9, income: 0, closing: 20 });
    expect(day.ledger.receipts).toEqual([]);
    expect(day.pending).toMatchObject([{ eventId: 20, at: 86_400 }]);
  });

  it("given a wage on the final second when collecting seven then payment leaves two", () => {
    const paid = value(allocateVillageDay(paydayContext(), payday(1_295_999)));
    const charged = runLedgerOk(paid.ledger, 1_295_999, [paymentOrder(11, 0, 7)]);
    expect(paid.pending).toEqual([]);
    expect(charged.issued).toMatchObject([{ status: "APPLIED" }]);
    expect(balanceOf(charged.ledger, accountId(0), resourceId(0))).toBe(2);
    expect(charged.ledger.obligations[0]?.outstanding).toBe(0);
  });

  it("given a wage one second late when crossing midnight then the failed charge survives once", () => {
    const ctx = paydayContext();
    const late = value(allocateVillageDay(ctx, payday(1_296_000)));
    expect(late.money).toMatchObject({ opening: 0, accrued: 9, income: 0, closing: 0 });
    const charged = runLedgerOk(late.ledger, 1_295_999, [paymentOrder(11, 0, 7)]);
    expect(charged.issued).toMatchObject([{ status: "REFUSED" }]);
    const atMidnight = { ...ctx, ...late, ledger: charged.ledger };
    const next = value(allocateVillageDay(atMidnight, { ...routineDay(), day: 15 }));
    expect(next.money).toMatchObject({ opening: 0, accrued: 0, income: 9, closing: 9 });
    expect(next.pending).toEqual([]);
    expect(next.ledger.receipts).toContainEqual(charged.issued[0]);
    const collected = runLedgerOk(next.ledger, 1_296_000, [paymentOrder(12, 0, 7)]);
    expect(balanceOf(collected.ledger, accountId(0), resourceId(0))).toBe(2);
    expect(collected.ledger.receipts).toContainEqual(charged.issued[0]);
    const repeated = allocateVillageDay(
      { ...atMidnight, ledger: collected.ledger },
      { ...routineDay(), day: 15 },
    );
    expect(repeated).toMatchObject({ ok: false, error: { code: "DUPLICATE_OPERATION" } });
  });

  it("given a pending wage without its shift when opening tomorrow then payment is refused", () => {
    const ctx = paydayContext();
    const late = value(allocateVillageDay(ctx, payday(1_296_000)));
    const missing = { ...ctx, journal: late.journal, pending: late.pending };
    expect(allocateVillageDay(missing, { ...routineDay(), day: 15 })).toMatchObject({
      ok: false,
      error: { code: "INVALID_PENDING" },
    });
  });

  it("given a settled shift when submitted as a new midnight claim then the original terms prevail", () => {
    const ctx = paydayContext();
    const paid = value(allocateVillageDay(ctx, payday(1_295_999)));
    const pending = [
      { eventId: factId(20), at: instant(1_296_000), order: transferOrder(30, 1, 0, 0, 9) },
    ];
    const claim = { ...ctx, ...paid, pending };
    expect(allocateVillageDay(claim, { ...routineDay(), day: 15 })).toMatchObject({
      ok: false,
      error: { code: "INVALID_PENDING" },
    });
  });

  it("given a valid midnight claim when its amount changes then the contract blocks settlement", () => {
    const ctx = paydayContext();
    const late = value(allocateVillageDay(ctx, payday(1_296_000)));
    const pending = [
      { eventId: factId(20), at: instant(1_296_000), order: transferOrder(10, 1, 0, 0, 90) },
    ];
    const altered = { ...ctx, ...late, pending };
    expect(allocateVillageDay(altered, { ...routineDay(), day: 15 })).toMatchObject({
      ok: false,
      error: { code: "INVALID_PENDING" },
    });
  });

  it("given a reserved balance when choosing a meal then only free funds count", () => {
    const ctx = routineContext();
    const { ledger } = runLedgerOk(ctx.ledger, 0, [reserveOrder(7, 0, 0, 18)]);
    const day = value(allocateVillageDay({ ...ctx, ledger }, routineDay(MEAL)));
    expect(day.journal[0]?.refused).toEqual([{ eventId: 22, reason: "INSUFFICIENT_FREE" }]);
    expect(day.ledger).toEqual(ledger);
  });

  it("given zero utility when leisure ties waiting then no stay or payment is booked", () => {
    const day = value(
      allocateVillageDay(routineContext(), routineDay({ ...LEISURE, preference: 0 })),
    );
    expect(day.journal[0]).toMatchObject({
      chosen: { activity: "WAIT", score: 0 },
      foregone: { activity: "LEISURE", score: 0 },
    });
    expect(day.time.free).toBe(64_800);
  });

  it("given an unpaid shift when submitted then the missing origin invalidates the request", () => {
    const result = allocateVillageDay(
      routineContext(),
      routineDay({ ...WORK, payment: undefined }),
    );
    expect(result).toMatchObject({ ok: false, error: { code: "INVALID_DAY" } });
  });

  it("given one shift with two operation ids when submitted then its duplicate fact blocks the day", () => {
    const other = { ...WORK, payment: { ...WORK.payment, operationId: 13 } };
    const result = allocateVillageDay(routineContext(), routineDay(WORK, other));
    expect(result).toMatchObject({ ok: false, error: { code: "DUPLICATE_EVENT" } });
  });

  it("given two overlapping shifts when a later shift begins then the first pays only once", () => {
    const another = {
      ...WORK,
      eventId: 26,
      from: 30_000,
      payment: { ...WORK.payment, operationId: 12 },
    };
    const ctx = routineContext();
    const before = hashState(ctx);
    const day = value(allocateVillageDay(ctx, routineDay(WORK, another)));
    expect(day.journal[1]?.refused).toEqual([{ eventId: 26, reason: "AGENDA_CONFLICT" }]);
    expect(day.money.income).toBe(9);
    expect(hashState(ctx)).toBe(before);
  });

  it("given a paid shift when its operation is replayed then no second salary is issued", () => {
    const ctx = routineContext();
    const day = value(allocateVillageDay(ctx, routineDay(WORK)));
    const result = allocateVillageDay(
      { ...ctx, ledger: day.ledger, visits: day.visits },
      routineDay(WORK),
    );
    expect(result).toMatchObject({ ok: false, error: { code: "DUPLICATE_OPERATION" } });
  });

  it("given an interval crossing midnight when submitted then an invalid day is rejected", () => {
    const result = allocateVillageDay(routineContext(), routineDay({ ...REST, until: 86_401 }));
    expect(result).toMatchObject({ ok: false, error: { code: "INVALID_DAY" } });
  });

  it("given another household's funds when requested then the wrong owner cannot spend", () => {
    const result = allocateVillageDay(routineContext(), { ...routineDay(MEAL), account: 1 });
    expect(result).toMatchObject({ ok: false, error: { code: "INVALID_ACCOUNT" } });
  });

  it("given the same offers when permuted then the whole history replays identically", () => {
    const ctx = routineContext();
    const day = value(allocateVillageDay(ctx, routineDay(WORK, MEAL, LEISURE, REST)));
    const replay = value(allocateVillageDay(ctx, routineDay(REST, LEISURE, MEAL, WORK)));
    expect(hashState(day)).toBe(hashState(replay));
  });

  it("given repeated leisure when the cooldown ends then the full preference returns", () => {
    const soon = { ...LEISURE, eventId: 26, from: 41_400, until: 42_000 };
    const later = { ...LEISURE, eventId: 27, from: 45_600, until: 46_200 };
    const day = value(allocateVillageDay(routineContext(), routineDay(LEISURE, soon, later)));
    expect(day.journal).toMatchObject([
      { chosen: { score: 11 } },
      { chosen: { score: 5 } },
      { chosen: { score: 11 } },
    ]);
  });
});

describe("one exclusive facility per queue", () => {
  it("given a reservation left unused when renewed with higher urgency then another claimant wins", () => {
    const first = slot(0, { ...claim(0, 0), used: false });
    const next = slot(1, { ...claim(0, 1), urgency: 200 }, claim(1, 2));
    const result = value(runRoutineQueue(queue(first, next)));
    expect(result.slots).toMatchObject([
      { holder: 0, used: false },
      { holder: 1, used: true, refused: [{ holder: 0, reason: "UNUSED_RENEWAL" }] },
    ]);
    expect(result.state.reservations).toMatchObject([{ holder: 1, start: 14_400, end: 28_800 }]);
  });

  it("given an occupied slot when a second slot overlaps then the queue fails atomically", () => {
    const second = { ...slot(1, claim(1, 1)), from: 14_399 };
    expect(runRoutineQueue(queue(slot(0, claim(0, 0)), second))).toMatchObject({
      ok: false,
      error: { code: "INVALID_QUEUE" },
    });
  });

  it("given equal claims when reversed then the same addressed draw settles the tie", () => {
    const first = value(runRoutineQueue(queue(slot(0, claim(0, 0), claim(1, 1)))));
    const reverse = value(runRoutineQueue(queue(slot(0, claim(1, 1), claim(0, 0)))));
    expect(first.slots[0]?.draws).toHaveLength(1);
    expect(first).toEqual(reverse);
  });

  it("given missing permission, knowledge or consent when bidding then the slot remains free", () => {
    const excluded = slot(
      0,
      { ...claim(0, 0), known: false },
      { ...claim(1, 1), consented: false },
      { ...claim(2, 2), allowed: false },
    );
    const result = value(runRoutineQueue(queue(excluded)));
    expect(result.slots).toMatchObject([{ holder: null, used: false, draws: [] }]);
    expect(result.state.reservations).toEqual([]);
  });
});
