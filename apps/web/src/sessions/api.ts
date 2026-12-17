/** Same-origin persistence through the local server's existing session routes. */
import { err, ok } from "@ai-fantasy/engine";
import { z } from "zod";

import type { EngineAnswer } from "../engine/client.ts";
import type { SceneResult } from "../engine/session-protocol.ts";

const ROOT = "/api/sessions/campaigns";
const idSchema = z.string().regex(/^[a-z0-9][a-z0-9-]{0,63}$/);
const listingSchema = z.object({
  campaigns: z.array(z.object({ id: idSchema, sliceIds: z.array(idSchema) })),
});
const docSchema = z.object({ formatVersion: z.int().min(1), title: z.string().optional() });
const errorSchema = z.object({ error: z.object({ message: z.string() }) });

/** The address of a live or loaded fatia and the title of its campaign. */
export interface SceneLocation {
  readonly campaign: string;
  readonly slice: string;
  readonly title: string;
  readonly saved: boolean;
}

/** One campaign on the sessions screen. */
export interface CampaignListing {
  readonly id: string;
  readonly sliceIds: readonly string[];
  readonly title: string;
}

/** The worker's checked archive before it goes to disk. */
export type SceneArchive = Extract<SceneResult, { kind: "archived" }>;

/** A new campaign has a stable id even when its first save needs a retry. */
export function newLocation(): SceneLocation {
  return { campaign: crypto.randomUUID(), slice: "1", title: "Campanha da cena", saved: false };
}

function campaignUrl(id: string): string {
  return `${ROOT}/${encodeURIComponent(id)}`;
}

function sliceUrl({ campaign, slice }: SceneLocation): string {
  return `${campaignUrl(campaign)}/slices/${encodeURIComponent(slice)}`;
}

/** A persistence failure in the same result style as a worker refusal. */
export function sessionProblem<T>(message: string): EngineAnswer<T> {
  return err({ code: "SESSION_REJECTED", problems: [{ path: "", message }] });
}

async function request(url: string, init?: RequestInit): Promise<EngineAnswer<Response>> {
  try {
    const response = await fetch(url, init);
    if (response.ok) {
      return ok(response);
    }
    const json: unknown = await response.json().catch(() => null);
    const message = errorSchema.safeParse(json).data?.error.message;
    return sessionProblem(message ?? `O servidor recusou o pedido (${String(response.status)}).`);
  } catch {
    return sessionProblem("O servidor local não respondeu.");
  }
}

async function readJson<T>(url: string, schema: z.ZodType<T>): Promise<EngineAnswer<T>> {
  const response = await request(url);
  if (!response.ok) {
    return response;
  }
  const body: unknown = await response.value.json().catch(() => null);
  const parsed = schema.safeParse(body);
  return parsed.success
    ? ok(parsed.data)
    : sessionProblem("O servidor devolveu uma lista de sessões inválida.");
}

/** Lists saved slices with campaign names, using the id for older campaign documents. */
export async function listCampaigns(): Promise<EngineAnswer<CampaignListing[]>> {
  const listed = await readJson(ROOT, listingSchema);
  if (!listed.ok) {
    return listed;
  }
  const campaigns = await Promise.all(
    listed.value.campaigns.map(async (campaign) => {
      const doc = await readJson(campaignUrl(campaign.id), docSchema);
      return { ...campaign, title: doc.ok ? (doc.value.title ?? campaign.id) : campaign.id };
    }),
  );
  return ok(campaigns);
}

/** Loads the JSONL as returned by the server, for validation by the worker. */
export async function readSlice(location: SceneLocation): Promise<EngineAnswer<string>> {
  const response = await request(sliceUrl(location));
  if (!response.ok) {
    return response;
  }
  try {
    return ok(await response.value.text());
  } catch {
    return sessionProblem("A gravação não pôde ser lida por inteiro.");
  }
}

function write(type: string, body: string): RequestInit {
  return { method: "PUT", headers: { "Content-Type": type }, body };
}

async function writeCampaign(location: SceneLocation, archive: SceneArchive) {
  const doc = { formatVersion: 1, title: location.title, state: archive.campaign };
  return request(campaignUrl(location.campaign), write("application/json", JSON.stringify(doc)));
}

/** Saves the campaign container first, then the complete archive in one slice write. */
export async function writeSlice(
  location: SceneLocation,
  archive: SceneArchive,
): Promise<EngineAnswer<SceneLocation>> {
  if (!location.saved) {
    const campaign = await writeCampaign(location, archive);
    if (!campaign.ok) {
      return campaign;
    }
  }
  const written = await request(sliceUrl(location), write("application/x-ndjson", archive.text));
  if (!written.ok) {
    return written;
  }
  if (location.saved && archive.campaign !== null) {
    const snapshot = await writeCampaign(location, archive);
    if (!snapshot.ok) {
      return snapshot;
    }
  }
  return ok({ ...location, saved: true });
}

/** Gives a branch a distinct address in the same campaign. */
export function branchLocation(location: SceneLocation): SceneLocation {
  const base = location.slice.split("-")[0] ?? location.slice;
  return { ...location, slice: `${base}-b-${crypto.randomUUID().slice(0, 8)}`, saved: true };
}

/** Advances the slice number without consuming a different branch's filename. */
export function nextLocation(
  location: SceneLocation,
  slice: number,
  existing: readonly string[],
): SceneLocation {
  const suffix = location.slice.replace(/^\d+/, "");
  const next = { ...location, slice: `${String(slice)}${suffix}`, saved: true };
  return existing.includes(next.slice) ? branchLocation(next) : next;
}
