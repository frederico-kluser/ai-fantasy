import { expect, it } from "vitest";

import { LOCAL_HOST, testApp } from "../test/support.ts";
import { evaluationRoutes } from "./evaluation-routes.ts";

it("given the standard benchmark when requesting evaluation timing then the measured values are returned", async () => {
  const benchmark = { characters: 8, steps: 200, meanMs: 9, p95Ms: 14 };
  const { app } = testApp({}, { plugins: [evaluationRoutes(() => benchmark)] });

  const response = await app.inject({
    method: "POST",
    url: "/api/evaluation/benchmark",
    headers: { host: LOCAL_HOST },
  });

  expect({ status: response.statusCode, timing: response.json<unknown>() }).toEqual({
    status: 200,
    timing: benchmark,
  });
});
