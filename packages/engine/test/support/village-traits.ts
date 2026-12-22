/** Synthetic lessons, observations and personal exercises for PSI-04. */
import { emptyVillageArchive } from "../../src/village/archive.ts";
import { SECONDS_PER_DAY } from "../../src/village/calendar.ts";
import { indexVillageEpisodes } from "../../src/village/episodes.ts";
import { createVillageFamily, recordFamilyEvents } from "../../src/village/family.ts";
import { advanceLife, createVillageLifeState } from "../../src/village/life.ts";
import { createVillageNeeds } from "../../src/village/needs.ts";
import { instant, startOfDay, value } from "./village.ts";
import {
  factInput,
  factNewsSource,
  field,
  newsInput,
  newsSource,
  recordFactOk,
  recordNewsOk,
  residentReader,
} from "./village-archive.ts";
import { factId, parentOf, residentId } from "./village-foundation.ts";
import { createLife, lifeFixture } from "./village-life.ts";
import { OPEN, START, needsContext } from "./village-needs.ts";

const key = { low: 101, high: 202 };
const cohort = lifeFixture([
  { kind: "EXACT", instant: startOfDay(-5 * 365) },
  { kind: "EXACT", instant: startOfDay(-5 * 365) },
  { kind: "EXACT", instant: startOfDay(-36 * 365) },
  { kind: "EXACT", instant: startOfDay(-37 * 365) },
  { kind: "UNKNOWN", step: 7 },
]);
const opening = createLife(cohort, instant(0));
const ancestry = [parentOf(2, 0), parentOf(2, 1), parentOf(3, 0), parentOf(3, 1)];
const family = value(createVillageFamily(opening, { key, ancestry }));
const CHANGE = START + SECONDS_PER_DAY;

function care(fact: number, source: number, at: number) {
  return {
    kind: "CARE",
    source: residentId(source),
    target: residentId(0),
    fact: factId(fact),
    at: instant(at),
  } as const;
}

function currentFamily(at: number) {
  const life = value(advanceLife(opening, instant(at)));
  const end = { kind: "END", fact: factId(31), link: factId(30), at: instant(CHANGE) } as const;
  const events = [care(30, 2, 0), end, care(32, 3, CHANGE)].filter((row) => row.at <= at);
  return { life, family: value(recordFamilyEvents(life, family, events)) };
}

export interface Exercise {
  readonly at: number;
  readonly channel?: string;
  readonly teacher?: number;
  readonly visible?: boolean;
  readonly serial?: number;
  readonly signal?: number;
  readonly importance?: number;
  readonly hidden?: boolean;
}

function perception(
  archive: ReturnType<typeof emptyVillageArchive>,
  row: Exercise,
  number: number,
  resident: number,
) {
  const { teacher, at } = row;
  const readers = [0, 1, 2, 3].map(residentReader);
  const fact = recordFactOk(
    archive,
    factInput({
      occurredAt: at,
      fields: [field({ attribute: "COUNT", value: row.serial ?? number, readers, visibleAt: at })],
    }),
  );
  const source = factNewsSource(fact.fact.id, row.visible ? "SEEN" : "DIRECT", at);
  if (teacher === undefined) {
    return recordNewsOk(fact.archive, newsInput({ source, recipient: resident, receivedAt: at }));
  }
  const first = recordNewsOk(
    fact.archive,
    newsInput({ source, recipient: teacher, receivedAt: at }),
  );
  return recordNewsOk(
    first.archive,
    newsInput({
      source: newsSource(first.news.id),
      recipient: resident,
      receivedAt: at,
    }),
  );
}

export function upbringing(rows: readonly Exercise[], at: number, resident = 0) {
  let archive = emptyVillageArchive();
  const impressions = [];
  const experiences = [];
  for (const [i, row] of rows.entries()) {
    const copy = perception(archive, row, i + 1, resident);
    archive = copy.archive;
    const reportedBy = row.hidden ? null : (row.teacher ?? null);
    impressions.push({
      resident,
      reportedBy,
      importance: row.importance ?? 10000,
      news: copy.news.id,
    });
    experiences.push({
      at: row.at,
      alias: i + 1,
      channel: row.channel ?? "HABIT",
      trait: "empathy",
      signal: row.signal ?? 10000,
    });
  }
  const episodes = value(indexVillageEpisodes(archive, { formatVersion: 1, impressions }));
  const context = { ...currentFamily(at), episodes };
  const document = { formatVersion: 1, resident, experiences };
  return { context, document };
}

/** Two blocks of practice, optionally compressed into a single day. */
export function exercises(count = 50, gap = SECONDS_PER_DAY) {
  return Array.from({ length: count }, (_, i) => ({ at: START + i + (i < 25 ? 0 : gap) }));
}

/** A verified household for a same-instant projection with the actual PSI-03 profile. */
export function emotionalBody() {
  const context = needsContext();
  const { foundation } = context;
  const interval = { earliest: startOfDay(-36 * 365), latest: startOfDay(-34 * 365) };
  const residents = foundation.identities.residents.map(({ id, bornAt }) => ({
    resident: id,
    birth:
      bornAt === null
        ? ({ certainty: "APPROXIMATE", interval } as const)
        : ({ certainty: "EXACT", instant: bornAt } as const),
  }));
  const life = value(
    createVillageLifeState(
      foundation.calendar,
      foundation.identities,
      { residents },
      instant(START),
    ),
  );
  const body = value(createVillageNeeds({ ...context, life }, OPEN));
  const kin = value(createVillageFamily(life, { key, ancestry: [] }));
  return { life, family: kin, body };
}
