import { describe, expect, it } from "vitest";

import { buildPlayerLineCall } from "../prompts/player-line.ts";
import { PROMPT_VERSION } from "../prompts/version.ts";
import { readPlayerLine } from "../system-one.ts";
import type { ModelCallRecord } from "../record.ts";
import { playerLineInput, presets } from "../../test/fixtures.ts";
import {
  abortingFetch,
  clock,
  decisionsReply,
  FAKE_API_KEY,
  FAKE_KEY,
  firedDeadline,
  INSTANT,
  json,
  scriptedFetch,
  sentBody,
  sentHeaders,
  sentText,
  type ScriptedFetch,
} from "../../test/openrouter.ts";
import { createDecisionsClient, DECISIONS_URL } from "./decisions.ts";

const MODEL = "typesafe/jev-1.14";

function client(gateway: ScriptedFetch, onRecord?: (record: ModelCallRecord) => void) {
  return createDecisionsClient({
    apiKey: FAKE_API_KEY,
    model: MODEL,
    timeoutMs: 15_000,
    ...INSTANT,
    fetch: gateway.fetch,
    onRecord,
  });
}

describe("decisions adapter: request (ai-integration §4.1)", () => {
  it("given a fake fetch when reading a player line then the request body follows the contract", async () => {
    const gateway = scriptedFetch(json(200, decisionsReply()));
    const input = playerLineInput({ sessionId: "session-7" });
    const call = buildPlayerLineCall(input, presets());

    await readPlayerLine(client(gateway), input, presets());

    expect({ url: gateway.calls[0]?.url, body: sentBody(gateway) }).toStrictEqual({
      url: DECISIONS_URL,
      body: { model: MODEL, state: call.state, questions: call.questions, session_id: "session-7" },
    });
  });

  it("given a call when sending then the key goes only in the Authorization header", async () => {
    const gateway = scriptedFetch(json(200, decisionsReply()));

    await readPlayerLine(client(gateway), playerLineInput(), presets());

    expect({
      method: gateway.calls[0]?.init.method,
      authorization: sentHeaders(gateway).get("authorization"),
      contentType: sentHeaders(gateway).get("content-type"),
      bodyHasKey: sentText(gateway).includes(FAKE_KEY),
    }).toEqual({
      method: "POST",
      authorization: `Bearer ${FAKE_KEY}`,
      contentType: "application/json",
      bodyHasKey: false,
    });
  });
});

describe("decisions adapter: reply (ai-integration §4.2)", () => {
  it("given a wire reply when deciding then the score comes back on the 2..10 ruler without the legend", async () => {
    const gateway = scriptedFetch(json(200, decisionsReply()));
    const call = buildPlayerLineCall(playerLineInput(), presets());

    const reply = await client(gateway).decide(call);

    expect(reply).toMatchObject({
      ok: true,
      value: {
        answers: {
          intensity: { type: "score", score: 3.5, probabilities: { "3": 0.5, "4": 0.5 } },
        },
        usage: {
          model: "typesafe/jev-1.14-20261014",
          inputTokens: 1500,
          outputTokens: 120,
          costUsd: 0.000068,
        },
      },
    });
  });

  it("given a wire reply when reading a player line then the answers pass the closed validation", async () => {
    const gateway = scriptedFetch(json(200, decisionsReply()));

    const result = await readPlayerLine(client(gateway), playerLineInput(), presets());

    expect(result).toMatchObject({
      ok: true,
      value: { reading: { act: "GREET", confidence: 9200, needsConfirmation: false } },
    });
  });
});

