import { describe, expect, it } from "vitest";
import {
  branchCacheScope,
  branchDrawKey,
  compareVillageBranches,
  forkVillageHistory,
  parseVillageBranch,
} from "./branch.ts";
import { drawAddress, drawVillage } from "./draws.ts";
import {
  emptyStorageIndex,
  must,
  STORAGE_CAMPAIGN,
  storageChain,
  storagePublish,
} from "../../test/support/village-storage.ts";

function fixture() {
  const blocks = storageChain(["before deadline"]);
  const { index, receipt } = storagePublish(emptyStorageIndex(), blocks);
  const cut = { revision: receipt.revision, root: receipt.root, manifest: receipt.manifest };
  const command = {
    campaign: STORAGE_CAMPAIGN,
    ancestor: 0,
    branch: 1,
    cut,
    choices: { low: 7, high: 1 },
    sharedShock: { low: 11, high: 2 },
  };
  return { index, command, cut };
}

describe("village forks", () => {
  it("given a later parent revision when cutting at one then only the confirmed prefix survives", () => {
    const { index, command, cut } = fixture();
    const blocks = storageChain(["later"], { previous: cut.root, revision: 2 });
    const later = storagePublish(index, blocks, "later").index;
    const child = must(forkVillageHistory(later, command));
    expect(child.index).toStrictEqual({ ...index, receipts: [] });
    expect(child.manifest).toMatchObject({ ...command, formatVersion: 1 });
    expect(compareVillageBranches(later, child.index)).toStrictEqual({
      ok: true,
      value: { commonThrough: 1, firstDifference: 2 },
    });
    expect(later.revisions).toHaveLength(2);
  });

  it("given a paired shock when addresses match then only the shock uses the common key", () => {
    const { index, command } = fixture();
    const a = must(forkVillageHistory(index, command)).manifest;
    const b = must(
      forkVillageHistory(index, { ...command, branch: 2, choices: { low: 8, high: 1 } }),
    ).manifest;
    const address = drawAddress({
      domain: "SHARED_SHOCK",
      purpose: 4,
      entity: 1,
      instant: 7,
      cause: 1,
      position: 0,
    });
    const spec = { kind: "UNIFORM", bound: 1000 } as const;
    expect(must(drawVillage(branchDrawKey(a, address.domain), address, spec))).toStrictEqual(
      must(drawVillage(branchDrawKey(b, address.domain), address, spec)),
    );
    expect(branchDrawKey(a, "DIRECT_CHOICE")).not.toEqual(branchDrawKey(b, "DIRECT_CHOICE"));
    expect(branchCacheScope(a)).not.toEqual(branchCacheScope(b));
  });

  it("given a stale cut when forking then the root mismatch is explicit", () => {
    const { index, command, cut } = fixture();
    expect(
      forkVillageHistory(index, { ...command, cut: { ...cut, root: "a".repeat(16) } }),
    ).toEqual({ ok: false, error: { code: "BRANCH_CUT_MISMATCH" } });
  });

  it("given the same branch id in another campaign when forking then a foreign index is refused", () => {
    const { index, command } = fixture();
    expect(forkVillageHistory(index, { ...command, campaign: 8 })).toEqual({
      ok: false,
      error: { code: "BRANCH_CAMPAIGN_MISMATCH" },
    });
  });

  it("given a sealed manifest when the seed changes then reading fails", () => {
    const { index, command } = fixture();
    const { manifest } = must(forkVillageHistory(index, command));
    expect(parseVillageBranch({ ...manifest, choices: { low: 0, high: 1 } }).ok).toBe(false);
  });

  it("given a version or field outside the contract when parsing then the manifest is refused", () => {
    const { index, command } = fixture();
    const { manifest } = must(forkVillageHistory(index, command));
    expect(parseVillageBranch({ ...manifest, formatVersion: 2 }).ok).toBe(false);
    expect(parseVillageBranch({ ...manifest, narration: "free text" }).ok).toBe(false);
  });
});
