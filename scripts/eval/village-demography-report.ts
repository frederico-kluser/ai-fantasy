/** Reproducible ledgers plus the external cost of the complete VID-07 experiment. */
import { isDeepStrictEqual } from "node:util";
import { hashState } from "@ai-fantasy/engine";
import { directedDecade, naturalPanel, withoutChildren } from "./village-demography.ts";
import { compareRegion } from "./village-demography-region.ts";
import { compareExposure } from "./village-demography-risk.ts";

function observe() {
  const childless = withoutChildren();
  const directed = directedDecade();
  const { rows: natural, failed } = naturalPanel();
  const region = compareRegion();
  const risk = compareExposure();
  const failures = [childless, directed, ...natural, region].filter(
    (row) => row.divergence !== null,
  );
  const ok = risk.exact && risk.posthumousDetected && risk.sameMass && risk.withinBound;
  if (!ok || failures.length !== 0 || failed.length !== 0)
    throw new Error("Demographic divergence");
  const digest = hashState([childless, directed, natural, region]);
  return { formatVersion: 1, childless, directed, natural, region, risk, digest };
}

if (import.meta.main) {
  const reference = observe();
  const timings = Array.from({ length: 20 }, () => {
    const start = performance.now();
    const replay = observe();
    const ms = performance.now() - start;
    if (!isDeepStrictEqual(replay, reference)) throw new Error("Unstable demographic run");
    return ms;
  });
  const mean = timings.reduce((a, b) => a + b, 0) / timings.length;
  const p95 = timings.sort((a, b) => a - b)[18];
  console.log(JSON.stringify({ ...reference, mean, p95 }));
}
