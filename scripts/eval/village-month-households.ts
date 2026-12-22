/** Financial and time evidence for the first two-household month (LAR-07, E1). */
import {
  allocateVillageDay,
  balanceOf,
  createVillageLedger,
  emptyVillageVisits,
  parseVillageLedgerFoundation,
  runLedgerOrders,
  SECONDS_PER_DAY,
  type Instant,
  type LedgerOrder,
  type OperationId,
  type ResourceId,
  type RoutineDayOutcome,
  type RoutineDayRequest,
  type RoutineDecision,
  type RoutinePending,
  type VillageFoundation,
  type VillageLedger,
  type VillageVisits,
} from "@ai-fantasy/engine";

import { accountOf, factOf, instantOf, must, operationOf } from "./village-encounter-fixtures.ts";

const currency = 0 as ResourceId;
const tenant = accountOf(0);
const lender = accountOf(1);
const rent = 7;
const wage = 9;
const shiftDay = 14;
const meetingDay = 15;

interface Options {
  readonly late: boolean;
  readonly reverse: boolean;
  readonly consent: boolean;
}

type PersonalPlan = Pick<RoutineDayOutcome, "resident" | "time" | "journal">;
type DayRecord = PersonalPlan &
  Pick<RoutineDayOutcome, "day" | "money"> & {
    readonly household: PersonalPlan;
    readonly companion: PersonalPlan | null;
  };

/** Reopenable after the last second of day 15, including any unreceived wage. */
export interface HouseholdMonth {
  readonly foundation: VillageFoundation;
  readonly ledger: VillageLedger;
  readonly visits: VillageVisits;
  readonly journal: readonly RoutineDecision[];
  readonly pending: readonly RoutinePending[];
  readonly arrears: readonly {
    readonly at: Instant;
    readonly amount: number;
    readonly operationId: OperationId;
  }[];
  readonly days: readonly DayRecord[];
  readonly cutoff: Instant;
}

function openingTransfer(ledger: VillageLedger, at: number, order: LedgerOrder): VillageLedger {
  const batch = must(runLedgerOrders(ledger, { instant: instantOf(at), orders: [order] }));
  if (batch.issued[0]?.status !== "APPLIED") throw new Error("Opening transfer failed");
  return batch.ledger;
}

function initialLedger(foundation: VillageFoundation): VillageLedger {
  const opening = must(
    parseVillageLedgerFoundation({
      formatVersion: 1,
      accounts: [
        { account: tenant, holder: { kind: "HOUSEHOLD", household: 0 } },
        { account: lender, holder: { kind: "HOUSEHOLD", household: 1 } },
      ],
      resources: [{ resource: currency, kind: "CURRENCY" }],
      balances: [{ account: lender, resource: currency, amount: rent + wage }],
    }),
  );
  const ledger = must(createVillageLedger(foundation, opening));
  const loan = openingTransfer(ledger, 0, {
    kind: "LOAN",
    creditor: lender,
    debtor: tenant,
    resource: currency,
    amount: rent,
    operationId: operationOf(1000),
    fact: factOf(1000),
    dueDate: { year: 1, month: 1, day: 15 },
  });
  return openingTransfer(loan, 1, {
    kind: "TRANSFER",
    from: tenant,
    to: lender,
    resource: currency,
    amount: rent,
    operationId: operationOf(1001),
  });
}

function debt(ledger: VillageLedger) {
  const obligation = ledger.obligations.find((row) => row.deadline.id === factOf(1000));
  if (!obligation) throw new Error("Missing rental loan");
  return obligation;
}

/** LAR-04 captures the start of the due date. E1 permits payment through its final second. */
export function openHouseholds(foundation: VillageFoundation): HouseholdMonth {
  const ledger = initialLedger(foundation);
  const cutoff = instantOf(debt(ledger).deadline.due + SECONDS_PER_DAY - 1);
  return {
    foundation,
    ledger,
    cutoff,
    visits: emptyVillageVisits(),
    journal: [],
    pending: [],
    arrears: [],
    days: [],
  };
}

type Offer = RoutineDayRequest["offers"][number];

function workOffer(eventId: number, resident: number, from: number, at: number): Offer {
  return {
    eventId,
    activity: "WORK",
    place: 3,
    from,
    until: from + 14_400,
    preference: 8,
    payment: {
      counterparty: resident === 5 ? 0 : 1,
      operationId: resident === 5 ? 1005 : 1002,
      at,
      amount: wage,
    },
  };
}

