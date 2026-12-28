/** Recompute one row of passive counters of the native engine on the prototype. */
import {
  advanceVillage,
  createTransactionState,
  createVillageAdvanceState,
  emptyAgenda,
  type Instant,
  type PassiveCounter,
  type PassiveCounterId,
  type VillageAdvanceResult,
  type VillageAdvanceState,
} from "@ai-fantasy/engine";
import { itemAt } from "./village-quotas-recipe.ts";

type Words = readonly number[];
const NONE = -1;
/** Operation, both instants and the pause. */
const HEADER = 4;
const REASON = { REACHED: 0, IDLE: 0, THRESHOLD: 1, PAUSED: 2 } as const;

/** A table is its number of rows and then the rows. */
function tableAt(words: Words, start: number, width: number) {
  const first = start + 1;
  const rows = Array.from({ length: itemAt(words, start) }, (_, index) =>
    words.slice(first + index * width, first + (index + 1) * width),
  );
  return { rows, end: first + rows.length * width };
}

/** `id level remainder rate scale min max`, with its thresholds `id level side`. */
function counterOf(row: Words, thresholds: readonly Words[]): PassiveCounter {
  const word = (index: number) => itemAt(row, index);
  return {
    id: word(0) as PassiveCounterId,
    level: word(1),
    remainder: word(2),
    rate: word(3),
    scale: word(4),
    min: word(5),
    max: word(6),
    thresholds: thresholds
      .filter(([id]) => id === word(0))
      .map((limit) => ({
        level: itemAt(limit, 1),
        direction: itemAt(limit, 2) === 0 ? "RISE" : "FALL",
      })),
  };
}

/** Only the counters matter here, so there is no event, account or resource. */
function stateOf(words: Words, counters: readonly PassiveCounter[]): VillageAdvanceState | null {
  const instant = itemAt(words, 1) as Instant;
  const drawKey = { low: 0, high: 0 };
  const transaction = createTransactionState({ instant, drawKey, balances: [], resources: [] });
  if (!transaction.ok) return null;
  const state = createVillageAdvanceState({
    instant,
    transaction: transaction.value,
    agenda: emptyAgenda(),
    counters,
    paused: itemAt(words, 3) === 1,
  });
  return state.ok ? state.value : null;
}

function publish({ state, outcome, history, nextWake }: VillageAdvanceResult): Words {
  const crossings = history.flatMap((record) => record.crossings);
  return [
    ...[outcome.instant, REASON[outcome.kind], nextWake?.instant ?? NONE],
    ...state.counters.flatMap((counter) => [counter.id, counter.level, counter.remainder]),
    crossings.length,
    ...crossings.flatMap(({ counterId, level, direction }) => [
      ...[counterId, level, direction === "RISE" ? 0 : 1],
    ]),
  ];
}

/** The values that the native engine must publish, or null when the prototype refuses the row. */
export function advanceAnswer(words: Words): Words | null {
  const counters = tableAt(words, HEADER, 7);
  const thresholds = tableAt(words, counters.end, 3);
  if (thresholds.end !== words.length) throw new Error(`invalid row: ${words.join(" ")}`);
  const known = new Set(counters.rows.map(([id]) => id));
  if (thresholds.rows.some(([id, , side = 0]) => !known.has(id) || side > 1)) return null;
  const state = stateOf(
    words,
    counters.rows.map((row) => counterOf(row, thresholds.rows)),
  );
  if (state === null) return null;
  const result = advanceVillage(state, itemAt(words, 2) as Instant, () => ({}));
  return result.ok ? publish(result.value) : null;
}
