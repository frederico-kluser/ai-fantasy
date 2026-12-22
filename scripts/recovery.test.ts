import { existsSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it, onTestFinished } from "vitest";
import { runRecovery } from "./recovery.ts";
import {
  exampleCampaigns,
  checkNativeReaders,
  legacyMedium,
  damage,
  snapshot,
  success,
} from "./eval/campaign-recovery-example.ts";

function temporary() {
  const path = mkdtempSync(join(tmpdir(), "ent-01-test-"));
  onTestFinished(() => {
    rmSync(path, { recursive: true, force: true });
  });
  return path;
}

it("given two campaign kinds with the same id when restoring then branches, bytes and the next draws agree", async () => {
  const root = temporary();
  const source = await exampleCampaigns(root);
  const backup = join(root, "copy");
  const output = join(root, "recovered");
  const before = snapshot(source);
  const reference = success(runRecovery({ operation: "inspect", source, destination: backup }));
  expect(existsSync(backup)).toBe(false);
  const media = success(runRecovery({ operation: "backup", source, destination: backup }));
  expect(media.version).toBe(2);
  expect(media.proof).toEqual(reference.proof);
  expect(media.proof.scenes).toHaveLength(2);
  expect(media.proof.villages).toMatchObject([
    { branch: 0, revision: 2, at: 7776000 },
    { branch: 7, revision: 2, at: 864000 },
  ]);
  const restored = success(
    runRecovery({ operation: "restore", source: backup, destination: output }),
  );
  expect(restored.proof).toEqual(reference.proof);
  await checkNativeReaders(output, reference.proof);
  expect(snapshot(output)).toEqual(before);
  expect(snapshot(source)).toEqual(before);
});

it("given an old medium when migrating in a separate directory then both versions still restore", async () => {
  const root = temporary();
  const source = legacyMedium(root, await exampleCampaigns(root));
  const destination = join(root, "upgraded");
  const before = snapshot(source);
  const migrated = success(runRecovery({ operation: "migrate", source, destination }));
  expect(migrated.version).toBe(2);
  expect(snapshot(source)).toEqual(before);
  const old = success(
    runRecovery({ operation: "restore", source, destination: join(root, "old") }),
  );
  const current = success(
    runRecovery({ operation: "restore", source: destination, destination: join(root, "new") }),
  );
  expect(old.proof).toEqual(current.proof);
  expect(snapshot(join(root, "old"))).toEqual(snapshot(join(root, "new")));
});

it.each(["MISSING_BLOCK", "TRUNCATED_SLICE", "MANIFEST", "UNKNOWN_PROFILE"] as const)(
  "given %s when restoring a damaged medium then neither the original nor a destination changes",
  async (kind) => {
    const root = temporary();
    const source = await exampleCampaigns(root);
    const before = snapshot(source);
    const backup = join(root, "copy");
    success(runRecovery({ operation: "backup", source, destination: backup }));
    damage(backup, kind);
    const bad = snapshot(backup);
    const destination = join(root, "partial");
    expect(runRecovery({ operation: "restore", source: backup, destination }).ok).toBe(false);
    expect(existsSync(destination)).toBe(false);
    expect(snapshot(source)).toEqual(before);
    expect(snapshot(backup)).toEqual(bad);
  },
);

it("given exhausted space when copying then even the working directory remains absent", async () => {
  const root = temporary();
  const source = await exampleCampaigns(root);
  const before = snapshot(root);
  expect(
    runRecovery(
      { operation: "backup", source, destination: join(root, "full") },
      { availableBytes: 0 },
    ),
  ).toEqual({ ok: false, error: "NO_SPACE" });
  expect(snapshot(root)).toEqual(before);
});

it("given an interruption before manifest exchange when migrating then the prior branch is still readable", async () => {
  const root = temporary();
  const source = legacyMedium(root, await exampleCampaigns(root));
  const before = snapshot(root);
  const original = success(runRecovery({ operation: "inspect", source }));
  expect(
    runRecovery(
      { operation: "migrate", source, destination: join(root, "new") },
      { interruptBeforeManifest: true },
    ),
  ).toEqual({ ok: false, error: "INTERRUPTED" });
  expect(snapshot(root)).toEqual(before);
  expect(success(runRecovery({ operation: "inspect", source }))).toEqual(original);
});

it("given the 0.2.0 engine is unavailable when opening an older scene then no new rules are substituted", async () => {
  const root = temporary();
  const source = await exampleCampaigns(root);
  const file = "eval/legacy/fixtures/engine-0.2.0/three-characters.session.jsonl";
  writeFileSync(join(source, "campaigns/78/slices/1.jsonl"), readFileSync(file));
  const before = snapshot(root);
  expect(runRecovery({ operation: "backup", source, destination: join(root, "new") })).toEqual({
    ok: false,
    error: "READER_REQUIRED",
  });
  expect(snapshot(root)).toEqual(before);
});

it("given a destination within or beside the source when an existing tree is targeted then no replacement occurs", async () => {
  const root = temporary();
  const source = await exampleCampaigns(root);
  const before = snapshot(root);
  expect(runRecovery({ operation: "backup", source, destination: root })).toEqual({
    ok: false,
    error: "DESTINATION",
  });
  expect(
    runRecovery({ operation: "backup", source, destination: join(source, "private") }),
  ).toEqual({ ok: false, error: "DESTINATION" });
  expect(snapshot(root)).toEqual(before);
});

it("given a symbolic link in the campaign directory when inspecting then no file outside is read", async () => {
  const root = temporary();
  const source = await exampleCampaigns(root);
  symlinkSync(source, join(source, "campaigns/other"), "junction");
  expect(runRecovery({ operation: "inspect", source })).toEqual({
    ok: false,
    error: "UNSAFE_PATH",
  });
});

it("given a different trusted confirmation when restoring then the wrong copy cannot be installed", async () => {
  const root = temporary();
  const source = legacyMedium(root, await exampleCampaigns(root));
  const destination = join(root, "wrong");
  const result = runRecovery({
    operation: "restore",
    source,
    destination,
    expected: "0".repeat(64),
  });
  expect(result).toEqual({ ok: false, error: "CONFIRMATION" });
  expect(existsSync(destination)).toBe(false);
});

it("given uncommitted artifacts when taking a backup then only declared campaign history survives", async () => {
  const root = temporary();
  const source = await exampleCampaigns(root);
  const before = snapshot(source);
  writeFileSync(join(source, ".env"), "unused setting");
  writeFileSync(
    join(source, "village/campaigns/78/blocks/0000000000000000.json.gz"),
    "not committed",
  );
  writeFileSync(join(source, "village/campaigns/78/revisions/3.manifest.json"), "orphan");
  const destination = join(root, "backup");
  success(runRecovery({ operation: "backup", source, destination }));
  expect(snapshot(join(destination, "data"))).toEqual(before);
});

it("given an altered draw record when replaying an otherwise valid log then the backup fails closed", async () => {
  const root = temporary();
  const source = await exampleCampaigns(root);
  const file = join(source, "campaigns/78/slices/1.jsonl");
  writeFileSync(file, readFileSync(file, "utf8").replace('"value":3141', '"value":3140'));
  expect(runRecovery({ operation: "inspect", source })).toEqual({ ok: false, error: "HISTORY" });
});
