/** Personal access to offers and accounts at the beginning of a day (LAR-06). */
import { err, ok, type Result } from "../domain/result.ts";
import { SECONDS_PER_DAY } from "./calendar.ts";
import { knowsPlaceOffer } from "./foundation-query.ts";
import { residentExists } from "./foundation-shared.ts";
import { checkVillageLedger } from "./ledger-check.ts";
import {
  pendingSchema,
  routineDaySchema,
  type RoutineDay,
  type RoutineOffer,
  type RoutinePending,
} from "./routine-schema.ts";
import type { RoutineContext, RoutineDecision, RoutineError } from "./routine-types.ts";
import { checkVillageVisits } from "./visits-check.ts";

type DayAccount = Pick<RoutineDay, "resident" | "account" | "currency" | "day">;

function ownsAccount(ctx: RoutineContext, day: DayAccount): boolean {
  if (!residentExists(ctx.foundation, day.resident)) return false;
  const account = ctx.ledger.accounts.find((row) => row.account === day.account);
  const holder = account?.holder;
  if (holder === undefined) return false;
  if (holder.kind === "RESIDENT") return holder.resident === day.resident;
  return ctx.foundation.residences.some(
    (row) => row.resident === day.resident && row.household === holder.household,
  );
}

/** Validate the book, known calendar and spending authority at the selected day's boundary. */
export function routineContextError(ctx: RoutineContext, day: DayAccount): RoutineError | null {
  if (!checkVillageVisits(ctx.foundation, ctx.visits).ok || !checkVillageLedger(ctx.ledger).ok) {
    return { code: "INVALID_CONTEXT" };
  }
  if (ctx.ledger.instant >= (day.day + 1) * SECONDS_PER_DAY) return { code: "INVALID_DAY" };
  if (!ownsAccount(ctx, day)) return { code: "INVALID_ACCOUNT" };
  const currency = ctx.ledger.resources.find((row) => row.resource === day.currency);
  return currency?.kind === "CURRENCY" ? null : { code: "INVALID_CURRENCY" };
}

function matchesTerms(decisions: readonly RoutineDecision[], row: RoutinePending): boolean {
  const prior = decisions.find((item) => item.chosen.eventId === row.eventId)?.chosen.order;
  const order = row.order;
  return (
    prior?.kind === order.kind &&
    prior.operationId === order.operationId &&
    prior.resource === order.resource &&
    prior.from === order.from &&
    prior.to === order.to &&
    prior.amount === order.amount
  );
}

function acceptedAtOpening(
  ctx: RoutineContext,
  day: RoutineDay,
  pending: readonly RoutinePending[],
): boolean {
  const start = day.day * SECONDS_PER_DAY;
  const atStart = pending.every(
    (row) =>
      row.at === start && row.at >= ctx.ledger.instant && row.order.resource === day.currency,
  );
  if (!atStart) return false;
  const accepted = ctx.journal?.filter((item) => item.chosen.paymentAt === start) ?? [];
  return accepted.length === pending.length && pending.every((row) => matchesTerms(accepted, row));
}

function matchesPriorStay(ctx: RoutineContext, day: RoutineDay, row: RoutinePending): boolean {
  const start = day.day * SECONDS_PER_DAY;
  const stay = ctx.visits.stays.find((entry) => entry.eventId === row.eventId);
  if (stay?.resident !== day.resident || stay.from < start - SECONDS_PER_DAY) return false;
  if (stay.activity === "WORK") return row.order.to === day.account && stay.until <= start;
  return stay.activity !== "REST" && row.order.from === day.account && stay.until === start;
}

function duplicateError(
  ctx: RoutineContext,
  offers: readonly RoutineOffer[],
  pending: readonly RoutinePending[],
): RoutineError | null {
  const operations = new Set(ctx.ledger.receipts.map((receipt) => receipt.operationId));
  for (const row of pending) {
    const id = row.order.operationId;
    if (operations.has(id)) return { code: "DUPLICATE_OPERATION" };
    operations.add(id);
  }
  for (const row of offers) {
    if (row.payment === undefined) continue;
    const id = row.payment.operationId;
    if (operations.has(id)) return { code: "DUPLICATE_OPERATION" };
    operations.add(id);
  }
  const events = offers.flatMap((row) =>
    row.companion === undefined ? [row.eventId] : [row.eventId, row.companion.meeting],
  );
  for (const row of pending) events.push(row.eventId);
  return new Set(events).size === events.length ? null : { code: "DUPLICATE_EVENT" };
}

/** Hidden opportunities are excluded before comparing or recording any decisions. */
export function readRoutineDay(
  ctx: RoutineContext,
  raw: unknown,
): Result<RoutineDay & { readonly pending: readonly RoutinePending[] }, RoutineError> {
  const parsed = routineDaySchema.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_DAY" });
  const day = parsed.data;
  const failure = routineContextError(ctx, day);
  if (failure !== null) return err(failure);
  const offers = day.offers.filter((row) => {
    const kind = row.activity === "REST" ? "SHELTER" : row.activity;
    return knowsPlaceOffer(ctx.foundation, day.resident, row.place, kind);
  });
  const carried = pendingSchema.safeParse(ctx.pending === undefined ? [] : ctx.pending);
  if (!carried.success || !acceptedAtOpening(ctx, day, carried.data)) {
    return err({ code: "INVALID_PENDING" });
  }
  if (!carried.data.every((row) => matchesPriorStay(ctx, day, row))) {
    return err({ code: "INVALID_PENDING" });
  }
  const duplicate = duplicateError(ctx, offers, carried.data);
  if (duplicate !== null) return err(duplicate);
  offers.sort((a, b) => a.from - b.from || a.eventId - b.eventId);
  return ok({ ...day, offers, pending: carried.data });
}
