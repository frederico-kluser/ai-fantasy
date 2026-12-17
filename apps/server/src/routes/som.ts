/**
 * The SOM route (overview §5, ai-integration §4): `POST /api/som/player-line`
 * reads what the player typed as a candidate act, with the 10 questions of
 * dialogue-acts §11 in a single call.
 *
 * - The body is a `PlayerLineInput` in JSON (`som-input.ts`); an invalid one is
 *   400 `INVALID_BODY` and calls nothing.
 * - Without the key (outside the test mode) the route refuses with 503
 *   `AI_KEY_MISSING` and calls nothing.
 * - `200 { outcome: "READ", reading, record }`: the reading passed the closed
 *   validation; it carries the candidate act, the confidence, whether the
 *   player confirms it (D-20) and the gaps. `DESTINATION` means a `MOVE`
 *   without a target: the interface asks for the cell on the map.
 * - `200 { outcome: "MENU", failure, message, record }`: the SOM failed,
 *   refused, took too long or answered off the questions. A failure never
 *   becomes an act: the interface offers the act menu.
 * - `record` is the record of the call for the session record
 *   (ai-integration §6), or `null` when no call was made.
 * - The log gets the outcome and the kind of failure: never the line, the
 *   answers or the key.
 */
import {
  premiseRequestSchema,
  readPlayerLine,
  readPremise,
  type ModelCallRecord,
  type PlayerLineFailure,
  type PlayerReading,
  type SystemOnePort,
} from "@ai-fantasy/ai";
import type { Presets } from "@ai-fantasy/engine";
import type { FastifyPluginCallback, FastifyReply, FastifyRequest } from "fastify";

import { API_ERRORS, sendError } from "../errors.ts";
import { playerLineInput } from "./som-input.ts";

/**
 * Gives the SOM port for one request, with `onRecord` receiving the record of
 * each call; `undefined` when the SOM is not configured (no key).
 */
export type SystemOneSource = (
  onRecord: (record: ModelCallRecord) => void,
) => SystemOnePort | undefined;

/** Options of {@link somRoutes}. */
export interface SomRoutesOptions {
  readonly systemOne: SystemOneSource;
  readonly presets: Presets;
}

/** What the route answers when the SOM read the line. */
export interface ReadAnswer {
  readonly outcome: "READ";
  readonly reading: Omit<PlayerReading, "candidate"> & {
    readonly candidate: PlayerReading["candidate"] | null;
  };
  readonly record: ModelCallRecord | null;
}

/** What the route answers when the reading failed: the interface offers the act menu. */
export interface MenuAnswer {
  readonly outcome: "MENU";
  readonly failure: PlayerLineFailure;
  /** For people, in Portuguese; it always ends telling to use the menu. */
  readonly message: string;
  readonly record: ModelCallRecord | null;
}

const USE_THE_MENU = "Escolha o ato no menu.";

/** Why the reading failed, for people, by kind of failure. */
const FAILURE_MESSAGES: Readonly<Record<PlayerLineFailure["kind"], string>> = {
  TIMEOUT: "O SOM demorou demais para ler a fala.",
  HTTP_TERMINAL: "O OpenRouter recusou o pedido de leitura.",
  HTTP_RETRIES_EXHAUSTED: "O SOM está indisponível agora.",
  NETWORK: "Sem conexão com o OpenRouter.",
  INVALID_RESPONSE: "O SOM devolveu uma resposta fora do contrato.",
  REFUSED: "O SOM recusou ler esta fala.",
  MISSING_KEY: "A chave do OpenRouter não está configurada.",
  BUDGET_EXCEEDED: "A conversa passou do teto de custo.",
  INVALID_ANSWERS: "A leitura do SOM não passou na validação.",
};

/** Key, credit and permission failures say what to fix (ai-integration §4.5). */
const ACCOUNT_MESSAGES: ReadonlyMap<number, string> = new Map([
  [401, "O OpenRouter recusou a chave: confira OPENROUTER_API_KEY no .env do servidor."],
  [402, "A conta do OpenRouter está sem crédito."],
  [403, "O OpenRouter negou permissão a esta chave."],
]);

/** The message of a failed reading, ending with the act menu. */
export function menuMessage(failure: PlayerLineFailure): string {
  const account =
    failure.kind === "HTTP_TERMINAL" ? ACCOUNT_MESSAGES.get(failure.status) : undefined;
  return `${account ?? FAILURE_MESSAGES[failure.kind]} ${USE_THE_MENU}`;
}

function readAnswer(reading: PlayerReading, record: ModelCallRecord | null): ReadAnswer {
  return { outcome: "READ", reading: { ...reading, candidate: reading.candidate ?? null }, record };
}

function menuAnswer(failure: PlayerLineFailure, record: ModelCallRecord | null): MenuAnswer {
  return { outcome: "MENU", failure, message: menuMessage(failure), record };
}

function readLine({ systemOne, presets }: SomRoutesOptions) {
  return async (request: FastifyRequest, reply: FastifyReply) => {
    const input = playerLineInput(request.body);
    if (input === undefined) {
      return sendError(reply, 400, API_ERRORS.invalidPlayerLine);
    }
    const records: ModelCallRecord[] = [];
    const port = systemOne((record) => records.push(record));
    if (port === undefined) {
      return sendError(reply, 503, API_ERRORS.aiKeyMissing);
    }
    const result = await readPlayerLine(port, input, presets);
    const record = records[0] ?? null;
    if (!result.ok) {
      request.log.info({ outcome: "MENU", failure: result.error.kind }, "player line not read");
      return menuAnswer(result.error, record);
    }
    request.log.info({ outcome: "READ" }, "player line read");
    return readAnswer(result.value.reading, record);
  };
}

/** Returns the editable suggestions and the model records, or offers manual creation. */
function draftPremise({ systemOne, presets }: SomRoutesOptions) {
  return async (request: FastifyRequest, reply: FastifyReply) => {
    const input = premiseRequestSchema.safeParse(request.body);
    if (!input.success) {
      return sendError(reply, 400, API_ERRORS.invalidPremise);
    }
    const records: ModelCallRecord[] = [];
    const port = systemOne((record) => records.push(record));
    if (port === undefined) {
      return sendError(reply, 503, API_ERRORS.premiseKeyMissing);
    }
    const result = await readPremise(port, input.data, presets);
    if (result.ok) {
      request.log.info({ outcome: "DRAFT" }, "premise read");
      return { outcome: "DRAFT", draft: result.value, records };
    }
    request.log.info({ outcome: "MANUAL", failure: result.error.kind }, "premise not read");
    return {
      outcome: "MANUAL",
      message: "O SOM não conseguiu ler a premissa. Preencha a ficha manualmente.",
      records,
    };
  };
}

/**
 * The SOM routes. This context parses JSON only: any other content type is
 * 415.
 */
export const somRoutes: FastifyPluginCallback<SomRoutesOptions> = (app, options, done) => {
  app.removeContentTypeParser("text/plain");
  app.post("/api/som/player-line", readLine(options));
  app.post("/api/som/premise", draftPremise(options));
  done();
};
