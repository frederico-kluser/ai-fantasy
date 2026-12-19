/**
 * Synthetic archives, fields and news copies for the village archive tests
 * (ARQ-01). Every id, instant and amount is synthetic; no clock, randomness,
 * network or model is used.
 */
import type { Result } from "../../src/domain/result.ts";
import type { Instant } from "../../src/village/calendar.ts";
import {
  ARCHIVE_FORMAT_VERSION,
  consolidateArchiveFact,
  emptyVillageArchive,
  projectVillageArchive,
  recordArchiveDiagnostic,
  recordArchiveNews,
  type ArchiveAttribute,
  type ArchiveAuthor,
  type ArchiveDiagnosticInput,
  type ArchiveError,
  type ArchiveFact,
  type ArchiveFactInput,
  type ArchiveFactKind,
  type ArchiveField,
  type ArchiveNews,
  type ArchiveNewsId,
  type ArchiveNewsInput,
  type ArchiveNewsSource,
  type ArchiveOrigin,
  type ArchivePerspective,
  type ArchiveProjection,
  type ArchiveReader,
  type ArchiveSubject,
  type VillageArchive,
} from "../../src/village/archive.ts";
import type { ResidentId, VillageFactId } from "../../src/village/ids.ts";
import { instant, value } from "./village.ts";

/** The archivist observer used by the fixtures. */
export const ARCHIVIST: ArchiveReader = { kind: "ARCHIVIST" };

export function residentId(value: number): ResidentId {
  return value as ResidentId;
}

export function factId(value: number): VillageFactId {
  return value as VillageFactId;
}

export function residentReader(value: number): ArchiveReader {
  return { kind: "RESIDENT", resident: residentId(value) };
}

export function archiveError<T, E>(result: Result<T, E>): E {
  if (result.ok) throw new Error("expected a failure");
  return result.error;
}

export interface FieldOptions {
  readonly attribute: ArchiveAttribute;
  readonly value?: number;
  readonly origin?: ArchiveOrigin;
  readonly subject?: ArchiveSubject;
  readonly cause?: VillageFactId | null;
  readonly readers?: readonly ArchiveReader[];
  readonly visibleAt?: number;
}

export function field(options: FieldOptions): ArchiveField {
  return {
    attribute: options.attribute,
    value: options.value ?? 1,
    origin: options.origin ?? "DIRECT_HISTORY",
    subject: options.subject ?? { kind: "SELF" },
    cause: options.cause ?? null,
    readers: options.readers ?? [ARCHIVIST],
    visibleAt: instant(options.visibleAt ?? 100),
  };
}

export interface FactInputOptions {
  readonly kind?: ArchiveFactKind;
  readonly occurredAt?: number;
  readonly consolidatedAt?: number;
  readonly author?: ArchiveAuthor;
  readonly participants?: readonly number[];
  readonly causes?: readonly number[];
  readonly fields: readonly ArchiveField[];
}

export function factInput(options: FactInputOptions): ArchiveFactInput {
  const occurredAt = options.occurredAt ?? 100;
  return {
    kind: options.kind ?? "OCCURRENCE",
    occurredAt: instant(occurredAt),
    consolidatedAt: instant(options.consolidatedAt ?? occurredAt),
    author: options.author ?? { kind: "AUTHORITY", authority: "ENGINE" },
    participants: (options.participants ?? []).map(residentId),
    causes: (options.causes ?? []).map(factId),
    fields: options.fields,
  };
}

export function recordFactOk(
  archive: VillageArchive,
  input: ArchiveFactInput,
): { readonly archive: VillageArchive; readonly fact: ArchiveFact } {
  return value(consolidateArchiveFact(archive, input));
}

export function recordFactError(archive: VillageArchive, input: ArchiveFactInput): ArchiveError {
  return archiveError(consolidateArchiveFact(archive, input));
}

export interface NewsInputOptions {
  readonly source: ArchiveNewsSource;
  readonly recipient: number;
  readonly receivedAt: number;
  readonly version?: number;
  readonly versionOrigin?: ArchiveOrigin;
}

