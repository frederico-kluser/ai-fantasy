/** Cross-check two independent cutoffs against the same work and opening books. */
import { createVillageFamily, emptyVillageArchive, mortalityAt } from "@ai-fantasy/engine";

import { instant, unwrap } from "./village-housing-support.ts";
import { openDismissalPayroll, runDismissalPayroll } from "./village-payroll.ts";

function independentCut(at: number) {
  const { life, foundation, ledger, housing } = openDismissalPayroll();
  const key = { low: 11, high: 23 };
  const family = unwrap(createVillageFamily(life, { key, ancestry: [] }));
  const ctx = { life, family, foundation, ledger, housing, archive: emptyVillageArchive() };
  const plan = {
    formatVersion: 1,
    resident: 0,
    fact: 720,
    key,
    shocks: [{ fact: 710, at, cause: "ACCIDENT" }],
    activities: [{ eventId: 101, kind: "WORK", from: 30_600, until: 34_200 }],
    episodes: [],
    witnesses: [],
    messages: [],
    payments: [],
  };
  const cut = instant(86_400);
  const result = unwrap(mortalityAt(ctx, plan, cut));
  const order = { kind: "TRANSFER", operationId: 22, from: 2, to: 0, resource: 0, amount: 60 };
  const payments = [{ eventId: 101, at: cut, order }];
  const retry = mortalityAt(ctx, { ...plan, payments }, cut);
  return { result, duplicate: retry.ok ? null : retry.error.code };
}

function settledShift() {
  const payroll = runDismissalPayroll();
  const [work] = payroll.activity;
  const [wage] = payroll.wages;
  if (!work || !wage || payroll.wages.length !== 1) throw new Error("Missing work");
  const debt = payroll.outstanding.find((row) => row.account === wage.household);
  return { work, wage, debt };
}

/** Compare seconds before rounding minutes. The household keeps the wage claim. */
export function comparePayrollExit(at: number) {
  const { result, duplicate } = independentCut(at);
  const [shift] = result.agenda;
  if (!shift) throw new Error("Missing agenda");
  const { work, wage, debt } = settledShift();
  const reconciled =
    shift.eventId === work.work &&
    work.work === wage.work &&
    result.terminal?.at === work.workedUntil &&
    shift.seconds === work.seconds;
  return {
    ...shift,
    reconciled,
    estatePayments: result.estate?.payments.length,
    duplicate,
    earned: wage.earned,
    paid: wage.paid,
    receivable: debt?.receivable,
  };
}
