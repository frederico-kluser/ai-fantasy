/** In-memory ARQ-03 adapter and controlled port for observatory tests. */
import {
  err,
  ok,
  confirmVillageStorageManifest,
  emptyVillageStorageIndex,
  publishVillageStorageRevision,
  type VillageStorageBlock,
} from "@ai-fantasy/engine";
import { vi } from "vitest";
import type { VillageArchivePort } from "../src/village/storage.ts";
import type { VillageCommand, VillageView, VillageReply } from "../src/village/protocol.ts";
import { createVillageExecutor } from "../src/village/executor.ts";
import { createVillageClient, type VillagePort } from "../src/village/client.ts";

export const config = { population: 100, seed: 711, parents: 2 as const, capacity: 6 };
export const create = { kind: "CREATE" as const, campaign: 133, config };
export const open = { kind: "OPEN" as const, campaign: 133 };
export const onward = { kind: "ADVANCE" as const, campaign: 133, revision: 1, date: "01/01/0002" };
export const resume = { kind: "RESUME" as const, campaign: 133, revision: 2 };
export const ask = (command: VillageCommand, id = 1) => ({ v: 1, id, command });

export function archive() {
  const blocks: VillageStorageBlock[] = [];
  let lost = false;
  const storage: VillageArchivePort = {
    save: vi.fn((block: VillageStorageBlock) => {
      if (block.revision !== blocks.length + 1) return Promise.resolve(err("CONFLICT" as const));
      blocks.push(block);
      return Promise.resolve(lost ? err("OFFLINE" as const) : ok(true as const));
    }),
    read: vi.fn(() => {
      const block = blocks.at(-1);
      return Promise.resolve(block === undefined ? err("NOT_FOUND" as const) : ok(block));
    }),
  };
  return {
    storage,
    blocks,
    loseReceipt: () => {
      lost = true;
    },
  };
}

export function expectView(reply: VillageReply): VillageView {
  if (!reply.ok) throw new Error(reply.error);
  return reply.view;
}

export async function connections() {
  const disk = archive();
  const handle = createVillageExecutor(disk.storage);
  const sent: unknown[] = [];
  const listener = vi.fn();
  const port: VillagePort = {
    postMessage: (command) => sent.push(command),
    onmessage: null,
    onerror: null,
    terminate: vi.fn(),
  };
  const client = createVillageClient(port, listener);
  function deliver(data: unknown) {
    port.onmessage?.({ data });
  }
  async function confirm() {
    deliver(await handle(sent.at(-1)));
  }
  client.send(create);
  await confirm();
  return { client, port, confirm, deliver, sent, listener };
}

export async function fixture() {
  const disk = archive();
  await createVillageExecutor(disk.storage)(ask(create));
  const block = disk.blocks[0] as VillageStorageBlock;
  const campaign = block.campaign;
  const manifest = confirmVillageStorageManifest({
    campaign,
    previousRevision: 0,
    previousRoot: block.previous,
    blocks: [block],
  });
  if (!manifest.ok) throw new Error(manifest.error.code);
  const publication = publishVillageStorageRevision({
    index: emptyVillageStorageIndex(campaign),
    requestKey: "a",
    manifest: manifest.value,
    request: { expectedRevision: 0, blockDigests: [block.digest] },
  });
  if (!publication.ok) throw new Error(publication.error.code);
  const { receipt, index } = publication.value;
  const chain = { campaign, revision: 1, root: block.digest, manifests: [manifest.value] };
  return {
    block,
    receipt,
    chain,
    head: { campaign, pointer: index.pointer, revisions: index.revisions },
  };
}

export function inProcessVillage(disk: ReturnType<typeof archive>) {
  const handle = createVillageExecutor(disk.storage);
  const port: VillagePort = {
    postMessage: (message) => {
      void handle(message).then((data) => port.onmessage?.({ data }));
    },
    onmessage: null,
    onerror: null,
    terminate: vi.fn(),
  };
  return port;
}
