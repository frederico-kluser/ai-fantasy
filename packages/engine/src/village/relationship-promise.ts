/** A headline, loan disbursement, proposed remedy or acknowledgment cannot move money. */
import { toBipolarBp } from "../domain/bp.ts";
import type { VillageExchangeView } from "./exchanges.ts";
import type { LedgerParty, VillageLedger } from "./ledger-types.ts";
import { ACCEPT } from "./relationship-evidence.ts";
import type { Book, Commitment, Hearing, Notice } from "./relationship-schema.ts";

const FULFILLED = 500;

function directlyTo(view: VillageExchangeView, resident: number) {
  return view.targets !== "GROUP" && view.targets.length === 1 && view.targets[0] === resident;
}

function available(book: Book, proposition: number | null) {
  return proposition === null || book.disputes.get(proposition)?.debt === "OPEN";
}

function hearPromise(book: Book, row: Hearing) {
  const { view, at } = row;
  if (book.contact !== "DIRECT" || view.author !== book.pair.other) return;
  if (view.content?.kind !== "PROMISE" || view.content.terms?.kind !== "PAYMENT") return;
  const link = book.pair.promises.find((p) => p.meeting === row.key && p.archiveFact === row.code);
  if (!link) return;
  const { id, proposition } = link;
  if (!available(book, proposition)) return;
  const { resource, quantity } = view.content.terms;
  book.promises.set(id, {
    id,
    proposition,
    at,
    resource,
    quantity,
    answer: null,
    answeredAt: null,
    settledAt: null,
    operation: null,
  });
}

/** The resident must be the sole addressee. Mediation never reopens a direct channel. */
export function heard(book: Book, row: Hearing) {
  const { view } = row;
  if (!directlyTo(view, book.pair.resident)) return;
  if (view.content?.kind === "PROMISE") hearPromise(book, row);
  if (book.contact !== "MEDIATED" || view.author !== book.mediator) return;
  if (view.content?.kind === "REPORT" && view.content.subject === book.pair.other)
    book.mediatedAt = row.at;
}

export function answer(book: Book, row: Notice) {
  const promise = book.promises.get(row.key);
  if (!promise) return true;
  const choice = row.flag === ACCEPT ? "ACCEPTED" : "REJECTED";
  if (promise.answer !== null) return choice === promise.answer;
  if (book.contact !== "DIRECT" || row.code !== 0 || row.at <= promise.at) return true;
  promise.answer = choice;
  promise.answeredAt = row.at;
  if (choice === "REJECTED") book.contact = "CLOSED";
  return true;
}

function owned(ledger: VillageLedger, party: LedgerParty, resident: number) {
  if (party.kind !== "ACCOUNT") return false;
  const holder = ledger.accounts.find((item) => item.account === party.account)?.holder;
  return holder?.kind === "RESIDENT" && holder.resident === resident;
}

function applied(book: Book, promise: Commitment, item: Notice) {
  const ledger = book.ledger;
  if (!ledger || promise.answeredAt === null) return false;
  const line = ledger.entries.find(
    (entry) => entry.operationId === item.code && entry.kind === "TRANSFER",
  );
  if (!line || line.instant <= promise.answeredAt || line.instant > item.observedAt) return false;
  if (line.resource !== promise.resource || line.amount !== promise.quantity) return false;
  const currency = ledger.resources.some(
    (record) => record.resource === line.resource && record.kind === "CURRENCY",
  );
  return (
    currency &&
    owned(ledger, line.from, book.pair.other) &&
    owned(ledger, line.to, book.pair.resident)
  );
}

/** One personal receipt, one committed transfer and at most one recovery for each remedy. */
export function settle(book: Book, item: Notice) {
  const promise = book.promises.get(item.key);
  if (promise?.answer !== "ACCEPTED" || promise.settledAt !== null) return;
  if (book.operations.has(item.code) || !applied(book, promise, item)) return;
  const dispute = promise.proposition === null ? null : book.disputes.get(promise.proposition);
  if (dispute?.debt === "SETTLED") return;
  if (dispute) dispute.debt = "SETTLED";
  promise.settledAt = item.at;
  promise.operation = item.code;
  book.operations.add(item.code);
  book.trust = toBipolarBp(book.trust + FULFILLED);
}
