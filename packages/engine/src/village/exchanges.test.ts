import { describe, expect, it } from "vitest";
import { instant, value } from "../../test/support/village.ts";
import {
  charge,
  ENCOUNTER_BASE,
  openSilentEncounter,
  TAKE_TURN,
  WHISPER,
} from "../../test/support/village-encounter.ts";
import {
  AT,
  exchangeDecision,
  forgedHearing,
  issue,
  opening,
  REQUEST,
} from "../../test/support/village-exchanges.ts";
import { baseFoundation, factId, residentId } from "../../test/support/village-foundation.ts";
import { agenda, BASE } from "../../test/support/village-goals.ts";
import { contradiction, observer, request } from "../../test/support/village-inference.ts";
import {
  accountId,
  baseLedger,
  loanOrder,
  resourceId,
  runLedgerOk,
} from "../../test/support/village-ledgers.ts";
import { hashState } from "../session/hash.ts";
import type { ActLabel } from "../acts/label.ts";
import { decideEncounter } from "./encounter.ts";
import { advanceEncounter } from "./encounter-advance.ts";
import {
  proveVillageLoan,
  readVillageExchange,
  recordVillageExchange,
  type VillageExchange,
} from "./exchanges.ts";
import { villageGoalsAt } from "./goals.ts";
import { inferVillageBeliefs } from "./inference.ts";
import { balanceOf } from "./ledger.ts";

const terms = { kind: "LOAN", resource: 0, quantity: 100, days: 10 };
const intention = { motive: "BORROW", alternative: "STAY_SILENT" };
const omission = { kind: "OTHER_DEBT", value: 60 };
const key = { formatVersion: 1, meeting: 19, archiveFact: 0 };
const loan = { ...key, intention, omission, terms, signed: true };
const promise: ActLabel = { ...REQUEST, act: "OFFER", object: "PROMISE" };
const told: ActLabel = { ...WHISPER, act: "TELL" };

function seenBy(exchange: VillageExchange, resident: number, at = AT) {
  return value(readVillageExchange(exchange, { resident, at }));
}
function stated() {
  return value(recordVillageExchange({ decision: exchangeDecision() }, loan));
}
function collection() {
  const chat = exchangeDecision(true, WHISPER);
  const { encounter } = value(
    advanceEncounter(chat.encounter, { events: [charge(77, AT + 7, 0, 100)] }),
  );
  return issue(encounter, {
    ...WHISPER,
    act: "STAY_SILENT",
    targets: [],
    topic: { type: "NONE" },
    volume: "NORMAL",
  });
}

function observePrivatePlan() {
  const goals = value(villageGoalsAt(agenda(), BASE, instant(AT)));
  const inference = value(
    inferVillageBeliefs(observer(contradiction(), AT), { ...request, at: AT }),
  );
  return { decision: exchangeDecision(), goals, inference };
}

