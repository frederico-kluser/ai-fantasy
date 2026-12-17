import { DECISIONS_URL, type FetchLike } from "@ai-fantasy/ai/openrouter";
import { describe, expect, it, vi } from "vitest";

import { SOCIAL_DECISION_PROFILE } from "./config.ts";
import { Secret } from "./secret.ts";
import { buildSocialEvaluation, SOCIAL_EVAL_PATH } from "./social-evaluation.ts";

const TOKEN = "synthetic-evaluation-token";
const VALID_BODY = {
  model: SOCIAL_DECISION_PROFILE.model,
  state: { contexto: "Uma discussão na cozinha.", trecho: "A voz ficou tensa." },
  questions: {
    tensao: {
      type: "score",
      instructions: "Avalie a tensão observável.",
      criteria: [
        "Nenhuma",
        "Atenção",
        "Hesitação",
        "Tensão",
        "Discordância",
        "Insistência",
        "Hostilidade",
        "Intimidação",
        "Contato",
      ],
    },
  },
};
const VALID_REPLY = {
  model: "google/gemini-decision-2-20261215",
  answers: { tensao: { type: "score", score: 3, probabilities: { "3": 1 } } },
  provider: "Google",
  usage: { cost: 0.001, input_tokens: 600, output_tokens: 12 },
};

async function fixture(body: unknown = VALID_REPLY, maxCalls = 2) {
  const fetch = vi.fn<FetchLike>(() => Promise.resolve(Response.json(body)));
  const bridge = await buildSocialEvaluation({
    transport: { apiKey: new Secret("provider-test-placeholder"), timeoutMs: 300, fetch },
    accessToken: TOKEN,
    limits: { maxCalls, budgetUsd: 0.03, reserveUsd: 0.01 },
  });
  const send = (payload: object = VALID_BODY, authorization = `Bearer ${TOKEN}`) =>
    bridge.app.inject({
      method: "POST",
      url: SOCIAL_EVAL_PATH,
      headers: { authorization },
      payload,
    });
  return { ...bridge, fetch, send };
}

describe("pinned social evaluation", () => {
  it("given the social campaign when resolving the profile then the model and revision are explicit", () => {
    expect(SOCIAL_DECISION_PROFILE).toEqual({
      model: "google/gemini-decision-2",
      revisions: ["google/gemini-decision-2-20261215"],
    });
  });

  it("given an authorized evaluation when proxying then the score returns in the original wire scale", async () => {
    const { send, fetch, app } = await fixture();
    const response = await send();
    const json: unknown = response.json();
    await app.close();
    expect(json).toEqual(VALID_REPLY);
    expect(fetch.mock.calls[0]?.[0]).toBe(DECISIONS_URL);
  });

  it("given an alias when submitting a request then the bridge rejects it before any call", async () => {
    const { send, fetch, app } = await fixture();
    const response = await send({ ...VALID_BODY, model: "~google/gemini-decision-latest" });
    await app.close();
    expect(response.statusCode).toBe(400);
    expect(fetch).not.toHaveBeenCalled();
  });

  it("given an invalid token when submitting a request then no provider attempt is made", async () => {
    const { send, app, ledger } = await fixture();
    const response = await send(VALID_BODY, "Bearer invalid");
    await app.close();
    expect(response.statusCode).toBe(403);
    expect(ledger().calls).toBe(0);
  });

  it("given an unexpected revision when processing the response then the run stops", async () => {
    const { send, ledger, app } = await fixture({
      ...VALID_REPLY,
      model: "google/gemini-decision-1",
    });
    const first = await send();
    const second = await send();
    await app.close();
    expect([first.statusCode, second.statusCode, ledger().spentUsd]).toEqual([502, 402, 0.001]);
  });

  it("given an explicit refusal when processing a typed answer then the refusal is preserved", async () => {
    const expected = { ...VALID_REPLY, answers: { tensao: { type: "refusal" } } };
    const { send, app } = await fixture(expected);
    const response = await send();
    const json: unknown = response.json();
    await app.close();
    expect(json).toEqual(expected);
  });

  it("given the run call limit when requesting another evaluation then it returns budget exhausted", async () => {
    const { send, ledger, app } = await fixture(VALID_REPLY, 1);
    await send();
    const second = await send();
    await app.close();
    expect([second.statusCode, ledger()]).toEqual([
      402,
      { calls: 1, spentUsd: 0.001, uncertain: false },
    ]);
  });

  it("given two concurrent paid requests when the bridge handles them then both settle within the lot budget", async () => {
    const { send, ledger, fetch, app } = await fixture();
    const results = await Promise.all([send(), send()]);
    await app.close();
    expect(results.map((result) => result.statusCode)).toEqual([200, 200]);
    expect(fetch).toHaveBeenCalledTimes(2);
    expect(ledger()).toEqual({ calls: 2, spentUsd: 0.002, uncertain: false });
  });

  it("given repeated unauthorized requests when exceeding the rate limit then the bridge throttles them", async () => {
    const { send, app } = await fixture();
    const responses = await Promise.all(
      Array.from({ length: 61 }, () => send(VALID_BODY, "Bearer invalid")),
    );
    await app.close();
    expect(responses.map(({ statusCode }) => statusCode)).toContain(429);
  });
});
