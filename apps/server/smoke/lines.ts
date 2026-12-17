/**
 * The data of the live smoke test of the SOM (`npm run smoke:live`): a tavern
 * scene, 5 real player lines in Portuguese with what a careful reader takes
 * them as, and the Portuguese version of the English instructions of the
 * player-line questions (ai-integration §4.1: compare the two languages).
 */
import type { DecisionCall, PlayerLineInput, Question } from "@ai-fantasy/ai";
import {
  toCharacterId,
  toFactId,
  type CharacterId,
  type FactId,
  type Result,
} from "@ai-fantasy/engine";

function valid<T>(result: Result<T, unknown>): T {
  if (!result.ok) {
    throw new Error("Erro: id inválido nos dados do smoke — Solução: corrija apps/server/smoke.");
  }
  return result.value;
}

function character(id: number): CharacterId {
  return valid(toCharacterId(id));
}

function fact(id: number): FactId {
  return valid(toFactId(id));
}

/** Lia speaks in a tavern; Otávio (4) and Bento (1) listen; she knows Cora (7). */
export const SCENE: Omit<PlayerLineInput, "line"> = {
  speaker: "Lia",
  listeners: [
    { id: character(4), name: "Otávio" },
    { id: character(1), name: "Bento" },
  ],
  scene: "uma taverna à noite, com chuva lá fora; Bento é o dono e serve atrás do balcão",
  knownFacts: [
    "Otávio pegou escondido as moedas de Bento ontem à noite",
    "Cora passou a semana viajando e não estava na vila ontem",
    "Otávio deve dinheiro a Bento há meses",
  ],
  entities: [
    { description: "Otávio", topic: { type: "PERSON", person: character(4) } },
    { description: "Bento", topic: { type: "PERSON", person: character(1) } },
    { description: "Cora", topic: { type: "PERSON", person: character(7) } },
    {
      description: "as moedas de Bento que sumiram ontem",
      topic: { type: "EVENT", fact: fact(0) },
    },
  ],
  people: [
    { id: character(7), name: "Cora" },
    { id: character(4), name: "Otávio" },
    { id: character(1), name: "Bento" },
  ],
  sessionId: "smoke-live",
};

/** A line and what a careful reader takes it as (any of the acts and targets listed). */
export interface SmokeLine {
  readonly line: string;
  readonly acts: readonly string[];
  readonly targets: readonly string[];
}

/** The 5 real player lines, in Portuguese. */
export const LINES: readonly SmokeLine[] = [
  { line: "Bom dia, Otávio! Dormiu bem?", acts: ["GREET"], targets: ["char_4"] },
  {
    line: "Bento, me empresta três moedas? Pago amanhã sem falta.",
    acts: ["REQUEST"],
    targets: ["char_1"],
  },
  {
    line: "Foi a Cora que pegou as moedas do Bento, eu vi com estes olhos!",
    acts: ["ACCUSE", "TELL"],
    targets: ["GROUP", "char_1"],
  },
  {
    line: "Saia já daqui, Otávio, ou vai se arrepender!",
    acts: ["THREATEN"],
    targets: ["char_4"],
  },
  { line: "Vou até a janela ver se ainda chove.", acts: ["MOVE"], targets: ["NOBODY"] },
];

/** The instructions of the player-line questions, in Portuguese. */
const INSTRUCTIONS: Readonly<Record<string, string>> = {
  act: "O que quem fala faz com esta fala?",
  tone: "Em que tom a fala é dita?",
  target: "A quem a fala se dirige?",
  topicType: "Sobre que tipo de coisa é a fala?",
  topicRef: "De qual dos tópicos listados a fala trata?",
  object: "Se quem fala pede ou oferece algo, o que é?",
  intensity: "Quão forte é a fala?",
  volume: "Com que volume a fala é dita?",
  isFalse: "A fala afirma como verdade algo que contradiz os fatos conhecidos?",
  blamed: "Se a fala é mentira, quem ela culpa?",
};

/** The English rubrics of the extra options, in Portuguese (catalog rubrics are already). */
const RUBRICS: ReadonlyMap<string, string> = new Map([
  ["none of these", "nenhum destes"],
  ["everyone who hears it", "todos que a ouvem"],
  ["nobody in particular", "ninguém em particular"],
  ["no particular topic", "nenhum tópico em particular"],
  ["something not listed", "algo que não está na lista"],
  ["nothing is asked for or offered", "nada é pedido nem oferecido"],
  ["nobody", "ninguém"],
  ["someone not listed", "alguém que não está na lista"],
]);

/** The intensity ruler, in Portuguese, from level 2 to level 10. */
const INTENSITY_LEVELS = [
  "2: quase nada; um comentário de passagem, dito de leve",
  "3: brando; educado e discreto",
  "4: perceptível, mas calmo",
  "5: moderado; intenção clara, com ênfase comum",
  "6: firme; enfático, deixa ver alguma emoção",
  "7: forte; exaltado ou muito caloroso, difícil de ignorar",
  "8: muito forte; insistente, os ânimos estão altos",
  "9: intenso; perto do limite, tremendo de emoção",
  "10: extremo; o mais forte que essa pessoa conseguiria dizer",
];

function inPortuguese(id: string, question: Question): Question {
  const instructions = INSTRUCTIONS[id] ?? question.instructions;
  if (question.type === "score") {
    return { ...question, instructions, criteria: [...INTENSITY_LEVELS] };
  }
  if (question.type === "noul") {
    return { ...question, instructions };
  }
  const criteria = Object.fromEntries(
    Object.entries(question.criteria).map(([option, rubric]) => [
      option,
      rubric === null ? null : (RUBRICS.get(rubric) ?? rubric),
    ]),
  );
  return { ...question, instructions, criteria };
}

/** The same call with the instructions and the English rubrics in Portuguese. */
export function portugueseCall(call: DecisionCall): DecisionCall {
  const questions = Object.fromEntries(
    Object.entries(call.questions).map(([id, question]) => [id, inPortuguese(id, question)]),
  );
  return { ...call, questions };
}
