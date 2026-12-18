/** Builds `minimal-restrictions.json` with proven cores and contract errors. */
import { minimalDecadeCore, verifyMinimalDecadeCore } from "./decade.ts";
import { reflectionProbability } from "./reflection.ts";
import { joinAssetWindows, joinCoreRemovals } from "./two-cities.ts";
import { minimalBridgeCore, verifyMinimalBridgeCore, type BridgeMargins } from "./bridge30.ts";
import { attemptSecondF7Sale } from "./two-cities.ts";
import { ORACLE_DATE, ORACLE_TASK, ORACLE_VERSION } from "./reports-common.ts";

const FIRST_WINDOW = { window: "w1", endHolder: "C" } as const;
const SECOND_WINDOW = { window: "w2", startHolder: "D" } as const;
const IMPOSSIBLE_MARGINS: BridgeMargins = { careTotal: 20, minWorkThroughDay20: 8 };

function restrictionRecords(): readonly Record<string, unknown>[] {
  const decade = verifyMinimalDecadeCore({ unionCertificate: "AB" });
  const bridge = verifyMinimalBridgeCore(IMPOSSIBLE_MARGINS);
  const join = joinAssetWindows(FIRST_WINDOW, SECOND_WINDOW);
  const joinCore = join.kind === "proved-impossible" ? join.core : [];
  return [
    {
      case: "decade union A-B fixed with separation in Vale in year 5",
      satisfiable: false,
      core: minimalDecadeCore({ unionCertificate: "AB" }),
      minimal: decade.minimal,
      removals: decade.removals,
    },
    {
      case: "join windows with F7 ending with C and starting with D",
      satisfiable: false,
      core: joinCore,
      minimal: true,
      removals: joinCoreRemovals(FIRST_WINDOW, SECOND_WINDOW),
    },
    {
      case: "30-day bridge with twenty care days and at least eight workdays through day 20",
      satisfiable: false,
      margins: IMPOSSIBLE_MARGINS,
      core: minimalBridgeCore(IMPOSSIBLE_MARGINS),
      minimal: bridge.minimal,
      removals: bridge.removals,
    },
  ];
}

function contractErrorRecords(): readonly Record<string, unknown>[] {
  return [
    {
      case: "second sale of F7 by E without reacquisition",
      outcome: attemptSecondF7Sale(),
    },
    {
      case: "r/n rule used with non-permutable days",
      outcome: reflectionProbability(1n, 2n, false),
    },
  ];
}

/** Minimal conflict cores and the contract errors that are not anchor conflicts. */
export function buildRestrictionsReport(): Record<string, unknown> {
  return {
    oracle: ORACLE_VERSION,
    task: ORACLE_TASK,
    date: ORACLE_DATE,
    restrictions: restrictionRecords(),
    contractErrorsNotAnchorConflicts: contractErrorRecords(),
  };
}