function opportunities(day: number, resident: number, cutoff: Instant, options: Options): Offer[] {
  const from = day * SECONDS_PER_DAY + 37_800;
  const until = from + 3600;
  const base = 4000 + day * 20 + resident * 3;
  const rest: Offer = {
    eventId: base,
    activity: "REST",
    place: resident === 5 ? 1 : 0,
    from,
    until,
    preference: 12,
  };
  const offers: Offer[] = [rest];
  if (day === shiftDay) {
    const at = cutoff + Number(resident === 0 && options.late);
    offers.push(workOffer(base + 1, resident, from, at));
  }
  if (day === meetingDay && resident !== 5) {
    offers.push({
      eventId: 2023 + resident,
      activity: "LEISURE",
      place: 4,
      from,
      until,
      preference: 18,
      ...(resident === 0
        ? { companion: { resident: 1, accepted: options.consent, meeting: 2025 } }
        : {}),
    });
  }
  return options.reverse ? offers.reverse() : offers;
}

function calendar(
  state: HouseholdMonth,
  day: number,
  resident: number,
  options: Options,
): RoutineDayRequest {
  return {
    formatVersion: 1,
    day,
    resident,
    account: resident === 5 ? lender : tenant,
    currency,
    fatigue: 2,
    hunger: 0,
    leisureCooldown: SECONDS_PER_DAY,
    offers: opportunities(day, resident, state.cutoff, options),
  };
}

function plan({ resident, time, journal }: RoutineDayOutcome): PersonalPlan {
  return { resident, time, journal };
}

/**
 * The friend's unpaid stay is proposed independently before checking the invitation.
 * Only the tenant carries wages over midnight. The other home has its own decisions.
 */
export function runHouseholdDay(
  state: HouseholdMonth,
  day: number,
  options: Options,
): HouseholdMonth {
  if (day !== state.days.length || day >= 30) throw new Error("Invalid household day");
  const { foundation, ledger, visits } = state;
  // Assess the other home before the tenant posts the end-of-day payroll.
  const other = must(
    allocateVillageDay({ foundation, ledger, visits }, calendar(state, day, 5, options)),
  );
  const shared = { foundation, ledger: other.ledger, visits: other.visits };
  const friend =
    day === meetingDay ? must(allocateVillageDay(shared, calendar(state, day, 1, options))) : null;
  const first = must(
    allocateVillageDay(
      { ...state, ...shared, visits: friend?.visits ?? other.visits },
      calendar(state, day, 0, options),
    ),
  );
  const record: DayRecord = {
    day,
    ...plan(first),
    money: first.money,
    household: plan(other),
    companion: friend ? plan(friend) : null,
  };
  return {
    ...state,
    ledger: first.ledger,
    visits: first.visits,
    pending: first.pending,
    journal: [...state.journal, ...first.journal],
    days: [...state.days, record],
  };
}

function collect(state: HouseholdMonth, at: Instant, operationId: OperationId): HouseholdMonth {
  const { id: obligation, outstanding: amount } = debt(state.ledger);
  const orders: LedgerOrder[] = [{ kind: "PAYMENT", obligation, amount, operationId }];
  const batch = must(runLedgerOrders(state.ledger, { instant: at, orders }));
  const receipt = batch.issued[0];
  if (receipt?.status === "APPLIED") return { ...state, ledger: batch.ledger };
  if (receipt?.status !== "REFUSED" || receipt.conflict?.code !== "INSUFFICIENT_BALANCE") {
    throw new Error("Unexpected collection result");
  }
  const arrears = [...state.arrears, { at, amount, operationId }];
  return { ...state, ledger: batch.ledger, arrears };
}

/** The contractual phase runs after all wages received by the inclusive cutoff. */
export function assessHouseholdDebt(state: HouseholdMonth): HouseholdMonth {
  const operationId = operationOf(1003);
  if (state.ledger.receipts.some((row) => row.operationId === operationId)) return state;
  if (state.days.length !== shiftDay + 1) throw new Error("Missing day of assessment");
  return collect(state, state.cutoff, operationId);
}

/** The midnight payment cannot erase a refusal already recorded at the cutoff. */
export function settleLateDebt(state: HouseholdMonth): HouseholdMonth {
  if (debt(state.ledger).outstanding === 0) return state;
  if (state.days.length !== meetingDay + 1 || state.arrears.length !== 1)
    throw new Error("Missing assessment");
  return collect(state, instantOf(state.cutoff + 1), operationOf(1004));
}

/** Cash by household, with absent zero-balance rows resolved by LAR-04. */
export function householdBalances(state: HouseholdMonth): readonly number[] {
  return [tenant, lender].map((account) => balanceOf(state.ledger, account, currency));
}
