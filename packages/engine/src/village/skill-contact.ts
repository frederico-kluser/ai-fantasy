/** A personal record or a bounded window of actual attention, never a social label. */
import { villageEpisodeAt, type VillageMemoryEpisode } from "./episodes.ts";
import { expires, expose, instructor, recall, status } from "./skill-history.ts";
import type {
  Copy,
  Event,
  Exposure,
  Note,
  Read,
  Receipt,
  Refusal,
  Session,
  Student,
  Teaching,
  Trial,
} from "./skill-schema.ts";
import type { MeetingEvent } from "./visits.ts";

export function receipt(event: Event, reason: Refusal | null = null): Receipt {
  const { kind, id, actor, at } = event;
  return {
    kind,
    event: id,
    actor,
    at,
    reason,
    seconds: 0,
    material: 0,
    units: 0,
    correct: null,
    audience: [],
  };
}
export function duration({ method }: Session) {
  return method.steps.length * method.seconds;
}

function manual(copy: VillageMemoryEpisode, row: Read) {
  if (copy.receivedAt !== row.at || copy.perspective !== "DIRECT") return null;
  const fields = new Map(copy.details.map((d) => [d.attribute, d.value]));
  if (fields.get("FLAG") !== 707 || fields.get("COUNT") !== row.technique) return null;
  if (fields.get("TERM") !== row.index || copy.details.length !== 4) return null;
  const value = fields.get("VALUE");
  return value && value > 0 ? value : null;
}

function selected({ world }: Session, row: Read) {
  const { actor: resident, at, alias } = row;
  const result = world.context.episodes.read({ observer: { kind: "RESIDENT", resident }, at });
  if (!result.ok) return null;
  const { cut, observer } = result.value;
  if (cut !== at || observer.kind !== "RESIDENT" || observer.resident !== resident) return null;
  const copy = villageEpisodeAt(result.value, alias);
  return copy?.kind === "MEMORY" ? manual(copy, row) : null;
}

/** A manual contributes only its visible, numbered step, at the original receipt. */
export function study(session: Session, row: Read) {
  const { person } = session;
  const { at, id: source, index, alias, quality, understood } = row;
  const observed = selected(session, row);
  if (observed === null || person.seen.has(alias)) return null;
  person.seen.add(alias);
  expose(session, {
    index,
    observed,
    understood,
    source,
    alias,
    via: "READ",
    receivedAt: at,
    by: null,
    meeting: null,
    quality,
    at,
    expiresAt: expires(session, at),
  });
  person.until = at;
  return receipt(row);
}

function attending(meeting: MeetingEvent, actor: number, student: number) {
  return (
    meeting.attention.some((person) => person === actor) &&
    meeting.attention.some((person) => person === student)
  );
}

function contact(owner: Session, event: Teaching | Trial, student: Student) {
  const { world, method } = owner;
  const person = world.people.get(student.student);
  const meeting = world.context.visits.meetings.find((m) => m.eventId === student.meeting);
  if (!person?.active || !meeting) return null;
  if (!attending(meeting, event.actor, student.student)) return null;
  const learner = { world, person, method };
  const from = event.at - duration(owner);
  return { learner, event, student, meeting, from };
}

type Contact = NonNullable<ReturnType<typeof contact>>;

function gesture(window: Contact, note: Note, part: Copy): Exposure | null {
  const { learner, event, student, meeting, from } = window;
  const { index, understood } = part;
  const at = from + learner.method.seconds * index;
  const start = at - learner.method.seconds;
  if (meeting.from > start || meeting.until < at || learner.person.until > start) return null;
  const actual = note.parts.find((p) => p.index === index);
  if (!actual) return null;
  return {
    index,
    understood,
    observed: actual.understood,
    at,
    via: event.kind === "TEACH" ? "TAUGHT" : "SEEN",
    by: event.actor,
    source: event.id,
    receivedAt: event.at,
    meeting: student.meeting,
    quality: student.quality,
    alias: null,
    expiresAt: expires(learner, at),
  };
}

function transmit(window: Contact, note: Note) {
  const { learner, student } = window;
  let end = 0;
  for (const part of student.parts) {
    const seen = gesture(window, note, part);
    if (!seen) continue;
    expose(learner, seen);
    end = seen.receivedAt;
  }
  if (end) learner.person.until = end;
  return end > 0;
}

/** The observed movements are the performer's own actions, including mistakes. */
export function watch(session: Session, row: Trial, note: Note) {
  const audience: number[] = [];
  for (const witness of row.observers) {
    const view = contact(session, row, witness);
    if (view && transmit(view, note)) audience.push(witness.student);
  }
  return audience;
}

/** Intentional correction occupies both participants for the entire opportunity. */
export function teach(session: Session, row: Teaching) {
  const note = recall(session, row.at);
  if (!instructor(status(session, row.at, note), note)) return receipt(row, "UNQUALIFIED");
  const view = contact(session, row, row);
  if (!view || view.meeting.from > view.from || view.meeting.until < row.at)
    return receipt(row, "NO_CONTACT");
  if (view.learner.person.until > view.from) return receipt(row, "BUSY");
  transmit(view, note);
  view.learner.person.until = row.at;
  session.person.until = row.at;
  return { ...receipt(row), seconds: duration(session), audience: [row.student] };
}
