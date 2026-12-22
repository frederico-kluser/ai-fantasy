/**
 * Public values of the canonical village archive and its versioned projections
 * (village.md §3.5, §5 and §6; ADR 0039, ARQ-01). A fact is a consolidated
 * occurrence with authorship, participants, causes and per-field provenance:
 * origin, subject, cause, read rights and visibility instant. News records keep
 * occurrence, perception, receipt, alleged version and lineage apart. Every
 * reference is a stable integer id of an already consolidated record; the
 * engine only stores integers and closed vocabulary names, never free prose.
 */
import type { Instant } from "./calendar.ts";
import type { HouseholdId, ResidentId, VillageFactId, VillagePlaceId } from "./ids.ts";

/** Version of the canonical archive document. */
export const ARCHIVE_FORMAT_VERSION = 1;

/** Version of the authorized projection document. */
export const ARCHIVE_PROJECTION_VERSION = 1;

/** Where a field or an alleged news version came from. */
export const ARCHIVE_ORIGINS = [
  "DIRECT_HISTORY",
  "RECONSTRUCTED",
  "PRESENTATION_HYPOTHESIS",
] as const;

/** Origin classification of an archived field. */
export type ArchiveOrigin = (typeof ARCHIVE_ORIGINS)[number];

/** Closed vocabulary of consolidated occurrences. */
export const ARCHIVE_FACT_KINDS = [
  "OCCURRENCE",
  "SALE",
  "PAYMENT",
  "DELIVERY",
  "BIRTH",
  "DEATH",
  "SPEECH",
  "OBSERVATION",
] as const;

/** Kind of a consolidated occurrence. */
export type ArchiveFactKind = (typeof ARCHIVE_FACT_KINDS)[number];

/** Closed vocabulary of per-field attributes. */
export const ARCHIVE_ATTRIBUTES = [
  "AMOUNT",
  "COUNT",
  "FLAG",
  "TERM",
  "VALUE",
  "DEATH_NOTICE",
] as const;

/** Attribute name of one archived field. */
export type ArchiveAttribute = (typeof ARCHIVE_ATTRIBUTES)[number];

/** Writing authorities of village.md §4.1 that may consolidate a fact. */
export const ARCHIVE_AUTHORITIES = [
  "FOUNDATION",
  "FIXED_ENTRY",
  "ENGINE",
  "RECONSTRUCTION",
] as const;

/** Writing authority that produced a fact. */
export type ArchiveAuthority = (typeof ARCHIVE_AUTHORITIES)[number];

/** How an observer perceived the occurrence behind a news copy. */
export const ARCHIVE_PERSPECTIVES = ["DIRECT", "SEEN", "FRAGMENT", "TOLD"] as const;

/** Perception mode of a news record. */
export type ArchivePerspective = (typeof ARCHIVE_PERSPECTIVES)[number];

/** Expected failures of the archive operations, as values. */
export const ARCHIVE_ERROR_CODES = [
  "INVALID_ARCHIVE",
  "UNSUPPORTED_ARCHIVE_VERSION",
  "INVALID_FACT",
  "INVALID_FIELD",
  "INVALID_NEWS",
  "INVALID_READ",
  "INVALID_DIAGNOSTIC",
  "FUTURE_REFERENCE",
  "DUPLICATE_REFERENCE",
  "PROHIBITED_COPY",
  "ARCHIVE_EXHAUSTED",
] as const;

/** Error code of an expected archive failure. */
export type ArchiveErrorCode = (typeof ARCHIVE_ERROR_CODES)[number];

/** Technical diagnostics kept apart from facts, news and projections. */
export const ARCHIVE_DIAGNOSTIC_CODES = [
  "INCOMPLETE_OBSERVATION",
  "REJECTED_RECORD",
  "VERSION_MISMATCH",
] as const;

/** Code of a technical diagnostic. */
export type ArchiveDiagnosticCode = (typeof ARCHIVE_DIAGNOSTIC_CODES)[number];

/** Id of one private news copy; ids only grow and are never recycled. */
export type ArchiveNewsId = number & { readonly __brand: "VillageArchiveNewsId" };

/** Local opaque alias of a projected fact or news copy. */
export type ArchiveAlias = number & { readonly __brand: "VillageArchiveAlias" };

