/** Review only personal projections available at each decision cut. */
import { hashState } from "../session/hash.ts";
import type { Instant } from "./calendar.ts";
import type { Offer, Request, VillageGoalContext, VillageGoalFrame } from "./goal-schema.ts";
import { routineContextError } from "./routine-check.ts";

function sameResident({ body, leisure, material, reflections }: VillageGoalFrame, id: number) {
  const { day } = leisure;
  return (
    body.resident === id &&
    material.resident === id &&
    day.resident === id &&
    reflections.resident === id &&
    day.account === body.account &&
    day.currency === body.currency &&
    material.budget.currency === body.currency
  );
}

function mindValid({ reflections, body }: VillageGoalFrame) {
  const { digest, ...clock } = reflections;
  const { at, events, active } = clock;
  if (at !== body.life.instant || hashState(clock) !== digest) return false;
  if (events.some((row) => row.until > at)) return false;
  return active === null || (active.from <= at && at < active.until);
}

function valid(frame: VillageGoalFrame, id: number) {
  const { body, leisure, material } = frame;
  const at = body.life.instant;
  if (!sameResident(frame, id) || !mindValid(frame)) return false;
  if (leisure.from !== at || leisure.until <= at || body.ledger.instant > at) return false;
  if (material.at > at || material.budget.until < leisure.until) return false;
  return routineContextError(body, leisure.day) === null;
}

/** Limit semantic checks to the supplied prefix. Frames are engine values, not wire inputs. */
export function reviews(ctx: VillageGoalContext, id: number, at: Instant) {
  const frames = ctx.frames
    .filter((row) => row.body.life.instant <= at)
    .sort((a, b) => a.body.life.instant - b.body.life.instant);
  if (!Number.isSafeInteger(at) || frames.at(-1)?.body.life.instant !== at) return null;
  const cuts = new Set<number>();
  for (const frame of frames) {
    if (!valid(frame, id) || cuts.has(frame.body.life.instant)) return null;
    cuts.add(frame.body.life.instant);
  }
  return { frames, cuts };
}

function order(a: { at: number; id: number }, b: { at: number; id: number }) {
  return a.at - b.at || a.id - b.id;
}

function coherent(offers: Offer[]) {
  const terms = new Map<number, Offer>();
  for (const offer of offers) {
    const prior = terms.get(offer.id);
    const ids = offer.goals.sort((a, b) => a - b);
    if (new Set(ids).size !== ids.length) return false;
    if (prior?.at === offer.at) return false;
    if (prior && (prior.seconds !== offer.seconds || prior.goals.join() !== ids.join()))
      return false;
    terms.set(offer.id, offer);
  }
  return true;
}

/** Canonical order and unique personal commands for the elapsed part of the diary. */
export function through(request: Request, cuts: Set<number>, at: Instant) {
  const known = (row: { at: number }) => row.at <= at;
  const projects = request.projects.filter(known).sort(order);
  const changes = request.changes.filter(known).sort(order);
  const offers = request.offers.filter(known).sort(order);
  const reservations = request.reservations.filter(known).sort(order);
  const commands = [...projects, ...changes];
  if (![...commands, ...offers, ...reservations].every((row) => cuts.has(row.at))) return null;
  if (new Set(commands.map((row) => row.cause)).size !== commands.length) return null;
  if (!coherent(offers)) return null;
  return { resident: request.resident, projects, changes, offers, reservations };
}

export type Prefix = NonNullable<ReturnType<typeof through>>;
