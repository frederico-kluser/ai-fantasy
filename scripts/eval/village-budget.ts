/** Reopen each period ledger, permute the proposals and compare the whole adopted basket. */
import { isDeepStrictEqual } from "node:util";
import {
  hashState,
  ledgerReport,
  parseVillageLedger,
  runVillageBudget,
  type VillageBudget,
} from "@ai-fantasy/engine";
import { budgetCases, type Check } from "./village-budget-cases.ts";
import { must } from "./village-encounter-fixtures.ts";

function audit({ ctx, request }: Check) {
  const result = must(runVillageBudget(ctx, request));
  const ledger = must(parseVillageLedger(JSON.parse(JSON.stringify(ctx.ledger))));
  const offers = request.offers
    .toReversed()
    .map((item) => ({ ...item, portions: item.portions.toReversed() }));
  const authorizations = request.authorizations.toReversed();
  const reopened = must(
    runVillageBudget({ ...ctx, ledger }, { ...request, offers, authorizations }),
  );
  return {
    result,
    initial: hashState(ctx.ledger),
    final: hashState(result),
    matches: isDeepStrictEqual(result, reopened),
    closes: ledgerReport(result.ledger).closes,
  };
}

function recipients(result: VillageBudget) {
  return result.benefits.map((row) => row.resident);
}

export function observeVillageBudget() {
  const cases = budgetCases();
  const audits = {
    marginal: audit(cases.marginal),
    basket: audit(cases.basket),
    shared: audit(cases.shared),
    restricted: audit(cases.restricted),
    dependent: audit(cases.dependent),
    partial: audit(cases.partial),
    wage: audit(cases.wage),
    trade: audit(cases.trade),
  };
  const results = Object.entries(audits).map(([name, entry]) => ({
    name,
    initial: entry.initial,
    final: entry.final,
    matches: entry.matches,
    closes: entry.closes,
    from: entry.result.from,
    at: entry.result.at,
    cost: entry.result.cash.consumption,
    score: entry.result.score,
    recipients: recipients(entry.result),
  }));
  const first = results.find((entry) => !entry.matches || !entry.closes);
  return {
    marginal: audits.marginal.result.benefits.map((row) => row.points),
    basket: audits.basket.result.decisions.map((row) => row.eventId),
    shared: recipients(audits.shared.result),
    restricted: recipients(audits.restricted.result),
    dependent: recipients(audits.dependent.result),
    partial: audits.partial.result.cash,
    wage: audits.wage.result.cash,
    trade: audits.trade.result.cash,
    results,
    divergence: first ?? null,
  };
}

if (import.meta.main) console.log(JSON.stringify(observeVillageBudget(), null, 2));
