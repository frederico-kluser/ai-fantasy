/** Whole-history controls. The external timer is deliberately outside the deterministic result. */
import assert from "node:assert/strict";
import {
  hashState,
  parseVillageLedger,
  proveVillageLoan,
  quoteVillageCredit,
  runVillageCredit,
  type VillageCreditBook,
  type VillageCreditContext,
} from "@ai-fantasy/engine";
import { must } from "./village-encounter-fixtures.ts";
import { at } from "./village-exchange-cases.ts";
import {
  contract,
  creditOpening,
  cutoff,
  first,
  notice,
  second,
  signatures,
} from "./village-credit-cases.ts";

function compare(ctx: VillageCreditContext) {
  const known = { ...contract, policy: { kind: "KNOWN", limit: 32 } };
  const copies = [
    notice(1),
    notice(2),
    notice(3),
    notice(4),
    notice(5),
    notice(4, 4),
    notice(4, 0, at + 1),
  ];
  const quotes = copies.map((archive) => must(quoteVillageCredit({ ...ctx, archive }, known)));
  const available = [
    must(quoteVillageCredit(ctx, contract)).available,
    must(quoteVillageCredit(ctx, { ...contract, policy: { kind: "FIXED", limit: 29 } })).available,
    must(quoteVillageCredit(ctx, known)).available,
    ...quotes.map((row) => row.available),
  ];
  assert.deepEqual(available, [100, 29, 28, 33, 23, 23, 25, 30, 28, 28]);
  return { available, copies: quotes.map((row) => row.evidence) };
}

function amendment(book: VillageCreditBook, forgive: boolean) {
  const change = forgive ? { kind: "FORGIVE", amount: 5 } : { kind: "EXTEND", due: 14 * at };
  const proposal = {
    kind: "PROPOSE",
    actor: 4,
    id: 8,
    at: first + 3,
    installment: 1,
    revision: 3,
    change,
  };
  const prior = book.installments[0];
  assert.ok(prior);
  const seal = hashState({ contract: book.offer.seal, proposal, prior });
  return [
    proposal,
    ...signatures(seal, 8, 9, first + 4),
    { kind: "AMEND", id: 11, actor: 0, at: first + 6, proposal: 8 },
  ];
}
function resolve(
  ctx: VillageCreditContext,
  events: readonly unknown[],
  reverse: boolean,
  until = first + 6,
) {
  const actions = reverse ? [...events].reverse() : events;
  const request = { formatVersion: 1, proposal: contract, actions, until };
  const input: unknown = reverse ? JSON.parse(JSON.stringify(request)) : request;
  const book = must(runVillageCredit(ctx, input));
  const ledger = must(parseVillageLedger(JSON.parse(JSON.stringify(book.ledger))));
  assert.deepEqual(ledger, book.ledger);
  assert.deepEqual(
    must(proveVillageLoan({ ...ctx, ledger }, { operationId: 3, at: until })),
    book.proof,
  );
  return book;
}

function cases(ctx: VillageCreditContext, reverse: boolean) {
  const rows = cutoff(must(quoteVillageCredit(ctx, contract)).seal);
  const overdue = resolve(ctx, rows, reverse, first + 2);
  const canceled = resolve(ctx, [...rows, ...amendment(overdue, true)], reverse);
  const later = [...rows, ...amendment(overdue, false)];
  const open = resolve(ctx, later, reverse);
  const repaid = resolve(
    ctx,
    [
      ...later,
      { kind: "PAY", id: 12, actor: 4, at: second, installment: 2, amount: 10 },
      { kind: "PAY", id: 13, actor: 4, at: 14 * at, installment: 1, amount: 10 },
    ],
    reverse,
    14 * at,
  );
  assert.equal(repaid.guarantee, null);
  assert.equal(repaid.balance.debt, 0);
  assert.equal(canceled.balance.debt, 15);
  assert.equal(open.balance.debt, 20);
  assert.deepEqual(repaid.misses, [{ installment: 1, revision: 3, due: first, amount: 10 }]);
  return { overdue, canceled, open, repaid };
}

function positions(journal: VillageCreditBook["journal"]) {
  const nominal = journal
    .filter((row) =>
      ["FUND", "CHARGE", "PAY", "COLLECT", "ESTIMATE", "AMEND"].includes(row.action.kind),
    )
    .map((row) => row.after.debt);
  const afterPayment = journal[4]?.after;
  assert.deepEqual(nominal, [30, 33, 20, 20, 20, 15]);
  assert.deepEqual(afterPayment, {
    creditorCash: 83,
    debtorCash: 37,
    right: 20,
    debt: 20,
    creditorNet: 103,
    debtorNet: 17,
  });
  return { nominal, afterPayment };
}

export function observeVillageCredit() {
  const ctx = creditOpening();
  const initial = hashState(ctx);
  const { available: limits, copies } = compare(ctx);
  const sample = cases(ctx, false);
  const replay = cases(creditOpening(true), true);
  assert.deepEqual(sample, replay);
  assert.equal(hashState(ctx), initial);
  const { overdue, canceled, open, repaid } = sample;
  const final = hashState(sample);
  const statuses = [overdue.status, open.status, repaid.status];
  const journal = canceled.journal;
  const { nominal, afterPayment } = positions(journal);
  assert.deepEqual(statuses, ["OVERDUE", "OPEN", "SETTLED"]);
  return {
    initial,
    final,
    restored: hashState(replay),
    limits,
    copies,
    statuses,
    nominal,
    afterPayment,
    guarantee: open.guarantee,
    risk: open.offer.risk,
    proof: open.proof,
    misses: open.misses,
    versions: open.versions,
    journal,
    settled: repaid.balance,
  };
}

function measure() {
  const control = observeVillageCredit();
  const elapsed: number[] = [];
  for (let count = 0; count < 20; count++) {
    const before = performance.now();
    const result = observeVillageCredit();
    elapsed.push(performance.now() - before);
    assert.deepEqual(result, control);
  }
  elapsed.sort((a, b) => a - b);
  const meanMs = elapsed.reduce((sum, value) => sum + value, 0) / elapsed.length;
  return { control, runs: elapsed.length, meanMs, p95Ms: elapsed[18] };
}

if (import.meta.main) console.log(JSON.stringify(measure()));
