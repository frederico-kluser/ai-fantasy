import { expect, it } from "vitest";

import { aLabel, anActFact, ids } from "../../test/support/acts.ts";
import { aCharacter } from "../../test/support/character.ts";
import { carryOver } from "../continuity/gap.ts";
import { idOf } from "../../test/support/space.ts";
import { trackCommitments, type CommitmentContext } from "./commitments.ts";
import type { ActFact } from "../memory/fact.ts";

const participants = [aCharacter(1, 0), aCharacter(2, 1), aCharacter(3, 2)];

function exchange(id: number, object: "PROMISE" | "HELP"): CommitmentContext {
  const topic = { type: "PERSON", person: idOf(2) } as const;
  const source = anActFact(id, 1, aLabel({ act: "OFFER", object, topic, targets: ids(2) }));
  const reply: ActFact = {
    ...anActFact(id + 1, 2, aLabel({ act: "ACCEPT", topic, targets: ids(1) })),
    band: "ACCEPT",
  };
  return { source, reply, heard: [{ id: idOf(1), perspective: "DIRECT" }], slice: 0 };
}

it("given an offer of a promise when the parties hear its acceptance then only their records contain it", () => {
  const opened = trackCommitments(participants, exchange(0, "PROMISE"));
  expect(opened.characters.map(({ commitments }) => commitments?.[0]?.status)).toEqual([
    "ACTIVE",
    "ACTIVE",
    undefined,
  ]);
  expect(opened.characters[0]?.commitments?.[0]).toMatchObject({
    offer: 0,
    accepted: 1,
    promisor: 1,
    beneficiary: 2,
    dueSlice: 2,
  });
});

it("given a promise that was never accepted directly when processing its response then no commitment is registered", () => {
  const interrupted = { ...exchange(0, "PROMISE"), heard: [] };
  expect(trackCommitments(participants, interrupted).characters).toEqual(participants);
});

it("given an accepted promise when help is accepted then it is honored once", () => {
  const opened = trackCommitments(participants, exchange(0, "PROMISE"));
  const honored = trackCommitments(opened.characters, exchange(2, "HELP"));
  const later = trackCommitments(honored.characters, exchange(4, "HELP"));
  expect(honored.characters[1]?.commitments?.[0]).toMatchObject({
    status: "FULFILLED",
    resolved: 3,
  });
  expect(honored.deltas).toMatchObject([{ kind: "BOND", who: 2, toward: 1, axis: "trust" }]);
  expect(later.deltas).toEqual([]);
});

it("given an open commitment when its beneficiary hears a refusal then both parties record the withdrawal", () => {
  const opened = trackCommitments(participants, exchange(0, "PROMISE"));
  const source = anActFact(
    2,
    2,
    aLabel({
      act: "REQUEST",
      object: "PROMISE",
      targets: ids(1),
      topic: { type: "PERSON", person: idOf(1) },
    }),
  );
  const reply: ActFact = {
    ...anActFact(3, 1, aLabel({ act: "REFUSE", targets: ids(2), topic: source.label.topic })),
    band: "REFUSE",
  };
  const withdrawn = trackCommitments(opened.characters, {
    source,
    reply,
    heard: [{ id: idOf(2), perspective: "DIRECT" }],
    slice: 0,
  });
  expect(withdrawn.characters.map(({ commitments }) => commitments?.[0]?.status)).toEqual([
    "WITHDRAWN",
    "WITHDRAWN",
    undefined,
  ]);
});

it("given an open commitment when the next slice is past the agreed validity then it expires without a new act", () => {
  const opened = trackCommitments(participants, exchange(0, "PROMISE"));
  const records = opened.characters.map((who) =>
    carryOver(who, { days: 3, together: [], nextSlice: 3 }),
  );
  expect(records.map(({ commitments }) => commitments?.[0]?.status)).toEqual([
    "EXPIRED",
    "EXPIRED",
    undefined,
  ]);
  expect(records[0]?.commitments?.[0]?.resolved).toBeNull();
});
