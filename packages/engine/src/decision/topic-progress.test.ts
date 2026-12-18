import { expect, it } from "vitest";

import {
  aboutFact,
  aHistoryFact,
  aLabel,
  anActFact,
  factIdOf,
  ids,
} from "../../test/support/acts.ts";
import { aCharacter } from "../../test/support/character.ts";
import { aCandidate, aDecisionScene } from "../../test/support/decision.ts";
import { toBp } from "../domain/bp.ts";
import { createCopy } from "../memory/copy.ts";
import { bestCandidates } from "./choice.ts";
import { topicProgress } from "./topic-progress.ts";

const episode = aHistoryFact(0, 1, 2, { offenders: ids(1) });
const told = aLabel({ act: "TELL", targets: ids(2), topic: aboutFact("EVENT", 0) });
const report = anActFact(1, 1, told, 4);
const author = aCharacter(1, 0, {
  memories: [episode, report].map(({ id }) =>
    createCopy(id, { perspective: "DIRECT" }, toBp(7000)),
  ),
});
const listened = aCharacter(2, 1);
const guest = aCharacter(3, 2);
const scene = aDecisionScene(author, { facts: [episode, report], others: [listened, guest] });

it("given two listeners when the same report is repeated then only the listener known to have heard it reduces the score", () => {
  expect(topicProgress(scene, told)).toMatchObject({ audience: 1, informed: 1, adjustment: -900 });
  expect(topicProgress(scene, { ...told, targets: ids(3) })).toMatchObject({
    audience: 1,
    informed: 0,
    adjustment: 0,
  });
});

it("given a report about the previous telling when scoring a correction then the same episode can reach the old listener again", () => {
  const retelling = { ...told, topic: aboutFact("EVENT", 1) };
  expect(topicProgress(scene, retelling)).toMatchObject({ root: factIdOf(0), informed: 1 });
  expect(topicProgress(scene, { ...retelling, isFalse: true, blamed: guest.id })).toMatchObject({
    root: factIdOf(0),
    informed: 0,
    adjustment: 0,
  });
});

it("given an unobserved copy in the guest's memory when scoring then the author's knowledge stays the same", () => {
  const reportToGuest = { ...told, targets: ids(3) };
  const guestWhoKnows = aCharacter(3, 2, {
    memories: [createCopy(episode.id, { perspective: "DIRECT" }, toBp(7000))],
  });
  expect(topicProgress({ ...scene, others: [listened, guestWhoKnows] }, reportToGuest)).toEqual(
    topicProgress(scene, reportToGuest),
  );
});

it("given a delivery outside the recent window when the episode comes up again then the echo term expires", () => {
  expect(topicProgress({ ...scene, tick: 52 }, told).adjustment).toBe(-900);
  expect(topicProgress({ ...scene, tick: 53 }, told).adjustment).toBe(0);
});

it("given a candidate duplicated by two construction paths when ranking then the stronger version keeps one place", () => {
  const candidates = [aCandidate(told), aCandidate(told, true), aCandidate({ tone: "WARM" })];
  const ranked = bestCandidates(scene, candidates);
  expect(ranked).toHaveLength(2);
  expect(ranked.find(({ candidate }) => candidate.label.act === "TELL")?.candidate.answers).toBe(
    true,
  );
});
