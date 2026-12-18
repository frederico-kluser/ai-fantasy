/** Case receipt checks for the frozen legacy reference. */
import { resolve } from "node:path";
import { isDeepStrictEqual } from "node:util";

import { loadPresets, type Presets } from "@ai-fantasy/engine";

import type {
  LegacyDiagnostic,
  LegacyManifest,
  LegacyManifestCase,
  LegacyReceiptFile,
  LegacySessionReceipt,
} from "./legacy-model.ts";
import { parseReceiptBytes, readBytes, sha256 } from "./legacy-io.ts";
import { openLegacySession } from "./legacy-read.ts";

function differingStep(actual: readonly string[], expected: readonly string[]): number | undefined {
  const length = Math.max(actual.length, expected.length);
  for (let index = 0; index < length; index += 1) {
    if (actual[index] !== expected[index]) {
      return index + 1;
    }
  }
  return undefined;
}

function compareReceipt(
  actual: LegacySessionReceipt,
  expected: LegacySessionReceipt,
): LegacyDiagnostic | undefined {
  const step = differingStep(actual.receipts.stepHashes, expected.receipts.stepHashes);
  if (step !== undefined) {
    return {
      code: "HASH_MISMATCH",
      step,
      expected: expected.receipts.stepHashes[step - 1],
      actual: actual.receipts.stepHashes[step - 1],
      message: `Erro: o hash divergiu no passo ${String(step)} — Solução: preserve a referência e identifique a primeira entrada divergente.`,
    };
  }
  if (isDeepStrictEqual(actual, expected)) {
    return undefined;
  }
  return {
    code: "RECEIPT_MISMATCH",
    message:
      "Erro: o recibo repetido diverge do congelado — Solução: preserve a referência e localize a primeira diferença.",
  };
}

function receiptMetadataProblems(
  entry: LegacyManifestCase,
  file: LegacyReceiptFile,
): LegacyDiagnostic[] {
  const fromReceipt = {
    case: file.case,
    reader: file.reader,
    version: file.receipt.version,
    seeds: file.receipt.seeds,
    steps: file.receipt.steps,
    finalTick: file.receipt.finalTick,
  };
  const fromManifest = {
    case: entry.id,
    reader: entry.reader,
    version: entry.version,
    seeds: entry.seeds,
    steps: entry.steps,
    finalTick: entry.finalTick,
  };
  return isDeepStrictEqual(fromReceipt, fromManifest)
    ? []
    : [
        {
          code: "RECEIPT_MISMATCH",
          field: "case",
          message:
            "Erro: o recibo não coincide com o resumo do manifesto — Solução: preserve o manifesto e os recibos.",
        },
      ];
}

function supportedCaseProblems(
  entry: LegacyManifestCase,
  file: LegacyReceiptFile,
  opened: ReturnType<typeof openLegacySession>,
): LegacyDiagnostic[] {
  if (!opened.ok) {
    return [{ ...opened.error, path: entry.fixture }];
  }
  const problem = compareReceipt(opened.value, file.receipt);
  return problem === undefined ? [] : [{ ...problem, path: entry.fixture }];
}

function refusalMismatch(
  entry: LegacyManifestCase,
  error: LegacyDiagnostic,
  refusal: NonNullable<LegacyManifestCase["refusal"]>,
): LegacyDiagnostic[] {
  const observed = { code: error.code, recorded: error.recorded, current: error.current };
  return isDeepStrictEqual(observed, refusal)
    ? []
    : [
        {
          code: "REFUSAL_MISMATCH",
          path: entry.fixture,
          expected: refusal.recorded,
          actual: String(error.recorded),
          message:
            "Erro: o diagnóstico de versão diverge do congelado — Solução: preserve o original e confira a versão do leitor.",
        },
      ];
}

