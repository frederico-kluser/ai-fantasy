/**
 * Semantic validation of a stored village archive (ARQ-01). The shape is
 * checked by the schema; this module checks what only the history can decide:
 * sequential ids, references to already consolidated records, causal
 * generations, temporal order, read rights and the lineage of news copies.
 */
import { err, ok, type Result } from "../domain/result.ts";
import {
  type ArchiveError,
  type ArchiveFact,
  type ArchiveField,
  type ArchiveNews,
  type ArchiveReader,
  type ArchiveDiagnostic,
  type VillageArchive,
} from "./archive-types.ts";
import {
  archiveCountersFailure,
  archiveFailure,
  archiveFactAt,
  archiveNewsAt,
  archiveReaderAllowed,
  attributesCanonical,
  ascendingUniqueNumbers,
  claimMatchesField,
  compareDiagnostics,
  fieldWithCanonicalReaders,
  generationOf,
  isArchiveAuthor,
  isArchiveFactKind,
  isArchiveInt,
  isArchiveOrigin,
  isArchivePerspective,
  isArchiveTime,
  isArrayValue,
  isDiagnosticCode,
  referenceFailure,
  sameArchiveClaim,
  sameReaderLists,
} from "./archive-shared.ts";

function storedFieldFailure(
  field: ArchiveField,
  fact: ArchiveFact,
  facts: readonly ArchiveFact[],
): ArchiveError | null {
  const checked = fieldWithCanonicalReaders(field, fact, facts);
  if (!checked.ok) return checked.error;
  if (!sameReaderLists(field.readers, checked.value.readers)) {
    return archiveFailure("INVALID_FIELD", { field: "readers" });
  }
  return null;
}

function factCollectionsFailure(fact: ArchiveFact): ArchiveError | null {
  if (
    !isArrayValue(fact.participants) ||
    !isArrayValue(fact.causes) ||
    !isArrayValue(fact.fields)
  ) {
    return archiveFailure("INVALID_FACT", { field: "collections" });
  }
  if (!ascendingUniqueNumbers(fact.participants)) {
    return archiveFailure("INVALID_FACT", { field: "participants" });
  }
  if (fact.fields.length === 0) {
    return archiveFailure("INVALID_FIELD", { field: "fields" });
  }
  return null;
}

function factCausesFailure(fact: ArchiveFact, facts: readonly ArchiveFact[]): ArchiveError | null {
  for (const cause of fact.causes) {
    const failure = referenceFailure(cause, fact, facts);
    if (failure !== null) return failure;
  }
  if (!ascendingUniqueNumbers(fact.causes)) {
    return archiveFailure("INVALID_FACT", { field: "causes" });
  }
  const generation = generationOf(fact.causes, facts);
  if (generation === null || generation !== fact.generation) {
    return archiveFailure("INVALID_FACT", { field: "generation" });
  }
  return null;
}

function factFieldsFailure(fact: ArchiveFact, facts: readonly ArchiveFact[]): ArchiveError | null {
  if (!attributesCanonical(fact.fields.map((field) => field.attribute))) {
    return archiveFailure("INVALID_FIELD", { field: "attribute" });
  }
  for (const field of fact.fields) {
    const failure = storedFieldFailure(field, fact, facts);
    if (failure !== null) return failure;
  }
  return null;
}

function factFailure(
  fact: ArchiveFact,
  index: number,
  facts: readonly ArchiveFact[],
): ArchiveError | null {
  if (fact.id !== index) return archiveFailure("INVALID_ARCHIVE");
  if (!isArchiveFactKind(fact.kind)) {
    return archiveFailure("INVALID_FACT", { field: "kind" });
  }
  if (
    !isArchiveTime(fact.occurredAt) ||
    !isArchiveTime(fact.consolidatedAt) ||
    fact.consolidatedAt < fact.occurredAt
  ) {
    return archiveFailure("INVALID_FACT", { field: "occurredAt" });
  }
  if (!isArchiveAuthor(fact.author)) {
    return archiveFailure("INVALID_FACT", { field: "author" });
  }
  return (
    factCollectionsFailure(fact) ?? factCausesFailure(fact, facts) ?? factFieldsFailure(fact, facts)
  );
}

