import { runVillageBudget } from "./budget.ts";
import {
  accountId,
  obligationId,
  resourceId,
  operationId,
  factId,
  paymentOrder,
  releaseOrder,
} from "../../test/support/village-ledgers.ts";
import { describe, it, expect } from "vitest";
import { value } from "../../test/support/village.ts";
import { residentId } from "../../test/support/village-foundation.ts";
import { AT } from "../../test/support/village-exchanges.ts";
import {
  creditContext,
  forgedBook,
  onlyPrivateCash,
  plan,
  promise,
  copy,
  openingActions,
  request,
  amendment,
  firstDue,
  lastDue,
  defer,
  forgive,
  charge,
  payment,
  collect,
  estimate,
  funding,
  signs,
} from "../../test/support/village-credit.ts";
import { hashState } from "../session/hash.ts";
import { quoteVillageCredit, runVillageCredit } from "./credit.ts";
import {
  runLedgerOrders,
  checkVillageLedger,
  parseVillageLedger,
  obligationLedger,
  reservedOf,
} from "./ledger.ts";

function controls() {
  const ctx = creditContext();
  const opened = openingActions(ctx);
  const paid = [...opened, charge, payment, collect, estimate];
  return { ctx, opened, paid };
}
function run(ctx: ReturnType<typeof creditContext>, actions: readonly unknown[], until?: number) {
  return value(runVillageCredit(ctx, request(actions, until)));
}

describe("ECO-06 bilateral rights", () => {
  it("given an offer and two approvals when funding is still pending then no cash, collateral or obligation has moved", () => {
    const { ctx, opened } = controls();
    const accepted = run(ctx, opened.slice(0, 2), AT + 2);
    expect(accepted.status).toBe("AUTHORIZED");
    expect(accepted.ledger.entries).toEqual(ctx.ledger.entries);
    expect(accepted.ledger.reservations).toEqual([]);
    expect(accepted.ledger.obligations).toEqual([]);
  });
  it("given two approvals when the money moves on another day then the agreed term no longer fits and nothing opens", () => {
    const { ctx, opened } = controls();
    const disburse = (at: number) => [...opened.slice(0, 2), { ...funding, at }];
    expect(run(ctx, disburse(2 * AT - 1), 2 * AT).status).toBe("OPEN");
    expect(runVillageCredit(ctx, request(disburse(2 * AT)))).toMatchObject({
      ok: false,
      error: { code: "LEDGER_FAILURE" },
    });
  });
  it("given a charge and a payment when one side revises its estimate then only bilateral forgiveness reduces the nominal balance", () => {
    const { ctx, paid } = controls();
    const start = hashState(ctx);
    const book = run(ctx, [...paid, ...amendment(forgive, ctx)]);
    expect(book.journal.slice(2, 7).map((row) => row.after.debt)).toEqual([30, 33, 20, 20, 20]);
    expect(book.journal[4]?.after).toMatchObject({
      creditorCash: 83,
      debtorCash: 37,
      creditorNet: 103,
      debtorNet: 17,
      right: 20,
      debt: 20,
    });
    expect(book.estimate).toBe(8);
    expect(book.balance).toMatchObject({ creditorCash: 83, debtorCash: 37, right: 15, debt: 15 });
    expect(obligationLedger(book.ledger, obligationId(0))).toMatchObject({
      obligation: { principal: 30 },
      right: 15,
      debt: 15,
    });
    expect(book.ledger.entries.slice(-4).map((line) => line.kind)).toEqual([
      "LOAN",
      "CHARGE",
      "PAYMENT",
      "FORGIVENESS",
    ]);
    expect(value(parseVillageLedger(JSON.parse(JSON.stringify(book.ledger))))).toEqual(book.ledger);
    expect(hashState(ctx)).toBe(start);
  });
  it("given a late installment when only its future due date changes then the contract, prior terms and guarantee survive", () => {
    const { ctx, paid } = controls();
    const actions = [...paid, ...amendment(defer, ctx)];
    const book = run(ctx, actions);
    expect(book.status).toBe("OPEN");
    expect(book.ledger.obligations).toHaveLength(1);
    expect(book.misses).toEqual([{ installment: 1, revision: 3, due: firstDue, amount: 10 }]);
    expect(book.installments).toMatchObject([
      { id: 1, due: 14 * AT, charged: 3, outstanding: 10, revision: 4 },
      { id: 2, due: lastDue, outstanding: 10, revision: 1 },
    ]);
    expect(book.versions.at(-1)).toMatchObject({ previous: 3, terms: { id: 1, due: 14 * AT } });
    expect(book.versions.at(-2)?.terms.due).toBe(firstDue);
    expect(reservedOf(book.ledger, accountId(1), resourceId(1))).toBe(2);
    expect(run(ctx, [...actions.reverse(), payment, charge])).toEqual(book);
  });
  it("given early principal repayment when the final installment clears at maturity then the pledge is released once and no arrears appear", () => {
    const { ctx, opened } = controls();
    const full = { ...payment, amount: 20 };
    const last = { ...payment, id: 9, at: lastDue, installment: 2, amount: 10 };
    const book = run(ctx, [...opened, full, last, last], lastDue + 1);
    expect(book.status).toBe("SETTLED");
    expect(book.misses).toEqual([]);
    expect(book.balance).toMatchObject({ creditorCash: 100, debtorCash: 20, right: 0, debt: 0 });
    expect(book.ledger.reservations).toEqual([]);
    expect(book.ledger.receipts.filter((row) => row.kind === "RELEASE")).toHaveLength(1);
  });
  it("given competing payments for the last thirteen when ordered once then exactly one wins and reusing its id with another amount fails", () => {
    const { ctx, opened } = controls();
    const partial = { ...payment, id: 4, amount: 7 };
    const second = { ...payment, id: 6 };
    const result = run(ctx, [...opened, partial, second, payment, payment]);
    expect(result.journal.slice(-2).map((row) => row.result)).toEqual(["APPLIED", "REFUSED"]);
    expect(result.balance.debt).toBe(10);
    expect(
      runVillageCredit(ctx, request([...opened, payment, { ...payment, amount: 1 }])),
    ).toMatchObject({ ok: false, error: { code: "OPERATION_CONFLICT" } });
  });
  it("given a proposal when an assent is missing, altered or stale then only the previously agreed rights are enforceable", () => {
    const { ctx, paid } = controls();
    const changes = amendment(forgive, ctx);
    expect(runVillageCredit(ctx, request([...paid, ...changes.slice(0, 2), changes[3]])).ok).toBe(
      false,
    );
    expect(
      runVillageCredit(
        ctx,
        request([
          ...paid,
          { ...forgive, change: { kind: "FORGIVE", amount: 6 } },
          ...changes.slice(1),
        ]),
      ).ok,
    ).toBe(false);
    expect(
      runVillageCredit(
        ctx,
        request([...paid, ...changes, { ...payment, amount: 1, id: 12, at: firstDue + 5 }]),
      ).ok,
    ).toBe(false);
    expect(
      runVillageCredit(ctx, request([...paid, { ...charge, id: 18, at: firstDue + 4 }])).ok,
    ).toBe(false);
  });
  it("given a modified bilateral line when checking the ledger then neither altered amount nor wrong creditor can pass", () => {
    const { ctx, paid } = controls();
    const { ledger } = run(ctx, paid);
    expect(checkVillageLedger(forgedBook(ledger, "amount")).ok).toBe(false);
    expect(checkVillageLedger(forgedBook(ledger, "party")).ok).toBe(false);
    expect(checkVillageLedger(forgedBook(ledger, "both")).ok).toBe(false);
  });
});

