import { describe, expect, it } from "vitest";

import { instant } from "../../test/support/village.ts";
import {
  YEAR_SECONDS,
  NO_DECISIONS,
  advanceError,
  advanceOk,
  advanceState,
  counter,
  counterId,
  counterRateRule,
  cutScenario,
  dayScenario,
  eventRule,
  runPartitioned,
  scheduledAgenda,
  simultaneousFailingRule,
  simultaneousInitial,
  simultaneousValidRule,
  threshold,
} from "../../test/support/village-advance.ts";
import {
  balance,
  balanceOf,
  contract,
  receiptOf,
  transactionState,
} from "../../test/support/village-transactions.ts";
import { setOperatorPause } from "./advance.ts";

describe("village advance (TEM-05)", () => {
  it("given a day with events and a passive counter when advancing in four quarters then state, history and next wake equal one advance", () => {
    const day = dayScenario();

    expect(day.single.outcome).toEqual({ kind: "REACHED", instant: instant(86_400) });
    expect(day.quarters.outcome).toEqual(day.single.outcome);
    expect(day.quarters.state).toEqual(day.single.state);
    expect(day.quarters.history).toEqual(day.single.history);
    expect(day.quarters.nextWake).toEqual(day.single.nextWake);
    expect(day.single.history.map((record) => record.instant)).toEqual([
      instant(21_600),
      instant(43_200),
      instant(86_399),
      instant(86_400),
    ]);
    expect(day.single.state.agenda.entries.map((entry) => entry.eventId)).toEqual([14]);
  });

  it("given an empty year when advancing then the outcome is idle and the counter keeps the division remainder", () => {
    const initial = advanceState({
      counters: [counter({ id: 1, level: 0, remainder: 0, scale: 7, rate: 3, max: 100_000_000 })],
    });

    const result = advanceOk(initial, YEAR_SECONDS, NO_DECISIONS);

    expect(result.outcome).toEqual({ kind: "IDLE", instant: instant(YEAR_SECONDS) });
    expect(result.state.instant).toBe(instant(YEAR_SECONDS));
    expect(result.state.transaction.instant).toBe(instant(YEAR_SECONDS));
    expect(result.state.counters[0]).toMatchObject({ level: 13_515_428, remainder: 4 });
    expect(result.history).toEqual([]);
    expect(result.nextWake).toBeNull();
  });

  it("given simultaneous events interrupted by a failing decision when advancing then nothing is published and the events stay pending", () => {
    const initial = simultaneousInitial();

    const failed = advanceError(initial, 100, simultaneousFailingRule());

    expect(failed.code).toBe("TRANSACTION_ERROR");
    expect(failed.instant).toBe(instant(100));
    expect(failed.transaction?.code).toBe("NEGATIVE_BALANCE");
    expect(initial.agenda.entries).toHaveLength(3);
    expect(initial.transaction.effects).toEqual([]);
    expect(balanceOf(initial.transaction, 1)).toBe(5);
    expect(balanceOf(initial.transaction, 2)).toBe(0);
  });

  it("given the same simultaneous events with a valid shock when advancing then every event is consumed once and the balances settle", () => {
    const initial = simultaneousInitial();

    const result = advanceOk(initial, 100, simultaneousValidRule());

    expect(result.outcome).toEqual({ kind: "REACHED", instant: instant(100) });
    expect(result.state.agenda.entries).toEqual([]);
    expect(result.history).toHaveLength(1);
    expect(result.history[0]?.processed).toHaveLength(3);
    expect(result.history[0]?.crossings).toEqual([]);
    expect(balanceOf(result.state.transaction, 1)).toBe(3);
    expect(balanceOf(result.state.transaction, 2)).toBe(3);
    expect(result.state.transaction.receipts).toHaveLength(3);
    expect(result.state.transaction.effects).toHaveLength(4);
  });

  it.each([7, 43_200, 86_399, 86_400])(
    "given a cut at %i seconds with a charge at the limit and a future transfer when advancing then the charge runs and the transfer stays pending",
    (cut) => {
      const scenario = cutScenario(cut);

      expect(scenario.atLimit.outcome).toEqual({ kind: "REACHED", instant: instant(cut) });
      expect(scenario.atLimit.state.instant).toBe(instant(cut));
      expect(receiptOf(scenario.atLimit.state.transaction, 1)).toMatchObject({ status: "APPLIED" });
      expect(receiptOf(scenario.atLimit.state.transaction, 2)).toBeUndefined();
      expect(scenario.atLimit.state.agenda.entries).toHaveLength(1);
      expect(scenario.atLimit.state.agenda.entries[0]?.eventId).toBe(2);
      expect(scenario.atLimit.state.agenda.entries[0]?.instant).toBe(instant(cut + 1));
      expect(scenario.atLimit.history.map((record) => record.instant)).toEqual([instant(cut)]);
      expect(scenario.atLimit.history[0]?.processed.map((entry) => entry.eventId)).toEqual([1]);
      expect(balanceOf(scenario.atLimit.state.transaction, 1)).toBe(13);
      expect(balanceOf(scenario.atLimit.state.transaction, 2)).toBe(7);

      expect(scenario.afterTransfer.outcome).toEqual({
        kind: "REACHED",
        instant: instant(cut + 1),
      });
      expect(scenario.afterTransfer.state.agenda.entries).toEqual([]);
      expect(receiptOf(scenario.afterTransfer.state.transaction, 2)).toMatchObject({
        status: "APPLIED",
      });
      expect(balanceOf(scenario.afterTransfer.state.transaction, 1)).toBe(8);
      expect(balanceOf(scenario.afterTransfer.state.transaction, 2)).toBe(12);
    },
  );

  it("given an operator pause between closed instants when advancing then it is reported separately and nothing moves until resume", () => {
    const initial = advanceState({
      transaction: transactionState({ instant: 0, balances: [balance(1, 20), balance(2, 0)] }),
      agenda: scheduledAgenda([{ eventId: 1, at: 100, phase: "APPLY_SHOCKS" }]),
    });
    const rule = eventRule([{ eventId: 1, decision: { contracts: [contract(1, 1, 2, 5)] } }]);
    const paused = setOperatorPause(initial, true);

    const stopped = advanceOk(paused, 100, rule);

    expect(stopped.outcome).toEqual({ kind: "PAUSED", instant: instant(0) });
    expect(stopped.state).toEqual(paused);
    expect(stopped.history).toEqual([]);
    expect(receiptOf(stopped.state.transaction, 1)).toBeUndefined();

    const resumed = setOperatorPause(stopped.state, false);
    const continued = advanceOk(resumed, 100, rule);
    const direct = advanceOk(initial, 100, rule);

    expect(continued.state).toEqual(direct.state);
    expect(continued.history).toEqual(direct.history);
    expect(continued.outcome).toEqual(direct.outcome);
  });

  it("given a counter that reaches a threshold before the target when advancing then it stops at the first crossing and keeps the remainder", () => {
    const initial = advanceState({
      counters: [
        counter({
          id: 1,
          level: 7498,
          remainder: 0,
          scale: 3,
          rate: 2,
          max: 10_000,
          thresholds: [threshold(7500)],
        }),
      ],
    });

    const stopped = advanceOk(initial, 4, NO_DECISIONS);

    expect(stopped.outcome).toEqual({
      kind: "THRESHOLD",
      instant: instant(3),
      crossings: [{ counterId: counterId(1), level: 7500, direction: "RISE" }],
    });
    expect(stopped.state.instant).toBe(instant(3));
    expect(stopped.state.counters[0]).toMatchObject({ level: 7500, remainder: 0 });
    expect(stopped.history[0]?.crossings).toEqual([
      { counterId: counterId(1), level: 7500, direction: "RISE" },
    ]);

    const resumed = advanceOk(stopped.state, 4, NO_DECISIONS);

    expect(resumed.outcome).toEqual({ kind: "IDLE", instant: instant(4) });
    expect(resumed.state.counters[0]).toMatchObject({ level: 7500, remainder: 2 });
  });

  it("given a constant rate with a unit remainder when dividing the interval then level, remainder and history equal the jump", () => {
    const initial = advanceState({
      counters: [
        counter({
          id: 1,
          level: 7498,
          remainder: 0,
          scale: 3,
          rate: 2,
          max: 10_000,
          thresholds: [threshold(7500)],
        }),
      ],
    });

    const jump = advanceOk(initial, 3, NO_DECISIONS);
    const split = runPartitioned(initial, [1, 2, 3], NO_DECISIONS);

    expect(jump.outcome).toEqual({ kind: "REACHED", instant: instant(3) });
    expect(split.state).toEqual(jump.state);
    expect(split.history).toEqual(jump.history);
    expect(jump.state.counters[0]).toMatchObject({ level: 7500, remainder: 0 });
    expect(jump.history[0]?.crossings).toEqual([
      { counterId: counterId(1), level: 7500, direction: "RISE" },
    ]);
  });

  it("given a falling counter when advancing past a lower threshold then it stops at the mirrored crossing", () => {
    const initial = advanceState({
      counters: [
        counter({
          id: 2,
          level: 10,
          remainder: 0,
          scale: 1,
          rate: -2,
          min: 0,
          max: 20,
          thresholds: [threshold(5, "FALL")],
        }),
      ],
    });

    const stopped = advanceOk(initial, 10, NO_DECISIONS);

    expect(stopped.outcome).toEqual({
      kind: "THRESHOLD",
      instant: instant(3),
      crossings: [{ counterId: counterId(2), level: 5, direction: "FALL" }],
    });
    expect(stopped.state.counters[0]).toMatchObject({ level: 4, remainder: 0 });
    expect(stopped.state.counters[0]?.remainder).toBe(0);
  });

  it("given an event that changes the rate before the threshold when advancing then the jump stops at that local step", () => {
    const initial = advanceState({
      counters: [
        counter({
          id: 1,
          level: 0,
          remainder: 0,
          scale: 1,
          rate: 1,
          max: 100,
          thresholds: [threshold(10)],
        }),
      ],
      agenda: scheduledAgenda([{ eventId: 7, at: 2, phase: "APPLY_SHOCKS" }]),
    });

    const result = advanceOk(initial, 10, counterRateRule(1, 0));

    expect(result.outcome).toEqual({ kind: "IDLE", instant: instant(10) });
    expect(result.state.counters[0]).toMatchObject({ level: 2, remainder: 0 });
    expect(result.history).toHaveLength(1);
    expect(result.history[0]?.processed.map((entry) => entry.eventId)).toEqual([7]);
    expect(result.history[0]?.crossings).toEqual([]);
  });

  it("given a target before the closed instant when advancing then it is PAST_INSTANT and the state stays untouched", () => {
    const state = advanceState({ instant: 5 });

    const failed = advanceError(state, 4, NO_DECISIONS);

    expect(failed.code).toBe("PAST_INSTANT");
    expect(failed.instant).toBe(instant(4));
    expect(failed.closedAt).toBe(instant(5));
    expect(state.instant).toBe(instant(5));
  });
});