function samePerception(
  first: ArchiveNews["perception"],
  second: ArchiveNews["perception"],
): boolean {
  return (
    first.observer === second.observer &&
    first.perspective === second.perspective &&
    first.perceivedAt === second.perceivedAt
  );
}

function perceptionShapeFailure(news: ArchiveNews): ArchiveError | null {
  const perception = news.perception;
  if (!isArchiveInt(perception.observer)) {
    return archiveFailure("INVALID_NEWS", { field: "perception" });
  }
  if (!isArchivePerspective(perception.perspective)) {
    return archiveFailure("INVALID_NEWS", { field: "perception" });
  }
  if (!isArchiveTime(perception.perceivedAt)) {
    return archiveFailure("INVALID_NEWS", { field: "perception" });
  }
  return null;
}

function receiptVersionFailure(news: ArchiveNews): ArchiveError | null {
  if (!isArchiveInt(news.receipt.resident)) {
    return archiveFailure("INVALID_NEWS", { field: "receipt" });
  }
  if (!isArchiveTime(news.receipt.receivedAt)) {
    return archiveFailure("INVALID_NEWS", { field: "receipt" });
  }
  if (!isArchiveInt(news.allegedVersion.version) || news.allegedVersion.version < 1) {
    return archiveFailure("INVALID_NEWS", { field: "allegedVersion" });
  }
  if (!isArchiveOrigin(news.allegedVersion.origin)) {
    return archiveFailure("INVALID_NEWS", { field: "allegedVersion" });
  }
  return null;
}

function newsTimeFailure(news: ArchiveNews, fact: ArchiveFact): ArchiveError | null {
  if (news.perception.perceivedAt < fact.occurredAt) {
    return archiveFailure("INVALID_NEWS", { field: "perception.perceivedAt" });
  }
  if (news.receipt.receivedAt < news.perception.perceivedAt) {
    return archiveFailure("INVALID_NEWS", { field: "receipt.receivedAt" });
  }
  return null;
}

function newsHeaderFailure(news: ArchiveNews, fact: ArchiveFact): ArchiveError | null {
  return perceptionShapeFailure(news) ?? receiptVersionFailure(news) ?? newsTimeFailure(news, fact);
}

function firstHandLineageFailure(news: ArchiveNews): ArchiveError | null {
  if (news.lineage.depth !== 0) {
    return archiveFailure("INVALID_NEWS", { field: "lineage.depth" });
  }
  if (news.perception.observer !== news.receipt.resident) {
    return archiveFailure("INVALID_NEWS", { field: "perception.observer" });
  }
  if (news.perception.perspective === "TOLD") {
    return archiveFailure("INVALID_NEWS", { field: "perception.perspective" });
  }
  return null;
}

function parentNewsOf(
  news: ArchiveNews,
  index: number,
  archive: VillageArchive,
): Result<ArchiveNews, ArchiveError> {
  const parentId = news.lineage.parent;
  if (parentId === null) return err(archiveFailure("INVALID_NEWS", { field: "lineage" }));
  if (!isArchiveInt(parentId) || parentId >= index) {
    return err(archiveFailure("FUTURE_REFERENCE", { news: parentId }));
  }
  const parent = archiveNewsAt(archive.news, parentId);
  if (parent === undefined) return err(archiveFailure("FUTURE_REFERENCE", { news: parentId }));
  return ok(parent);
}

function parentLineageFailure(news: ArchiveNews, parent: ArchiveNews): ArchiveError | null {
  if (parent.lineage.root !== news.lineage.root || parent.occurrence !== news.occurrence) {
    return archiveFailure("INVALID_NEWS", { field: "lineage.root" });
  }
  if (news.lineage.depth !== parent.lineage.depth + 1) {
    return archiveFailure("INVALID_NEWS", { field: "lineage.depth" });
  }
  if (!samePerception(news.perception, parent.perception)) {
    return archiveFailure("INVALID_NEWS", { field: "perception" });
  }
  if (news.receipt.receivedAt < parent.receipt.receivedAt) {
    return archiveFailure("INVALID_NEWS", { field: "receipt.receivedAt" });
  }
  return null;
}

