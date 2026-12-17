import { useEffect, useRef, type JSX } from "react";

import { elapsedAt, type TranscriptEntry } from "./transcript.ts";

function Line({ line }: { readonly line: TranscriptEntry }): JSX.Element {
  return (
    <li>
      <time>{elapsedAt(line.tick)}</time>
      {line.speaker === null ? null : <strong>{line.speaker}</strong>}
      {line.fala === "" ? null : <p>{line.fala}</p>}
      {line.gesto === "" ? null : <p className="scene-gesture">{line.gesto}</p>}
    </li>
  );
}

/** Acts and gestures in their recorded order. */
export function SceneTranscript({
  lines,
}: {
  readonly lines: readonly TranscriptEntry[];
}): JSX.Element {
  const list = useRef<HTMLOListElement>(null);
  const count = lines.length;
  useEffect(() => {
    if (list.current !== null) {
      list.current.scrollTop = list.current.scrollHeight;
    }
  }, [count]);
  return (
    <section aria-labelledby="transcript-heading">
      <h3 id="transcript-heading">Transcrição</h3>
      {count === 0 ? <p className="hint">A conversa começa quando a cena avançar.</p> : null}
      <ol ref={list} aria-label="Transcrição" className="scene-transcript">
        {lines.map((line) => (
          <Line key={line.id} line={line} />
        ))}
      </ol>
    </section>
  );
}
