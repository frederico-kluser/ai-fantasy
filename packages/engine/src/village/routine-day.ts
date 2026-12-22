/** Local choices for one civil day over existing stays, meetings and books (ADR 0049). */
import { itemAt } from "../domain/lookup.ts";
import { BP_SCALE, clampInt, div } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { SECONDS_PER_DAY } from "./calendar.ts";
import type { ResidentId } from "./ids.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import {
  dayMoney,
  openRoutineBook,
  paymentFor,
  tryRoutinePayment,
  type RoutineBook,
} from "./routine-book.ts";
import { readRoutineDay } from "./routine-check.ts";
import type { RoutineDay, RoutineOffer } from "./routine-schema.ts";
import type {
  RoutineContext,
  RoutineDayOutcome,
  RoutineDecision,
  RoutineError,
  RoutineOption,
  RoutineRefusal,
  RoutineTime,
} from "./routine-types.ts";
import { planMeeting, planStay } from "./visits-plan.ts";
import { agendaOfResident, movesOfResident, presenceIndex } from "./visits-query.ts";
import type { VillageVisits } from "./visits-types.ts";

interface Selection {
  readonly visits: VillageVisits;
  readonly book: RoutineBook;
  readonly option: RoutineOption;
}

const WAIT: RoutineOption = {
  activity: "WAIT",
  eventId: null,
  place: null,
  seconds: 0,
  net: 0,
  score: 0,
  paymentAt: null,
  order: null,
};

/** Continuous leisure, shared by the original invitation and its later confirmation. */
export function leisureCovers(
  visits: VillageVisits,
  resident: ResidentId,
  offer: Pick<RoutineOffer, "from" | "until" | "place">,
): boolean {
  let cursor = offer.from;
  for (const stay of agendaOfResident(visits, resident)) {
    if (stay.until <= cursor) continue;
    if (stay.from > cursor || stay.activity !== "LEISURE" || stay.place !== offer.place)
      return false;
    cursor = stay.until;
    if (cursor >= offer.until) return true;
  }
  return false;
}

function invite(
  foundation: VillageFoundation,
  visits: VillageVisits,
  day: RoutineDay,
  offer: RoutineOffer,
): Result<VillageVisits, RoutineRefusal> {
  const friend = offer.companion;
  if (friend === undefined) return ok(visits);
  if (!friend.accepted) return err("INVITATION_DECLINED");
  if (friend.resident === day.resident || !leisureCovers(visits, friend.resident, offer)) {
    return err("COMPANION_ABSENT");
  }
  const meeting = planMeeting(foundation, visits, {
    eventId: friend.meeting,
    place: offer.place,
    from: offer.from,
    until: offer.until,
    attention: [day.resident, friend.resident],
  });
  return meeting.ok ? ok(meeting.value.visits) : err(meeting.error.code);
}

function need(day: RoutineDay, offer: RoutineOffer): number {
  if (offer.activity === "WORK") return -day.fatigue + 0;
  if (offer.activity === "REST") return day.fatigue;
  if (offer.activity === "MEAL") return day.hunger;
  return 0;
}

function preference(visits: VillageVisits, day: RoutineDay, offer: RoutineOffer): number {
  if (offer.activity !== "LEISURE") return offer.preference;
  const repeated = visits.stays.some(
    (stay) =>
      stay.resident === day.resident &&
      stay.activity === "LEISURE" &&
      stay.place === offer.place &&
      stay.until <= offer.from &&
      offer.from - stay.until < day.leisureCooldown,
  );
  return repeated ? div(offer.preference, 2) : offer.preference;
}

function score(visits: VillageVisits, day: RoutineDay, offer: RoutineOffer): RoutineOption {
  const terms = offer.payment === undefined ? null : paymentFor(day, offer, offer.payment);
  const amount = terms?.order.amount ?? 0;
  const net = offer.activity === "WORK" ? amount : 0 - amount;
  const cash = clampInt(net, -BP_SCALE, BP_SCALE);
  return {
    activity: offer.activity,
    eventId: offer.eventId,
    place: offer.place,
    seconds: offer.until - offer.from,
    net,
    score: preference(visits, day, offer) + need(day, offer) + cash,
    paymentAt: terms?.at ?? null,
    order: terms?.order ?? null,
  };
}

