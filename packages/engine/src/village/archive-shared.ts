/**
 * Internal checks and canonical ordering of the village archive (ARQ-01).
 * Everything is a pure integer operation: ids and instants are safe
 * non-negative integers, references must name a record already consolidated,
 * and readers, fields and diagnostics have one canonical order.
 */
import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import {
  ARCHIVE_ATTRIBUTES,
  ARCHIVE_AUTHORITIES,
  ARCHIVE_DIAGNOSTIC_CODES,
  ARCHIVE_FACT_KINDS,
  ARCHIVE_FORMAT_VERSION,
  ARCHIVE_ORIGINS,
  ARCHIVE_PERSPECTIVES,
  type ArchiveAlias,
  type ArchiveAttribute,
  type ArchiveAuthor,
  type ArchiveClaim,
  type ArchiveDiagnostic,
  type ArchiveDiagnosticCode,
  type ArchiveError,
  type ArchiveErrorCode,
  type ArchiveFact,
  type ArchiveField,
  type ArchiveNews,
  type ArchivePerspective,
  type ArchiveReader,
  type ArchiveSubject,
  type VillageArchive,
} from "./archive-types.ts";

/** A relayed copy is still limited by what the first witness perceived. */
export function perceptibleField(
  perspective: ArchivePerspective,
  attribute: ArchiveAttribute,
): boolean {
  if (perspective === "DIRECT") return true;
  if (perspective === "FRAGMENT" && attribute === "FLAG") return true;
  return attribute === "COUNT";
}

/** Builds a diagnostic failure value without wrapping it in a Result. */
export function archiveFailure(
  code: ArchiveErrorCode,
  extra: Omit<ArchiveError, "code"> = {},
): ArchiveError {
  return { code, ...extra };
}

/** Validates the archive version and its dense, monotonic counters. */
export function archiveCountersFailure(archive: VillageArchive): ArchiveError | null {
  if (archive.formatVersion !== ARCHIVE_FORMAT_VERSION) {
    return archiveFailure("UNSUPPORTED_ARCHIVE_VERSION");
  }
  if (
    !isArchiveInt(archive.nextFact) ||
    !isArchiveInt(archive.nextNews) ||
    archive.nextFact !== archive.facts.length ||
    archive.nextNews !== archive.news.length
  ) {
    return archiveFailure("INVALID_ARCHIVE");
  }
  return null;
}

/** Whether a value is a safe non-negative integer. */
export function isArchiveInt(value: number): boolean {
  return Number.isSafeInteger(value) && value >= 0;
}

/** Whether a value is a safe instant of the village. */
export function isArchiveTime(value: number): boolean {
  return isArchiveInt(value);
}

/** Whether numbers are strictly ascending safe non-negative integers. */
export function ascendingUniqueNumbers(values: readonly number[]): boolean {
  if (!isArrayValue(values)) return false;
  let previous = -1;
  for (const value of values) {
    if (!isArchiveInt(value) || value <= previous) return false;
    previous = value;
  }
  return true;
}

/** Runtime array check that keeps the engine free of `any`. */
export function isArrayValue(value: unknown): value is readonly unknown[] {
  return Array.isArray(value);
}

/** Total order of two integers. */
export function compareArchiveNumbers(first: number, second: number): number {
  if (first === second) return 0;
  return first < second ? -1 : 1;
}

/** Total order of readers: the archivist first, then residents by id. */
export function compareArchiveReaders(first: ArchiveReader, second: ArchiveReader): number {
  if (first.kind === "RESIDENT" && second.kind === "RESIDENT") {
    return compareArchiveNumbers(first.resident, second.resident);
  }
  if (first.kind === second.kind) return 0;
  return first.kind === "ARCHIVIST" ? -1 : 1;
}

/** Whether two readers are the same subject. */
export function sameArchiveReader(first: ArchiveReader, second: ArchiveReader): boolean {
  if (first.kind !== second.kind) return false;
  if (first.kind !== "RESIDENT" || second.kind !== "RESIDENT") return true;
  return first.resident === second.resident;
}

