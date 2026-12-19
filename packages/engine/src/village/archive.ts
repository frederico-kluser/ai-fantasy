/**
 * Public entry of the canonical village archive and its versioned projections
 * (ARQ-01). Facts, private news copies, diagnostics and projections are pure
 * value operations; persistence and file I/O belong to the server and to the
 * archive tasks that consume this contract.
 */
export * from "./archive-types.ts";
export {
  consolidateArchiveFact,
  emptyVillageArchive,
  recordArchiveDiagnostic,
} from "./archive-core.ts";
export { recordArchiveNews } from "./archive-news.ts";
export { projectVillageArchive } from "./archive-projection.ts";
export { checkVillageArchive } from "./archive-check.ts";