describe("decisions adapter: errors (ai-integration §4.5)", () => {
  it("given a 429 then a 200 when calling then the adapter retries once and succeeds", async () => {
    const gateway = scriptedFetch(
      json(429, { error: { code: 429, message: "Rate limit exceeded" } }, { "retry-after": "1" }),
      json(200, decisionsReply()),
    );

    const result = await readPlayerLine(client(gateway), playerLineInput(), presets());

    expect({ ok: result.ok, requests: gateway.calls.length }).toEqual({ ok: true, requests: 2 });
  });

  it("given an HTTP 200 with an error field when calling then it is a failure", async () => {
    const gateway = scriptedFetch(
      json(200, { error: { code: 502, message: "Provider returned error" } }),
      json(200, decisionsReply()),
    );

    const result = await readPlayerLine(client(gateway), playerLineInput(), presets());

    expect({ result, requests: gateway.calls.length }).toEqual({
      result: {
        ok: false,
        error: {
          kind: "INVALID_RESPONSE",
          message: "HTTP 200 with an error: Provider returned error",
        },
      },
      requests: 1,
    });
  });

  it("given an unrecognized error field with usable answers when calling then rejects the reply", async () => {
    const gateway = scriptedFetch(json(200, { ...decisionsReply(), error: null }));

    const result = await readPlayerLine(client(gateway), playerLineInput(), presets());

    expect(result).toMatchObject({ ok: false, error: { kind: "INVALID_RESPONSE" } });
  });

  it("given a provider refusal with a retryable status when calling then refuses once", async () => {
    const gateway = scriptedFetch(
      json(503, {
        error: { message: "Refused", metadata: { error_type: "content_policy_violation" } },
      }),
      json(200, decisionsReply()),
    );

    const result = await readPlayerLine(client(gateway), playerLineInput(), presets());

    expect({ result, requests: gateway.calls.length }).toEqual({
      result: { ok: false, error: { kind: "REFUSED", message: "Refused" } },
      requests: 1,
    });
  });

  it("given a deadline that fires when calling then it is a timeout", async () => {
    const slow = createDecisionsClient({
      apiKey: FAKE_API_KEY,
      model: MODEL,
      timeoutMs: 15_000,
      ...INSTANT,
      deadline: firedDeadline,
      fetch: abortingFetch,
    });

    const result = await readPlayerLine(slow, playerLineInput(), presets());

    expect(result).toEqual({ ok: false, error: { kind: "TIMEOUT" } });
  });
});

describe("decisions adapter: record (ai-integration §6)", () => {
  it("given a call when it ends then the record holds the model resolved, the cost, the time and the exchange", async () => {
    const records: ModelCallRecord[] = [];
    const gateway = scriptedFetch(json(200, decisionsReply()));
    const timed = createDecisionsClient({
      apiKey: FAKE_API_KEY,
      model: MODEL,
      timeoutMs: 15_000,
      ...INSTANT,
      now: clock(1000, 1420),
      fetch: gateway.fetch,
      onRecord: (record) => records.push(record),
    });

    await readPlayerLine(timed, playerLineInput(), presets());

    expect(records).toStrictEqual([
      {
        role: "systemOne",
        model: MODEL,
        modelResolved: "typesafe/jev-1.14-20261014",
        promptVersion: PROMPT_VERSION,
        request: sentBody(gateway),
        response: decisionsReply(),
        status: 200,
        attempts: 1,
        latencyMs: 420,
        costUsd: 0.000068,
        inputTokens: 1500,
        outputTokens: 120,
        failure: null,
      },
    ]);
  });

  it("given a gateway that echoes the key when the call fails then neither the failure nor the record holds the key", async () => {
    const records: ModelCallRecord[] = [];
    const gateway = scriptedFetch(json(401, { error: { message: `Invalid key ${FAKE_KEY}` } }));

    const result = await readPlayerLine(
      client(gateway, (record) => records.push(record)),
      playerLineInput(),
      presets(),
    );

    expect(JSON.stringify({ result, records }).includes(FAKE_KEY)).toBe(false);
  });

  it("given a JSON-encoded key echoed by the gateway when recording then redacts the decoded value", async () => {
    const records: ModelCallRecord[] = [];
    const encodedKey = FAKE_KEY.replace("s", "\\u0073");
    const gateway = scriptedFetch(
      new Response(`{"error":{"message":"Invalid key ${encodedKey}"}}`, { status: 401 }),
    );

    const result = await readPlayerLine(
      client(gateway, (record) => records.push(record)),
      playerLineInput(),
      presets(),
    );

    expect(JSON.stringify({ result, records })).not.toContain(FAKE_KEY);
  });
});
