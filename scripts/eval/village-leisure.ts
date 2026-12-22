/** PSI-07. Compare feasible choices and replay confirmed hobby practice, without a model. */
import { isDeepStrictEqual } from "node:util";
import {
  chooseVillageLeisure,
  hashState,
  recordVillageLeisure,
  type VillageLeisure,
  type VillageLeisureContext,
  type VillageLeisureRequest,
} from "@ai-fantasy/engine";
import { must } from "./village-encounter-fixtures.ts";
import { hour, openLeisureScenario, practice, ticket } from "./village-leisure-opening.ts";

type Offer = VillageLeisureRequest["offers"][number];
const hobby: Offer = { eventId: 20, place: 4, pursuit: { kind: "HOBBY", topic: 5, variation: 1 } };
const paid = { ...hobby, payment: { amount: ticket, operationId: 11, counterparty: 1 } };
const walk: Offer = { eventId: 23, place: 4, pursuit: { kind: "WALK" } };
const invite: Offer = {
  eventId: 24,
  place: 4,
  pursuit: { kind: "VISIT", resident: 1, accepted: true, meeting: 25 },
};

function summary(decision: VillageLeisure) {
  const { chosen, day, refused } = decision;
  return {
    choice: chosen?.eventId ?? null,
    seconds: day.time.leisure,
    paid: day.money.expenses,
    score: chosen?.score ?? 0,
    closing: day.money.closing,
    refused,
    hash: hashState(decision),
  };
}

function contrast(ctx: VillageLeisureContext, offers: Offer[], budget = hour.budget) {
  const decision = must(chooseVillageLeisure(ctx, { ...hour, budget, offers }));
  const reversed = must(
    chooseVillageLeisure(ctx, { ...hour, budget, offers: offers.toReversed() }),
  );
  return {
    decision,
    observation: summary(decision),
    matches: isDeepStrictEqual(decision, reversed),
  };
}

function rehearsal(opening: VillageLeisureContext, reopen: boolean) {
  let ctx = opening;
  const sessions = [];
  const duration = hour.until - hour.from;
  for (const [index, practiceSeconds] of practice.entries()) {
    const from = hour.from + duration * index;
    const until = from + duration;
    const eventId = 40 + index;
    const decision = must(
      chooseVillageLeisure(ctx, { ...hour, from, until, offers: [{ ...hobby, eventId }] }),
    );
    const learning = must(
      recordVillageLeisure(decision, {
        formatVersion: 1,
        resident: hour.resident,
        eventId,
        at: until,
        practiceSeconds,
      }),
    );
    const { visits, ledger } = decision.day;
    const history: unknown = reopen
      ? JSON.parse(JSON.stringify(learning.history))
      : learning.history;
    ctx = { ...ctx, visits, ledger, history, historyHash: learning.historyHash };
    sessions.push({
      from,
      until,
      pleasure: decision.chosen?.pleasure ?? null,
      practiceSeconds,
      change: learning.change,
      hash: hashState(ctx),
    });
  }
  return sessions;
}

/** Paired access, income and invitation controls plus a restored history at every boundary. */
export function observeVillageLeisure() {
  const { ctx, empty, together } = openLeisureScenario();
  const noIncome = contrast({ ...ctx, ledger: empty }, [paid, walk]);
  const distant = contrast(ctx, [invite, walk]);
  const visit = contrast({ ...ctx, visits: together }, [invite, walk]);
  const cost = contrast(ctx, [paid]);
  const protectedCash = contrast(ctx, [paid], 0);
  const trials = [noIncome, distant, visit, cost, protectedCash];
  const controls = {
    noIncome: noIncome.observation,
    distant: distant.observation,
    together: visit.observation,
    ticket: cost.observation,
    protected: protectedCash.observation,
  };
  const sessions = rehearsal(ctx, false);
  const replay = rehearsal(ctx, true);
  const mismatch = sessions.find((row, i) => !isDeepStrictEqual(row, replay[i]));
  const different = trials.find((trial) => !trial.matches)?.decision ?? mismatch;
  return {
    initial: hashState(ctx),
    controls,
    sessions,
    pleasure: sessions.map((row) => row.pleasure),
    skill: sessions.at(-1)?.change.skillAfter,
    divergence: different ? { from: different.from, until: different.until } : null,
  };
}

if (import.meta.main) console.log(JSON.stringify(observeVillageLeisure(), null, 2));
