import { checkVillageLedger, hashState, ledgerReport } from "@ai-fantasy/engine";
import { describe, expect, it } from "vitest";

import { loadFoundation } from "./village-encounter-fixtures.ts";
import {
  assessHouseholdDebt,
  householdBalances,
  openHouseholds,
  runHouseholdDay,
  settleLateDebt,
  type HouseholdMonth,
} from "./village-month-households.ts";

const punctual = { late: false, reverse: false, consent: true };
const delayed = { ...punctual, late: true };
type Options = typeof punctual;

function open() {
  return openHouseholds(loadFoundation());
}

function through(state: HouseholdMonth, day: number, options: Options) {
  const days = Array.from(
    { length: day + 1 - state.days.length },
    (_, index) => state.days.length + index,
  );
  return days.reduce((current, next) => runHouseholdDay(current, next, options), state);
}

function assessed(options: Options) {
  return assessHouseholdDebt(through(open(), 14, options));
}

function finish(state: HouseholdMonth, options: Options) {
  const next = runHouseholdDay(state, 15, options);
  return through(settleLateDebt(next), 29, options);
}

describe("first month of two households (LAR-07, E1)", () => {
  it("given a loan financing rent when opening both homes then only the creditor has cash", () => {
    const state = open();
    expect(householdBalances(state)).toEqual([0, 16]);
    expect(state.ledger.receipts).toMatchObject([
      { operationId: 1000, kind: "LOAN", status: "APPLIED", instant: 0 },
      { operationId: 1001, kind: "TRANSFER", status: "APPLIED", instant: 1 },
    ]);
    expect(state.ledger.obligations).toMatchObject([
      { debtor: 0, creditor: 1, principal: 7, outstanding: 7 },
    ]);
    expect(state.cutoff).toBe(1_295_999);
    expect(ledgerReport(state.ledger).closes).toBe(true);
  });

  it("given a known shift when its wage competes with rest then only a resident with access can take it", () => {
    const day = assessed(punctual).days[14];
    expect(day?.time.work).toBe(14_400);
    expect(day?.journal).toMatchObject([
      {
        chosen: { activity: "WORK", net: 9, score: 15 },
        foregone: { activity: "REST", score: 14 },
      },
    ]);
    expect(day?.household.journal[0]?.refused).toMatchObject([{ reason: "ENTRY_DENIED" }]);
    expect(day?.household.time.work).toBe(0);
  });

  it("given a wage in the last second when collecting then work settles first and leaves two", () => {
    const state = assessed(punctual);
    expect(state.ledger.receipts.slice(-2)).toMatchObject([
      { operationId: 1002, status: "APPLIED", instant: 1_295_999 },
      { operationId: 1003, status: "APPLIED", instant: 1_295_999 },
    ]);
    expect(state.ledger.entries.slice(-2)).toMatchObject([
      { kind: "TRANSFER", amount: 9 },
      { kind: "PAYMENT", amount: 7 },
    ]);
    expect(householdBalances(state)).toEqual([2, 14]);
    expect(state.ledger.obligations[0]?.outstanding).toBe(0);
    expect(state.arrears).toEqual([]);
    expect(state.pending).toEqual([]);
  });

  it("given a midnight wage when closing day fifteen then a declined payment leaves an unpaid claim", () => {
    const state = assessed(delayed);
    expect(state.pending).toMatchObject([
      { at: 1_296_000, order: { amount: 9, operationId: 1002 } },
    ]);
    expect(state.days[14]?.money).toMatchObject({ accrued: 9, income: 0, closing: 0 });
    expect(state.ledger.receipts.at(-1)).toMatchObject({
      operationId: 1003,
      status: "REFUSED",
      instant: 1_295_999,
    });
    expect(state.arrears).toMatchObject([{ at: 1_295_999, amount: 7, operationId: 1003 }]);
    expect(state.ledger.obligations[0]?.outstanding).toBe(7);
    expect(assessHouseholdDebt(state)).toEqual(state);
  });

  it("given an overdue debt when midnight passes then salary and collection apply once and arrears survive", () => {
    const state = assessed(delayed);
    const paid = settleLateDebt(runHouseholdDay(state, 15, delayed));
    expect(paid.ledger.entries.slice(-2)).toMatchObject([
      { instant: 1_296_000, operationId: 1002, amount: 9 },
      { instant: 1_296_000, operationId: 1004, amount: 7 },
    ]);
    expect(paid.ledger.obligations[0]?.outstanding).toBe(0);
    expect(paid.arrears).toEqual(state.arrears);
    expect(paid.pending).toEqual([]);
    expect(paid.days[15]?.money).toMatchObject({ income: 9, accrued: 0 });
    expect(householdBalances(paid)).toEqual([2, 14]);
    expect(settleLateDebt(paid)).toEqual(paid);
  });

  it("given a friend who chose the square when both consent then the shared hour enters the agenda", () => {
    const state = runHouseholdDay(assessed(punctual), 15, punctual);
    expect(state.visits.meetings).toMatchObject([
      {
        eventId: 2025,
        place: 4,
        attention: [0, 1],
        from: 1_333_800,
        until: 1_337_400,
      },
    ]);
    expect(state.days[15]?.time.leisure).toBe(3600);
    expect(state.days[15]?.companion?.time.leisure).toBe(3600);
  });

  it("given a refusal when the friend is already present then no meeting is forced", () => {
    const state = runHouseholdDay(assessed(punctual), 15, { ...punctual, consent: false });
    expect(state.visits.meetings).toEqual([]);
    expect(state.days[15]?.journal[0]?.refused).toMatchObject([{ reason: "INVITATION_DECLINED" }]);
    expect(state.days[15]?.time.leisure).toBe(0);
    expect(state.days[15]?.companion?.time.leisure).toBe(3600);
  });

  it("given reversed opportunities when restoring day fifteen then every day and both ledgers replay", () => {
    const direct = finish(assessed(delayed), delayed);
    const reverse = { ...delayed, reverse: true };
    const split = assessed(reverse);
    const resumed = finish(JSON.parse(JSON.stringify(split)) as HouseholdMonth, reverse);
    expect(resumed.days).toHaveLength(30);
    expect(resumed).toStrictEqual(direct);
    expect(hashState(resumed)).toBe(hashState(direct));
    expect(checkVillageLedger(resumed.ledger).ok).toBe(true);
  });

  it("given a variation only in receipt time when reading the prior days then the prefix is identical", () => {
    const atStart = through(open(), 13, punctual);
    expect(through(open(), 13, delayed)).toStrictEqual(atStart);
  });

  it("given an omitted midnight wage when restoring then the prior decision rejects the change", () => {
    const state = assessed(delayed);
    expect(() => runHouseholdDay({ ...state, pending: [] }, 15, delayed)).toThrow(
      /INVALID_PENDING/,
    );
  });

  it("given a missing day when resuming then no later record is published", () => {
    expect(() => runHouseholdDay(open(), 2, punctual)).toThrow(/day/i);
  });
});

describe("first-month calendar integration", () => {
  it("given the thirty calendar event ids when reading the stays then no id is reused", () => {
    const state = finish(assessed(punctual), punctual);
    const calendar = new Set(Array.from({ length: 30 }, (_, index) => 6000 + index));
    expect(state.visits.stays.filter((row) => calendar.has(row.eventId))).toEqual([]);
  });
});
