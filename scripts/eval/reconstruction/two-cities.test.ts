import { expect, it } from "vitest";

import {
  attemptSecondF7Sale,
  f7LedgerSummary,
  f7SecondSalePopulationBalanced,
  joinAssetWindows,
  reconstructTwoCities,
} from "./two-cities.ts";

it("given E already transferred F7 to B when selling it again then the attempt is a contract error", () => {
  const outcome = attemptSecondF7Sale();
  expect(outcome).toMatchObject({
    kind: "contract-error",
    published: false,
    code: "ASSET_NOT_HELD",
  });
  expect(outcome).not.toHaveProperty("candidate");
  expect(outcome).not.toHaveProperty("core");
  expect(f7SecondSalePopulationBalanced()).toBe(true);
});

it("given windows with incompatible F7 holders when joining then the join is a proved impossibility", () => {
  const joined = joinAssetWindows(
    { window: "w1", endHolder: "C" },
    { window: "w2", startHolder: "D" },
  );
  expect(joined).toMatchObject({
    kind: "proved-impossible",
    published: false,
    core: ["window-1-end:F7=C", "window-2-start:F7=D", "single-holder-at-instant"],
  });
  expect(joined).not.toHaveProperty("candidate");
  const compatible = joinAssetWindows(
    { window: "w1", endHolder: "B" },
    { window: "w2", startHolder: "B" },
  );
  expect(compatible).toMatchObject({ kind: "valid-candidate", published: true });
});

it("given both query orders when reconstructing Vale and Porto then the consolidated result is identical", () => {
  const valeFirst = reconstructTwoCities("vale-then-porto");
  const portoFirst = reconstructTwoCities("porto-then-vale");
  expect(portoFirst).toEqual(valeFirst);
  expect(valeFirst.projection.support).toEqual(["CC", "CD", "DC", "DD"]);
  expect(valeFirst.projection.conditionedMasses).toEqual({
    CC: "3/16",
    CD: "9/16",
    DC: "1/16",
    DD: "3/16",
  });
  expect(valeFirst.projection.finalF7Holder).toBe("B");
  expect(valeFirst.hash).toHaveLength(64);
});

it("given the F7 ledger through year ten when checking invariants then it keeps one holder and follows B", () => {
  expect(f7LedgerSummary()).toEqual({
    initialHolder: "E",
    transferYear: 4,
    transferFrom: "E",
    transferTo: "B",
    returnYear: 6,
    holderYear9: "B",
    holderYear10: "B",
    singleHolderAtEveryStep: true,
    receiptsOrdered: true,
    events: [
      "year 0: E holds F7 in Porto",
      "year 3: B leaves Vale for Porto",
      "year 4: B is seen in Porto and E transfers F7 to B",
      "year 6: B returns to Vale with F7",
      "year 9: F7 remains with B",
      "year 10: F7 remains with B",
    ],
  });
});
