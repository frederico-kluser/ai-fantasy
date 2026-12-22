/** Recover only ARQ-03 publications and ARQ-04 forks with a compatible OBSERV-01 profile. */
import { gunzipSync } from "node:zlib";
import { z } from "zod";
import {
  branchDrawKey,
  checkVillageBranchCut,
  checkVillageStorageRevision,
  drawVillage,
  err,
  hashState,
  ok,
  parseVillageBranch,
  parseVillageStorageBlock,
  parseVillageStorageIndex,
  parseVillageStorageManifest,
  type DrawDomain,
  type VillageBranchManifest,
  type VillageStorageBlock,
  type VillageStorageIndex,
  type VillageStorageRevision,
} from "@ai-fantasy/engine";
import { summaryMatchesManifest } from "../../apps/server/src/village-block-repository.ts";
import {
  storageCampaignIdSchema,
  storageRevisionSchema,
} from "../../apps/server/src/village-format.ts";
import {
  advanceCalendar,
  calendarPayload,
  restoreCalendar,
  type CalendarState,
} from "../../apps/web/src/village/calendar.ts";
import { dayLabel } from "../../apps/web/src/village/clock.ts";
import { clockSchema } from "../../apps/web/src/village/protocol.ts";
import { json, names, type InventoryReader } from "./files.ts";
import { limit, type Answer, type VillageProof } from "./model.ts";

interface Branch {
  readonly path: string;
  readonly index: VillageStorageIndex;
  readonly origin: VillageBranchManifest | null;
}

function loadBranch(reader: InventoryReader, campaign: number, id: number): Answer<Branch> {
  const base = `village/campaigns/${campaign}`;
  const path = id === 0 ? base : `${base}/branches/${id}`;
  const raw = reader.document(path + "/index.json");
  if (!raw.ok) return raw;
  const index = parseVillageStorageIndex(raw.value);
  if (!index.ok || index.value.campaign !== campaign || !index.value.pointer) return err("HISTORY");
  if (id === 0) return ok({ path, index: index.value, origin: null });
  return fork(reader, path, id, index.value);
}

function fork(
  reader: InventoryReader,
  path: string,
  id: number,
  index: VillageStorageIndex,
): Answer<Branch> {
  const originFile = reader.document(path + "/origin.json");
  if (!originFile.ok) return originFile;
  const origin = parseVillageBranch(originFile.value);
  if (!origin.ok || origin.value.branch !== id) return err("HISTORY");
  if (!checkVillageBranchCut(index, origin.value).ok) return err("HISTORY");
  return ok({ path, index, origin: origin.value });
}

/** A branch must trace back to the original, with the same confirmed prefix at every fork. */
function validLineage(branch: Branch, all: ReadonlyMap<number, Branch>) {
  const seen = new Set<number>();
  let origin = branch.origin;
  while (origin) {
    if (seen.has(origin.branch)) return false;
    seen.add(origin.branch);
    const parent = all.get(origin.ancestor);
    if (!parent || !checkVillageBranchCut(parent.index, origin).ok) return false;
    if (parent.origin && origin.cut.revision < parent.origin.cut.revision) return false;
    origin = parent.origin;
  }
  return true;
}

function decompress(bytes: Buffer): Answer<VillageStorageBlock> {
  try {
    const body = gunzipSync(bytes, { maxOutputLength: limit });
    const parsed = parseVillageStorageBlock(json(body));
    return parsed.ok ? parsed : err("HISTORY");
  } catch {
    return err("HISTORY");
  }
}

function readRevision(
  reader: InventoryReader,
  branch: Branch,
  row: VillageStorageRevision,
): Answer<VillageStorageBlock> {
  const file = reader.document(`${branch.path}/revisions/${row.revision}.manifest.json`);
  if (!file.ok) return file;
  const manifest = parseVillageStorageManifest(file.value);
  if (!manifest.ok || !summaryMatchesManifest(row, manifest.value, branch.index.campaign))
    return err("HISTORY");
  if (row.blockCount !== 1) return err("READER_REQUIRED");
  const bytes = reader.read(`${branch.path}/blocks/${row.root}.json.gz`);
  if (!bytes.ok) return bytes;
  const block = decompress(bytes.value);
  if (!block.ok) return block;
  return checkVillageStorageRevision(manifest.value, [block.value]).ok ? block : err("HISTORY");
}

const profile = z.object({
  formatVersion: z.literal(1),
  profile: z.literal("FOUNDING_LIFE"),
  clock: clockSchema,
});

