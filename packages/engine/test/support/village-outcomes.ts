/** Synthetic first-person forecasts over genuine MEN-01 and MEN-02 inputs. */
import { villageGoalsAt } from "../../src/village/goals.ts";
import { instant, value } from "./village.ts";
import { paymentClaims } from "./village-claims.ts";
import { agenda, BASE, LESSON, START, STUDY } from "./village-goals.ts";
import { observer } from "./village-inference.ts";

export const NOW = START;
export const LATER = START + 60;
export const ACCESS = { proposition: 7, version: 1, path: [], loss: 0 };
export const CLASS = { id: 1, seconds: 120, gain: -2, gate: null };
export const ORDER = { id: 2, seconds: 600, gain: 10, gate: ACCESS };
export const TRAINING = { source: "TASK", id: 20, steps: [CLASS, ORDER] };
export const JOB = {
  source: "TASK",
  id: 10,
  steps: [{ id: 3, seconds: 120, gain: 0, gate: { ...ACCESS, loss: -3 } }],
};
export const INPUT = {
  formatVersion: 1,
  resident: 0,
  at: NOW,
  importance: 10000,
  stress: 0,
  intelligence: 10000,
  perceptiveness: 8000,
  selfConfidence: 5000,
  limit: 64,
  detail: false,
  plans: [TRAINING],
};

export function poll(positive = 3, reportedAt = NOW) {
  const book = paymentClaims();
  for (let id = 1; id <= 5; id++) {
    book.tell(book.witness(id, reportedAt), 0, { at: NOW, version: id <= positive ? 1 : 2 });
  }
  return book.snapshot();
}

export function news(version: number, delivered = true) {
  const book = paymentClaims();
  const speaker = book.witness(1, NOW);
  book.tell(speaker, 0, { at: NOW, version: 1 });
  const privateCopy = book.tell(speaker, 2, { at: NOW, version });
  if (delivered) book.tell(privateCopy, 0, { at: LATER, version, cue: "CITED" });
  return book.snapshot();
}

export function threeCues() {
  const book = paymentClaims();
  const source = book.witness(1, NOW);
  for (const proposition of [7, 8, 9]) book.tell(source, 0, { at: NOW, proposition });
  return book.snapshot();
}

interface Settings {
  at?: number;
  count?: number;
  delay?: number;
  due?: number;
  urgent?: boolean;
}

export function scene(data = poll(), settings: Settings = {}) {
  const at = settings.at ?? NOW;
  const deadline = settings.due ?? STUDY.deadline;
  const school = { ...STUDY, importance: 0, delayPerHour: settings.delay ?? 0, deadline };
  const work = { ...school, id: 2, cause: 18, delayPerHour: 0, importance: 3 };
  const job = { ...LESSON, at, id: 10, goals: [2], seconds: 120 };
  const copies = Array.from({ length: settings.count ?? 1 }, (_, index) => ({
    ...job,
    id: 20 + index,
    goals: [1],
  }));
  const request = { ...BASE, projects: [school, work], offers: [job, ...copies] };
  const frames = at === NOW ? [0] : [0, at - NOW];
  const home = agenda(frames, { noMaterial: true, urgent: settings.urgent === true });
  const personal = value(villageGoalsAt(home, request, instant(at)));
  const { claims, formation } = observer(data, at);
  return { data, home, context: { agenda: personal, claims, formation } };
}

export function manyPlans() {
  const steps = [7, 8, 9].map((proposition, index) => ({
    id: index + 1,
    seconds: 120,
    gain: 10,
    gate: { ...ACCESS, proposition, path: [1, 0] },
  }));
  return [10, 20, 21, 22, 23, 24].map((id) => ({ source: "TASK", id, steps }));
}

export function contested() {
  const book = paymentClaims();
  book.tell(book.witness(1, NOW), 0, { at: NOW, version: 1 });
  book.tell(book.witness(2, NOW), 0, { at: NOW + 20, version: 2 });
  book.tell(book.witness(3, NOW), 0, { at: LATER, version: 2 });
  return book.snapshot();
}

export function leakedReview() {
  const { context } = scene(news(2));
  const future = value(context.claims.read({ resident: 0, at: LATER, proposition: 7 }));
  const claims = { read: () => ({ ok: true as const, value: { ...future, cut: instant(NOW) } }) };
  return { ...context, claims };
}
