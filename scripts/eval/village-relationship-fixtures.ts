/** Reusable paired controls. Recreate all authority outputs on the other side of the JSON cut. */
import {
  consolidateArchiveFact,
  createVillageLedger,
  emptyVillageArchive,
  indexVillageClaims,
  parseVillageArchive,
  proposeVillageConduct,
  recordArchiveNews,
  recordVillageExchange,
  runLedgerOrders,
  villageConscienceAt,
  type ArchiveField,
  type ArchiveNewsId,
  type VillageArchive,
  type VillageClaimRecord,
  type VillageRelationshipRequest,
} from "@ai-fantasy/engine";
import {
  accountOf,
  characterOf,
  instantOf,
  must,
  operationOf,
  residentOf,
} from "./village-encounter-fixtures.ts";
import { commitment, exchangeAt, foundation, key, report } from "./village-exchange-cases.ts";
import { loadOpening } from "./village-ledgers.ts";
import {
  DANGER,
  HISTORY,
  WORD,
  opportunities,
  reopened,
  request,
} from "./village-principles-fixtures.ts";
import { DRAW, START } from "./village-risk-fixtures.ts";

export const LATE = START + 31 * 86400;
export const PAIR: VillageRelationshipRequest = {
  formatVersion: 1,
  resident: 4,
  other: 0,
  since: START - 100,
  trust: 4000,
  disputes: [{ proposition: 7, adverse: 1, injured: 4 }],
  promises: [{ id: 9, meeting: 19, archiveFact: 0, proposition: 7 }],
};
export const ACCEPT = { flag: 8023, term: 9, at: START + 20 };
export const REFUSE = { ...ACCEPT, flag: 8024 };
export const FORGIVE = { flag: 8025, term: 7, at: START + 25 };
export const RECEIPT = { flag: 8026, term: 9, code: 22, at: START + 50 };
export const BLOCK = { flag: 8020, term: 0, at: START, other: 5 };
export const MEDIATE = { ...BLOCK, flag: 8022, at: START + 5 };

export interface Signal {
  flag: number;
  term: number;
  at: number;
  code?: number;
  other?: number;
}

function personal(archive: VillageArchive, item: Signal) {
  const resident = residentOf(4);
  const at = instantOf(item.at);
  const data = [item.flag, item.term, item.code ?? 0, item.other ?? 0];
  const keys = ["FLAG", "TERM", "VALUE", "AMOUNT"] as const;
  const fields = keys.map((attribute, i): ArchiveField => ({
    attribute,
    value: data[i] ?? 0,
    visibleAt: at,
    origin: "DIRECT_HISTORY",
    subject: { kind: "RESIDENT", resident },
    cause: null,
    readers: [{ kind: "RESIDENT", resident }],
  }));
  const entry = must(
    consolidateArchiveFact(archive, {
      kind: "OBSERVATION",
      occurredAt: at,
      consolidatedAt: at,
      author: { kind: "AUTHORITY", authority: "ENGINE" },
      participants: [resident],
      causes: [],
      fields,
    }),
  );
  return must(
    recordArchiveNews(entry.archive, {
      source: { kind: "FACT", fact: entry.fact.id, perceivedAt: at, perspective: "DIRECT" },
      receipt: { resident, receivedAt: at },
      allegedVersion: { version: 1, origin: "DIRECT_HISTORY" },
    }),
  ).archive;
}

export function decisions(rows: Signal[], replay: boolean) {
  const archive = rows.reduce(personal, emptyVillageArchive());
  return must(parseVillageArchive(reopened(archive, replay)));
}

function disputedFact() {
  const at = instantOf(START);
  const readers = [1, 2, 4, 5].map((id) => ({
    kind: "RESIDENT" as const,
    resident: residentOf(id),
  }));
  return must(
    consolidateArchiveFact(emptyVillageArchive(), {
      kind: "OCCURRENCE",
      occurredAt: at,
      consolidatedAt: at,
      author: { kind: "RESIDENT", resident: residentOf(0) },
      participants: [residentOf(0)],
      causes: [],
      fields: [
        {
          attribute: "COUNT",
          value: 17,
          visibleAt: at,
          origin: "DIRECT_HISTORY",
          subject: { kind: "SELF" },
          cause: null,
          readers,
        },
      ],
    }),
  );
}

