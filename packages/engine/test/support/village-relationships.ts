/** Genuine DIL-01 hearings, PSI-02 versions, private decisions and LAR-04 settlements. */
import { emptyVillageArchive, type VillageArchive } from "../../src/village/archive.ts";
import { indexVillageClaims } from "../../src/village/claims.ts";
import { recordVillageExchange } from "../../src/village/exchanges.ts";
import { createVillageLedger } from "../../src/village/ledger.ts";
import { proposeVillageConduct, villageConscienceAt } from "../../src/village/principles.ts";
import { idOf } from "./scene.ts";
import { instant, value } from "./village.ts";
import {
  factInput,
  factNewsSource,
  field,
  newsInput,
  recordFactOk,
  recordNewsOk,
  residentId,
  residentReader,
} from "./village-archive.ts";
import { paymentClaims } from "./village-claims.ts";
import { WHISPER } from "./village-encounter.ts";
import { AT, issue, opening, REQUEST } from "./village-exchanges.ts";
import { baseFoundation } from "./village-foundation.ts";
import { accountId, ledgerOpening, runLedgerOk, transferOrder } from "./village-ledgers.ts";
import {
  ATTEMPT,
  BREACH,
  DRAW,
  PLAN,
  REJECTION,
  WARNING,
  WORD,
  moralScene,
} from "./village-principles.ts";

export const LATE = AT + 31 * 86400;
export const PROMISE = { id: 9, meeting: 19, archiveFact: 0, proposition: 7 };
export const PAIR = {
  formatVersion: 1,
  resident: 4,
  other: 0,
  trust: 4000,
  since: AT - 100,
  disputes: [{ proposition: 7, adverse: 1, injured: 4 }],
  promises: [PROMISE],
};
export const ACCEPT = { flag: 8023, term: 9, at: AT + 20 };
export const REFUSE = { ...ACCEPT, flag: 8024 };
export const FORGIVE = { flag: 8025, term: 7, at: AT + 25 };
export const RECEIPT = { flag: 8026, term: 9, code: 22, at: AT + 50 };
export const OPEN = { flag: 8021, term: 0, at: LATE };

interface Signal {
  flag: number;
  term: number;
  at: number;
  code?: number;
  resident?: number;
  other?: number;
  fragment?: boolean;
  delivered?: number;
  claimBy?: number;
}

function add(archive: VillageArchive, item: Signal) {
  const { at, flag, term, code = 0, resident = 4, other = 0 } = item;
  const common = {
    visibleAt: at,
    readers: [residentReader(resident)],
    subject: { kind: "RESIDENT" as const, resident: residentId(resident) },
  };
  const fields = [
    field({ ...common, attribute: "FLAG", value: flag }),
    field({ ...common, attribute: "TERM", value: term }),
    field({ ...common, attribute: "VALUE", value: code }),
    field({ ...common, attribute: "AMOUNT", value: other }),
  ];
  const author =
    item.claimBy === undefined
      ? { kind: "AUTHORITY" as const, authority: "ENGINE" as const }
      : { kind: "RESIDENT" as const, resident: residentId(item.claimBy) };
  const entry = recordFactOk(archive, factInput({ occurredAt: at, fields, author }));
  const source = factNewsSource(entry.fact.id, item.fragment ? "SEEN" : "DIRECT", at);
  return recordNewsOk(
    entry.archive,
    newsInput({ source, recipient: resident, receivedAt: item.delivered ?? at }),
  ).archive;
}

export function versions(withdraw = true, witness = false) {
  const book = paymentClaims(0);
  const first = book.witness(1, AT);
  const target = book.tell(first, 4, { at: AT });
  book.tell(first, 5, { at: AT });
  if (withdraw) book.tell(first, 4, { at: AT + 1, action: "RETRACT", target });
  if (witness) book.tell(book.witness(2, LATE - 1), 4, { at: LATE });
  const { archive, document, impressions } = book.snapshot();
  return value(indexVillageClaims(archive, document, impressions));
}

export function promised(meeting = 19, at = AT + 10, report = false) {
  const act = report
    ? { ...WHISPER, act: "TELL" as const }
    : { ...REQUEST, act: "OFFER" as const, object: "PROMISE" as const };
  const decision = issue(opening(true, at, meeting), act);
  const terms = { kind: "PAYMENT", resource: 0, quantity: 10 };
  return value(
    recordVillageExchange({ decision }, { formatVersion: 1, meeting, archiveFact: 0, terms }),
  );
}

export function mediation() {
  const act = {
    ...WHISPER,
    act: "TELL" as const,
    topic: { type: "PERSON" as const, person: idOf(2) },
  };
  const decision = issue(opening(true, LATE, 28), act);
  return value(
    recordVillageExchange({ decision }, { formatVersion: 1, meeting: 28, archiveFact: 0 }),
  );
}

export function paid(amount = 10, at = AT + 40, reverse = false) {
  const accounts = [0, 4].map((id, i) => ({
    account: accountId(i),
    holder: { kind: "RESIDENT" as const, resident: residentId(id) },
  }));
  const initial = value(createVillageLedger(baseFoundation(), { ...ledgerOpening(), accounts }));
  const first = transferOrder(22, Number(reverse), Number(!reverse), 0, amount);
  const ledger = runLedgerOk(initial, at, [first]).ledger;
  return runLedgerOk(ledger, at + 20, [transferOrder(23, 0, 1, 0, 10)]).ledger;
}

export function relationContext(signals: Signal[] = []) {
  const archive = signals.reduce(add, emptyVillageArchive());
  return { archive, claims: versions(), exchanges: [promised()], ledger: paid() };
}

export function conscience(at: number) {
  const warning = { ...WARNING, cause: 4 };
  const word = { ...WORD, friend: 4 };
  const plan = { ...PLAN, principle: word };
  const proposed = value(proposeVillageConduct(moralScene([warning]).context, plan, DRAW));
  const history = [
    warning,
    ...[BREACH, ATTEMPT, REJECTION].map((notice) => ({ ...notice, amount: 4 })),
  ];
  const ctx = { ...moralScene(history).context, proposals: [proposed] };
  return value(villageConscienceAt(ctx, word, instant(at)));
}
