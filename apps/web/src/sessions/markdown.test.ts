import { describe, expect, it } from "vitest";

import { transcriptMarkdown } from "./markdown.ts";

describe("transcript export", () => {
  it("given ordered transcript entries when exporting then each speaker, line and gesture keeps its place", () => {
    const markdown = transcriptMarkdown([
      { id: "act-1", step: 1, tick: 0, speaker: "Ana", fala: "Olá.", gesto: "Assente." },
      { id: "act-2", step: 2, tick: 1, speaker: "Bruno", fala: "Certo.", gesto: "Sorri." },
    ]);

    expect(markdown).toBe(
      "# Transcrição\n\n## Ana · 00:00\n\nOlá.\n\n*Assente.*\n\n## Bruno · 00:05\n\nCerto.\n\n*Sorri.*\n",
    );
  });
});
