/** Assembles the six machine-readable artifacts of the RET-00 oracle. */
import { buildAttemptsReport } from "./report-attempts.ts";
import { buildBridgeReport } from "./report-bridge.ts";
import { buildDecadeCasesReport } from "./report-decade.ts";
import { buildReflectionReport } from "./report-reflection.ts";
import { buildRestrictionsReport } from "./report-restrictions.ts";
import { buildTwoCitiesReport } from "./report-two-cities.ts";
import type { OracleArtifact } from "./reports-common.ts";

export { ORACLE_DATE, ORACLE_TASK, ORACLE_VERSION, type OracleArtifact } from "./reports-common.ts";

/** Builds the data artifacts in the canonical manifest order. */
export function buildOracleArtifacts(): readonly OracleArtifact[] {
  return [
    { name: "decade-cases.json", value: buildDecadeCasesReport() },
    { name: "reflection.json", value: buildReflectionReport() },
    { name: "thirty-day-bridge.json", value: buildBridgeReport() },
    { name: "two-cities.json", value: buildTwoCitiesReport() },
    { name: "minimal-restrictions.json", value: buildRestrictionsReport() },
    { name: "attempts.json", value: buildAttemptsReport() },
  ];
}
