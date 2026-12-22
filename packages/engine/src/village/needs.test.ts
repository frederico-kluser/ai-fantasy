import { describe, expect, it } from "vitest";

import { factId, placeId, residentId } from "../../test/support/village-foundation.ts";
import {
  accountId,
  loanOrder,
  reserveOrder,
  resourceId,
  runLedgerOk,
  transferOrder,
} from "../../test/support/village-ledgers.ts";
import {
  DRINK,
  EAT,
  OPEN,
  REST,
  SHIFT,
  START,
  WASH,
  needsContext,
  needsState,
  through,
} from "../../test/support/village-needs.ts";
import { instant, value } from "../../test/support/village.ts";
import { hashState } from "../session/hash.ts";
import { balanceOf } from "./ledger.ts";
import { advanceLife } from "./life.ts";
import {
  advanceVillageNeeds,
  createVillageNeeds,
  nextNeedsWake,
  startVillageActivity,
} from "./needs.ts";
import { planStay } from "./visits.ts";

describe("a household ration", () => {
  it("given one portion when two are requested then rationing one spends and relieves once", () => {
    const original = needsState();
    const before = hashState(original);
    expect(startVillageActivity(original, { ...EAT, portions: 2 })).toMatchObject({
      ok: false,
      error: { code: "INSUFFICIENT_BALANCE" },
    });
    const meal = value(startVillageActivity(original, EAT));
    expect(meal.levels.hunger).toBe(1800);
    expect(balanceOf(meal.ledger, accountId(0), resourceId(1))).toBe(0);
    const result = through(meal, 1, 31, 60);
    expect(result.levels.hunger).toBe(1804);
    expect(result.ledger.receipts).toMatchObject([
      { operationId: 20, kind: "LOSS", status: "APPLIED" },
    ]);
    expect(result.history).toMatchObject([
      { eventId: 31, consumption: { operationId: 20, amount: 1, resource: 1, relief: 1200 } },
    ]);
    expect(startVillageActivity(result, { ...EAT, until: START + 120, eventId: 40 })).toMatchObject(
      {
        ok: false,
        error: { code: "DUPLICATE_OPERATION" },
      },
    );
    expect(hashState(original)).toBe(before);
  });

  it("given a reserved portion when hungry then no meal or recovery is admitted", () => {
    const ctx = needsContext();
    const { ledger } = runLedgerOk(ctx.ledger, START, [reserveOrder(1, 0, 1, 1)]);
    const ready = value(createVillageNeeds({ ...ctx, ledger }, OPEN));
    expect(startVillageActivity(ready, EAT)).toMatchObject({
      ok: false,
      error: { code: "INSUFFICIENT_FREE" },
    });
    expect(ready.levels.hunger).toBe(3000);
  });

  it("given two water units when drinking then washing then the separate deficits fall", () => {
    const drink = value(startVillageActivity(needsState({ hygiene: 1 }), DRINK));
    expect(drink.levels).toMatchObject({ thirst: 700, hygiene: 1 });
    const wash = value(startVillageActivity(through(drink, 20), WASH));
    expect(wash.levels).toMatchObject({ thirst: 702, hygiene: 0 });
    expect(wash.remainders.hygiene).toBe(0);
    expect(balanceOf(wash.ledger, accountId(0), resourceId(2))).toBe(0);
    expect(balanceOf(wash.ledger, accountId(0), resourceId(1))).toBe(1);
    expect(
      startVillageActivity(through(wash, 90), {
        ...DRINK,
        eventId: 41,
        operationId: 23,
        until: START + 120,
      }),
    ).toMatchObject({
      ok: false,
      error: { code: "INSUFFICIENT_BALANCE" },
    });
  });

  it("given a different household or indistinct goods when opening then access is rejected", () => {
    const ctx = needsContext();
    expect(createVillageNeeds(ctx, { ...OPEN, account: 1 })).toMatchObject({
      ok: false,
      error: { code: "INVALID_ACCOUNT" },
    });
    expect(createVillageNeeds(ctx, { ...OPEN, food: 2 })).toMatchObject({
      ok: false,
      error: { code: "INVALID_STOCK" },
    });
    expect(createVillageNeeds(ctx, { ...OPEN, water: 0 })).toMatchObject({
      ok: false,
      error: { code: "INVALID_STOCK" },
    });
  });

  it("given full care dependency when acting without support then consumption and work are refused", () => {
    const dependent = value(createVillageNeeds(needsContext(0), OPEN));
    expect(startVillageActivity(dependent, EAT)).toMatchObject({
      ok: false,
      error: { code: "CARE_REQUIRED" },
    });
    expect(startVillageActivity(dependent, SHIFT)).toMatchObject({
      ok: false,
      error: { code: "UNFIT_FOR_WORK" },
    });
  });
});

