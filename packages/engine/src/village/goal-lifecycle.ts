/** Persistent reasons and deadlines from a single resident's decision log. */
import { projectVillageArchive, type ProjectedNews, type VillageArchive } from "./archive.ts";
import type { Change, Current, Diary, Project, VillageGoalFrame } from "./goal-schema.ts";
import type { Prefix } from "./goal-review.ts";

interface Notice {
  at: number;
  cause: number;
}
type End = NonNullable<Current["end"]>;

function remember(received: Map<number, Notice>, { alias, receipt, claims }: ProjectedNews) {
  for (const { attribute, value, subject, visibleAt } of claims) {
    if (attribute !== "DEATH_NOTICE" || value !== 1 || subject?.kind !== "RESIDENT") continue;
    const id = subject.resident;
    const at = Math.max(receipt.receivedAt, visibleAt);
    if (at < (received.get(id)?.at ?? Number.MAX_SAFE_INTEGER))
      received.set(id, { at, cause: alias });
  }
}

function notices(archive: VillageArchive, frame: VillageGoalFrame) {
  const { resident, life } = frame.body;
  const observer = { kind: "RESIDENT" as const, resident };
  const personal = projectVillageArchive(archive, { observer, at: life.instant });
  if (!personal.ok) return null;
  const received = new Map<number, Notice>();
  for (const copy of personal.value.news) remember(received, copy);
  return received;
}

function close(diary: Diary, goal: Current, end: End) {
  goal.end = end;
  goal.pause = null;
  const { at, cause, reason, successor } = end;
  diary.history.push({ id: goal.id, at, cause, reason, related: successor });
  for (const other of diary.projects.values()) {
    if (other.pause?.blockedBy !== goal.id) continue;
    other.pause = null;
    diary.history.push({ id: other.id, at, cause, reason: "RESUME", related: goal.id });
  }
}

function closure(goal: Current, now: number, inbox: Map<number, Notice>): End | null {
  const { deadline, partner, cause } = goal;
  if (goal.end) return null;
  const notice = partner === undefined ? undefined : inbox.get(partner);
  if (notice && notice.at < deadline) return { ...notice, reason: "BEREAVEMENT", successor: null };
  if (deadline > now) return null;
  return { at: deadline, cause, reason: "DEADLINE", successor: null };
}

function expire(diary: Diary, now: number, inbox: Map<number, Notice>, updates: Change[]) {
  const completed = new Set(updates.filter((row) => row.kind === "COMPLETE").map((row) => row.id));
  const due = [];
  for (const goal of diary.projects.values()) {
    const end = closure(goal, now, inbox);
    if (end?.reason === "DEADLINE" && end.at === now && completed.has(goal.id)) continue;
    if (end) due.push({ goal, end });
  }
  due.sort((a, b) => a.end.at - b.end.at || a.goal.id - b.goal.id);
  for (const { goal, end } of due) close(diary, goal, end);
}

function validOpening(row: Project, frame: VillageGoalFrame, received: Map<number, Notice>) {
  if (row.deadline <= row.at) return false;
  if (row.motive !== "PARTNER_CARE") return row.partner === undefined;
  const { partner } = row;
  if (partner === undefined || partner === frame.body.resident || received.has(partner))
    return false;
  return frame.body.foundation.identities.residents.some(({ id }) => id === partner);
}

function canPause(diary: Diary, goal: Current, blockedBy: number | null) {
  if (goal.pause || blockedBy === goal.id) return false;
  let blocker = blockedBy;
  while (blocker !== null) {
    const entry = diary.projects.get(blocker);
    if (!entry || entry.end || entry.id === goal.id) return false;
    blocker = entry.pause?.blockedBy ?? null;
  }
  return true;
}

function change(diary: Diary, row: Change) {
  const { id, at, cause, kind } = row;
  const goal = diary.projects.get(id);
  if (!goal || goal.end) return false;
  if (kind === "SUSPEND") {
    if (!canPause(diary, goal, row.blockedBy)) return false;
    goal.pause = { at, cause, blockedBy: row.blockedBy };
    diary.history.push({ id, at, cause, reason: kind, related: row.blockedBy });
    return true;
  }
  if (kind === "RESUME") {
    if (!goal.pause) return false;
    goal.pause = null;
    diary.history.push({ id, at, cause, reason: kind, related: null });
    return true;
  }
  return finish(diary, goal, row);
}

function finish(diary: Diary, goal: Current, row: Change) {
  const { id, at, cause, kind } = row;
  if (kind === "RESUME" || kind === "SUSPEND") return false;
  if (kind === "COMPLETE" && !diary.reservations.some((r) => r.until <= at && r.goals.includes(id)))
    return false;
  const successor = kind === "REPLACE" ? row.successor : null;
  if (successor !== null && (goal.at === at || diary.projects.get(successor)?.at !== at))
    return false;
  close(diary, goal, { at, cause, reason: kind, successor });
  return true;
}

/** Close at the original deadline or receipt, then admit today's own decisions in id order. */
export function revise(
  diary: Diary,
  plan: Prefix,
  frame: VillageGoalFrame,
  archive: VillageArchive,
) {
  const now = frame.body.life.instant;
  const inbox = notices(archive, frame);
  if (!inbox) return false;
  const updates = plan.changes.filter((row) => row.at === now);
  if (new Set(updates.map((row) => row.id)).size !== updates.length) return false;
  expire(diary, now, inbox, updates);
  for (const row of plan.projects) {
    if (row.at !== now) continue;
    if (diary.projects.has(row.id) || !validOpening(row, frame, inbox)) return false;
    diary.projects.set(row.id, { ...row, pause: null, end: null });
    diary.history.push({ id: row.id, at: now, cause: row.cause, reason: "START", related: null });
  }
  return updates.every((row) => change(diary, row));
}
