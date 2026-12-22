/** The registered R08 microcase rebuilt solely through the public village API. */
import {
  SECONDS_PER_DAY,
  createVillageLedger,
  villageGoalsAt,
  villageValuesAt,
  type VillageGoalRequest,
  type VillagePlanRequest,
} from "@ai-fantasy/engine";
import { instantOf, must, residentOf } from "./village-encounter-fixtures.ts";
import { goalReviews } from "./village-goals.ts";
import { inferentialContext } from "./village-inference.ts";
import type { Journal } from "./village-inference-records.ts";
import { loadFoundation, loadOpening } from "./village-ledgers.ts";

export const NOW = SECONDS_PER_DAY;
export const LATER = NOW + 60;
const project = { at: NOW, deadline: NOW + 8 * 3600, delayPerHour: 0, topic: 7 };
const agendaInput: VillageGoalRequest = {
  formatVersion: 1,
  resident: 0,
  projects: [
    { ...project, id: 1, cause: 17, importance: 0, motive: "STUDY" },
    { ...project, id: 2, cause: 18, importance: 3, motive: "VOCATION" },
  ],
  offers: [NOW, LATER].flatMap((at) => [
    { id: 10, goals: [2], at, money: 0, seconds: 120 },
    { id: 20, goals: [1], at, money: 2, seconds: 120 },
  ]),
  reservations: [],
  changes: [],
};

const available = {
  id: 10,
  owner: 0,
  goal: 2,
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
const classOffer = {
  ...available,
  id: 20,
  goal: 1,
  cause: 12,
  grants: 7,
  price: 2,
  payee: 1,
  gain: -2,
};
const sale = {
  ...available,
  id: 30,
  goal: 1,
  cause: 13,
  requires: 7,
  seconds: 600,
  gain: 10,
  gate: { proposition: 7, version: 1, path: [], loss: 0 },
};
export const proposal: VillagePlanRequest = {
  formatVersion: 1,
  resident: 0,
  at: NOW,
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
  actions: [available, classOffer, sale],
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

export function perspective(journal: Journal, at = NOW) {
  const { formation, claims } = inferentialContext(journal, { resident: 0, at });
  const { archive } = journal;
  const personal = { formatVersion: 1, resident: 0, experiences: [] };
  const agenda = must(villageGoalsAt(goalReviews(1500, true), agendaInput, instantOf(at)));
  const values = must(villageValuesAt({ formation, archive }, personal, instantOf(at)));
  return { formation, claims, agenda, values, archive };
}

/** One tool, exclusively personal money and the same household counterparty throughout. */
export function funds() {
  const opening = loadOpening();
  const accounts = opening.accounts.map((row) =>
    row.account === 0
      ? { ...row, holder: { kind: "RESIDENT" as const, resident: residentOf(0) } }
      : row,
  );
  const balances = opening.balances.map((row) =>
    row.resource === 1 ? { ...row, amount: 1 } : row,
  );
  return must(createVillageLedger(loadFoundation(), { ...opening, accounts, balances }));
}

export const start = { formatVersion: 1, resident: 0, at: NOW, operation: 100 };
export const lesson = {
  ...start,
  kind: "ATTEMPT",
  step: 20,
  from: NOW,
  at: NOW + 120,
  freeUntil: NOW + 3600,
  operation: 110,
  access: "OPEN",
  qualified: true,
  price: 2,
  payee: 1,
  tool: 1,
};
export const order = {
  ...lesson,
  step: 30,
  from: NOW + 120,
  at: NOW + 720,
  operation: 120,
  price: 0,
  payee: null,
};
