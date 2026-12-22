import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { accessReceipt, confirmationPlan, verifyReservation } from "./pilot-reserve.ts";

const sha = "a".repeat(64);
const record = {
  protocol: "village-performance-v2",
  reserveId: "vil-05-m1-v1",
  planHash: sha,
  budgetHash: sha,
  evidenceHash: sha,
  frozenAt: "2026-12-22T10:00:00.010Z",
  reviewedAt: "2026-12-22T10:00:00.012Z",
};
const access = { ...record, openedAt: "2026-12-22T10:00:00.013Z" };

describe("VIL-05 one-time reservation", () => {
  it("given a closed allocation when inspecting identifiers then neither households nor pilot keys are used", () => {
    const plan = confirmationPlan();
    expect(plan).toHaveLength(60);
    expect(new Set(plan.map((row) => row.id)).size).toBe(60);
    expect(new Set(plan.map((row) => row.cell.key.low))).toEqual(new Set([971100, 971300]));
    expect(new Set(plan.map((row) => row.mode)).size).toBe(6);
  });
  it("given committed limits when recording access then require a strictly later UTC instant and identical evidence", () => {
    expect(accessReceipt(record, access, [])).toEqual(access);
    expect(() => accessReceipt(record, { ...access, openedAt: record.reviewedAt }, [])).toThrow();
    expect(() => accessReceipt(record, { ...access, openedAt: "2026-12-23" }, [])).toThrow();
    expect(() => accessReceipt(record, { ...access, planHash: "b".repeat(64) }, [])).toThrow();
    expect(() => accessReceipt(record, access, [record.reserveId])).toThrow();
  });
});

it("given frozen documents when validating custody then require their exact bytes and matching UTC dates", () => {
  const location = new URL(
    "../../eval/village/performance/reservation-review-v2.json",
    import.meta.url,
  );
  const registration: unknown = JSON.parse(readFileSync(location, "utf8"));
  expect(verifyReservation(registration)).toBe(true);
  expect(() => verifyReservation(record)).toThrow(/DOCUMENT/);
});

it("given a cloned or relabelled plan when a prior record exists then it cannot be reopened", () => {
  const swapped = { ...record, frozenAt: "2026-12-22T10:00:00.014Z" };
  expect(() => accessReceipt(swapped, { ...access, ...swapped }, [])).toThrow(/CHRONOLOGY/);
  expect(() => accessReceipt(record, { ...access, evidenceHash: "c".repeat(64) }, [])).toThrow(
    /RESERVE/,
  );
});
