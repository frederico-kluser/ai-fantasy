import type { JsonValue } from "@ai-fantasy/ai";
import { recordAiCall, type Session } from "@ai-fantasy/engine";
import { z } from "zod";

/** Presentation carried into a scene after the draft is accepted. */
export interface SceneLaunchOptions {
  readonly premise?: string | undefined;
  readonly systemOneCalls?: readonly Readonly<Record<string, JsonValue>>[] | undefined;
}

/** Validates the optional presentation in an engine-worker request. */
export const sceneLaunchOptionsSchema: z.ZodType<SceneLaunchOptions> = z.strictObject({
  premise: z.string().optional(),
  systemOneCalls: z.array(z.record(z.string(), z.json())).optional(),
});

/** Attaches the draft's SOM calls to the new session's step zero. */
export function recordSetupCalls(
  session: Session,
  options: SceneLaunchOptions | undefined,
): Session {
  return (options?.systemOneCalls ?? []).reduce(
    (current, call) => recordAiCall(current, "systemOne", call),
    session,
  );
}
