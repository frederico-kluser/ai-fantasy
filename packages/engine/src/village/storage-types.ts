/**
 * Public values of the local chunked village storage contract (village.md
 * §4.2, R05, R16, ADR 0045, ARQ-03). Historical blocks and confirmed revision
 * manifests are chained by canonical digest; the atomic index keeps the last
 * complete revision pointer and the publication receipts. Private projections
 * and presentation caches are separate derived layers and never enter this
 * history chain.
 */
import { hashState } from "../session/hash.ts";
import type { VillageCampaignId } from "./checkpoint-types.ts";

/** Version of the chunk document, manifest, index and receipt. */
export const VILLAGE_STORAGE_FORMAT_VERSION = 1;

/** The three storage layers; only `HISTORY` enters the revision chain. */
export const VILLAGE_STORAGE_CLASSES = ["HISTORY", "PROJECTION", "PRESENTATION"] as const;

/** One storage layer of the village. */
export type VillageStorageClass = (typeof VILLAGE_STORAGE_CLASSES)[number];

/** Whether a layer is authoritative, part of history, persistable or disposable. */
export interface VillageStorageClassRule {
  readonly authoritative: boolean;
  readonly inHistory: boolean;
  readonly persistable: boolean;
  readonly disposable: boolean;
}

/** The role of each storage layer, fixed as data. */
export const VILLAGE_STORAGE_CLASS_RULES = {
  HISTORY: { authoritative: true, inHistory: true, persistable: true, disposable: false },
  PROJECTION: { authoritative: false, inHistory: false, persistable: true, disposable: false },
  PRESENTATION: { authoritative: false, inHistory: false, persistable: false, disposable: true },
} as const satisfies Record<VillageStorageClass, VillageStorageClassRule>;

/** Expected failures of the storage codec, index and publication. */
export const VILLAGE_STORAGE_ERROR_CODES = [
  "INVALID_STORAGE_BLOCK",
  "UNSUPPORTED_STORAGE_VERSION",
  "STORAGE_BLOCK_UNCONFIRMED",
  "INVALID_STORAGE_MANIFEST",
  "STORAGE_MANIFEST_UNCONFIRMED",
  "INVALID_STORAGE_INDEX",
  "INVALID_STORAGE_REQUEST",
  "STORAGE_CLASS_REFUSED",
  "BLOCK_MISSING",
  "REVISION_CONFLICT",
  "IDEMPOTENCY_CONFLICT",
] as const;

/** Error code of an expected storage failure. */
export type VillageStorageErrorCode = (typeof VILLAGE_STORAGE_ERROR_CODES)[number];

/** Expected storage failure with the smallest reproducible diagnosis. */
export interface VillageStorageError {
  readonly code: VillageStorageErrorCode;
  readonly field?: string;
  readonly revision?: number;
  readonly block?: number;
  readonly expected?: string;
  readonly actual?: string;
  readonly digest?: string;
  readonly version?: number;
}

/** Canonical chain root before the first block of a campaign history. */
export const VILLAGE_STORAGE_ORIGIN = hashState({
  kind: "village-storage-origin",
  formatVersion: VILLAGE_STORAGE_FORMAT_VERSION,
});

/** One canonical chunk of historical archive content. */
export interface VillageStorageBlockBody {
  readonly formatVersion: number;
  readonly storageClass: VillageStorageClass;
  readonly campaign: VillageCampaignId;
  readonly revision: number;
  readonly sequence: number;
  readonly previous: string;
  /** Opaque canonical history text (UTF-8), never presentation prose. */
  readonly payload: string;
  /** UTF-8 bytes of `payload`, verified by the codec. */
  readonly payloadBytes: number;
}

/** A sealed chunk: body plus its canonical digest. */
export interface VillageStorageBlock extends VillageStorageBlockBody {
  readonly digest: string;
}

