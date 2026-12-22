/** Reproduce allocated rights independently of the negotiation log when reopening a ledger. */
import { canonicalize } from "../session/canonical.ts";
import type { LedgerEntry, LedgerObligation, VillageLedger } from "./ledger-types.ts";

interface Remaining {
  balance: number;
  charge: number;
  fees: number;
  assessed: boolean;
}

function pledge(ledger: VillageLedger, debt: LedgerObligation, pledged: Set<number>) {
  const held = debt.credit?.guarantee;
  if (!held) return true;
  if (held.account !== debt.debtor || pledged.has(held.id)) return false;
  pledged.add(held.id);
  const live = ledger.reservations.find((row) => row.id === held.id);
  if (debt.outstanding === 0) return !live;
  return !!live && canonicalize(live) === canonicalize(held);
}

function charges(row: Remaining, entry: LedgerEntry, portion: number) {
  if (row.assessed || portion !== entry.amount || portion !== row.charge) return false;
  row.assessed = true;
  row.balance += entry.amount;
  row.fees = portion;
  return true;
}

function allocate(rows: Map<number, Remaining>, entry: LedgerEntry) {
  if (!entry.allocation) return false;
  const { installment, charges: portion } = entry.allocation;
  const row = rows.get(installment);
  if (!row || !row.balance) return false;
  if (entry.kind === "CHARGE") return charges(row, entry, portion);
  if (entry.amount > row.balance || portion !== Math.min(row.fees, entry.amount)) return false;
  row.balance -= entry.amount;
  row.fees -= portion;
  return true;
}

export function validCreditJournal(
  ledger: VillageLedger,
  debt: LedgerObligation,
  entries: LedgerEntry[],
  pledged: Set<number>,
) {
  const [loan, ...changes] = entries;
  if (loan?.allocation) return false;
  if (!debt.credit) return changes.every((row) => row.kind === "PAYMENT" && !row.allocation);
  if (!pledge(ledger, debt, pledged)) return false;
  let total = 0;
  const rows = new Map<number, Remaining>();
  for (const item of debt.credit.installments) {
    if (rows.has(item.id)) return false;
    rows.set(item.id, { balance: item.amount, charge: item.charge, fees: 0, assessed: false });
    total += item.amount;
  }
  return total === debt.principal && changes.every((entry) => allocate(rows, entry));
}
