/** A quote binds the common terms, never an applicant's unobserved assets or private outlook. */
import { err, ok } from "../domain/result.ts";
import { canonicalize } from "../session/canonical.ts";
import { hashState } from "../session/hash.ts";
import { SECONDS_PER_DAY, type Instant } from "./calendar.ts";
import { ceiling, knowledge, riskOf } from "./credit-evidence.ts";
import {
  proposalSchema,
  type Outcome,
  type Party,
  type Proposal,
  type VillageCreditContext,
  type VillageCreditOffer,
} from "./credit-schema.ts";
import { readVillageExchange } from "./exchanges.ts";
import { checkVillageFoundation } from "./foundation-check.ts";
import type { VillagePlaceId } from "./ids.ts";
import { checkVillageLedger } from "./ledger-check.ts";
import { freeBalanceOf } from "./ledger-query.ts";
import { sameLedgerHolder } from "./ledger-shared.ts";
import type { LedgerHolder, VillageLedger } from "./ledger-types.ts";
import { localAccess } from "./market-admission.ts";
import type { ResourceId } from "./transaction-types.ts";

function validCut(ctx: VillageCreditContext) {
  const { ledger, foundation, exchange } = ctx;
  if (!checkVillageFoundation(foundation).ok || !checkVillageLedger(ledger).ok) return false;
  if (ledger.instant > exchange.at || exchange.at < 0) return false;
  return canonicalize(foundation.calendar) === canonicalize(ledger.calendar);
}

function represents(ctx: VillageCreditContext, party: Party) {
  const { account, resident } = party;
  const holder = ctx.ledger.accounts.find((row) => row.account === account)?.holder;
  if (!holder || !localAccess(ctx.foundation, ctx.place as VillagePlaceId, resident)) return null;
  if (holder.kind === "RESIDENT") return holder.resident === resident ? holder : null;
  const member = ctx.foundation.residences.some(
    (row) => row.household === holder.household && row.resident === resident,
  );
  const delegated = ctx.mandates.some(
    (row) => row.account === account && row.resident === resident,
  );
  return member && delegated ? holder : null;
}

function spoken(ctx: VillageCreditContext, p: Proposal) {
  const { exchange } = ctx;
  const { act, terms } = exchange.content.value;
  if (terms?.kind !== "LOAN" || (act !== "REQUEST" && act !== "OFFER")) return null;
  const lender = p.creditor.resident;
  const borrower = p.debtor.resident;
  const partner = act === "REQUEST" ? lender : borrower;
  if (exchange.author !== (act === "REQUEST" ? borrower : lender)) return null;
  return heard(ctx, partner) ? terms : null;
}

function heard({ exchange }: VillageCreditContext, partner: number) {
  if (
    exchange.targets === "GROUP" ||
    exchange.targets.length !== 1 ||
    exchange.targets[0] !== partner
  )
    return null;
  const read = readVillageExchange(exchange, { resident: partner, at: exchange.at });
  return read.ok && read.value?.perspective === "DIRECT" && read.value.content;
}

function schedule(p: Proposal, at: Instant, days: number, principal: number) {
  const due = (at - (at % SECONDS_PER_DAY) + days * SECONDS_PER_DAY) as Instant;
  const rows = p.installments;
  rows.sort((a, b) => a.id - b.id);
  if (rows.at(-1)?.due !== due || rows.reduce((total, row) => total + row.amount, 0) !== principal)
    return null;
  let prior = at;
  let lastId = 0;
  for (const row of rows) {
    if (row.id === lastId || row.due <= prior || row.due % SECONDS_PER_DAY !== 0) return null;
    prior = row.due;
    lastId = row.id;
  }
  return due;
}

function contract(ctx: VillageCreditContext, p: Proposal) {
  const agreement = spoken(ctx, p);
  if (!agreement) return null;
  const { exchange, ledger } = ctx;
  const { at, archiveFact: fact, meeting } = exchange;
  const { quantity: principal, resource, days } = agreement;
  const currency = ledger.resources.find(
    (row) => row.resource === resource && row.kind === "CURRENCY",
  );
  const due = schedule(p, at, days, principal);
  if (!currency || !due || ledger.obligations.some((row) => row.deadline.id === fact)) return null;
  const { formatVersion, creditor, debtor, installments, guarantee } = p;
  if (
    guarantee &&
    !ledger.resources.some((row) => row.resource === guarantee.resource && row.kind === "GOODS")
  )
    return null;
  return {
    formatVersion,
    at,
    fact,
    meeting,
    currency: currency.resource,
    principal,
    due,
    creditor,
    debtor,
    installments,
    guarantee,
  };
}

function accounts(ledger: VillageLedger, holder: LedgerHolder) {
  return new Set(
    ledger.accounts.filter((row) => sameLedgerHolder(row.holder, holder)).map((row) => row.account),
  );
}

// A second account cannot silently reset an existing bilateral line of credit.
function exposureTo(
  ledger: VillageLedger,
  currency: ResourceId,
  lender: LedgerHolder,
  borrower: LedgerHolder,
) {
  const creditors = accounts(ledger, lender);
  const debtors = accounts(ledger, borrower);
  let total = 0;
  for (const debt of ledger.obligations) {
    if (debt.resource === currency && creditors.has(debt.creditor) && debtors.has(debt.debtor))
      total += debt.outstanding;
  }
  return total;
}

export function quote(ctx: VillageCreditContext, p: Proposal): Outcome<VillageCreditOffer> {
  if (!validCut(ctx)) return err({ code: "INVALID_CONTEXT" });
  const lender = represents(ctx, p.creditor);
  const borrower = represents(ctx, p.debtor);
  if (
    !lender ||
    !borrower ||
    sameLedgerHolder(lender, borrower) ||
    p.creditor.resident === p.debtor.resident
  )
    return err({ code: "NO_AUTHORITY" });
  const terms = contract(ctx, p);
  if (!terms) return err({ code: "UNPROVEN_OFFER" });
  const risk = riskOf(ctx, p);
  const evidence = knowledge(ctx, p);
  if (!risk || !evidence) return err({ code: "INVALID_CONTEXT" });
  const free = freeBalanceOf(ctx.ledger, p.creditor.account, terms.currency);
  const exposure = exposureTo(ctx.ledger, terms.currency, lender, borrower);
  if (!Number.isSafeInteger(exposure)) return err({ code: "INVALID_CONTEXT" });
  const available = ceiling(p, free, exposure, evidence, risk.downside + risk.penalty);
  return ok({
    terms,
    seal: hashState(terms),
    policy: p.policy,
    risk,
    evidence,
    exposure,
    free,
    available,
    allowed: terms.principal <= available,
  });
}

/** Quote a private ceiling without reserving collateral or advancing the public ledger. */
export function quoteVillageCredit(
  ctx: VillageCreditContext,
  raw: unknown,
): Outcome<VillageCreditOffer> {
  const parsed = proposalSchema.safeParse(raw);
  return parsed.success ? quote(ctx, parsed.data) : err({ code: "INVALID_CREDIT" });
}
