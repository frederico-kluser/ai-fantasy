import { describe, expect, it } from "vitest";
import { runMonth } from "./village-first-month.ts";
import { spontaneousSeries } from "./village-month-report.ts";
import { startingState } from "./village-month-events.ts";
import { DUE, MEETING } from "./village-month-calendar.ts";
import { parseVillageStorageBlock } from "@ai-fantasy/engine";
import { must } from "./village-encounter-fixtures.ts";
import { z } from "zod";

const settings = {
  choices: { low: 5, high: 23 },
  spontaneous: true,
  late: true,
  delivered: true,
  reverse: false,
};
function checkpoint(text: string) {
  const { block } = z.object({ block: z.unknown() }).parse(JSON.parse(text));
  const raw: unknown = JSON.parse(must(parseVillageStorageBlock(block)).payload);
  return z.object({ clock: z.int(), social: z.unknown(), future: z.array(z.unknown()) }).parse(raw);
}
describe("authority at each month cut", () => {
  it("given a newly opened month when inspecting the draft then it contains no future decision", () => {
    expect(startingState(settings).social).toMatchObject({
      consent: null,
      asked: false,
      accepted: false,
      receipts: [],
    });
  });
  it("given independent decisions when nobody asks then the lender cannot accept a request or grant aid", () => {
    const { runs } = spontaneousSeries();
    expect(runs).not.toContainEqual(expect.objectContaining({ asked: false, accepted: true }));
    expect(runs).not.toContainEqual(expect.objectContaining({ asked: false, help: 7 }));
    expect(runs).toContainEqual(
      expect.objectContaining({ asked: false, accepted: false, help: 0 }),
    );
  });
  it("given a day 15 snapshot when examining its pending clock then it carries all inputs for midnight", () => {
    const saved = checkpoint(runMonth({ late: true }, 5).snapshot);
    expect(saved).toMatchObject({
      clock: DUE,
      social: { consent: null },
    });
    expect(saved.future[0]).toMatchObject({
      at: DUE + 1,
      events: [
        { eventId: 6015, phase: "SETTLE_TRANSFERS", action: "DAY_15" },
        { eventId: 2801, phase: "ASSESS_OVERDUE", action: "RETRY" },
      ],
    });
  });
  it("given an ongoing exchange when reading the committed result then a later speech has not been published at opening", () => {
    const proof = runMonth({ delivered: true }).proof;
    expect(proof.publishedAt).toBe(MEETING + 30);
    expect(proof.receivers).toEqual([
      { household: 0, residents: [0, 1, 2, 3], informed: [0, 1] },
      { household: 1, residents: [4, 5, 6, 7], informed: [] },
    ]);
  });
});

it("given the final lease and cash when tracing the tenant then balances, reserved units and uncovered seconds reconcile", () => {
  const { proof } = runMonth({});
  expect(proof.accounts).toEqual([
    [{ resource: 0, amount: 2, reserved: 0, free: 2 }],
    [{ resource: 0, amount: 14, reserved: 0, free: 14 }],
  ]);
  expect(proof.shelter).toEqual({ holder: 0, unhousedSeconds: 0, from: 1, until: 2592001 });
});
