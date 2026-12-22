import { expect, it } from "vitest";

import { reviewMonthSpeech } from "./village-claims-speech.ts";

type Speech = ReturnType<typeof reviewMonthSpeech>;

function verifyReceipts(control: Speech, delivered: Speech) {
  expect(delivered.prefix).toBe(control.prefix);
  expect(delivered.scene.prefix).toBe(control.scene.prefix);
  expect(delivered.scene.prefix).toBe("a7145927721f5bf2");
  expect(control.receipts).toStrictEqual(control.scene.receipts);
  expect(delivered.receipts).toStrictEqual(delivered.scene.receipts);
  expect(delivered.archive.news.slice(0, 2)).toStrictEqual(control.archive.news);
  expect(delivered.archive.facts[0]).toStrictEqual(control.archive.facts[0]);
  expect(delivered.archive.facts).toMatchObject([{ kind: "SPEECH" }, { kind: "SPEECH" }]);
  expect(delivered.heard).toMatchObject([
    {
      id: 1,
      occurrence: 0,
      receipt: { resident: 1, receivedAt: 1_333_800 },
      perception: { perspective: "DIRECT" },
      lineage: { parent: null },
    },
    {
      id: 3,
      occurrence: 1,
      receipt: { resident: 1, receivedAt: 1_333_815 },
      perception: { perspective: "DIRECT" },
      lineage: { parent: null },
    },
  ]);
  expect(delivered.claims).toMatchObject([
    { news: 1, resident: 1, proposition: 2025, action: "REPORT", cue: "UNKNOWN", target: null },
    { news: 3, resident: 1, proposition: 2025, action: "RETRACT", cue: "UNKNOWN", target: 1 },
  ]);
}

it("given the restored E1 speech receipts when the denial is withdrawn then only its listener loses support at receipt three", () => {
  const control = reviewMonthSpeech(false);
  const delivered = reviewMonthSpeech(true);
  verifyReceipts(control, delivered);
  expect(delivered.before).toStrictEqual(control.before);
  expect(delivered.before).toMatchObject({ acceptedVersion: 1 });
  expect(control.atCut).toMatchObject({
    acceptedVersion: 1,
    alternatives: [{ version: 1, support: 6498 }],
  });
  expect(control.atCut.alternatives[0]?.evidence).toStrictEqual([
    { channel: "REPORT", origin: null, reportedBy: null, receivedAt: 1_333_800, strength: 6498 },
  ]);
  expect(delivered.atCut).toMatchObject({
    standing: "DOUBT",
    reason: "NO_EVIDENCE",
    acceptedVersion: null,
    alternatives: [],
  });
  expect(delivered.receivers).toStrictEqual(control.receivers);
  expect(delivered.receivers).toMatchObject([
    { household: 0, informed: [0, 1] },
    { household: 1, residents: [4, 5, 6, 7], informed: [] },
  ]);
  expect(delivered.noSupport).toStrictEqual(control.noSupport);
  expect(delivered.noSupport).toStrictEqual([0, 2, 3, 4, 5, 6, 7]);
});
