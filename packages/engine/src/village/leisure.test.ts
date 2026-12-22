import { describe, expect, it } from "vitest";
import { instant, value } from "../../test/support/village.ts";
import { foundationWithPlace, residentId } from "../../test/support/village-foundation.ts";
import { reserveOrder, runLedgerOk, transferOrder } from "../../test/support/village-ledgers.ts";
import {
  afternoon,
  another,
  completion,
  hobby,
  hour,
  invitation,
  ticket,
  walk,
  withFriend,
} from "../../test/support/village-leisure.ts";
import { planStays, stayRequest } from "../../test/support/village-visits.ts";
import { hashState } from "../session/hash.ts";
import { itemAt } from "../domain/lookup.ts";
import { chooseVillageLeisure, recordVillageLeisure } from "./leisure.ts";
import { checkVillageVisits } from "./visits.ts";

describe("discretionary time and money (PSI-07)", () => {
  it("given no income or cash when comparing a paid hobby and a walk then only the walk takes time", () => {
    const ctx = afternoon();
    const ledger = runLedgerOk(ctx.ledger, 0, [transferOrder(10, 0, 1, 0, 20)]).ledger;
    const offers = [{ ...hobby, payment: ticket }, walk];
    const freeDay = { ...hour, from: hour.from + 86400, until: hour.until + 86400, offers };
    const result = value(chooseVillageLeisure({ ...ctx, ledger }, freeDay));
    expect(result.chosen).toMatchObject({ eventId: 23, price: 0, pleasure: 5000, score: 3000 });
    expect(result.options).toHaveLength(1);
    expect(result.refused).toEqual([{ eventId: 20, reason: "INSUFFICIENT_BALANCE" }]);
    expect(result.day.time).toMatchObject({ prior: 0, leisure: 3600, free: 82800 });
    expect(result.day.money).toMatchObject({ opening: 0, income: 0, closing: 0, expenses: 0 });
    expect(result.day.ledger).toEqual(ledger);
    expect(result.day.visits.stays).toMatchObject([
      { resident: 0, eventId: 23, activity: "LEISURE" },
    ]);
  });

  it("given a permitted expense when the hobby wins then only the declared payment and personal benefit are posted", () => {
    const ctx = afternoon();
    const initial = hashState(ctx);
    const offers = [{ ...hobby, payment: ticket }];
    const result = value(chooseVillageLeisure(ctx, { ...hour, offers }));
    expect(result.chosen).toMatchObject({
      eventId: 20,
      price: 3,
      score: 2997,
      benefit: {
        from: hour.from,
        until: hour.until,
        total: 3000,
        cost: 0,
        lines: [
          {
            dimension: "LEISURE",
            beneficiary: 0,
            causes: [20],
            before: 10000,
            after: 5000,
            points: 3000,
          },
        ],
      },
    });
    expect(result.day.journal[0]?.chosen.order).toMatchObject({
      operationId: 11,
      amount: 3,
      from: 0,
      to: 1,
      resource: 0,
    });
    expect(result.day.money).toMatchObject({ opening: 20, closing: 17, expenses: 3 });
    expect(result.day.ledger.receipts).toHaveLength(1);
    expect(hashState(ctx)).toBe(initial);
  });

  it("given cash set aside for a household when spending authority is smaller then the activity cannot consume the rest", () => {
    const ctx = afternoon();
    const offers = [{ ...hobby, payment: ticket }];
    const result = value(chooseVillageLeisure(ctx, { ...hour, budget: 2, offers }));
    expect(result.refused).toEqual([{ eventId: 20, reason: "BUDGET_LIMIT" }]);
    expect(result.options).toEqual([]);
    expect(result.chosen).toBeNull();
    expect(result.day.ledger).toEqual(ctx.ledger);
    expect(result.day.visits).toEqual(ctx.visits);
  });

  it("given a prior reservation when the budget permits a full ticket then the holder cannot spend reserved cash", () => {
    const ctx = afternoon();
    const ledger = runLedgerOk(ctx.ledger, 0, [reserveOrder(1, 0, 0, 18)]).ledger;
    const offers = [{ ...hobby, payment: ticket }];
    const result = value(chooseVillageLeisure({ ...ctx, ledger }, { ...hour, offers }));
    expect(result.refused).toEqual([{ eventId: 20, reason: "INSUFFICIENT_FREE" }]);
    expect(result.day.ledger).toEqual(ledger);
  });

  it.each([{ boredom: 0 }, { lowerDeficit: 10000 }])(
    "given no effective demand %# when offered a free walk then waiting wins",
    (condition) => {
      const result = value(
        chooseVillageLeisure(afternoon(), { ...hour, ...condition, offers: [walk] }),
      );
      expect(result.chosen).toBeNull();
      expect(result.day.time.leisure).toBe(0);
      expect(result.day.journal[0]?.chosen.activity).toBe("WAIT");
      expect(
        recordVillageLeisure(result, { ...completion, eventId: 23, practiceSeconds: 0 }).ok,
      ).toBe(false);
    },
  );
});

