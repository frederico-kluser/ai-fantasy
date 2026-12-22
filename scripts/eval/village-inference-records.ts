/** A private exchange, a later disclosure and a pair of conflicting speakers (MEN-01). */
import {
  consolidateArchiveFact,
  emptyVillageArchive,
  parseVillageArchive,
  recordArchiveNews,
  type VillageArchive,
  type VillageClaimRecord,
} from "@ai-fantasy/engine";
import { z } from "zod";

import { instantOf, must, residentOf } from "./village-encounter-fixtures.ts";

const envelope = z.strictObject({
  archive: z.unknown(),
  impressions: z.array(z.unknown()),
  claims: z.array(z.unknown()),
});

export interface Journal {
  readonly archive: VillageArchive;
  readonly impressions: readonly unknown[];
  readonly claims: readonly unknown[];
}

/** A restored prefix is rechecked by ARQ-01, then indexed again by PSI-01 and PSI-02. */
export function reopen(journal: Journal): Journal {
  const copy = envelope.parse(JSON.parse(JSON.stringify(journal)));
  return { ...copy, archive: must(parseVillageArchive(copy.archive)) };
}

function fact(at: number, version: number, participants = [0, 1, 2]) {
  const moment = instantOf(at);
  const readers = participants.map((id) => ({
    kind: "RESIDENT" as const,
    resident: residentOf(id),
  }));
  return must(
    consolidateArchiveFact(emptyVillageArchive(), {
      kind: "OCCURRENCE",
      occurredAt: moment,
      consolidatedAt: moment,
      author: { kind: "AUTHORITY", authority: "ENGINE" },
      participants: [residentOf(1)],
      causes: [],
      fields: [
        {
          attribute: "VALUE",
          value: version,
          subject: { kind: "SELF" },
          origin: "DIRECT_HISTORY",
          cause: null,
          readers,
          visibleAt: moment,
        },
      ],
    }),
  );
}

function witness(archive: VillageArchive, resident: number, at: number) {
  const original = archive.facts[0];
  if (!original) throw new Error("Missing initial occurrence");
  const moment = instantOf(at);
  return must(
    recordArchiveNews(archive, {
      source: { kind: "FACT", fact: original.id, perspective: "DIRECT", perceivedAt: moment },
      receipt: { resident: residentOf(resident), receivedAt: moment },
      allegedVersion: { version: original.fields[0]?.value ?? 1, origin: "DIRECT_HISTORY" },
    }),
  );
}

type Intent = VillageClaimRecord["diagnosis"];
interface Message {
  readonly source: number;
  readonly resident: number;
  readonly at: number;
  readonly version: number;
  readonly trust: number;
  readonly diagnosis: Intent;
  readonly cue: "SPEAKER" | "CITED";
}

function tell(journal: Journal, proposition: number, message: Message): Journal {
  const { source, resident, at, version, trust, diagnosis, cue } = message;
  const root = journal.archive.news[source];
  if (!root) throw new Error("Missing message");
  const item = must(
    recordArchiveNews(journal.archive, {
      source: { kind: "NEWS", news: root.id },
      receipt: { resident: residentOf(resident), receivedAt: instantOf(at) },
      allegedVersion: { version, origin: "DIRECT_HISTORY" },
    }),
  );
  const news = item.news.id;
  const claim: VillageClaimRecord = {
    news,
    resident,
    proposition,
    action: "REPORT",
    target: null,
    cue,
    trust,
    diagnosis,
  };
  const impression = { news, resident, reportedBy: root.receipt.resident, importance: 0 };
  return {
    archive: item.archive,
    claims: [...journal.claims, claim],
    impressions: [...journal.impressions, impression],
  };
}

/** One and two exchange information. Resident zero has no receipt of their conversation. */
export function secretPrefix(at: number, proposition: number, version: number) {
  const event = fact(at, 1);
  const owner = witness(event.archive, 1, at);
  const journal = { archive: owner.archive, claims: [], impressions: [] };
  return tell(journal, proposition, {
    source: owner.news.id,
    resident: 2,
    at,
    version,
    trust: 0,
    diagnosis: "RUMOR",
    cue: "SPEAKER",
  });
}

/** The only clue for zero is delivered after the prefix has been saved. */
export function disclose(prefix: Journal, proposition: number, at: number) {
  const message = prefix.archive.news[1];
  if (!message) throw new Error("Missing private exchange");
  return tell(prefix, proposition, {
    source: message.id,
    resident: 0,
    at,
    version: message.allegedVersion.version,
    trust: 0,
    diagnosis: "RUMOR",
    cue: "CITED",
  });
}

/** Both first receive version two. Each tells the other version one. */
export function competing(at: number, proposition: number, diagnosis: Intent): Journal {
  const event = fact(at, 2);
  const a = witness(event.archive, 0, at);
  const b = witness(a.archive, 1, at);
  const c = witness(b.archive, 2, at);
  let journal: Journal = { archive: c.archive, claims: [], impressions: [] };
  for (const [sender, recipient] of [
    [a.news.id, 1],
    [b.news.id, 0],
  ] as const) {
    journal = tell(journal, proposition, {
      source: sender,
      resident: recipient,
      at,
      version: 1,
      trust: 0,
      diagnosis,
      cue: "SPEAKER",
    });
    journal = tell(journal, proposition, {
      source: c.news.id,
      resident: recipient,
      at,
      version: 2,
      trust: 10000,
      diagnosis: "RUMOR",
      cue: "SPEAKER",
    });
  }
  return journal;
}

/** A vacancy is advertised to zero while a different private exchange may say it has closed. */
export function vacancy(at: number, proposition: number, version: number) {
  return tell(secretPrefix(at, proposition, version), proposition, {
    source: 0,
    resident: 0,
    at,
    version: 1,
    trust: 0,
    diagnosis: "RUMOR",
    cue: "SPEAKER",
  });
}

/** Five independent identified speakers. Their support counts define a synthetic frequency. */
export function accessReports(at: number, proposition: number, positive: number) {
  const event = fact(at, 1, [0, 1, 2, 3, 4, 5]);
  let journal: Journal = { archive: event.archive, claims: [], impressions: [] };
  for (let id = 1; id <= 5; id++) {
    const report = witness(journal.archive, id, at);
    journal = tell({ ...journal, archive: report.archive }, proposition, {
      source: report.news.id,
      resident: 0,
      at,
      version: id <= positive ? 1 : 2,
      trust: 0,
      diagnosis: "RUMOR",
      cue: "SPEAKER",
    });
  }
  return journal;
}
