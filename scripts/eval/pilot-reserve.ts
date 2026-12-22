/** Allocation and chronology only. This module cannot generate or simulate a population. */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { parseBudgetSheet } from "./village-performance.ts";
import { isDeepStrictEqual } from "node:util";
import { hashState } from "@ai-fantasy/engine";
import { z } from "zod";
import { profile, reserveBlocks } from "./pilot-plan.ts";

const sha = z.string().regex(/^[a-f0-9]{64}$/);
const utc = z.iso.datetime({ precision: 3 });
const freeze = z.strictObject({
  protocol: z.literal("village-performance-v2"),
  reserveId: z.literal("vil-05-m1-v1"),
  planHash: sha,
  budgetHash: sha,
  evidenceHash: sha,
  frozenAt: utc,
  reviewedAt: utc,
});
const receipt = freeze.extend({ openedAt: utc });

/** Verify one proposed entry against the previously committed registration and the access log. */
export function accessReceipt(registration: unknown, input: unknown, previous: unknown) {
  const committed = freeze.parse(registration);
  const parsed = receipt.parse(input);
  const history = z.array(z.string()).parse(previous);
  const { openedAt, ...copy } = parsed;
  if (history.includes(parsed.reserveId) || !isDeepStrictEqual(committed, copy))
    throw new Error("RESERVE");
  if (copy.frozenAt > copy.reviewedAt || copy.reviewedAt >= openedAt) throw new Error("CHRONOLOGY");
  return parsed;
}

const modes = [
  "CONTINUOUS",
  "PUBLISH",
  "REOPEN",
  "DIAGNOSTIC",
  "DECADE_VIEW",
  "FAILED_READER",
] as const;
const rank = (mode: string) => hashState({ seed: 25079, mode });

/** Randomized base order, rotation per repetition and an opposite order at the second bound. */
export function confirmationPlan() {
  const cells = reserveBlocks().filter(
    (row) => row.population !== 200 && row.density === "ROUTINE",
  );
  const sorted = [...modes].sort((a, b) => (rank(a) < rank(b) ? -1 : Number(rank(a) > rank(b))));
  return Array.from({ length: profile.repeats }, (_, r) => {
    const order = [...sorted.slice(r), ...sorted.slice(0, r)];
    const bounds = r % 2 === 0 ? cells : cells.toReversed();
    return bounds.flatMap((cell, i) => {
      const sweep = i === 0 ? order : order.toReversed();
      return sweep.map((mode) => ({
        id: `H${cell.key.low}-R${r + 1}-${mode}`,
        round: r + 1,
        cell,
        mode,
      }));
    });
  }).flat();
}

if (import.meta.main) process.stdout.write(JSON.stringify(confirmationPlan()) + "\n");

function fingerprint(bytes: string) {
  return createHash("sha256").update(bytes, "utf8").digest("hex");
}

function verified(path: string, digest: string) {
  const text = readFileSync(new URL("../../" + path, import.meta.url), "utf8");
  if (fingerprint(text) !== digest) throw new Error("DOCUMENT");
  return text;
}

const allocation = z.object({
  protocol: z.literal("village-performance-v2"),
  reserveId: z.literal("vil-05-m1-v1"),
  allocationHash: sha,
  attempts: z.literal(60),
  evidenceHash: sha,
});

/** Check the integrated sources and dated budget without generating any reserve trajectory. */
export function verifyReservation(registration: unknown) {
  const entry = freeze.parse(registration);
  const folder = "eval/village/performance/";
  const plan = verified(folder + "reservation-plan-v2.json", entry.planHash);
  const sheet = verified(folder + "budget-sheet.json", entry.budgetHash);
  verified("docs/evaluation/2026-12-22-vil-03-village-pilot.md", entry.evidenceHash);
  const data = allocation.parse(JSON.parse(plan));
  if (data.evidenceHash !== entry.evidenceHash || entry.frozenAt > entry.reviewedAt)
    throw new Error("REVIEW");
  const spec = parseBudgetSheet(JSON.parse(sheet));
  const match = spec.rows.every(
    ({ frozen }) =>
      frozen?.freezeDate === entry.frozenAt.slice(0, 10) &&
      frozen.reviewDate === entry.reviewedAt.slice(0, 10) &&
      frozen.evidence.endsWith(entry.evidenceHash),
  );
  if (!match || spec.rows.length !== 15) throw new Error("BUDGET");
  const encoded = JSON.stringify(confirmationPlan()) + "\n";
  if (fingerprint(encoded) !== data.allocationHash) throw new Error("ORDER");
  return true;
}
