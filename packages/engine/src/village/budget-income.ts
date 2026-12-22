/** Reconcile prior cash movements. Receipts are evidence, never a second source of funds. */
import { err, ok } from "../domain/result.ts";
import type { BudgetIncome, BudgetResult, Plan, VillageBudgetContext } from "./budget-schema.ts";
import type { LedgerEntry, VillageLedger } from "./ledger-types.ts";
import type { MarketTrade, VillageMarket } from "./market-profile.ts";
import type { WageRecord } from "./payroll-types.ts";
import type { AccountId, OperationId } from "./transaction-types.ts";

interface Movement {
  readonly from: AccountId;
  readonly to: AccountId;
  readonly resource: number;
  readonly amount: number;
  readonly instant: number;
}

interface Evidence {
  readonly entries: Map<OperationId, LedgerEntry>;
  readonly used: Set<OperationId>;
}

function index(ledger: VillageLedger): Evidence {
  const entries = new Map<OperationId, LedgerEntry>();
  for (const row of ledger.entries) {
    if (row.kind === "TRANSFER" && row.operationId !== null) entries.set(row.operationId, row);
  }
  return { entries, used: new Set() };
}
function confirms(proof: Evidence, id: OperationId, expected: Movement): boolean {
  const entry = proof.entries.get(id);
  if (!entry || proof.used.has(id)) return false;
  if (entry.from.kind !== "ACCOUNT" || entry.to.kind !== "ACCOUNT") return false;
  if (entry.from.account !== expected.from || entry.to.account !== expected.to) return false;
  proof.used.add(id);
  return (
    entry.amount === expected.amount &&
    entry.resource === expected.resource &&
    entry.instant === expected.instant
  );
}
function paid(proof: Evidence, wage: WageRecord): boolean {
  const { minutes, paidMinutes, earned, arrears, operationId } = wage;
  if (minutes <= 0 || minutes > 1440 || paidMinutes > minutes || arrears < 0) return false;
  if (earned !== wage.paid + arrears || earned * paidMinutes !== wage.paid * minutes) return false;
  if (operationId === null) return wage.paid === 0;
  return confirms(proof, operationId, {
    from: wage.employer,
    to: wage.household,
    resource: wage.currency,
    amount: wage.paid,
    instant: wage.at,
  });
}
function inWindow(wage: WageRecord, plan: Plan) {
  return (
    wage.household === plan.account &&
    wage.currency === plan.currency &&
    wage.at >= plan.from &&
    wage.at <= plan.at
  );
}

function earnings(ctx: VillageBudgetContext, plan: Plan, proof: Evidence) {
  const works = new Set<number>();
  let earned = 0;
  let income = 0;
  for (const wage of ctx.wages ?? []) {
    if (!inWindow(wage, plan)) continue;
    if (works.has(wage.work) || !paid(proof, wage)) return null;
    works.add(wage.work);
    earned += wage.earned;
    income += wage.paid;
  }
  if (!Number.isSafeInteger(earned) || !Number.isSafeInteger(income)) return null;
  return { earned, income, arrears: earned - income };
}
function counterparties(proof: Evidence, market: VillageMarket, trade: MarketTrade) {
  const bid = market.orders.find((row) => row.id === trade.buyer);
  const ask = market.orders.find((row) => row.id === trade.seller);
  if (bid?.side !== "BUY" || ask?.side !== "SELL" || ask.lot !== trade.lot) return null;
  if (trade.price !== market.realized) return null;
  const buyer = bid.account;
  const seller = ask.account;
  const instant = market.at;
  const money = {
    from: buyer,
    to: seller,
    resource: market.currency,
    amount: trade.price,
    instant,
  };
  const goods = { from: seller, to: buyer, resource: market.grain, amount: market.lotKg, instant };
  if (
    !confirms(proof, trade.currencyOperation, money) ||
    !confirms(proof, trade.grainOperation, goods)
  )
    return null;
  return { buyer, seller };
}
function stocks(market: VillageMarket | undefined, plan: Plan, proof: Evidence) {
  const result = { stockPurchases: 0, stockSales: 0 };
  if (!market) return result;
  if (market.at < plan.from || market.at > plan.at || market.currency !== plan.currency)
    return null;
  for (const trade of market.trades) {
    const parties = counterparties(proof, market, trade);
    if (!parties) return null;
    if (parties.buyer === plan.account) result.stockPurchases += trade.price;
    if (parties.seller === plan.account) result.stockSales += trade.price;
  }
  return result;
}

function issuedTo(row: LedgerEntry, plan: Plan) {
  return row.kind === "LOAN" && row.to.kind === "ACCOUNT" && row.to.account === plan.account;
}

function paidBy(row: LedgerEntry, plan: Plan) {
  return row.kind === "PAYMENT" && row.from.kind === "ACCOUNT" && row.from.account === plan.account;
}

function financing(ledger: VillageLedger, plan: Plan) {
  let credit = 0;
  let priorPrincipal = 0;
  let priorCharges = 0;
  for (const row of ledger.entries) {
    if (row.instant < plan.from || row.resource !== plan.currency) continue;
    if (issuedTo(row, plan)) credit += row.amount;
    if (paidBy(row, plan)) {
      const charges = row.allocation?.charges ?? 0;
      priorCharges += charges;
      priorPrincipal += row.amount - charges;
    }
  }
  return priorCharges ? { credit, priorPrincipal, priorCharges } : { credit, priorPrincipal };
}

/** Cash-basis income and disbursed credit concern one household's stated period. */
export function reconcileIncome(ctx: VillageBudgetContext, plan: Plan): BudgetResult<BudgetIncome> {
  const proof = index(ctx.ledger);
  const wages = earnings(ctx, plan, proof);
  if (!wages) return err({ code: "INVALID_INCOME" });
  const sales = stocks(ctx.market, plan, proof);
  if (!sales) return err({ code: "INVALID_MARKET" });
  const loans = financing(ctx.ledger, plan);
  if (
    !Number.isSafeInteger(loans.credit) ||
    !Number.isSafeInteger(loans.priorPrincipal) ||
    !Number.isSafeInteger(loans.priorCharges ?? 0)
  )
    return err({ code: "AMOUNT_OVERFLOW" });
  return ok({ ...wages, ...sales, ...loans });
}
