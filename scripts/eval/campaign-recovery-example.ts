/** Private, synthetic ENT-01 fixtures. The current backup writer never generates the v1 control. */
import assert from "node:assert/strict";
import {
  cpSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  statSync,
  truncateSync,
  unlinkSync,
  writeFileSync,
} from "node:fs";
import { join, sep } from "node:path";
import {
  advanceSession,
  canonicalize,
  hashState,
  replay,
  sceneHash,
  fork,
  loadPresets,
  parseSessionLog,
  sealVillageStorageBlock,
  serializeSessionLog,
  VILLAGE_STORAGE_ORIGIN,
  type Result,
  type VillageCampaignId,
  type VillageStorageBlock,
} from "@ai-fantasy/engine";
import { createSessionStore } from "../../apps/server/src/session-store.ts";
import { sessionId } from "../../apps/server/src/session-format.ts";
import { createVillageStorageStore } from "../../apps/server/src/village-store.ts";
import { createVillageBranchStore } from "../../apps/server/src/village-branches.ts";
import {
  foundVillage,
  advanceCalendar,
  calendarPayload,
  restoreCalendar,
  type CalendarState,
} from "../../apps/web/src/village/calendar.ts";
import type { Proof } from "../recovery/model.ts";
import { legacyReceiptFileSchema } from "./legacy-model.ts";
import { sha256 } from "./legacy-io.ts";

const campaign = 78 as VillageCampaignId;
const options = { maxBlockBytes: 32 * 1024 * 1024 };

/** A failed fixture is never a usable measurement or expected rejection. */
export function success<T>(result: Result<T, unknown>): T {
  if (!result.ok)
    throw new Error("Erro: controle de ENT-01 recusado — Solução: verifique os dados sintéticos.");
  return result.value;
}

async function scenes(data: string) {
  const archive = createSessionStore(data);
  const id = sessionId.parse("78");
  const log = readFileSync("eval/legacy/fixtures/promise.session.jsonl", "utf8");
  const original = success(parseSessionLog(log));
  const branch = success(fork(success(loadPresets()), original, 1));
  const meta = { formatVersion: 1, title: "Vila do ensaio", state: null };
  success(await archive.writeCampaign(id, JSON.stringify(meta, null, 2) + "\n"));
  success(await archive.writeSlice(id, sessionId.parse("1"), Buffer.from(log)));
  success(
    await archive.writeSlice(
      id,
      sessionId.parse("1-b"),
      Buffer.from(serializeSessionLog(branch.log)),
    ),
  );
}

function block(state: CalendarState, previous?: VillageStorageBlock) {
  return success(
    sealVillageStorageBlock({
      campaign,
      revision: (previous?.revision ?? 0) + 1,
      sequence: 0,
      previous: previous?.digest ?? VILLAGE_STORAGE_ORIGIN,
      payload: calendarPayload(state),
    }),
  );
}

async function publish(directory: string, item: VillageStorageBlock) {
  const store = createVillageStorageStore(directory, options);
  success(await store.putBlock(campaign, item, canonicalize(item)));
  return success(
    await store.publishRevision(campaign, `ent-01-${item.revision}`, {
      expectedRevision: item.revision - 1,
      blockDigests: [item.digest],
    }),
  ).receipt;
}

async function villages(directory: string) {
  const state = success(foundVillage({ population: 100, seed: 7801, parents: 2, capacity: 6 }));
  const first = block(state);
  const receipt = await publish(directory, first);
  await publish(directory, block(success(advanceCalendar(state, "01/04/0001")), first));
  const branches = createVillageBranchStore(directory, options);
  const { revision, root, manifest } = receipt;
  success(
    await branches.fork({
      campaign,
      ancestor: 0,
      branch: 7,
      cut: { revision, root, manifest },
      choices: { low: 7802, high: 70 },
      sharedShock: { low: 7801, high: 70 },
    }),
  );
  const privateCut = block(success(advanceCalendar(state, "11/01/0001")), first);
  success(
    await branches.append({
      campaign,
      branch: 7,
      requestKey: "ent-01-branch",
      blocks: [privateCut],
    }),
  );
}

/** Create a real two-mode directory with a branch of each kind and a shared numeric id. */
export async function exampleCampaigns(root: string) {
  const source = join(root, "source");
  mkdirSync(source);
  await scenes(source);
  await villages(source);
  return source;
}

