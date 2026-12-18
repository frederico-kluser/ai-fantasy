/** Inventory and golden receipt checks for the frozen legacy reference. */
import { resolve } from "node:path";
import { isDeepStrictEqual } from "node:util";

import type { LegacyDiagnostic, LegacyGoldenReceipt, LegacyManifest } from "./legacy-model.ts";
import { readBytes, sha256 } from "./legacy-io.ts";
import { readLegacyGolden } from "./legacy-read.ts";

function goldenVersionProblems(
  path: string,
  golden: LegacyGoldenReceipt,
  manifest: LegacyManifest,
): LegacyDiagnostic[] {
  const unsupported = golden.slices.find(
    ({ engineVersion, presetsVersion }) =>
      engineVersion !== manifest.reference.engineVersion ||
      presetsVersion !== manifest.reference.presetsVersion,
  );
  return unsupported === undefined
    ? []
    : [
        {
          code: "ENGINE_VERSION",
          path,
          recorded: unsupported.engineVersion,
          current: manifest.reference.engineVersion,
          message: `Erro: a transcrição usa o motor ${unsupported.engineVersion}, fora da referência ${manifest.reference.engineVersion} — Solução: preserve o arquivo e use o leitor da versão gravada.`,
        },
      ];
}

function goldenMismatch(path: string): LegacyDiagnostic {
  return {
    code: "RECEIPT_MISMATCH",
    path,
    field: "golden",
    message:
      "Erro: o leitor de ouro diverge dos recibos congelados — Solução: preserve a referência e revise a primeira divergência.",
  };
}

function goldenProblems(
  path: string,
  entry: { readonly golden?: LegacyGoldenReceipt | undefined },
  manifest: LegacyManifest,
  bytes: Buffer,
): LegacyDiagnostic[] {
  if (entry.golden === undefined) {
    return [
      { code: "INVENTORY_GOLDEN", path, message: "golden transcript without frozen receipts" },
    ];
  }
  const read = readLegacyGolden(bytes.toString("utf8"));
  if (!read.ok) {
    return [{ ...read.error, path }];
  }
  return isDeepStrictEqual(read.value, entry.golden)
    ? goldenVersionProblems(path, read.value, manifest)
    : [goldenMismatch(path)];
}

function inventoryEntryProblems(
  root: string,
  manifest: LegacyManifest,
  entry: LegacyManifest["inventory"][number],
): LegacyDiagnostic[] {
  const bytes = readBytes(resolve(root, entry.path));
  if (bytes === undefined) {
    return [{ code: "INVENTORY_READ", path: entry.path, message: "file is missing" }];
  }
  if (sha256(bytes) !== entry.sha256) {
    return [
      {
        code: "INVENTORY_HASH",
        path: entry.path,
        message: "file digest differs from the manifest",
      },
    ];
  }
  return entry.kind === "golden-transcript"
    ? goldenProblems(entry.path, entry, manifest, bytes)
    : [];
}

/** Checks every frozen file digest and repeats the golden receipts. */
export function inventoryProblems(root: string, manifest: LegacyManifest): LegacyDiagnostic[] {
  return manifest.inventory.flatMap((entry) => inventoryEntryProblems(root, manifest, entry));
}
