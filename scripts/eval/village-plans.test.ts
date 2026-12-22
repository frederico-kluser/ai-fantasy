import { expect, it } from "vitest";
import { observeVillagePlans } from "./village-plans.ts";

it("given an independent enumeration when comparing six belief levels then keep the exact choices and private replay", () => {
  const observed = observeVillagePlans();
  expect(observed.expected).toEqual([-2, 0, 2, 4, 6, 8]);
  expect(observed.choices).toEqual([10, 10, 10, 20, 20, 20]);
  expect(observed.regret).toBe(1);
  expect(observed.privateDivergence).toBeNull();
  expect(observed.replayDivergence).toBeNull();
  expect(observed.firstDivergence).toEqual([86460, 86460]);
  expect(observed.final).toBe(observed.restored);
});

it("given a secret closure when no claim arrives then only the order reveals the change after identical tuition", () => {
  const observed = observeVillagePlans();
  expect(observed.attempt).toMatchObject({
    samePrefix: true,
    at: 87120,
    available: { status: "COMPLETED", paid: 2, held: 0, closes: true },
    closed: {
      status: "ABANDONED",
      paid: 2,
      held: 0,
      closes: true,
      last: { step: 30, reason: "CLOSED" },
    },
  });
  expect(observed.before).toBe(observed.after);
  expect(observed.released).toBe(true);
  expect(observed.newGoal).toBe(2);
});
