/**
 * ARQ-04. Resume the day-15 checkpoint in just one fork and verify the two
 * private histories in both opening orders, using real temporary files.
 */
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { isDeepStrictEqual } from "node:util";

import {
  VILLAGE_STORAGE_ORIGIN,
  branchCacheScope,
  canonicalize,
  compareVillageBranches,
  createVillageAdvanceState,
  hashState,
  parseVillageCheckpoint,
  sealVillageStorageBlock,
  type VillageAdvanceState,
  type VillageStoragePointer,
} from "@ai-fantasy/engine";

import {
  createVillageBranchStore,
  type VillageBranchStore,
} from "../../apps/server/src/village-branches.ts";
import { createVillageStorageStore } from "../../apps/server/src/village-store.ts";
import {
  CAMPAIGN,
  buildExampleDocuments,
  continueToDay30,
  must,
} from "./village-checkpoints-scenario.ts";

const options = { maxBlockBytes: 1_048_576 };
const requestKey = "publish";
const campaign = CAMPAIGN;

async function prepare(dir: string) {
  const parent = createVillageStorageStore(dir, options);
  const { day15 } = buildExampleDocuments();
  const block = must(
    sealVillageStorageBlock({
      campaign,
      revision: 1,
      sequence: 0,
      previous: VILLAGE_STORAGE_ORIGIN,
      payload: canonicalize(day15),
    }),
  );
  must(await parent.putBlock(campaign, block, canonicalize(block)));
  const { receipt } = must(
    await parent.publishRevision(campaign, requestKey, {
      expectedRevision: 0,
      blockDigests: [block.digest],
    }),
  );
  const cut = { revision: receipt.revision, root: receipt.root, manifest: receipt.manifest };
  const branches = createVillageBranchStore(dir, options);
  const origin = {
    campaign,
    ancestor: 0,
    cut,
    choices: day15.transaction.drawKey,
    sharedShock: { low: 11, high: 2 },
  };
  must(await branches.fork({ ...origin, branch: 1 }));
  must(await branches.fork({ ...origin, branch: 2 }));
  return { parent, branches, cut, bytes: receipt.blockBytes };
}

async function restorePrefix(
  store: VillageBranchStore,
  branch: number,
  cut: VillageStoragePointer,
) {
  const prefix = must(await store.read(campaign, branch, cut.root));
  if (prefix === undefined) throw new Error("missing day-15 block");
  const raw: unknown = JSON.parse(prefix.block.payload);
  const checkpoint = must(parseVillageCheckpoint(raw));
  const { clock, transaction, agenda, counters, paused } = checkpoint;
  return must(createVillageAdvanceState({ instant: clock, transaction, agenda, counters, paused }));
}

function observation(state: VillageAdvanceState) {
  return {
    instant: state.instant,
    balances: state.transaction.balances.map((balance) => balance.amount),
    hash: hashState(state),
  };
}

async function advanceSecond(store: VillageBranchStore, cut: VillageStoragePointer) {
  const state = await restorePrefix(store, 2, cut);
  const later = continueToDay30(state);
  const block = must(
    sealVillageStorageBlock({
      campaign,
      previous: cut.root,
      sequence: 0,
      revision: 2,
      payload: canonicalize(later),
    }),
  );
  const { receipt } = must(
    await store.append({ campaign, branch: 2, requestKey, blocks: [block] }),
  );
  return { later, receipt, before: observation(state) };
}

async function reopen(dir: string) {
  const reverse = createVillageBranchStore(dir, options);
  const second = must(await reverse.open(campaign, 2));
  const first = must(await reverse.open(campaign, 1));
  const forward = createVillageBranchStore(dir, options);
  const one = must(await forward.open(campaign, 1));
  const two = must(await forward.open(campaign, 2));
  return {
    first,
    second,
    reverseOrderMatches: isDeepStrictEqual(first, one) && isDeepStrictEqual(second, two),
  };
}

async function run(dir: string) {
  const { parent, branches, cut, bytes } = await prepare(dir);
  const { later, receipt, before } = await advanceSecond(branches, cut);
  const { first, second, reverseOrderMatches } = await reopen(dir);
  const reader = createVillageBranchStore(dir, options);
  const resumed = await restorePrefix(reader, 1, cut);
  const privateBlock = must(await reader.read(campaign, 2, receipt.root));
  const hidden = must(await reader.read(campaign, 1, receipt.root));
  const source = must(await parent.readIndex(campaign));
  return {
    cut,
    before,
    first: observation(resumed),
    second: observation(later),
    comparison: must(compareVillageBranches(first.index, second.index)),
    reverseOrderMatches,
    parentUnchanged: isDeepStrictEqual(source.pointer, cut),
    privateBytesVerified:
      hidden === undefined && privateBlock?.block.payload === canonicalize(later),
    distinctCaches: branchCacheScope(first.manifest) !== branchCacheScope(second.manifest),
    blockBytes: { common: bytes, suffix: receipt.blockBytes },
  };
}

/** Evaluate only synthetic documents and clean up this run's own temporary directory. */
export async function observeVillageBranches() {
  const dir = await mkdtemp(join(tmpdir(), "ai-fantasy-branches-"));
  try {
    return await run(dir);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}

if (import.meta.main) console.log(JSON.stringify(await observeVillageBranches(), null, 2));
