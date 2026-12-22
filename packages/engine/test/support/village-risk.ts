/** Paired trials using real MEN-03 projections, PSI-05 values and archived experiences. */
import type { VillageArchive } from "../../src/village/archive.ts";
import { projectVillageOutcomes } from "../../src/village/outcomes.ts";
import { villageValuesAt } from "../../src/village/values.ts";
import { instant, value } from "./village.ts";
import {
  factInput,
  factNewsSource,
  field,
  newsInput,
  newsSource,
  recordFactOk,
  recordNewsOk,
  residentReader,
} from "./village-archive.ts";
import { ACCESS, CLASS, INPUT, NOW, TRAINING, poll, scene } from "./village-outcomes.ts";
import { experience, history, ring } from "./village-values.ts";

const child = { kind: "PERSON", id: 2 };
const mission = { ...TRAINING, steps: [{ ...CLASS, gain: 10, gate: { ...ACCESS, loss: -10 } }] };
export const MISSION = { source: "TASK", id: 20 };
export const FEED = { ...MISSION, step: 1, reason: "SUCCESS", target: child, change: 40 };
export const JEWEL = { ...MISSION, step: 1, reason: "REFUSED", target: ring, change: -20 };
export const POLICY = {
  formatVersion: 1,
  resident: 0,
  at: NOW,
  variant: { kind: "EXPECTED" },
  intelligence: 10000,
  selfConfidence: 5000,
  courage: 2500,
  impulsivity: 0,
  paralysis: 0,
  pressure: 0,
  stakes: [],
  waiting: null,
};
export const TOLERANCE = { ...POLICY, variant: { kind: "TOLERANCE", rho: 10000 } };
export const AVERSION = { ...POLICY, variant: { kind: "ASYMMETRIC", lambda: 20000 } };
export const DRAW = { key: { low: 123, high: 456 }, cause: 17 };

interface Trial {
  cause: number;
  version: number;
  at: number;
  proposition?: number;
  recipient?: number;
  told?: boolean;
}

function record(archive: VillageArchive, trial: Trial) {
  const { at, cause, version } = trial;
  const recipient = trial.recipient ?? 0;
  const owner = trial.told ? 2 : recipient;
  const readers = trial.told
    ? [residentReader(owner), residentReader(recipient)]
    : [residentReader(recipient)];
  const common = { readers, visibleAt: at };
  const entry = recordFactOk(
    archive,
    factInput({
      occurredAt: at,
      fields: [
        field({ ...common, attribute: "FLAG", value: 704 }),
        field({ ...common, attribute: "COUNT", value: cause }),
        field({ ...common, attribute: "TERM", value: trial.proposition ?? 7 }),
        field({ ...common, attribute: "VALUE", value: version }),
      ],
    }),
  );
  const source = factNewsSource(entry.fact.id, "DIRECT", at);
  const direct = recordNewsOk(
    entry.archive,
    newsInput({ source, recipient: owner, receivedAt: at }),
  );
  if (!trial.told) return direct.archive;
  const relay = newsSource(direct.news.id);
  return recordNewsOk(direct.archive, newsInput({ source: relay, recipient, receivedAt: at }))
    .archive;
}

export const TRIALS = [
  { cause: 10, version: 1, at: NOW - 50 },
  { cause: 11, version: 1, at: NOW - 40 },
  { cause: 12, version: 2, at: NOW - 30 },
];
export const AFTER = [
  { cause: 10, version: 1, at: NOW - 20 },
  { cause: 13, version: 1, at: NOW - 10, recipient: 2 },
  { cause: 15, version: 1, at: NOW - 9, told: true },
  { cause: 14, version: 1, at: NOW + 1 },
];
export const WAITING = { proposition: 8, version: 1, loss: -10 };
export const DELAYS = TRIALS.map((row) => ({ ...row, proposition: 8, version: 2 }));

interface Settings {
  count?: number;
  urgent?: boolean;
  delay?: number;
  stress?: number;
  duplicate?: boolean;
  equal?: boolean;
  reports?: number;
  trials?: Trial[];
}

export function riskScene(settings: Settings = {}) {
  const { context } = scene(poll(settings.reports), settings);
  const { document, context: impressions } = history(
    [experience("ATTACHMENT", 10000, child), experience("UTILITY", 5000, ring)],
    0,
    NOW - 500,
  );
  const archive = (settings.trials ?? []).reduce(record, impressions.archive);
  const values = value(
    villageValuesAt({ formation: context.formation, archive }, document, instant(NOW)),
  );
  const plans = [mission];
  if (settings.duplicate)
    plans.push({ ...mission, id: 21, steps: mission.steps.map((step) => ({ ...step, id: 27 })) });
  const job = { source: "TASK", id: 10, steps: [{ ...CLASS, id: 3, gain: -1 }] };
  const outlook = value(
    projectVillageOutcomes(context, {
      ...INPUT,
      stress: settings.stress ?? 0,
      plans: settings.equal ? [job, ...plans] : plans,
    }),
  );
  return { outlook, values, archive };
}

/** A distinct benefit for every fallback task, separate from the one evaluated recipe. */
export function widePanel() {
  const context = riskScene({ count: 31 });
  const stakes = Array.from({ length: 30 }, (_, index) => ({
    ...FEED,
    id: 21 + index,
    step: 0,
    reason: "BASELINE",
    change: 40 + 4 * index,
  }));
  return { context, request: { ...POLICY, stakes } };
}

export function corruptMass() {
  const context = riskScene();
  const options = context.outlook.options.map((row) => ({
    ...row,
    outcomes: row.outcomes.map((event) => ({ ...event, probability: event.probability + 1 })),
  }));
  return { ...context, outlook: { ...context.outlook, options } };
}
