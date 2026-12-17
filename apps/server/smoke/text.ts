/** Manual comparison of the three text models in D-32 with identical fictional packages. */
import {
  buildStagingPackage,
  renderText,
  type TextRenderRequest,
  type TextRenderResult,
} from "@ai-fantasy/ai";
import {
  createScene,
  step,
  toBp,
  toCharacterId,
  type ActId,
  type Presets,
  type Result,
  type ToneId,
} from "@ai-fantasy/engine";

import { textModelSource } from "../src/ai.ts";
import type { ServerConfig } from "../src/config.ts";

/** Model configuration for the comparison, kept separate from the game's default choice. */
const COMPARISON_MODELS = [
  "xiaomi/mimo-v2.6-pro",
  "xiaomi/mimo-v2.6-flash",
  "liquid/lfm-3-1.7b",
] as const;

interface Example {
  readonly name: string;
  readonly act: ActId;
  readonly tone: ToneId;
}

const EXAMPLES: readonly Example[] = [
  { name: "Cumprimento", act: "GREET", tone: "WARM" },
  { name: "Provocação", act: "TEASE", tone: "PLAYFUL" },
];

function needed<T, E>(result: Result<T, E>): T {
  if (!result.ok) {
    throw new Error(
      "Erro: exemplo de encenação inválido — Solução: confira os atos e os presets do smoke.",
    );
  }
  return result.value;
}

const SPEAKER = needed(toCharacterId(0));
const LISTENER = needed(toCharacterId(1));

function exampleScene(presets: Presets) {
  return needed(
    createScene(presets, {
      seeds: { castSeed: 11, sceneSeed: 23 },
      cast: {
        characters: [
          { archetype: "protector", identity: { name: "Lia" } },
          { archetype: "merchant", identity: { name: "Bento" } },
        ],
        bonds: [{ a: 0, b: 1, archetype: "old_friends" }],
      },
      place: "social_interior",
      weather: "rain",
      startMinute: 1200,
      player: SPEAKER,
      positions: [
        { x: 3, y: 3 },
        { x: 4, y: 3 },
      ],
    }),
  );
}

function exampleRequest(presets: Presets, example: Example): TextRenderRequest {
  const opened = exampleScene(presets);
  const waiting = needed(step(opened.state, { kind: "TAKE_TURN", characterId: SPEAKER }));
  const answered = needed(
    step(waiting.state, {
      kind: "PLAYER_ACT",
      act: {
        act: example.act,
        tone: example.tone,
        targets: [LISTENER],
        topic: { type: "PERSON", person: LISTENER },
        intensity: toBp(6000),
        volume: "NORMAL",
        isFalse: false,
      },
    }),
  );
  const event = answered.events.find((entry) => entry.kind === "RenderRequested");
  if (event === undefined) {
    throw new Error("Erro: exemplo sem fala — Solução: selecione um ato com encenação.");
  }
  const staging = needed(
    buildStagingPackage({
      state: waiting.state,
      event,
      events: answered.events,
      identities: opened.identities,
      place: "social_interior",
      premise: "Numa taverna de estrada, Lia reconhece o velho amigo Bento.",
      recentLines: [],
    }),
  );
  return { ...staging, conversationId: "smoke-texto", spentUsd: 0 };
}

function cell(text: string): string {
  return text.replaceAll("|", "\\|").replace(/\s+/gu, " ").trim();
}

function reasonOf(result: TextRenderResult): string {
  if (result.reason === null) {
    return result.possibleInventedFact ? "válida, referência anterior a revisar" : "válida";
  }
  const last = result.attempts.at(-1);
  const failure = last?.failure;
  const diagnosis = failure && "message" in failure ? failure.message : "";
  return cell(`alternativa, ${result.reason} (HTTP ${String(last?.status ?? "—")}) ${diagnosis}`);
}

function row(model: string, name: string, result: TextRenderResult): string {
  const latency = result.attempts.reduce((time, record) => time + record.latencyMs, 0);
  const resolved = result.attempts.at(-1)?.modelResolved ?? model;
  const cells = [
    cell(resolved),
    name,
    reasonOf(result),
    String(result.attempts.length),
    String(latency),
    result.costUsd.toFixed(6),
    cell(result.line.fala),
    cell(result.line.gesto),
  ];
  return `| ${cells.join(" | ")} |`;
}

/** Comparison printed without raw provider bodies or credentials. */
export async function smokeText(config: ServerConfig, presets: Presets): Promise<string> {
  const cases = EXAMPLES.map((example) => ({
    name: example.name,
    request: exampleRequest(presets, example),
  }));
  const rows = [
    "## Smoke ao vivo do modelo de texto",
    "",
    `Raciocínio solicitado: ${config.textReasoningEffort ?? "desligado"}.`,
    "",
    "| Modelo resolvido | Ato | Resultado | Tentativas | ms | US$ | Fala | Gesto |",
    "| --- | --- | --- | --- | --- | --- | --- | --- |",
  ];
  for (const model of COMPARISON_MODELS) {
    const source = textModelSource({ ...config, textModel: model, aiMode: "openrouter" });
    for (const { name, request } of cases) {
      const result = await renderText(request, source, { spentUsd: 0, ceilingUsd: undefined });
      rows.push(row(model, name, result));
    }
  }
  return rows.join("\n");
}
