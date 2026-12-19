/**
 * Meeting memories of the visits contract (ADR 0042, LAR-02): a meeting
 * becomes one archive occurrence visible to its attention set, and each
 * attentive resident gets a private copy. A resident who is merely present
 * or who already left the place receives no copy; the archive's own
 * perspective rules keep the occurrence out of their projections.
 */
import { err, ok, type Result } from "../domain/result.ts";
import { checkVillageArchive, consolidateArchiveFact, recordArchiveNews } from "./archive.ts";
import type {
  ArchiveError,
  ArchiveFact,
  ArchiveFactInput,
  ArchiveNews,
  ArchiveReader,
  VillageArchive,
} from "./archive-types.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { ResidentId } from "./ids.ts";
import { checkVillageVisits } from "./visits-check.ts";
import { visitsFailure } from "./visits-common.ts";
import type { MeetingEvent, MeetingMemories, VillageVisits, VisitsError } from "./visits-types.ts";

function readersOf(attention: readonly ResidentId[]): readonly ArchiveReader[] {
  return attention.map((resident) => ({ kind: "RESIDENT" as const, resident }));
}

function meetingFactInput(meeting: MeetingEvent): ArchiveFactInput {
  const readers = readersOf(meeting.attention);
  return {
    kind: "OCCURRENCE",
    occurredAt: meeting.from,
    consolidatedAt: meeting.until,
    author: { kind: "AUTHORITY", authority: "ENGINE" },
    participants: meeting.attention,
    causes: [],
    fields: [
      {
        attribute: "COUNT",
        value: meeting.attention.length,
        origin: "DIRECT_HISTORY",
        subject: { kind: "SELF" },
        cause: null,
        readers,
        visibleAt: meeting.from,
      },
      {
        attribute: "VALUE",
        value: meeting.place,
        origin: "DIRECT_HISTORY",
        subject: { kind: "PLACE", place: meeting.place },
        cause: null,
        readers,
        visibleAt: meeting.from,
      },
    ],
  };
}

function recordCopies(
  archive: VillageArchive,
  fact: ArchiveFact,
  meeting: MeetingEvent,
): Result<
  { readonly archive: VillageArchive; readonly news: readonly ArchiveNews[] },
  ArchiveError
> {
  let current = archive;
  const news: ArchiveNews[] = [];
  for (const resident of meeting.attention) {
    const recorded = recordArchiveNews(current, {
      source: {
        kind: "FACT",
        fact: fact.id,
        perspective: "DIRECT",
        perceivedAt: meeting.from,
      },
      receipt: { resident, receivedAt: meeting.until },
      allegedVersion: { version: 1, origin: "DIRECT_HISTORY" },
    });
    if (!recorded.ok) return recorded;
    current = recorded.value.archive;
    news.push(recorded.value.news);
  }
  return ok({ archive: current, news });
}

/**
 * Records one meeting as an archive occurrence and gives a private copy to
 * each resident in its attention set. Only those residents can see the
 * occurrence in a projection. Recording the same meeting twice is the
 * caller's responsibility to avoid; each call appends one occurrence.
 */
export function recordMeetingMemories(
  archive: VillageArchive,
  foundation: VillageFoundation,
  visits: VillageVisits,
  meetingId: MeetingEvent["eventId"],
): Result<MeetingMemories, VisitsError> {
  const archiveChecked = checkVillageArchive(archive);
  if (!archiveChecked.ok) {
    return err(visitsFailure("INVALID_ARCHIVE", { archiveError: archiveChecked.error }));
  }
  const visitsChecked = checkVillageVisits(foundation, visits);
  if (!visitsChecked.ok) return visitsChecked;
  const meeting = visitsChecked.value.meetings.find((candidate) => candidate.eventId === meetingId);
  if (meeting === undefined) {
    return err(visitsFailure("UNKNOWN_MEETING", { eventId: meetingId }));
  }
  const stored = consolidateArchiveFact(archiveChecked.value, meetingFactInput(meeting));
  if (!stored.ok) {
    return err(visitsFailure("ARCHIVE_ERROR", { eventId: meetingId, archiveError: stored.error }));
  }
  const copies = recordCopies(stored.value.archive, stored.value.fact, meeting);
  if (!copies.ok) {
    return err(visitsFailure("ARCHIVE_ERROR", { eventId: meetingId, archiveError: copies.error }));
  }
  return ok({
    archive: copies.value.archive,
    fact: stored.value.fact,
    news: copies.value.news,
  });
}
