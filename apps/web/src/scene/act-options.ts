/** Menu choices for the engine's act labels (dialogue-acts §1 and §4). */
import {
  canonicalize,
  type ActId,
  type ActRule,
  type ActTargets,
  type CharacterId,
  type Topic,
} from "@ai-fantasy/engine";

import { PRESETS } from "../engine/presets.ts";
import type { PlayerMenu, SceneView } from "../engine/scene-protocol.ts";
import type { Option } from "../playground/fields.tsx";
import type { NameOf } from "./transcript.ts";

/** A topic and, for a reply, the author of the pending act. */
export interface TopicChoice extends Option {
  readonly topic: Topic;
  readonly replyTo?: CharacterId;
}

/** An explicit person, the group of listeners, or nobody in particular. */
export interface TargetChoice extends Option {
  readonly targets: ActTargets;
}

interface Context {
  readonly view: SceneView;
  readonly menu: PlayerMenu;
  readonly nameOf: NameOf;
}

const NO_TARGET: TargetChoice = { value: "none", label: "Ninguém em particular", targets: [] };
const GROUP: TargetChoice = { value: "GROUP", label: "Grupo", targets: "GROUP" };
const TARGETLESS: readonly ActId[] = ["STAY_SILENT", "LEAVE", "MOVE"];

/** Whether this act uses an object field (dialogue-acts §1). */
export function takesObject(act: ActId): boolean {
  return act === "REQUEST" || act === "OFFER";
}

/** Targets for the act, in the order shown to the player. */
export function targetChoices(act: ActRule, { view, nameOf }: Context): TargetChoice[] {
  if (TARGETLESS.includes(act.id)) {
    return [NO_TARGET];
  }
  const people = view.characters
    .filter(({ id }) => id !== view.player?.id)
    .map(({ id }): TargetChoice => ({ value: String(id), label: nameOf(id), targets: [id] }));
  return act.speech ? [GROUP, NO_TARGET, ...people] : people;
}

function choice(topic: Topic, label: string): TopicChoice {
  return { value: canonicalize(topic), label, topic };
}

const COMMON: readonly TopicChoice[] = [
  choice({ type: "SMALL_TALK" }, "Papo leve"),
  choice({ type: "NONE" }, "Sem tópico"),
  choice({ type: "PLACE", place: "SCENE" }, "Lugar da cena"),
  ...PRESETS.associationTags.map(({ id, name }) => choice({ type: "PLACE", place: id }, name)),
  ...PRESETS.emotions.map(({ id, name }) =>
    choice({ type: "FEELING", feeling: { kind: "EMOTION", emotion: id } }, name),
  ),
  ...PRESETS.bondAxes.map(({ id, name }) =>
    choice({ type: "FEELING", feeling: { kind: "BOND", axis: id } }, name),
  ),
];

function aboutFact({ id, secret, description, topic }: PlayerMenu["facts"][number]): TopicChoice[] {
  const title = `${String(id + 1)} · ${description}`;
  return [
    choice({ type: "EVENT", fact: id }, `Fato: ${title}`),
    choice({ type: "RUMOR", fact: id }, `Rumor: ${title}`),
    ...(secret ? [choice({ type: "SECRET", fact: id }, `Segredo: ${title}`)] : []),
    ...(topic?.type === "THING" ? [choice(topic, `Objeto: ${title}`)] : []),
  ];
}

function replyChoices(act: ActId, { menu, nameOf }: Context): TopicChoice[] {
  return menu.obligations
    .filter(
      (owed) =>
        act === "REFUSE" || PRESETS.acts.some(({ id, request }) => id === owed.act && request),
    )
    .map(({ fact, creditor, topic }) => ({
      value: String(fact),
      label: `Responder a ${nameOf(creditor)} · ato ${String(fact + 1)}`,
      topic,
      replyTo: creditor,
    }));
}

/** Topics the player may mention, before the act of the line is known. */
export function availableTopics({ view, nameOf, menu }: Context): TopicChoice[] {
  const people = view.characters.map(({ id }) =>
    choice({ type: "PERSON", person: id }, `Pessoa: ${nameOf(id)}`),
  );
  const choices = [...COMMON, ...people, ...menu.facts.flatMap(aboutFact)];
  return [...new Map(choices.map((option) => [option.value, option])).values()];
}

/** Topics supported by the selected act and available in the current view. */
export function topicChoices(act: ActRule, context: Context): TopicChoice[] {
  const { topics } = act;
  return topics === "ANSWERED"
    ? replyChoices(act.id, context)
    : availableTopics(context).filter(({ topic }) => topics.includes(topic.type));
}
