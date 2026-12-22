import { expect, it } from "vitest";

import { comparePayrollExit } from "./village-payroll-exit.ts";

it("given a workday cut by death when reconciling the shift then the household keeps one claim", () => {
  expect(comparePayrollExit(32_417)).toEqual({
    eventId: 101,
    status: "INTERRUPTED",
    seconds: 1817,
    reconciled: true,
    estatePayments: 0,
    duplicate: "INVALID_PAYMENT",
    earned: 60,
    paid: 10,
    receivable: 50,
  });
});

it("given a one second difference within the same paid minute when reconciling then the cutoff fails", () => {
  expect(comparePayrollExit(32_416).reconciled).toBe(false);
});