describe("ECO-06 admission and perspective", () => {
  it("given an affective promise or another person's account or risk when attempting to contract then no authority is inferred", () => {
    const { ctx, opened } = controls();
    expect(quoteVillageCredit({ ...ctx, exchange: promise(false) }, plan).ok).toBe(false);
    expect(quoteVillageCredit({ ...ctx, mandates: [] }, plan).ok).toBe(false);
    expect(
      quoteVillageCredit({ ...ctx, risk: { ...ctx.risk, resident: residentId(4) } }, plan).ok,
    ).toBe(false);
    expect(runVillageCredit(ctx, request([opened[0], funding])).ok).toBe(false);
    expect(runVillageCredit(ctx, request([...opened, { ...payment, actor: 0 }])).ok).toBe(false);
    expect(runVillageCredit(ctx, request([...signs("0".repeat(16)), funding])).ok).toBe(false);
  });
  it("given scarce knowledge when a rumor of payment arrives then the next limit can change without discharging a debt", () => {
    const { ctx, opened } = controls();
    const quote = { ...plan, policy: { kind: "KNOWN", limit: 32 } };
    const rumor = { ...ctx, archive: copy(5) };
    expect(value(quoteVillageCredit(ctx, plan)).available).toBe(100);
    expect(
      value(quoteVillageCredit(ctx, { ...plan, policy: { kind: "FIXED", limit: 29 } })),
    ).toMatchObject({ available: 29, allowed: false });
    expect(value(quoteVillageCredit(ctx, quote)).available).toBe(28);
    expect(value(quoteVillageCredit(rumor, quote))).toMatchObject({ available: 30, allowed: true });
    expect(run(rumor, opened).balance.debt).toBe(30);
    expect(value(quoteVillageCredit({ ...ctx, archive: copy(1) }, quote)).available).toBe(33);
    expect(value(quoteVillageCredit({ ...ctx, archive: copy(3) }, quote)).available).toBe(23);
    expect(value(quoteVillageCredit({ ...ctx, archive: copy(4) }, quote)).available).toBe(25);
    expect(value(quoteVillageCredit({ ...ctx, archive: copy(4, 4) }, quote))).toEqual(
      value(quoteVillageCredit(ctx, quote)),
    );
    expect(value(quoteVillageCredit({ ...ctx, archive: copy(4, 0, AT + 1) }, quote))).toEqual(
      value(quoteVillageCredit(ctx, quote)),
    );
  });
});

