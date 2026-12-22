import { describe, expect, it } from "vitest";
import { residentId } from "../../test/support/village-foundation.ts";
import { value } from "../../test/support/village.ts";
import { accountId, resourceId, releaseOrder } from "../../test/support/village-ledgers.ts";
import { DRAW, POLICY, riskScene } from "../../test/support/village-risk.ts";
import {
  INPUT,
  NOW,
  LATER,
  news,
  poll,
  leakedReview,
} from "../../test/support/village-outcomes.ts";
import {
  WORK,
  LESSON,
  COMMISSION,
  METHODS,
  THINK,
  LOCK,
  TEACH,
  MAKE,
  REVIEW,
  apprentice,
  workshop,
} from "../../test/support/village-plans.ts";
import { hashState } from "../session/hash.ts";
import { balanceOf, freeBalanceOf, ledgerReport, runLedgerOrders } from "./ledger.ts";
import {
  composeVillagePlan,
  reserveVillagePlan,
  advanceVillagePlan,
  projectVillageOutcomes,
  proposeVillageAction,
} from "../index.ts";

const learner = apprentice();
const personal = accountId(0);
const coin = resourceId(0);
const tool = resourceId(1);
const job = { source: "TASK", id: 10, value: 3 };
const lesson = { source: "TASK", id: 20, value: 4 };

function think(raw: unknown = THINK, ctx = learner) {
  return value(composeVillagePlan(ctx, raw));
}

function propose(ctx: typeof learner, at: number) {
  const outlook = value(projectVillageOutcomes(ctx, { ...INPUT, at }));
  return value(proposeVillageAction({ ...ctx, outlook }, { ...POLICY, at }, DRAW));
}

function accepted(request: unknown = THINK, ctx = learner) {
  const decision = think(request, ctx);
  return value(
    reserveVillagePlan(workshop(), decision, { ...LOCK, expected: hashState(decision) }),
  );
}
type Booked = ReturnType<typeof accepted>;

function advance(booked: Booked, action: object, claims = learner.claims) {
  return advanceVillagePlan(
    { ...booked, claims },
    { ...action, expected: hashState(booked.state) },
  );
}

