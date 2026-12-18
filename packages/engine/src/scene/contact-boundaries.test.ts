import { expect, it } from "vitest";

import {
  aDrawer,
  aLabel,
  aboutFact,
  codeOrOk,
  defaultObjects,
  ids,
} from "../../test/support/acts.ts";
import { aBond, aCharacter } from "../../test/support/character.ts";
import { aDecisionScene } from "../../test/support/decision.ts";
import { appraiseAct } from "../acts/appraisal.ts";
import { validateAct } from "../acts/validate.ts";
import { generateCandidates } from "../decision/candidates.ts";
import { toBp } from "../domain/bp.ts";
import { idOf } from "../../test/support/space.ts";
import { recordAct } from "../memory/record.ts";
import type { ToneId } from "../presets/tones.ts";

const author = aCharacter(1, 0);
const id = idOf(2);
const witness = aCharacter(3, 3);
const hostile = aLabel({
  act: "TOUCH",
  tone: "AGGRESSIVE",
  targets: ids(2),
  topic: { type: "NONE" },
});

function candidatesAt(cell: number) {
  const agitated = { ...author, emotions: { ...author.emotions, anger: toBp(10000) } };
  const scene = aDecisionScene(agitated, {
    others: [aCharacter(2, cell)],
  });
  return {
    proposed: generateCandidates(scene).some(({ label }) => label.act === "TOUCH"),
    validation: codeOrOk(validateAct(hostile, { ...scene, noise: scene.now.noise })),
  };
}

function readContact(tone: ToneId) {
  const target = aCharacter(2, 1, { bonds: [aBond(1, { affection: 7000 })] });
  return appraiseAct(aDrawer(), {
    author: author.id,
    label: { ...hostile, tone },
    objects: defaultObjects(),
    listeners: [{ id, perspective: "DIRECT", reading: { tone, misread: false, chance: toBp(0) } }],
    characters: [author, target, witness],
    facts: [],
    obligations: [],
  });
}

it("given the same intense anger when contact is outside reach then generation and validation both exclude it", () => {
  expect(candidatesAt(1)).toEqual({ proposed: true, validation: "OK" });
  expect(candidatesAt(2)).toEqual({ proposed: false, validation: "TARGET_TOO_FAR" });
});

it("given the same adjacent people when the perceived tone changes then the recipient reacts and the unobserving witness receives no effects", () => {
  const warm = readContact("WARM");
  const aggressive = readContact("AGGRESSIVE");
  expect(warm.valences).toEqual([{ id, valence: 2 }]);
  expect(aggressive.valences).toEqual([{ id, valence: -3 }]);
  expect(aggressive.deltas.some(({ who }) => who === witness.id)).toBe(false);
});

it("given someone who arrives after a contact when a participant recounts it then the late arrival holds a report", () => {
  const contact = recordAct({
    facts: [],
    tick: 0,
    author: author.id,
    label: hostile,
    perceived: [{ id, perspective: "DIRECT" }],
    characters: [author, aCharacter(2, 1)],
    appraisal: { offenders: ids(1) },
  });
  const report = recordAct({
    facts: contact.facts,
    tick: 5,
    author: id,
    label: aLabel({ act: "TELL", targets: ids(3), topic: aboutFact("EVENT", contact.fact.id) }),
    perceived: [{ id: witness.id, perspective: "DIRECT" }],
    characters: [...contact.characters, witness],
  });
  expect(report.characters.find(({ id: who }) => who === witness.id)?.memories[0]).toMatchObject({
    perspective: "TOLD",
    reportedBy: id,
  });
});
