/** Synthetic receipt chains for PSI-02. Every claim has a delivery in the archive. */
import {
  emptyVillageArchive,
  type ArchiveNewsId,
  type VillageArchive,
} from "../../src/village/archive.ts";
import {
  factInput,
  factNewsSource,
  field,
  newsInput,
  newsSource,
  recordFactOk,
  recordNewsOk,
  residentId,
  residentReader,
} from "./village-archive.ts";

interface Row {
  news: number;
  resident: number;
  proposition: number;
  action: "OBSERVE" | "REPORT" | "RETRACT" | "CORRECT";
  target: number | null;
  cue: "SELF" | "UNKNOWN" | "SPEAKER" | "CITED";
  trust: number;
  diagnosis: "OBSERVATION" | "RUMOR" | "LIE" | "MISTAKE";
}

interface Relay extends Partial<
  Pick<Row, "action" | "target" | "cue" | "trust" | "diagnosis" | "proposition">
> {
  at?: number;
  version?: number;
  anonymous?: boolean;
}

function payment(author: number) {
  const readers = Array.from({ length: 32 }, (_, i) => residentReader(i));
  return recordFactOk(
    emptyVillageArchive(),
    factInput({
      kind: "PAYMENT",
      author: { kind: "RESIDENT", resident: residentId(author) },
      fields: [field({ attribute: "AMOUNT", value: 7, readers })],
    }),
  );
}

function relayRow(news: number, resident: number, options: Relay): Row {
  return {
    news,
    resident,
    proposition: options.proposition ?? 7,
    action: options.action ?? "REPORT",
    target: options.target ?? null,
    cue: options.cue ?? "SPEAKER",
    trust: options.trust ?? 0,
    diagnosis: options.diagnosis ?? "RUMOR",
  };
}

class PaymentRecorder {
  private readonly seed: ReturnType<typeof payment>;
  private archive: VillageArchive;
  private readonly claims: Row[] = [];
  private readonly impressions: {
    news: number;
    resident: number;
    importance: number;
    reportedBy: number | null;
  }[] = [];

  constructor(author: number) {
    this.seed = payment(author);
    this.archive = this.seed.archive;
  }

  witness(resident: number, at = 100) {
    const source = factNewsSource(this.seed.fact.id, "DIRECT", at);
    const added = recordNewsOk(
      this.archive,
      newsInput({ source, recipient: resident, receivedAt: at }),
    );
    this.archive = added.archive;
    this.claims.push({
      news: added.news.id,
      resident,
      proposition: 7,
      action: "OBSERVE",
      cue: "SELF",
      target: null,
      diagnosis: "OBSERVATION",
      trust: 0,
    });
    return added.news.id;
  }

  tell(source: ArchiveNewsId, resident: number, options: Relay = {}) {
    const input = newsInput({
      source: newsSource(source),
      recipient: resident,
      receivedAt: options.at ?? 100,
      version: options.version ?? 1,
    });
    const added = recordNewsOk(this.archive, input);
    const speaker = this.archive.news[source]?.receipt.resident;
    this.archive = added.archive;
    const news = added.news.id;
    this.claims.push(relayRow(news, resident, options));
    this.impressions.push({
      news,
      resident,
      importance: 0,
      reportedBy: options.anonymous ? null : (speaker ?? null),
    });
    return news;
  }

  snapshot() {
    return {
      archive: this.archive,
      document: { formatVersion: 1, claims: [...this.claims] },
      impressions: { formatVersion: 1, impressions: [...this.impressions] },
    };
  }
}

/** Minimal recorder for one payment and any number of its private receipts. */
export function paymentClaims(author = 70) {
  return new PaymentRecorder(author);
}

/** Identical private reports despite changing the hidden author, root or intent. */
export function echoes(author: number, roots: 1 | 2, diagnosis: Row["diagnosis"] = "RUMOR") {
  const book = paymentClaims(author);
  const one = book.witness(1);
  const two = book.witness(2);
  for (let i = 0; i < 10; i++) {
    const source = roots === 2 && i % 2 === 1 ? two : one;
    book.tell(source, 3, { anonymous: true, cue: "UNKNOWN", diagnosis });
  }
  return book.snapshot();
}

/** An identified witness changes their account ten times, then withdraws it. */
export function successiveVersions() {
  const book = paymentClaims();
  const witness = book.witness(1);
  let target = book.tell(witness, 3);
  for (let version = 2; version <= 10; version++) {
    target = book.tell(witness, 3, { version });
  }
  book.tell(witness, 3, { action: "RETRACT", target, at: 101 });
  return book.snapshot();
}

/** A single set of named witnesses, just beyond the documented review bound. */
export function tooManyWitnesses() {
  const book = paymentClaims();
  for (let i = 1; i <= 17; i++) book.tell(book.witness(i), 0);
  return book.snapshot();
}
