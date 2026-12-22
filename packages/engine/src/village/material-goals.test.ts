import { describe, it, expect } from "vitest";

import { instant, value } from "../../test/support/village.ts";
import {
  DAY,
  BUY,
  QUIET,
  SHARE,
  LEAVE,
  RENT,
  FEAR,
  PEER,
  CREDIT,
  RING,
  LOST,
  material,
  idealHistory,
  closedDay,
  earned,
  reserved,
  wealthyNeighbor,
  booked,
} from "../../test/support/village-material-goals.ts";
import { experience, eightGifts, home } from "../../test/support/village-values.ts";
import { hashState } from "../session/hash.ts";
import { villageMaterialGoalsAt } from "./material-goals.ts";

function read({ context, request, at }: ReturnType<typeof material>) {
  return value(villageMaterialGoalsAt(context, request, at));
}

describe("personal housing and ownership goals (PSI-06)", () => {
  it("given the same rented shelter when the durable histories differ then privacy and autonomy exchange priorities", () => {
    const rows = [RENT, QUIET, SHARE];
    const quiet = read(material(rows, idealHistory(601)));
    const free = read(material(rows, idealHistory(603)));
    expect(quiet.current).toEqual(free.current);
    expect(quiet.needs.SHELTER.gap).toBe(0);
    expect(quiet.goals).toMatchObject([
      { kind: "RENT", priority: 9198 },
      { kind: "SHARE", priority: 2000 },
    ]);
    expect(free.goals).toMatchObject([
      { kind: "RENT", priority: 2000 },
      { kind: "SHARE", priority: 9198 },
    ]);
    expect(quiet.needs.PRIVACY).toMatchObject({
      weight: 9198,
      gap: 10000,
      origins: [1, 2, 3, 4, 5, 6, 7, 8],
    });
  });

  it("given a family in a rental with no privacy when comparing five goals then shelter is counted once and each price is separate", () => {
    const state = read(material([RENT, BUY, QUIET, SHARE, LEAVE]));
    expect(state.current).toMatchObject({ home: 0, tenure: "RENT", privacy: 0 });
    expect(state.goals).toMatchObject([
      {
        kind: "BUY",
        priority: 0,
        reason: "NO_GAIN",
        effects: { SHELTER: 0, STABILITY: 0, PRIVACY: 0, AUTONOMY: 0, ATTACHMENT: 0 },
      },
      {
        kind: "RENT",
        origin: { alias: 4, at: 1002, home: 1, features: 5 },
        effects: { SHELTER: 0, PRIVACY: 2000 },
        cost: { money: 5, seconds: 1800 },
      },
      { kind: "SHARE", effects: { SHELTER: 0, AUTONOMY: 2000 }, cost: { money: 2, seconds: 300 } },
      {
        kind: "LEAVE",
        effects: { SHELTER: -10000, AUTONOMY: 2000, STABILITY: -2000 },
        priority: -10000,
      },
    ]);
    expect(state.wait).toMatchObject({ priority: 0, cost: { money: 0, seconds: 0 } });
  });

  it("given a secure lease when the resident fears eviction then the gap belongs to stability alone", () => {
    const stable = read(material([RENT, BUY]));
    const afraid = read(material([RENT, FEAR, BUY]));
    expect(stable.needs.STABILITY.gap).toBe(0);
    expect(afraid.needs.SHELTER).toEqual(stable.needs.SHELTER);
    expect(afraid.needs.STABILITY).toMatchObject({ gap: 7000 });
    expect(afraid.goals[0]).toMatchObject({
      priority: 1400,
      state: "OPEN",
      effects: { SHELTER: 0, STABILITY: 1400 },
    });
  });

  it("given no home when renting then the same roof covers the night as ownership", () => {
    const result = read(material([{ flag: 613 }, BUY, QUIET]));
    expect(result.goals).toMatchObject([
      { effects: { SHELTER: 10000 } },
      { effects: { SHELTER: 10000 } },
    ]);
  });

  it("given affection for a home when moving to another place then losing access has its own cost", () => {
    const result = read(material([RENT, BUY, QUIET], eightGifts(home)));
    expect(result.goals[0]?.effects.ATTACHMENT).toBe(0);
    expect(result.goals[1]?.effects.ATTACHMENT).toBe(-8998);
    expect(result.goals[1]?.priority).toBe(-6998);
  });

  it("given an unobserved wealthy neighbor when their private display changes then only a received reference matters", () => {
    const better = { ...BUY, features: { ...BUY.features, count: 8000 } };
    const poor = read(material([RENT, { ...PEER, value: 1000, recipient: 1 }, better]));
    const rich = read(material([RENT, { ...PEER, recipient: 1 }, better]));
    const known = read(material([RENT, PEER, better]));
    const unseen = read(material([RENT, better], [], wealthyNeighbor()));
    expect(unseen).toStrictEqual(read(material([RENT, better])));
    expect(hashState(rich)).toBe(hashState(poor));
    expect(rich).toStrictEqual(poor);
    expect(rich.reference).toBeNull();
    expect(rich.goals[0]?.effects.PRESTIGE).toBe(0);
    expect(known.reference).toMatchObject({ alias: 2, resident: 2, standard: 9000 });
    expect(known.goals[0]?.effects.PRESTIGE).toBe(1400);
  });

  it("given a deferred wage when the next day closes then a suspended goal can resume without changing its origin", () => {
    const wage = earned();
    const rows = [RENT, { ...QUIET, amount: 25 }];
    const before = read(material(rows, [], wage));
    const after = read(material(rows, [], closedDay(wage)));
    expect(before.budget).toMatchObject({ cash: 20, credit: 0 });
    expect(before.goals[0]).toMatchObject({
      state: "DEFERRED",
      reason: "FUNDS",
      reviewAt: 2 * DAY,
    });
    expect(after.budget.cash).toBe(29);
    expect(after.goals[0]).toMatchObject({ state: "OPEN", origin: before.goals[0]?.origin });
  });

  it("given known credit when the agreement expires then only current credit can cover the difference", () => {
    const costly = { ...QUIET, amount: 25 };
    const valid = read(material([RENT, CREDIT, costly]));
    const expired = read(material([RENT, { ...CREDIT, term: DAY }, costly]));
    expect(valid.budget.credit).toBe(10);
    expect(valid.goals[0]?.state).toBe("OPEN");
    expect(expired.goals[0]?.reason).toBe("FUNDS");
  });

  it("given a move and a visit splitting the next day when checking time then disjoint windows cannot pay one continuous cost", () => {
    const state = read(material([RENT, { ...QUIET, value: 40000 }], [], booked()));
    expect(state.budget.longestFree).toBe(36400);
    expect(state.goals[0]).toMatchObject({ state: "DEFERRED", reason: "TIME" });
  });

  it("given a price and a desired tenure when new personal records arrive then only the matching quality and right close it", () => {
    const target = { ...RENT, place: 1, value: 10000 };
    const rows = [
      RENT,
      QUIET,
      { ...target, flag: 612 },
      { ...target, value: 8000 },
      { ...target, at: DAY + 11 },
    ];
    const early = read(material(rows, idealHistory(601)));
    const later = read(material(rows, idealHistory(601), closedDay(closedDay())));
    expect(early.goals[0]?.end).toBeNull();
    expect(later.goals[0]).toMatchObject({
      state: "SATISFIED",
      end: { at: DAY + 11, alias: 14 },
      origin: early.goals[0]?.origin,
    });
    expect(later.needs.PRIVACY).toMatchObject({ gap: 0, weight: 9198 });
    expect(early.needs.PRIVACY.weight).toBe(later.needs.PRIVACY.weight);
  });

  it("given a known destination when seeking to leave then changing to that specific home may be an active desire", () => {
    const move = { ...LEAVE, features: QUIET.features };
    const next = { ...RENT, place: 1, value: 10000 };
    const first = read(material([RENT, move]));
    const wrong = read(material([RENT, move, { ...next, place: 2 }]));
    const last = read(material([RENT, move, next]));
    expect(first.goals[0]).toMatchObject({
      kind: "LEAVE",
      state: "OPEN",
      priority: 2000,
      effects: { SHELTER: 0, PRIVACY: 2000 },
    });
    expect(wrong.goals[0]?.end).toBeNull();
    expect(last.goals[0]).toMatchObject({ state: "SATISFIED", end: { alias: 4 } });
  });

  it("given a desire to leave when the resident moves then the first departure remains the evidence", () => {
    const state = read(material([RENT, LEAVE, { ...RENT, place: 1 }, RENT]));
    expect(state.goals[0]).toMatchObject({ state: "SATISFIED", end: { alias: 3, at: 1002 } });
  });

  it("given the desire to recover a ring when a different object appears then only actual possession of the ring ends the goal", () => {
    const priorities = [experience("UTILITY", 700), ...eightGifts()];
    const other = { ...LOST, value: 1, term: 8 };
    const open = read(material([RENT, LOST, RING, other], priorities));
    const done = read(material([RENT, LOST, RING, other, { ...LOST, value: 1 }], priorities));
    expect(open.goals[0]).toMatchObject({
      kind: "ACQUIRE",
      priority: 9348,
      effects: { UTILITY: 350, ATTACHMENT: 8998 },
      state: "OPEN",
    });
    expect(done.goals[0]).toMatchObject({ state: "SATISFIED", end: { alias: 14, at: 1004 } });
  });

  it("given an explicit withdrawal when the same home is rented later then the original reason for ending survives", () => {
    const withdrawal = { flag: 644, term: 2, value: 1 };
    const state = read(material([RENT, QUIET, withdrawal, { ...RENT, place: 1, value: 10000 }]));
    expect(state.goals[0]).toMatchObject({
      state: "ABANDONED",
      end: { alias: 4, at: 1002, reason: 1 },
    });
  });

  it("given a reversed document and a future signal when reading a saved cut then all aliases and priorities agree", () => {
    const initial = material([RENT, QUIET, SHARE]);
    const extra = material([RENT, QUIET, SHARE, { ...FEAR, at: DAY + 9 }]);
    const { context, request, at } = extra;
    const reversed = {
      ...request,
      signals: [...request.signals].reverse(),
      offers: [...request.offers].reverse(),
    };
    const reopened = value(
      villageMaterialGoalsAt(context, JSON.parse(JSON.stringify(reversed)), at),
    );
    expect(reopened).toStrictEqual(read(initial));
    expect(hashState(reopened)).toBe(hashState(read(initial)));
  });

  it("given cash committed by a reservation when reviewing a five unit rent then the goal is deferred", () => {
    const day = reserved();
    const state = read(material([RENT, QUIET], [], day));
    expect(day.money.closing).toBe(20);
    expect(state).toMatchObject({
      budget: { cash: 2, reserved: 18, credit: 0 },
      goals: [{ state: "DEFERRED", reason: "FUNDS" }],
    });
  });

  it("given a foreign household or stock balance when reopening then only the audited personal budget can be read", () => {
    const { context, request, at } = material([RENT, QUIET]);
    const { routine } = context;
    const cash = { ...routine.money, closing: 130 };
    const foreign = { ...routine, account: 1 as typeof routine.account, money: cash };
    const goods = {
      ...routine,
      currency: 1 as typeof routine.currency,
      money: { ...routine.money, closing: 10 },
    };
    expect(villageMaterialGoalsAt({ ...context, routine: foreign }, request, at).ok).toBe(false);
    expect(villageMaterialGoalsAt({ ...context, routine: goods }, request, at).ok).toBe(false);
    expect(
      villageMaterialGoalsAt({ ...context, routine: { ...routine, money: cash } }, request, at).ok,
    ).toBe(false);
  });

  it("given no peer when a quiet rental is obtained then later social comparison cannot revoke satisfaction", () => {
    const requested = { ...QUIET, features: { ...QUIET.features, count: 9000 } };
    const reached = { ...RENT, place: 1, value: 10000 };
    const before = read(material([RENT, requested, reached, PEER]));
    const known = read(material([RENT, PEER, requested, reached]));
    expect(before.goals[0]).toMatchObject({ state: "SATISFIED", end: { alias: 4 } });
    expect(known.goals[0]?.end).toBeNull();
  });

  it("given demonstrated possession when reconsidering utility then the item is no longer missing", () => {
    const state = read(
      material(
        [RENT, LOST, RING, { ...LOST, value: 1 }],
        [experience("UTILITY", 700), ...eightGifts()],
      ),
    );
    expect(state.goals[0]).toMatchObject({
      object: { gap: 0, attachment: 8998 },
      effects: { UTILITY: 0, ATTACHMENT: 0 },
    });
  });

  it("given oversized costs or prehistory when reading receipts then impossible input is rejected", () => {
    const { context, request, at } = material([RENT, QUIET]);
    const large = material([RENT, { ...QUIET, amount: 4294967296 }]);
    const formation = { ...context.formation, since: instant(2000) };
    expect(villageMaterialGoalsAt(large.context, large.request, at).ok).toBe(false);
    expect(villageMaterialGoalsAt({ ...context, formation }, request, at).ok).toBe(false);
  });

  it("given a mismatched budget or alias when reconstructing then the projection is refused", () => {
    const { context, request, at } = material([RENT, QUIET]);
    const other = {
      ...context,
      routine: { ...context.routine, resident: 1 as typeof context.routine.resident },
    };
    expect(villageMaterialGoalsAt(other, request, at).ok).toBe(false);
    expect(villageMaterialGoalsAt(context, request, instant(DAY - 1)).ok).toBe(false);
    expect(
      villageMaterialGoalsAt(
        context,
        { ...request, signals: request.signals.concat(request.signals) },
        at,
      ).ok,
    ).toBe(false);
    expect(
      villageMaterialGoalsAt(context, { ...request, signals: [{ at: 1000, alias: 12 }] }, at).ok,
    ).toBe(false);
    expect(
      villageMaterialGoalsAt(
        context,
        { ...request, offers: [{ at: 1001, alias: 2, features: 1 }] },
        at,
      ).ok,
    ).toBe(false);
    expect(villageMaterialGoalsAt(context, { ...request, formatVersion: 2 }, at).ok).toBe(false);
    expect(villageMaterialGoalsAt(context, { ...request, wealthOfNeighbors: 99999 }, at).ok).toBe(
      false,
    );
  });
});
