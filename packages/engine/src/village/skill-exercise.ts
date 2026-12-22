/** Practice debits material once and occupies a real interval even on a physical failure. */
import type { Instant } from "./calendar.ts";
import { freeBalanceOf, runLedgerOrders } from "./ledger.ts";
import { duration, receipt, watch } from "./skill-contact.ts";
import { exercise, prerequisites, recall, status } from "./skill-history.ts";
import type { Note, Refusal, Session, Trial } from "./skill-schema.ts";
import type { AccountId, OperationId } from "./transaction-types.ts";

function readiness(session: Session, trial: Trial, note: Note): Refusal | null {
  const { at, kind } = trial;
  if (!prerequisites(session, at)) return "PREREQUISITE";
  if (kind === "USE" && status(session, at, note) !== "KNOWN") return "UNQUALIFIED";
  if (!note.parts.length) return "INCOMPLETE";
  if (kind !== "IMITATE" && note.parts.length !== session.method.steps.length) return "INCOMPLETE";
  return null;
}

function available({ world }: Session, account: AccountId, id: number, amount: number) {
  const { ledger } = world;
  const item = ledger.resources.find((row) => row.resource === id);
  return item?.kind === "GOODS" && freeBalanceOf(ledger, account, item.resource) >= amount;
}

function consume({ world, method }: Session, trial: Trial, account: AccountId) {
  const { ledger } = world;
  const stock = ledger.resources.find((row) => row.resource === method.material);
  if (!stock) return null;
  const order = {
    kind: "LOSS" as const,
    operationId: trial.id as OperationId,
    account,
    resource: stock.resource,
    amount: method.amount,
  };
  const batch = runLedgerOrders(ledger, { instant: trial.at as Instant, orders: [order] });
  if (!batch.ok || batch.value.issued[0]?.status !== "APPLIED") return null;
  return batch.value.ledger;
}

function authorize(session: Session, trial: Trial) {
  const { method, world } = session;
  const account = world.ledger.accounts.find((a) => a.account === trial.account);
  if (account?.holder.kind !== "RESIDENT" || account.holder.resident !== trial.actor)
    return "ACCOUNT";
  const { tool, material, amount } = method;
  if (tool !== null && !available(session, account.account, tool, 1)) return "TOOL";
  if (!available(session, account.account, material, amount)) return "MATERIAL";
  return consume(session, trial, account.account);
}

/** A demonstration can transmit only movements actually made, never a rejected intention. */
export function perform(session: Session, trial: Trial) {
  const note = recall(session, trial.at);
  const failure = readiness(session, trial, note);
  if (failure) return receipt(trial, failure);
  const ledger = authorize(session, trial);
  if (typeof ledger === "string") return receipt(trial, ledger);
  if (!ledger) return null;
  session.world.ledger = ledger;
  session.person.until = trial.at;
  const correct = exercise(session, note, trial);
  const audience = watch(session, trial, note);
  const units = trial.kind === "USE" && correct ? 1 : 0;
  return {
    ...receipt(trial),
    correct,
    audience,
    units,
    seconds: duration(session),
    material: session.method.amount,
  };
}
