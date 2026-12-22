/** Directed social consequences beyond one encounter (DIL-02, ADR 0084). */
import { toBipolarBp } from "../domain/bp.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { SECONDS_PER_DAY, type Instant } from "./calendar.ts";
import { checkVillageLedger } from "./ledger-check.ts";
import {
  CLOSE,
  OPEN,
  MEDIATOR,
  REFUSE,
  FORGIVE,
  evidence,
  ownRepairs,
} from "./relationship-evidence.ts";
import { answer, heard, settle } from "./relationship-promise.ts";
import {
  relationshipSchema,
  type Book,
  type Contact,
  type Dispute,
  type Event,
  type Notice,
  type Pair,
  type Review,
  type VillageRelationship,
  type VillageRelationshipContext,
  type VillageRelationshipError,
} from "./relationship-schema.ts";

export type {
  VillageRelationship,
  VillageRelationshipContext,
  VillageRelationshipError,
  VillageRelationshipRequest,
} from "./relationship-schema.ts";

const CONFLICT_WINDOW = 30 * SECONDS_PER_DAY;
const HARM = 1500;
const REPUTATION_LOSS = 1000;

function initial(proposition: number): Dispute {
  return {
    proposition,
    version: null,
    hurtAt: null,
    flaredAt: null,
    debt: null,
    forgivenAt: null,
    witnesses: [],
    revisions: [],
  };
}

function witnesses(item: Review) {
  const accepted = item.review.alternatives.find((alt) => alt.version === item.topic.adverse);
  if (!accepted) return [];
  return accepted.evidence
    .filter((entry) => entry.receivedAt === item.at)
    .map((entry) => entry.origin)
    .filter((id) => id !== null)
    .sort((a, b) => a - b);
}

function harm(book: Book, record: Dispute, item: Review) {
  const first = record.hurtAt === null;
  const newcomers = witnesses(item).filter((id) => !record.witnesses.includes(id));
  if (!first && !newcomers.length) return;
  record.flaredAt = item.at;
  record.witnesses.push(...newcomers);
  if (!first) return;
  record.hurtAt = item.at;
  if (item.topic.injured !== book.pair.resident) return;
  record.debt = "OPEN";
  book.trust = toBipolarBp(book.trust - HARM);
}

function revise(book: Book, item: Review) {
  const record = book.disputes.get(item.key) ?? initial(item.key);
  const version = item.review.acceptedVersion;
  if (version !== record.version || !record.revisions.length)
    record.revisions.push({ at: item.at, version });
  record.version = version;
  if (version === item.topic.adverse) harm(book, record, item);
  book.disputes.set(item.key, record);
}

function contact(book: Book, item: Notice) {
  if (item.key !== 0) return false;
  if (item.flag === MEDIATOR) {
    if (item.code === book.pair.other || item.code === book.pair.resident) return false;
    book.contact = "MEDIATED";
    book.mediator = item.code;
  } else {
    if (item.code !== 0) return false;
    book.contact = item.flag === OPEN ? "DIRECT" : "CLOSED";
    book.mediator = null;
  }
  book.mediatedAt = null;
  return true;
}

function decision(book: Book, item: Notice) {
  if (item.flag >= CLOSE && item.flag <= MEDIATOR) return contact(book, item);
  if (item.flag <= REFUSE) return answer(book, item);
  if (item.flag === FORGIVE) {
    const record = book.disputes.get(item.key);
    if (record?.debt && item.code === 0) record.forgivenAt ??= item.at;
  } else settle(book, item);
  return true;
}

function apply(book: Book, item: Event) {
  if (item.kind === "DECISION") return decision(book, item);
  if (item.kind === "BELIEF") revise(book, item);
  else heard(book, item);
  return true;
}

function options({ contact, mediatedAt }: Contact): VillageRelationship["options"] {
  if (contact === "DIRECT") return ["WAIT", "SPEAK"];
  if (contact === "MEDIATED" && mediatedAt !== null) return ["WAIT", "ANSWER_MEDIATOR"];
  return ["WAIT"];
}

function refresh(book: Book, ctx: VillageRelationshipContext, at: Instant) {
  for (const record of book.disputes.values()) {
    const current = ctx.claims.read({
      resident: book.pair.resident,
      proposition: record.proposition,
      at,
    });
    if (!current.ok) return false;
    record.version = current.value.acceptedVersion;
  }
  return true;
}

function snapshot(book: Book, ctx: VillageRelationshipContext, at: Instant): VillageRelationship {
  const { pair, trust, contact, mediator, mediatedAt } = book;
  const { resident, other } = pair;
  const disputes = [...book.disputes.values()].sort((a, b) => a.proposition - b.proposition);
  const active = disputes.filter(
    (row) => row.flaredAt !== null && at - row.flaredAt < CONFLICT_WINDOW,
  );
  const promises = [...book.promises.values()].sort((a, b) => a.at - b.at || a.id - b.id);
  return {
    formatVersion: 1,
    resident,
    other,
    at,
    trust,
    reputation: toBipolarBp(0 - active.length * REPUTATION_LOSS),
    conflict: active.length > 0,
    disputes,
    promises,
    ownRepairs: ownRepairs(ctx.conscience, pair, at),
    contact,
    mediator,
    mediatedAt,
    options: options(book),
  };
}

function start(pair: Pair, ledger: Book["ledger"]): Book {
  return {
    pair,
    ledger,
    trust: pair.trust,
    contact: "DIRECT",
    mediator: null,
    mediatedAt: null,
    promises: new Map(),
    disputes: new Map(),
    operations: new Set(),
  };
}

/** Replay one direction through a closed instant. No world or random stream is advanced. */
export function villageRelationshipAt(
  ctx: VillageRelationshipContext,
  raw: unknown,
  at: Instant,
): Result<VillageRelationship, VillageRelationshipError> {
  const input = relationshipSchema.safeParse(raw);
  if (!input.success || !Number.isSafeInteger(at) || at < input.data.since)
    return err({ code: "INVALID_RELATIONSHIP" });
  if (ctx.ledger && !checkVillageLedger(ctx.ledger).ok) return err({ code: "INVALID_HISTORY" });
  const book = start(input.data, ctx.ledger);
  const events = evidence(ctx, input.data, at);
  if (!events?.every((item) => apply(book, item))) return err({ code: "INVALID_HISTORY" });
  if (!refresh(book, ctx, at)) return err({ code: "INVALID_HISTORY" });
  return ok(snapshot(book, ctx, at));
}

/** Coordinator-only consent check. Presence, attention and turn admission remain independent. */
export function canDiscussDirectly(
  first: VillageRelationship,
  second: VillageRelationship,
): boolean {
  return (
    first.at === second.at &&
    first.resident === second.other &&
    first.other === second.resident &&
    first.contact === "DIRECT" &&
    second.contact === "DIRECT"
  );
}
