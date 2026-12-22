import { expect, it } from "vitest";
import {
  directedDecade,
  naturalDecade,
  naturalPanel,
  withoutChildren,
} from "./village-demography.ts";
import { compareRegion } from "./village-demography-region.ts";
import { validDirectedYear } from "./village-demography-book.ts";
import { compareExposure, matchesExposure } from "./village-demography-risk.ts";

it("given childless founders when a decade closes then all ten annual ledgers reconcile without births", () => {
  expect(withoutChildren()).toMatchObject({ years: 10, births: 0, closing: 8, divergence: null });
});

it("given three generations when care ends then reopening preserves the debt before reassignment", () => {
  expect(directedDecade()).toMatchObject({
    lineage: [3, 0, 8],
    pending: [0, 80, 0],
    transferred: 80,
    estate: [8],
    canWork: [true, false, true],
    illegalActions: 0,
    rejected: 2,
    divergence: null,
    closing: 8,
  });
});

it("given an uncensored opening when simulating natural exits then each year matches the exposed people", () => {
  const result = naturalDecade();
  expect(result.ledger).toHaveLength(10);
  expect(result.divergence).toBeNull();
  expect(result.forced).toBe(0);
  expect(result.exposure).toBeGreaterThan(0);
});

it("given two villages when a migrant dies at destination then every gross flow reconciles at both resolutions", () => {
  expect(compareRegion()).toMatchObject({
    middle: [8, 6],
    closing: [8, 5],
    union: [1, 0],
    gross: { departures: 1, arrivals: 1, births: 1, deaths: 1 },
    uniqueInTransit: true,
    inventory: true,
    divergence: null,
  });
});

it("given competing causes when a partition crosses a boundary then survival and exposure retain their mass", () => {
  expect(compareExposure()).toMatchObject({
    parts: [1, 2, 12, 365],
    sameMass: true,
    withinBound: true,
    exact: true,
    posthumousDetected: true,
  });
});

it("given a closed trip when a second arrival is presented then the region refuses the duplicate", () => {
  expect(compareRegion()).toMatchObject({ duplicate: "Invalid trip" });
});

it("given a caregiver at the terminal boundary when booking personal acts then only an earlier act can start", () => {
  expect(directedDecade()).toMatchObject({
    actions: ["COMPLETED", "CANCELLED", "CANCELLED"],
    released: 0,
  });
});

it("given the natural pilot when the identity book reopens then all annual residents and clocks agree", () => {
  expect(naturalDecade()).toMatchObject({
    checkedYears: 10,
    identitiesAgree: true,
    sameExposure: true,
  });
});

it("given founder deaths and a birth when restarting the family then no future exit is lost or reused", () => {
  expect(naturalPanel().failed).toEqual([]);
});

it("given adults without descendants when the decade opens then no child ordinal or infant support survives", () => {
  const control = withoutChildren();
  expect(control).toMatchObject({ assignedOrdinals: 0 });
  expect(control.cuts.cuts[0]?.pending).toBe(0);
});

it("given unchanged headcount when a deceased resident replaces the child then the annual check fails", () => {
  expect(validDirectedYear({ ids: [0, 1, 2, 3, 4, 5, 6, 7], pending: 40 })).toBe(false);
});

it("given the right identities when a pending duty disappears then the annual check fails", () => {
  expect(validDirectedYear({ ids: [0, 2, 3, 4, 5, 6, 7, 8], pending: 0 })).toBe(false);
});

it("given an internally consistent extra second when compared to the dated accident then the clock fails", () => {
  expect(matchesExposure({ seconds: 26_870_408, remaining: 502_645_251_120_000 })).toBe(false);
});