function readerKey(reader: ArchiveReader): string {
  return reader.kind === "ARCHIVIST" ? "ARCHIVIST" : `RESIDENT:${reader.resident}`;
}

/** Whether a reader is a declared archivist or a safe resident id. */
export function validArchiveReader(reader: ArchiveReader): boolean {
  if (reader.kind === "ARCHIVIST") return true;
  return isArchiveInt(reader.resident);
}

/** Whether an observer is listed in a field's read rights. */
export function archiveReaderAllowed(
  readers: readonly ArchiveReader[],
  observer: ArchiveReader,
): boolean {
  return readers.some((reader) => sameArchiveReader(reader, observer));
}

/** Sorts and validates read rights; a repeated or malformed reader is refused. */
export function normalizeArchiveReaders(
  readers: readonly ArchiveReader[],
): Result<readonly ArchiveReader[], ArchiveError> {
  if (!isArrayValue(readers)) return err(archiveFailure("INVALID_FIELD", { field: "readers" }));
  const seen = new Set<string>();
  const sorted: ArchiveReader[] = [];
  for (const reader of readers) {
    if (!validArchiveReader(reader)) {
      return err(archiveFailure("INVALID_FIELD", { field: "readers" }));
    }
    const key = readerKey(reader);
    if (seen.has(key)) return err(archiveFailure("INVALID_FIELD", { field: "readers" }));
    seen.add(key);
    sorted.push(reader);
  }
  sorted.sort(compareArchiveReaders);
  return ok(sorted);
}

/** Whether readers are already in the canonical order without repetition. */
export function canonicalReaders(readers: readonly ArchiveReader[]): boolean {
  if (!isArrayValue(readers)) return false;
  for (let index = 0; index < readers.length; index++) {
    const reader = readers[index];
    if (reader === undefined || !validArchiveReader(reader)) return false;
    const previous = readers[index - 1];
    if (previous !== undefined && compareArchiveReaders(previous, reader) >= 0) return false;
  }
  return true;
}

/** Whether a fact kind belongs to the closed vocabulary. */
export function isArchiveFactKind(kind: string): boolean {
  return (ARCHIVE_FACT_KINDS as readonly string[]).includes(kind);
}

/** Whether an origin belongs to the closed vocabulary. */
export function isArchiveOrigin(origin: string): boolean {
  return (ARCHIVE_ORIGINS as readonly string[]).includes(origin);
}

/** Whether a perspective belongs to the closed vocabulary. */
export function isArchivePerspective(perspective: string): boolean {
  return (ARCHIVE_PERSPECTIVES as readonly string[]).includes(perspective);
}

/** Whether an author is a safe resident id or a declared authority. */
export function isArchiveAuthor(author: ArchiveAuthor): boolean {
  if (author.kind === "RESIDENT") return isArchiveInt(author.resident);
  return (ARCHIVE_AUTHORITIES as readonly string[]).includes(author.authority);
}

/** Whether a diagnostic code belongs to the closed vocabulary. */
export function isDiagnosticCode(code: string): code is ArchiveDiagnosticCode {
  return (ARCHIVE_DIAGNOSTIC_CODES as readonly string[]).includes(code);
}

function subjectKey(subject: ArchiveSubject): string {
  switch (subject.kind) {
    case "RESIDENT":
      return `RESIDENT:${subject.resident}`;
    case "HOUSEHOLD":
      return `HOUSEHOLD:${subject.household}`;
    case "PLACE":
      return `PLACE:${subject.place}`;
    case "EVENT":
      return `EVENT:${subject.event}`;
    case "SELF":
      return "SELF";
  }
}

/** Whether two subjects name the same thing. */
export function sameArchiveSubject(first: ArchiveSubject, second: ArchiveSubject): boolean {
  return subjectKey(first) === subjectKey(second);
}

/** The event a subject refers to, or null for residents, households and places. */
export function subjectEvent(subject: ArchiveSubject): number | null {
  if (subject.kind === "EVENT") return subject.event;
  return null;
}

