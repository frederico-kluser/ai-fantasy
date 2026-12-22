import { describe, expect, it } from "vitest";
import { paymentClaims } from "../../test/support/village-claims.ts";
import { indexVillageClaims } from "./claims.ts";
import { instant, value } from "../../test/support/village.ts";
import { AT } from "../../test/support/village-exchanges.ts";
import {
  ACCEPT,
  FORGIVE,
  LATE,
  OPEN,
  PAIR,
  PROMISE,
  RECEIPT,
  REFUSE,
  conscience,
  mediation,
  paid,
  promised,
  relationContext,
  versions,
} from "../../test/support/village-relationships.ts";
import {
  canDiscussDirectly,
  villageRelationshipAt,
  type VillageRelationshipContext,
} from "./relationships.ts";

function read(context: VillageRelationshipContext, at = AT + 100, request: unknown = PAIR) {
  return value(villageRelationshipAt(context, request, instant(at)));
}

describe("one resident's history of a pair", () => {
  it("given two hearers when one receives a retraction then only their belief changes and prior damage survives", () => {
    const control = { ...relationContext(), claims: versions(false) };
    const corrected = relationContext();
    const sibling = { ...PAIR, resident: 5 };
    expect(read(corrected, AT)).toEqual(read(control, AT));
    expect(read(corrected, AT + 1, sibling)).toEqual(read(control, AT + 1, sibling));
    expect(read(control, AT + 1)).toMatchObject({
      trust: 2500,
      disputes: [{ version: 1, debt: "OPEN" }],
    });
    expect(read(corrected, AT + 1)).toMatchObject({
      trust: 2500,
      reputation: -1000,
      disputes: [{ version: null, debt: "OPEN", hurtAt: AT }],
    });
    expect(read(corrected, AT + 1, sibling)).toMatchObject({
      trust: 4000,
      reputation: -1000,
      disputes: [{ version: 1, debt: null }],
    });
  });
  it("given a quiet month when an independent witness returns then conflict resumes without a second trust loss", () => {
    const quiet = relationContext();
    const told = { ...quiet, claims: versions(true, true) };
    expect(read(told, LATE - 1)).toEqual(read(quiet, LATE - 1));
    expect(read(told, LATE - 86400 - 1).conflict).toBe(true);
    expect(read(told, LATE - 86400).conflict).toBe(false);
    expect(read(quiet, LATE)).toMatchObject({ trust: 2500, conflict: false, reputation: 0 });
    expect(read(told, LATE)).toMatchObject({
      trust: 2500,
      conflict: true,
      reputation: -1000,
      disputes: [{ version: 1, flaredAt: LATE }],
    });
  });
  it("given a listener and an overhearer when each tries to accept then only direct receipt of the promise counts", () => {
    const ctx = relationContext([ACCEPT, { ...ACCEPT, resident: 5 }]);
    expect(read(ctx, AT + 9).promises).toEqual([]);
    expect(read(ctx, AT + 10).promises).toMatchObject([{ id: 9, answer: null }]);
    expect(read(ctx).promises).toMatchObject([{ id: 9, answer: "ACCEPTED", settledAt: null }]);
    expect(read(ctx, AT + 30, { ...PAIR, resident: 5 }).promises).toEqual([]);
    expect(read({ ...ctx, exchanges: [promised(19, AT + 10, true)] }).promises).toEqual([]);
  });
  it("given one accepted promise when two receipts and a second transfer arrive then only its first proof earns trust", () => {
    const first = relationContext([ACCEPT, RECEIPT]);
    const repeated = relationContext([
      ACCEPT,
      ACCEPT,
      RECEIPT,
      RECEIPT,
      { ...RECEIPT, at: AT + 61, code: 23 },
    ]);
    expect(read(first, AT + 49)).toEqual(read(relationContext([ACCEPT]), AT + 49));
    expect(read(first, AT + 49).trust).toBe(2500);
    expect(read(first, AT + 50)).toMatchObject({
      trust: 3000,
      disputes: [{ debt: "SETTLED", forgivenAt: null }],
      promises: [{ settledAt: AT + 50 }],
    });
    expect(read(repeated)).toEqual(read(first));
  });
  it("given a transfer outside the accepted terms when a receipt is delivered then the debt stays open", () => {
    const ctx = relationContext([ACCEPT, RECEIPT]);
    expect(read({ ...ctx, ledger: paid(9) }).trust).toBe(2500);
    expect(read({ ...ctx, ledger: paid(10, AT + 19) }).trust).toBe(2500);
    expect(read({ ...ctx, ledger: paid(10, AT + 51) }).trust).toBe(2500);
    expect(read({ ...ctx, ledger: paid(10, AT + 40, true) }).trust).toBe(2500);
    expect(read(relationContext([RECEIPT])).trust).toBe(2500);
  });
  it("given confirmation perceived before payment when delivered afterward then it cannot prove a later transfer", () => {
    const early = relationContext([ACCEPT, { ...RECEIPT, at: AT + 30, delivered: AT + 50 }]);
    const late = relationContext([ACCEPT, { ...RECEIPT, at: AT + 40, delivered: AT + 50 }]);
    expect(read(early).trust).toBe(2500);
    expect(read(late, AT + 49).trust).toBe(2500);
    expect(read(late).trust).toBe(3000);
  });
  it("given a faded report when there are no new deliveries then current doubt preserves the original harm", () => {
    const ctx = { ...relationContext(), claims: versions(false) };
    expect(read(ctx, LATE)).toMatchObject({
      trust: 2500,
      disputes: [{ version: null, hurtAt: AT, revisions: [{ at: AT, version: 1 }] }],
    });
  });
  it("given a message without usable details when comparing to absence then no dispute is disclosed", () => {
    const original = paymentClaims(0);
    const id = original.witness(2, AT);
    const before = original.snapshot();
    original.tell(id, 4, { at: LATE });
    const after = original.snapshot();
    const ctx = relationContext();
    const control = value(indexVillageClaims(before.archive, before.document, before.impressions));
    const blind = value(indexVillageClaims(after.archive, after.document, after.impressions));
    expect(read({ ...ctx, claims: blind }, LATE)).toEqual(read({ ...ctx, claims: control }, LATE));
  });
  it("given the counterparty claims acceptance when the report copies decision fields then only the owner can commit", () => {
    const attempt = relationContext([{ ...ACCEPT, claimBy: 0 }, RECEIPT]);
    expect(read(attempt)).toEqual(read(relationContext()));
  });
  it("given personal forgiveness when the debt remains open then trust can only rise on later fulfillment", () => {
    const pending = read(relationContext([ACCEPT, FORGIVE]));
    const paidBack = read(relationContext([ACCEPT, FORGIVE, RECEIPT]));
    expect(pending).toMatchObject({
      trust: 2500,
      disputes: [{ debt: "OPEN", forgivenAt: AT + 25 }],
    });
    expect(paidBack).toMatchObject({
      trust: 3000,
      disputes: [{ debt: "SETTLED", forgivenAt: AT + 25 }],
    });
    expect(read(relationContext([{ ...FORGIVE, fragment: true }])).disputes).toMatchObject([
      { forgivenAt: null },
    ]);
  });
  it("given a refused attempt when the parties meet after a month then only the listener can renew contact", () => {
    const closed = relationContext([REFUSE, FORGIVE, RECEIPT]);
    const allowed = relationContext([REFUSE, FORGIVE, RECEIPT, OPEN]);
    expect(read(allowed, LATE - 1)).toEqual(read(closed, LATE - 1));
    expect(read(closed, LATE)).toMatchObject({
      trust: 2500,
      contact: "CLOSED",
      options: ["WAIT"],
      promises: [{ answer: "REJECTED", settledAt: null }],
    });
    expect(read(allowed, LATE)).toMatchObject({
      trust: 2500,
      contact: "DIRECT",
      options: ["WAIT", "SPEAK"],
    });
  });
  it("given an unannounced refusal when validating both sides then only reciprocal current consent allows direct contact", () => {
    const author = { ...PAIR, resident: 0, other: 4, disputes: [], promises: [] };
    const quiet = relationContext();
    const refused = relationContext([REFUSE]);
    const first = read(quiet, AT + 21, author);
    const second = read(quiet, AT + 21);
    expect(read(refused, AT + 21, author)).toEqual(first);
    expect(canDiscussDirectly(first, second)).toBe(true);
    expect(canDiscussDirectly(first, read(refused, AT + 21))).toBe(false);
    expect(canDiscussDirectly(first, read(quiet, AT + 19))).toBe(false);
    expect(canDiscussDirectly(first, first)).toBe(false);
  });
  it("given restricted contact when a third party speaks then only a named mediator can open a mediated reply", () => {
    const block = { flag: 8020, at: AT, term: 0, other: 5 };
    const allow = { ...block, flag: 8022, at: AT + 5, code: 0 };
    const focus = { ...PAIR, other: 5, disputes: [], promises: [] };
    const exchanges = [mediation()];
    const ctx = { ...relationContext([block, allow]), exchanges };
    expect(read(ctx, LATE - 1, focus).options).toEqual(["WAIT"]);
    expect(read(ctx, LATE, focus)).toMatchObject({
      contact: "MEDIATED",
      mediator: 0,
      options: ["WAIT", "ANSWER_MEDIATOR"],
    });
    expect(read({ ...relationContext([block]), exchanges }, LATE, focus).options).toEqual(["WAIT"]);
    expect(
      read({ ...relationContext([block, { ...allow, code: 2 }]), exchanges }, LATE, focus).options,
    ).toEqual(["WAIT"]);
  });
  it("given a private breach when the author's answer arrives later then it stays on the author's side", () => {
    const ctx = relationContext([REFUSE]);
    const author = { ...PAIR, resident: 0, other: 4, disputes: [], promises: [] };
    const early = { ...ctx, conscience: conscience(AT + 29) };
    const ready = { ...ctx, conscience: conscience(AT + 30) };
    expect(read(early, AT + 29, author).ownRepairs).toMatchObject([
      { cause: 17, attempt: 9, answer: null },
    ]);
    expect(read(ready, AT + 30, author).ownRepairs).toMatchObject([
      { cause: 17, attempt: 9, answer: "REJECTED" },
    ]);
    expect(read(ready, AT + 30)).toEqual(read(ctx, AT + 30));
    expect(read(ready, AT + 29, author).ownRepairs).toMatchObject([{ answer: null }]);
  });
  it("given two promises and one operation when replaying shuffled inputs then that operation can only settle one", () => {
    const second = { ...PROMISE, meeting: 20, id: 10, proposition: null };
    const request = { ...PAIR, promises: [PROMISE, second] };
    const controls = relationContext([
      ACCEPT,
      { ...ACCEPT, term: 10 },
      RECEIPT,
      { ...RECEIPT, term: 10, at: AT + 51 },
    ]);
    const exchanges = [promised(), promised(20, AT + 11)];
    const direct = read({ ...controls, exchanges }, AT + 60, request);
    const reordered = { ...request, promises: [second, PROMISE] };
    const replay = {
      ...controls,
      archive: JSON.parse(JSON.stringify(controls.archive)) as unknown,
      exchanges: exchanges.toReversed(),
    };
    expect(direct).toMatchObject({
      trust: 3000,
      promises: [
        { id: 9, settledAt: AT + 50 },
        { id: 10, settledAt: null },
      ],
    });
    expect(read(replay, AT + 60, reordered)).toEqual(direct);
  });
  it("given conflicting identities when reconstructing then the revision is refused atomically", () => {
    const ctx = relationContext();
    const duplicate = { ...PAIR, promises: [PROMISE, { ...PROMISE, id: 11 }] };
    expect(villageRelationshipAt(ctx, duplicate, instant(AT + 30)).ok).toBe(false);
    expect(villageRelationshipAt(ctx, { ...PAIR, other: 4 }, instant(AT + 30)).ok).toBe(false);
    expect(villageRelationshipAt(ctx, { ...PAIR, hiddenScore: 500 }, instant(AT + 30)).ok).toBe(
      false,
    );
    expect(
      villageRelationshipAt(relationContext([ACCEPT, REFUSE]), PAIR, instant(AT + 30)).ok,
    ).toBe(false);
  });
});
