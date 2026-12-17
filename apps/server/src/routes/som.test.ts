import { describe, expect, it } from "vitest";

import { capturedLog, FAKE_KEY, testApp } from "../../test/support.ts";
import {
  decisionsReply,
  fakeGateway,
  greeting,
  INSTANT_IO,
  jsonResponse,
  PLAYER_LINE,
  postPlayerLine,
  wireChoice,
  type FakeGateway,
} from "../../test/som.ts";
import { aiRoutes } from "../ai.ts";

/** An app with the AI routes over `gateway`, the fake key and `env`. */
function somApp(gateway: FakeGateway, env: Record<string, string> = {}) {
  return testApp(
    { OPENROUTER_API_KEY: FAKE_KEY, ...env },
    { plugins: [aiRoutes({ ...INSTANT_IO, fetch: gateway.fetch })] },
  ).app;
}

describe("POST /api/som/player-line: reading (ai-integration §4, dialogue-acts §11)", () => {
  it("given a confident reading when posting a player line then the validated reading comes back with its confidence", async () => {
    const gateway = fakeGateway(jsonResponse(200, decisionsReply()));

    const response = await postPlayerLine(somApp(gateway));

    expect({ status: response.statusCode, body: response.json<unknown>() }).toMatchObject({
      status: 200,
      body: {
        outcome: "READ",
        reading: {
          act: "GREET",
          candidate: { act: "GREET", tone: "WARM", targets: [4], intensity: 2500 },
          confidence: 9200,
          needsConfirmation: false,
          gaps: [],
        },
        record: { role: "systemOne", status: 200, attempts: 1, costUsd: 0.00006 },
      },
    });
  });

  it.each([
    ["char_4", { act: "APPROACH", gaps: [] }],
    ["NOBODY", { act: "MOVE", gaps: ["DESTINATION"], needsConfirmation: true }],
  ])("given a MOVE with target %s when posting then the reading is %j", async (target, reading) => {
    const answers = greeting({
      act: wireChoice("MOVE"),
      target: wireChoice(target),
      topicType: wireChoice("SMALL_TALK"),
    });
    const gateway = fakeGateway(jsonResponse(200, decisionsReply(answers)));

    const response = await postPlayerLine(somApp(gateway));

    expect(response.json<unknown>()).toMatchObject({ outcome: "READ", reading });
  });
});

describe("POST /api/som/player-line: failures lead to the menu (ai-integration §4.2 and §4.5)", () => {
  it("given a SOM that keeps failing when posting then the answer says to use the menu and carries no act", async () => {
    const unavailable = { error: { code: 503, message: "overloaded" } };
    const gateway = fakeGateway(
      jsonResponse(503, unavailable),
      jsonResponse(503, unavailable),
      jsonResponse(503, unavailable),
    );

    const response = await postPlayerLine(somApp(gateway));
    const body = response.json<Record<string, unknown>>();

    expect({
      fields: Object.keys(body),
      failure: body["failure"],
      message: body["message"],
    }).toStrictEqual({
      fields: ["outcome", "failure", "message", "record"],
      failure: { kind: "HTTP_RETRIES_EXHAUSTED", status: 503, attempts: 3 },
      message: "O SOM está indisponível agora. Escolha o ato no menu.",
    });
  });

  it("given answers with an option that was not offered when posting then the answer says to use the menu", async () => {
    const answers = greeting({ act: wireChoice("DANCE") });
    const gateway = fakeGateway(jsonResponse(200, decisionsReply(answers)));

    const response = await postPlayerLine(somApp(gateway));

    expect(response.json<unknown>()).toMatchObject({
      outcome: "MENU",
      failure: { kind: "INVALID_ANSWERS", error: { code: "UNKNOWN_OPTION", question: "act" } },
      message: "A leitura do SOM não passou na validação. Escolha o ato no menu.",
    });
  });
});

describe("POST /api/som/player-line: the key (ADR 0015, testing-strategy §9)", () => {
  it("given a gateway that echoes the key when posting then neither the answer nor the log contains it", async () => {
    const gateway = fakeGateway(
      jsonResponse(401, { error: { code: 401, message: `Invalid key ${FAKE_KEY}` } }),
    );
    const log = capturedLog();
    const { app } = testApp(
      { OPENROUTER_API_KEY: FAKE_KEY, LOG_LEVEL: "trace" },
      { plugins: [aiRoutes({ ...INSTANT_IO, fetch: gateway.fetch })], logger: log },
    );

    const response = await postPlayerLine(app);

    expect({
      keySent: new Headers(gateway.calls[0]?.init.headers).get("authorization"),
      inAnswer: response.body.includes(FAKE_KEY),
      inLog: log.lines.some((line) => line.includes(FAKE_KEY)),
    }).toEqual({ keySent: `Bearer ${FAKE_KEY}`, inAnswer: false, inLog: false });
  });

  it("given no key when posting then the route refuses with 503 and no request leaves", async () => {
    const gateway = fakeGateway(jsonResponse(200, decisionsReply()));
    const { app } = testApp({}, { plugins: [aiRoutes({ ...INSTANT_IO, fetch: gateway.fetch })] });

    const response = await postPlayerLine(app);

    expect({
      status: response.statusCode,
      code: response.json<{ error: { code: string } }>().error.code,
      requests: gateway.calls.length,
    }).toEqual({ status: 503, code: "AI_KEY_MISSING", requests: 0 });
  });
});

describe("POST /api/som/player-line: the body (development-rules §4)", () => {
  it("given a body without the line when posting then it is refused with 400 before any call", async () => {
    const gateway = fakeGateway(jsonResponse(200, decisionsReply()));

    const response = await postPlayerLine(somApp(gateway), { ...PLAYER_LINE, line: undefined });

    expect({
      status: response.statusCode,
      code: response.json<{ error: { code: string } }>().error.code,
      requests: gateway.calls.length,
    }).toEqual({ status: 400, code: "INVALID_BODY", requests: 0 });
  });
});

describe("POST /api/som/player-line: the test mode (overview §5.5, testing-strategy §10)", () => {
  it.each([
    ["Bom dia, Otávio!", { confidence: 9000, needsConfirmation: false }],
    ["Será que vai chover?", { confidence: 5500, needsConfirmation: true }],
  ])(
    "given AI_MODE=fake when posting %j then it reads as %j with no key and no network",
    async (line, reading) => {
      const gateway = fakeGateway();
      const { app } = testApp(
        { AI_MODE: "fake" },
        { plugins: [aiRoutes({ ...INSTANT_IO, fetch: gateway.fetch })] },
      );

      const response = await postPlayerLine(app, { ...PLAYER_LINE, line });

      expect({ body: response.json<unknown>(), requests: gateway.calls.length }).toMatchObject({
        body: { outcome: "READ", reading: { act: "GREET", ...reading, gaps: [] } },
        requests: 0,
      });
    },
  );
});