function newsLineageFailure(
  news: ArchiveNews,
  index: number,
  archive: VillageArchive,
): ArchiveError | null {
  if (!isArchiveInt(news.lineage.depth)) {
    return archiveFailure("INVALID_NEWS", { field: "lineage" });
  }
  if (news.lineage.root !== news.occurrence) {
    return archiveFailure("INVALID_NEWS", { field: "lineage" });
  }
  if (news.lineage.parent === null) return firstHandLineageFailure(news);
  const parent = parentNewsOf(news, index, archive);
  if (!parent.ok) return parent.error;
  return parentLineageFailure(news, parent.value);
}

function claimsShapeFailure(news: ArchiveNews): ArchiveError | null {
  if (!isArrayValue(news.claims) || news.claims.length === 0) {
    return archiveFailure("INVALID_NEWS", { field: "claims" });
  }
  if (!attributesCanonical(news.claims.map((claim) => claim.attribute))) {
    return archiveFailure("INVALID_NEWS", { field: "claims" });
  }
  for (const claim of news.claims) {
    if (!Number.isSafeInteger(claim.value)) {
      return archiveFailure("INVALID_NEWS", { field: "claims" });
    }
    if (!isArchiveOrigin(claim.origin)) {
      return archiveFailure("INVALID_NEWS", { field: "claims" });
    }
  }
  return null;
}

function claimAccessFailure(
  claim: ArchiveNews["claims"][number],
  news: ArchiveNews,
  fact: ArchiveFact,
  reader: ArchiveReader,
): ArchiveError | null {
  const field = fact.fields.find((item) => item.attribute === claim.attribute);
  if (field === undefined) {
    return archiveFailure("INVALID_NEWS", { field: "claims" });
  }
  if (!claimMatchesField(claim, field, fact.id)) {
    return archiveFailure("INVALID_NEWS", { field: "claims" });
  }
  if (!archiveReaderAllowed(field.readers, reader)) {
    return archiveFailure("PROHIBITED_COPY", { fact: fact.id, news: news.id });
  }
  if (field.visibleAt > news.receipt.receivedAt) {
    return archiveFailure("PROHIBITED_COPY", { fact: fact.id, news: news.id });
  }
  if (claim.visibleAt > news.receipt.receivedAt) {
    return archiveFailure("PROHIBITED_COPY", { fact: fact.id, news: news.id });
  }
  return null;
}

function claimSubsetFailure(
  claim: ArchiveNews["claims"][number],
  parent: ArchiveNews | null,
): ArchiveError | null {
  if (parent === null) return null;
  if (parent.claims.some((item) => sameArchiveClaim(item, claim))) return null;
  return archiveFailure("INVALID_NEWS", { field: "claims" });
}

function claimFailure(
  news: ArchiveNews,
  fact: ArchiveFact,
  parent: ArchiveNews | null,
  reader: ArchiveReader,
): ArchiveError | null {
  const shape = claimsShapeFailure(news);
  if (shape !== null) return shape;
  for (const claim of news.claims) {
    const access = claimAccessFailure(claim, news, fact, reader);
    if (access !== null) return access;
    const subset = claimSubsetFailure(claim, parent);
    if (subset !== null) return subset;
  }
  return null;
}

function newsFailure(
  news: ArchiveNews,
  index: number,
  archive: VillageArchive,
): ArchiveError | null {
  if (news.id !== index) return archiveFailure("INVALID_ARCHIVE");
  const fact = archiveFactAt(archive.facts, news.occurrence);
  if (fact === undefined) {
    return archiveFailure("FUTURE_REFERENCE", { news: news.id, reference: news.occurrence });
  }
  const header = newsHeaderFailure(news, fact);
  if (header !== null) return header;
  const lineage = newsLineageFailure(news, index, archive);
  if (lineage !== null) return lineage;
  const parent =
    news.lineage.parent === null ? null : archiveNewsAt(archive.news, news.lineage.parent);
  const reader: ArchiveReader = { kind: "RESIDENT", resident: news.receipt.resident };
  return claimFailure(news, fact, parent ?? null, reader);
}