describe("information and company", () => {
  it("given an accepted invitation from a distant friend when no common stay exists then affection cannot make a meeting", () => {
    const result = value(
      chooseVillageLeisure(afternoon(), { ...hour, offers: [invitation, walk] }),
    );
    expect(result.refused).toEqual([{ eventId: 24, reason: "COMPANION_ABSENT" }]);
    expect(result.options).toHaveLength(1);
    expect(result.chosen?.eventId).toBe(23);
    expect(result.day.visits.meetings).toEqual([]);
  });

  it("given a friend present when only acceptance changes then a refusal leaves both calendars untouched", () => {
    const ctx = withFriend();
    const offers = [{ ...invitation, pursuit: { ...invitation.pursuit, accepted: false } }];
    const result = value(chooseVillageLeisure(ctx, { ...hour, offers }));
    expect(result.refused).toEqual([{ eventId: 24, reason: "INVITATION_DECLINED" }]);
    expect(result.options).toEqual([]);
    expect(result.day.visits).toEqual(ctx.visits);
  });

  it("given a common hour when the resident remembers trust then the same invitation outranks a walk and occupies both agendas once", () => {
    const request = { ...hour, offers: [walk, invitation] };
    const neutral = value(chooseVillageLeisure(withFriend(false), request));
    const ctx = withFriend();
    const result = value(chooseVillageLeisure(ctx, request));
    expect(neutral.chosen?.eventId).toBe(23);
    expect(result.chosen).toMatchObject({ eventId: 24, friendship: 5000, score: 5000 });
    expect(result.chosen?.benefit.lines).toContainEqual(
      expect.objectContaining({
        dimension: "COMPANY",
        beneficiary: 0,
        causes: [25],
        points: 2000,
      }),
    );
    expect(result.day.journal[0]?.foregone?.eventId).toBe(23);
    expect(result.day.visits.meetings).toMatchObject([
      { eventId: 25, from: 37800, until: 41400, attention: [0, 1] },
    ]);
    expect(result.day.visits.stays).toHaveLength(2);
    expect(result.day.time).toMatchObject({ prior: 21600, leisure: 3600, free: 61200 });
    expect(value(chooseVillageLeisure(ctx, { ...hour, offers: [invitation, walk] }))).toEqual(
      result,
    );
  });

  it("given an unannounced activity when choosing then the participant cannot infer even its refusal", () => {
    const ctx = afternoon();
    const foundation = foundationWithPlace(ctx.foundation, 4, { offers: [] });
    const context = { ...ctx, foundation };
    const none = value(chooseVillageLeisure(context, { ...hour, offers: [] }));
    const hidden = value(chooseVillageLeisure(context, { ...hour, offers: [walk, invitation] }));
    expect(hidden).toEqual(none);
    expect(hidden.chosen).toBeNull();
  });

  it("given a known square without access when selecting then an impossible visit has no personal score", () => {
    const ctx = afternoon();
    const foundation = foundationWithPlace(ctx.foundation, 4, { allowed: [] });
    const result = value(chooseVillageLeisure({ ...ctx, foundation }, { ...hour, offers: [walk] }));
    expect(result.options).toEqual([]);
    expect(result.refused).toEqual([{ eventId: 23, reason: "ENTRY_DENIED" }]);
  });

  it("given another commitment when the hour overlaps then a free walk cannot reclaim the occupied time", () => {
    const ctx = afternoon();
    const visits = planStays(ctx.foundation, [stayRequest(17, 0, 4, "VISIT", [38000, 40000])]);
    const result = value(chooseVillageLeisure({ ...ctx, visits }, { ...hour, offers: [walk] }));
    expect(result.options).toEqual([]);
    expect(result.refused).toEqual([{ eventId: 23, reason: "AGENDA_CONFLICT" }]);
    expect(result.day.visits).toEqual(visits);
  });
});

