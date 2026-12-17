import type { JSX } from "react";

import type { TranscriptEntry } from "../scene/transcript.ts";
import { downloadTranscript } from "./markdown.ts";

/** Downloads the transcript visible on the page. */
export function TranscriptDownload({
  lines,
}: {
  readonly lines: readonly TranscriptEntry[];
}): JSX.Element {
  return (
    <button
      type="button"
      onClick={() => {
        downloadTranscript(lines);
      }}
    >
      Baixar transcrição em Markdown
    </button>
  );
}