/** Values that seal one chunk; the codec derives its size and digest. */
export interface VillageStorageBlockInput {
  readonly campaign: VillageCampaignId;
  readonly revision: number;
  readonly sequence: number;
  readonly previous: string;
  readonly payload: string;
}

/** One block reference inside a revision manifest. */
export interface VillageStorageBlockRef {
  readonly sequence: number;
  readonly previous: string;
  readonly digest: string;
  readonly payloadBytes: number;
  /** UTF-8 bytes of the canonical sealed block document. */
  readonly blockBytes: number;
}

/** A confirmed immutable manifest of the blocks added by one revision. */
export interface VillageStorageManifestBody {
  readonly formatVersion: number;
  readonly storageClass: VillageStorageClass;
  readonly campaign: VillageCampaignId;
  readonly revision: number;
  readonly previousRevision: number;
  readonly previousRoot: string;
  readonly blocks: readonly VillageStorageBlockRef[];
  readonly root: string;
}

/** A manifest with its canonical confirmation. */
export interface VillageStorageManifest extends VillageStorageManifestBody {
  readonly confirmation: string;
}

/** Values that confirm a revision manifest from its sealed blocks. */
export interface VillageStorageManifestInput {
  readonly campaign: VillageCampaignId;
  readonly previousRevision: number;
  readonly previousRoot: string;
  readonly blocks: readonly VillageStorageBlock[];
}

/** The pointer to the last complete revision. */
export interface VillageStoragePointer {
  readonly revision: number;
  readonly root: string;
  readonly manifest: string;
}

/** Summary of one committed revision in the index. */
export interface VillageStorageRevision {
  readonly revision: number;
  readonly previousRevision: number;
  readonly previousRoot: string;
  readonly root: string;
  readonly manifest: string;
  readonly blockCount: number;
  readonly payloadBytes: number;
  readonly blockBytes: number;
}

/** Authorized publication receipt returned on replay and stored in the index. */
export interface VillageStorageReceipt {
  readonly formatVersion: number;
  readonly storageClass: VillageStorageClass;
  readonly campaign: VillageCampaignId;
  readonly revision: number;
  readonly expectedRevision: number;
  readonly root: string;
  readonly manifest: string;
  readonly blockCount: number;
  readonly payloadBytes: number;
  readonly blockBytes: number;
}

/** Receipt stored under the digest of its idempotency key. */
export interface VillageStorageReceiptEntry {
  readonly keyDigest: string;
  readonly fingerprint: string;
  readonly receipt: VillageStorageReceipt;
}

/** Atomic index of a campaign: pointer, revisions and receipts. */
export interface VillageStorageIndex {
  readonly formatVersion: number;
  readonly campaign: VillageCampaignId;
  readonly pointer: VillageStoragePointer | null;
  readonly revisions: readonly VillageStorageRevision[];
  readonly receipts: readonly VillageStorageReceiptEntry[];
}

/** Body of a publication request: the expected revision and ordered block digests. */
export interface VillageStoragePublicationRequest {
  readonly expectedRevision: number;
  readonly blockDigests: readonly string[];
}

/** Values that publish one confirmed manifest into the index. */
export interface VillageStoragePublishInput {
  readonly index: VillageStorageIndex;
  readonly requestKey: string;
  readonly request: VillageStoragePublicationRequest;
  readonly manifest: VillageStorageManifest;
}

/** Result of publishing a revision: the new index, receipt and replay flag. */
export interface VillageStoragePublication {
  readonly index: VillageStorageIndex;
  readonly receipt: VillageStorageReceipt;
  readonly reused: boolean;
}

/** What looking up a publication request found in the index. */
export type VillageStoragePublicationLookup =
  | { readonly status: "FOUND"; readonly receipt: VillageStorageReceipt }
  | { readonly status: "CONFLICT" }
  | { readonly status: "STALE"; readonly error: VillageStorageError }
  | { readonly status: "INVALID"; readonly error: VillageStorageError }
  | { readonly status: "NONE" };
