import { describe, expect, it } from "vitest";
import { controlPair, monthVariants, runMonth, verifySnapshot } from "./village-first-month.ts";

describe("an autonomous household month (LAR-07)", () => {
  it("given one second of delay when the loan is repaid then the late receipt survives recovery", () => {
    const { timely, late, comparison } = controlPair();
    expect(timely.proof).toMatchObject({ days: 30, cash: 2, debt: 0, arrears: [] });
    expect(late.cut).toMatchObject({ cash: 0, debt: 7, pending: 1 });
    expect(late.proof).toMatchObject({
      days: 30,
      cash: 2,
      debt: 0,
      arrears: [{ at: 1295999, amount: 7 }],
    });
    expect(comparison).toMatchObject({ commonThrough: 1, firstDifference: 2 });
    expect(timely.prefix).toBe(late.prefix);
  });

  it("given an interrupted day and failing readers when restoring the committed prefix then no partial effect escapes", () => {
    const direct = runMonth({ late: true, delivered: true });
    const resumed = runMonth({
      late: true,
      delivered: true,
      restore: true,
      calendar: "grid",
      read: "fault",
      reverse: true,
    });
    expect(resumed.proof).toEqual(direct.proof);
    expect(resumed.failedReads).toBeGreaterThan(0);
    expect(resumed.rolledBack).toBe(true);
    expect(verifySnapshot(direct.snapshot.replace('"formatVersion":1', '"formatVersion":9'))).toBe(
      false,
    );
  });

  it("given an absent withdrawal when inspecting the matrix then both information branches have independent controls", () => {
    expect(monthVariants()).toHaveLength(96);
    const absent = runMonth({ delivered: false });
    const received = runMonth({ delivered: true });
    expect(absent.proof.encounter?.prefix).toBe(received.proof.encounter?.prefix);
    expect(absent.proof.encounter?.beliefs).not.toEqual(received.proof.encounter?.beliefs);
    expect(absent.proof.cash).toBe(received.proof.cash);
  });
});
