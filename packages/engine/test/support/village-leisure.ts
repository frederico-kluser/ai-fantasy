/** One hour of private leisure with and without evidence of a bond. */
import { villageValuesAt } from "../../src/village/values.ts";
import { instant, value } from "./village.ts";
import { routineContext } from "./village-routines.ts";
import { experience, history } from "./village-values.ts";
import { planStays, stayRequest } from "./village-visits.ts";

export const walk = { eventId: 23, place: 4, pursuit: { kind: "WALK" } } as const;
export const hobby = {
  eventId: 20,
  place: 4,
  pursuit: { kind: "HOBBY", topic: 5, variation: 1 },
} as const;
export const ticket = { operationId: 11, counterparty: 1, amount: 3 };
export const invitation = {
  eventId: 24,
  place: 4,
  pursuit: { kind: "VISIT", resident: 1, accepted: true, meeting: 25 },
} as const;
export const hour = {
  formatVersion: 1,
  resident: 0,
  account: 0,
  currency: 0,
  budget: 10,
  from: 37800,
  until: 41400,
  boredom: 10000,
  loneliness: 10000,
  lowerDeficit: 0,
};
export const completion = {
  formatVersion: 1,
  resident: 0,
  eventId: 20,
  at: hour.until,
  practiceSeconds: 30,
};

export function afternoon(bond = true) {
  const encounter = experience("TRUST", 10000, { kind: "PERSON", id: 1 });
  const { context, document } = history(bond ? [encounter] : []);
  const values = value(villageValuesAt(context, document, instant(2000)));
  return { ...routineContext(), values };
}

export function withFriend(bond = true) {
  const ctx = afternoon(bond);
  const visits = planStays(ctx.foundation, [
    stayRequest(15, 1, 4, "LEISURE", [hour.from, hour.until]),
  ]);
  return { ...ctx, visits };
}

export function another(eventId: number, variation = 1, gap = 0) {
  return {
    ...hour,
    from: hour.until + gap,
    until: hour.until + gap + 3600,
    offers: [{ ...hobby, eventId, pursuit: { ...hobby.pursuit, variation } }],
  };
}
