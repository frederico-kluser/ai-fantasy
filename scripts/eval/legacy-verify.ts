/** Verification of the frozen conversation reference (BASE-02). */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { isDeepStrictEqual } from "node:util";

import { CAMPAIGN_FORMAT_VERSION, STREAMS, TICK_SECONDS } from "@ai-fantasy/engine";

import { caseProblemsAll } from "./legacy-cases.ts";
import { inventoryProblems } from "./legacy-inventory.ts";
import { parseReceiptBytes, readBytes } from "./legacy-io.ts";
import {
  legacyManifestSchema,
  type LegacyDiagnostic,
  type LegacyManifest,
  type LegacyReceiptFile,
} from "./legacy-model.ts";
import { supportedVersion } from "./legacy-read.ts";

/** The result of verifying the manifest, readers and frozen receipts. */
export interface LegacyVerification {
  readonly ok: boolean;
  readonly cases: number;
  readonly goldenFiles: number;
  readonly inventoryFiles: number;
  readonly diagnostics: readonly LegacyDiagnostic[];
}

/** Reads and validates the executable manifest in eval/legacy/manifest.json. */
export function readLegacyManifest(root: string): LegacyManifest {
  const raw: unknown = JSON.parse(readFileSync(resolve(root, "eval/legacy/manifest.json"), "utf8"));
  return legacyManifestSchema.parse(raw);
}

/** Reads the frozen receipt file of one catalogued case. */
export function readLegacyReceipt(root: string, caseId: string): LegacyReceiptFile {
  const manifest = readLegacyManifest(root);
  const entry = manifest.cases.find(({ id }) => id === caseId);
  if (entry === undefined) {
    throw new Error(
      `Erro: caso ${caseId} ausente no manifesto de eval/legacy — Solução: confira eval/legacy/manifest.json.`,
    );
  }
  const bytes = readBytes(resolve(root, entry.receipt));
  if (bytes === undefined) {
    throw new Error(
      `Erro: recibo ${entry.receipt} não encontrado — Solução: preserve o manifesto e os recibos da referência.`,
    );
  }
  const parsed = parseReceiptBytes(entry, bytes);
  if (!parsed.ok) {
    throw new Error(
      `Erro: recibo ${entry.receipt} inválido (${parsed.error.message}) — Solução: preserve o manifesto e os recibos da referência.`,
    );
  }
  return parsed.value;
}

function referenceProblems(manifest: LegacyManifest): LegacyDiagnostic[] {
  const problems: LegacyDiagnostic[] = [];
  const version = supportedVersion();
  const expect = (field: string, actual: unknown, expected: unknown) => {
    if (!isDeepStrictEqual(actual, expected)) {
      problems.push({
        code: "REFERENCE_MISMATCH",
        field,
        message: `Erro: o manifesto diverge de ${field} — Solução: preserve a versão de referência e regrave com controle explícito.`,
      });
    }
  };
  expect("engineVersion", manifest.reference.engineVersion, version.engineVersion);
  expect("presetsVersion", manifest.reference.presetsVersion, version.presetsVersion);
  expect("sessionFormatVersion", manifest.reference.sessionFormatVersion, version.formatVersion);
  expect(
    "campaignFormatVersion",
    manifest.reference.campaignFormatVersion,
    CAMPAIGN_FORMAT_VERSION,
  );
  expect("streams", manifest.reference.streams, [...STREAMS]);
  expect("tickSeconds", manifest.reference.clock.tickSeconds, TICK_SECONDS);
  return problems;
}

/** Verifies the reference, its readers, the inventory and every frozen receipt. */
export function verifyLegacyReference(root: string): LegacyVerification {
  const manifest = readLegacyManifest(root);
  const diagnostics = [
    ...referenceProblems(manifest),
    ...inventoryProblems(root, manifest),
    ...caseProblemsAll(root, manifest),
  ];
  return {
    ok: diagnostics.length === 0,
    cases: manifest.cases.length,
    goldenFiles: manifest.inventory.filter(({ kind }) => kind === "golden-transcript").length,
    inventoryFiles: manifest.inventory.length,
    diagnostics,
  };
}