it("given a different payment but the same revision number when replaying signatures then the previous balance remains bound", () => {
  const { ctx, opened } = controls();
  const altered = [
    ...opened,
    charge,
    { ...payment, amount: 12 },
    collect,
    estimate,
    ...amendment(forgive, ctx),
  ];
  expect(runVillageCredit(ctx, request(altered))).toMatchObject({
    ok: false,
    error: { code: "INVALID_TERMS" },
  });
});
it("given a claim of payment phrased as a witnessed settlement when only the speech was heard then the speaker earns at most the rumor signal", () => {
  const { ctx } = controls();
  const quote = { ...plan, policy: { kind: "KNOWN", limit: 32 } };
  expect(quoteVillageCredit(onlyPrivateCash(ctx), quote)).toEqual(quoteVillageCredit(ctx, quote));
  const heard = { ...ctx, archive: copy(1, 0, AT - 1, true) };
  expect(value(quoteVillageCredit(heard, quote)).available).toBe(30);
});

it("given a protected debt when an ordinary order tries to bypass the schedule or release its pledge then the whole batch fails", () => {
  const { ctx, opened } = controls();
  const { ledger } = run(ctx, opened);
  const instant = ledger.instant;
  expect(runLedgerOrders(ledger, { instant, orders: [paymentOrder(110, 0, 10)] }).ok).toBe(false);
  expect(runLedgerOrders(ledger, { instant, orders: [releaseOrder(111, 0, 1)] }).ok).toBe(false);
  expect(checkVillageLedger({ ...ledger, reservations: [] }).ok).toBe(false);
});
it("given a payment with an assessed fee when reopening the household budget then only the residual retires principal", () => {
  const { ctx, paid } = controls();
  const { ledger } = run(ctx, paid);
  const plan = {
    formatVersion: 1,
    account: 1,
    household: 1,
    currency: 0,
    at: ledger.instant,
    from: 0,
    authorizations: [{ resident: 4, limit: 100 }],
    housing: null,
    payments: [],
    offers: [],
  };
  const budget = value(runVillageBudget({ ...ctx, ledger }, plan));
  expect(budget.cash).toMatchObject({
    opening: 37,
    closing: 37,
    priorPrincipal: 10,
    priorCharges: 3,
    principal: 10,
    credit: 30,
    consumption: 0,
  });
});
it("given a private recovery estimate when both installments close then no estimated right outlives the debt", () => {
  const { ctx, paid } = controls();
  const first = { ...payment, id: 21, amount: 10, at: firstDue + 3 };
  const second = { ...first, id: 22, installment: 2 };
  const result = run(ctx, [...paid, first, second]);
  expect(result.estimate).toBe(0);
  expect(result.misses).toHaveLength(1);
  expect(result.status).toBe("SETTLED");
});

it("given an intact loan receipt when its serialized contract is stripped then the pledge cannot become freely releasable", () => {
  const { ctx, opened } = controls();
  const { ledger } = run(ctx, opened);
  const obligations = ledger.obligations.map((debt) => ({ ...debt, credit: undefined }));
  const saved = JSON.stringify({ ...ledger, obligations });
  expect(parseVillageLedger(JSON.parse(saved)).ok).toBe(false);
});
it("given a fixed relationship limit when an earlier advance remains due then the available amount falls even on a fresh application", () => {
  const { ctx } = controls();
  const earlier = {
    kind: "LOAN" as const,
    operationId: operationId(80),
    creditor: accountId(0),
    debtor: accountId(1),
    resource: resourceId(0),
    amount: 30,
    fact: factId(90),
    dueDate: { year: 1, month: 1, day: 6 },
  };
  const { ledger } = value(
    runLedgerOrders(ctx.ledger, { instant: ctx.ledger.instant, orders: [earlier] }),
  );
  const proposal = { ...plan, policy: { kind: "FIXED", limit: 59 }, guarantee: null };
  const quote = value(quoteVillageCredit({ ...ctx, ledger }, proposal));
  expect(quote).toMatchObject({ available: 29, allowed: false, exposure: 30, free: 70 });
  const signed = request([...signs(quote.seal), funding]);
  expect(runVillageCredit({ ...ctx, ledger }, { ...signed, proposal })).toMatchObject({
    ok: false,
    error: { code: "LIMIT_EXCEEDED" },
  });
  const authorized = { ...proposal, policy: { kind: "FIXED", limit: 60 } };
  const posted = value(runVillageCredit({ ...ctx, ledger }, { ...signed, proposal: authorized }));
  expect(posted.proof?.obligation).toBe(1);
  expect(posted.guarantee).toBeNull();
  expect(posted.ledger.obligations).toHaveLength(2);
});

it("given a single payment entry when its position changes then the intact receipt cannot validate it", () => {
  const { ctx, paid } = controls();
  const { ledger } = run(ctx, paid);
  const entry = ledger.entries.at(-1);
  expect(entry).toMatchObject({ kind: "PAYMENT", line: 0 });
  const entries = [...ledger.entries.slice(0, -1), { ...entry, line: 1 }];
  expect(parseVillageLedger({ ...ledger, entries }).ok).toBe(false);
});
