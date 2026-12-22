import { expect, it } from "vitest";

import { observeVillageBranches } from "./village-branches.ts";

it("given the day-15 checkpoint when only fork two passes the due date then the original balance survives reverse reopen", async () => {
  const result = await observeVillageBranches();

  expect(result.before).toMatchObject({ instant: 1_296_000, balances: [20, 0] });
  expect(result.first).toEqual(result.before);
  expect(result.second).toMatchObject({ instant: 2_592_000, balances: [23, 7] });
  expect(result.comparison).toEqual({ commonThrough: 1, firstDifference: 2 });
  expect(result.reverseOrderMatches).toBe(true);
  expect(result.parentUnchanged).toBe(true);
  expect(result.privateBytesVerified).toBe(true);
  expect(result.distinctCaches).toBe(true);
});