describe("structured exchanges at the decision point (DIL-01)", () => {
  it("given a request for one hundred coins for ten days when emitted then both parties understand the same terms without words or state changes", () => {
    const decision = exchangeDecision();
    const before = hashState(decision);
    const exchange = value(recordVillageExchange({ decision }, loan));
    const subject = seenBy(exchange, 4);
    expect(exchange.emission.legacyFact).toBe(decision.encounter.decided?.fact);
    expect(subject).toMatchObject({
      author: 0,
      targets: [4],
      perspective: "DIRECT",
      content: { kind: "REQUEST", act: "REQUEST", object: "MONEY", terms },
    });
    expect(subject?.content).toEqual(seenBy(exchange, 0)?.content);
    const act = decision.events.find((row) => row.kind === "ActResolved");
    expect(subject?.tone).toEqual(act?.listeners.find((row) => row.id === 1)?.tone);
    expect(seenBy(exchange, 2)).toBeNull();
    expect(seenBy(exchange, 4, AT - 1)).toBeNull();
    expect(hashState(decision)).toBe(before);
    expect(recordVillageExchange({ decision }, JSON.parse(JSON.stringify(loan)))).toEqual({
      ok: true,
      value: exchange,
    });
  });

  it("given one signed proposal when retaining its provenance then all six stages are independently addressable", () => {
    const record = stated();
    expect(record).toMatchObject({
      meeting: 19,
      archiveFact: 0,
      intention: { id: 1, value: intention },
      content: { id: 2 },
      omission: { id: 3, value: omission },
      emission: { id: 4, intention: 1, content: 2, omission: 3 },
      receipts: [
        { id: 5, resident: 0, emission: 4 },
        { id: 7, resident: 4, emission: 4 },
        { id: 9, resident: 5, emission: 4 },
      ],
      interpretations: [
        { id: 6, receipt: 5 },
        { id: 8, receipt: 7 },
        { id: 10, receipt: 9, content: null },
      ],
    });
  });

  it.each([
    { fragment: true, view: "FRAGMENT" },
    { fragment: false, view: "SEEN" },
  ])(
    "given a $view witness when changing only the amount then the signature is visible and the agreement is unknowable",
    ({ fragment, view }) => {
      const ctx = { decision: exchangeDecision(fragment) };
      const first = value(recordVillageExchange(ctx, loan));
      const second = value(
        recordVillageExchange(ctx, { ...loan, terms: { ...terms, quantity: 900 } }),
      );
      expect(seenBy(first, 5)).toEqual({
        at: AT,
        author: 0,
        targets: [4],
        perspective: view,
        signature: true,
        content: null,
        tone: null,
      });
      expect(seenBy(second, 5)).toEqual(seenBy(first, 5));
      expect(seenBy(second, 4)).not.toEqual(seenBy(first, 4));
    },
  );

  it("given a private life project and a theory of mind when the author withholds a debt then others cannot infer the plan or the omission", () => {
    const ctx = observePrivatePlan();
    const motive = { ...intention, project: 1, query: 1 };
    const revised = value(
      recordVillageExchange(ctx, {
        ...loan,
        intention: motive,
        omission: { ...omission, value: 999 },
      }),
    );
    expect(revised.intention.value).toEqual(motive);
    expect(seenBy(revised, 4)).toEqual(seenBy(stated(), 4));
    expect(seenBy(revised, 5)).toEqual(seenBy(stated(), 5));
    const wrong = { ...ctx, goals: { ...ctx.goals, resident: residentId(1) } };
    expect(recordVillageExchange(wrong, { ...loan, intention: motive }).ok).toBe(false);
    expect(
      recordVillageExchange(
        { ...ctx, inference: { ...ctx.inference, resident: 1 } },
        { ...loan, intention: motive },
      ).ok,
    ).toBe(false);
  });

  it("given a charge during a prior act when its recipient stays silent then the cause stays private and the charge has no answer", () => {
    const decision = collection();
    const reply = {
      ...key,
      archiveFact: 2,
      intention: { motive: "DEFER", alternative: "TELL", charge: 77 },
    };
    const record = value(recordVillageExchange({ decision }, reply));
    expect(seenBy(record, 4, AT + 15)).toMatchObject({
      author: 0,
      content: { kind: "SILENCE", terms: null },
    });
    expect(seenBy(record, 4, AT + 15)).not.toHaveProperty("charge");
    expect(
      recordVillageExchange(
        { decision },
        { ...reply, intention: { ...reply.intention, charge: 78 } },
      ).ok,
    ).toBe(false);
  });

  it("given nobody took the turn when five seconds pass then collective silence has no private author or promise", () => {
    const decision = value(decideEncounter(openSilentEncounter()));
    const meeting = decision.encounter.projection.meetingId;
    const record = value(recordVillageExchange({ decision }, { ...key, meeting }));
    expect(seenBy(record, 0, ENCOUNTER_BASE)).toBeNull();
    expect(seenBy(record, 0, ENCOUNTER_BASE + 5)).toMatchObject({
      author: null,
      content: { kind: "SILENCE", terms: null },
    });
  });

  it("given a wait for player input when no act was emitted then no exchange exists", () => {
    const decision = value(decideEncounter(opening(), TAKE_TURN));
    expect(recordVillageExchange({ decision }, loan).ok).toBe(false);
  });

  it("given a changed hearing mark when an event conflicts with its archive then no forged detail reaches the partial witness", () => {
    expect(recordVillageExchange({ decision: forgedHearing() }, loan).ok).toBe(false);
  });

  it.each([
    { formatVersion: 2 },
    { text: "forbidden" },
    { archiveFact: 9 },
    { meeting: 10 },
    { terms: null },
    { terms: { ...terms, quantity: 0 } },
    { terms: { ...terms, days: -1 } },
    { terms: { ...terms, quantity: 1.5 } },
    { intention: { ...intention, alternative: "REQUEST" } },
    { intention: { ...intention, query: 9 } },
  ])("given invalid exchange %# when converting then no supplement is adopted", (fields) => {
    expect(recordVillageExchange({ decision: exchangeDecision() }, { ...loan, ...fields }).ok).toBe(
      false,
    );
  });
  it("given a greeting when attaching loan terms then a different act cannot be relabeled", () => {
    expect(recordVillageExchange({ decision: exchangeDecision(true, WHISPER) }, loan).ok).toBe(
      false,
    );
  });
});

