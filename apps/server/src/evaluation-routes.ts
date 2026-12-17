/** Runs the standard engine benchmark on request from the local evaluation panel. */
import { runBenchmark, type BenchResult } from "@ai-fantasy/engine/bench";
import type { FastifyPluginCallback } from "fastify";

import type { ServerPlugin, ServerPluginOptions } from "./server.ts";

type Timing = Pick<BenchResult, "characters" | "steps" | "meanMs" | "p95Ms">;

function standardTiming(): Timing {
  const { characters, steps, meanMs, p95Ms } = runBenchmark();
  return { characters, steps, meanMs, p95Ms };
}

/** The local evaluation endpoint, using the same scene and measurement as npm run bench. */
export function evaluationRoutes(measure = standardTiming): ServerPlugin {
  const plugin: FastifyPluginCallback<ServerPluginOptions> = (app, _options, done) => {
    app.post("/api/evaluation/benchmark", () => measure());
    done();
  };
  return plugin;
}
