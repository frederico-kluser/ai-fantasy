import { readFileSync } from "node:fs";

import { expect, it } from "vitest";

import { attemptDecade } from "./decade.ts";
import { checkOracleArtifacts } from "./artifacts.ts";
import { attemptSecondF7Sale } from "./two-cities.ts";

const ORACLE_DIR = new URL("../../../eval/reconstruction/oracle/", import.meta.url);

it("given the published oracle artifacts when verifying them then every file and hash is current", () => {
  expect(checkOracleArtifacts(process.cwd())).toEqual([]);
});

it("given the oracle manifest when reading it then the version, date and artifact names are fixed", () => {
  const raw = readFileSync(new URL("manifest.json", ORACLE_DIR), "utf8");
  const manifest = JSON.parse(raw) as {
    oracle: string;
    task: string;
    date: string;
    files: Record<string, string>;
  };
  expect(manifest.oracle).toBe("reconstruction-oracle-v1");
  expect(manifest.task).toBe("RET-00");
  expect(manifest.date).toBe("2026-12-18");
  expect(Object.keys(manifest.files)).toEqual([
    "decade-cases.json",
    "reflection.json",
    "thirty-day-bridge.json",
    "two-cities.json",
    "minimal-restrictions.json",
    "attempts.json",
  ]);
  expect(Object.values(manifest.files).every((hash) => /^[0-9a-f]{64}$/.test(hash))).toBe(true);
});

it("given the published decade and bridge artifacts when reading them then the published masses are recorded", () => {
  const decade = JSON.parse(readFileSync(new URL("decade-cases.json", ORACLE_DIR), "utf8")) as {
    free: { conditionedMasses: Record<string, string> };
    scenarios: Record<string, unknown>;
  };
  expect(decade.free.conditionedMasses).toEqual({
    CC: "3/16",
    CD: "9/16",
    DC: "1/16",
    DD: "3/16",
  });
  const bridge = JSON.parse(
    readFileSync(new URL("thirty-day-bridge.json", ORACLE_DIR), "utf8"),
  ) as {
    variants: Record<string, { acceptedNumerator: string; day16Conditional: string }>;
  };
  expect(bridge.variants["no-retraction"]?.acceptedNumerator).toBe("40703631919100928");
  expect(bridge.variants["retraction"]?.acceptedNumerator).toBe("263193393090714624");
  expect(bridge.variants.uniform?.acceptedNumerator).toBe("140692408378589184");
  expect(bridge.variants["retraction"]?.day16Conditional).toBe("36202815503845/57116621764478");
});

it("given the four reconstruction outcomes when comparing them then the kinds and publications stay distinct", () => {
  const outcomes = [
    attemptDecade({ unionCertificate: "AB" }, 6),
    attemptDecade({}, 6),
    attemptDecade({ unionCertificate: "AB" }, 2),
    attemptSecondF7Sale(),
  ];
  expect(outcomes.map((outcome) => outcome.kind)).toEqual([
    "proved-impossible",
    "valid-candidate",
    "inconclusive",
    "contract-error",
  ]);
  expect(outcomes.map((outcome) => outcome.published)).toEqual([false, true, false, false]);
  expect(outcomes[0]).not.toHaveProperty("candidate");
  expect(outcomes[2]).not.toHaveProperty("candidate");
  expect(outcomes[3]).not.toHaveProperty("candidate");
});

it("given the published attempts when reading them then only complete valid candidates are published", () => {
  const attempts = JSON.parse(readFileSync(new URL("attempts.json", ORACLE_DIR), "utf8")) as {
    outcomes: readonly { kind: string; published: boolean; candidate?: unknown }[];
  };
  const unpublished = attempts.outcomes.filter((outcome) => !outcome.published);
  const published = attempts.outcomes.filter((outcome) => outcome.published);
  expect(unpublished.length).toBeGreaterThan(0);
  expect(published.length).toBeGreaterThan(0);
  expect(unpublished.every((outcome) => !("candidate" in outcome))).toBe(true);
  expect(published.every((outcome) => outcome.kind === "valid-candidate")).toBe(true);
  expect(published.every((outcome) => "candidate" in outcome)).toBe(true);
});