function diagnosticShapeFailure(diagnostic: ArchiveDiagnostic): ArchiveError | null {
  if (!isArchiveTime(diagnostic.at)) return archiveFailure("INVALID_DIAGNOSTIC");
  if (!isDiagnosticCode(diagnostic.code)) return archiveFailure("INVALID_DIAGNOSTIC");
  if (diagnostic.field !== null && typeof diagnostic.field !== "string") {
    return archiveFailure("INVALID_DIAGNOSTIC");
  }
  return null;
}

function diagnosticReferenceFailure(
  diagnostic: ArchiveDiagnostic,
  archive: VillageArchive,
): ArchiveError | null {
  if (
    diagnostic.fact !== null &&
    (!isArchiveInt(diagnostic.fact) || diagnostic.fact >= archive.facts.length)
  ) {
    return archiveFailure("FUTURE_REFERENCE", { fact: diagnostic.fact });
  }
  if (
    diagnostic.news !== null &&
    (!isArchiveInt(diagnostic.news) || diagnostic.news >= archive.news.length)
  ) {
    return archiveFailure("FUTURE_REFERENCE", { news: diagnostic.news });
  }
  return null;
}

function diagnosticOrderFailure(
  diagnostic: ArchiveDiagnostic,
  diagnostics: readonly ArchiveDiagnostic[],
  index: number,
): ArchiveError | null {
  const previous = diagnostics[index - 1];
  if (previous !== undefined && compareDiagnostics(previous, diagnostic) > 0) {
    return archiveFailure("INVALID_DIAGNOSTIC");
  }
  return null;
}

function diagnosticFailure(
  diagnostic: ArchiveDiagnostic,
  archive: VillageArchive,
  index: number,
  diagnostics: readonly ArchiveDiagnostic[],
): ArchiveError | null {
  return (
    diagnosticShapeFailure(diagnostic) ??
    diagnosticReferenceFailure(diagnostic, archive) ??
    diagnosticOrderFailure(diagnostic, diagnostics, index)
  );
}

function archiveCollectionsFailure(archive: VillageArchive): ArchiveError | null {
  if (
    !isArrayValue(archive.facts) ||
    !isArrayValue(archive.news) ||
    !isArrayValue(archive.diagnostics)
  ) {
    return archiveFailure("INVALID_ARCHIVE");
  }
  return null;
}

function factsFailure(facts: readonly ArchiveFact[]): ArchiveError | null {
  for (const [index, fact] of facts.entries()) {
    const failure = factFailure(fact, index, facts);
    if (failure !== null) return failure;
  }
  return null;
}

function newsListFailure(archive: VillageArchive): ArchiveError | null {
  for (const [index, news] of archive.news.entries()) {
    const failure = newsFailure(news, index, archive);
    if (failure !== null) return failure;
  }
  return null;
}

function diagnosticsListFailure(archive: VillageArchive): ArchiveError | null {
  for (const [index, diagnostic] of archive.diagnostics.entries()) {
    const failure = diagnosticFailure(diagnostic, archive, index, archive.diagnostics);
    if (failure !== null) return failure;
  }
  return null;
}

/**
 * Confirms that a stored archive is canonical and every reference points to an
 * already consolidated record. A malformed document is refused with the first
 * failing fact, news copy, reference or diagnostic.
 */
export function checkVillageArchive(archive: VillageArchive): Result<VillageArchive, ArchiveError> {
  const collections = archiveCollectionsFailure(archive);
  if (collections !== null) return err(collections);
  const invalid = archiveCountersFailure(archive);
  if (invalid !== null) return err(invalid);
  const facts = factsFailure(archive.facts);
  if (facts !== null) return err(facts);
  const news = newsListFailure(archive);
  if (news !== null) return err(news);
  const diagnostics = diagnosticsListFailure(archive);
  if (diagnostics !== null) return err(diagnostics);
  return ok(archive);
}