describe("a resident composes a bounded route from private knowledge", () => {
  it("given a lesson which grants the missing skill when comparing work then the two outcomes yield four", () => {
    const before = hashState(learner.agenda);
    const result = think();
    expect(result.baseline).toEqual(job);
    expect(result.selected).toEqual(lesson);
    expect(result.route).toMatchObject({
      goal: 1,
      deadline: NOW + 3600,
      steps: [
        { id: 20, grants: 7 },
        { id: 30, requires: 7 },
      ],
    });
    expect(result.cost).toMatchObject({ plans: 2, beliefs: 0, responses: 3, used: 6 });
    expect(result.options.find((x) => x.id === 20)?.outcomes).toMatchObject([
      { probability: 4000, value: -2 },
      { probability: 6000, value: 8 },
    ]);
    expect(think({ ...THINK, actions: METHODS.toReversed() })).toStrictEqual(result);
    expect(think(THINK, apprentice(poll(2))).selected).toEqual(job);
    expect(hashState(learner.agenda)).toBe(before);
  });
  it("given a short budget when the final response is missing then keep only a feasible local choice", () => {
    const result = think({ ...THINK, limit: 5 });
    expect(result.selected).toEqual(job);
    expect(result.cost).toMatchObject({ used: 5, remaining: 0, discarded: 1 });
    expect(result.trace).toMatchObject([{ id: 20, stop: "BUDGET" }]);
    expect(think({ ...THINK, limit: 6 }).selected).toEqual(lesson);
  });
  it("given a forecast about the creditor when the same cap binds then the inference is charged inside it", () => {
    const ask = { ...COMMISSION, gate: { ...COMMISSION.gate, path: [1] } };
    const result = think({ ...THINK, actions: [WORK, LESSON, ask], limit: 6 });
    expect(result.cost).toMatchObject({ beliefs: 1, used: 6, discarded: 1 });
    expect(result.selected).toEqual(job);
  });
  it("given missing or circular know-how when considering training then no unknown strategy can win", () => {
    expect(think({ ...THINK, actions: [WORK, LESSON] }).selected).toEqual(job);
    expect(
      think({ ...THINK, actions: [WORK, LESSON, { ...COMMISSION, grants: 7 }] }).selected,
    ).toEqual(job);
    expect(
      think({ ...THINK, actions: [WORK, LESSON, { ...COMMISSION, seconds: 3600 }] }).selected,
    ).toEqual(job);
    expect(think({ ...THINK, cash: 1 }).selected).toEqual(job);
    expect(think({ ...THINK, tools: [] }).selected).toEqual({ source: "WAIT", id: 0, value: 0 });
  });
  it("given another person's memory or a future receipt when learning then no private option escapes", () => {
    expect(composeVillagePlan(learner, { ...THINK, actions: [{ ...WORK, owner: 2 }] }).ok).toBe(
      false,
    );
    expect(
      composeVillagePlan(learner, { ...THINK, actions: [{ ...WORK, learnedAt: LATER }] }).ok,
    ).toBe(false);
    expect(composeVillagePlan(learner, { ...THINK, hiddenPlan: 10 }).ok).toBe(false);
    expect(composeVillagePlan({ ...learner, claims: leakedReview().claims }, THINK).ok).toBe(false);
    expect(
      composeVillagePlan(
        { ...learner, values: { ...learner.values, resident: residentId(1) } },
        THINK,
      ).ok,
    ).toBe(false);
  });
  it("given a private closure when the news has yet to arrive then even the full comparison remains identical", () => {
    const secret = think(THINK, apprentice(news(2)));
    expect(secret).toStrictEqual(think(THINK, apprentice(news(1))));
    expect(secret).toStrictEqual(think(THINK, apprentice(news(2, false))));
  });
});

