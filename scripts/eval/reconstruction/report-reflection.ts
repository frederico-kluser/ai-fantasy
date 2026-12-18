/** Builds `reflection.json` from the binary reflection oracle. */
import { createHash } from "node:crypto";

import {
  binaryPaths,
  binaryReflectionReport,
  MAX_BINARY_PATH_DAYS,
  reflectionProbability,
  reflectionTargetReport,
} from "./reflection.ts";
import { formatRational } from "./rational.ts";
import { ORACLE_DATE, ORACLE_TASK, ORACLE_VERSION } from "./reports-common.ts";

function allPaths(): readonly string[] {
  const paths: string[] = [];
  for (let days = 1; days <= MAX_BINARY_PATH_DAYS; days += 1) {
    paths.push(...binaryPaths(days));
  }
  return paths;
}

/** Complete reflection case report with the 1,022 paths and the 3,650-day target. */
export function buildReflectionReport(): Record<string, unknown> {
  const paths = allPaths();
  const report = binaryReflectionReport();
  const target = reflectionTargetReport();
  const refusal = reflectionProbability(1n, 2n, false);
  return {
    oracle: ORACLE_VERSION,
    task: ORACLE_TASK,
    date: ORACLE_DATE,
    model: {
      opportunityProbability: "1/2",
      conditionalRule: "r/n only while the remaining days are interchangeable",
      totalPaths: report.totalPaths,
      pathsSha256: createHash("sha256").update(paths.join("\n")).digest("hex"),
      perDay: report.perDay,
      classCount: report.classCount,
      classes: report.classes,
      allPathsInverseBinomial: report.allPathsInverseBinomial,
      allClassSumsOne: report.allClassSumsOne,
    },
    target: {
      days: target.days,
      required: target.required,
      binomialDigits: target.binomialDigits,
      binomial: target.binomial,
      directRejection: formatRational(target.directRejection),
      directRejectionDecimal: target.directRejectionDecimal,
      modes: target.modes,
    },
    nonPermutableRefusal: refusal,
  };
}
