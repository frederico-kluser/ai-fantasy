/**
 * The server AI routes (overview §5.5), with OpenRouter adapters that only run here.
 * In test mode both adapters run over deterministic transports inside the process.
 */
import type { TextModelSource } from "@ai-fantasy/ai";
import {
  createChatClient,
  createDecisionsClient,
  type TransportOptions,
} from "@ai-fantasy/ai/openrouter";
import { loadPresets, type Presets } from "@ai-fantasy/engine";
import type { FastifyPluginAsync } from "fastify";

import type { ServerConfig } from "./config.ts";
import { somRoutes, type SystemOneSource } from "./routes/som.ts";
import { textRoutes } from "./routes/text.ts";
import type { ServerPlugin, ServerPluginOptions } from "./server.ts";
import { TEST_MODE_KEY, TEST_MODE_MODEL, testModeFetch } from "./test-mode.ts";
import { TEST_MODE_TEXT_MODEL, testModeTextFetch } from "./text-fake.ts";

/** The I/O of the adapters: the real `fetch`, timers and clock by default; tests pass fakes. */
export type AiIo = Pick<TransportOptions, "fetch" | "sleep" | "deadline" | "now">;

/**
 * The presets the readings use: the default catalogs of the engine, which
 * always load (a failure is a broken build).
 *
 * @throws Error when the catalogs do not load.
 */
function defaultPresets(): Presets {
  const presets = loadPresets();
  if (!presets.ok) {
    throw new Error(
      "Erro: os catálogos de presets não carregam — Solução: rode npm run test -w @ai-fantasy/engine e corrija o catálogo.",
    );
  }
  return presets.value;
}

/** Where the SOM answers come from, by configuration. */
export function systemOneSource(config: ServerConfig, io: AiIo = {}): SystemOneSource {
  const timeoutMs = config.aiTimeoutMs;
  if (config.aiMode === "fake") {
    return (onRecord) =>
      createDecisionsClient({
        ...io,
        fetch: testModeFetch,
        apiKey: TEST_MODE_KEY,
        model: TEST_MODE_MODEL,
        timeoutMs,
        onRecord,
      });
  }
  const apiKey = config.aiApiKey;
  if (apiKey === undefined) {
    return () => undefined;
  }
  return (onRecord) =>
    createDecisionsClient({ ...io, apiKey, model: config.systemOneModel, timeoutMs, onRecord });
}

/** The configured text adapter, or the deterministic test transport. */
export function textModelSource(config: ServerConfig, io: AiIo = {}): TextModelSource {
  const fake = config.aiMode === "fake";
  const apiKey = fake ? TEST_MODE_KEY : config.aiApiKey;
  if (apiKey === undefined) {
    return () => undefined;
  }
  return (onRecord) =>
    createChatClient({
      ...io,
      fetch: fake ? testModeTextFetch : io.fetch,
      apiKey,
      model: fake ? TEST_MODE_TEXT_MODEL : config.textModel,
      temperature: config.textTemperature,
      reasoningEffort: config.textReasoningEffort,
      timeoutMs: config.aiTimeoutMs,
      onRecord,
    });
}

/** The AI routes, as a plugin of the extension point (overview §5.5). */
export function aiRoutes(io: AiIo = {}): ServerPlugin {
  const plugin: FastifyPluginAsync<ServerPluginOptions> = async (app, { config }) => {
    await app.register(somRoutes, {
      systemOne: systemOneSource(config, io),
      presets: defaultPresets(),
    });
    await app.register(textRoutes, {
      textModel: textModelSource(config, io),
      cacheModel: config.aiMode === "fake" ? TEST_MODE_TEXT_MODEL : config.textModel,
      ceilingUsd: config.aiBudgetUsdPerConversation,
    });
  };
  return plugin;
}