function nextState(
  previous: CalendarState | null,
  block: VillageStorageBlock,
): Answer<CalendarState> {
  const loaded = profile.safeParse(json(Buffer.from(block.payload)));
  if (!loaded.success) return err("READER_REQUIRED");
  const { clock } = loaded.data;
  if (!previous) {
    const first = restoreCalendar(block);
    return first.ok && clock.target === 0 ? first : err("HISTORY");
  }
  const target =
    clock.from === previous.clock.at ? dayLabel(previous.life.calendar, clock.target) : null;
  const step = advanceCalendar(previous, target);
  return step.ok && calendarPayload(step.value) === block.payload ? step : err("HISTORY");
}

/** Address the next defined probe on a copy; the founding calendar itself does not consume it. */
function probe(state: CalendarState, origin: VillageBranchManifest | null, domain: DrawDomain) {
  const key = origin ? branchDrawKey(origin, domain) : state.world.request.key;
  const address = {
    version: 1,
    domain,
    purpose: 78,
    entity: 0,
    instant: state.clock.at + 1,
    cause: 0,
    position: 0,
  };
  return drawVillage(key, address, { kind: "UNIFORM", bound: 10000 });
}

function lineage(origin: VillageBranchManifest | null) {
  return {
    branch: origin?.branch ?? 0,
    ancestor: origin?.ancestor ?? null,
    cut: origin?.cut.revision ?? null,
    origin: origin?.confirmation ?? null,
  };
}

function proof(branch: Branch, state: CalendarState): Answer<VillageProof> {
  const { index, origin } = branch;
  const { pointer } = index;
  const choice = probe(state, origin, "DIRECT_CHOICE");
  const shock = probe(state, origin, "SHARED_SHOCK");
  if (!choice.ok || !shock.ok || !pointer) return err("HISTORY");
  return ok({
    campaign: index.campaign,
    ...lineage(origin),
    ...pointer,
    at: state.clock.at,
    calendar: hashState(state.life.calendar),
    foundation: state.world.block,
    state: hashState({ block: state.world.block, life: state.life, clock: state.clock }),
    nextDraw: hashState(choice.value.receipt),
    sharedDraw: hashState(shock.value.receipt),
  });
}

function replayBranch(reader: InventoryReader, branch: Branch): Answer<VillageProof> {
  let state: CalendarState | null = null;
  for (const row of branch.index.revisions) {
    const read = readRevision(reader, branch, row);
    if (!read.ok) return read;
    const next = nextState(state, read.value);
    if (!next.ok) return next;
    state = next.value;
  }
  return state ? proof(branch, state) : err("INCOMPLETE");
}

function listBranches(reader: InventoryReader, campaign: number): Answer<Map<number, Branch>> {
  const ids = names(reader.root, `village/campaigns/${campaign}/branches`);
  if (!ids.ok) return ids;
  const all = new Map<number, Branch>();
  const initial = loadBranch(reader, campaign, 0);
  if (!initial.ok) return initial;
  all.set(0, initial.value);
  for (const name of ids.value.filter((value) => !value.startsWith(".fork-"))) {
    const id = storageRevisionSchema.safeParse(name);
    if (!id.success) return err("UNSAFE_PATH");
    const branch = loadBranch(reader, campaign, id.data);
    if (!branch.ok) return branch;
    all.set(id.data, branch.value);
  }
  return ok(all);
}

function checkedBranches(reader: InventoryReader, campaign: number): Answer<VillageProof[]> {
  const all = listBranches(reader, campaign);
  if (!all.ok) return all;
  const rows: VillageProof[] = [];
  for (const branch of all.value.values()) {
    if (!validLineage(branch, all.value)) return err("HISTORY");
    const checked = replayBranch(reader, branch);
    if (!checked.ok) return checked;
    rows.push(checked.value);
  }
  return ok(rows);
}

/** Read the original and every visible branch, never an uncommitted block or temporary file. */
export function inspectVillages(reader: InventoryReader): Answer<VillageProof[]> {
  const ids = names(reader.root, "village/campaigns");
  if (!ids.ok) return ids;
  const villages: VillageProof[] = [];
  for (const name of ids.value) {
    const id = storageCampaignIdSchema.safeParse(name);
    if (!id.success) return err("UNSAFE_PATH");
    const rows = checkedBranches(reader, id.data);
    if (!rows.ok) return rows;
    villages.push(...rows.value);
  }
  return ok(villages);
}
