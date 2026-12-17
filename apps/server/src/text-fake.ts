/** The non-network chat completion used by AI_MODE=fake. */
import type { FetchLike } from "@ai-fantasy/ai/openrouter";

/** The model id identifying fake text calls in the presentation record. */
export const TEST_MODE_TEXT_MODEL = "test/text-model";

/** A recognizable deterministic line and gesture for integration and browser tests. */
export const testModeTextFetch: FetchLike = () =>
  Promise.resolve(
    Response.json({
      model: TEST_MODE_TEXT_MODEL,
      choices: [
        {
          finish_reason: "stop",
          message: {
            content: JSON.stringify({ fala: "Estou ouvindo.", gesto: "Inclina a cabeça." }),
          },
        },
      ],
      usage: { prompt_tokens: 20, completion_tokens: 12, cost: 0 },
    }),
  );
