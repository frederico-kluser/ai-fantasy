/** Read-only inspection of a decision point, using the same readers as the engine. */
import {
  bondToward,
  departureInputOf,
  effectiveTrait,
  highestDeficit,
  leaveScores,
  perceptionPreview,
  perceptionToward,
  turnInputOf,
  urges,
  type CharacterState,
  type Presets,
  type Session,
  type SessionLog,
} from "@ai-fantasy/engine";
import { z } from "zod";

import type { InspectedCharacter, Inspection } from "./schema.ts";

interface NamedValue {
  readonly label: string;
  readonly value: number;
}

function rows<Key extends string>(
  catalog: readonly { readonly id: Key; readonly name: string }[],
  values: Readonly<Record<Key, number>>,
): NamedValue[] {
  return catalog.map(({ id, name }) => ({ label: name, value: values[id] }));
}

function layersOf(presets: Presets, character: CharacterState): InspectedCharacter["layers"] {
  return [
    { name: "Corpo", values: rows(presets.bodyNeeds, character.body) },
    { name: "Emoções", values: rows(presets.emotions, character.emotions) },
    { name: "Vontades", values: presets.drives.map(({ id, name }) => ({
      label: name,
      value: highestDeficit(character.drives, id),
    })) },
    { name: "Traços", values: rows(presets.traits, character.traits) },
    { name: "Tendências", values: rows(presets.traits, character.tendencies) },
    { name: "Aptidões", values: rows(presets.aptitudes, character.aptitudes) },
  ];
}

function perceptionsOf(
  character: CharacterState,
  present: Session["state"]["characters"],
): InspectedCharacter["perceptions"] {
  const trust = effectiveTrait(character.traits, character.tendencies, "trustInOthers");
  return present.filter(({ id }) => id !== character.id).map(({ id }) => {
    const preview = perceptionPreview(bondToward(character.bonds, id), trust);
    const p = perceptionToward(character.perceptions, id, preview);
    return {
      target: id,
      values: [
        { label: "Ameaça", value: p.perceivedThreat },
        { label: "Hostilidade", value: p.perceivedHostility },
        { label: "Interesse", value: p.perceivedInterest },
        { label: "Sinceridade", value: p.perceivedSincerity },
      ],
    };
  });
}

function peopleOf(state: Session["state"]): InspectedCharacter[] {
  const turn = new Map(urges(turnInputOf(state)).map(({ id, urge }) => [id, urge]));
  const departure = departureInputOf(state);
  const { presets } = state.world;
  return state.characters.map((character) => ({
    id: character.id,
    urge: turn.get(character.id) ?? null,
    ...leaveScores(departure, character),
    layers: layersOf(presets, character),
    bonds: character.bonds.map(({ target, labels, axes }) => ({
      target,
      labels: [...labels],
      values: rows(presets.bondAxes, axes),
    })),
    perceptions: perceptionsOf(character, state.characters),
  }));
}

const displayableCall = z.object({
  kind: z.string().optional(),
  outcome: z.string().optional(),
  reading: z.json().optional(),
  correction: z.json().optional(),
  package: z.json().optional(),
  reason: z.json().optional(),
});

function callsOf(log: SessionLog, step: number): Inspection["calls"] {
  return log.entries.flatMap((entry) => {
    if (entry.kind !== "ai" || entry.step > step) {
      return [];
    }
    const parsed = displayableCall.safeParse(entry.call);
    if (!parsed.success || Object.keys(parsed.data).length === 0) {
      return [];
    }
    const { kind, outcome, reading, correction, package: staging, reason } = parsed.data;
    const data = {
      ...(kind === undefined ? {} : { kind }),
      ...(outcome === undefined ? {} : { outcome }),
      ...(reading === undefined ? {} : { reading }),
      ...(correction === undefined ? {} : { correction }),
      ...(staging === undefined ? {} : { pacote: staging }),
      ...(reason === undefined ? {} : { reason }),
    };
    return [{ role: entry.role, step: entry.step, data }];
  });
}

/** Projects the current decision point and the draws of its last completed step. */
export function inspectSession(session: Session, log: SessionLog): Inspection {
  const { state, steps } = session;
  return {
    mode: state.drawMode,
    nextDraw: state.rng.nextSeq,
    draws: log.entries.flatMap((entry) =>
      entry.kind === "draw" && entry.step === steps ? [entry.draw] : [],
    ),
    characters: peopleOf(state),
    calls: callsOf(log, steps),
  };
}
