import assert from "node:assert/strict";

import { describe, expect, it } from "vitest";

import { aboutFact, aLabel, factIdOf } from "../../test/support/acts.ts";
import { valueOf } from "../../test/support/cast.ts";
import {
  aSceneSetup,
  aSceneState,
  idOf,
  PRESETS,
  withCharacter,
} from "../../test/support/scene.ts";
import { generateCandidates } from "../decision/candidates.ts";
import { toBp } from "../domain/bp.ts";
import { itemAt } from "../domain/lookup.ts";
import { createCopy } from "../memory/copy.ts";
import { advanceObservedSession, advanceSession, startSession } from "../session/index.ts";
import { takeTurn } from "../turns/index.ts";
import { step, stepWithTrace, traceFor } from "./index.ts";
import { decisionSceneOf } from "./view.ts";

function observedTurn() {
  const scene = aSceneState({ player: null, control: "AUTO" });
  const state = { ...scene, turns: takeTurn(scene.turns, idOf(1)) };
  return { state, observed: valueOf(stepWithTrace(state)) };
}

function traceChoice() {
  const { observed } = observedTurn();
  const choice = observed.trace.choice;
  assert(choice !== null, "fixture must have an automatic act choice");
  return { observed, choice };
}

describe("passive decision trace", () => {
  it("given the same state when tracing a step then the canonical result is identical", () => {
    const { state, observed } = observedTurn();
    expect(observed.result).toEqual(valueOf(step(state)));
  });

  it("given an automatic choice when inspecting its trace then the draw selects the recorded finalist", () => {
    const { observed, choice } = traceChoice();
    const draw = observed.result.draws.find(({ purpose }) => purpose === "ACT_CHOICE");
    expect(itemAt(choice.finalists, draw?.outcome ?? -1).label).toEqual(choice.chosen);
  });

  it("given an automatic choice when inspecting utilities then each final score is the sum of its factors", () => {
    const { choice } = traceChoice();
    expect(choice.finalists.map(({ utility }) => utility)).toEqual(
      choice.finalists.map(({ terms }) => Object.values(terms).reduce((a, b) => a + b, 0)),
    );
  });

  it("given a different witness when projecting the trace then the candidate choice stays private", () => {
    const { observed } = traceChoice();
    expect(traceFor(observed, idOf(2)).choice).toBeNull();
  });

  it("given the candidates of an automatic choice when tracing then every admissible contact is counted before ranking", () => {
    const { state, observed } = observedTurn();
    const choice = observed.trace.choice;
    assert(choice !== null);
    const scene = decisionSceneOf(state, choice.actor, []);
    const contacts = generateCandidates(scene).filter(({ label }) => label.act === "TOUCH");
    expect(choice.contactCandidates).toEqual({
      total: contacts.length,
      aggressive: contacts.filter(({ label }) => label.tone === "AGGRESSIVE").length,
    });
  });

  it("given a newly retained account when projecting a report then only the hearer sees its standing", () => {
    const { observed } = traceChoice();
    const fact = factIdOf(8);
    const episode = factIdOf(5);
    const event = {
      kind: "ActResolved",
      tick: 0,
      fact,
      author: idOf(1),
      label: aLabel({ act: "TELL", topic: aboutFact("EVENT", episode) }),
      band: null,
      ticks: 2,
      interruption: false,
      listeners: [{ id: idOf(2), perspective: "DIRECT", tone: "NEUTRAL" }],
    } as const;
    const copy = createCopy(episode, { perspective: "TOLD", tellerFidelity: toBp(8000) }, toBp(0));
    const evidence = {
      origin: idOf(1),
      version: fact,
      heardAt: fact,
      heardFrom: idOf(1),
      strength: toBp(4400),
      offenders: [],
    };
    const state = withCharacter(observed.result.state, 2, (character) => ({
      ...character,
      memories: [
        {
          ...copy,
          belief: {
            standing: "ACCEPTED",
            strength: toBp(4400),
            offenders: [],
            evidence: [evidence],
          },
        },
      ],
    }));
    const reported = { ...observed, result: { ...observed.result, state, events: [event] } };
    expect(traceFor(reported, idOf(2)).perceived[0]?.report).toEqual({
      episode,
      standing: "ACCEPTED",
      heardAt: [fact],
    });
    expect(traceFor(reported, idOf(0)).perceived).toEqual([]);
  });

  it("given a session when recording with diagnostics then its replay log is identical", () => {
    const session = valueOf(startSession(PRESETS, aSceneSetup({ player: null, control: "AUTO" })));
    const plain = valueOf(advanceSession(session));
    const watched = valueOf(advanceObservedSession(session));
    expect(watched.session.log).toEqual(plain.session.log);
  });
});
