/**
 * Pure operations that open and extend the canonical village archive
 * (ARQ-01). A new fact receives the next stable id, may only cite facts
 * already consolidated and not later in occurrence time, and keeps its fields
 * in canonical attribute order. A technical diagnostic is stored beside the
 * history and never becomes a fact or enters a projection.
 */
import { err, ok, type Result } from "../domain/result.ts";
import {
  ARCHIVE_ATTRIBUTES,
  ARCHIVE_FORMAT_VERSION,
  type ArchiveDiagnostic,
  type ArchiveError,
  type ArchiveFact,
  type ArchiveFactInput,
  type ArchiveField,
  type VillageArchive,
} from "./archive-types.ts";
import {
  archiveCountersFailure,
  archiveFailure,
  archiveFactId,
  compareArchiveNumbers,
  compareDiagnostics,
  fieldWithCanonicalReaders,
  generationOf,
  isArchiveAuthor,
  isArchiveFactKind,
  isArchiveInt,
  isArchiveTime,
  isArrayValue,
  isDiagnosticCode,
  referenceFailure,
} from "./archive-shared.ts";
import type { ResidentId, VillageFactId } from "./ids.ts";

/** An empty archive of a campaign, before any fact or news copy. */
export function emptyVillageArchive(): VillageArchive {
  return {
    formatVersion: ARCHIVE_FORMAT_VERSION,
    facts: [],
    news: [],
    diagnostics: [],
    nextFact: 0,
    nextNews: 0,
  };
}

function nextFactId(archive: VillageArchive): Result<VillageFactId, ArchiveError> {
  const invalid = archiveCountersFailure(archive);
  if (invalid !== null) return err(invalid);
  if (archive.nextFact >= Number.MAX_SAFE_INTEGER) {
    return err(archiveFailure("ARCHIVE_EXHAUSTED"));
  }
  return ok(archiveFactId(archive.nextFact));
}

function factBasicsFailure(input: ArchiveFactInput): ArchiveError | null {
  if (!isArchiveFactKind(input.kind)) {
    return archiveFailure("INVALID_FACT", { field: "kind" });
  }
  if (!isArchiveTime(input.occurredAt) || !isArchiveTime(input.consolidatedAt)) {
    return archiveFailure("INVALID_FACT", { field: "occurredAt" });
  }
  if (input.consolidatedAt < input.occurredAt) {
    return archiveFailure("INVALID_FACT", { field: "consolidatedAt" });
  }
  if (!isArchiveAuthor(input.author)) {
    return archiveFailure("INVALID_FACT", { field: "author" });
  }
  if (
    !isArrayValue(input.participants) ||
    !isArrayValue(input.causes) ||
    !isArrayValue(input.fields)
  ) {
    return archiveFailure("INVALID_FACT", { field: "collections" });
  }
  return null;
}

function participantsOf(participants: readonly ResidentId[]): Result<ResidentId[], ArchiveError> {
  const seen = new Set<number>();
  const sorted: ResidentId[] = [];
  for (const participant of participants) {
    if (!isArchiveInt(participant) || seen.has(participant)) {
      return err(archiveFailure("INVALID_FACT", { field: "participants" }));
    }
    seen.add(participant);
    sorted.push(participant);
  }
  return ok(sorted.sort(compareArchiveNumbers));
}

function causesOf(
  causes: readonly VillageFactId[],
  fact: { readonly id: number; readonly occurredAt: ArchiveFact["occurredAt"] },
  facts: readonly ArchiveFact[],
): Result<VillageFactId[], ArchiveError> {
  const seen = new Set<number>();
  const sorted: VillageFactId[] = [];
  for (const cause of causes) {
    if (seen.has(cause)) {
      return err(archiveFailure("DUPLICATE_REFERENCE", { reference: cause }));
    }
    seen.add(cause);
    const failure = referenceFailure(cause, fact, facts);
    if (failure !== null) return err(failure);
    sorted.push(cause);
  }
  return ok(sorted.sort(compareArchiveNumbers));
}

