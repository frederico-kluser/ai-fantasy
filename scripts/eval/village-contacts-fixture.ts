/** Fixed inputs for the scan/index comparison. No timing parameters enter the engine. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { z } from "zod";
import {
  cancelEvent,
  consolidateArchiveFact,
  emptyAgenda,
  emptyVillageArchive,
  generateVillagePopulation,
  indexVillageEpisodes,
  parseVillageVisits,
  populationPreset,
  recordArchiveNews,
  rescheduleEvent,
  scheduleEvent,
  type VillagePopulation,
  type ScheduleAgenda,
  type ContactPlan,
  type VillageContactContext,
} from "@ai-fantasy/engine";
import { instantOf, factOf, must, residentOf } from "./village-encounter-fixtures.ts";

const scenario = z.strictObject({
  name: z.enum(["QUIET", "FAIR", "DENSE", "CANCELLED", "RETURN"]),
  present: z.int().min(0).max(100),
  at: z.int().positive(),
});
const schema = z.strictObject({
  formatVersion: z.literal(1),
  key: z.strictObject({ low: z.int(), high: z.int() }),
  population: z.literal(100),
  warmups: z.literal(1),
  pairs: z.literal(10),
  cases: z.array(scenario).length(5),
});
type Scene = z.output<typeof scenario>;

/** Plan is frozen before the first measurement. */
export function contactPlan() {
  const file = new URL("../../eval/village/contacts/plan.json", import.meta.url);
  return schema.parse(JSON.parse(readFileSync(file, "utf8")));
}

function payment() {
  const at = instantOf(97);
  const readers = [0, 1].map((id) => ({ kind: "RESIDENT" as const, resident: residentOf(id) }));
  const event = must(
    consolidateArchiveFact(emptyVillageArchive(), {
      kind: "PAYMENT",
      occurredAt: at,
      consolidatedAt: at,
      author: { kind: "AUTHORITY", authority: "ENGINE" },
      participants: [residentOf(0)],
      causes: [],
      fields: [
        {
          attribute: "AMOUNT",
          value: 2,
          subject: { kind: "SELF" },
          origin: "DIRECT_HISTORY",
          cause: null,
          readers,
          visibleAt: at,
        },
      ],
    }),
  );
  return { at, event };
}

function report() {
  const { at, event } = payment();
  const allegedVersion = { version: 1, origin: "DIRECT_HISTORY" } as const;
  const first = must(
    recordArchiveNews(event.archive, {
      source: { kind: "FACT", fact: event.fact.id, perspective: "DIRECT", perceivedAt: at },
      receipt: { resident: residentOf(0), receivedAt: at },
      allegedVersion,
    }),
  );
  const second = must(
    recordArchiveNews(first.archive, {
      source: { kind: "NEWS", news: first.news.id },
      receipt: { resident: residentOf(1), receivedAt: instantOf(100) },
      allegedVersion,
    }),
  );
  const impressions = {
    formatVersion: 1,
    impressions: [{ resident: 1, news: second.news.id, reportedBy: 0, importance: 10000 }],
  };
  return { archive: second.archive, impressions };
}

function schedule(agenda: ScheduleAgenda, id: number, at: number) {
  return must(
    scheduleEvent(agenda, { eventId: factOf(id), instant: instantOf(at), phase: "ASSESS_OVERDUE" }),
  ).agenda;
}

function assignments(scene: Scene) {
  const { name, at } = scene;
  let agenda = emptyAgenda();
  const tasks: ContactPlan["tasks"] = [];
  if (name === "QUIET") return { agenda, tasks };
  for (let i = 0; i < 40; i++) {
    const eventId = 600 + i;
    agenda = schedule(agenda, eventId, at + i);
    tasks.push({ resident: i, contact: 99 - i, eventId, revision: 1, since: 0 });
    if (name === "CANCELLED" && i % 2 === 0) {
      agenda = must(cancelEvent(agenda, { eventId: factOf(eventId), expectedRevision: 1 })).agenda;
    }
  }
  agenda = schedule(agenda, 701, at + 40);
  agenda = must(
    rescheduleEvent(agenda, {
      eventId: factOf(701),
      expectedRevision: 1,
      instant: instantOf(at),
      phase: "ASSESS_OVERDUE",
    }),
  ).agenda;
  tasks.push({ resident: 0, contact: 97, eventId: 701, revision: 2, since: 0 });
  return { agenda, tasks };
}

function visit(world: VillagePopulation, scene: Scene) {
  const { people, square, foundation } = world;
  const bond = foundation.kinship[0];
  assert.ok(bond);
  const group =
    scene.name === "RETURN"
      ? [bond.parent, bond.child, 99]
      : people.slice(0, scene.present).map((p) => p.resident);
  assert.equal(new Set(group).size, scene.present);
  const at = { place: square, from: scene.at, until: scene.at + 60 };
  const stays = group
    .toSorted((a, b) => a - b)
    .map((resident, i) => ({
      ...at,
      resident,
      eventId: 300 + i,
      activity: "VISIT",
    }));
  const meetings = scene.name === "DENSE" ? [{ ...at, eventId: 450, attention: [0, 1] }] : [];
  return must(parseVillageVisits({ ...world.visits, stays, meetings }, foundation));
}

export interface ContactCase {
  readonly scene: Scene;
  readonly report: ReturnType<typeof report>;
  readonly context: VillageContactContext;
  readonly plan: ContactPlan;
  readonly key: VillagePopulation["request"]["key"];
}

/** Use the real schedule, an identified PSI-01 report, declared knowledge and a VIL-01 opening. */
export function contactCases() {
  const { key, population, cases } = contactPlan();
  const world = must(generateVillagePopulation(populationPreset(population, key)));
  const { foundation } = world;
  const news = report();
  const episodes = must(indexVillageEpisodes(news.archive, news.impressions));
  const kin = foundation.kinship.map(({ child, parent }) => ({
    resident: parent,
    contact: child,
    since: 2,
  }));
  return cases.map((scene): ContactCase => {
    const { tasks, agenda } = assignments(scene);
    const visits = visit(world, scene);
    return {
      scene,
      report: news,
      context: { foundation, episodes, visits, agenda },
      key,
      plan: { formatVersion: 1, at: scene.at, kin, tasks },
    };
  });
}
