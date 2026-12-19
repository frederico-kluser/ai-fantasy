/**
 * Temporal facts of a local encounter recorded in the canonical archive
 * (ARQ-01, ADR 0046, LAR-03). Each act becomes a `SPEECH` or `OCCURRENCE` fact
 * whose readers and private copies are frozen at the emission listeners: a
 * resident who is absent, merely present or arrives later never receives the
 * earlier act. Silences, exits and external events become facts with their own
 * visible groups, never with inferred listeners.
 */
import type { ActLabel } from "../acts/label.ts";
import type { CharacterId } from "../domain/ids.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { ACT_IDS } from "../presets/acts.ts";
import { recordArchiveNews, consolidateArchiveFact } from "./archive.ts";
import type {
  ArchiveError,
  ArchiveFact,
  ArchiveField,
  ArchiveReader,
  ArchiveSubject,
  VillageArchive,
} from "./archive-types.ts";
import type { Instant } from "./calendar.ts";
import type {
  EncounterError,
  EncounterExternalEvent,
  EncounterListener,
  EncounterProjection,
} from "./encounter-types.ts";
import { encounterResidentOf } from "./encounter-projection.ts";
import type { ResidentId, VillageFactId } from "./ids.ts";

/** The archive after consolidating one encounter fact. */
export interface EncounterArchiveFact {
  readonly archive: VillageArchive;
  readonly fact: VillageFactId;
}

/** What an act fact records at its emission instant. */
export interface EncounterActRecord {
  readonly at: Instant;
  readonly label: ActLabel;
  readonly speech: boolean;
  readonly author: CharacterId;
  readonly ticks: number;
  readonly listeners: readonly EncounterListener[];
}

/** What a silence fact records. */
export interface EncounterSilenceRecord {
  readonly at: Instant;
  readonly until: Instant;
  readonly silentTicks: number;
}

/** What an exit fact records. */
export interface EncounterExitRecord {
  readonly at: Instant;
  readonly until: Instant;
  readonly character: CharacterId;
  readonly tick: number;
}

function sortedResidents(residents: readonly ResidentId[]): ResidentId[] {
  return [...new Set(residents)].sort((first, second) => first - second);
}

function readersOf(residents: readonly ResidentId[]): readonly ArchiveReader[] {
  return sortedResidents(residents).map((resident) => ({ kind: "RESIDENT" as const, resident }));
}

function archiveFailure(error: ArchiveError): EncounterError {
  return { code: "ARCHIVE_ERROR", archive: error };
}

function field(
  attribute: ArchiveField["attribute"],
  value: number,
  subject: ArchiveSubject,
  readers: readonly ArchiveReader[],
  at: Instant,
): ArchiveField {
  return {
    attribute,
    value,
    origin: "DIRECT_HISTORY",
    subject,
    cause: null,
    readers,
    visibleAt: at,
  };
}

function placeSubject(place: EncounterProjection["place"]): ArchiveSubject {
  return { kind: "PLACE", place };
}

function actMembers(
  projection: EncounterProjection,
  record: EncounterActRecord,
): Result<
  { readonly author: ResidentId; readonly listeners: readonly EncounterListener[] },
  EncounterError
> {
  const author = encounterResidentOf(projection, record.author);
  if (author === null) {
    return err({ code: "INVALID_CAST", character: record.author });
  }
  const listeners: EncounterListener[] = [];
  for (const listener of record.listeners) {
    const resident = encounterResidentOf(projection, listener.character);
    if (resident === null) {
      return err({ code: "INVALID_CAST", character: listener.character });
    }
    listeners.push({ ...listener, resident });
  }
  return ok({ author, listeners });
}

/**
 * Consolidates one act at its emission instant: `SPEECH` when it has words,
 * `OCCURRENCE` otherwise, with the author and the hearers at emission as
 * participants, readers and recipients of private copies.
 */
export function recordEncounterAct(
  archive: VillageArchive,
  projection: EncounterProjection,
  record: EncounterActRecord,
): Result<EncounterArchiveFact, EncounterError> {
  const members = actMembers(projection, record);
  if (!members.ok) return members;
  const { author, listeners } = members.value;
  const participants = sortedResidents([author, ...listeners.map((listener) => listener.resident)]);
  const readers = readersOf(participants);
  const fields = [
    field("AMOUNT", record.ticks, { kind: "SELF" }, readers, record.at),
    field("COUNT", listeners.length, { kind: "SELF" }, readers, record.at),
    field("FLAG", record.speech ? 1 : 0, { kind: "SELF" }, readers, record.at),
    field("TERM", ACT_IDS.indexOf(record.label.act), { kind: "SELF" }, readers, record.at),
    field("VALUE", projection.place, placeSubject(projection.place), readers, record.at),
  ];
  const stored = consolidateArchiveFact(archive, {
    kind: record.speech ? "SPEECH" : "OCCURRENCE",
    occurredAt: record.at,
    consolidatedAt: record.at,
    author: { kind: "RESIDENT", resident: author },
    participants,
    causes: [],
    fields,
  });
  if (!stored.ok) return err(archiveFailure(stored.error));
  return recordCopies(stored.value.archive, stored.value.fact, author, listeners, record.at);
}