function validSubjectIds(subject: ArchiveSubject): boolean {
  switch (subject.kind) {
    case "RESIDENT":
      return isArchiveInt(subject.resident);
    case "HOUSEHOLD":
      return isArchiveInt(subject.household);
    case "PLACE":
      return isArchiveInt(subject.place);
    case "EVENT":
      return isArchiveInt(subject.event);
    case "SELF":
      return true;
  }
}

/**
 * Checks a fact reference of a fact being appended or stored. The reference
 * must be strictly earlier, already present and not later in occurrence time.
 */
export function referenceFailure(
  reference: number,
  fact: ArchiveFact | { readonly id: number; readonly occurredAt: Instant },
  facts: readonly ArchiveFact[],
): ArchiveError | null {
  const limit = fact.id;
  if (!isArchiveInt(reference) || reference >= limit) {
    return archiveFailure("FUTURE_REFERENCE", {
      fact: archiveFactId(limit),
      reference: reference as ArchiveFact["id"],
    });
  }
  const target = facts[reference];
  if (target === undefined || target.occurredAt > fact.occurredAt) {
    return archiveFailure("FUTURE_REFERENCE", {
      fact: archiveFactId(limit),
      reference: reference as ArchiveFact["id"],
    });
  }
  return null;
}

/** Validates a field subject against the fact and the consolidated history. */
export function subjectFailure(
  subject: ArchiveSubject,
  fact: ArchiveFact | { readonly id: number; readonly occurredAt: Instant },
  facts: readonly ArchiveFact[],
): ArchiveError | null {
  if (!validSubjectIds(subject)) return archiveFailure("INVALID_FIELD", { field: "subject" });
  if (subject.kind === "EVENT") return referenceFailure(subject.event, fact, facts);
  return null;
}

/** Builds the claim subject that replaces `SELF` by the occurrence event id. */
export function claimSubject(subject: ArchiveSubject, occurrence: number): ArchiveSubject {
  if (subject.kind !== "SELF") return subject;
  return { kind: "EVENT", event: occurrence as ArchiveFact["id"] };
}

/** A claim copied from a fact field, with the self subject made explicit. */
export function claimFromField(field: ArchiveField, factId: ArchiveFact["id"]): ArchiveClaim {
  return {
    attribute: field.attribute,
    value: field.value,
    origin: field.origin,
    subject: claimSubject(field.subject, factId),
    cause: field.cause,
    visibleAt: field.visibleAt,
  };
}

/** Whether a claim carries the metadata of one fact field (its value may differ). */
export function claimMatchesField(
  claim: ArchiveClaim,
  field: ArchiveField,
  occurrence: ArchiveFact["id"],
): boolean {
  return (
    claim.attribute === field.attribute &&
    claim.origin === field.origin &&
    sameArchiveSubject(claim.subject, claimSubject(field.subject, occurrence)) &&
    claim.cause === field.cause &&
    claim.visibleAt === field.visibleAt
  );
}

/** Whether two claims carry exactly the same alleged content and metadata. */
export function sameArchiveClaim(first: ArchiveClaim, second: ArchiveClaim): boolean {
  return (
    first.value === second.value &&
    first.attribute === second.attribute &&
    first.origin === second.origin &&
    sameArchiveSubject(first.subject, second.subject) &&
    first.cause === second.cause &&
    first.visibleAt === second.visibleAt
  );
}

/** Canonical attribute order and no repeated attribute. */
export function attributesCanonical(attributes: readonly string[]): boolean {
  let previous = -1;
  for (const attribute of attributes) {
    const index = (ARCHIVE_ATTRIBUTES as readonly string[]).indexOf(attribute);
    if (index <= previous) return false;
    previous = index;
  }
  return true;
}

/** Deep equality of two reader lists, used to confirm canonical order. */
export function sameReaderLists(
  first: readonly ArchiveReader[],
  second: readonly ArchiveReader[],
): boolean {
  return (
    first.length === second.length &&
    first.every((reader, index) => {
      const other = second[index];
      return other !== undefined && sameArchiveReader(reader, other);
    })
  );
}

