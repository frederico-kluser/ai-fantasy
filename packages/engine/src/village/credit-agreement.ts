/** A signed change touches one outstanding installment and preserves the prior version. */
import { hashState } from "../session/hash.ts";
import { SECONDS_PER_DAY } from "./calendar.ts";
import type { Action, Amendment, Draft, Installment, VillageCreditError } from "./credit-schema.ts";
import { nominal, pay } from "./credit-ledger.ts";

type Issue = VillageCreditError["code"];
export type Decision = "APPLIED" | "REFUSED" | Issue;

export function authorized(draft: Draft, proposal: Amendment | null) {
  return draft.approvals.get(proposal?.id ?? null)?.size === 2;
}

export function assent(draft: Draft, event: Extract<Action, { kind: "ASSENT" }>): Decision {
  const { proposal: id, actor, seal } = event;
  const contract = draft.offer.seal;
  const proposal = id === null ? null : draft.proposals.get(id);
  if (proposal === undefined || (!proposal && draft.proof)) return "INVALID_ACTION";
  const prior = proposal ? draft.installments.find((row) => row.id === proposal.installment) : null;
  const expected = proposal ? hashState({ contract, proposal, prior }) : contract;
  if (seal !== expected) return "INVALID_TERMS";
  const approvals = draft.approvals.get(id) ?? new Set<Action["actor"]>();
  if (approvals.has(actor)) return "INVALID_ACTION";
  approvals.add(actor);
  draft.approvals.set(id, approvals);
  return "APPLIED";
}

function replace(
  draft: Draft,
  event: Action,
  prior: Installment,
  fields: Partial<Installment>,
): Decision {
  const terms = { ...prior, ...fields, revision: prior.revision + 1 };
  draft.installments[draft.installments.indexOf(prior)] = terms;
  draft.versions.push({ operation: event.id, previous: prior.revision, at: event.at, terms });
  return "APPLIED";
}

function validChange(item: Installment, proposal: Amendment, at: number) {
  if (!item.outstanding || item.revision !== proposal.revision) return false;
  const change = proposal.change;
  if (change.kind === "FORGIVE") return change.amount <= item.outstanding;
  return change.due > Math.max(item.due, at) && change.due % SECONDS_PER_DAY === 0;
}

function amend(draft: Draft, event: Extract<Action, { kind: "AMEND" }>): Decision {
  const proposal = draft.proposals.get(event.proposal);
  if (!proposal || !authorized(draft, proposal)) return "NO_AUTHORITY";
  const item = draft.installments.find((row) => row.id === proposal.installment);
  if (!item || !validChange(item, proposal, event.at)) return "STALE_TERMS";
  const change = proposal.change;
  if (change.kind === "EXTEND") return replace(draft, event, item, { due: change.due });
  if (!nominal(draft, event, "FORGIVENESS", change.amount, item)) return "LEDGER_FAILURE";
  return replace(draft, event, item, {
    forgiven: item.forgiven + change.amount,
    chargeBalance: Math.max(0, item.chargeBalance - change.amount),
    outstanding: item.outstanding - change.amount,
  });
}

function payment(
  draft: Draft,
  event: Extract<Action, { kind: "PAY" }>,
  item: Installment,
): Decision {
  if (event.actor !== draft.offer.terms.debtor.resident) return "NO_AUTHORITY";
  if (event.amount > item.outstanding) return "REFUSED";
  const result = pay(draft, event, item);
  if (result === "REFUSED") return result;
  if (result !== "APPLIED") return "LEDGER_FAILURE";
  return replace(draft, event, item, {
    paid: item.paid + event.amount,
    chargeBalance: Math.max(0, item.chargeBalance - event.amount),
    outstanding: item.outstanding - event.amount,
  });
}

function installment(draft: Draft, event: Extract<Action, { installment: number }>): Decision {
  const item = draft.installments.find((row) => row.id === event.installment);
  if (!item) return "INVALID_ACTION";
  if (event.kind === "PAY") return payment(draft, event, item);
  if (event.kind === "PROPOSE") {
    if (!validChange(item, event, event.at)) return "STALE_TERMS";
    draft.proposals.set(event.id, event);
    return "APPLIED";
  }
  return demand(draft, event, item);
}

function demand(
  draft: Draft,
  event: Extract<Action, { kind: "CHARGE" | "COLLECT" }>,
  item: Installment,
): Decision {
  if (event.actor !== draft.offer.terms.creditor.resident) return "NO_AUTHORITY";
  if (!item.outstanding) return "INVALID_ACTION";
  if (event.kind === "COLLECT") return event.at >= item.due ? "APPLIED" : "INVALID_ACTION";
  if (!item.charge || item.charged) return "INVALID_ACTION";
  if (!nominal(draft, event, "CHARGE", item.charge, item)) return "LEDGER_FAILURE";
  return replace(draft, event, item, {
    charged: item.charge,
    chargeBalance: item.charge,
    outstanding: item.outstanding + item.charge,
  });
}

/** An estimate updates just the creditor's private valuation. Collection never books a payment. */
export function service(
  draft: Draft,
  event: Exclude<Action, { kind: "ASSENT" | "FUND" }>,
  debt: number,
): Decision {
  if (!draft.proof) return "INVALID_ACTION";
  if (event.kind === "AMEND") return amend(draft, event);
  if (event.kind !== "ESTIMATE") return installment(draft, event);
  if (event.actor !== draft.offer.terms.creditor.resident) return "NO_AUTHORITY";
  if (event.amount > debt || debt === 0) return "INVALID_ACTION";
  draft.estimate = event.amount;
  return "APPLIED";
}
