/** Builds `two-cities.json` from the F7 and two-locality checks. */
import { joinAssetWindows, joinCoreRemovals } from "./two-cities.ts";
import {
  attemptSecondF7Sale,
  f7LedgerSummary,
  f7SecondSalePopulationBalanced,
  reconstructTwoCities,
} from "./two-cities.ts";
import { ORACLE_DATE, ORACLE_TASK, ORACLE_VERSION } from "./reports-common.ts";

const FIRST_WINDOW = { window: "w1", endHolder: "C" } as const;
const SECOND_WINDOW = { window: "w2", startHolder: "D" } as const;
const COMPATIBLE_SECOND = { window: "w2", startHolder: "B" } as const;

/** Complete F7 ledger, double-sale, window-join and query-order report. */
export function buildTwoCitiesReport(): Record<string, unknown> {
  const valeThenPorto = reconstructTwoCities("vale-then-porto");
  const portoThenVale = reconstructTwoCities("porto-then-vale");
  return {
    oracle: ORACLE_VERSION,
    task: ORACLE_TASK,
    date: ORACLE_DATE,
    asset: "F7",
    ledger: f7LedgerSummary(),
    secondSale: {
      outcome: attemptSecondF7Sale(),
      populationBalanced: f7SecondSalePopulationBalanced(),
      note: "The second alienation passes a population balance and is still refused as a contract error.",
    },
    join: {
      incompatible: joinAssetWindows(FIRST_WINDOW, SECOND_WINDOW),
      incompatibleRemovals: joinCoreRemovals(FIRST_WINDOW, SECOND_WINDOW),
      compatible: joinAssetWindows({ window: "w1", endHolder: "B" }, COMPATIBLE_SECOND),
    },
    queryOrder: {
      "vale-then-porto": valeThenPorto,
      "porto-then-vale": portoThenVale,
      identical: JSON.stringify(valeThenPorto) === JSON.stringify(portoThenVale),
    },
  };
}