describe("only the coordinator can commit a real step", () => {
  it("given two goals requiring one tool when the second tries to book then only the first reserves it", () => {
    const first = accepted();
    const other = think({ ...THINK, limit: 1 });
    const second = value(
      reserveVillagePlan(first.ledger, other, {
        ...LOCK,
        operation: 1010,
        expected: hashState(other),
      }),
    );
    expect(first.state.holds).toHaveLength(2);
    expect(freeBalanceOf(first.ledger, personal, coin)).toBe(18);
    expect(freeBalanceOf(first.ledger, personal, tool)).toBe(0);
    expect(second.state.lastAbandoned).toMatchObject({ goal: 2, reason: "RESOURCE" });
    expect(second.ledger).toStrictEqual(first.ledger);
  });
  it("given a paid lesson when the creditor declines then release only the remaining hold and keep the experience", () => {
    const taught = value(advance(accepted(), TEACH));
    expect(taught.state).toMatchObject({ status: "ACTIVE", paid: 2, completed: [{ step: 20 }] });
    const denied = value(advance(taught, { ...MAKE, access: "DENIED" }));
    expect(denied.state).toMatchObject({
      status: "ABANDONED",
      holds: [],
      lastAbandoned: { step: 30, goal: 1, reason: "DENIED", paid: 2 },
    });
    expect(balanceOf(denied.ledger, personal, coin)).toBe(18);
    expect(balanceOf(denied.ledger, accountId(1), coin)).toBe(132);
    expect(freeBalanceOf(denied.ledger, personal, tool)).toBe(1);
    const next = apprentice(poll(), MAKE.at);
    const review = value(
      composeVillagePlan({ ...next, previous: denied.state }, { ...THINK, at: MAKE.at }),
    );
    expect(review.selected).toEqual(job);
    expect(review.lastAbandoned).toEqual(denied.state.lastAbandoned);
    expect(advance(denied, MAKE).ok).toBe(false);
  });
  it("given no delivered news when checking a private closure then only the later receipt permits abandonment", () => {
    const hidden = apprentice(news(2));
    const booked = accepted(THINK, hidden);
    const before = value(advance(booked, { ...REVIEW, at: LATER - 1 }, hidden.claims));
    expect(before.state.status).toBe("ACTIVE");
    const after = value(advance(before, REVIEW, hidden.claims));
    expect(after.state.lastAbandoned).toMatchObject({ at: LATER, reason: "NEWS", observed: 2 });
    expect(after.ledger.reservations).toEqual([]);
    expect(balanceOf(after.ledger, personal, coin)).toBe(20);
  });
  it("given a failed real precondition when committing then no charge or unfinished hold survives", () => {
    const first = accepted();
    expect(value(advance(first, { ...TEACH, price: 4 })).state.lastAbandoned?.reason).toBe("TERMS");
    expect(
      value(advance(first, { ...TEACH, freeUntil: TEACH.at - 1 })).state.lastAbandoned?.reason,
    ).toBe("TIME");
    expect(value(advance(first, { ...TEACH, access: "CLOSED" })).state.lastAbandoned?.reason).toBe(
      "CLOSED",
    );
    expect(value(advance(first, { ...REVIEW, kind: "QUIT" })).ledger.reservations).toEqual([]);
    const taught = value(advance(first, TEACH));
    const refused = value(advance(taught, { ...MAKE, qualified: false }));
    expect(refused.state.lastAbandoned?.reason).toBe("PREREQUISITE");
    expect(refused.ledger.reservations).toEqual([]);
  });
  it("given a missing reservation or a stale action when committing then neither a missing tool nor a reused offer can pass", () => {
    const booked = accepted();
    expect(advance(booked, MAKE).ok).toBe(false);
    expect(advance(booked, { ...TEACH, resident: 1 }).ok).toBe(false);
    expect(advance(booked, { ...TEACH, operation: LOCK.operation }).ok).toBe(false);
    expect(
      advanceVillagePlan(
        { ...booked, claims: learner.claims },
        { ...TEACH, expected: "0000000000000000" },
      ).ok,
    ).toBe(false);
    const freed = value(
      runLedgerOrders(booked.ledger, {
        instant: booked.ledger.instant,
        orders: [releaseOrder(77, 1, 1)],
      }),
    );
    const blocked = value(advance({ ...booked, ledger: freed.ledger }, TEACH));
    expect(blocked.state.lastAbandoned?.reason).toBe("RESOURCE");
    expect(blocked.ledger.reservations).toEqual([]);
    expect(balanceOf(blocked.ledger, personal, coin)).toBe(20);
  });
  it("given the stored start of a real course when resuming then the second attempt completes the same route once", () => {
    const first = value(advance(accepted(), TEACH));
    const finish = value(advance(first, MAKE));
    expect(finish.state).toMatchObject({
      status: "COMPLETED",
      holds: [],
      paid: 2,
      completed: [{ step: 20 }, { step: 30 }],
    });
    expect(ledgerReport(finish.ledger).closes).toBe(true);
    expect(finish.ledger.reservations).toEqual([]);
    expect(value(advance(structuredClone(first), MAKE))).toStrictEqual(finish);
    expect(advance(finish, MAKE).ok).toBe(false);
  });
});

it("given a newly delivered closure when the intermediate review was omitted then the payment itself checks the news", () => {
  const hidden = apprentice(news(2));
  const result = value(advance(accepted(THINK, hidden), TEACH, hidden.claims));
  expect(result.state.lastAbandoned).toMatchObject({ reason: "NEWS", step: 30, observed: 2 });
  expect(result.ledger.reservations).toEqual([]);
  expect(balanceOf(result.ledger, personal, coin)).toBe(20);
});

