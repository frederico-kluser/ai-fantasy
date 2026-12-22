/** A report of a transfer is evidence of speech. A loan needs a matching, applied journal line. */
import { div } from "../domain/math.ts";
import { err, ok } from "../domain/result.ts";
import { canonicalize } from "../session/canonical.ts";
import { SECONDS_PER_DAY, type Instant } from "./calendar.ts";
import { proof, type ExchangeResult, type VillageExchange } from "./exchange-schema.ts";
import { checkVillageFoundation } from "./foundation-check.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { ResidentId } from "./ids.ts";
import { checkVillageLedger } from "./ledger-check.ts";
import type { LedgerEntry, LedgerObligation, ObligationId, VillageLedger } from "./ledger-types.ts";
import type { AccountId, OperationId, ResourceId } from "./transaction-types.ts";

export interface VillageLoanEvidence {
  readonly exchange: VillageExchange;
  readonly ledger: VillageLedger;
  readonly foundation: VillageFoundation;
}
export interface VillageDisbursement {
  readonly operationId: OperationId;
  readonly at: Instant;
  readonly due: Instant;
  readonly from: AccountId;
  readonly to: AccountId;
  readonly quantity: number;
  readonly resource: ResourceId;
  readonly obligation: ObligationId;
}

function matchesHolder(ctx: VillageLoanEvidence, account: AccountId, resident: ResidentId) {
  const holder = ctx.ledger.accounts.find((row) => row.account === account)?.holder;
  if (!holder) return false;
  if (holder.kind === "RESIDENT") return holder.resident === resident;
  return ctx.foundation.residences.some(
    (row) => row.resident === resident && row.household === holder.household,
  );
}

function directPartner({ targets, receipts }: VillageExchange) {
  if (targets === "GROUP" || targets.length !== 1) return null;
  const partner = targets[0];
  if (
    partner === undefined ||
    !receipts.some((row) => row.resident === partner && row.perspective === "DIRECT")
  )
    return null;
  return partner;
}

function matchesParties(ctx: VillageLoanEvidence, debt: LedgerObligation) {
  const { author, content } = ctx.exchange;
  const partner = directPartner(ctx.exchange);
  if (author === null || partner === null) return false;
  const { act } = content.value;
  if (act !== "OFFER" && act !== "REQUEST") return false;
  const lender = act === "OFFER" ? author : partner;
  const borrower = act === "OFFER" ? partner : author;
  return matchesHolder(ctx, debt.creditor, lender) && matchesHolder(ctx, debt.debtor, borrower);
}

function matchesTerms(exchange: VillageExchange, debt: LedgerObligation) {
  const terms = exchange.content.value.terms;
  if (terms?.kind !== "LOAN" || terms.resource !== debt.resource) return false;
  if (debt.deadline.id !== exchange.archiveFact || terms.quantity !== debt.principal) return false;
  const firstDay = div(debt.openedAt, SECONDS_PER_DAY);
  return (
    debt.openedAt >= exchange.at && debt.deadline.due === (firstDay + terms.days) * SECONDS_PER_DAY
  );
}

function matchingLine(line: LedgerEntry, debt: LedgerObligation) {
  if (line.from.kind !== "ACCOUNT" || line.to.kind !== "ACCOUNT") return false;
  if (line.from.account !== debt.creditor || line.to.account !== debt.debtor) return false;
  return (
    line.amount === debt.principal &&
    line.resource === debt.resource &&
    line.instant === debt.openedAt
  );
}

function disbursement(
  ctx: VillageLoanEvidence,
  operation: number,
  at: Instant,
): VillageDisbursement | null {
  const { ledger, exchange } = ctx;
  const line = ledger.entries.find((row) => row.operationId === operation && row.kind === "LOAN");
  if (!line || line.operationId === null || line.instant > at) return null;
  const debt = ledger.obligations.find((row) => row.id === line.obligation);
  if (!debt || !matchesTerms(exchange, debt) || !matchesParties(ctx, debt)) return null;
  if (!matchingLine(line, debt)) return null;
  return {
    operationId: line.operationId,
    at: line.instant,
    due: debt.deadline.due,
    from: debt.creditor,
    to: debt.debtor,
    quantity: line.amount,
    resource: line.resource,
    obligation: debt.id,
  };
}

/** Read-only proof at a cutoff. No acceptance, credit, charge or payment is created here. */
export function proveVillageLoan(
  ctx: VillageLoanEvidence,
  raw: unknown,
): ExchangeResult<VillageDisbursement> {
  const input = proof.safeParse(raw);
  if (
    !input.success ||
    !checkVillageFoundation(ctx.foundation).ok ||
    !checkVillageLedger(ctx.ledger).ok
  )
    return err({ code: "UNPROVEN_LOAN" });
  if (canonicalize(ctx.foundation.calendar) !== canonicalize(ctx.ledger.calendar))
    return err({ code: "UNPROVEN_LOAN" });
  const result = disbursement(ctx, input.data.operationId, input.data.at);
  return result ? ok(result) : err({ code: "UNPROVEN_LOAN" });
}
