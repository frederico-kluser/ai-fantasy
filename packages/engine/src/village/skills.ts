/** Transmit a learned technique through an observed action or a deliberate lesson (ADR 0085). */
import { err, ok, type Result } from "../domain/result.ts";
import {
  composeVillagePlan,
  type VillagePlanContext,
  type VillagePlanDecision,
  type VillagePlanError,
} from "./plans.ts";
import { duration, receipt, study, teach } from "./skill-contact.ts";
import { perform } from "./skill-exercise.ts";
import { repertoire } from "./skill-history.ts";
import {
  journal,
  learned,
  type Event,
  type MethodOffer,
  type Receipt,
  type Session,
  type VillageRepertoire,
  type VillageSkillContext,
  type VillageSkillError,
  type VillageSkillReplay,
  type Workshop,
} from "./skill-schema.ts";
import { openWorkshop } from "./skill-validation.ts";

export type {
  VillageSkillContext,
  VillageSkillError,
  VillageSkillRequest,
  VillageSkillReplay,
  VillageRepertoire,
  VillageLearnedPlanRequest,
} from "./skill-schema.ts";

function execute(session: Session, row: Exclude<Event, { kind: "LEAVE" }>) {
  const { world, person } = session;
  const from = row.kind === "READ" ? row.at : row.at - duration(session);
  if (from < person.until) return receipt(row, "BUSY");
  if (row.kind === "READ") return study(session, row);
  if (row.kind === "TEACH") return teach(session, row);
  const present = world.context.visits.stays.some(
    (stay) =>
      stay.resident === row.actor &&
      stay.from <= from &&
      row.at <= stay.until &&
      stay.activity !== "REST",
  );
  return present ? perform(session, row) : receipt(row, "ABSENT");
}

function apply(world: Workshop, row: Event): Receipt | null {
  const person = world.people.get(row.actor);
  if (!person) return null;
  if (!person.active) return receipt(row, "LEFT");
  if (row.kind === "LEAVE") {
    person.active = false;
    return receipt(row);
  }
  const method = world.methods.get(row.technique);
  if (!method) return null;
  return execute({ person, method, world }, row);
}

/**
 * Rebuild personal learning from an authenticated opening, a contact schedule and v1 events.
 * Refused activities remain auditable. A malformed source or failed posting aborts the draft.
 * Only a single resident's repertoire may be forwarded to that person's planning process.
 */
export function replayVillageSkills(
  context: VillageSkillContext,
  raw: unknown,
): Result<VillageSkillReplay, VillageSkillError> {
  const parsed = journal.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_SKILLS" });
  const world = openWorkshop(context, parsed.data);
  if (typeof world === "string") return err({ code: world });
  const { events, at } = parsed.data;
  const receipts: Receipt[] = [];
  for (const row of events.sort((a, b) => a.at - b.at || a.id - b.id)) {
    const entry = apply(world, row);
    if (!entry) return err({ code: row.kind === "READ" ? "INVALID_SOURCE" : "INVALID_LEDGER" });
    receipts.push(entry);
  }
  const people = [...world.people.values()]
    .map((person) => repertoire(world, person, at))
    .sort((a, b) => a.resident - b.resident);
  return ok({ formatVersion: 1, at, people, ledger: world.ledger, receipts });
}

function acquired(person: VillageRepertoire, offer: MethodOffer) {
  const skill = person.skills.find((entry) => entry.id === offer.id);
  if (skill?.status !== "KNOWN" || skill.tool !== offer.tool) return [];
  const { learnedAt, cause } = skill;
  if (learnedAt === null || cause === null) return [];
  return [{ ...offer, owner: person.resident, learnedAt, cause }];
}

/**
 * Attach only the learner's demonstrated techniques to personal offers and use MEN-06.
 * No owner, cause or acquisition date supplied by an offer can serve as proof of learning.
 */
export function composeLearnedVillagePlan(
  context: VillagePlanContext,
  person: VillageRepertoire,
  raw: unknown,
): Result<VillagePlanDecision, VillagePlanError> {
  const parsed = learned.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_PLAN" });
  const request = parsed.data;
  if (!person.active || person.resident !== request.resident || person.at !== request.at)
    return err({ code: "INVALID_VIEW" });
  const actions = request.actions.flatMap((offer) => acquired(person, offer));
  return composeVillagePlan(context, { ...request, actions });
}
