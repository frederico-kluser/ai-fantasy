/** Value the participant's own relief over one common leisure interval. */
import { BP_SCALE, clampInt, div, mulBp } from "../domain/math.ts";
import { err, ok } from "../domain/result.ts";
import { taste, type Tastes } from "./leisure-learning.ts";
import type { LeisureOption, LeisureResult, Offer, Request } from "./leisure-schema.ts";
import { scoreVillageBenefits, valueOfTarget, type VillageValues } from "./values.ts";

function bond(values: VillageValues, offer: Offer) {
  const { pursuit } = offer;
  if (pursuit.kind !== "VISIT") return 0;
  const personal = valueOfTarget(values, { kind: "PERSON", id: pursuit.resident });
  if (!personal) return 0;
  return clampInt(div(personal.trust + personal.attachment - personal.anger, 2), 0, BP_SCALE);
}

function relief(request: Request, offer: Offer, pleasure: number, friendship: number) {
  const { from, until, lowerDeficit, resident, boredom, loneliness } = request;
  const benefits = [
    {
      beneficiary: resident,
      dimension: "LEISURE",
      cause: offer.eventId,
      before: boredom,
      after: boredom - mulBp(boredom, pleasure),
      weight: 6000,
    },
  ];
  if (offer.pursuit.kind === "VISIT") {
    benefits.push({
      beneficiary: resident,
      dimension: "COMPANY",
      cause: offer.pursuit.meeting,
      before: loneliness,
      after: loneliness - mulBp(loneliness, friendship),
      weight: 4000,
    });
  }
  return scoreVillageBenefits({
    formatVersion: 1,
    from,
    until,
    available: true,
    lowerDeficit,
    floor: 0,
    curve: "LINEAR",
    cost: 0,
    promise: null,
    benefits,
  });
}

/** Only known, feasible and funded offers reach this stage. LAR-06 charges cash once. */
export function appraise(
  request: Request,
  offer: Offer,
  values: VillageValues,
  tastes: Tastes,
): LeisureResult<LeisureOption> {
  const learned = taste(tastes, offer, request.from);
  const friendship = bond(values, offer);
  const result = relief(request, offer, learned.pleasure, friendship);
  if (!result.ok) return err({ code: "INVALID_BENEFIT" });
  const benefit = result.value;
  const price = offer.payment?.amount ?? 0;
  const { eventId, place, pursuit } = offer;
  return ok({
    eventId,
    place,
    pursuit,
    ...learned,
    friendship,
    price,
    benefit,
    score: benefit.total - Math.min(BP_SCALE, price),
  });
}
