/** Shared identification of the RET-00 oracle artifacts. */

/** Version recorded in every artifact and in the manifest. */
export const ORACLE_VERSION = "reconstruction-oracle-v1";

/** Roadmap task that owns the artifacts. */
export const ORACLE_TASK = "RET-00";

/** Symbolic round date. */
export const ORACLE_DATE = "2026-12-18";

/** One JSON artifact published under `eval/reconstruction/oracle/`. */
export interface OracleArtifact {
  readonly name: string;
  readonly value: unknown;
}
