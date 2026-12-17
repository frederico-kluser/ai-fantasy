/** Markdown presentation of an already rendered transcript. */
import { elapsedAt, type TranscriptEntry } from "../scene/transcript.ts";

function textInMarkdown(text: string): string {
  return text.replaceAll(/[\\`*_{}[\]<>#|]/g, "\\$&").replaceAll(/\r?\n/g, " ");
}

function section({ speaker, tick, fala, gesto }: TranscriptEntry): string {
  const title = `## ${textInMarkdown(speaker ?? "Cena")} · ${elapsedAt(tick)}`;
  const speech = fala === "" ? [] : [textInMarkdown(fala)];
  const action = gesto === "" ? [] : [`*${textInMarkdown(gesto)}*`];
  return [title, ...speech, ...action].join("\n\n");
}

/** Keeps the speakers, lines and gestures in their original order. */
export function transcriptMarkdown(lines: readonly TranscriptEntry[]): string {
  return ["# Transcrição", ...lines.map(section)].join("\n\n") + "\n";
}

/** Downloads the currently displayed transcript as a local Markdown file. */
export function downloadTranscript(lines: readonly TranscriptEntry[]): void {
  const blob = new Blob([transcriptMarkdown(lines)], { type: "text/markdown; charset=utf-8" });
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = "transcricao.md";
  link.click();
  window.setTimeout(() => {
    URL.revokeObjectURL(url);
  }, 0);
}
