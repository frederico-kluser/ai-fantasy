import { describe, expect, it } from "vitest";

import { loadFoundation } from "./village-encounter-fixtures.ts";
import { monthTimeline, MONTH_END, DUE } from "./village-month-calendar.ts";
import { rentHome, readLease } from "./village-month-lease.ts";

describe("first month controls (LAR-07)", () => {
  it("given opposite insertions when comparing the grid and the queue then each instant is identical", () => {
    const grid = monthTimeline("grid", true);
    const queue = monthTimeline("queue", false);
    expect(grid).toEqual(queue);
    expect(queue.find((row) => row.at === DUE)?.actions).toEqual(["DAY_14", "ASSESS"]);
    expect(queue.find((row) => row.at === DUE + 1)?.actions).toEqual(["DAY_15", "RETRY"]);
    expect(queue.at(-1)).toMatchObject({ at: MONTH_END, actions: ["END"], pending: [] });
  });

  it("given a paid lease when the month closes then neither the title nor occupancy moves with the debt", () => {
    const foundation = loadFoundation();
    const lease = rentHome(foundation);
    expect(readLease(lease, MONTH_END)).toMatchObject({
      title: 4,
      user: 0,
      occupants: [0, 1, 2, 3],
      grant: 901,
      payment: 1001,
    });
  });
});

it("given a title transfer when reading before the use grant then no rent payment is yet attributable", () => {
  const lease = rentHome(loadFoundation());
  expect(readLease(lease, 0)).toMatchObject({ title: 4, user: null, grant: null, payment: null });
});
