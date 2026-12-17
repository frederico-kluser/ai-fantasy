/** The speaker's memories and recent lines, by the speaker's own version of events. */
import type {
  CharacterState,
  Fact,
  FactCopy,
  FactId,
  KnownFactView,
  Perspective,
  Presets,
  Topic,
} from "@ai-fantasy/engine";

import type { RenderedLine } from "../line.ts";
import type { PersonName } from "./characters.ts";
import type { StagingPackage } from "./schema.ts";
import { nameOf } from "./words.ts";

/** A previous line associated with its symbolic fact. */
export interface EarlierLine extends RenderedLine {
  readonly fact: FactId;
  readonly name: string;
}

type FactWords = StagingPackage["knownFacts"][number];

/** The source id stays local for matching the next act's topic. */
export interface NamedFact {
  readonly id: FactId;
  readonly words: FactWords;
}

const PERSPECTIVES: Readonly<Record<Perspective, string>> = {
  DIRECT: "presenciou",
  FRAGMENT: "ouviu um trecho",
  SEEN: "viu à distância",
  TOLD: "ouviu de outra pessoa",
};
const CLEAR_RECALL = 5000;
const RECENT_LIMIT = 8;

interface Known {
  readonly fact: Fact;
  readonly view: KnownFactView;
  readonly copy: FactCopy;
}

function peopleIn({ fact, copy, view }: Known, name: PersonName): string[] {
  const targets = fact.kind === "HISTORY" ? [fact.subject] : fact.label.targets;
  const parties = targets === "GROUP" ? [] : targets;
  const authors = copy.falseOffenders === null ? [fact.author] : [];
  return [...new Set([...authors, ...parties, ...view.offenders].map(name))];
}

function factInWords(known: Known, presets: Presets, name: PersonName): NamedFact {
  const { fact, view } = known;
  const description =
    fact.kind === "HISTORY"
      ? nameOf(presets.historyEvents, fact.event, "acontecimento")
      : nameOf(presets.acts, fact.label.act, "ato presenciado");
  const blamed = view.offenders.map(name);
  const version =
    blamed.length > 0 ? `${description} com culpa atribuída a ${blamed.join(" e ")}` : description;
  return {
    id: fact.id,
    words: {
      description: version,
      perspective: PERSPECTIVES[view.perspective],
      recall: view.fidelity >= CLEAR_RECALL ? "lembra bem" : "lembra vagamente",
      people: peopleIn(known, name),
    },
  };
}

interface MemoryContext {
  readonly speaker: CharacterState;
  readonly facts: readonly Fact[];
  readonly known: readonly KnownFactView[];
  readonly presets: Presets;
  readonly name: PersonName;
}

/** Joins only the facts with a copy of the same id in the speaker's view. */
export function knownInWords(context: MemoryContext): NamedFact[] {
  const { facts, known, speaker, presets, name } = context;
  return known.flatMap((view) => {
    const fact = facts.find(({ id }) => id === view.fact);
    const copy = speaker.memories.find((each) => each.fact === view.fact);
    return fact === undefined || copy === undefined
      ? []
      : [factInWords({ fact, view, copy }, presets, name)];
  });
}

/** Recent lines the speaker actually heard in full or said, in transcript order. */
export function recentInWords(
  speaker: CharacterState,
  lines: readonly EarlierLine[],
): StagingPackage["recentLines"] {
  const direct = new Set(
    speaker.memories.filter((copy) => copy.perspective === "DIRECT").map((copy) => copy.fact),
  );
  return lines
    .filter(({ fact }) => direct.has(fact))
    .slice(-RECENT_LIMIT)
    .map(({ name, fala, gesto }) => ({ name, fala, gesto }));
}

interface TopicContext {
  readonly place: string;
  readonly known: readonly NamedFact[];
  readonly presets: Presets;
  readonly name: PersonName;
}

function feelingInWords(
  feeling: Extract<Topic, { type: "FEELING" }>["feeling"],
  presets: Presets,
): string {
  return feeling.kind === "EMOTION"
    ? nameOf(presets.emotions, feeling.emotion, "uma emoção")
    : nameOf(presets.bondAxes, feeling.axis, "um sentimento entre pessoas");
}

function recalledTopic(id: FactId, known: readonly NamedFact[]): string {
  return (
    known.find((fact) => fact.id === id)?.words.description ??
    "um acontecimento sobre o qual pergunta"
  );
}

/** Describes a topic within the actor's knowledge without serializing an id or hidden fact. */
export function topicInWords(topic: Topic, context: TopicContext): string {
  const { place, known, presets, name } = context;
  if ("fact" in topic) {
    return recalledTopic(topic.fact, known);
  }
  switch (topic.type) {
    case "PERSON":
      return name(topic.person);
    case "THING":
      return "um objeto";
    case "PLACE":
      return topic.place === "SCENE"
        ? place
        : nameOf(presets.associationTags, topic.place, "um lugar");
    case "FEELING":
      return feelingInWords(topic.feeling, presets);
    case "SMALL_TALK":
      return "amenidades";
    case "NONE":
      return "sem assunto de fala";
  }
}
