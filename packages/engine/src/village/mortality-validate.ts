/** Check the typed opening and cross-references before computing a terminal event. */
import { canonicalize } from "../session/canonical.ts";
import { checkVillageFoundation } from "./foundation.ts";
import { checkVillageArchive } from "./archive.ts";
import type { Instant } from "./calendar.ts";
import { parseVillageFamily } from "./family.ts";
import { residentExists } from "./foundation-shared.ts";
import { checkVillageHousing } from "./housing.ts";
import type { ResidentId } from "./ids.ts";
import { checkVillageLedger } from "./ledger.ts";
import { checkVillageLifeState } from "./life.ts";
import type { Plan } from "./mortality-schema.ts";
import type { MortalityContext, MortalityError } from "./mortality-types.ts";
import type { RoutinePending } from "./routine-schema.ts";

function sameCohort({ foundation, life, ledger }: MortalityContext) {
  const calendar = canonicalize(foundation.calendar);
  if (calendar !== canonicalize(life.calendar) || calendar !== canonicalize(ledger.calendar))
    return false;
  if (life.residents.length !== foundation.identities.nextResident) return false;
  return life.residents.every(({ resident, birth }) => {
    const identity = foundation.identities.residents[resident];
    const declared = birth.certainty === "EXACT" ? birth.instant : null;
    return identity?.bornAt === declared;
  });
}

function validBooks(ctx: MortalityContext) {
  const { life, family, ledger, housing, archive, foundation } = ctx;
  return (
    checkVillageFoundation(foundation).ok &&
    checkVillageLifeState(life).ok &&
    parseVillageFamily(family, life).ok &&
    checkVillageLedger(ledger).ok &&
    checkVillageHousing(foundation, housing).ok &&
    checkVillageArchive(archive).ok &&
    sameCohort(ctx)
  );
}

function validTimes(ctx: MortalityContext, cut: Instant) {
  const start = ctx.life.instant;
  return (
    Number.isSafeInteger(cut) &&
    cut >= start &&
    cut <= 4294967295 &&
    ctx.family.instant === start &&
    ctx.ledger.instant <= start &&
    ctx.archive.facts.every((row) => row.consolidatedAt <= start) &&
    ctx.archive.news.every((row) => row.receipt.receivedAt <= start)
  );
}

function freshFacts(ctx: MortalityContext, plan: Plan) {
  const { residents, households, places } = ctx.foundation.identities;
  const used = new Set([
    ...ctx.ledger.obligations.map((row) => row.deadline.id),
    ...[...residents, ...households, ...places].map((row) => row.createdBy),
    ...[...ctx.housing.transitions, ...ctx.housing.notices, ...ctx.family.events].map(
      (row) => row.fact,
    ),
  ]);
  const ids = [
    plan.fact,
    ...plan.activities.map((row) => row.eventId),
    ...[...plan.shocks, ...plan.episodes].map((row) => row.fact),
  ];
  return (
    plan.fact >= ctx.foundation.identities.nextFact &&
    ids.every((id) => !used.has(id)) &&
    new Set(ids).size === ids.length
  );
}

function wageOwner(ctx: MortalityContext, plan: Plan, pending: RoutinePending) {
  const target = ctx.ledger.accounts.find((row) => row.account === pending.order.to)?.holder;
  return target?.kind === "RESIDENT" && target.resident === plan.resident;
}

function validPayment(ctx: MortalityContext, plan: Plan, pending: RoutinePending) {
  const { ledger } = ctx;
  const { order, eventId, at } = pending;
  const activity = plan.activities.find((row) => row.eventId === eventId);
  return (
    activity?.kind === "WORK" &&
    at >= activity.until &&
    order.from !== order.to &&
    ledger.accounts.some((row) => row.account === order.from) &&
    wageOwner(ctx, plan, pending) &&
    ledger.resources.some((row) => row.resource === order.resource && row.kind === "CURRENCY") &&
    !ledger.receipts.some((row) => row.operationId === order.operationId)
  );
}

function validPayments(ctx: MortalityContext, plan: Plan) {
  const ids = plan.payments.map((row) => row.order.operationId);
  return (
    new Set(ids).size === ids.length &&
    new Set(plan.payments.map((row) => row.eventId)).size === ids.length &&
    plan.payments.every((row) => validPayment(ctx, plan, row))
  );
}

function validNotices(ctx: MortalityContext, plan: Plan) {
  const dead = new Set(
    ctx.archive.facts.filter((f) => f.kind === "DEATH").flatMap((f) => f.participants),
  );
  const known = (id: ResidentId) =>
    id !== plan.resident && !dead.has(id) && residentExists(ctx.foundation, id);
  return (
    new Set(plan.witnesses).size === plan.witnesses.length &&
    plan.witnesses.every(known) &&
    plan.messages.every(
      (row) => known(row.source) && known(row.recipient) && row.source !== row.recipient,
    )
  );
}

function validInputs(ctx: MortalityContext, plan: Plan) {
  return (
    residentExists(ctx.foundation, plan.resident) &&
    plan.episodes.every((row) => row.resident === plan.resident) &&
    plan.shocks.every((row) => row.at >= ctx.life.instant)
  );
}

/** Prior deaths win over a new request, even if the caller supplies a stale opening. */
export function mortalityProblem(
  ctx: MortalityContext,
  plan: Plan,
  at: Instant,
): MortalityError | null {
  if (!validBooks(ctx)) return { code: "INVALID_OPENING" };
  if (ctx.archive.facts.some((f) => f.kind === "DEATH" && f.participants.includes(plan.resident)))
    return { code: "ALREADY_DEAD" };
  if (!validTimes(ctx, at)) return { code: "INVALID_OPENING" };
  if (!validInputs(ctx, plan)) return { code: "INVALID_MORTALITY" };
  if (!freshFacts(ctx, plan)) return { code: "FACT_CONFLICT" };
  if (!validNotices(ctx, plan)) return { code: "INVALID_NOTICE" };
  if (!validPayments(ctx, plan)) return { code: "INVALID_PAYMENT" };
  return null;
}
