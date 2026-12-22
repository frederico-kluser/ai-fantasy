/** A single personal leisure choice with household spending authority (ADR 0069). */
import { div } from "../domain/math.ts";
import { err, ok } from "../domain/result.ts";
import { SECONDS_PER_DAY } from "./calendar.ts";
import { knowsPlaceOffer } from "./foundation-query.ts";
import { appraise } from "./leisure-benefits.ts";
import { restore, type Tastes } from "./leisure-learning.ts";
import {
  leisureSchema,
  type LeisureOption,
  type LeisureRefusal,
  type LeisureResult,
  type Offer,
  type Request,
  type VillageLeisure,
  type VillageLeisureContext,
} from "./leisure-schema.ts";
import { allocateVillageDay } from "./routine-day.ts";
import type { RoutineDayRequest } from "./routine-schema.ts";

export { recordVillageLeisure } from "./leisure-learning.ts";
export type {
  LeisureError,
  LeisureExperience,
  LeisureLearning,
  LeisureOption,
  LeisureRefusal,
  VillageLeisure,
  VillageLeisureContext,
  VillageLeisureReport,
  VillageLeisureRequest,
} from "./leisure-schema.ts";

function proposal(request: Request, offer: Offer, preference: number) {
  const { eventId, place, pursuit, payment } = offer;
  const { from, until } = request;
  const companion =
    pursuit.kind === "VISIT"
      ? { resident: pursuit.resident, accepted: pursuit.accepted, meeting: pursuit.meeting }
      : undefined;
  return {
    eventId,
    place,
    from,
    until,
    preference,
    activity: "LEISURE" as const,
    companion,
    payment,
  };
}

function dayFor(
  request: Request,
  offers: Offer[],
  options: readonly LeisureOption[],
): RoutineDayRequest {
  const { resident, account, currency, from } = request;
  const preferences = new Map(options.map((row) => [row.eventId, row.benefit.total]));
  return {
    formatVersion: 1,
    day: div(from, SECONDS_PER_DAY),
    resident,
    account,
    currency,
    fatigue: 0,
    hunger: 0,
    leisureCooldown: 0,
    offers: offers.map((row) => proposal(request, row, preferences.get(row.eventId) ?? 0)),
  };
}

interface Eligible {
  readonly offers: Offer[];
  readonly refused: LeisureRefusal[];
}

// At zero preference WAIT always wins. LAR-06 verifies every alternative on the
// same opening. Discard this draft and retain only the feasibility decisions.
function feasible(ctx: VillageLeisureContext, request: Request): LeisureResult<Eligible> {
  const known = request.offers
    .filter((row) => knowsPlaceOffer(ctx.foundation, request.resident, row.place, "LEISURE"))
    .sort((a, b) => a.eventId - b.eventId);
  const trial = allocateVillageDay(ctx, dayFor(request, known, []));
  if (!trial.ok) return trial;
  const refused: LeisureRefusal[] = [...(trial.value.journal[0]?.refused ?? [])];
  const blocked = new Set(refused.map((row) => row.eventId));
  const offers = [];
  for (const row of known) {
    if (blocked.has(row.eventId)) continue;
    if ((row.payment?.amount ?? 0) > request.budget)
      refused.push({ eventId: row.eventId, reason: "BUDGET_LIMIT" });
    else offers.push(row);
  }
  return ok({ offers, refused: refused.sort((a, b) => a.eventId - b.eventId) });
}

function compareOptions(
  ctx: VillageLeisureContext,
  request: Request,
  offers: Offer[],
  tastes: Tastes,
) {
  const options: LeisureOption[] = [];
  for (const offer of offers) {
    const option = appraise(request, offer, ctx.values, tastes);
    if (!option.ok) return option;
    options.push(option.value);
  }
  const selected = allocateVillageDay(ctx, dayFor(request, offers, options));
  if (!selected.ok) return selected;
  const day = selected.value;
  const selectedId = day.journal[0]?.chosen.eventId;
  const chosen = options.find((row) => row.eventId === selectedId) ?? null;
  return ok({ day, chosen, options });
}

/**
 * Compare one interval's known opportunities using the participant's own PSI-05 view.
 * The caller may adopt the selected routine draft once, or discard it unchanged.
 * Later learning requires an independent completion receipt via recordVillageLeisure.
 */
export function chooseVillageLeisure(
  ctx: VillageLeisureContext,
  raw: unknown,
): LeisureResult<VillageLeisure> {
  const parsed = leisureSchema.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_LEISURE" });
  const request = parsed.data;
  const { from, until, budget, resident } = request;
  if (ctx.values.resident !== resident || ctx.values.at > from)
    return err({ code: "INVALID_VALUES" });
  const valid = feasible(ctx, request);
  if (!valid.ok) return valid;
  const prior = restore(ctx, from);
  if (!prior) return err({ code: "INVALID_HISTORY" });
  const { offers, refused } = valid.value;
  const selection = compareOptions(ctx, request, offers, prior.tastes);
  if (!selection.ok) return selection;
  return ok({
    formatVersion: 1,
    from,
    until,
    budget,
    ...selection.value,
    refused,
    history: prior.history,
    historyHash: prior.historyHash,
  });
}