/** A subject allowed to read a field or request a projection. */
export type ArchiveReader =
  { readonly kind: "RESIDENT"; readonly resident: ResidentId } | { readonly kind: "ARCHIVIST" };

/** Who wrote a consolidated occurrence: a resident or a writing authority. */
export type ArchiveAuthor =
  | { readonly kind: "RESIDENT"; readonly resident: ResidentId }
  | { readonly kind: "AUTHORITY"; readonly authority: ArchiveAuthority };

/** What a field is about. `SELF` is the fact that holds the field. */
export type ArchiveSubject =
  | { readonly kind: "RESIDENT"; readonly resident: ResidentId }
  | { readonly kind: "HOUSEHOLD"; readonly household: HouseholdId }
  | { readonly kind: "PLACE"; readonly place: VillagePlaceId }
  | { readonly kind: "EVENT"; readonly event: VillageFactId }
  | { readonly kind: "SELF" };

/** One attribute of a consolidated fact with its own provenance and access. */
export interface ArchiveField {
  readonly attribute: ArchiveAttribute;
  /** Safe integer value; semantics belong to the rule that wrote the fact. */
  readonly value: number;
  readonly origin: ArchiveOrigin;
  readonly subject: ArchiveSubject;
  readonly cause: VillageFactId | null;
  readonly readers: readonly ArchiveReader[];
  /** First instant at which the field may enter an authorized projection. */
  readonly visibleAt: Instant;
}

/** One consolidated occurrence of the archive. */
export interface ArchiveFact {
  readonly id: VillageFactId;
  readonly kind: ArchiveFactKind;
  readonly occurredAt: Instant;
  /** Archival acceptance instant, at or after the occurrence. */
  readonly consolidatedAt: Instant;
  readonly author: ArchiveAuthor;
  readonly participants: readonly ResidentId[];
  /** Consolidated facts that caused this one; every id is strictly smaller. */
  readonly causes: readonly VillageFactId[];
  /** Causal generation: zero without causes, otherwise one plus the highest cause. */
  readonly generation: number;
  readonly fields: readonly ArchiveField[];
}

/** Input of a new occurrence; its id and generation are assigned by the archive. */
export interface ArchiveFactInput {
  readonly kind: ArchiveFactKind;
  readonly occurredAt: Instant;
  readonly consolidatedAt: Instant;
  readonly author: ArchiveAuthor;
  readonly participants: readonly ResidentId[];
  readonly causes: readonly VillageFactId[];
  readonly fields: readonly ArchiveField[];
}

/** Where a private news copy came from: a fact or an earlier copy. */
export type ArchiveNewsSource =
  | {
      readonly kind: "FACT";
      readonly fact: VillageFactId;
      readonly perspective: ArchivePerspective;
      readonly perceivedAt: Instant;
    }
  | { readonly kind: "NEWS"; readonly news: ArchiveNewsId };

/** How the occurrence behind a news copy was perceived. */
export interface ArchivePerception {
  readonly observer: ResidentId;
  readonly perspective: ArchivePerspective;
  readonly perceivedAt: Instant;
}

/** Who received one copy and when. */
export interface ArchiveReceipt {
  readonly resident: ResidentId;
  readonly receivedAt: Instant;
}

/** The version claimed by a private copy and the origin of that claim. */
export interface ArchiveAllegedVersion {
  readonly version: number;
  readonly origin: ArchiveOrigin;
}

/** The factual root and the copy chain of one news record. */
export interface ArchiveLineage {
  readonly root: VillageFactId;
  readonly parent: ArchiveNewsId | null;
  readonly depth: number;
}

/** One attribute carried by a private copy; value may differ from the fact. */
export interface ArchiveClaim {
  readonly attribute: ArchiveAttribute;
  readonly value: number;
  readonly origin: ArchiveOrigin;
  readonly subject: ArchiveSubject;
  readonly cause: VillageFactId | null;
  readonly visibleAt: Instant;
}

