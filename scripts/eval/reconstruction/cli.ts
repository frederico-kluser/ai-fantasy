/**
 * Checks or rewrites the RET-00 oracle artifacts.
 *
 * Usage: `npm run eval:reconstruction` checks; `npm run eval:reconstruction -- --write`
 * rewrites `eval/reconstruction/oracle/*.json` with Prettier formatting.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";

import { format } from "prettier";

import { buildOracleManifest, checkOracleArtifacts, ORACLE_DIRECTORY } from "./artifacts.ts";
import { buildOracleArtifacts } from "./reports.ts";

async function writeArtifacts(root: string): Promise<void> {
  const directory = resolve(root, ORACLE_DIRECTORY);
  mkdirSync(directory, { recursive: true });
  const artifacts = buildOracleArtifacts();
  const entries = [...artifacts, { name: "manifest.json", value: buildOracleManifest(artifacts) }];
  for (const entry of entries) {
    const text = await format(`${JSON.stringify(entry.value, null, 2)}\n`, {
      parser: "json",
      printWidth: 100,
    });
    writeFileSync(resolve(directory, entry.name), text, "utf8");
  }
}

/** Runs the checker or the writer; returns the process exit code. */
export async function main(argv: readonly string[], root: string): Promise<number> {
  if (argv.includes("--write")) {
    await writeArtifacts(root);
    console.log(`Oráculo de reconstrução: ${ORACLE_DIRECTORY} regravado.`);
    return 0;
  }
  const problems = checkOracleArtifacts(root);
  if (problems.length > 0) {
    console.log(
      "Erro: artefatos do oráculo ausentes ou desatualizados — Solução: rode npm run eval:reconstruction -- --write.",
    );
    for (const problem of problems) {
      console.log(`  - ${problem}`);
    }
    return 1;
  }
  console.log("Oráculo de reconstrução: artefatos e manifesto atuais.");
  return 0;
}

/* v8 ignore start -- @preserve: process entry point, run by `npm run eval:reconstruction` */
if (import.meta.main) {
  process.exitCode = await main(process.argv.slice(2), process.cwd());
}
/* v8 ignore stop */
