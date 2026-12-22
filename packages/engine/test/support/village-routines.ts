/** Two households sharing a currency, workshop and square (LAR-06). */
import { emptyVillageVisits } from "../../src/village/visits.ts";
import { baseFoundation, foundationWithPlace, residentId } from "./village-foundation.ts";
import { baseLedger, loanOrder, runLedgerOk, transferOrder } from "./village-ledgers.ts";

/** The first home also serves meals to its first resident. */
export function routineContext() {
  const foundation = foundationWithPlace(baseFoundation(), 0, {
    offers: [
      { kind: "SHELTER", knownBy: [residentId(0)] },
      { kind: "MEAL", knownBy: [residentId(0)] },
    ],
  });
  return { foundation, visits: emptyVillageVisits(), ledger: baseLedger() };
}

/** A day in which resident zero can spend the first household's cash. */
export function routineDay(...offers: readonly unknown[]) {
  return {
    formatVersion: 1,
    day: 0,
    resident: 0,
    account: 0,
    currency: 0,
    fatigue: 0,
    hunger: 20,
    leisureCooldown: 3600,
    offers,
  };
}

/** A two-hour shift paying nine units at completion. */
export const WORK = {
  eventId: 20,
  activity: "WORK",
  place: 3,
  from: 28_800,
  until: 36_000,
  preference: 10,
  payment: { operationId: 10, counterparty: 1, amount: 9 },
};

/** A competing rest in the home. */
export const REST = {
  eventId: 21,
  activity: "REST",
  place: 0,
  from: 28_800,
  until: 32_400,
  preference: 5,
};

/** A meal directly after work. */
export const MEAL = {
  eventId: 22,
  activity: "MEAL",
  place: 0,
  from: 36_000,
  until: 37_800,
  preference: 0,
  payment: { operationId: 11, counterparty: 1, amount: 3 },
};

/** An individual visit to the square. */
export const LEISURE = {
  eventId: 23,
  activity: "LEISURE",
  place: 4,
  from: 37_800,
  until: 41_400,
  preference: 11,
};

/** A higher-ranked social option that requires a free friend at the square. */
export const INVITATION = {
  ...LEISURE,
  eventId: 24,
  preference: 30,
  companion: { resident: 1, accepted: true, meeting: 25 },
};

/** Claim of an eligible resident on one exclusive bed. */
export function claim(holder: number, operationId: number) {
  return {
    holder,
    operationId,
    urgency: 1,
    deadline: null,
    known: true,
    consented: true,
    allowed: true,
    used: true,
  };
}

/** A single four-hour period on a household's bed. */
export function slot(index: number, ...claims: readonly unknown[]) {
  return { from: index * 14_400, until: (index + 1) * 14_400, claims };
}

/** A replayable closed queue. */
export function queue(...slots: readonly unknown[]) {
  return { formatVersion: 1, drawKey: { low: 1, high: 2 }, resource: 7, slots };
}

/** E1 on day fifteen. A seven-unit loan and the existing cash have already been spent. */
export function paydayContext() {
  const ctx = routineContext();
  const loan = runLedgerOk(ctx.ledger, 0, [loanOrder(1, 1, 0, 7)]);
  const spent = runLedgerOk(loan.ledger, 1, [transferOrder(2, 0, 1, 0, 27)]);
  return { ...ctx, ledger: spent.ledger };
}

/** Only the contractual payment instant changes between the two branches. */
export function payday(at: number) {
  const shift = {
    ...WORK,
    from: 1_280_000,
    until: 1_287_200,
    payment: { ...WORK.payment, at },
  };
  return { ...routineDay(shift), day: 14 };
}
