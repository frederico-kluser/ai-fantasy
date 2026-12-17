import { describe, expect, it } from "vitest";

import { fakeGateway, INSTANT_IO, jsonResponse, type FakeGateway } from "../../test/som.ts";
import { FAKE_KEY, LOCAL_HOST, testApp } from "../../test/support.ts";
import { aiRoutes } from "../ai.ts";

const VALID = { fala: "Pode entrar.", gesto: "Abre a porta." };
const INVALID = { fala: "A porta ainda tem 3 trancas.", gesto: "" };
const COST = 0.0001;

const RENDER = {
  conversationId: "taverna-1",
  fact: 4,
  package: {
    premise: "Lia recebe Bento na taverna.",
    scene: { place: "taverna", time: "à noite", weather: "chuva" },
    speaker: {
      name: "Lia",
      age: "adulta",
      archetype: "anfitriã",
      register: "coloquial",
      traits: [],
      emotions: [],
      needs: [],
      signals: [],
    },
    listeners: [{ name: "Bento", bond: [], impression: [] }],
    act: {
      act: "cumprimento",
      tone: "caloroso",
      intensity: "moderada",
      topic: "amenidades",
      volume: "normal",
      outcome: null,
      lie: false,
    },
    knownFacts: [],
    recentLines: [],
    rules: ["Escreva em português do Brasil."],
  },
  knownNames: ["Lia", "Bento"],
  fallback: { act: "GREET", tone: "WARM", target: "Bento" },
  spentUsd: 0,
};

function reply(line: unknown) {
  return jsonResponse(200, {
    model: "test/text-resolved",
    choices: [{ finish_reason: "stop", message: { content: JSON.stringify(line) } }],
    usage: { prompt_tokens: 100, completion_tokens: 30, cost: COST },
  });
}

function textApp(gateway: FakeGateway, env: Record<string, string> = {}) {
  return testApp(
    { OPENROUTER_API_KEY: FAKE_KEY, ...env },
    { plugins: [aiRoutes({ ...INSTANT_IO, fetch: gateway.fetch })] },
  ).app;
}

async function postRender(app: ReturnType<typeof textApp>, body: unknown = RENDER) {
  return app.inject({
    method: "POST",
    url: "/api/text/render",
    headers: { host: LOCAL_HOST, "content-type": "application/json" },
    payload: JSON.stringify(body),
  });
}

describe("POST /api/text/render (ai-integration §5)", () => {
  it("given two invalid lines when rendering then it returns fallback with both charged attempts", async () => {
    const gateway = fakeGateway(reply(INVALID), reply(INVALID));
    const response = await postRender(textApp(gateway));

    expect(response.json<unknown>()).toMatchObject({
      outcome: "FALLBACK",
      reason: "MECHANICS",
      attempts: [{ costUsd: COST }, { costUsd: COST }],
      validation: [{ code: "MECHANICS" }, { code: "MECHANICS" }],
      costUsd: 2 * COST,
    });
  });

  it("given the first invalid line reaches the conversation ceiling when rendering then no retry is charged", async () => {
    const gateway = fakeGateway(reply(INVALID), reply(VALID));
    const response = await postRender(
      textApp(gateway, { AI_BUDGET_USD_PER_CONVERSATION: String(COST) }),
    );

    expect({ count: gateway.calls.length, body: response.json<unknown>() }).toMatchObject({
      count: 1,
      body: { outcome: "FALLBACK", reason: "BUDGET_EXCEEDED", budgetExceeded: true, costUsd: COST },
    });
  });

  it("given an identical package in the same conversation when rendering twice then the second shows a zero cost cache hit", async () => {
    const gateway = fakeGateway(reply(VALID));
    const app = textApp(gateway);
    await postRender(app);
    const response = await postRender(app, { ...RENDER, fact: 5 });

    expect({ count: gateway.calls.length, body: response.json<unknown>() }).toMatchObject({
      count: 1,
      body: { fact: 5, outcome: "MODEL", line: VALID, cached: true, attempts: [], costUsd: 0 },
    });
  });

  it("given a reference to an unrecorded previous event when rendering then it is flagged for evaluation", async () => {
    const gateway = fakeGateway(reply({ fala: "Bento, você fez isso de novo.", gesto: "" }));
    const response = await postRender(textApp(gateway));

    expect(response.json<unknown>()).toMatchObject({
      outcome: "MODEL",
      possibleInventedFact: true,
    });
  });
});
