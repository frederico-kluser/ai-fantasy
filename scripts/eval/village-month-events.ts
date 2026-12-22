/** No model, UI or wall clock participates in resolving a month (LAR-07). */
import {
  drawAddress,
  drawVillage,
  runLedgerOrders,
  type DrawKey,
  type DrawReceipt,
  type ResourceId,
  type VillageHousing,
} from "@ai-fantasy/engine";
import {
  accountOf,
  instantOf,
  loadFoundation,
  must,
  operationOf,
} from "./village-encounter-fixtures.ts";
import { DUE, MONTH_END, type MonthAction, type MonthBatch } from "./village-month-calendar.ts";
import { monthEncounter } from "./village-month-encounter.ts";
import {
  assessHouseholdDebt,
  householdBalances,
  openHouseholds,
  runHouseholdDay,
  settleLateDebt,
  type HouseholdMonth,
} from "./village-month-households.ts";
import { readLease, rentHome } from "./village-month-lease.ts";

/** Independent inputs fixed by the case runner. */
export interface Conditions {
  readonly choices: DrawKey;
  readonly late: boolean;
  readonly delivered: boolean;
  readonly reverse: boolean;
  readonly spontaneous: boolean;
}

function choose(key: DrawKey, instant: number, purpose: number, entity: number) {
  const address = drawAddress({
    domain: "DIRECT_CHOICE",
    instant,
    purpose,
    entity,
    cause: 1000,
    position: 0,
  });
  return must(drawVillage(key, address, { kind: "UNIFORM", bound: 100 })).receipt;
}

/** Probe the next unused choice without consuming or shifting someone else's address. */
export function nextChoice(key: DrawKey) {
  return choose(key, MONTH_END, 4, 0);
}

interface Social {
  readonly asked: boolean;
  readonly accepted: boolean;
  readonly consent: boolean | null;
  readonly receipts: readonly DrawReceipt[];
}

// Asking and offering are distinct commitments. Only an actual request elicits a response.
function arrange(state: MonthState, options: Conditions): MonthState {
  if (!options.spontaneous) return state;
  const at = DUE + 1 - 86_400;
  const ask = choose(options.choices, at, 1, 0);
  const asked = ask.outcome < 60;
  const offer = asked ? choose(options.choices, at, 2, 4) : null;
  const accepted = offer !== null && offer.outcome < 50;
  return {
    ...state,
    social: { asked, accepted, consent: null, receipts: offer ? [ask, offer] : [ask] },
  };
}

function answer(social: Social, options: Conditions): Social {
  if (!options.spontaneous) return { ...social, consent: true };
  const visit = choose(options.choices, DUE + 1, 3, 1);
  return { ...social, consent: visit.outcome < 75, receipts: [...social.receipts, visit] };
}

/** Committed simulation data, pending inputs and history of complete batches. */
export interface MonthState {
  readonly choices: DrawKey;
  readonly homes: HouseholdMonth;
  readonly lease: VillageHousing;
  readonly encounter: ReturnType<typeof monthEncounter> | null;
  readonly social: Social;
  readonly future: readonly MonthBatch[];
  readonly publishedAt: number | null;
  readonly help: number;
  readonly clock: number;
  readonly history: readonly MonthBatch[];
}

/** Open the two households after lending and rent payment. */
export function startingState(options: Conditions, future: readonly MonthBatch[] = []): MonthState {
  const foundation = loadFoundation();
  return {
    homes: openHouseholds(foundation),
    lease: rentHome(foundation),
    encounter: null,
    social: { asked: false, accepted: false, consent: null, receipts: [] },
    future,
    publishedAt: null,
    choices: options.choices,
    help: 0,
    clock: 1,
    history: [],
  };
}

function helpBeforeCollection(state: MonthState): MonthState {
  const { homes, social } = state;
  if (!social.accepted) return state;
  const amount = homes.ledger.obligations[0]?.outstanding ?? 0;
  const [own = 0, available = 0] = householdBalances(homes);
  const need = amount - own;
  if (need <= 0 || available < need) return state;
  const operationId = operationOf(1010);
  const order = {
    kind: "TRANSFER",
    from: accountOf(1),
    to: accountOf(0),
    amount: need,
    resource: 0 as ResourceId,
    operationId,
  } as const;
  const paid = must(runLedgerOrders(homes.ledger, { instant: instantOf(DUE), orders: [order] }));
  if (paid.issued[0]?.status !== "APPLIED") throw new Error("unavailable aid");
  return { ...state, help: need, homes: { ...homes, ledger: paid.ledger } };
}

function runDay(state: MonthState, day: number, options: Conditions) {
  if (day !== state.homes.days.length) throw new Error("out of order day");
  const social = day === 15 ? answer(state.social, options) : state.social;
  const homes = runHouseholdDay(state.homes, day, { ...options, consent: social.consent === true });
  const next = { ...state, homes, social };
  return day === 14 ? helpBeforeCollection(next) : next;
}

function complete(state: MonthState, options: Conditions, at: number): MonthState {
  const { homes } = state;
  if (!homes.visits.meetings.some((row) => row.eventId === 2025)) return state;
  const encounter = monthEncounter(homes.foundation, homes.visits, options.delivered);
  if (encounter.finalAt > at) throw new Error("premature scene publication");
  return { ...state, encounter, publishedAt: at };
}

function act(state: MonthState, action: MonthAction, options: Conditions, at: number): MonthState {
  switch (action) {
    case "ARRANGE":
      return arrange(state, options);
    case "ASSESS":
      return { ...state, homes: assessHouseholdDebt(state.homes) };
    case "RETRY":
      return { ...state, homes: settleLateDebt(state.homes) };
    case "ENCOUNTER":
      return complete(state, options, at);
    case "MEET":
    case "END":
      return state;
    default:
      return runDay(state, Number(action.slice(4)), options);
  }
}

/** Keep a draft private. An injected failure at the second operation exposes only the old state. */
export function commitInstant(
  before: MonthState,
  batch: MonthBatch,
  options: Conditions,
  fault = false,
) {
  if (before.future[0]?.at !== batch.at) throw new Error("inconsistent month queue");
  let draft = before;
  for (const { action } of batch.events) {
    if (fault && action === "ASSESS") return { committed: false, state: before };
    draft = act(draft, action, options, batch.at);
  }
  return {
    committed: true,
    state: {
      ...draft,
      clock: batch.at,
      future: before.future.slice(1),
      history: [...before.history, batch],
    },
  };
}

/** Read the effective balances, debt, defaults and outstanding salary count. */
export function money(state: MonthState) {
  const { homes } = state;
  const balances = householdBalances(homes);
  return {
    cash: balances[0] ?? 0,
    balances,
    debt: homes.ledger.obligations[0]?.outstanding ?? 0,
    arrears: homes.arrears,
    pending: homes.pending.length,
  };
}

/** Immutable end-of-batch data passed to a reader. No object from the ledger escapes. */
export function visible(state: MonthState) {
  const { cash, debt } = money(state);
  const lease = readLease(state.lease, state.clock);
  return { cash, debt, lease, at: state.clock };
}