export function newsInput(options: NewsInputOptions): ArchiveNewsInput {
  return {
    source: options.source,
    receipt: { resident: residentId(options.recipient), receivedAt: instant(options.receivedAt) },
    allegedVersion: {
      version: options.version ?? 1,
      origin: options.versionOrigin ?? "DIRECT_HISTORY",
    },
  };
}

export function factNewsSource(
  fact: VillageFactId,
  perspective: ArchivePerspective = "DIRECT",
  perceivedAt = 100,
): ArchiveNewsSource {
  return { kind: "FACT", fact, perspective, perceivedAt: instant(perceivedAt) };
}

export function newsSource(news: ArchiveNewsId): ArchiveNewsSource {
  return { kind: "NEWS", news };
}

export function recordNewsOk(
  archive: VillageArchive,
  input: ArchiveNewsInput,
): { readonly archive: VillageArchive; readonly news: ArchiveNews } {
  return value(recordArchiveNews(archive, input));
}

export function recordNewsError(archive: VillageArchive, input: ArchiveNewsInput): ArchiveError {
  return archiveError(recordArchiveNews(archive, input));
}

export function recordDiagnosticOk(
  archive: VillageArchive,
  input: ArchiveDiagnosticInput,
): VillageArchive {
  return value(recordArchiveDiagnostic(archive, input));
}

export function projectOk(
  archive: VillageArchive,
  observer: ArchiveReader,
  at: number,
): ArchiveProjection {
  return value(projectVillageArchive(archive, { observer, at: instant(at) }));
}

export interface SaleSeed {
  readonly archive: VillageArchive;
  readonly saleId: VillageFactId;
  readonly seller: ResidentId;
}

/** A sale at t=100 with an amount everyone may read and a clause visible at t=200. */
export function saleArchive(): SaleSeed {
  const amountReaders = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11].map(residentReader);
  const sale = recordFactOk(
    emptyVillageArchive(),
    factInput({
      kind: "SALE",
      author: { kind: "RESIDENT", resident: residentId(11) },
      participants: [1, 11],
      fields: [
        field({
          attribute: "AMOUNT",
          value: 7,
          readers: [...amountReaders, ARCHIVIST],
          visibleAt: 100,
        }),
        field({
          attribute: "TERM",
          value: 1,
          readers: [residentReader(11), ARCHIVIST],
          visibleAt: 200,
        }),
      ],
    }),
  );
  return { archive: sale.archive, saleId: sale.fact.id, seller: residentId(11) };
}

/** The sale plus ten news copies rooted in it: one witness and nine retellings. */
export function tenEchoArchive(): SaleSeed {
  const seed = saleArchive();
  const first = recordNewsOk(
    seed.archive,
    newsInput({
      source: factNewsSource(seed.saleId, "DIRECT", 100),
      recipient: 1,
      receivedAt: 100,
    }),
  );
  let archive = first.archive;
  let parent = first.news.id;
  const recipients = [2, 3, 4, 5, 6, 7, 8, 9, 10];
  for (const [index, recipient] of recipients.entries()) {
    const copied = recordNewsOk(
      archive,
      newsInput({ source: newsSource(parent), recipient, receivedAt: 101 + index }),
    );
    archive = copied.archive;
    parent = copied.news.id;
  }
  return { ...seed, archive };
}

/** A stored archive whose two facts cite each other, so fact 0 cites the future. */
function rawField(visibleAt: number) {
  return {
    attribute: "AMOUNT",
    value: 1,
    origin: "DIRECT_HISTORY",
    subject: { kind: "SELF" },
    cause: null,
    readers: [ARCHIVIST],
    visibleAt,
  };
}

function rawCircularFact(id: number, cause: number, at: number) {
  return {
    id,
    kind: "OCCURRENCE",
    occurredAt: at,
    consolidatedAt: at,
    author: { kind: "AUTHORITY", authority: "ENGINE" },
    participants: [],
    causes: [cause],
    generation: 1,
    fields: [rawField(at)],
  };
}

export function circularArchiveRaw(): unknown {
  return {
    formatVersion: ARCHIVE_FORMAT_VERSION,
    facts: [rawCircularFact(0, 1, 100), rawCircularFact(1, 0, 101)],
    news: [],
    diagnostics: [],
    nextFact: 2,
    nextNews: 0,
  };
}

export function archiveInstant(seconds: number): Instant {
  return instant(seconds);
}
