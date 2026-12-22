/** Optional browser shortcut and route lifetime. The server is authoritative. */
import { useEffect, useRef, useState } from "react";
import { z } from "zod";

import { browserStorage } from "../app/theme.ts";
import { browserPort, createVillageClient, initialStatus, type VillageStatus } from "./client.ts";
import { campaignId, type VillageCommand, type VillageView } from "./protocol.ts";

const KEY = "ai-fantasy.village.last";
const shortcut = z.strictObject({
  campaign: campaignId,
  revision: z.int().positive(),
  date: z.string().regex(/^\d{2}\/\d{2}\/\d{4}$/),
});

export type LastVillage = z.infer<typeof shortcut>;

function readLast(): LastVillage | null {
  try {
    const raw = browserStorage()?.getItem(KEY);
    const parsed = shortcut.safeParse(JSON.parse(raw ?? "null"));
    return parsed.success ? parsed.data : null;
  } catch {
    return null;
  }
}

function writeLast({ campaign, date, revision }: VillageView): LastVillage {
  const latest = { campaign, date, revision };
  try {
    browserStorage()?.setItem(KEY, JSON.stringify(latest));
  } catch {
    // Reopening by the visible numeric campaign code remains possible.
  }
  return latest;
}

/** Create the dedicated worker on first use. Leaving this route never closes a scene. */
export function useVillage() {
  const [status, setStatus] = useState(initialStatus);
  const [last, setLast] = useState(readLast);
  const worker = useRef<ReturnType<typeof createVillageClient> | null>(null);
  useEffect(() => () => worker.current?.close(), []);
  function update(next: VillageStatus) {
    if (next.view && next.phase !== "FAILED") setLast(writeLast(next.view));
    setStatus(next);
  }
  function send(command: VillageCommand) {
    try {
      worker.current ??= createVillageClient(browserPort(), update);
      worker.current.send(command);
    } catch {
      setStatus({ ...status, phase: "FAILED", error: "WORKER" });
    }
  }
  function back() {
    worker.current?.close();
    worker.current = null;
    setStatus(initialStatus);
  }
  const stop = (intent: "PAUSE" | "CANCEL") => worker.current?.stop(intent);
  const busy = ["CREATING", "OPENING", "RUNNING", "CANCELLING", "PAUSING"].includes(status.phase);
  return { status, last, send, back, stop, busy };
}

export type VillageControls = ReturnType<typeof useVillage>;
