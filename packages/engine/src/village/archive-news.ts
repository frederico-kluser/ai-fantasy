/**
 * Private news copies of the village archive (ARQ-01). Occurrence, perception,
 * receipt, alleged version and lineage are separate fields; a copy only carries
 * claims its recipient may read at the receipt instant, never widening access
 * beyond the field read rights of the consolidated fact. Every copy keeps the
 * one factual root of its lineage, and the id only grows.
 */
import { err, ok, type Result } from "../domain/result.ts";
import {
  type ArchiveAllegedVersion,
  type ArchiveClaim,
  type ArchiveError,
  type ArchiveFact,
  type ArchiveField,
  type ArchiveLineage,
  type ArchiveNews,
  type ArchiveNewsId,
  type ArchiveNewsInput,
  type ArchivePerception,
  type ArchiveReader,
  type ArchiveReceipt,
  type VillageArchive,
} from "./archive-types.ts";
import {
  archiveCountersFailure,
  archiveFailure,
  archiveFactAt,
  archiveNewsAt,
  archiveNewsId,
  archiveReaderAllowed,
  claimFromField,
  isArchiveInt,
  isArchiveOrigin,
  isArchivePerspective,
  isArchiveTime,
} from "./archive-shared.ts";

interface NewsContext {
  readonly occurrence: ArchiveFact["id"];
  readonly perception: ArchivePerception;
  readonly lineage: ArchiveLineage;
  readonly claims: readonly ArchiveClaim[];
}

function fieldOf(fact: ArchiveFact, attribute: string): ArchiveField | undefined {
  return fact.fields.find((field) => field.attribute === attribute);
}

function nextNewsId(archive: VillageArchive): Result<ArchiveNewsId, ArchiveError> {
  const invalid = archiveCountersFailure(archive);
  if (invalid !== null) return err(invalid);
  if (archive.nextNews >= Number.MAX_SAFE_INTEGER) {
    return err(archiveFailure("ARCHIVE_EXHAUSTED"));
  }
  return ok(archiveNewsId(archive.nextNews));
}

function receiptFailure(receipt: ArchiveReceipt): ArchiveError | null {
  if (!isArchiveInt(receipt.resident)) {
    return archiveFailure("INVALID_NEWS", { field: "receipt.resident" });
  }
  if (!isArchiveTime(receipt.receivedAt)) {
    return archiveFailure("INVALID_NEWS", { field: "receipt.receivedAt" });
  }
  return null;
}

function versionFailure(version: ArchiveAllegedVersion): ArchiveError | null {
  if (!isArchiveInt(version.version) || version.version < 1) {
    return archiveFailure("INVALID_NEWS", { field: "allegedVersion.version" });
  }
  if (!isArchiveOrigin(version.origin)) {
    return archiveFailure("INVALID_NEWS", { field: "allegedVersion.origin" });
  }
  return null;
}

function claimsFromFact(fact: ArchiveFact, receipt: ArchiveReceipt): ArchiveClaim[] {
  const observer: ArchiveReader = { kind: "RESIDENT", resident: receipt.resident };
  const claims: ArchiveClaim[] = [];
  for (const field of fact.fields) {
    if (!archiveReaderAllowed(field.readers, observer)) continue;
    if (field.visibleAt > receipt.receivedAt) continue;
    claims.push(claimFromField(field, fact.id));
  }
  return claims;
}

function claimsFromCopy(
  source: ArchiveNews,
  fact: ArchiveFact,
  receipt: ArchiveReceipt,
): ArchiveClaim[] {
  const observer: ArchiveReader = { kind: "RESIDENT", resident: receipt.resident };
  const claims: ArchiveClaim[] = [];
  for (const claim of source.claims) {
    const field = fieldOf(fact, claim.attribute);
    if (field === undefined) continue;
    if (!archiveReaderAllowed(field.readers, observer)) continue;
    if (field.visibleAt > receipt.receivedAt || claim.visibleAt > receipt.receivedAt) continue;
    claims.push({ ...claim });
  }
  return claims;
}

