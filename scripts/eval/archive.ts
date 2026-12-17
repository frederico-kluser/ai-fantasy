/** Saves played evaluation scenes using the ordinary campaign and slice API. */
import { serializeSessionLog, type Session } from "@ai-fantasy/engine";

import { sendLocal, type LocalRequest } from "./local.ts";
import type { PlayedSlice } from "./run.ts";
import type { GoldenScene } from "./scenes.ts";
import { sceneIdentities } from "./text.ts";

function textOf(scene: GoldenScene, session: Session): string {
  const presentation = {
    formatVersion: 1,
    cast: sceneIdentities(scene),
    premise: scene.premise,
    transcript: [],
  };
  const log = { ...session.log, header: { ...session.log.header, presentation } };
  return serializeSessionLog(log);
}

/** Writes one campaign container and a replayable JSONL for each played slice. */
export async function saveEvaluation(
  send: LocalRequest,
  scene: GoldenScene,
  campaignId: string,
  slices: readonly PlayedSlice[],
): Promise<void> {
  const address = `/api/sessions/campaigns/${campaignId}` as const;
  await sendLocal(send, address, {
    method: "PUT",
    type: "application/json",
    body: JSON.stringify({ formatVersion: 1, title: scene.title, state: null }),
  });
  for (const [index, { session }] of slices.entries()) {
    await sendLocal(send, `${address}/slices/${String(index + 1)}`, {
      method: "PUT",
      type: "application/x-ndjson",
      body: textOf(scene, session),
    });
  }
}
