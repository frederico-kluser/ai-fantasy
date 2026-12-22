/** One household uses real material, leisure, body and private reflection projections. */
import type { VillageArchive } from "../../src/village/archive.ts";
import { chooseVillageLeisure } from "../../src/village/leisure.ts";
import { advanceLife } from "../../src/village/life.ts";
import { villageMaterialGoalsAt } from "../../src/village/material-goals.ts";
import { createVillageNeeds, startVillageActivity } from "../../src/village/needs.ts";
import {
  createVillageReflections,
  advanceVillageReflections,
} from "../../src/village/reflections.ts";
import { allocateVillageDay } from "../../src/village/routines.ts";
import { villageValuesAt } from "../../src/village/values.ts";
import { instant, value } from "./village.ts";
import {
  factInput,
  factNewsSource,
  field,
  newsInput,
  recordFactOk,
  recordNewsOk,
  residentId,
  residentReader,
} from "./village-archive.ts";
import { hour, invitation, walk, hobby } from "./village-leisure.ts";
import { BUY, RENT, DAY, material, idealHistory } from "./village-material-goals.ts";
import { OPEN, SHIFT, needsContext } from "./village-needs.ts";
import { PROFILE, TOPIC, CHOOSE, mind } from "./village-reflections.ts";
import { routineDay } from "./village-routines.ts";
import { experience } from "./village-values.ts";
import { moveRequest, planMoveOk, planStays, stayRequest } from "./village-visits.ts";

export const START = DAY;
export const HOUR = 3600;
export const STUDY = {
  id: 1,
  at: START,
  motive: "STUDY",
  cause: 17,
  importance: 5000,
  deadline: START + 8 * HOUR,
  delayPerHour: 300,
  topic: 7,
};
export const CARE = {
  ...STUDY,
  id: 2,
  cause: 18,
  motive: "PARTNER_CARE",
  partner: 2,
  importance: 4000,
  delayPerHour: 100,
};
export const VOCATION = { ...STUDY, motive: "VOCATION" };
export const LESSON = { at: START, id: 40, goals: [1], seconds: HOUR, money: 3 };
export const RESERVE = { at: START, source: "TASK", id: 40 };
export const BASE = {
  formatVersion: 1,
  resident: 0,
  projects: [STUDY],
  changes: [],
  offers: [LESSON],
  reservations: [],
};
export const PAUSE = { at: START, kind: "SUSPEND", id: 1, cause: 23, blockedBy: 2 };

interface Settings {
  urgent?: boolean;
  work?: boolean;
  leisure?: boolean;
  privateNotice?: number;
  reflect?: boolean;
  absent?: boolean;
  occupied?: boolean;
  transit?: boolean;
  noMaterial?: boolean;
}

function loss(archive: VillageArchive, recipient: number) {
  const at = START + 10;
  const claim = field({
    attribute: "DEATH_NOTICE",
    value: 1,
    subject: { kind: "RESIDENT", resident: residentId(2) },
    readers: [residentReader(recipient)],
    visibleAt: at,
  });
  const fact = recordFactOk(
    archive,
    factInput({ kind: "DEATH", occurredAt: at, participants: [2], fields: [claim] }),
  );
  return recordNewsOk(
    fact.archive,
    newsInput({
      source: factNewsSource(fact.fact.id, "DIRECT", at),
      recipient,
      receivedAt: START + HOUR,
    }),
  ).archive;
}

function calendar(settings: Settings) {
  const base = needsContext();
  const stays = planStays(base.foundation, [
    stayRequest(15, 1, 4, "LEISURE", [START, START + 4 * HOUR]),
    ...(settings.transit
      ? [
          stayRequest(16, 0, 0, "VISIT", [START - 600, START]),
          stayRequest(17, 0, 4, "VISIT", [START + HOUR, START + HOUR + 300]),
        ]
      : []),
    ...(settings.occupied ? [stayRequest(18, 0, 4, "VISIT", [START + 500, START + 700])] : []),
  ]);
  const visits = settings.transit
    ? planMoveOk(base.foundation, stays, moveRequest(19, 0, [0, 4], START, HOUR))
    : stays;
  return { ...base, visits };
}

function dayStart(settings: Settings) {
  const ctx = calendar(settings);
  const routine = value(allocateVillageDay(ctx, routineDay()));
  const purchase = { ...BUY, features: { ...BUY.features, value: 10000 } };
  const trust = experience("TRUST", 10000, { kind: "PERSON", id: 1 });
  const source = material(
    settings.noMaterial ? [RENT] : [RENT, purchase],
    [...idealHistory(601), trust],
    routine,
  );
  const household = value(villageMaterialGoalsAt(source.context, source.request, source.at));
  const values = value(villageValuesAt(source.context, source.request.values, source.at));
  const life = value(advanceLife(ctx.life, instant(START)));
  const levels = { ...OPEN.levels, thirst: settings.urgent ? 8000 : 1500 };
  const idle = value(createVillageNeeds({ ...ctx, life }, { ...OPEN, levels }));
  const activity = settings.work
    ? { ...SHIFT, until: START + HOUR }
    : { activity: "WAIT", until: START + 6 * HOUR };
  const body = value(startVillageActivity(idle, activity));
  const personal = mind(body);
  const topics = [{ ...TOPIC, pending: false, salience: 0 }];
  const changes = settings.reflect
    ? [
        { ...CHOOSE, at: START },
        { ...CHOOSE, at: START + 660 },
      ]
    : [];
  const reflections = value(createVillageReflections(personal, { ...PROFILE, topics, changes }));
  const archive =
    settings.privateNotice === undefined
      ? source.context.archive
      : loss(source.context.archive, settings.privateNotice);
  return { material: household, values, personal, reflections, archive };
}

export function agenda(cuts: number[] = [0], settings: Settings = {}) {
  const start = dayStart(settings);
  const frames = cuts.map((offset) => {
    const from = START + offset;
    const moved = value(advanceVillageReflections(start.reflections, start.personal, from));
    const { body } = moved;
    const options = [
      walk,
      { ...hobby, payment: { counterparty: 1, operationId: 11, amount: 17 } },
      { ...invitation, pursuit: { ...invitation.pursuit, accepted: settings.absent !== true } },
    ];
    const offers = settings.leisure ? options : [];
    const opportunity = { ...hour, from, until: from + HOUR, offers };
    const { foundation, ledger, visits } = body;
    const leisure = value(
      chooseVillageLeisure({ foundation, ledger, visits, values: start.values }, opportunity),
    );
    return { body, leisure, material: start.material, reflections: moved.state };
  });
  return { archive: start.archive, frames };
}

export function valueOfFirst(ctx: ReturnType<typeof agenda>) {
  const first = ctx.frames[0];
  if (!first) throw new Error("Missing initial review");
  return first;
}
