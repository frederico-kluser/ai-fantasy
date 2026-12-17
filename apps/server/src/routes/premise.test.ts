import type { FastifyInstance } from "fastify";
import { describe, expect, it } from "vitest";

import { fakeGateway, INSTANT_IO } from "../../test/som.ts";
import { LOCAL_HOST, testApp } from "../../test/support.ts";
import { aiRoutes } from "../ai.ts";

const REQUEST = {
  premise: "Uma taverna num dia de chuva.",
  characterLines: ["Eu sou Lia: estudiosa", "Bento: comerciante"],
  castSeed: 7,
};

function postPremise(app: FastifyInstance) {
  return app.inject({
    method: "POST",
    url: "/api/som/premise",
    headers: { host: LOCAL_HOST },
    payload: REQUEST,
  });
}

describe("POST /api/som/premise", () => {
  it("given fake mode when posting a premise then the draft comes back with each call recorded", async () => {
    const { app } = testApp({ AI_MODE: "fake" }, { plugins: [aiRoutes(INSTANT_IO)] });

    const response = await postPremise(app);

    expect({ status: response.statusCode, body: response.json<unknown>() }).toMatchObject({
      status: 200,
      body: {
        outcome: "DRAFT",
        draft: {
          weather: "rain",
          player: 0,
          cast: {
            characters: [
              { identity: { name: "Lia" }, dominantDrives: [], association: null },
              { identity: { name: "Bento" }, dominantDrives: [], association: null },
            ],
            bonds: [{ archetype: "acquaintances", events: [] }],
          },
          lowConfidence: [{ id: "weather", confidence: 6000 }],
        },
        records: [{ role: "systemOne" }, { role: "systemOne" }, { role: "systemOne" }],
      },
    });
  });

  it("given a server without a key when posting a premise then it offers manual mode before calling", async () => {
    const gateway = fakeGateway();
    const { app } = testApp({}, { plugins: [aiRoutes({ ...INSTANT_IO, fetch: gateway.fetch })] });

    const response = await postPremise(app);

    expect({
      status: response.statusCode,
      body: response.json<unknown>(),
      calls: gateway.calls.length,
    }).toMatchObject({ status: 503, body: { error: { code: "AI_KEY_MISSING" } }, calls: 0 });
  });
});
