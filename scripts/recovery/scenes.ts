/** WEB-03 and BASE-02 sessions. Raw JSONL survives; only symbolic inputs are replayed. */
import { isDeepStrictEqual } from "node:util";
import {
  advanceSession,
  campaignSchema,
  continuationSetupSchema,
  createDrawer,
  ENGINE_VERSION,
  err,
  hashState,
  loadPresets,
  ok,
  parseSessionLog,
  PRESETS_VERSION,
  sceneHash,
  SESSION_FORMAT_VERSION,
  startSession,
  startSliceSession,
  STREAMS,
  type LogEntry,
  type Presets,
  type Session,
  type SessionLog,
} from "@ai-fantasy/engine";
import { z } from "zod";
import { sessionId, validateSlice } from "../../apps/server/src/session-format.ts";
import { scenePresentationSchema } from "../../apps/web/src/engine/session-protocol.ts";
import { names, type InventoryReader } from "./files.ts";
import type { Answer, SceneProof } from "./model.ts";

const wrapper = z.strictObject({
  formatVersion: z.literal(1),
  title: z.string().optional(),
  state: campaignSchema.nullable().optional(),
});
const current = z.looseObject({
  formatVersion: z.literal(SESSION_FORMAT_VERSION),
  engineVersion: z.literal(ENGINE_VERSION),
  presetsVersion: z.literal(PRESETS_VERSION),
});

function opening(presets: Presets, log: SessionLog) {
  const setup = log.header.setup;
  if (setup["kind"] !== "CONTINUATION") return startSession(presets, setup);
  const input = continuationSetupSchema.safeParse(setup);
  if (!input.success) return err("HISTORY" as const);
  const { campaign, slice, sceneSeed } = input.data;
  return startSliceSession(presets, campaign, slice, sceneSeed);
}

function readLog(bytes: Buffer): Answer<SessionLog> {
  const valid = validateSlice(bytes);
  if (!valid.ok) return err("HISTORY");
  const text = valid.value.toString("utf8");
  const first: unknown = JSON.parse(text.slice(0, text.indexOf("\n")));
  if (!current.safeParse(first).success) return err("READER_REQUIRED");
  const session = parseSessionLog(text);
  if (!session.ok) return err("HISTORY");
  const { presentation } = session.value.header;
  if (presentation !== undefined && !scenePresentationSchema.safeParse(presentation).success)
    return err("READER_REQUIRED");
  return session;
}

function withoutEntries(session: Session): Session {
  return { ...session, log: { ...session.log, entries: [] } };
}

interface Cursor {
  readonly session: Session;
  readonly position: number;
}

function stepAt(current: Cursor, entry: LogEntry): Answer<Cursor> {
  if (entry.kind !== "step") return ok(current);
  if (current.position !== current.session.log.entries.length) return err("HISTORY");
  const next = advanceSession(withoutEntries(current.session), entry.input);
  return next.ok ? ok({ session: next.value.session, position: 0 }) : err("HISTORY");
}

function consume(current: Cursor, entry: LogEntry): Answer<Cursor> {
  if (entry.kind === "ai") return ok(current);
  const next = stepAt(current, entry);
  if (!next.ok) return next;
  const { session, position } = next.value;
  const expected = session.log.entries[position];
  if (!expected || !isDeepStrictEqual(entry, JSON.parse(JSON.stringify(expected))))
    return err("HISTORY");
  return ok({ session, position: position + 1 });
}

/** Rebuild the recorded events and draw receipts, including the opening, without an AI call. */
function verifiedSession(presets: Presets, log: SessionLog): Answer<Session> {
  const initial = opening(presets, log);
  if (!initial.ok) return err("HISTORY");
  const { header } = initial.value.log;
  if (log.header.worldHash !== header.worldHash || log.header.hash !== header.hash)
    return err("HISTORY");
  let cursor: Cursor = { session: initial.value, position: 0 };
  for (const entry of log.entries) {
    const next = consume(cursor, entry);
    if (!next.ok) return next;
    cursor = next.value;
  }
  return cursor.position === cursor.session.log.entries.length
    ? ok(cursor.session)
    : err("HISTORY");
}

function continuation(session: Session) {
  const { state } = session;
  const drawer = createDrawer(state.rng, {
    tick: state.tick,
    mode: state.drawMode,
    forced: state.forced,
  });
  for (const stream of STREAMS) drawer.draw(stream, 10000, "RECOVERY_CONTROL");
  const next = advanceSession(withoutEntries(session));
  const nextStep = next.ok
    ? hashState({
        hash: next.value.result.hash,
        draw: next.value.result.draws[0] ?? null,
      })
    : null;
  return { nextDraw: hashState(drawer.finish()), nextStep };
}

function sliceProof(
  reader: InventoryReader,
  presets: Presets,
  campaign: string,
  file: string,
): Answer<SceneProof> {
  const slice = sessionId.safeParse(file.slice(0, -6));
  if (!slice.success) return err("UNSAFE_PATH");
  const bytes = reader.read(`campaigns/${campaign}/slices/${file}`);
  if (!bytes.ok) return bytes;
  const log = readLog(bytes.value);
  if (!log.ok) return log;
  const replay = verifiedSession(presets, log.value);
  if (!replay.ok) return replay;
  return ok({
    campaign,
    slice: slice.data,
    steps: replay.value.steps,
    world: log.value.header.worldHash,
    state: sceneHash(replay.value.state),
    ...continuation(replay.value),
  });
}

function campaignProof(
  reader: InventoryReader,
  presets: Presets,
  id: string,
): Answer<SceneProof[]> {
  if (!sessionId.safeParse(id).success) return err("UNSAFE_PATH");
  const meta = reader.document(`campaigns/${id}/campaign.json`);
  if (!meta.ok) return meta;
  if (!wrapper.safeParse(meta.value).success && !campaignSchema.safeParse(meta.value).success)
    return err("READER_REQUIRED");
  const namesAt = names(reader.root, `campaigns/${id}/slices`);
  if (!namesAt.ok) return namesAt;
  const scenes: SceneProof[] = [];
  for (const file of namesAt.value.filter((item) => item.endsWith(".jsonl"))) {
    const checked = sliceProof(reader, presets, id, file);
    if (!checked.ok) return checked;
    scenes.push(checked.value);
  }
  return scenes.length ? ok(scenes) : err("INCOMPLETE");
}

/** Keep every validated slice id, including fork suffixes, under its own campaign namespace. */
export function inspectScenes(reader: InventoryReader): Answer<SceneProof[]> {
  const campaigns = names(reader.root, "campaigns");
  if (!campaigns.ok) return campaigns;
  const presets = loadPresets();
  if (!presets.ok) return err("READER_REQUIRED");
  const scenes: SceneProof[] = [];
  for (const id of campaigns.value) {
    const checked = campaignProof(reader, presets.value, id);
    if (!checked.ok) return checked;
    scenes.push(...checked.value);
  }
  return ok(scenes);
}
