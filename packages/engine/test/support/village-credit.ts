/** One genuine DIL-01 offer, two account delegates and the creditor's own MEN-04 view. */
import { hashState } from "../../src/session/hash.ts";
import { emptyVillageArchive } from "../../src/village/archive.ts";
import { quoteVillageCredit } from "../../src/village/credit.ts";
import { recordVillageExchange } from "../../src/village/exchanges.ts";
import { createVillageLedger } from "../../src/village/ledger.ts";
import { assessVillageRisk } from "../../src/village/risk.ts";
import { value } from "./village.ts";
import {
  field,
  factInput,
  factNewsSource,
  newsInput,
  recordFactOk,
  recordNewsOk,
  residentReader,
} from "./village-archive.ts";
import { AT, exchangeDecision, REQUEST } from "./village-exchanges.ts";
import { baseFoundation } from "./village-foundation.ts";
import { accountId, ledgerOpening, resourceId } from "./village-ledgers.ts";
import { POLICY, riskScene } from "./village-risk.ts";

export const firstDue = 6 * AT;
export const lastDue = 11 * AT;
export const creditor = { account: 0, resident: 0 };
export const debtor = { account: 1, resident: 4 };
export const plan = {
  formatVersion: 1,
  creditor,
  debtor,
  task: 20,
  policy: { kind: "CASH" },
  guarantee: { resource: 1, quantity: 2, reserve: 91, release: 92 },
  installments: [
    { id: 1, due: firstDue, amount: 20, charge: 3 },
    { id: 2, due: lastDue, amount: 10, charge: 0 },
  ],
};
export const terms = { kind: "LOAN", resource: 0, quantity: 30, days: 10 };
export function promise(financial = true) {
  const decision = exchangeDecision(true, { ...REQUEST, act: "OFFER", object: "PROMISE" });
  return value(
    recordVillageExchange(
      { decision },
      {
        formatVersion: 1,
        meeting: 19,
        archiveFact: 0,
        signed: true,
        ...(financial ? { terms } : {}),
      },
    ),
  );
}

export function creditContext() {
  const foundation = baseFoundation();
  const balances = [
    [0, 0, 100],
    [1, 0, 20],
    [1, 1, 10],
  ] as const;
  const ledger = value(
    createVillageLedger(foundation, {
      ...ledgerOpening(),
      balances: balances.map(([account, resource, amount]) => ({
        account: accountId(account),
        resource: resourceId(resource),
        amount,
      })),
    }),
  );
  return {
    foundation,
    ledger,
    place: 4,
    exchange: promise(),
    risk: value(assessVillageRisk(riskScene(), POLICY)),
    archive: emptyVillageArchive(),
    mandates: [creditor, debtor],
  };
}

export function copy(code: number, recipient = 0, at = AT - 1, speech = code === 5) {
  const readers = [residentReader(recipient)];
  const fields = [
    ["FLAG", 806],
    ["TERM", 4],
    ["VALUE", code],
    ["COUNT", 42],
  ] as const;
  const row = recordFactOk(
    emptyVillageArchive(),
    factInput({
      kind: speech ? "SPEECH" : code === 1 ? "PAYMENT" : "OCCURRENCE",
      occurredAt: at,
      fields: fields.map(([attribute, n]) =>
        field({ attribute, value: n, readers, visibleAt: at }),
      ),
    }),
  );
  const source = factNewsSource(row.fact.id, "DIRECT", at);
  return recordNewsOk(row.archive, newsInput({ recipient, source, receivedAt: at })).archive;
}
export const funding = { kind: "FUND", id: 3, actor: 0, at: AT + 3 };
export const charge = { kind: "CHARGE", id: 4, actor: 0, at: AT + 4, installment: 1 };
export const payment = { kind: "PAY", id: 5, actor: 4, at: AT + 5, installment: 1, amount: 13 };
export const collect = { kind: "COLLECT", id: 6, actor: 0, at: firstDue + 1, installment: 1 };
export const estimate = { kind: "ESTIMATE", id: 7, actor: 0, at: firstDue + 2, amount: 8 };
export const defer = {
  kind: "PROPOSE",
  id: 8,
  actor: 4,
  at: firstDue + 3,
  installment: 1,
  revision: 3,
  change: { kind: "EXTEND", due: 14 * AT },
};
export const forgive = { ...defer, change: { kind: "FORGIVE", amount: 5 } };
export function signs(seal: string, proposal: number | null = null, start = 1, at = AT + 1) {
  return [
    { kind: "ASSENT", id: start, at, actor: 0, proposal, seal },
    { kind: "ASSENT", id: start + 1, at: at + 1, actor: 4, proposal, seal },
  ];
}
export function openingActions(ctx = creditContext()) {
  return [...signs(value(quoteVillageCredit(ctx, plan)).seal), funding];
}
export function amendment(offer: typeof defer | typeof forgive, ctx = creditContext()) {
  const contract = value(quoteVillageCredit(ctx, plan)).seal;
  const prior = {
    id: 1,
    due: firstDue,
    amount: 20,
    charge: 3,
    charged: 3,
    chargeBalance: 0,
    paid: 13,
    forgiven: 0,
    outstanding: 10,
    revision: 3,
  };
  return [
    offer,
    ...signs(hashState({ contract, proposal: offer, prior }), offer.id, 9, offer.at + 1),
    { kind: "AMEND", id: 11, at: offer.at + 3, actor: 0, proposal: offer.id },
  ];
}
export function request(actions: readonly unknown[], until = firstDue + 10) {
  return { formatVersion: 1, proposal: plan, until, actions };
}

export function forgedBook(
  ledger: ReturnType<typeof creditContext>["ledger"],
  kind: "amount" | "party" | "both",
) {
  const line = ledger.entries.find((row) => row.kind === "CHARGE");
  const entries = ledger.entries.map((row) => {
    if (row !== line) return row;
    return kind === "party" ? { ...row, to: row.from } : { ...row, amount: 99 };
  });
  const obligations = ledger.obligations.map((item) =>
    kind === "both" ? { ...item, outstanding: item.outstanding + 96 } : item,
  );
  return { ...ledger, entries, obligations };
}
export function onlyPrivateCash(ctx: ReturnType<typeof creditContext>) {
  const balances = ctx.ledger.balances.map((row) =>
    row.account === 1 && row.resource === 0 ? { ...row, amount: 1000 } : row,
  );
  const entries = ctx.ledger.entries.map((row) =>
    row.to.kind === "ACCOUNT" && row.to.account === 1 && row.resource === 0
      ? { ...row, amount: 1000 }
      : row,
  );
  return { ...ctx, ledger: { ...ctx.ledger, entries, balances } };
}
