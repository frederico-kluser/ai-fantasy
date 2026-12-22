/** The teacher observes each exercise first. Only the student's own copy is classified. */
import {
  consolidateArchiveFact,
  emptyVillageArchive,
  recordArchiveNews,
  toInstant,
  type ArchiveReader,
  type Instant,
  type ResidentId,
  type VillageArchive,
} from "@ai-fantasy/engine";

import { must } from "./village-encounter-fixtures.ts";

export interface Journal {
  readonly archive: VillageArchive;
  readonly impressions: readonly unknown[];
  readonly experiences: readonly unknown[];
}

export function emptyJournal(): Journal {
  return { archive: emptyVillageArchive(), impressions: [], experiences: [] };
}

interface Lesson {
  readonly student: ResidentId;
  readonly teacher: ResidentId;
  readonly at: Instant;
  readonly number: number;
}

function exercise(archive: VillageArchive, lesson: Lesson) {
  const { student, teacher, at, number } = lesson;
  const participants = [student, teacher];
  const readers = participants.map((resident): ArchiveReader => ({ kind: "RESIDENT", resident }));
  return must(
    consolidateArchiveFact(archive, {
      kind: "OCCURRENCE",
      occurredAt: at,
      consolidatedAt: at,
      author: { kind: "AUTHORITY", authority: "ENGINE" },
      participants,
      causes: [],
      fields: [
        {
          attribute: "COUNT",
          value: number,
          subject: { kind: "SELF" },
          origin: "DIRECT_HISTORY",
          cause: null,
          readers,
          visibleAt: at,
        },
      ],
    }),
  );
}

function tell(archive: VillageArchive, lesson: Lesson) {
  const { student, teacher, at } = lesson;
  const event = exercise(archive, lesson);
  const allegedVersion = { version: 1, origin: "DIRECT_HISTORY" } as const;
  const seen = must(
    recordArchiveNews(event.archive, {
      source: { kind: "FACT", fact: event.fact.id, perspective: "DIRECT", perceivedAt: at },
      receipt: { resident: teacher, receivedAt: at },
      allegedVersion,
    }),
  );
  return must(
    recordArchiveNews(seen.archive, {
      source: { kind: "NEWS", news: seen.news.id },
      receipt: { resident: student, receivedAt: at },
      allegedVersion,
    }),
  );
}

/** One numbered opportunity every ten minutes, with personal aliases in this short case. */
export function teach(
  journal: Journal,
  student: ResidentId,
  teacher: ResidentId,
  start: number,
  count: number,
): Journal {
  let archive = journal.archive;
  const impressions = [...journal.impressions];
  const experiences = [...journal.experiences];
  for (let i = 0; i < count; i++) {
    const number = experiences.length + 1;
    const at = must(toInstant(start + i * 600));
    const copy = tell(archive, { student, teacher, at, number });
    archive = copy.archive;
    impressions.push({
      news: copy.news.id,
      resident: student,
      importance: 10000,
      reportedBy: teacher,
    });
    experiences.push({ at, alias: number, channel: "LESSON", trait: "empathy", signal: 10000 });
  }
  return { archive, impressions, experiences };
}