function preview(
  foundation: VillageFoundation,
  prior: Selection,
  day: RoutineDay,
  offer: RoutineOffer,
): Result<Selection, RoutineRefusal> {
  if (offer.from < prior.book.opening.instant) return err("PAST_INSTANT");
  const stay = planStay(foundation, prior.visits, {
    eventId: offer.eventId,
    resident: day.resident,
    place: offer.place,
    from: offer.from,
    until: offer.until,
    activity: offer.activity === "MEAL" ? "VISIT" : offer.activity,
  });
  if (!stay.ok) return err(stay.error.code);
  const visits = invite(foundation, stay.value.visits, day, offer);
  if (!visits.ok) return visits;
  const book = tryRoutinePayment(prior.book, day, offer);
  if (!book.ok) return book;
  return ok({ visits: visits.value, book: book.value, option: score(prior.visits, day, offer) });
}

function compare(first: Selection, second: Selection): number {
  const a = first.option;
  const b = second.option;
  return b.score - a.score || (a.eventId ?? -1) - (b.eventId ?? -1);
}

function choose(
  foundation: VillageFoundation,
  prior: Selection,
  day: RoutineDay,
  alternatives: readonly RoutineOffer[],
): { readonly selected: Selection; readonly decision: RoutineDecision } {
  const eligible: Selection[] = [{ ...prior, option: WAIT }];
  const refused: RoutineDecision["refused"][number][] = [];
  for (const offer of alternatives) {
    const attempt = preview(foundation, prior, day, offer);
    if (attempt.ok) eligible.push(attempt.value);
    else refused.push({ eventId: offer.eventId, reason: attempt.error });
  }
  eligible.sort(compare);
  const selected = itemAt(eligible, 0);
  const decision = {
    from: itemAt(alternatives, 0).from,
    chosen: selected.option,
    foregone: eligible[1]?.option ?? null,
    refused,
  };
  return { selected, decision };
}

function priorTime(ctx: RoutineContext, day: RoutineDay): { prior: number; transit: number } {
  const start = day.day * SECONDS_PER_DAY;
  const clip = (from: number, until: number): number =>
    Math.max(0, Math.min(start + SECONDS_PER_DAY, until) - Math.max(start, from));
  const prior = presenceIndex(ctx.foundation, ctx.visits)
    .filter((row) => row.resident === day.resident)
    .reduce((sum, row) => sum + clip(row.from, row.until), 0);
  const transit = movesOfResident(ctx.visits, day.resident).reduce(
    (sum, row) => sum + clip(row.departAt, row.arriveAt),
    0,
  );
  return { prior, transit };
}

function timeForDay(
  ctx: RoutineContext,
  day: RoutineDay,
  journal: readonly RoutineDecision[],
): RoutineTime {
  const { prior, transit } = priorTime(ctx, day);
  const seconds = (activity: RoutineOffer["activity"]): number =>
    journal
      .filter((row) => row.chosen.activity === activity)
      .reduce((sum, row) => sum + row.chosen.seconds, 0);
  const work = seconds("WORK");
  const rest = seconds("REST");
  const meal = seconds("MEAL");
  const leisure = seconds("LEISURE");
  const free = SECONDS_PER_DAY - prior - transit - work - rest - meal - leisure;
  return { prior, transit, work, rest, meal, leisure, free };
}

function windows(offers: readonly RoutineOffer[]): readonly RoutineOffer[][] {
  const groups: RoutineOffer[][] = [];
  for (const offer of offers) {
    const last = groups.at(-1);
    if (last?.[0]?.from === offer.from) last.push(offer);
    else groups.push([offer]);
  }
  return groups;
}

/**
 * Simulates one resident's known opportunities, in increasing start order.
 * All choices in a window see the same agenda and book. The best feasible
 * option commits its visits and transfers together. Time and money close
 * against the opening records, including intervals crossing a day boundary.
 */
export function allocateVillageDay(
  ctx: RoutineContext,
  request: unknown,
): Result<RoutineDayOutcome, RoutineError> {
  const parsed = readRoutineDay(ctx, request);
  if (!parsed.ok) return parsed;
  const day = parsed.value;
  const opening = openRoutineBook(ctx.ledger, day);
  if (!opening.ok) return opening;
  const journal: RoutineDecision[] = [];
  let prior: Selection = {
    option: WAIT,
    visits: ctx.visits,
    book: opening.value,
  };
  for (const offers of windows(day.offers)) {
    const { selected, decision } = choose(ctx.foundation, prior, day, offers);
    journal.push(decision);
    prior = selected;
  }
  return ok({
    day: day.day,
    resident: day.resident,
    account: day.account,
    currency: day.currency,
    visits: prior.visits,
    ledger: prior.book.ledger,
    journal,
    time: timeForDay(ctx, day, journal),
    money: dayMoney(prior.book, day, journal),
    pending: prior.book.pending,
  });
}
