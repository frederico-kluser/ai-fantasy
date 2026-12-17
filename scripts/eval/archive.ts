/** Saves played evaluation scenes using the ordinary campaign and slice API. */
import { serializeSessionLog, type Session } from "@ai-fantasy/engine";

import { withPresentation } from "../../apps/web/src/engine/session-operations.ts";
import { continuingSetup, presentationAt } from "../../apps/web/src/engine/session-presentation.ts";
import { sendLocal, type LocalRequest } from "./local.ts";
import type { PlayedSlice } from "./run.ts";
import { fixturePresentation, type GoldenScene } from "./scenes.ts";

function textOf(scene: GoldenScene, session: Session): string {
  const opened = withPresentation(session, fixturePresentation(scene));
  const display = presentationAt(opened.log, opened.steps);
  return serializeSessionLog(withPresentation(opened, display).log);
}

/** Writes one campaign container and a replayable JSONL for each played slice. */
export async function saveEvaluation(
  send: LocalRequest,
  scene: GoldenScene,
  campaignId: string,
  slices: readonly PlayedSlice[],
): Promise<void> {
  const address = `/api/sessions/campaigns/${campaignId}` as const;
  const latest = slices.at(-1)?.session.log.header;
  const state = latest === undefined ? null : (continuingSetup(latest)?.campaign ?? null);
  await sendLocal(send, address, {
    method: "PUT",
    type: "application/json",
    body: JSON.stringify({ formatVersion: 1, title: scene.title, state }),
  });
  for (const [index, { session }] of slices.entries()) {
    await sendLocal(send, `${address}/slices/${String(index + 1)}`, {
      method: "PUT",
      type: "application/x-ndjson",
      body: textOf(scene, session),
    });
  }
}