class Recipients {
  private readonly original = disputedFact();
  private archive = this.original.archive;
  private readonly claims: VillageClaimRecord[] = [];
  private readonly impressions: {
    news: number;
    resident: number;
    importance: number;
    reportedBy: number;
  }[] = [];
  witness(id: number, time: number) {
    const at = instantOf(time);
    const copy = must(
      recordArchiveNews(this.archive, {
        source: {
          kind: "FACT",
          fact: this.original.fact.id,
          perceivedAt: at,
          perspective: "DIRECT",
        },
        receipt: { resident: residentOf(id), receivedAt: at },
        allegedVersion: { version: 1, origin: "DIRECT_HISTORY" },
      }),
    );
    this.archive = copy.archive;
    return copy.news.id;
  }
  tell(source: ArchiveNewsId, resident: number, time: number, target: number | null = null) {
    const reportedBy = this.archive.news[source]?.receipt.resident;
    if (reportedBy === undefined) throw new Error("Missing witness");
    const copy = must(
      recordArchiveNews(this.archive, {
        source: { kind: "NEWS", news: source },
        receipt: { resident: residentOf(resident), receivedAt: instantOf(time) },
        allegedVersion: { version: 1, origin: "DIRECT_HISTORY" },
      }),
    );
    this.archive = copy.archive;
    const news = copy.news.id;
    this.claims.push({
      news,
      resident,
      proposition: 7,
      action: target === null ? "REPORT" : "RETRACT",
      target,
      cue: "SPEAKER",
      trust: 0,
      diagnosis: "RUMOR",
    });
    this.impressions.push({ news, resident, reportedBy, importance: 0 });
    return news;
  }
  saved() {
    return {
      archive: this.archive,
      document: { formatVersion: 1, claims: this.claims },
      annotations: { formatVersion: 1, impressions: this.impressions },
    };
  }
}

export function accounts(replay: boolean, retract: boolean, witness: boolean, aged = false) {
  const book = new Recipients();
  const first = book.witness(1, START);
  const second = book.witness(2, aged ? START : LATE - 1);
  const target = book.tell(first, 4, START);
  book.tell(first, 5, START);
  if (retract) book.tell(first, 4, START + 1, target);
  if (witness) book.tell(second, 4, LATE);
  const { archive, document, annotations } = book.saved();
  return must(
    indexVillageClaims(
      reopened(archive, replay),
      reopened(document, replay),
      reopened(annotations, replay),
    ),
  );
}

export function world(replay: boolean) {
  const initial = loadOpening();
  const accounts = [0, 4].map((id, i) => ({
    account: accountOf(i),
    holder: { kind: "RESIDENT" as const, resident: residentOf(id) },
  }));
  const book = must(createVillageLedger(foundation, { ...initial, accounts }));
  const resource = book.resources[0]?.resource;
  if (resource === undefined) throw new Error("Missing currency");
  const order = {
    kind: "TRANSFER" as const,
    operationId: operationOf(22),
    from: accountOf(0),
    to: accountOf(1),
    resource,
    amount: 10,
  };
  const ledger = must(
    runLedgerOrders(book, { instant: instantOf(START + 40), orders: [order] }),
  ).ledger;
  const terms = { kind: "PAYMENT", quantity: 10, resource };
  const decision = exchangeAt(true, commitment, START + 10);
  const promise = must(recordVillageExchange({ decision }, reopened({ ...key, terms }, replay)));
  const topic = { type: "PERSON" as const, person: characterOf(2) };
  const appeal = exchangeAt(true, { ...report, topic }, LATE, 28);
  const mediation = must(
    recordVillageExchange({ decision: appeal }, reopened({ ...key, meeting: 28 }, replay)),
  );
  return { ledger, exchanges: replay ? [mediation, promise] : [promise, mediation] };
}

export function actor(replay: boolean) {
  const build = opportunities(replay);
  const adjust = (row: (typeof HISTORY)[number]) =>
    row.flag === 7050 ? { ...row, cause: 4 } : { ...row, amount: 4 };
  const principle = { ...WORD, friend: 4 };
  const plan = { ...request(80), principle };
  const proposed = must(
    proposeVillageConduct(
      build(DANGER.map(adjust)),
      reopened(plan, replay),
      reopened(DRAW, replay),
    ),
  );
  const context = { ...build(HISTORY.map(adjust)), proposals: [proposed] };
  return must(villageConscienceAt(context, principle, instantOf(START + 30)));
}
