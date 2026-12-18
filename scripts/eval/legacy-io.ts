/** File and digest helpers shared by the legacy reference checks. */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

import type { Result } from "@ai-fantasy/engine";

import {
  legacyReceiptFileSchema,
  type LegacyDiagnostic,
  type LegacyManifestCase,
  type LegacyReceiptFile,
} from "./legacy-model.ts";

export function sha256(data: string | Buffer): string {
  return createHash("sha256").update(data).digest("hex");
}

export function readBytes(path: string): Buffer | undefined {
  try {
    return readFileSync(path);
  } catch {
    return undefined;
  }
}

export function parseReceiptBytes(
  entry: LegacyManifestCase,
  bytes: Buffer,
): Result<LegacyReceiptFile, LegacyDiagnostic> {
  let raw: unknown;
  try {
    raw = JSON.parse(bytes.toString("utf8"));
  } catch {
    return {
      ok: false,
      error: { code: "MALFORMED_RECEIPT", path: entry.receipt, message: "not JSON" },
    };
  }
  const parsed = legacyReceiptFileSchema.safeParse(raw);
  if (!parsed.success) {
    return {
      ok: false,
      error: {
        code: "MALFORMED_RECEIPT",
        path: entry.receipt,
        message: parsed.error.issues[0]?.message ?? "invalid receipt",
      },
    };
  }
  return { ok: true, value: parsed.data };
}
