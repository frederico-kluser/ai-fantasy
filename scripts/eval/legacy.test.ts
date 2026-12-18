import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

import { loadPresets } from "@ai-fantasy/engine";
import { describe, expect, it } from "vitest";

import { openLegacySession, openLegacySessionFile, readLegacyGolden } from "./legacy-read.ts";
import { readLegacyManifest, readLegacyReceipt, verifyLegacyReference } from "./legacy-verify.ts";
import { valueOf } from "./run.ts";

const ROOT = process.cwd();
const presets = valueOf(loadPresets(), "catálogos");
const sha256 = (data: string | Buffer) => createHash("sha256").update(data).digest("hex");

function required<T>(value: T | undefined): T {
  assert(value !== undefined, "missing legacy reference data");
  return value;
}

function caseOf(id: string) {
  return required(readLegacyManifest(ROOT).cases.find(({ id: caseId }) => caseId === id));
}

function fixturePath(id: string): string {
  return resolve(ROOT, caseOf(id).fixture);
}

describe("legacy conversation reference (BASE-02)", () => {
  it("given the frozen manifest when verifying the reference then every supported reader repeats its receipts", () => {
    expect(verifyLegacyReference(ROOT)).toStrictEqual({
      ok: true,
      cases: 5,
      goldenFiles: 20,
      inventoryFiles: 53,
      diagnostics: [],
    });
  });

  it("given the frozen manifest when reading it then versions, eight streams, controls and metrics are distinct", () => {
    const manifest = readLegacyManifest(ROOT);
    expect({
      engineVersion: manifest.reference.engineVersion,
      presetsVersion: manifest.reference.presetsVersion,
      sessionFormatVersion: manifest.reference.sessionFormatVersion,
      campaignFormatVersion: manifest.reference.campaignFormatVersion,
      presentationFormatVersion: manifest.reference.presentationFormatVersion,
      tickSeconds: manifest.reference.clock.tickSeconds,
      streams: manifest.reference.streams,
      controls: manifest.controls.map(({ id }) => id),
      metrics: manifest.exploratoryMetrics.map(({ id }) => id),
      themes: [...new Set(manifest.cases.flatMap(({ themes }) => themes))].sort(),
    }).toStrictEqual({
      engineVersion: "0.12.0",
      presetsVersion: "0.1.0",
      sessionFormatVersion: 1,
      campaignFormatVersion: 1,
      presentationFormatVersion: 1,
      tickSeconds: 5,
      streams: [
        "generation",
        "setup",
        "turn",
        "choice",
        "signal",
        "perception",
        "resolution",
        "leave",
      ],
      controls: ["golden-scenes", "session-cases"],
      metrics: ["social-observation", "social-benchmark", "decision-reference", "human-rubric"],
      themes: [
        "manual",
        "perspective",
        "previous-reader",
        "promise",
        "recorded",
        "retraction",
        "secret",
        "version",
      ],
    });
  });

  it("given the recorded manual session when opening it twice then the typed commands and receipts repeat exactly", () => {
    const text = readFileSync(fixturePath("manual"), "utf8");
    const first = valueOf(openLegacySession(presets, text), "manual session");
    const second = valueOf(openLegacySession(presets, text), "repeated manual session");

    expect({ second, frozen: readLegacyReceipt(ROOT, "manual").receipt }).toStrictEqual({
      second: first,
      frozen: first,
    });
  });

  it("given the secret heard in parts when reading the frozen copies then direct, told and fragment perspectives survive", () => {
    const copies = readLegacyReceipt(ROOT, "secret-parts").receipt.receipts.privateCopies;
    expect(
      copies.map(({ memories }) => memories.find(({ fact }) => fact === 0)?.perspective),
    ).toStrictEqual(["DIRECT", "TOLD", undefined]);
    expect(
      copies.map(({ memories }) => memories.find(({ fact }) => fact === 1)?.perspective),
    ).toStrictEqual(["DIRECT", "DIRECT", "FRAGMENT"]);
  });

  it("given the retraction case when reading the frozen copies then only the listener who heard the correction revises it", () => {
    const { receipt } = readLegacyReceipt(ROOT, "retraction");
    expect(
      receipt.receipts.privateCopies.map(
        ({ memories }) => memories.find(({ fact }) => fact === 0)?.belief?.evidence[0]?.version,
      ),
    ).toStrictEqual([undefined, 2, 1]);
  });

  it("given the promise case when reading the frozen copies then both parties retain the active promise", () => {
    const { receipt } = readLegacyReceipt(ROOT, "promise");
    expect(
      receipt.receipts.commitments.map(({ commitments }) =>
        commitments.map(({ status }) => status),
      ),
    ).toStrictEqual([["ACTIVE"], ["ACTIVE"], []]);
  });

  it("given the previous-version recording when opening it then the reader refuses with ENGINE_VERSION and preserves the file", () => {
    const path = fixturePath("previous-version-0.2.0");
    const before = sha256(readFileSync(path));

    expect(openLegacySessionFile(presets, path)).toMatchObject({
      ok: false,
      error: { code: "ENGINE_VERSION", recorded: "0.2.0", current: "0.12.0" },
    });
    expect(sha256(readFileSync(path))).toBe(before);
  });

  it("given the old recording with swapped seeds and unknown version when reopening it then the version is refused before changing the file", () => {
    const path = fixturePath("previous-version-0.2.0");
    const before = sha256(readFileSync(path));
    const old = readFileSync(path, "utf8");
    const swapped = old
      .replace('"castSeed":11,"sceneSeed":23', '"castSeed":23,"sceneSeed":11')
      .replace('"engineVersion":"0.2.0"', '"engineVersion":"9.9.9"');

    expect(openLegacySession(presets, swapped)).toMatchObject({
      ok: false,
      error: { code: "ENGINE_VERSION", recorded: "9.9.9", current: "0.12.0" },
    });
    expect(sha256(readFileSync(path))).toBe(before);
  });

  it("given a current recording with its seeds swapped when opening it then it stops with WORLD_MISMATCH without touching the file", () => {
    const path = fixturePath("manual");
    const before = sha256(readFileSync(path));
    const text = readFileSync(path, "utf8").replace(
      '"seeds":{"castSeed":11,"sceneSeed":23}',
      '"seeds":{"castSeed":23,"sceneSeed":11}',
    );

    expect(openLegacySession(presets, text)).toMatchObject({
      ok: false,
      error: { code: "WORLD_MISMATCH" },
    });
    expect(sha256(readFileSync(path))).toBe(before);
  });

  it("given every golden transcript when reading its receipts then versions and hashes match the frozen inventory", () => {
    const goldens = readLegacyManifest(ROOT).inventory.filter(
      ({ kind }) => kind === "golden-transcript",
    );

    expect(
      goldens.map((entry) => ({
        path: entry.path,
        receipt: valueOf(
          readLegacyGolden(readFileSync(resolve(ROOT, entry.path), "utf8")),
          entry.path,
        ),
      })),
    ).toStrictEqual(goldens.map((entry) => ({ path: entry.path, receipt: entry.golden })));
  });
});
