/**
 * Canonical signatures of the checkpoint documents (ARQ-02). Each signature is
 * the engine's canonical FNV-1a 64 hash of a domain-tagged body: object key
 * order never changes it, arrays keep their declared order, and a checkpoint,
 * a log segment and a manifest never share a domain tag.
 */
import { hashState } from "../session/hash.ts";
import type {
  VillageCheckpointBody,
  VillageLogSegmentBody,
  VillageManifestBody,
} from "./checkpoint-types.ts";

/** Canonical signature of a checkpoint body, independent of key order. */
export function villageCheckpointSignature(body: VillageCheckpointBody): string {
  return hashState({ kind: "village-checkpoint", body });
}

/** Canonical digest of a log segment body, independent of key order. */
export function villageSegmentDigest(body: VillageLogSegmentBody): string {
  return hashState({ kind: "village-log-segment", body });
}

/** Canonical confirmation of a manifest body, independent of key order. */
export function villageManifestSignature(body: VillageManifestBody): string {
  return hashState({ kind: "village-manifest", body });
}