function recordCopies(
  archive: VillageArchive,
  fact: ArchiveFact,
  author: ResidentId,
  listeners: readonly EncounterListener[],
  at: Instant,
): Result<EncounterArchiveFact, EncounterError> {
  const recipients = new Map<ResidentId, EncounterListener["perspective"]>();
  if (!listeners.some((listener) => listener.resident === author)) {
    recipients.set(author, "DIRECT");
  }
  for (const listener of listeners) {
    if (!recipients.has(listener.resident)) recipients.set(listener.resident, listener.perspective);
  }
  let current = archive;
  for (const [resident, perspective] of recipients) {
    const recorded = recordArchiveNews(current, {
      source: {
        kind: "FACT",
        fact: fact.id,
        perspective,
        perceivedAt: at,
      },
      receipt: { resident, receivedAt: at },
      allegedVersion: { version: 1, origin: "DIRECT_HISTORY" },
    });
    if (!recorded.ok) return err(archiveFailure(recorded.error));
    current = recorded.value.archive;
  }
  return ok({ archive: current, fact: fact.id });
}

/** Consolidates one tick of silence with the whole attention as readers. */
export function recordEncounterSilence(
  archive: VillageArchive,
  projection: EncounterProjection,
  record: EncounterSilenceRecord,
): Result<EncounterArchiveFact, EncounterError> {
  const readers = readersOf(projection.groups.attention);
  const fields = [
    field("COUNT", record.silentTicks, { kind: "SELF" }, readers, record.at),
    field("TERM", record.until - record.at, { kind: "SELF" }, readers, record.at),
    field("VALUE", projection.place, placeSubject(projection.place), readers, record.at),
  ];
  const stored = consolidateArchiveFact(archive, {
    kind: "OBSERVATION",
    occurredAt: record.at,
    consolidatedAt: record.until,
    author: { kind: "AUTHORITY", authority: "ENGINE" },
    participants: projection.groups.attention,
    causes: [],
    fields,
  });
  return stored.ok
    ? ok({ archive: stored.value.archive, fact: stored.value.fact.id })
    : err(archiveFailure(stored.error));
}

/** Consolidates one exit with the leaving resident and the attention as readers. */
export function recordEncounterExit(
  archive: VillageArchive,
  projection: EncounterProjection,
  record: EncounterExitRecord,
): Result<EncounterArchiveFact, EncounterError> {
  const resident = encounterResidentOf(projection, record.character);
  if (resident === null) {
    return err({ code: "INVALID_CAST", character: record.character });
  }
  const participants = sortedResidents([resident, ...projection.groups.attention]);
  const readers = readersOf(participants);
  const fields = [
    field("TERM", record.tick, { kind: "SELF" }, readers, record.at),
    field("VALUE", projection.place, placeSubject(projection.place), readers, record.at),
  ];
  const stored = consolidateArchiveFact(archive, {
    kind: "OCCURRENCE",
    occurredAt: record.at,
    consolidatedAt: record.until,
    author: { kind: "AUTHORITY", authority: "ENGINE" },
    participants,
    causes: [],
    fields,
  });
  return stored.ok
    ? ok({ archive: stored.value.archive, fact: stored.value.fact.id })
    : err(archiveFailure(stored.error));
}

/** Accounting of an interrupting urgency, kept in the archive fact's fields. */
export interface EncounterInterruptionRecord {
  readonly executedTicks: number;
  readonly cancelledTicks: number;
  readonly bodySeconds: number;
}

function externalParticipants(
  projection: EncounterProjection,
  event: EncounterExternalEvent,
): readonly ResidentId[] {
  if (event.kind === "CHARGE") return [event.resident];
  if (event.kind === "ARRIVAL") {
    return sortedResidents([event.resident, ...projection.groups.attention]);
  }
  return projection.groups.attention;
}

function externalFields(
  projection: EncounterProjection,
  event: EncounterExternalEvent,
  interruption: EncounterInterruptionRecord | undefined,
  readers: readonly ArchiveReader[],
): readonly ArchiveField[] {
  const at = event.instant;
  if (event.kind === "CHARGE") {
    return [
      field("AMOUNT", event.amount, { kind: "RESIDENT", resident: event.resident }, readers, at),
      field("TERM", event.eventId, { kind: "SELF" }, readers, at),
    ];
  }
  if (event.kind === "ARRIVAL") {
    return [
      field("TERM", event.eventId, { kind: "SELF" }, readers, at),
      field("VALUE", projection.place, placeSubject(projection.place), readers, at),
    ];
  }
  return [
    field("AMOUNT", interruption?.executedTicks ?? 0, { kind: "SELF" }, readers, at),
    field("COUNT", interruption?.cancelledTicks ?? 0, { kind: "SELF" }, readers, at),
    field("TERM", interruption?.bodySeconds ?? 0, { kind: "SELF" }, readers, at),
    field("VALUE", projection.place, placeSubject(projection.place), readers, at),
  ];
}

/** Consolidates one external event at its own instant, once per stable id. */
export function recordEncounterExternal(
  archive: VillageArchive,
  projection: EncounterProjection,
  event: EncounterExternalEvent,
  interruption?: EncounterInterruptionRecord,
): Result<EncounterArchiveFact, EncounterError> {
  const participants = externalParticipants(projection, event);
  const readers = readersOf(participants);
  const stored = consolidateArchiveFact(archive, {
    kind: event.kind === "CHARGE" ? "PAYMENT" : "OCCURRENCE",
    occurredAt: event.instant,
    consolidatedAt: event.instant,
    author: { kind: "AUTHORITY", authority: "ENGINE" },
    participants,
    causes: [],
    fields: externalFields(projection, event, interruption, readers),
  });
  return stored.ok
    ? ok({ archive: stored.value.archive, fact: stored.value.fact.id })
    : err(archiveFailure(stored.error));
}