it("given a delay before class when the order no longer fits the deadline then the prefix is not charged", () => {
  const delay = 2881;
  const late = value(
    advance(accepted(), { ...TEACH, at: TEACH.at + delay, from: TEACH.from + delay }),
  );
  expect(late.state.lastAbandoned?.reason).toBe("TIME");
  expect(late.state.paid).toBe(0);
  expect(late.state.holds).toEqual([]);
});

it("given no favorable testimony when every branch fails then retain the loss and distinguish it from a discarded prefix", () => {
  expect(think(THINK, apprentice(poll(0))).trace).toMatchObject([{ stop: "RISK", expected: -2 }]);
  expect(think({ ...THINK, limit: 5 }).trace).toMatchObject([{ stop: "BUDGET", expected: null }]);
});

it("given incomplete commitment records when confirming a step then the omitted tool cannot be ignored", () => {
  const booked = accepted();
  const state = { ...booked.state, holds: booked.state.holds.slice(0, 1) };
  const incomplete = advance({ ...booked, state }, TEACH);
  expect(incomplete).toEqual({ ok: false, error: { code: "INVALID_WORLD" } });
  const result = think();
  const changed = { ...result, at: LATER };
  expect(reserveVillagePlan(workshop(), changed, { ...LOCK, expected: hashState(result) })).toEqual(
    { ok: false, error: { code: "STALE_PLAN" } },
  );
});

it("given an unknown recipient when the first payment is due then changes in actual terms release all commitments", () => {
  const first = accepted({ ...THINK, actions: [WORK, { ...LESSON, payee: 99 }, COMMISSION] });
  const stopped = value(advance(first, { ...TEACH, payee: 99 }));
  expect(stopped.state.lastAbandoned).toMatchObject({ reason: "TERMS", step: 20, paid: 0 });
  expect(stopped.ledger.reservations).toEqual([]);
  expect(balanceOf(stopped.ledger, personal, coin)).toBe(20);
});

it("given a paid second step when class is over then only the remaining price and tool stay reserved", () => {
  const booked = accepted({
    ...THINK,
    actions: [WORK, LESSON, { ...COMMISSION, price: 3, payee: 1 }],
  });
  const first = value(advance(booked, TEACH));
  expect(balanceOf(first.ledger, personal, coin)).toBe(18);
  expect(freeBalanceOf(first.ledger, personal, coin)).toBe(15);
  expect(first.state.holds).toMatchObject([{ quantity: 3 }, { quantity: 1 }]);
  const done = value(advance(first, { ...MAKE, price: 3, payee: 1 }));
  expect(done.state).toMatchObject({ paid: 5, status: "COMPLETED" });
  expect(balanceOf(done.ledger, accountId(1), coin)).toBe(135);
  expect(done.ledger.reservations).toEqual([]);
  expect(ledgerReport(done.ledger).closes).toBe(true);
});

it("given two copies of one denial when new learning reopens the order then count one trial and use the new occasion only for the proposal", () => {
  const taught = value(advance(accepted(), TEACH));
  const refused = value(advance(taught, { ...MAKE, access: "DENIED" }));
  const at = MAKE.at + 1;
  const trial = { at: MAKE.at, version: 2, cause: MAKE.operation };
  const { archive } = riskScene({ trials: [trial, trial] });
  const view = { ...apprentice(poll(), at), archive, previous: refused.state };
  const known = { ...COMMISSION, learnedAt: at, cause: 135 };
  const result = value(composeVillagePlan(view, { ...THINK, at, actions: [WORK, LESSON, known] }));
  expect(result.options.find((row) => row.id === 20)?.estimate).toMatchObject({
    attempts: [120],
    prior: 6000,
    probability: 3333,
  });
  expect(result.selected).toEqual(job);
  expect(result.lastAbandoned).toEqual(refused.state.lastAbandoned);
  const original = propose(learner, NOW);
  const retry = propose(view, at);
  expect(original.receipt.address).not.toEqual(retry.receipt.address);
  expect(retry.receipt.address).toMatchObject({ cause: 17, instant: at });
});
