import { expect, it } from "vitest";
import { pilot, days } from "../../test/support/village-year.ts";
import { population } from "../../test/support/village-population.ts";
import { createVillageYear } from "./year.ts";
import { ledgerReport } from "./ledger.ts";
import { hashState } from "../session/hash.ts";

it("given a quiet founding when a week closes then every resident has a routine and no fair is staged", () => {
  const cycle = pilot();
  const result = days(cycle, 7);
  expect(result.state.totals).toMatchObject({ turns: 700, pairs: 0, encounters: 0, meals: 0 });
  expect(result.state.totals.work).toBeGreaterThan(0);
  expect(result.seal.census.residents.personDays).toBe(700);
  expect(result.state.agenda.entries).toHaveLength(7);
  expect(cycle.initial.day).toBe(0);
});

it("given three hundred founders when the fair opens then simultaneous offers keep attention exclusive and money balanced", () => {
  const { state, history } = days(pilot("FAIR", 300), 15);
  const fair = history.at(-1);
  expect(fair).toMatchObject({ present: 60, pairs: 1770 });
  expect(fair?.encounters.length).toBeGreaterThan(0);
  expect(fair?.encounters.length).toBeLessThanOrEqual(30);
  expect(new Set(fair?.encounters.flat()).size).toBe((fair?.encounters.length ?? 0) * 2);
  expect(fair?.purchases).toHaveLength(6);
  expect(ledgerReport(state.ledger).closes).toBe(true);
});

it("given a crisis on day 121 when the calendar crosses the shock then the dead stop acting and housing orders stay accountable", () => {
  const { state, seal, history } = days(pilot("CRISIS"), 121);
  expect(state.deaths).toHaveLength(2);
  expect(seal.census).toMatchObject({ deaths: 2, residents: { count: 98, personDays: 12098 } });
  expect(state.totals.turns).toBe(12098);
  expect(history.at(-1)?.evictions).toHaveLength(2);
  expect(history.at(-1)?.overdue).toBe(5);
  expect(state.ledger.obligations).toHaveLength(5);
  expect(ledgerReport(state.ledger).closes).toBe(true);
});

it("given a sixth month checkpoint when restarting with the same inputs then the next receipt, agenda and final state match", () => {
  const cycle = pilot("ROUTINE");
  const june = days(cycle, 181);
  const old = hashState(june.state);
  const direct = days(cycle, 185, june.state);
  const again = days(cycle, 185, structuredClone(june.state));
  expect(again).toStrictEqual(direct);
  expect(direct.history[0]?.roll).toStrictEqual(june.seal.next);
  expect(hashState(june.state)).toBe(old);
  expect(june.state.totals.meals).toBeGreaterThan(0);
});

it("given a foreign density when opening a pilot then the versioned plan rejects it", () => {
  expect(createVillageYear(population(), { formatVersion: 1, density: "SCENE" })).toStrictEqual({
    ok: false,
    error: { code: "INVALID_YEAR" },
  });
});

it("given a closed annual profile when asked for another day then the previous checkpoint stays closed", () => {
  const cycle = pilot();
  const result = days(cycle, 365);
  expect(cycle.calendar(result.state)).toStrictEqual({ ok: false, error: { code: "END_OF_YEAR" } });
  expect(result.seal.census.residents.personDays).toBe(36500);
});
