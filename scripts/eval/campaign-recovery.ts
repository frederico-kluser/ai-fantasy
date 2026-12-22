/** Reproduce ENT-01 in a private directory, with a fresh Node process for each successful command. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { cpSync, existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { z } from "zod";
import { runRecovery } from "../recovery.ts";
import { checksum, signature, type Request } from "../recovery/model.ts";
import type { Controls } from "../recovery/transfer.ts";
import {
  damage,
  exampleCampaigns,
  checkNativeReaders,
  legacyMedium,
  snapshot,
  success,
  type Damage,
} from "./campaign-recovery-example.ts";

const report = z.object({
  version: z.int(),
  history: checksum,
  inventory: checksum,
  confirmation: checksum.nullable(),
  files: z.int(),
  bytes: z.int(),
  requiredBytes: z.int().nullable(),
});

function command(...args: string[]) {
  const text = execFileSync(process.execPath, ["scripts/recovery.ts", ...args], {
    encoding: "utf8",
  });
  return report.parse(JSON.parse(text));
}

function inspect(source: string) {
  return success(runRecovery({ operation: "inspect", source }));
}

async function restore(medium: string, source: string) {
  const before = snapshot(medium);
  const checked = command("inspect", medium);
  const pin = checksum.parse(checked.confirmation);
  const output = medium + "-recovered";
  const result = command("restore", medium, output, pin);
  assert.equal(result.version, 0);
  assert.equal(result.history, checked.history);
  assert.equal(result.inventory, checked.inventory);
  assert.deepEqual(snapshot(output), snapshot(source));
  const original = inspect(source);
  assert.deepEqual(inspect(output), original);
  await checkNativeReaders(output, original.proof);
  assert.deepEqual(snapshot(medium), before);
  return pin;
}

function refused(input: Request, controls?: Controls) {
  const before = snapshot(input.source);
  const outcome = runRecovery(input, controls);
  assert.equal(outcome.ok, false);
  assert.deepEqual(snapshot(input.source), before);
  assert.ok(input.destination);
  assert.equal(existsSync(input.destination), false);
  return outcome.error;
}

function broken(root: string, backup: string, kind: Damage) {
  const source = join(root, kind);
  cpSync(backup, source, { recursive: true });
  damage(source, kind);
  return refused({ operation: "restore", source, destination: join(root, "partial") });
}

function negative(root: string, source: string, backup: string) {
  const destination = join(root, "partial");
  const old = join(root, "obsolete");
  cpSync(source, old, { recursive: true });
  cpSync(
    "eval/legacy/fixtures/engine-0.2.0/three-characters.session.jsonl",
    join(old, "campaigns/78/slices/1.jsonl"),
  );
  return {
    missing: broken(root, backup, "MISSING_BLOCK"),
    truncated: broken(root, backup, "TRUNCATED_SLICE"),
    manifest: broken(root, backup, "MANIFEST"),
    profile: broken(root, backup, "UNKNOWN_PROFILE"),
    wrongPin: refused({
      operation: "restore",
      source: backup,
      destination,
      expected: "0".repeat(64),
    }),
    dependency: refused({ operation: "backup", source: old, destination }),
    noSpace: refused({ operation: "backup", source, destination }, { availableBytes: 0 }),
  };
}

async function rehearse(root: string) {
  const source = await exampleCampaigns(root);
  const before = snapshot(source);
  const legacy = legacyMedium(root, source);
  const previous = snapshot(legacy);
  const backup = join(root, "backup");
  const migrated = join(root, "migrated");
  const plan = command("inspect", source, backup);
  assert.equal(existsSync(backup), false);
  const copy = command("backup", source, backup);
  assert.equal(plan.requiredBytes, copy.requiredBytes);
  const interrupted = refused(
    { operation: "migrate", source: legacy, destination: migrated },
    { interruptBeforeManifest: true },
  );
  assert.equal(interrupted, "INTERRUPTED");
  const v1 = await restore(legacy, source);
  const upgraded = command("migrate", legacy, migrated, v1);
  const v2 = await restore(migrated, source);
  const direct = await restore(backup, source);
  assert.equal(v2, upgraded.confirmation);
  assert.equal(direct, copy.confirmation);
  const controls = negative(root, source, backup);
  assert.deepEqual(snapshot(legacy), previous);
  assert.deepEqual(snapshot(source), before);
  const { bytes, files, history, inventory, proof } = inspect(source);
  return {
    bytes,
    files,
    history,
    inventory,
    proof,
    confirmations: { v1, v2, direct },
    controls: { interrupted, ...controls },
  };
}

const directory = mkdtempSync(join(tmpdir(), "ent-01-"));
try {
  const observed = await rehearse(directory);
  console.log(JSON.stringify({ observed, signature: signature(observed) }));
} finally {
  rmSync(directory, { recursive: true, force: true });
}
