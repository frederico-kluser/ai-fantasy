/**
 * Example archive and evidence rows for ARQ-02. `node
 * scripts/eval/village-checkpoints.ts` checks that the checked-in files under
 * eval/village/checkpoints match the deterministic scenario; `--write`
 * rewrites them with Prettier formatting. The rows compare the full reading
 * with restores from the day-15 and paused checkpoints, including the next
 * draw after the recorded pages end.
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";

import { format } from "prettier";

import {
  buildCheckpointExample,
  type CheckpointExample,
  type CheckpointSummaryRow,
} from "./village-checkpoints-example.ts";

export const CHECKPOINT_DIRECTORY = "eval/village/checkpoints";

export interface CheckpointArtifact {
  readonly name: string;
  readonly value: unknown;
}

function artifactName(sequence: number): string {
  return `segments/${String(sequence).padStart(3, "0")}.json`;
}

export function buildCheckpointArtifacts(): readonly CheckpointArtifact[] {
  const example = buildCheckpointExample();
  return [
    { name: "manifest.json", value: example.manifest },
    { name: "checkpoint-day-15.json", value: example.day15 },
    { name: "checkpoint-paused.json", value: example.paused },
    ...example.segments.map((segment) => ({
      name: artifactName(segment.sequence),
      value: segment,
    })),
  ];
}

async function formatted(value: unknown): Promise<string> {
  return format(`${JSON.stringify(value, null, 2)}\n`, { parser: "json", printWidth: 100 });
}

function readArtifact(path: string): string | null {
  try {
    return readFileSync(path, "utf8");
  } catch {
    return null;
  }
}

export async function checkCheckpointArtifacts(root: string): Promise<readonly string[]> {
  const problems: string[] = [];
  for (const artifact of buildCheckpointArtifacts()) {
    const path = resolve(root, CHECKPOINT_DIRECTORY, artifact.name);
    const expected = await formatted(artifact.value);
    const actual = readArtifact(path);
    if (actual === null) {
      problems.push(`${artifact.name}: ausente`);
      continue;
    }
    if (actual !== expected) problems.push(`${artifact.name}: desatualizado`);
  }
  return problems;
}

async function writeArtifacts(root: string): Promise<void> {
  const directory = resolve(root, CHECKPOINT_DIRECTORY);
  for (const artifact of buildCheckpointArtifacts()) {
    const path = resolve(directory, artifact.name);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, await formatted(artifact.value), "utf8");
  }
}

function rowLine(row: CheckpointSummaryRow): string {
  return [
    row.name,
    `records=${String(row.records)}`,
    `pages=${String(row.pages)}`,
    `processed=${String(row.processed)}`,
    `effects=${String(row.effects)}`,
    `receipts=${String(row.receipts)}`,
    `draws=${String(row.draws)}`,
    `hash=${row.hash}`,
    `nextDraw=${row.nextDraw}`,
    `parity=${String(row.parity)}`,
  ].join(" ");
}

function printRows(example: CheckpointExample): void {
  for (const row of example.rows) console.log(rowLine(row));
}

/** Runs the checker or the writer; returns the process exit code. */
export async function main(argv: readonly string[], root: string): Promise<number> {
  const example = buildCheckpointExample();
  printRows(example);
  if (argv.includes("--write")) {
    await writeArtifacts(root);
    console.log(`Checkpoints da vila: ${CHECKPOINT_DIRECTORY} regravado.`);
    return example.rows.every((row) => row.parity) ? 0 : 1;
  }
  const problems = await checkCheckpointArtifacts(root);
  if (problems.length > 0) {
    console.log(
      "Erro: artefatos dos checkpoints ausentes ou desatualizados — Solução: rode node scripts/eval/village-checkpoints.ts --write.",
    );
    for (const problem of problems) console.log(`  - ${problem}`);
    return 1;
  }
  console.log("Checkpoints da vila: artefatos atuais.");
  return example.rows.every((row) => row.parity) ? 0 : 1;
}

/* v8 ignore start -- @preserve: process entry point, run by node scripts/eval/village-checkpoints.ts */
if (import.meta.main) {
  process.exitCode = await main(process.argv.slice(2), process.cwd());
}
/* v8 ignore stop */