function fieldsOf(
  fields: readonly ArchiveField[],
  fact: { readonly id: number; readonly occurredAt: ArchiveFact["occurredAt"] },
  facts: readonly ArchiveFact[],
): Result<ArchiveField[], ArchiveError> {
  if (fields.length === 0) {
    return err(archiveFailure("INVALID_FIELD", { field: "fields" }));
  }
  const seen = new Set<string>();
  const sorted: ArchiveField[] = [];
  for (const field of fields) {
    const checked = fieldWithCanonicalReaders(field, fact, facts);
    if (!checked.ok) return err(checked.error);
    if (seen.has(checked.value.attribute)) {
      return err(archiveFailure("INVALID_FIELD", { field: "attribute" }));
    }
    seen.add(checked.value.attribute);
    sorted.push(checked.value);
  }
  const order = (field: ArchiveField): number =>
    (ARCHIVE_ATTRIBUTES as readonly string[]).indexOf(field.attribute);
  return ok(sorted.sort((first, second) => compareArchiveNumbers(order(first), order(second))));
}

/**
 * Consolidates one occurrence as the next archive fact. Its causes, field
 * effects and event subjects must already be consolidated and not occur after
 * the new fact; the generation follows the highest cause. Failures are values
 * and leave the archive unchanged.
 */
export function consolidateArchiveFact(
  archive: VillageArchive,
  input: ArchiveFactInput,
): Result<{ readonly archive: VillageArchive; readonly fact: ArchiveFact }, ArchiveError> {
  const next = nextFactId(archive);
  if (!next.ok) return next;
  const basics = factBasicsFailure(input);
  if (basics !== null) return err(basics);
  const reference = { id: next.value, occurredAt: input.occurredAt };
  const participants = participantsOf(input.participants);
  if (!participants.ok) return participants;
  const causes = causesOf(input.causes, reference, archive.facts);
  if (!causes.ok) return causes;
  const fields = fieldsOf(input.fields, reference, archive.facts);
  if (!fields.ok) return fields;
  const generation = generationOf(causes.value, archive.facts);
  if (generation === null || !Number.isSafeInteger(generation)) {
    return err(archiveFailure("INVALID_FACT", { field: "generation" }));
  }
  const fact: ArchiveFact = {
    id: next.value,
    kind: input.kind,
    occurredAt: input.occurredAt,
    consolidatedAt: input.consolidatedAt,
    author: input.author,
    participants: participants.value,
    causes: causes.value,
    generation,
    fields: fields.value,
  };
  return ok({
    archive: {
      ...archive,
      facts: [...archive.facts, fact],
      nextFact: archive.nextFact + 1,
    },
    fact,
  });
}

/**
 * Adds a technical diagnostic beside the history. It may name an already
 * consolidated fact or news copy and stays out of facts and projections.
 */
function diagnosticShapeFailure(diagnostic: ArchiveDiagnostic): ArchiveError | null {
  if (!isArchiveTime(diagnostic.at)) {
    return archiveFailure("INVALID_DIAGNOSTIC", { field: "at" });
  }
  if (!isDiagnosticCode(diagnostic.code)) {
    return archiveFailure("INVALID_DIAGNOSTIC", { field: "code" });
  }
  if (diagnostic.field !== null && typeof diagnostic.field !== "string") {
    return archiveFailure("INVALID_DIAGNOSTIC", { field: "field" });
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

export function recordArchiveDiagnostic(
  archive: VillageArchive,
  diagnostic: ArchiveDiagnostic,
): Result<VillageArchive, ArchiveError> {
  const invalid = archiveCountersFailure(archive);
  if (invalid !== null) return err(invalid);
  const shape = diagnosticShapeFailure(diagnostic);
  if (shape !== null) return err(shape);
  const references = diagnosticReferenceFailure(diagnostic, archive);
  if (references !== null) return err(references);
  return ok({
    ...archive,
    diagnostics: [...archive.diagnostics, diagnostic].sort(compareDiagnostics),
  });
}
