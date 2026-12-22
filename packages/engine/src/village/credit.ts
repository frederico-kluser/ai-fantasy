/** Deterministic bilateral credit journal. Supply the original cut and complete set of events. */
import { err, ok } from "../domain/result.ts";
import { canonicalize } from "../session/canonical.ts";
import type { Instant } from "./calendar.ts";
import { assent, authorized, service, type Decision } from "./credit-agreement.ts";
import { fund, position, release } from "./credit-ledger.ts";
import { quote } from "./credit-offer.ts";
import {
  creditSchema,
  type Action,
  type Draft,
  type Outcome,
  type VillageCreditBook,
  type VillageCreditContext,
  type VillageCreditOffer,
} from "./credit-schema.ts";
import { checkVillageLedger } from "./ledger-check.ts";

export { quoteVillageCredit } from "./credit-offer.ts";
export type {
  VillageCreditBook,
  VillageCreditContext,
  VillageCreditError,
  VillageCreditOffer,
  VillageCreditProposal,
  VillageCreditRequest,
} from "./credit-schema.ts";

function ordered(ctx: VillageCreditContext, offer: VillageCreditOffer, events: Action[]) {
  const taken = new Set(ctx.ledger.receipts.map((row) => row.operationId));
  const guarantee = offer.terms.guarantee;
  if (guarantee) {
    const { reserve, release } = guarantee;
    if (taken.has(reserve) || taken.has(release) || reserve === release) return null;
    taken.add(reserve);
    taken.add(release);
  }
  const unique = new Map<number, Action>();
  for (const event of events) {
    const prior = unique.get(event.id);
    if (taken.has(event.id)) return null;
    if (prior && canonicalize(prior) !== canonicalize(event)) return null;
    unique.set(event.id, event);
  }
  return [...unique.values()].sort((a, b) => a.at - b.at || a.id - b.id);
}

function start(ctx: VillageCreditContext, offer: VillageCreditOffer): Draft {
  return {
    formatVersion: 1,
    offer,
    ledger: ctx.ledger,
    proof: null,
    guarantee: null,
    installments: [],
    versions: [],
    misses: [],
    estimate: null,
    journal: [],
    approvals: new Map(),
    proposals: new Map(),
  };
}

function recognize(draft: Draft, at: Instant) {
  for (const row of draft.installments) {
    if (row.outstanding === 0 || row.due >= at) continue;
    if (draft.misses.some((item) => item.installment === row.id && item.due === row.due)) continue;
    draft.misses.push({
      installment: row.id,
      revision: row.revision,
      due: row.due,
      amount: row.outstanding,
    });
  }
}

function decide(ctx: VillageCreditContext, draft: Draft, event: Action, debt: number): Decision {
  const { creditor, debtor } = draft.offer.terms;
  if (event.actor !== creditor.resident && event.actor !== debtor.resident) return "NO_AUTHORITY";
  if (event.kind === "ASSENT") return assent(draft, event);
  if (event.kind !== "FUND") return service(draft, event, debt);
  if (!authorized(draft, null) || event.actor !== creditor.resident) return "NO_AUTHORITY";
  if (draft.proof) return "INVALID_ACTION";
  if (!draft.offer.allowed) return "LIMIT_EXCEEDED";
  return fund(ctx, draft, event) ? "APPLIED" : "LEDGER_FAILURE";
}

function record(ctx: VillageCreditContext, draft: Draft, event: Action): Outcome<true> {
  recognize(draft, event.at);
  const before = position(draft);
  if (!before) return err({ code: "LEDGER_FAILURE" });
  const result = decide(ctx, draft, event, before.debt);
  if (result !== "APPLIED" && result !== "REFUSED")
    return err({ code: result, operation: event.id });
  const after = position(draft);
  if (!after) return err({ code: "LEDGER_FAILURE" });
  if (before.debt > 0 && !after.debt && !release(draft, event.at))
    return err({ code: "LEDGER_FAILURE" });
  if (draft.estimate !== null) draft.estimate = Math.min(draft.estimate, after.debt);
  draft.journal.push({ action: event, result, before, after });
  return ok(true);
}

function status(draft: Draft, at: Instant, debt: number): VillageCreditBook["status"] {
  if (!draft.proof) return authorized(draft, null) ? "AUTHORIZED" : "PROPOSED";
  if (!debt) return "SETTLED";
  return draft.installments.some((row) => row.outstanding > 0 && row.due < at) ? "OVERDUE" : "OPEN";
}

function finish(draft: Draft, at: Instant): Outcome<VillageCreditBook> {
  recognize(draft, at);
  const balance = position(draft);
  const ledger = { ...draft.ledger, instant: at };
  if (!balance || !checkVillageLedger(ledger).ok) return err({ code: "LEDGER_FAILURE" });
  const { offer, proof, guarantee, versions, installments, misses, estimate, journal } = draft;
  return ok({
    formatVersion: 1,
    ledger,
    offer,
    proof,
    guarantee,
    versions,
    installments,
    misses,
    estimate,
    journal,
    balance,
    status: status(draft, at, balance.debt),
  });
}

/** Resolve one loan from its verified opening. Failure publishes neither half of any exchange. */
export function runVillageCredit(
  ctx: VillageCreditContext,
  raw: unknown,
): Outcome<VillageCreditBook> {
  const parsed = creditSchema.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_CREDIT" });
  const { proposal, actions, until } = parsed.data;
  if (until < ctx.exchange.at) return err({ code: "INVALID_CREDIT" });
  const offer = quote(ctx, proposal);
  if (!offer.ok) return offer;
  const events = ordered(ctx, offer.value, actions);
  if (!events) return err({ code: "OPERATION_CONFLICT" });
  const draft = start(ctx, offer.value);
  for (const event of events) {
    if (event.at < ctx.exchange.at || event.at > until)
      return err({ code: "INVALID_ACTION", operation: event.id });
    const checked = record(ctx, draft, event);
    if (!checked.ok) return checked;
  }
  return finish(draft, until);
}
