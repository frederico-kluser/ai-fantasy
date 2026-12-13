/**
 * Quality gate numbers shared by the tooling (ADR 0018 as amended by ADR 0022,
 * D-32, testing-strategy §12).
 *
 * The root `vitest.config.ts` reads the coverage thresholds from here and
 * `scripts/diff-coverage.ts` reads the minimum for new lines, so a number
 * changes in one place only.
 */

/** Coverage thresholds of the lean-test round: repository 80/70 and `packages/engine` 85/75. */
export const COVERAGE_THRESHOLDS = {
  lines: 80,
  branches: 70,
  "packages/engine/src/**": { lines: 85, branches: 75 },
} as const;

/** Minimum line coverage, in percent, of the lines a pull request adds. */
export const NEW_LINES_COVERAGE_MIN = 60;