describe("exact intervals and interruptions", () => {
  it("given a scheduled charge when sleeping then the debt settles without waking the resident", () => {
    const ctx = needsContext();
    const { ledger } = runLedgerOk(ctx.ledger, START, [loanOrder(1, 1, 0, 7)]);
    const charges = [{ at: START + 25, operationId: 2, obligation: 0, amount: 7 }];
    const ready = value(createVillageNeeds({ ...ctx, ledger }, { ...OPEN, charges }));
    const sleeping = value(startVillageActivity(ready, REST));
    expect(nextNeedsWake(sleeping)).toMatchObject({
      at: START + 25,
      charge: true,
      completed: false,
    });
    const paid = through(sleeping, 7, 24, 25);
    expect(paid.ledger.receipts[1]).toMatchObject({ instant: START + 25, status: "APPLIED" });
    expect(paid.ledger.obligations[0]?.outstanding).toBe(0);
    expect(paid.history).toEqual([]);
    const end = through(paid, 900, 3599, 3600);
    expect(end.levels).toEqual({ fatigue: 100, hunger: 3250, thirst: 2860, hygiene: 2125 });
    expect(end.history).toMatchObject([{ completed: true, until: START + 3600 }]);
    expect(end).toEqual(through(sleeping, 3600));
  });

  it("given a later commitment when sleeping then the alarm shortens only the sleep", () => {
    const ctx = needsContext();
    const { visits } = value(
      planStay(ctx.foundation, ctx.visits, {
        eventId: factId(55),
        resident: residentId(0),
        place: placeId(3),
        activity: "WORK",
        from: instant(START + 2100),
        until: instant(START + 2500),
      }),
    );
    const ready = value(createVillageNeeds({ ...ctx, visits }, OPEN));
    const sleep = value(startVillageActivity(ready, { ...REST, lead: 300 }));
    expect(nextNeedsWake(sleep)).toMatchObject({ at: START + 1800, alarm: true });
    const end = through(sleep, 3600);
    expect(end.life.instant).toBe(START + 1800);
    expect(end.levels.fatigue).toBe(550);
    expect(end.visits.stays).toMatchObject([
      { eventId: 30, until: START + 1800 },
      { eventId: 55, from: START + 2100 },
    ]);
    expect(end.history).toMatchObject([{ alarm: true, completed: false }]);
  });

  it("given a pause when waiting awake then only elapsed simulated time changes deficits", () => {
    const wait = value(
      startVillageActivity(needsState(), { activity: "WAIT", until: START + 3600 }),
    );
    expect(value(advanceVillageNeeds(wait, START + 3600, { paused: true }))).toEqual(wait);
    expect(through(wait, 3600).levels).toEqual({
      fatigue: 1300,
      hunger: 3250,
      thirst: 2860,
      hygiene: 2125,
    });
  });

  it("given an unfinished shift when hunger crosses then whole and split advances interrupt at second fifteen", () => {
    const work = value(startVillageActivity(needsState({ hunger: 7499 }), SHIFT));
    expect(nextNeedsWake(work)).toMatchObject({ at: START + 15, urgent: ["hunger"] });
    const prior = through(work, 7, 14);
    expect(prior.remainders.hunger).toBe(3500);
    expect(prior.history).toEqual([]);
    const cut = through(prior, 15);
    expect(cut.history).toMatchObject([
      { until: START + 15, completed: false, urgent: ["hunger"] },
    ]);
    expect(cut.remainders.hunger).toBe(150);
    expect(cut.ledger.receipts).toEqual([]);
    expect(cut.visits.stays).toMatchObject([{ eventId: 34, until: START + 15 }]);
    expect(hashState(cut)).toBe(hashState(through(work, 3600)));
    expect(nextNeedsWake(cut)).toBeNull();
  });

  it("given simultaneous hunger and thirst when rising then both interrupt once in canonical order", () => {
    const ready = needsState({ hunger: 7491, thirst: 7487 });
    const leisure = value(
      startVillageActivity(ready, {
        activity: "LEISURE",
        place: 4,
        eventId: 50,
        until: START + 600,
      }),
    );
    const end = through(leisure, 7, 129, 600);
    expect(end.history).toMatchObject([{ until: START + 130, urgent: ["hunger", "thirst"] }]);
    const drinking = value(startVillageActivity(end, { ...DRINK, until: START + 145 }));
    expect(nextNeedsWake(drinking)).toMatchObject({ at: START + 145, urgent: [] });
    const wait = value(
      startVillageActivity(through(drinking, 145), { activity: "WAIT", until: START + 20_000 }),
    );
    expect(nextNeedsWake(wait)).toMatchObject({ at: START + 18_130, urgent: ["thirst"] });
  });

  it("given a complete shift when its end is reached then the wage settles exactly once", () => {
    const work = value(startVillageActivity(needsState(), SHIFT));
    const end = through(work, 1800, 3600);
    expect(balanceOf(end.ledger, accountId(0), resourceId(0))).toBe(29);
    expect(end.ledger.receipts).toMatchObject([{ operationId: 23, instant: START + 3600 }]);
    expect(through(end, 3600)).toEqual(end);
  });

  it("given a live interval when time regresses or a second action starts then the clock is preserved", () => {
    const sleep = value(startVillageActivity(needsState(), REST));
    expect(startVillageActivity(sleep, EAT)).toMatchObject({ ok: false, error: { code: "BUSY" } });
    expect(advanceVillageNeeds(sleep, START - 1)).toMatchObject({
      ok: false,
      error: { code: "INVALID_INSTANT" },
    });
    expect(advanceVillageNeeds(sleep, START + 0.5)).toMatchObject({
      ok: false,
      error: { code: "INVALID_INSTANT" },
    });
    expect(sleep.life.instant).toBe(START);
  });

  it("given no known shelter when washing then the stock remains untouched", () => {
    const ready = needsState();
    expect(startVillageActivity(ready, { ...WASH, place: 3 })).toMatchObject({
      ok: false,
      error: { code: "NO_ACCESS" },
    });
    expect(ready.ledger.receipts).toEqual([]);
  });
});

