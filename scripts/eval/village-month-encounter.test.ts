import { describe, expect, it } from "vitest";
import { emptyVillageVisits, hashState, SECONDS_PER_DAY } from "@ai-fantasy/engine";

import { loadFoundation, meeting, stay } from "./village-encounter-fixtures.ts";
import { monthEncounter, monthSpeechArchive } from "./village-month-encounter.ts";

const start = 15 * SECONDS_PER_DAY + 37_800;
const during = [start, start + 3600] as const;

function meetingSetup() {
  const foundation = loadFoundation();
  const first = stay(foundation, emptyVillageVisits(), 2023, 0, during);
  const second = stay(foundation, first, 2024, 1, during);
  const visits = meeting(foundation, second, 2025, [0, 1], during);
  return { foundation, visits };
}

describe("E1 encounter in the first household month", () => {
  it("given a denial when only the second arm delivers a retraction then the common prefix and first act agree", () => {
    const { foundation, visits } = meetingSetup();
    const control = monthEncounter(foundation, visits, false);
    const variant = monthEncounter(foundation, visits, true);

    expect(variant).toMatchObject({
      meetingId: 2025,
      place: 4,
      at: start,
      prefix: control.prefix,
      prefixAt: start + 15,
      interventionAt: start + 15,
      finalAt: start + 30,
      episode: {
        kind: "HISTORY",
        event: "violent_fight",
        author: 0,
        subject: 2,
        offenders: [0, 2],
      },
    });
    expect(control.facts).toHaveLength(1);
    expect(control.facts[0]).toStrictEqual(variant.facts[0]);
    expect(variant.facts).toMatchObject([
      { kind: "ACT", at: start, label: { act: "TELL", isFalse: true } },
      { kind: "ACT", at: start + 15, label: { act: "TELL", isFalse: false } },
    ]);
  });

  it("given a private correction when the hearer revises the prior episode then its source changes the account only for that hearer", () => {
    const { foundation, visits } = meetingSetup();
    const control = monthEncounter(foundation, visits, false);
    const variant = monthEncounter(foundation, visits, true);

    expect(control.beliefs[1]).toMatchObject({
      resident: 1,
      perspective: "TOLD",
      standing: "ACCEPTED",
      offenders: [],
      heardAt: [control.facts[0]?.fact],
    });
    expect(variant.beliefs[1]).toMatchObject({
      resident: 1,
      perspective: "TOLD",
      standing: "ACCEPTED",
      offenders: [0, 2],
      heardAt: [variant.facts[1]?.fact],
    });
    expect(variant.beliefs[0]).toMatchObject({
      resident: 0,
      perspective: "DIRECT",
      offenders: [0, 2],
    });
    expect(variant.beliefs[2]).toMatchObject({
      resident: 2,
      perspective: "DIRECT",
      offenders: [0, 2],
      receipts: [],
    });
    expect(variant.beliefs[2]).toStrictEqual(control.beliefs[2]);
    expect(variant.receipts).toMatchObject([
      { occurrence: variant.facts[0]?.archiveFact, resident: 0, at: start },
      { occurrence: variant.facts[0]?.archiveFact, resident: 1, at: start },
      { occurrence: variant.facts[1]?.archiveFact, resident: 0, at: start + 15 },
      { occurrence: variant.facts[1]?.archiveFact, resident: 1, at: start + 15 },
    ]);
  });

  it("given a fifteen second report when an urgency interrupts the seventh second then the first interval and two body seconds survive", () => {
    const { foundation, visits } = meetingSetup();
    const report = monthEncounter(foundation, visits, false);

    expect(report.interruption).toMatchObject({
      at: start + 7,
      plannedSeconds: 15,
      executedTicks: 1,
      completedSeconds: 5,
      bodySeconds: 2,
      cancelledTicks: 2,
      nextInstant: start + 7,
      pending: { ticks: 0, bodySeconds: 2 },
      facts: [report.facts[0], { kind: "EXTERNAL", at: start + 7, event: { kind: "URGENCY" } }],
    });
    expect(report.interruption.receipts).toStrictEqual(report.receipts);
    expect(report.interruption.beliefs).toStrictEqual(report.beliefs);
  });

  it("given a different pair in the same meeting slot when starting E1 then a local id cannot stand for an absent resident", () => {
    const foundation = loadFoundation();
    const first = stay(foundation, emptyVillageVisits(), 2023, 0, during);
    const second = stay(foundation, first, 2024, 2, during);
    const visits = meeting(foundation, second, 2025, [0, 2], during);

    expect(() => monthEncounter(foundation, visits, true)).toThrow("unexpected E1 cast");
  });

  it("given identical meetings when replaying and reloading the report then inputs, draws and the canonical form survive", () => {
    const { foundation, visits } = meetingSetup();
    const before = hashState({ foundation, visits });
    const report = monthEncounter(foundation, visits, true);
    const again = monthEncounter(foundation, visits, true);

    expect(report).toStrictEqual(again);
    expect(hashState(report)).toEqual(hashState(JSON.parse(JSON.stringify(report))));
    expect(hashState({ foundation, visits })).toBe(before);
  });
});

it("given the E1 conversation when reopening its news for individual review then the correction appends only the two witness receipts", () => {
  const { foundation, visits } = meetingSetup();
  const absent = monthSpeechArchive(foundation, visits, false);
  const received = monthSpeechArchive(foundation, visits, true);
  expect(absent.news).toHaveLength(2);
  expect(received.news.slice(0, 2)).toStrictEqual(absent.news);
  expect(received.news.slice(2)).toMatchObject([
    { id: 2, occurrence: 1, receipt: { resident: 0, receivedAt: start + 15 } },
    { id: 3, occurrence: 1, receipt: { resident: 1, receivedAt: start + 15 } },
  ]);
  expect(received.facts[0]).toStrictEqual(absent.facts[0]);
});
