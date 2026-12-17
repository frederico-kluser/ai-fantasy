/** The evaluation executor sends requests to its own local server. */
import { aiRoutes } from "../../apps/server/src/ai.ts";
import { loadConfig } from "../../apps/server/src/config.ts";
import { loadEnvFileIfPresent } from "../../apps/server/src/env.ts";
import { repositoryPaths } from "../../apps/server/src/paths.ts";
import { HOST, listeningAddresses, startServer } from "../../apps/server/src/server.ts";

type LocalRoute = `/api/${string}`;

interface RequestBody {
  readonly method: "POST" | "PUT";
  readonly type: "application/json" | "application/x-ndjson";
  readonly body: string;
}

/** HTTP boundary shared by the live socket and the injected fake in tests. */
export type LocalRequest = (
  route: LocalRoute,
  input: RequestBody,
) => Promise<{ readonly status: number; readonly body: string }>;

/** Sends a request and returns the body only after the local server accepts it. */
export async function sendLocal(send: LocalRequest, route: LocalRoute, input: RequestBody) {
  const response = await send(route, input);
  if (response.status < 200 || response.status >= 300) {
    throw new Error(
      `Erro: ${route} retornou HTTP ${String(response.status)} — Solução: confira a configuração do servidor local e o pedido da cena.`,
    );
  }
  return response.body;
}

/** Posts JSON to the local router and leaves validation to its typed caller. */
export async function postLocal(
  send: LocalRequest,
  route: LocalRoute,
  value: unknown,
): Promise<unknown> {
  const body = await sendLocal(send, route, {
    method: "POST",
    type: "application/json",
    body: JSON.stringify(value),
  });
  return JSON.parse(body) as unknown;
}

/** Starts a dedicated loopback socket in real mode, with output under the repository's data folder. */
export async function openEvaluationServer() {
  const paths = repositoryPaths();
  if (!paths.ok) {
    throw new Error(paths.error);
  }
  const { root, webDistDir, envFile } = paths.value;
  loadEnvFileIfPresent(envFile);
  const config = loadConfig(
    { ...process.env, AI_MODE: "openrouter", PORT: "0", DATA_DIR: "data" },
    root,
  );
  if (!config.ok) {
    throw new Error(config.error);
  }
  if (config.value.aiApiKey === undefined) {
    throw new Error(
      "Erro: a chave do OpenRouter está ausente — Solução: configure OPENROUTER_API_KEY no ambiente ou no .env da raiz.",
    );
  }
  const app = await startServer({ config: config.value, webDistDir, plugins: [aiRoutes()] });
  const port = listeningAddresses(app)[0]?.port;
  if (port === undefined) {
    await app.close();
    throw new Error("Erro: o servidor local abriu sem porta — Solução: execute a cena novamente.");
  }
  const host = `http://${HOST}:${String(port)}`;
  const send: LocalRequest = async (route, { method, type, body }) => {
    const response = await fetch(new URL(route, host), {
      method,
      headers: { "content-type": type },
      body,
    });
    return { status: response.status, body: await response.text() };
  };
  return { send, close: () => app.close() };
}
