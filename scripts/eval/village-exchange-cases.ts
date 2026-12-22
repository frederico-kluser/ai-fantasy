/** An actual LAR-03 meeting is the sole source of actors, attention, hearing and tone. */
import { readFileSync } from "node:fs";
import {
  createScene,
  emptyVillageVisits,
  openEncounter,
  recordVillageExchange,
  runLedgerOrders,
  type ActLabel,
  type EncounterDecisionResult,
  type ResourceId,
  type VillageLedger,
} from "@ai-fantasy/engine";
import {
  accountOf,
  advanceRaw,
  characterOf,
  decideWith,
  factOf,
  instantOf,
  loadFoundation,
  meeting,
  must,
  operationOf,
  presets,
  stay,
  WHISPER,
} from "./village-encounter-fixtures.ts";

const file = new URL("../../eval/village/exchanges/request.json", import.meta.url);
export const supplement: unknown = JSON.parse(readFileSync(file, "utf8"));
export const at = 86400;
export const foundation = loadFoundation();
export const request: ActLabel = {
  ...WHISPER,
  act: "REQUEST",
  object: "MONEY",
  topic: { type: "PERSON", person: characterOf(1) },
};
export const commitment: ActLabel = { ...request, act: "OFFER", object: "PROMISE" };
export const report: ActLabel = { ...WHISPER, act: "TELL" };
export const key = { formatVersion: 1, meeting: 19, archiveFact: 0 };
export const loan = { kind: "LOAN", resource: 0, quantity: 100, days: 10 };

function scene(fragment: boolean) {
  const input = {
    seeds: { castSeed: 11, sceneSeed: 23 },
    cast: {
      characters: [
        { archetype: "protector", identity: { name: "A" } },
        { archetype: "bohemian", identity: { name: "B" } },
        { archetype: "merchant", identity: { name: "C" } },
      ],
      bonds: [
        { a: 0, b: 1, archetype: "old_friends" },
        { a: 1, b: 2, archetype: "acquaintances" },
      ],
    },
    place: "social_interior",
    weather: "clear",
    startMinute: 1200,
    player: 0,
    control: "MANUAL",
    positions: [3, 4, 5].map((x) => ({ x, y: 1 })),
  };
  const state = must(createScene(presets(), input)).state;
  const selector = { kind: "PURPOSE" as const, purpose: "HEAR_FRAGMENT", target: characterOf(2) };
  return { ...state, forced: [{ selector, outcome: Number(fragment) }] };
}

export function exchangeAt(fragment = true, label = request, start = at, meetingId = 19) {
  const attention = [0, 4, 5];
  let visits = emptyVillageVisits();
  const span = [start, start + 3600] as const;
  for (const resident of attention)
    visits = stay(foundation, visits, 10 + resident, resident, span);
  visits = meeting(foundation, visits, meetingId, attention, span);
  const state = must(
    openEncounter({
      foundation,
      visits,
      scene: scene(fragment),
      meetingId: factOf(meetingId),
      at: instantOf(start),
    }),
  );
  return decideWith(state, label);
}

export function ignoredCharge() {
  const first = exchangeAt(true, WHISPER);
  const event = { kind: "CHARGE", eventId: 77, instant: at + 7, resident: 0, amount: 100 };
  const next = advanceRaw(first.encounter, [event]).encounter;
  const decision = decideWith(next, {
    ...WHISPER,
    act: "STAY_SILENT",
    targets: [],
    volume: "NORMAL",
    topic: { type: "NONE" },
  });
  const intention = { motive: "DEFER", alternative: "TELL", charge: 77 };
  return must(recordVillageExchange({ decision }, { ...key, archiveFact: 2, intention }));
}

export function pause(decision: EncounterDecisionResult) {
  const event = { kind: "URGENCY", eventId: 78, instant: at + 7 };
  return advanceRaw(decision.encounter, [event]);
}

/** The only movement of funds in this case is a separate confirmed loan order. */
export function settle(ledger: VillageLedger) {
  const order = {
    kind: "LOAN" as const,
    operationId: operationOf(22),
    creditor: accountOf(1),
    debtor: accountOf(0),
    fact: factOf(0),
    resource: 0 as ResourceId,
    amount: 100,
    dueDate: { year: 1, month: 1, day: 12 },
  };
  return must(runLedgerOrders(ledger, { instant: instantOf(at + 20), orders: [order] })).ledger;
}
