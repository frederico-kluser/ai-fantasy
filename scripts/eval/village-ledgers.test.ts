import { describe, expect, it } from "vitest";

import { loadFoundation, loadOpeningRaw, observeVillageLedgers } from "./village-ledgers.ts";

describe("domestic village ledger scenario (LAR-04)", () => {
  it("given the two-family foundation and domestic opening when observing the loan then boxes, debt, right and the TEM-01 due date are fixed", () => {
    const observation = observeVillageLedgers();

    expect(observation).toMatchObject({
      opening: { accounts: 2, resources: 2, balances: 3 },
      loan: {
        debtor: 150,
        creditor: 0,
        debt: 130,
        right: 130,
        dueDate: { year: 1, month: 1, day: 16 },
        due: 1_296_000,
      },
    });
  });

  it("given the partial payment when its receipt is repeated and a conflicting key arrives then the table closes at 90, 60 and 70", () => {
    const observation = observeVillageLedgers();

    expect(observation.tableProof).toMatchObject({
      boxes: [90, 60],
      debt: 70,
      right: 70,
      replayReturnsSameReceipt: true,
      replayKeepsLedger: true,
      conflictStatus: "CONFLICT",
      conflictCode: "OPERATION_CONFLICT",
      conflictKeeps: true,
    });
  });

  it("given the outstanding 70 when two final payments arrive together then one applies and the other is refused as settled", () => {
    const observation = observeVillageLedgers();

    expect(observation.simultaneous).toEqual({
      applied: [10],
      refused: ["OBLIGATION_SETTLED"],
      boxes: [20, 130],
      debt: 0,
      right: 0,
    });
  });

  it("given reserved food when a loss exceeds the free quantity then the refusal and the released production-loss closure are reported by source", () => {
    const observation = observeVillageLedgers();

    expect(observation.food).toMatchObject({
      refusalStatus: "REFUSED",
      refusal: {
        code: "INSUFFICIENT_FREE",
        account: 0,
        resource: 1,
        required: 8,
        available: 6,
        reserved: 4,
      },
      balanceAfterRefusal: 10,
      balanceAfterReleaseAndLoss: 2,
      balanceAfterProduction: 7,
      report: {
        total: 7,
        externalIn: 15,
        externalOut: 8,
        closes: true,
        sources: [
          { source: "FOUNDATION", amount: 10 },
          { source: "PRODUCTION", amount: 5 },
        ],
        sinks: [{ sink: "LOSS", amount: 8 }],
      },
    });
  });

  it("given the table-proof ledger when closing resources and obligations then the report closes, the checker accepts it and JSON round-trips", () => {
    const observation = observeVillageLedgers();

    expect(observation.closure).toMatchObject({
      coin: { total: 150, externalIn: 150, externalOut: 0, closes: true },
      reportCloses: true,
      checkOk: true,
      roundTrip: true,
      familyBalances: [
        { resource: 0, amount: 90, reserved: 0, free: 90 },
        { resource: 1, amount: 10, reserved: 0, free: 10 },
      ],
    });
    expect(observation.closure).toMatchObject({
      obligations: [{ resource: 0, count: 1, debt: 70, right: 70 }],
    });
  });

  it("given the checked-in opening when parsing then it is canonical and the foundation fixture is valid", () => {
    expect(loadOpeningRaw()).toMatchObject({ formatVersion: 1 });
    expect(loadFoundation().identities.households).toHaveLength(2);
  });

  it("given the same fixtures when observing twice then every field is identical", () => {
    expect(observeVillageLedgers()).toEqual(observeVillageLedgers());
  });
});
