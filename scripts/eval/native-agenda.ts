/** Recompute one agenda row of the native engine on the prototype. */
import {
  cancelEvent,
  emptyAgenda,
  rescheduleEvent,
  runInstant,
  scheduleEvent,
  SCHEDULE_PHASES,
  type Instant,
  type ScheduleAction,
  type ScheduleAgenda,
  type ScheduleEntry,
  type ScheduleLimits,
  type SchedulePhase,
  type ScheduleRun,
  type VillageFactId,
} from "@ai-fantasy/engine";
import { itemAt } from "./village-quotas-recipe.ts";

const NONE = -1;
/** Operation, second, three limits and the number of steps. */
const HEADER = 6;
const WIDTH = 7;
const CANCEL = { STALE: 2, CANCELLED: 3, ALREADY_CANCELLED: 4 } as const;

/** `cause causeRevision action event revision second phase`, as in the native table. */
type Step = readonly number[];
export interface AgendaRow {
  readonly now: number;
  readonly limits: ScheduleLimits;
  readonly steps: readonly Step[];
}

export function agendaRow(words: readonly number[]): AgendaRow {
  const word = (index: number) => itemAt(words, index);
  const start = (index: number) => HEADER + index * WIDTH;
  const steps = Array.from({ length: word(5) }, (_, index) =>
    words.slice(start(index), start(index + 1)),
  );
  if (words.length !== start(steps.length)) throw new Error(`invalid row: ${words.join(" ")}`);
  return {
    now: word(1),
    limits: { maxEventsPerInstant: word(2), maxCausalWave: word(3), maxChildrenPerEvent: word(4) },
    steps,
  };
}

function actionOf(step: Step): ScheduleAction {
  const word = (index: number) => itemAt(step, index);
  const eventId = word(3) as VillageFactId;
  const place = {
    eventId,
    instant: word(5) as Instant,
    phase: SCHEDULE_PHASES[word(6)] as SchedulePhase,
  };
  if (word(2) === 0) return { kind: "SCHEDULE", ...place };
  if (word(2) === 1) return { kind: "RESCHEDULE", expectedRevision: word(4), ...place };
  return { kind: "CANCEL", eventId, expectedRevision: word(4) };
}

/** The prototype has no value for a root with a cause revision or for a child born with one. */
function malformed(step: Step): boolean {
  const child = step[0] !== NONE;
  return child !== (step[1] !== 0) || (child && step[2] === 0 && step[4] !== 0);
}

interface Opening {
  readonly agenda: ScheduleAgenda;
  readonly outcome: number;
}

/** Apply one root. An entry that waited since an earlier instant keeps its revision. */
function openRoot(agenda: ScheduleAgenda, step: Step, limits: ScheduleLimits): Opening | null {
  const action = actionOf(step);
  if (action.kind === "CANCEL") {
    const cancelled = cancelEvent(agenda, action);
    if (!cancelled.ok) return null;
    return { agenda: cancelled.value.agenda, outcome: CANCEL[cancelled.value.outcome] };
  }
  const fresh = action.kind === "SCHEDULE";
  const placed = fresh
    ? scheduleEvent(agenda, action, limits)
    : rescheduleEvent(agenda, action, limits);
  if (!placed.ok) return null;
  const entries = placed.value.agenda.entries.map((entry) =>
    fresh && entry.eventId === action.eventId ? { ...entry, revision: itemAt(step, 4) + 1 } : entry,
  );
  return { agenda: { ...placed.value.agenda, entries }, outcome: 1 };
}

interface Replay extends ScheduleRun {
  /** Steps that the rules returned, in order. */
  readonly asked: readonly number[];
}

/** Run the instant until the rules have returned `most` steps. The others are left out. */
function replay(row: AgendaRow, agenda: ScheduleAgenda, most: number): Replay | null {
  const asked: number[] = [];
  const rule = ({ eventId, revision }: ScheduleEntry) => {
    const due = row.steps.flatMap(([cause, version], index) =>
      cause === eventId && version === revision ? [index] : [],
    );
    const kept = due.slice(0, most - asked.length);
    asked.push(...kept);
    return kept.map((index) => actionOf(itemAt(row.steps, index)));
  };
  const run = runInstant(agenda, row.now as Instant, rule, row.limits);
  return run.ok ? { ...run.value, asked } : null;
}

/** A cancellation inside the instant is silent. Compare the markers before and after it. */
function childOutcome(row: AgendaRow, agenda: ScheduleAgenda, order: number, step: Step): number {
  if (step[2] !== 2) return 1;
  const marked = (most: number) =>
    replay(row, agenda, most)?.agenda.cancelled.some(
      (marker) => marker.eventId === step[3] && marker.revision === step[4],
    ) ?? false;
  if (marked(order)) return CANCEL.ALREADY_CANCELLED;
  return marked(order + 1) ? CANCEL.CANCELLED : CANCEL.STALE;
}

const entryWords = (entry: ScheduleEntry) => [
  ...[entry.eventId, entry.revision, entry.instant, entry.wave],
  ...[SCHEDULE_PHASES.indexOf(entry.phase), entry.cause?.eventId ?? NONE],
];

/** The values that the native engine must publish, or null when the prototype refuses the row. */
export function agendaAnswer(row: AgendaRow): readonly number[] | null {
  if (row.steps.some(malformed)) return null;
  const outcomes = row.steps.map(() => 0);
  let agenda = emptyAgenda();
  for (const [index, step] of row.steps.entries()) {
    if (step[0] !== NONE) continue;
    const opened = openRoot(agenda, step, row.limits);
    if (opened === null) return null;
    agenda = opened.agenda;
    outcomes[index] = opened.outcome;
  }
  const run = replay(row, agenda, row.steps.length);
  if (run === null) return null;
  for (const [order, index] of run.asked.entries()) {
    outcomes[index] = childOutcome(row, agenda, order, itemAt(row.steps, index));
  }
  const { entries, cancelled } = run.agenda;
  return [
    ...[run.processed.length, entries.length, cancelled.length, ...outcomes],
    ...[...run.processed, ...entries].flatMap(entryWords),
    ...cancelled.flatMap((marker) => [marker.eventId, marker.revision]),
  ];
}
