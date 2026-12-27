/** Recompute one row of storage publications of the native engine on the prototype. */
import {
  emptyVillageStorageIndex,
  publishVillageStorageRevision,
  VILLAGE_STORAGE_FORMAT_VERSION,
  VILLAGE_STORAGE_ORIGIN,
  villageStorageManifestSignature,
  type VillageCampaignId,
  type VillageStorageManifest,
  type VillageStorageManifestBody,
} from "@ai-fantasy/engine";
import { itemAt } from "./village-quotas-recipe.ts";

type Words = readonly number[];
/** Operation, campaign, first root and the number of requests. */
const HEADER = 4;
const WIDTH = 8;
const REFUSAL = { MISSING: 3, CONFLICT: 4 } as const;

/** Rows name digests by number. The first root is the origin of the prototype. */
interface Names {
  readonly digestOf: (root: number) => string;
  readonly rootOf: (digest: string | undefined) => number;
}

function namesOf(first: number): Names {
  const digest = (root: number) => root.toString(16).padStart(16, "0");
  return {
    digestOf: (root) => (root === first ? VILLAGE_STORAGE_ORIGIN : digest(root)),
    rootOf: (text = VILLAGE_STORAGE_ORIGIN) =>
      text === VILLAGE_STORAGE_ORIGIN ? first : Number.parseInt(text, 16),
  };
}

/** A list of blocks is one marker block followed by the block that gives the root. */
const markerOf = (list: number) => `b${list.toString(16).padStart(15, "0")}`;

/** `request expected campaign previousRoot revision root askedBlocks presentBlocks`. */
function manifestOf(step: Words, { digestOf }: Names): VillageStorageManifest {
  const word = (index: number) => itemAt(step, index);
  const [previousRoot, root, marker] = [digestOf(word(3)), digestOf(word(5)), markerOf(word(7))];
  const size = { payloadBytes: 1, blockBytes: 1 };
  const body: VillageStorageManifestBody = {
    formatVersion: VILLAGE_STORAGE_FORMAT_VERSION,
    storageClass: "HISTORY",
    campaign: word(2) as VillageCampaignId,
    revision: word(4),
    previousRevision: word(4) - 1,
    previousRoot,
    blocks: [
      { sequence: 0, previous: previousRoot, digest: marker, ...size },
      { sequence: 1, previous: marker, digest: root, ...size },
    ],
    root,
  };
  return { ...body, confirmation: villageStorageManifestSignature(body) };
}

function stepsOf(words: Words): readonly Words[] {
  const start = (index: number) => HEADER + index * WIDTH;
  const steps = Array.from({ length: itemAt(words, 3) }, (_, index) =>
    words.slice(start(index), start(index + 1)),
  );
  if (words.length !== start(steps.length)) throw new Error(`invalid row: ${words.join(" ")}`);
  return steps;
}

/** The values that the native engine must publish, or the code of its refusal. */
export function publishAnswer(words: Words): Words | number {
  const names = namesOf(itemAt(words, 2));
  const lists = new Map<number, readonly string[]>();
  let index = emptyVillageStorageIndex(itemAt(words, 1) as VillageCampaignId);
  const receipts: Words[] = [];
  for (const step of stepsOf(words)) {
    const [asked, root] = [itemAt(step, 6), itemAt(step, 5)];
    const blockDigests = lists.get(asked) ?? [markerOf(asked), names.digestOf(root)];
    lists.set(asked, blockDigests);
    const result = publishVillageStorageRevision({
      index,
      requestKey: String(itemAt(step, 0)),
      request: { expectedRevision: itemAt(step, 1), blockDigests },
      manifest: manifestOf(step, names),
    });
    if (!result.ok) {
      return result.error.code === "BLOCK_MISSING" ? REFUSAL.MISSING : REFUSAL.CONFLICT;
    }
    index = result.value.index;
    const { receipt, reused } = result.value;
    receipts.push([receipt.revision, names.rootOf(receipt.root), Number(reused)]);
  }
  return [index.pointer?.revision ?? 0, names.rootOf(index.pointer?.root), ...receipts.flat()];
}
