/** One cut of a synthetic village, with private observations and comparable missions. */
import {
  SECONDS_PER_DAY,
  consolidateArchiveFact,
  emptyVillageArchive,
  parseVillageArchive,
  recordArchiveNews,
  projectVillageOutcomes,
  villageGoalsAt,
  villageValuesAt,
  type ArchiveField,
  type ArchiveSubject,
  type VillageArchive,
  type VillageGoalRequest,
  type VillageOutcomeRequest,
  type VillageRiskRequest,
  type VillageValueRequest,
} from "@ai-fantasy/engine";
import { instantOf, must, residentOf } from "./village-encounter-fixtures.ts";
import { goalReviews } from "./village-goals.ts";
import { inferentialContext } from "./village-inference.ts";
import { accessReports, reopen } from "./village-inference-records.ts";

export const START = SECONDS_PER_DAY;
const CHILD = { kind: "PERSON", id: 2 } as const;
const JEWEL = { kind: "OBJECT", id: 7 } as const;
const personal: VillageValueRequest = {
  formatVersion: 1,
  resident: 0,
  experiences: [
    { axis: "ATTACHMENT", target: CHILD, alias: 1, cause: 1, at: START - 800 },
    { axis: "UTILITY", target: JEWEL, alias: 2, cause: 2, at: START - 700 },
  ],
};
const mission = { source: "TASK", id: 20, step: 1 } as const;
export const FOOD = { ...mission, reason: "SUCCESS", target: CHILD, change: 40 } as const;
export const RING = { ...mission, reason: "REFUSED", target: JEWEL, change: -20 } as const;
export const POLICY: VillageRiskRequest = {
  formatVersion: 1,
  resident: 0,
  at: START,
  variant: { kind: "EXPECTED" },
  intelligence: 10000,
  selfConfidence: 5000,
  courage: 2500,
  pressure: 0,
  paralysis: 0,
  impulsivity: 0,
  waiting: null,
  stakes: [],
};
export const DRAW = { key: { low: 123, high: 456 }, cause: 17 };

function receive(
  archive: VillageArchive,
  second: number,
  subject: ArchiveSubject,
  attributes: number[],
) {
  const at = instantOf(second);
  const resident = residentOf(0);
  const labels = ["FLAG", "COUNT", "TERM", "VALUE"] as const;
  const fields = labels.map((attribute, index): ArchiveField => ({
    attribute,
    value: attributes[index] ?? 0,
    visibleAt: at,
    origin: "DIRECT_HISTORY",
    cause: null,
    readers: [{ kind: "RESIDENT", resident }],
    subject,
  }));
  const entry = must(
    consolidateArchiveFact(archive, {
      kind: "OBSERVATION",
      occurredAt: at,
      consolidatedAt: at,
      author: { kind: "AUTHORITY", authority: "ENGINE" },
      participants: [resident],
      causes: [],
      fields,
    }),
  );
  return must(
    recordArchiveNews(entry.archive, {
      source: { kind: "FACT", fact: entry.fact.id, perspective: "DIRECT", perceivedAt: at },
      receipt: { resident, receivedAt: at },
      allegedVersion: { version: 1, origin: "DIRECT_HISTORY" },
    }),
  ).archive;
}

function receipts(later: boolean) {
  const subject = { kind: "SELF" } as const;
  const child = receive(
    emptyVillageArchive(),
    START - 800,
    { kind: "RESIDENT", resident: residentOf(2) },
    [1, 1, 2, 10000],
  );
  let archive = receive(child, START - 700, subject, [1, 2, 7, 5000]);
  for (const [index, version] of [1, 1, 2, 2, 2, 2].entries()) {
    const topic = index < 3 ? 7 : 8;
    archive = receive(archive, START - 600 + index, subject, [704, 10 + index, topic, version]);
  }
  if (later) return receive(archive, START + 1, subject, [704, 16, 7, 1]);
  return archive;
}

function offers(number: number): VillageGoalRequest {
  const project = { at: START, deadline: START + 8 * 3600, delayPerHour: 0, topic: 7 };
  return {
    formatVersion: 1,
    resident: 0,
    projects: [
      { ...project, id: 1, cause: 17, importance: 0, motive: "STUDY" },
      { ...project, id: 2, cause: 18, importance: 3, motive: "VOCATION" },
    ],
    offers: Array.from({ length: number }, (_, index) => ({
      id: 10 * (index + 1),
      goals: index === 0 ? [2] : [1],
      at: START,
      money: 3,
      seconds: 120,
    })),
    reservations: [],
    changes: [],
  };
}

const profile: VillageOutcomeRequest = {
  formatVersion: 1,
  resident: 0,
  at: START,
  importance: 10000,
  stress: 0,
  intelligence: 10000,
  perceptiveness: 8000,
  selfConfidence: 5000,
  limit: 64,
  detail: false,
  plans: [
    {
      source: "TASK",
      id: 20,
      steps: [
        {
          id: 1,
          seconds: 120,
          gain: 10,
          gate: { proposition: 7, version: 1, path: [], loss: -10 },
        },
      ],
    },
  ],
};

function roundTrip(input: unknown) {
  return JSON.parse(JSON.stringify(input)) as unknown;
}
function setup(count: number, replay: boolean, urgent = false) {
  const journal = accessReports(START, 7, 2);
  const agenda = offers(count);
  const views = inferentialContext(replay ? reopen(journal) : journal, profile);
  const goals = must(
    villageGoalsAt(
      goalReviews(urgent ? 10000 : 1500, true),
      replay ? roundTrip(agenda) : agenda,
      instantOf(START),
    ),
  );
  return { ...views, agenda: goals };
}

/** Recompute all judgments from the original requests after a JSON boundary. */
export function missionContext(replay = false, later = false, urgent = false) {
  const context = setup(2, replay, urgent);
  const input = receipts(later);
  const archive = replay ? must(parseVillageArchive(roundTrip(input))) : input;
  const values = must(
    villageValuesAt(
      { ...context, archive },
      replay ? roundTrip(personal) : personal,
      instantOf(START),
    ),
  );
  const request = { ...profile, stress: urgent ? 10000 : 0 };
  const outlook = must(projectVillageOutcomes(context, replay ? roundTrip(request) : request));
  return { outlook, values, archive };
}

/** A fresh MEN-03 projection for each set of integer utilities, with WAIT fixed at zero. */
export function grid(number: number, replay = false, urgent = false) {
  const context = setup(number, replay, urgent);
  const archive = emptyVillageArchive();
  const values = must(
    villageValuesAt({ ...context, archive }, { ...personal, experiences: [] }, instantOf(START)),
  );
  return (scores: number[]) => {
    const plans = scores.map((score, index) => ({
      source: "TASK",
      id: 10 * (index + 1),
      steps: [{ id: 1, seconds: 120, gain: index === 0 ? score - 3 : score, gate: null }],
    }));
    const request = { ...profile, plans };
    const outlook = must(projectVillageOutcomes(context, replay ? roundTrip(request) : request));
    return { outlook, values, archive };
  };
}
