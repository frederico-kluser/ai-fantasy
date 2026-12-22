/** Validate the technical dependency graph and the participants before opening a draft. */
import { parseVillageLedger } from "./ledger.ts";
import type {
  Event,
  Learner,
  SkillInput,
  Student,
  Technique,
  VillageSkillContext,
  Workshop,
} from "./skill-schema.ts";
import { checkVillageVisits } from "./visits.ts";

function unique(keys: number[]) {
  return new Set(keys).size === keys.length;
}

function acyclic(methods: Map<number, Technique>) {
  const complete = new Set<number>();
  const pending = new Set<number>();
  function walk(id: number): boolean {
    if (complete.has(id)) return true;
    const method = methods.get(id);
    if (!method || pending.has(id)) return false;
    pending.add(id);
    if (!method.prerequisites.every(walk)) return false;
    pending.delete(id);
    complete.add(id);
    return true;
  }
  return [...methods.keys()].every(walk);
}

function graph(catalog: Technique[]) {
  const methods = new Map(catalog.map((method) => [method.id, method]));
  if (methods.size !== catalog.length) return null;
  if (catalog.some((method) => !unique(method.prerequisites) || method.material === method.tool))
    return null;
  return acyclic(methods) ? methods : null;
}

function participants(context: VillageSkillContext, at: number) {
  const people = new Map<number, Learner>();
  for (const formation of context.formations) {
    const { resident, since } = formation;
    if (people.has(resident) || formation.at !== at || since > at) return null;
    if (context.foundation.identities.residents[resident]?.id !== resident) return null;
    people.set(resident, {
      formation,
      active: true,
      until: since,
      seen: new Set(),
      notes: new Map(),
    });
  }
  return people;
}

function witness(world: Workshop, row: Event, method: Technique, student: Student) {
  const pupil = world.people.get(student.student);
  if (!pupil || pupil.formation.resident === row.actor) return false;
  const indexes = student.parts.map((part) => part.index);
  student.parts.sort((a, b) => a.index - b.index);
  return unique(indexes) && indexes.every((index) => index <= method.steps.length);
}

function references(world: Workshop, row: Event) {
  if (row.kind === "LEAVE") return true;
  const method = world.methods.get(row.technique);
  if (!method) return false;
  if (row.kind === "READ") return row.index <= method.steps.length;
  if (row.kind === "TEACH") return witness(world, row, method, row);
  const observers = row.observers.sort((a, b) => a.student - b.student);
  return (
    unique(observers.map((o) => o.student)) &&
    observers.every((o) => witness(world, row, method, o))
  );
}

function valid(world: Workshop, input: SkillInput) {
  const { events, at } = input;
  if (!unique(events.map((row) => row.id))) return false;
  for (const row of events) {
    const person = world.people.get(row.actor);
    if (!person || row.at < person.formation.since) return false;
    if (row.at > at || row.at < world.ledger.instant) return false;
    if (!references(world, row)) return false;
  }
  return true;
}

/** Zod gave us a disposable event copy. Canonicalize that copy and leave the caller untouched. */
export function openWorkshop(context: VillageSkillContext, input: SkillInput) {
  const methods = graph(input.catalog);
  if (!methods) return "INVALID_SKILLS";
  const people = participants(context, input.at);
  if (!people || !checkVillageVisits(context.foundation, context.visits).ok)
    return "INVALID_CONTEXT";
  const ledger = parseVillageLedger(context.ledger);
  if (!ledger.ok || ledger.value.instant > input.at) return "INVALID_LEDGER";
  const world: Workshop = { context, ledger: ledger.value, people, methods };
  return valid(world, input) ? world : "INVALID_SKILLS";
}