function disbursed(fields: Partial<ReturnType<typeof loanOrder>> = {}) {
  const order = {
    ...loanOrder(22, 1, 0, 100),
    fact: factId(0),
    dueDate: { year: 1, month: 1, day: 12 },
    ...fields,
  };
  return runLedgerOk(baseLedger(), AT + 20, [order]).ledger;
}
const proof = { operationId: 22, at: AT + 20 };
const foundation = baseFoundation();

describe("speech is distinct from a confirmed transfer", () => {
  it("given a proposal of a promise and a payment report when only speech took place then neither supplies a loan receipt", () => {
    const offered = value(
      recordVillageExchange({ decision: exchangeDecision(true, promise) }, { ...key, terms }),
    );
    const alleged = value(
      recordVillageExchange(
        { decision: exchangeDecision(true, told) },
        { ...key, terms: { kind: "PAYMENT", resource: 0, quantity: 100 } },
      ),
    );
    expect(seenBy(offered, 4)?.content?.kind).toBe("PROMISE");
    expect(seenBy(alleged, 4)?.content?.kind).toBe("REPORT");
    const ledger = baseLedger();
    expect(proveVillageLoan({ foundation, ledger, exchange: offered }, proof).ok).toBe(false);
    expect(proveVillageLoan({ foundation, ledger: disbursed(), exchange: alleged }, proof).ok).toBe(
      false,
    );
    expect(balanceOf(ledger, accountId(0), resourceId(0))).toBe(20);
  });
  it("given an actual loan order when proving the earlier request then the book alone establishes the disbursement", () => {
    const ledger = disbursed();
    const before = hashState(ledger);
    const ctx = { foundation, ledger, exchange: stated() };
    expect(value(proveVillageLoan(ctx, proof))).toMatchObject({
      operationId: 22,
      obligation: 0,
      quantity: 100,
      from: 1,
      to: 0,
      at: AT + 20,
      due: 11 * 86400,
    });
    expect(proveVillageLoan(ctx, { ...proof, at: AT }).ok).toBe(false);
    expect(proveVillageLoan(ctx, { ...proof, operationId: 23 }).ok).toBe(false);
    expect(balanceOf(ledger, accountId(0), resourceId(0))).toBe(120);
    expect(balanceOf(ledger, accountId(1), resourceId(0))).toBe(30);
    expect(hashState(ledger)).toBe(before);
  });
  it.each([{ amount: 99 }, { fact: factId(7) }, { dueDate: { year: 1, month: 1, day: 13 } }])(
    "given another loan %# when the amount or reference or due day differs then there is no matching transfer",
    (fields) => {
      expect(
        proveVillageLoan({ foundation, ledger: disbursed(fields), exchange: stated() }, proof).ok,
      ).toBe(false);
    },
  );
  it("given the opposite promised direction when matching only the amount then the receipt is rejected", () => {
    const exchange = value(
      recordVillageExchange({ decision: exchangeDecision(true, promise) }, { ...key, terms }),
    );
    expect(proveVillageLoan({ foundation, ledger: disbursed(), exchange }, proof).ok).toBe(false);
  });
});
