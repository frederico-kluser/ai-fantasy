/**
 * The AI routes of the server (overview §5 and §5.5). The SOM route reads with
 * the decisions adapter over the OpenRouter gateway, with the key of the
 * configuration; without a key it refuses and calls nothing. In the test mode
 * (`AI_MODE=fake`) the same adapter runs over the fake transport of
 * `test-mode.ts`: no key, no network.
 */
import { createDecisionsClient, type TransportOptions } from "@ai-fantasy/ai/openrouter";
import { loadPresets, type Presets } from "@ai-fantasy/engine";
import type { FastifyPluginAsync } from "fastify";

import type { ServerConfig } from "./config.ts";
import { somRoutes, type SystemOneSource } from "./routes/som.ts";
import type { ServerPlugin, ServerPluginOptions } from "./server.ts";
import { TEST_MODE_KEY, TEST_MODE_MODEL, testModeFetch } from "./test-mode.ts";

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

/** The AI routes, as a plugin of the extension point (overview §5.5). */
export function aiRoutes(io: AiIo = {}): ServerPlugin {
  const plugin: FastifyPluginAsync<ServerPluginOptions> = async (app, { config }) => {
    await app.register(somRoutes, {
      systemOne: systemOneSource(config, io),
      presets: defaultPresets(),
    });
  };
  return plugin;
}