function unsupportedCaseProblems(
  entry: LegacyManifestCase,
  opened: ReturnType<typeof openLegacySession>,
): LegacyDiagnostic[] {
  if (opened.ok) {
    return [
      {
        code: "UNEXPECTED_ACCEPT",
        path: entry.fixture,
        message: "the unsupported version was read",
      },
    ];
  }
  const refusal = entry.refusal;
  if (refusal === undefined) {
    return [
      {
        code: "REFUSAL_MISSING",
        path: entry.fixture,
        message: "unsupported case without expected refusal",
      },
    ];
  }
  return refusalMismatch(entry, opened.error, refusal);
}

function openedProblems(
  entry: LegacyManifestCase,
  file: LegacyReceiptFile,
  opened: ReturnType<typeof openLegacySession>,
): LegacyDiagnostic[] {
  return entry.supported
    ? supportedCaseProblems(entry, file, opened)
    : unsupportedCaseProblems(entry, opened);
}

function checkedFixture(
  root: string,
  entry: LegacyManifestCase,
): { readonly bytes: Buffer | undefined; readonly problems: LegacyDiagnostic[] } {
  const fixture = readBytes(resolve(root, entry.fixture));
  if (fixture === undefined) {
    return {
      bytes: undefined,
      problems: [{ code: "INVENTORY_READ", path: entry.fixture, message: "fixture is missing" }],
    };
  }
  if (sha256(fixture) !== entry.fixtureSha256) {
    return {
      bytes: undefined,
      problems: [
        {
          code: "FIXTURE_HASH",
          path: entry.fixture,
          message: "fixture digest differs from the manifest",
        },
      ],
    };
  }
  return { bytes: fixture, problems: [] };
}

function checkedReceipt(
  root: string,
  entry: LegacyManifestCase,
): { readonly file: LegacyReceiptFile | undefined; readonly problems: LegacyDiagnostic[] } {
  const receiptBytes = readBytes(resolve(root, entry.receipt));
  if (receiptBytes === undefined) {
    return {
      file: undefined,
      problems: [{ code: "INVENTORY_READ", path: entry.receipt, message: "receipt is missing" }],
    };
  }
  if (sha256(receiptBytes) !== entry.receiptSha256) {
    return {
      file: undefined,
      problems: [
        {
          code: "RECEIPT_HASH",
          path: entry.receipt,
          message: "receipt digest differs from the manifest",
        },
      ],
    };
  }
  const parsed = parseReceiptBytes(entry, receiptBytes);
  return parsed.ok
    ? { file: parsed.value, problems: [] }
    : { file: undefined, problems: [parsed.error] };
}

function fixturePreserved(
  root: string,
  entry: LegacyManifestCase,
  problems: LegacyDiagnostic[],
): LegacyDiagnostic[] {
  const after = readBytes(resolve(root, entry.fixture));
  if (after === undefined || sha256(after) !== entry.fixtureSha256) {
    problems.push({
      code: "FIXTURE_CHANGED",
      path: entry.fixture,
      message: "the reader changed the fixture",
    });
  }
  return problems;
}

function caseProblems(
  root: string,
  presets: Presets,
  entry: LegacyManifestCase,
): LegacyDiagnostic[] {
  const fixture = checkedFixture(root, entry);
  if (fixture.bytes === undefined) {
    return fixture.problems;
  }
  const receipt = checkedReceipt(root, entry);
  if (receipt.file === undefined) {
    return receipt.problems;
  }
  const metadata = receiptMetadataProblems(entry, receipt.file);
  if (metadata.length > 0) {
    return metadata;
  }
  const opened = openLegacySession(presets, fixture.bytes.toString("utf8"));
  return fixturePreserved(root, entry, openedProblems(entry, receipt.file, opened));
}

/** Checks the fixture, the frozen receipt and the replay of every case. */
export function caseProblemsAll(root: string, manifest: LegacyManifest): LegacyDiagnostic[] {
  const loaded = loadPresets();
  if (!loaded.ok) {
    return [
      {
        code: "PRESETS_UNAVAILABLE",
        message:
          "Erro: não foi possível carregar os catálogos — Solução: preserve a versão de referência.",
      },
    ];
  }
  return manifest.cases.flatMap((entry) => caseProblems(root, loaded.value, entry));
}