function practiced() {
  const ctx = afternoon();
  const first = value(chooseVillageLeisure(ctx, { ...hour, offers: [hobby] }));
  const report = value(recordVillageLeisure(first, completion));
  return {
    ctx,
    first,
    report,
    next: {
      ...ctx,
      visits: first.day.visits,
      history: report.history,
      historyHash: report.historyHash,
    },
  };
}

describe("learning from completed activities", () => {
  it("given a practiced activity when repeating early then pleasure falls but a new variant or a full day restores novelty", () => {
    const { next, report } = practiced();
    expect(report.change).toMatchObject({ interestBefore: 0, interestAfter: 1250, skillAfter: 0 });
    expect(value(chooseVillageLeisure(next, another(21))).chosen?.pleasure).toBe(2500);
    expect(value(chooseVillageLeisure(next, another(21, 2))).chosen?.pleasure).toBe(5625);
    expect(value(chooseVillageLeisure(next, another(21, 1, 86399))).chosen?.pleasure).toBe(2500);
    expect(value(chooseVillageLeisure(next, another(21, 1, 86400))).chosen?.pleasure).toBe(5625);
  });

  it("given a learned hobby when repetition erodes interest then a new activity can replace it", () => {
    const { next } = practiced();
    const repeated = another(21);
    const request = { ...repeated, offers: [...repeated.offers, walk] };
    const result = value(chooseVillageLeisure(next, request));
    expect(result.chosen?.eventId).toBe(23);
    const varied = another(21, 2);
    expect(
      value(chooseVillageLeisure(next, { ...varied, offers: [...varied.offers, walk] })).chosen
        ?.eventId,
    ).toBe(21);
  });

  it("given two half minutes of actual practice when the second report arrives then only the confirmed minute raises the skill", () => {
    const { next, first, report } = practiced();
    const second = value(chooseVillageLeisure(next, another(21)));
    const confirmed = value(
      recordVillageLeisure(second, { ...completion, eventId: 21, at: 45000 }),
    );
    const passive = value(
      recordVillageLeisure(second, { ...completion, eventId: 21, at: 45000, practiceSeconds: 0 }),
    );
    expect(first.history).toEqual([]);
    expect(second.history).toEqual(report.history);
    expect(second.chosen?.skill).toBe(0);
    expect(confirmed.change).toMatchObject({ skillBefore: 0, skillAfter: 1 });
    expect(passive.change.skillAfter).toBe(0);
    const resumed = value(
      chooseVillageLeisure(
        { ...next, history: JSON.parse(JSON.stringify(next.history)) as unknown },
        another(21),
      ),
    );
    expect(hashState(resumed)).toBe(hashState(second));
  });

  it.each([
    { resident: 1 },
    { eventId: 21 },
    { at: 40000 },
    { practiceSeconds: 3601 },
    { practiceSeconds: -1 },
  ])("given a mismatched report %# when confirming then no practice is added", (input) => {
    const { first } = practiced();
    expect(recordVillageLeisure(first, { ...completion, ...input }).ok).toBe(false);
  });

  it("given a walk when reporting exercise time for a hobby then no skill can be minted", () => {
    const result = value(chooseVillageLeisure(afternoon(), { ...hour, offers: [walk] }));
    expect(recordVillageLeisure(result, { ...completion, eventId: 23 }).ok).toBe(false);
  });

  it("given an earlier meeting when the companion's stay changes to an ordinary visit then presence alone cannot confirm leisure", () => {
    const ctx = withFriend();
    const result = value(chooseVillageLeisure(ctx, { ...hour, offers: [invitation] }));
    const receipt = value(
      recordVillageLeisure(result, { ...completion, eventId: 24, practiceSeconds: 0 }),
    );
    const restored = {
      ...ctx,
      visits: result.day.visits,
      history: receipt.history,
      historyHash: receipt.historyHash,
    };
    const changed = planStays(ctx.foundation, [
      stayRequest(24, 0, 4, "LEISURE", [hour.from, hour.until]),
      stayRequest(15, 1, 4, "VISIT", [hour.from, hour.until]),
    ]);
    const visits = { ...restored.visits, stays: changed.stays };
    expect(checkVillageVisits(ctx.foundation, visits).ok).toBe(true);
    expect(chooseVillageLeisure(restored, another(21)).ok).toBe(true);
    expect(chooseVillageLeisure({ ...restored, visits }, another(21))).toMatchObject({
      ok: false,
      error: { code: "INVALID_HISTORY" },
    });
  });

  it("given a changed selection when confirming then the original choice still binds the activity", () => {
    const result = value(chooseVillageLeisure(afternoon(), { ...hour, offers: [walk] }));
    const chosen = { ...itemAt(result.options, 0), pursuit: hobby.pursuit };
    expect(recordVillageLeisure({ ...result, chosen }, { ...completion, eventId: 23 })).toEqual({
      ok: false,
      error: { code: "INVALID_REPORT" },
    });
  });

  it("given a confirmed walk when its stored receipt becomes a practiced hobby then the independent revision rejects it", () => {
    const ctx = afternoon();
    const result = value(chooseVillageLeisure(ctx, { ...hour, offers: [walk] }));
    const receipt = value(
      recordVillageLeisure(result, { ...completion, eventId: 23, practiceSeconds: 0 }),
    );
    const restored = {
      ...ctx,
      visits: result.day.visits,
      historyHash: receipt.historyHash,
      history: receipt.history,
    };
    const history = [
      { ...itemAt(receipt.history, 0), pursuit: hobby.pursuit, practiceSeconds: 3600 },
    ];
    expect(value(chooseVillageLeisure(restored, another(21))).chosen?.skill).toBe(0);
    expect(chooseVillageLeisure({ ...restored, history }, another(21))).toMatchObject({
      ok: false,
      error: { code: "INVALID_HISTORY" },
    });
  });

  it("given a diary without its independent reference when reopening then no prior practice can be learned", () => {
    const { ctx, first, report } = practiced();
    const restored = { ...ctx, visits: first.day.visits, history: report.history };
    expect(chooseVillageLeisure(restored, another(21)).ok).toBe(false);
    expect(chooseVillageLeisure({ ...restored, historyHash: hashState([]) }, another(21)).ok).toBe(
      false,
    );
  });

  it("given a repeated or unsupported history when reopening then a single stay cannot count twice", () => {
    const { ctx, next } = practiced();
    expect(
      chooseVillageLeisure({ ...next, history: [...next.history, ...next.history] }, another(21))
        .ok,
    ).toBe(false);
    expect(chooseVillageLeisure({ ...next, visits: ctx.visits }, another(21)).ok).toBe(false);
    expect(chooseVillageLeisure(next, { ...hour, offers: [] }).ok).toBe(false);
  });

  it("given another person's values or a future snapshot when deciding then the information is rejected", () => {
    const ctx = afternoon();
    const request = { ...hour, offers: [walk] };
    const foreign = { ...ctx.values, resident: residentId(1) };
    const future = { ...ctx.values, at: instant(39000) };
    expect(chooseVillageLeisure({ ...ctx, values: foreign }, request).ok).toBe(false);
    expect(chooseVillageLeisure({ ...ctx, values: future }, request).ok).toBe(false);
  });

  it.each([
    { formatVersion: 2 },
    { budget: -1 },
    { until: 90000 },
    { offers: [{ ...walk, payment: ticket }] },
    { offers: [hobby, hobby] },
    { offers: [{ ...hobby, skill: 99 }] },
  ])("given malformed opportunities %# when choosing then no proposal is applied", (input) => {
    expect(chooseVillageLeisure(afternoon(), { ...hour, offers: [], ...input }).ok).toBe(false);
  });
});