/** One private copy of news about a consolidated occurrence. */
export interface ArchiveNews {
  readonly id: ArchiveNewsId;
  readonly occurrence: VillageFactId;
  readonly perception: ArchivePerception;
  readonly receipt: ArchiveReceipt;
  readonly allegedVersion: ArchiveAllegedVersion;
  readonly lineage: ArchiveLineage;
  readonly claims: readonly ArchiveClaim[];
}

/** Input of a new copy; occurrence, perception and lineage follow the source. */
export interface ArchiveNewsInput {
  readonly source: ArchiveNewsSource;
  readonly receipt: ArchiveReceipt;
  readonly allegedVersion: ArchiveAllegedVersion;
}

/** A technical diagnostic, separate from facts, news and projections. */
export interface ArchiveDiagnostic {
  readonly at: Instant;
  readonly code: ArchiveDiagnosticCode;
  readonly fact: VillageFactId | null;
  readonly news: ArchiveNewsId | null;
  readonly field: string | null;
}

/** Technical diagnostic input; it is the stored diagnostic shape. */
export type ArchiveDiagnosticInput = ArchiveDiagnostic;

/** The canonical archive document of one campaign. */
export interface VillageArchive {
  readonly formatVersion: number;
  readonly facts: readonly ArchiveFact[];
  readonly news: readonly ArchiveNews[];
  readonly diagnostics: readonly ArchiveDiagnostic[];
  readonly nextFact: number;
  readonly nextNews: number;
}

/** Expected failure of an archive operation with the smallest diagnosis. */
export interface ArchiveError {
  readonly code: ArchiveErrorCode;
  readonly fact?: VillageFactId;
  readonly news?: ArchiveNewsId;
  readonly field?: string;
  readonly reference?: VillageFactId;
  readonly at?: Instant;
}

/** A read request: observer identity and memory cut. */
export interface ArchiveReadRequest {
  readonly observer: ArchiveReader;
  readonly at: Instant;
}

/** A projected subject; event references use the local alias. */
export type ProjectedSubject =
  | { readonly kind: "RESIDENT"; readonly resident: ResidentId }
  | { readonly kind: "HOUSEHOLD"; readonly household: HouseholdId }
  | { readonly kind: "PLACE"; readonly place: VillagePlaceId }
  | { readonly kind: "EVENT"; readonly alias: ArchiveAlias };

/** One authorized field of a projected fact. */
export interface ProjectedField {
  readonly attribute: ArchiveAttribute;
  readonly value: number;
  readonly origin: ArchiveOrigin;
  readonly subject: ProjectedSubject | null;
  readonly cause: ArchiveAlias | null;
  readonly visibleAt: Instant;
}

/** One fact of an authorized projection; references use local aliases. */
export interface ProjectedFact {
  readonly alias: ArchiveAlias;
  readonly kind: ArchiveFactKind;
  readonly occurredAt: Instant;
  readonly author: ArchiveAuthor;
  readonly participants: readonly ResidentId[];
  readonly generation: number;
  readonly causes: readonly ArchiveAlias[];
  readonly fields: readonly ProjectedField[];
}

/** One authorized claim of a projected news copy. */
export interface ProjectedClaim {
  readonly attribute: ArchiveAttribute;
  readonly value: number;
  readonly origin: ArchiveOrigin;
  readonly subject: ProjectedSubject | null;
  readonly cause: ArchiveAlias | null;
  readonly visibleAt: Instant;
}

/** Lineage of a projected copy; hidden references become null. */
export interface ProjectedLineage {
  readonly root: ArchiveAlias | null;
  readonly parent: ArchiveAlias | null;
  readonly depth: number;
}

/** One private copy of an authorized projection. */
export interface ProjectedNews {
  readonly alias: ArchiveAlias;
  readonly occurrence: ArchiveAlias | null;
  readonly perception: ArchivePerception;
  readonly receipt: ArchiveReceipt;
  readonly allegedVersion: ArchiveAllegedVersion;
  readonly lineage: ProjectedLineage;
  readonly claims: readonly ProjectedClaim[];
}

/** The versioned result of projecting an archive for one observer at a cut. */
export interface ArchiveProjection {
  readonly projectionVersion: number;
  readonly observer: ArchiveReader;
  readonly cut: Instant;
  readonly facts: readonly ProjectedFact[];
  readonly news: readonly ProjectedNews[];
}
