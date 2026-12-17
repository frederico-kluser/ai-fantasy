import { describe, expect, it } from "vitest";

import {
  FAKE_API_KEY,
  FAKE_KEY,
  INSTANT,
  json,
  scriptedFetch,
  sentBody,
} from "../../test/openrouter.ts";
import type { ModelCallRecord } from "../record.ts";
import { createChatClient } from "./chat.ts";

const LINE = { fala: "Entre, a chuva está forte.", gesto: "Abre a porta." };
const REQUEST = { system: "Encene em português.", package: { place: "uma taverna" } };

function reply(content: string) {
  return {
    model: "test/text-resolved",
    choices: [{ finish_reason: "stop", message: { content } }],
    usage: { prompt_tokens: 200, completion_tokens: 30, cost: 0.0001 },
  };
}

function client(gateway: ReturnType<typeof scriptedFetch>, records: ModelCallRecord[] = []) {
  return createChatClient({
    ...INSTANT,
    apiKey: FAKE_API_KEY,
    model: "test/text",
    temperature: 0.8,
    timeoutMs: 1000,
    fetch: gateway.fetch,
    onRecord: (record) => records.push(record),
  });
}

describe("the text model over chat completions", () => {
  it("given a render request when calling chat then the body carries the strict schema and the package", async () => {
    const gateway = scriptedFetch(json(200, reply(JSON.stringify(LINE))));
    const result = await client(gateway).renderLine(REQUEST);

    expect(sentBody(gateway)).toMatchObject({
      model: "test/text",
      messages: [
        { role: "system", content: REQUEST.system },
        { role: "user", content: JSON.stringify(REQUEST.package) },
      ],
      provider: { require_parameters: true },
      response_format: {
        type: "json_schema",
        json_schema: {
          strict: true,
          schema: { required: ["fala", "gesto"], additionalProperties: false },
        },
      },
    });
    expect(result).toMatchObject({ ok: true, value: { line: LINE, usage: { costUsd: 0.0001 } } });
  });

  it("given invalid content with usage when calling chat then the billed cost stays in the record", async () => {
    const gateway = scriptedFetch(json(200, reply("a line outside the JSON contract")));
    const records: ModelCallRecord[] = [];
    await client(gateway, records).renderLine(REQUEST);

    expect(records).toMatchObject([
      { role: "textModel", costUsd: 0.0001, failure: { kind: "INVALID_RESPONSE" } },
    ]);
  });

  it("given a structured content refusal when calling chat then it surfaces as REFUSED", async () => {
    const wire = {
      ...reply(""),
      choices: [
        { finish_reason: "content_filter", message: { content: null, refusal: "recusado" } },
      ],
    };
    const result = await client(scriptedFetch(json(200, wire))).renderLine(REQUEST);

    expect(result).toMatchObject({ ok: false, error: { kind: "REFUSED" } });
  });

  it("given a key encoded inside assistant JSON when reading then the result and record redact it", async () => {
    const encoded = FAKE_KEY.replaceAll("-", "\\u002d");
    const gateway = scriptedFetch(json(200, reply(`{"fala":"${encoded}","gesto":""}`)));
    const records: ModelCallRecord[] = [];
    const result = await client(gateway, records).renderLine(REQUEST);

    expect(JSON.stringify({ result, records })).not.toContain(FAKE_KEY);
    expect(JSON.stringify({ result, records })).not.toContain(encoded);
  });
});