describe("calendar boundaries", () => {
  it("given the same low preference when starting tired then waiting beats the proposed shift", () => {
    const offer = { ...SHIFT, preference: 0 };
    expect(startVillageActivity(needsState({ fatigue: 0 }), offer).ok).toBe(true);
    expect(startVillageActivity(needsState({ fatigue: 10 }), offer)).toMatchObject({
      ok: false,
      error: { code: "WAIT_PREFERRED" },
    });
  });

  it("given a claim on a loan when its key is promised then a meal cannot reuse that key", () => {
    const ctx = needsContext();
    const charges = [{ at: START + 20, obligation: 0, operationId: 20, amount: 7 }];
    expect(createVillageNeeds(ctx, { ...OPEN, charges })).toMatchObject({
      ok: false,
      error: { code: "INVALID_CHARGE" },
    });
    const { ledger } = runLedgerOk(ctx.ledger, START, [loanOrder(1, 1, 0, 7)]);
    const ready = value(createVillageNeeds({ ...ctx, ledger }, { ...OPEN, charges }));
    expect(startVillageActivity(ready, EAT)).toMatchObject({
      ok: false,
      error: { code: "DUPLICATE_OPERATION" },
    });
  });

  it("given an overnight rest when urgency and collection coincide then both close at midnight", () => {
    const ctx = needsContext();
    const life = value(advanceLife(ctx.life, instant(86_390)));
    const { ledger } = runLedgerOk(ctx.ledger, START, [loanOrder(1, 1, 0, 7)]);
    const levels = { ...OPEN.levels, thirst: 7499 };
    const charges = [{ at: 86_400, operationId: 2, obligation: 0, amount: 7 }];
    const ready = value(createVillageNeeds({ ...ctx, ledger, life }, { ...OPEN, levels, charges }));
    const sleep = value(startVillageActivity(ready, { ...REST, until: 88_000 }));
    expect(nextNeedsWake(sleep)).toMatchObject({ at: 86_400, charge: true, urgent: ["thirst"] });
    const end = value(advanceVillageNeeds(sleep, 88_000));
    expect(end.life.instant).toBe(86_400);
    expect(end.ledger.obligations[0]?.outstanding).toBe(0);
    expect(end.history).toMatchObject([{ until: 86_400, completed: false, urgent: ["thirst"] }]);
  });

  it("given a completed shift when a debt is also collected then only the net two coins remain", () => {
    const ctx = needsContext();
    const loan = runLedgerOk(ctx.ledger, 0, [loanOrder(1, 1, 0, 7)]);
    const { ledger } = runLedgerOk(loan.ledger, 1, [transferOrder(2, 0, 1, 0, 27)]);
    const charges = [{ at: SHIFT.until, operationId: 3, obligation: 0, amount: 7 }];
    const ready = value(createVillageNeeds({ ...ctx, ledger }, { ...OPEN, charges }));
    const shift = value(startVillageActivity(ready, SHIFT));
    const end = through(shift, 3599, 3600);
    expect(end.ledger.obligations[0]?.outstanding).toBe(0);
    expect(balanceOf(end.ledger, accountId(0), resourceId(0))).toBe(2);
  });
});
