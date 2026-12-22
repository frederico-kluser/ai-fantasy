/** Paid training, a personal tool and private PSI-02 evidence with a real LAR-04 ledger. */
import { villageGoalsAt } from "../../src/village/goals.ts";
import { createVillageLedger } from "../../src/village/ledger.ts";
import { villageValuesAt } from "../../src/village/values.ts";
import { instant, value } from "./village.ts";
import { baseFoundation, residentId } from "./village-foundation.ts";
import { BASE, STUDY } from "./village-goals.ts";
import { ledgerOpening } from "./village-ledgers.ts";
import { ACCESS, NOW, poll, scene } from "./village-outcomes.ts";

export const WORK = {
  id: 10,
  goal: 2,
  owner: 0,
  learnedAt: NOW - 20,
  cause: 11,
  requires: null,
  grants: null,
  seconds: 120,
  price: 0,
  payee: null,
  tool: 1,
  gain: 0,
  gate: null,
};
export const LESSON = {
  ...WORK,
  id: 20,
  goal: 1,
  cause: 12,
  price: 2,
  payee: 1,
  gain: -2,
  grants: 7,
};
export const COMMISSION = {
  ...WORK,
  id: 30,
  goal: 1,
  cause: 13,
  requires: 7,
  seconds: 600,
  gain: 10,
  gate: ACCESS,
};
export const METHODS = [WORK, LESSON, COMMISSION];

export const THINK = {
  formatVersion: 1,
  at: NOW,
  resident: 0,
  importance: 10000,
  stress: 0,
  intelligence: 10000,
  perceptiveness: 8000,
  selfConfidence: 5000,
  limit: 64,
  account: 0,
  currency: 0,
  cash: 20,
  tools: [1],
  actions: METHODS,
  risk: {
    variant: { kind: "EXPECTED" },
    waiting: null,
    stakes: [],
    courage: 2500,
    pressure: 0,
    impulsivity: 0,
    paralysis: 0,
  },
};

export function apprentice(data = poll(), at = NOW) {
  const { context, home } = scene(data, { at });
  const study = { ...STUDY, importance: 0, delayPerHour: 0 };
  const work = { ...study, id: 2, importance: 3, cause: 18, motive: "VOCATION" };
  const offers = [WORK, LESSON].map(({ id, goal, seconds, price }) => ({
    at,
    id,
    goals: [goal],
    seconds,
    money: price,
  }));
  const agenda = value(
    villageGoalsAt(home, { ...BASE, projects: [study, work], offers }, instant(at)),
  );
  const { archive } = data;
  const { formation, claims } = context;
  const profile = { formatVersion: 1, resident: 0, experiences: [] };
  const values = value(villageValuesAt({ formation, archive }, profile, instant(at)));
  return { agenda, formation, claims, values, archive };
}

export function workshop() {
  const opening = ledgerOpening();
  const accounts = opening.accounts.map((row) =>
    row.account === 0
      ? { ...row, holder: { kind: "RESIDENT" as const, resident: residentId(0) } }
      : row,
  );
  const balances = opening.balances.map((row) =>
    row.resource === 1 ? { ...row, amount: 1 } : row,
  );
  return value(createVillageLedger(baseFoundation(), { ...opening, accounts, balances }));
}

export const LOCK = { formatVersion: 1, at: NOW, resident: 0, operation: 100 };
export const TEACH = {
  ...LOCK,
  kind: "ATTEMPT",
  operation: 110,
  at: NOW + 120,
  from: NOW,
  step: 20,
  access: "OPEN",
  qualified: true,
  freeUntil: NOW + 3600,
  price: 2,
  payee: 1,
  tool: 1,
};
export const MAKE = {
  ...TEACH,
  operation: 120,
  at: NOW + 720,
  from: NOW + 120,
  step: 30,
  price: 0,
  payee: null,
};
export const REVIEW = { ...LOCK, operation: 130, at: NOW + 60, kind: "NEWS" };
