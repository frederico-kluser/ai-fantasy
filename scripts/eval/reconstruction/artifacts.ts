/**
 * Writes, hashes and checks the RET-00 oracle artifacts. Hashes are computed
 * over canonical JSON so file formatting never changes the manifest.
 */
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";

import { REFLECTION_SEED } from "./reflection.ts";
import {
  buildOracleArtifacts,
  ORACLE_DATE,
  ORACLE_TASK,
  ORACLE_VERSION,
  type OracleArtifact,
} from "./reports.ts";

/** Directory of the published artifacts, relative to the repository root. */
export const ORACLE_DIRECTORY = "eval/reconstruction/oracle";

/** Canonical JSON with sorted object keys and no insignificant whitespace. */
export function canonicalJson(value: unknown): string {
  if (value === null || typeof value !== "object") return JSON.stringify(value);
  if (Array.isArray(value)) return `[${value.map(canonicalJson).join(",")}]`;
  const entries = Object.entries(value as Record<string, unknown>)
    .sort(([left], [right]) => (left < right ? -1 : left > right ? 1 : 0))
    .map(([key, item]) => `${JSON.stringify(key)}:${canonicalJson(item)}`);
  return `{${entries.join(",")}}`;
}

/** SHA-256 hex digest. */
export function sha256Hex(text: string): string {
  return createHash("sha256").update(text).digest("hex");
}

/** Manifest body with the version, date, seeds and artifact hashes. */
export function buildOracleManifest(artifacts: readonly OracleArtifact[]): Record<string, unknown> {
  const files: Record<string, string> = {};
  for (const artifact of artifacts) {
    files[artifact.name] = sha256Hex(canonicalJson(artifact.value));
  }
  return {
    oracle: ORACLE_VERSION,
    task: ORACLE_TASK,
    date: ORACLE_DATE,
    seeds: { reflection: REFLECTION_SEED },
    files,
  };
}

function parseJson(text: string): unknown {
  try {
    return JSON.parse(text) as unknown;
  } catch {
    return undefined;
  }
}

/** Returns one problem per missing, malformed or stale artifact. */
export function checkOracleArtifacts(root: string): readonly string[] {
  const directory = resolve(root, ORACLE_DIRECTORY);
  const artifacts = buildOracleArtifacts();
  const expected: readonly OracleArtifact[] = [
    ...artifacts,
    { name: "manifest.json", value: buildOracleManifest(artifacts) },
  ];
  const problems: string[] = [];
  for (const artifact of expected) {
    const path = resolve(directory, artifact.name);
    if (!existsSync(path)) {
      problems.push(`missing artifact: ${artifact.name}`);
      continue;
    }
    const parsed = parseJson(readFileSync(path, "utf8"));
    if (parsed === undefined) {
      problems.push(`invalid JSON: ${artifact.name}`);
      continue;
    }
    if (canonicalJson(parsed) !== canonicalJson(artifact.value)) {
      problems.push(`stale artifact: ${artifact.name}`);
    }
  }
  return problems;
}
