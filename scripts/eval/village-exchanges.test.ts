import { expect, it } from "vitest";
import { observeVillageExchanges } from "./village-exchanges.ts";

it("given a recorded request before any narration when reopening the decision then only direct readers recover the amount and the ledger alone proves payment", () => {
  const report = observeVillageExchanges();
  expect(report.direct).toMatchObject({ quantity: 100, resource: 0, days: 10 });
  expect(report.partial).toMatchObject({ perspective: "FRAGMENT", content: null, tone: null });
  expect(report.witness).toMatchObject({ perspective: "SEEN", signature: true, content: null });
  expect(report.charge).toBe("SILENCE");
  expect(report.before).toEqual(report.afterSpeech);
  expect(report.before).not.toEqual(report.afterTransfer);
  expect(report.divergence).toBeNull();
});
