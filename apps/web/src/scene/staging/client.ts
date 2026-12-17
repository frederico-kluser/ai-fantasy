/** Calls the local staging route and assembles the presentation to record. */
import {
  readyText,
  textRenderResultSchema,
  type TextRenderRecord,
  type TextRenderRequest,
  type TextRenderResult,
} from "@ai-fantasy/ai";

async function render(request: TextRenderRequest): Promise<TextRenderResult> {
  try {
    const response = await fetch("/api/text/render", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(request),
    });
    if (!response.ok) {
      return readyText(request, "SERVER_UNAVAILABLE");
    }
    const raw: unknown = await response.json();
    const result = textRenderResultSchema.safeParse(raw);
    return result.success && result.data.fact === request.fact
      ? result.data
      : readyText(request, "INVALID_RESPONSE");
  } catch {
    return readyText(request, "SERVER_UNAVAILABLE");
  }
}

/** A rendered or ready line with the time needed before the transcript can show it. */
export async function stageLine(request: TextRenderRequest): Promise<TextRenderRecord> {
  const started = performance.now();
  const rendered = await render(request);
  return {
    ...rendered,
    kind: "TEXT_RENDER",
    package: request.package,
    displayLatencyMs: Math.round(performance.now() - started),
  };
}
