import { expect, it } from "vitest";

import { observeVillagePayroll, runDismissalPayroll } from "./village-payroll.ts";

it("given a restored workshop when varying health cash and terms then production and both sides of wages reconcile", () => {
  expect(observeVillagePayroll()).toMatchObject({
    divergence: null,
    balanced: true,
    lostClaimDetected: true,
    normal: { minutes: 60, batches: 1, earned: 120, paid: 120, arrears: 0 },
    illness: { minutes: 30, batches: 0, earned: 60, paid: 60 },
    insolvent: { minutes: 60, batches: 1, paid: 0, arrears: 120, payable: 120, receivable: 120 },
    family: { minutes: 60, batches: 1, earned: 0, paid: 0, arrears: 0 },
    dismissal: { seconds: 1817, minutes: 30, batches: 0, earned: 60, paid: 10, arrears: 50 },
  });
});

it("given a dismissal closing when reading the estate claim then a single work key links seconds and debt", () => {
  const result = runDismissalPayroll();
  expect(result.activity).toMatchObject([{ work: 101, contract: 201, seconds: 1817 }]);
  expect(result.production.journal).toMatchObject([{ work: 101, until: 32_417 }]);
  expect(result.wages).toMatchObject([{ work: 101, contract: 201, paid: 10, arrears: 50 }]);
  expect(result.outstanding).toMatchObject([
    { account: 0, receivable: 50 },
    { account: 2, payable: 50 },
  ]);
});
