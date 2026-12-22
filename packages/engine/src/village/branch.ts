/**
 * Village forks (ARQ-04, ADR 0047). The branch identity belongs to storage and
 * caches. It never changes an entity, a causal address or a campaign block.
 */
import { z } from "zod";

import { err, ok, type Result } from "../domain/result.ts";
import { hashState } from "../session/hash.ts";
import type { VillageCampaignId } from "./checkpoint-types.ts";
import type { DrawDomain, DrawKey } from "./draws.ts";
import { parseVillageStorageIndex } from "./storage-schema.ts";
import type { VillageStorageError, VillageStorageIndex } from "./storage-types.ts";

const word = z.int().min(0).max(0xffff_ffff);
const key = z.strictObject({ low: word, high: word });
const digest = z.string().regex(/^[0-9a-f]{16}$/);
const cut = z.strictObject({ revision: z.int().positive(), root: digest, manifest: digest });
const command = z.strictObject({
  campaign: z
    .int()
    .nonnegative()
    .transform((value) => value as VillageCampaignId),
  ancestor: z.int().nonnegative(),
  branch: z.int().positive(),
  cut,
  choices: key,
  sharedShock: key.nullable(),
});
const sealed = command.extend({ formatVersion: z.literal(1), confirmation: digest });

/** Source 0 is the campaign. Positive sources name already confirmed forks. */
export type VillageForkCommand = Readonly<z.output<typeof command>>;
/** Persisted origin and explicit seed policy of a branch. */
export type VillageBranchManifest = Readonly<z.output<typeof sealed>>;
/** A branch carries an origin plus the current local publication index. */
export interface VillageBranch {
  readonly manifest: VillageBranchManifest;
  readonly index: VillageStorageIndex;
}

/** Expected failures of validation, comparison or creation. */
export type VillageBranchError =
  | VillageStorageError
  | { readonly code: "INVALID_BRANCH" | "BRANCH_CUT_MISMATCH" | "BRANCH_CAMPAIGN_MISMATCH" };

/** First different revision, or null when the two histories have identical confirmed bytes. */
export interface VillageBranchComparison {
  readonly commonThrough: number;
  readonly firstDifference: number | null;
}

/** Validate the command before using a campaign or branch as a path component. */
export function parseVillageForkCommand(
  raw: unknown,
): Result<VillageForkCommand, VillageBranchError> {
  const parsed = command.safeParse(raw);
  if (!parsed.success || parsed.data.ancestor === parsed.data.branch) {
    return err({ code: "INVALID_BRANCH" });
  }
  return ok(parsed.data);
}

function confirmationOf(body: Omit<VillageBranchManifest, "confirmation">): string {
  return hashState({ kind: "village-branch", body });
}

function seal(input: VillageForkCommand): VillageBranchManifest {
  const body = { ...input, formatVersion: 1 as const };
  return { ...body, confirmation: confirmationOf(body) };
}

/** Check version, key ranges, identity, cut and confirmation without reading a file. */
export function parseVillageBranch(
  raw: unknown,
): Result<VillageBranchManifest, VillageBranchError> {
  const parsed = sealed.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_BRANCH" });
  const { confirmation, ...body } = parsed.data;
  if (body.branch === body.ancestor || confirmationOf(body) !== confirmation) {
    return err({ code: "INVALID_BRANCH" });
  }
  return ok(parsed.data);
}

/** Validate a pinned prefix against the source or a reopened local history. */
export function checkVillageBranchCut(
  index: VillageStorageIndex,
  input: VillageForkCommand,
): Result<VillageStorageIndex, VillageBranchError> {
  if (index.campaign !== input.campaign) return err({ code: "BRANCH_CAMPAIGN_MISMATCH" });
  const at = index.revisions[input.cut.revision - 1];
  if (at?.manifest !== input.cut.manifest || at.root !== input.cut.root) {
    return err({ code: "BRANCH_CUT_MISMATCH" });
  }
  return ok(index);
}

/** Fork at a confirmed revision. Never inherit a source receipt, mutable object or suffix. */
export function forkVillageHistory(
  source: unknown,
  raw: unknown,
): Result<VillageBranch, VillageBranchError> {
  const parsed = parseVillageForkCommand(raw);
  if (!parsed.ok) return parsed;
  const index = parseVillageStorageIndex(source);
  if (!index.ok) return index;
  const prefix = checkVillageBranchCut(index.value, parsed.value);
  if (!prefix.ok) return prefix;
  const pointer = { ...parsed.value.cut };
  const revisions = index.value.revisions.slice(0, pointer.revision);
  return ok({
    manifest: seal(parsed.value),
    index: { ...index.value, pointer, revisions, receipts: [] },
  });
}

/** Namespace for a full cache key, which must also include revision, observer and query. */
export function branchCacheScope(manifest: VillageBranchManifest): string {
  return [manifest.campaign, manifest.branch, manifest.confirmation].join(":");
}

/** Only an explicitly paired external shock uses the experimental key. */
export function branchDrawKey(manifest: VillageBranchManifest, domain: DrawDomain): DrawKey {
  return domain === "SHARED_SHOCK" && manifest.sharedShock !== null
    ? manifest.sharedShock
    : manifest.choices;
}

/** Compare confirmed revision sequences, ignoring request keys and uncommitted blocks. */
export function compareVillageBranches(
  left: unknown,
  right: unknown,
): Result<VillageBranchComparison, VillageBranchError> {
  const a = parseVillageStorageIndex(left);
  if (!a.ok) return a;
  const b = parseVillageStorageIndex(right);
  if (!b.ok) return b;
  if (a.value.campaign !== b.value.campaign) return err({ code: "BRANCH_CAMPAIGN_MISMATCH" });
  let commonThrough = 0;
  for (const item of a.value.revisions) {
    const other = b.value.revisions[commonThrough];
    if (other?.manifest !== item.manifest || other.root !== item.root) break;
    commonThrough += 1;
  }
  const longest = Math.max(a.value.revisions.length, b.value.revisions.length);
  return ok({
    commonThrough,
    firstDifference: commonThrough === longest ? null : commonThrough + 1,
  });
}
