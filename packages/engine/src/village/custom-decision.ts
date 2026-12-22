/** Combine independent private evidence and live sanctions without changing the underlying books. */
import type { Audience, Decision, Notice, Occasion, Scope } from "./custom-schema.ts";
import { pressures } from "./custom-evidence.ts";
import { assessment } from "./custom-example.ts";
import { active, relationship } from "./custom-scope.ts";
import { canDiscussDirectly } from "./relationships.ts";

function audience(scope: Scope, row: Occasion) {
  const meeting = scope.context.visits.meetings.find((m) => m.eventId === row.meeting);
  if (!meeting || meeting.from > row.at || meeting.until <= row.at) return [];
  const { resident } = scope.input;
  if (!active(scope, resident, row.at) || !meeting.attention.some((id) => id === resident))
    return [];
  return meeting.attention.filter((id) => id !== resident && active(scope, id, row.at));
}

function permitted(scope: Scope, row: Occasion, witnesses: number[]) {
  if (!witnesses.length) return false;
  const { other, at } = row;
  if (other === null) return true;
  if (!witnesses.includes(other)) return false;
  const { resident } = scope.input;
  const first = relationship(scope, resident, other, at);
  const second = relationship(scope, other, resident, at);
  if (!first || !second) return null;
  return canDiscussDirectly(first, second);
}

function choice(score: number): Decision["action"] {
  if (score === 0) return "WAIT";
  return score > 0 ? "DO" : "REFUSE";
}

function reason(
  allowed: boolean,
  action: Decision["action"],
  base: number,
  approval: number,
): Decision["cause"] {
  if (!allowed) return "UNAVAILABLE";
  if (action === "WAIT") return "UNDECIDED";
  if (action !== choice(base)) return "COERCION";
  return action !== choice(approval) ? "INFLUENCE" : "EXPERIENCE";
}

function compared(list: Notice[], action: Decision["action"]): Audience[] {
  return list.map((row) => {
    if (action === "WAIT") return { ...row, stance: "IDLE" };
    const stance = action === row.expected ? "CONFORM" : "DISSENT";
    return { ...row, stance };
  });
}

export function decide(scope: Scope, row: Occasion, latest: Map<number, Notice>): Decision | null {
  const practice = scope.input.practices.find((p) => p.id === row.practice);
  if (!practice) return null;
  const view = assessment(scope, practice, row.at);
  const witnesses = audience(scope, row);
  const consent = permitted(scope, row, witnesses);
  if (!view || consent === null) return null;
  const relevant = pressures(scope, latest, row.at, practice.id, witnesses);
  const pressure = relevant.reduce((n, r) => n + (r.expected === "DO" ? r.cost : -r.cost), 0);
  const base = view.approval + view.influence;
  const score = base + pressure;
  const allowed = consent && view.example !== null;
  const action = allowed ? choice(score) : "WAIT";
  const cause = reason(allowed, action, base, view.approval);
  const norms = compared(relevant, action);
  return { ...row, ...view, witnesses, pressure, score, action, cause, norms };
}