function factContext(
  archive: VillageArchive,
  input: ArchiveNewsInput,
  receipt: ArchiveReceipt,
): Result<NewsContext, ArchiveError> {
  if (input.source.kind !== "FACT") return err(archiveFailure("INVALID_NEWS"));
  const source = input.source;
  const fact = archiveFactAt(archive.facts, source.fact);
  if (fact === undefined) {
    return err(archiveFailure("FUTURE_REFERENCE", { reference: source.fact }));
  }
  if (!isArchivePerspective(source.perspective) || source.perspective === "TOLD") {
    return err(archiveFailure("INVALID_NEWS", { field: "perception.perspective" }));
  }
  if (!isArchiveTime(source.perceivedAt) || source.perceivedAt < fact.occurredAt) {
    return err(archiveFailure("INVALID_NEWS", { field: "perception.perceivedAt" }));
  }
  if (receipt.receivedAt < source.perceivedAt) {
    return err(archiveFailure("INVALID_NEWS", { field: "receipt.receivedAt" }));
  }
  const claims = claimsFromFact(fact, receipt);
  if (claims.length === 0) {
    return err(archiveFailure("PROHIBITED_COPY", { fact: source.fact, at: receipt.receivedAt }));
  }
  return ok({
    occurrence: fact.id,
    perception: {
      observer: receipt.resident,
      perspective: source.perspective,
      perceivedAt: source.perceivedAt,
    },
    lineage: { root: fact.id, parent: null, depth: 0 },
    claims,
  });
}

function copyContext(
  archive: VillageArchive,
  sourceId: ArchiveNewsId,
  receipt: ArchiveReceipt,
): Result<NewsContext, ArchiveError> {
  const source = archiveNewsAt(archive.news, sourceId);
  if (source === undefined) {
    return err(archiveFailure("FUTURE_REFERENCE", { news: sourceId }));
  }
  if (receipt.receivedAt < source.receipt.receivedAt) {
    return err(archiveFailure("INVALID_NEWS", { field: "receipt.receivedAt" }));
  }
  const fact = archiveFactAt(archive.facts, source.occurrence);
  if (fact === undefined) {
    return err(archiveFailure("FUTURE_REFERENCE", { reference: source.occurrence }));
  }
  const claims = claimsFromCopy(source, fact, receipt);
  if (claims.length === 0) {
    return err(
      archiveFailure("PROHIBITED_COPY", {
        fact: source.occurrence,
        news: source.id,
        at: receipt.receivedAt,
      }),
    );
  }
  const depth = source.lineage.depth + 1;
  if (!Number.isSafeInteger(depth)) {
    return err(archiveFailure("INVALID_NEWS", { field: "lineage.depth" }));
  }
  return ok({
    occurrence: source.occurrence,
    perception: source.perception,
    lineage: { root: source.lineage.root, parent: source.id, depth },
    claims,
  });
}

/**
 * Records one private news copy from a consolidated fact or an earlier copy.
 * A copy whose recipient has no authorized visible field is refused as
 * `PROHIBITED_COPY`; otherwise the record keeps the source perception and the
 * single factual root of its lineage.
 */
export function recordArchiveNews(
  archive: VillageArchive,
  input: ArchiveNewsInput,
): Result<{ readonly archive: VillageArchive; readonly news: ArchiveNews }, ArchiveError> {
  const next = nextNewsId(archive);
  if (!next.ok) return next;
  const receipt = input.receipt;
  const invalidReceipt = receiptFailure(receipt);
  if (invalidReceipt !== null) return err(invalidReceipt);
  const invalidVersion = versionFailure(input.allegedVersion);
  if (invalidVersion !== null) return err(invalidVersion);
  const context =
    input.source.kind === "FACT"
      ? factContext(archive, input, receipt)
      : copyContext(archive, input.source.news, receipt);
  if (!context.ok) return context;
  const news: ArchiveNews = {
    id: next.value,
    occurrence: context.value.occurrence,
    perception: context.value.perception,
    receipt: { resident: receipt.resident, receivedAt: receipt.receivedAt },
    allegedVersion: {
      version: input.allegedVersion.version,
      origin: input.allegedVersion.origin,
    },
    lineage: context.value.lineage,
    claims: context.value.claims,
  };
  return ok({
    archive: {
      ...archive,
      news: [...archive.news, news],
      nextNews: archive.nextNews + 1,
    },
    news,
  });
}
