/** Confirm an ARQ-04 common prefix and seal the day-15 continuation of either branch. */
import { isDeepStrictEqual } from "node:util";
import { z } from "zod";
import {
  VILLAGE_STORAGE_ORIGIN,
  canonicalize,
  checkVillageBranchCut,
  confirmVillageStorageManifest,
  emptyVillageStorageIndex,
  forkVillageHistory,
  parseVillageBranch,
  parseVillageStorageBlock,
  parseVillageStorageIndex,
  publishVillageStorageRevision,
  sealVillageStorageBlock,
  type DrawKey,
  type VillageStorageIndex,
  type VillageBranch,
} from "@ai-fantasy/engine";
import { CAMPAIGN } from "./village-checkpoints-scenario.ts";
import { must } from "./village-encounter-fixtures.ts";

const envelope = z.strictObject({
  formatVersion: z.literal(1),
  manifest: z.unknown(),
  index: z.unknown(),
  block: z.unknown(),
});

function publish(index: VillageStorageIndex, value: unknown) {
  const previousRevision = index.pointer?.revision ?? 0;
  const previousRoot = index.pointer?.root ?? VILLAGE_STORAGE_ORIGIN;
  const campaign = index.campaign;
  const block = must(
    sealVillageStorageBlock({
      campaign,
      revision: previousRevision + 1,
      sequence: 0,
      previous: previousRoot,
      payload: canonicalize(value),
    }),
  );
  const manifest = must(
    confirmVillageStorageManifest({ campaign, previousRoot, previousRevision, blocks: [block] }),
  );
  const transaction = must(
    publishVillageStorageRevision({
      index,
      requestKey: "month-" + String(previousRevision + 1),
      manifest,
      request: { expectedRevision: previousRevision, blockDigests: [block.digest] },
    }),
  );
  return { index: transaction.index, block };
}

/** Fix the cut before the changed salary order, retaining the same draw key in both arms. */
export function birthOfBranch(prefix: unknown, late: boolean, choices: DrawKey): VillageBranch {
  const source = publish(emptyVillageStorageIndex(CAMPAIGN), prefix);
  return must(
    forkVillageHistory(source.index, {
      campaign: CAMPAIGN,
      ancestor: 0,
      branch: late ? 2 : 1,
      cut: source.index.pointer,
      choices,
      sharedShock: { low: 11, high: 2 },
    }),
  );
}

/** A snapshot is portable text. The historical index alone has no authority to supply a payload. */
export function saveMonth(branch: VillageBranch, state: unknown) {
  const revision = publish(branch.index, state);
  const snapshot = canonicalize({ formatVersion: 1, manifest: branch.manifest, ...revision });
  return { snapshot, index: revision.index };
}

function checkedSnapshot(text: string) {
  const raw: unknown = JSON.parse(text);
  const doc = envelope.parse(raw);
  const manifest = must(parseVillageBranch(doc.manifest));
  const index = must(parseVillageStorageIndex(doc.index));
  const block = must(parseVillageStorageBlock(doc.block));
  must(checkVillageBranchCut(index, manifest));
  if (index.pointer?.revision !== 2 || manifest.cut.revision !== 1)
    throw new Error("wrong month cut");
  if (block.digest !== index.pointer.root || block.previous !== manifest.cut.root)
    throw new Error("wrong branch payload");
  if (block.revision !== 2 || block.campaign !== index.campaign)
    throw new Error("wrong month block");
  const value: unknown = JSON.parse(block.payload);
  return { value, manifest, index };
}

/** Structural and integrity check before the stricter experiment-specific replay check. */
export function verifySnapshot(text: string): boolean {
  try {
    checkedSnapshot(text);
    return true;
  } catch {
    return false;
  }
}

function confirmed<T>(input: unknown, expected: T): input is T {
  return isDeepStrictEqual(input, expected);
}

/** Restore only the newly parsed value after comparing it to a separately replayed prefix. */
export function reopenMonth<T>(text: string, branch: VillageBranch, replay: T): T {
  const restored = checkedSnapshot(text);
  if (!isDeepStrictEqual(restored.manifest, branch.manifest)) throw new Error("unexpected branch");
  if (!confirmed(restored.value, replay)) throw new Error("day 15 does not reproduce");
  return restored.value;
}
