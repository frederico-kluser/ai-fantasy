/** Retention is anchored to actual exercise. Mere queries never refresh the trace. */
import { div } from "../domain/math.ts";
import type {
  Exposure,
  Learner,
  Mastery,
  Note,
  Session,
  Technique,
  Trial,
  VillageRepertoire,
  Workshop,
} from "./skill-schema.ts";

export function expires({ person, method }: Session, at: number) {
  const { rhythm } = person.formation.sensitivities;
  return at + method.retention + div(method.retention * rhythm, 10000);
}

function blank(id: number): Note {
  return {
    id,
    parts: [],
    history: [],
    attempts: [],
    learnedAt: null,
    cause: null,
    lastUse: null,
    dexterity: 2000,
  };
}

/** Drop forgotten steps, retaining the archival trail and the most recent use. */
export function recall({ person, method }: Session, at: number): Note {
  const note = person.notes.get(method.id) ?? blank(method.id);
  const parts = note.parts.filter((p) => p.expiresAt > at);
  if (parts.length === note.parts.length) return note;
  const dexterity = parts.length ? note.dexterity : 2000;
  return { ...note, parts, dexterity, learnedAt: null, cause: null };
}

/** The apprentice may have seen the gesture correctly and still have understood it wrongly. */
export function expose(session: Session, part: Exposure) {
  const { person, method } = session;
  const note = recall(session, part.at);
  const old = note.parts.find((p) => p.index === part.index);
  const changed = old?.understood !== part.understood;
  const parts = note.parts.filter((p) => p.index !== part.index);
  parts.push(part);
  parts.sort((a, b) => a.index - b.index);
  // Both logs belong to this unpublished draft. Append once per event.
  note.history.push(part);
  const proof = changed ? { learnedAt: null, cause: null } : {};
  person.notes.set(method.id, { ...note, ...proof, parts });
}

// Local memoization is valid for this learner, this instant and this immutable dependency graph.
function qualified(session: Session, at: number, cache: Map<number, boolean>, id: number): boolean {
  const known = cache.get(id);
  if (known !== undefined) return known;
  const method = session.world.methods.get(id);
  if (!method) return false;
  const sub = { ...session, method };
  const note = recall(sub, at);
  const ready =
    note.learnedAt !== null && method.prerequisites.every((dep) => qualified(sub, at, cache, dep));
  cache.set(id, ready);
  return ready;
}

export function prerequisites(session: Session, at: number, cache = new Map<number, boolean>()) {
  return session.method.prerequisites.every((id) => qualified(session, at, cache, id));
}

export function status(
  session: Session,
  at: number,
  note: Note,
  cache = new Map<number, boolean>(),
): Mastery {
  if (note.parts.length === 0) return "LOST";
  if (note.parts.length < session.method.steps.length) return "PARTIAL";
  if (!session.person.active || !prerequisites(session, at, cache)) return "BLOCKED";
  return note.learnedAt === null ? "READY" : "KNOWN";
}

export function instructor(current: Mastery, note: Note) {
  return current === "KNOWN" && note.dexterity >= 3000;
}

function attempt(note: Note, trial: Trial, correct: boolean) {
  const { kind, quality, id: operation, at } = trial;
  const before = note.dexterity;
  const rate = note.parts.every((p) => p.via === "TAUGHT") ? 3000 : 1000;
  const after = kind === "IMITATE" ? before : before + div(rate * (quality - before), 10000);
  return {
    kind,
    quality,
    operation,
    at,
    correct,
    before,
    after,
    sources: note.parts.map((p) => p.source),
  };
}

/** Feedback changes perceived dexterity even on a physical failure. Only correct practice certifies. */
export function exercise(session: Session, note: Note, trial: Trial) {
  const { person, method } = session;
  const actual = note.parts.every((p) => method.steps[p.index - 1] === p.understood);
  const correct = note.parts.length === method.steps.length && actual;
  const sample = attempt(note, trial, correct);
  note.attempts.push(sample);
  const expiresAt = expires(session, trial.at);
  const parts = note.parts.map((p) => ({ ...p, expiresAt }));
  const proof =
    trial.kind === "PRACTICE" && correct ? { learnedAt: trial.at, cause: trial.id } : {};
  const lastUse = trial.kind === "USE" ? trial.at : note.lastUse;
  person.notes.set(method.id, {
    ...note,
    ...proof,
    parts,
    dexterity: sample.after,
    lastUse,
  });
  return correct;
}

function capability(session: Session, at: number, cache: Map<number, boolean>) {
  const note = recall(session, at);
  const current = status(session, at, note, cache);
  return {
    ...note,
    status: current,
    canTeach: instructor(current, note),
    tool: current === "KNOWN" ? session.method.tool : null,
  };
}

/** Build sparse personal outputs without disclosing unseen methods or others' evaluations. */
export function repertoire(world: Workshop, person: Learner, at: number): VillageRepertoire {
  const cache = new Map<number, boolean>();
  const methods: Technique[] = [];
  for (const id of person.notes.keys()) {
    const method = world.methods.get(id);
    if (method) methods.push(method);
  }
  const skills = methods
    .sort((a, b) => a.id - b.id)
    .map((method) => capability({ world, method, person }, at, cache));
  return {
    formatVersion: 1,
    at,
    resident: person.formation.resident,
    active: person.active,
    skills,
  };
}
