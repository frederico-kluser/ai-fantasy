import { readFileSync } from "node:fs";

import { expect, it } from "vitest";

import {
  parseBudgetSheet,
  reconcileVillageReport,
  reservePlanSchema,
} from "./village-performance.ts";

const plan = {
  protocol: "village-performance-v1",
  reserveId: "reserva-exemplo",
  planHash: "0123456789abcdef0123456789abcdef",
  scope: "piloto de um ano",
  independentUnit: "fundacao",
  freezeDate: "2027-01-10",
  reviewDate: "2027-01-11",
  openedAt: "2027-01-12",
  planned: [
    { id: "a1", unit: "fundacao-1" },
    { id: "a2", unit: "fundacao-2" },
  ],
};

const report = {
  protocol: "village-performance-v1",
  reserveId: "reserva-exemplo",
  planHash: plan.planHash,
  attempts: [
    { id: "a1", unit: "fundacao-1", outcome: "completed", elapsedMs: 90, deadlineMs: 100 },
    { id: "a2", unit: "fundacao-2", outcome: "completed", elapsedMs: 95, deadlineMs: 100 },
  ],
  notStarted: [],
  claims: { limitMet: true },
};

it("given the published budget sheet when parsing it then the required dimensions are rows with owner and unit", () => {
  const raw: unknown = JSON.parse(
    readFileSync(
      new URL("../../eval/village/performance/budget-sheet.json", import.meta.url),
      "utf8",
    ),
  );
  const sheet = parseBudgetSheet(raw);
  expect(sheet.rows.map((row) => row.id)).toEqual(
    expect.arrayContaining([
      "engine-mean",
      "engine-p95",
      "memory-peak",
      "bytes-year",
      "restore-latest",
      "restore-old",
      "diagnostic",
      "persistence",
      "presentation",
    ]),
  );
  expect(sheet.rows.every((row) => row.owner.length > 0 && row.unit.length > 0)).toBe(true);
});

it("given a budget sheet missing a required dimension when parsing it then the sheet is refused", () => {
  const incomplete = {
    protocol: "village-performance-v1",
    date: "2026-12-18",
    profiles: [
      {
        id: "dev-8c-16g",
        role: "referencia",
        hardware: "8 nucleos, 16 GiB, SSD local",
      },
    ],
    rows: [
      {
        id: "engine-mean",
        dimension: "Tempo do motor - media",
        unit: "s/ano simulado",
        owner: "VIL-03",
        reviewer: "VIL-07",
        hypothesis: "hipotese",
        source: "R16",
        frozen: null,
      },
    ],
  };
  expect(() => parseBudgetSheet(incomplete)).toThrow(/linha obrigatória ausente: engine-p95/);
});

it("given freeze and review dates before opening when validating a reserve then it is accepted", () => {
  expect(reservePlanSchema.parse(plan).reserveId).toBe("reserva-exemplo");
});

it("given a review date equal to opening when validating a reserve then it is refused", () => {
  const openedOnReview = { ...plan, reviewDate: "2027-01-12" };
  expect(() => reservePlanSchema.parse(openedOnReview)).toThrow(/não precede a abertura/);
});

it("given a freeze date after opening when validating a reserve then it is refused", () => {
  const openedBeforeFreeze = {
    ...plan,
    freezeDate: "2027-01-13",
    reviewDate: "2027-01-14",
  };
  expect(() => reservePlanSchema.parse(openedBeforeFreeze)).toThrow(/não precede a abertura/);
});

it("given a review before freeze when validating a reserve then it is refused", () => {
  const reviewedBeforeFreeze = { ...plan, reviewDate: "2027-01-09" };
  expect(() => reservePlanSchema.parse(reviewedBeforeFreeze)).toThrow(
    /congelamento depois da revisão/,
  );
});