/** Validates one field of a fact and returns its canonical reader order. */
export function fieldWithCanonicalReaders(
  field: ArchiveField,
  fact: ArchiveFact | { readonly id: number; readonly occurredAt: Instant },
  facts: readonly ArchiveFact[],
): Result<ArchiveField, ArchiveError> {
  if (!isArchiveOrigin(field.origin)) {
    return err(archiveFailure("INVALID_FIELD", { field: "origin" }));
  }
  if (!(ARCHIVE_ATTRIBUTES as readonly string[]).includes(field.attribute)) {
    return err(archiveFailure("INVALID_FIELD", { field: "attribute" }));
  }
  if (!Number.isSafeInteger(field.value)) {
    return err(archiveFailure("INVALID_FIELD", { field: "value" }));
  }
  const readers = normalizeArchiveReaders(field.readers);
  if (!readers.ok) return readers;
  const subject = subjectFailure(field.subject, fact, facts);
  if (subject !== null) return err(subject);
  if (field.cause !== null) {
    const cause = referenceFailure(field.cause, fact, facts);
    if (cause !== null) return err(cause);
  }
  if (!isArchiveTime(field.visibleAt) || field.visibleAt < fact.occurredAt) {
    return err(archiveFailure("INVALID_FIELD", { field: "visibleAt" }));
  }
  return ok({ ...field, readers: readers.value });
}

/** Ordering of two diagnostics for the canonical archive. */
export function compareDiagnostics(first: ArchiveDiagnostic, second: ArchiveDiagnostic): number {
  const at = compareArchiveNumbers(first.at, second.at);
  if (at !== 0) return at;
  const code = compareText(first.code, second.code);
  if (code !== 0) return code;
  const fact = compareNullable(first.fact, second.fact);
  if (fact !== 0) return fact;
  const news = compareNullable(first.news, second.news);
  if (news !== 0) return news;
  return compareText(first.field ?? "", second.field ?? "");
}

function compareText(first: string, second: string): number {
  if (first === second) return 0;
  return first < second ? -1 : 1;
}

function compareNullable(first: number | null, second: number | null): number {
  if (first === second) return 0;
  if (first === null) return -1;
  if (second === null) return 1;
  return compareArchiveNumbers(first, second);
}

/** The generation of a fact from the generations of its already known causes. */
export function generationOf(
  causes: readonly ArchiveFact["id"][],
  facts: readonly ArchiveFact[],
): number | null {
  let highest = 0;
  for (const cause of causes) {
    const target = facts[cause];
    if (target === undefined) return null;
    highest = Math.max(highest, target.generation);
  }
  return causes.length === 0 ? 0 : highest + 1;
}

/** Reads a fact by its sequential id, if it is already consolidated. */
export function archiveFactAt(facts: readonly ArchiveFact[], id: number): ArchiveFact | undefined {
  if (!isArchiveInt(id) || id >= facts.length) return undefined;
  return facts[id];
}

/** Reads a news copy by its sequential id, if it is already consolidated. */
export function archiveNewsAt(news: readonly ArchiveNews[], id: number): ArchiveNews | undefined {
  if (!isArchiveInt(id) || id >= news.length) return undefined;
  return news[id];
}

/** Converts a local index into an opaque projection alias. */
export function archiveAlias(value: number): ArchiveAlias {
  return value as ArchiveAlias;
}

/** Converts a validated integer into a news id. */
export function archiveNewsId(value: number): ArchiveNews["id"] {
  return value as ArchiveNews["id"];
}

/** Converts a validated integer into a fact id. */
export function archiveFactId(value: number): ArchiveFact["id"] {
  return value as ArchiveFact["id"];
}

/** Whether a news copy id can be used as a source of another copy. */
export function newsReferenceFailure(
  reference: number,
  news: readonly ArchiveNews[],
): ArchiveError | null {
  if (!isArchiveInt(reference) || reference >= news.length) {
    return archiveFailure("FUTURE_REFERENCE", { news: archiveNewsId(reference) });
  }
  return null;
}
