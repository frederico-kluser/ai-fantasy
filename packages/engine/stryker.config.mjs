// @ts-check
import { strykerBase } from "../../stryker.base.mjs";

/** Mutation testing of the engine: a report with stricter colours, never a gate (D-32, ADR 0022). */
/** @type {import("@stryker-mutator/api/core").PartialStrykerOptions} */
export default {
  ...strykerBase,
  thresholds: { high: 90, low: 70, break: null },
};