it("given a mixed report when reconciling it then all attempts, censoring and completion rate are reported", () => {
  const mixedPlan = {
    ...plan,
    planned: [
      { id: "a1", unit: "fundacao-1" },
      { id: "a2", unit: "fundacao-2" },
      { id: "b1", unit: "fundacao-3" },
      { id: "b2", unit: "fundacao-4" },
    ],
  };
  const mixed = {
    ...report,
    attempts: [
      { id: "a1", unit: "fundacao-1", outcome: "completed", elapsedMs: 90, deadlineMs: 100 },
      {
        id: "a2",
        unit: "fundacao-2",
        outcome: "censored-deadline",
        elapsedMs: 100,
        deadlineMs: 100,
      },
      { id: "b1", unit: "fundacao-3", outcome: "failed-contract", elapsedMs: 30, deadlineMs: 100 },
    ],
    notStarted: [{ id: "b2", unit: "fundacao-4", reason: "semente nao usada" }],
    claims: { limitMet: false },
  };
  expect(reconcileVillageReport(mixedPlan, mixed)).toEqual({
    planned: 4,
    started: 3,
    completed: 1,
    censored: 1,
    failed: 1,
    notStarted: 1,
    completionRate: 1 / 3,
    plannedCompletionRate: 1 / 4,
    censoringRate: 1 / 3,
    p95CompletedMs: 90,
    limitMet: false,
  });
});

it("given a valid report when reconciling it then the limit is accepted", () => {
  expect(reconcileVillageReport(plan, report)).toEqual({
    planned: 2,
    started: 2,
    completed: 2,
    censored: 0,
    failed: 0,
    notStarted: 0,
    completionRate: 1,
    plannedCompletionRate: 1,
    censoringRate: 0,
    p95CompletedMs: 95,
    limitMet: true,
  });
});

it("given an over-deadline lap marked as completed when reconciling it then the report is refused", () => {
  const inflated = {
    ...report,
    attempts: [
      { id: "a1", unit: "fundacao-1", outcome: "completed", elapsedMs: 120, deadlineMs: 100 },
      { id: "a2", unit: "fundacao-2", outcome: "completed", elapsedMs: 95, deadlineMs: 100 },
    ],
    claims: { limitMet: false },
  };
  expect(() => reconcileVillageReport(plan, inflated)).toThrow(/acima do prazo/);
});

it("given a report that omits an over-deadline lap when reconciling it then the report is refused", () => {
  const trimmed = {
    ...report,
    attempts: [
      { id: "a1", unit: "fundacao-1", outcome: "completed", elapsedMs: 90, deadlineMs: 100 },
    ],
    claims: { limitMet: false },
  };
  expect(() => reconcileVillageReport(plan, trimmed)).toThrow(/planejada ausente/);
});

it("given a report declaring the limit met with a censored lap when reconciling it then the report is refused", () => {
  const censored = {
    ...report,
    attempts: [
      {
        id: "a1",
        unit: "fundacao-1",
        outcome: "censored-deadline",
        elapsedMs: 100,
        deadlineMs: 100,
      },
      { id: "a2", unit: "fundacao-2", outcome: "completed", elapsedMs: 95, deadlineMs: 100 },
    ],
    claims: { limitMet: true },
  };
  expect(() => reconcileVillageReport(plan, censored)).toThrow(/não concluída ou não iniciada/);
});

it("given a report declaring the limit met with an unstarted lap when reconciling it then the report is refused", () => {
  const startedHalf = {
    ...report,
    attempts: [
      { id: "a1", unit: "fundacao-1", outcome: "completed", elapsedMs: 90, deadlineMs: 100 },
    ],
    notStarted: [{ id: "a2", unit: "fundacao-2", reason: "sem tempo de maquina" }],
    claims: { limitMet: true },
  };
  expect(() => reconcileVillageReport(plan, startedHalf)).toThrow(/não concluída ou não iniciada/);
});

it("given a report with an unplanned attempt when reconciling it then the report is refused", () => {
  const extra = {
    ...report,
    attempts: [
      ...report.attempts,
      { id: "x9", unit: "fundacao-9", outcome: "completed", elapsedMs: 10, deadlineMs: 100 },
    ],
  };
  expect(() => reconcileVillageReport(plan, extra)).toThrow(/não planejada/);
});

it("given a report from another frozen plan when reconciling it then the report is refused", () => {
  const fromOtherPlan = { ...report, planHash: "ffffffffffffffffffffffffffffffff" };
  expect(() => reconcileVillageReport(plan, fromOtherPlan)).toThrow(/plano congelado/);
});
