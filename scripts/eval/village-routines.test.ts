import { describe, expect, it } from "vitest";

import { evaluateRoutineControl, observeRoutineDay, repeatBedQueue } from "./village-routines.ts";

describe("the bed and workshop control", () => {
  it("given both facilities when all plans are enumerated then the global lock loses ten points", () => {
    const control = evaluateRoutineControl();
    expect(control).toMatchObject({
      immediate: 18,
      lottery: {
        numerator: 51,
        denominator: 2,
        branches: [33, 18],
        sample: { draws: [{ spec: { kind: "UNIFORM", bound: 2 } }] },
      },
      reservation: 33,
      chosen: { first: 0, second: 1, work: true },
      maximum: 33,
      globalLock: 23,
    });
  });

  it("given a wasted grant when continuity is discarded then the flawed queue renews it", () => {
    expect(evaluateRoutineControl()).toMatchObject({ renewal: { continuous: 1, reset: 0 } });
  });

  it("given a hidden shift when requesting priority then it cannot justify a deadline", () => {
    expect(evaluateRoutineControl({ shiftKnown: false }).reservation).toBe(18);
  });

  it("given B declines to wait when requesting priority then A cannot impose the reservation", () => {
    expect(evaluateRoutineControl({ acceptsWait: false }).reservation).toBe(18);
  });

  it("given B needs urgent relief when A has a deadline then B rests first", () => {
    expect(evaluateRoutineControl({ urgent: true }).reservation).toBe(18);
  });

  it("given the closed pair when a hundred claims repeat then exclusive use alternates evenly", () => {
    const result = repeatBedQueue(false);
    expect(result).toMatchObject({
      uses: [50, 50],
      overlaps: 0,
      grants: 100,
      consecutive: 0,
      draws: 1,
    });
    expect(result).toEqual(repeatBedQueue(true));
  });
});

describe("the daily household statement", () => {
  it("given an external day when reading its statement then work covers one solo outing", () => {
    const day = observeRoutineDay();
    expect(day.money).toEqual({ opening: 20, accrued: 9, income: 9, expenses: 3, closing: 26 });
    expect(day.time).toMatchObject({ work: 7200, leisure: 3600, free: 54_000 });
    expect(day.journal).toMatchObject([
      { chosen: { eventId: 20 }, foregone: { eventId: 21 } },
      { chosen: { eventId: 23 }, refused: [{ eventId: 24, reason: "COMPANION_ABSENT" }] },
    ]);
    expect(day.receipts).toMatchObject([
      { operationId: 10, status: "APPLIED" },
      { operationId: 11, status: "APPLIED" },
    ]);
  });
});