/** Independent byte inventory for the fixtures, including empty directory names. */
export function snapshot(root: string) {
  const files = readdirSync(root, { recursive: true, encoding: "utf8" }).sort();
  return files.map((name) => {
    const path = name.split(sep).join("/");
    const file = join(root, name);
    if (statSync(file).isDirectory()) return { path: path + "/", bytes: 0, digest: "" };
    const bytes = readFileSync(file);
    return { path, bytes: bytes.byteLength, digest: sha256(bytes) };
  });
}

/** Frozen media-v1 specimen. Its independent manifest fixes the old envelope exactly. */
export function legacyMedium(root: string, source: string) {
  const medium = join(root, "media-1");
  const body = {
    formatVersion: 1,
    engine: "0.12.0",
    presets: "0.1.0",
    files: snapshot(source).filter((row) => row.digest.length > 0),
  };
  mkdirSync(medium);
  cpSync(source, join(medium, "history"), { recursive: true });
  const sealed = { ...body, confirmation: sha256(canonicalize(body)) };
  writeFileSync(join(medium, "manifest.json"), canonicalize(sealed));
  return medium;
}

export type Damage = "MISSING_BLOCK" | "TRUNCATED_SLICE" | "MANIFEST" | "UNKNOWN_PROFILE";

/** Damage only a disposable fixture produced earlier in this isolated rehearsal. */
export function damage(medium: string, kind: Damage) {
  const data = join(medium, "data");
  const blocks = join(data, "village/campaigns/78/branches/7/blocks");
  const manifest = join(medium, "manifest.json");
  if (kind === "MISSING_BLOCK") {
    const name = readdirSync(blocks).sort()[0];
    if (!name) throw new Error("Erro: bloco ausente — Solução: refaça o controle.");
    unlinkSync(join(blocks, name));
  } else if (kind === "TRUNCATED_SLICE") {
    truncateSync(join(data, "campaigns/78/slices/1.jsonl"), 128);
  } else if (kind === "MANIFEST") {
    truncateSync(manifest, 40);
  } else {
    const original = readFileSync(manifest, "utf8");
    writeFileSync(manifest, original.replace("FOUNDING_LIFE", "UNKNOWN_ENGINE"));
  }
}

async function checkConversation(data: string, proof: Proof) {
  const receipt = readFileSync("eval/legacy/receipts/promise.json", "utf8");
  const { receipts } = legacyReceiptFileSchema.parse(JSON.parse(receipt)).receipt;
  const archive = createSessionStore(data);
  const id = sessionId.parse("78");
  assert.deepEqual(await archive.listCampaigns(), [{ id, sliceIds: ["1", "1-b"] }]);
  const presets = success(loadPresets());
  for (const row of proof.scenes) {
    const buffer = await archive.readSlice(id, sessionId.parse(row.slice));
    assert.ok(buffer);
    const saved = success(parseSessionLog(buffer.toString("utf8")));
    const session = success(replay(presets, saved));
    assert.equal(sceneHash(session.state), row.state);
    assert.equal(row.world, receipts.worldHash);
    assert.equal(row.state, row.slice === "1" ? receipts.finalHash : receipts.stepHashes[0]);
    const { result } = success(advanceSession(session));
    assert.equal(row.nextStep, hashState({ hash: result.hash, draw: result.draws[0] ?? null }));
  }
}

/** Reopen the synthetic installation through the three server stores and the normal players. */
export async function checkNativeReaders(data: string, proof: Proof) {
  await checkConversation(data, proof);
  const archive = createVillageStorageStore(data, options);
  const branches = createVillageBranchStore(data, options);
  const main = success(await archive.readIndex(campaign));
  const forked = success(await branches.open(campaign, 7));
  assert.equal(success(await archive.readRevisionChain(campaign, 2)).length, 2);
  for (const row of proof.villages) {
    const original = row.branch === 0;
    const index = original ? main : forked.index;
    assert.deepEqual(index.pointer, {
      revision: row.revision,
      root: row.root,
      manifest: row.manifest,
    });
    const read = original
      ? await archive.readBlock(campaign, row.root)
      : await branches.read(campaign, row.branch, row.root);
    assert.ok(read.ok && read.value);
    const state = success(restoreCalendar(read.value.block));
    assert.equal(state.clock.at, row.at);
    assert.equal(state.world.block, row.foundation);
  }
}
