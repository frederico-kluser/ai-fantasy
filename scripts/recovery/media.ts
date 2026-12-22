/** Rebuild the inventory with native readers before trusting any field of a removable copy. */
import { lstatSync } from "node:fs";
import { join } from "node:path";
import { canonicalize, ENGINE_VERSION, err, ok, PRESETS_VERSION } from "@ai-fantasy/engine";
import { z } from "zod";
import { bytesAt, InventoryReader, json, rootFolder } from "./files.ts";
import {
  checksum,
  dependencies,
  fileEntry,
  limit,
  proofSchema,
  signature,
  type Answer,
  type Inventory,
  type Source,
} from "./model.ts";
import { inspectScenes } from "./scenes.ts";
import { inspectVillages } from "./villages.ts";

const common = {
  engine: z.string(),
  presets: z.string(),
  files: z.array(fileEntry).min(1),
  confirmation: checksum,
};

const schema = z.discriminatedUnion("formatVersion", [
  z.strictObject({ ...common, formatVersion: z.literal(1) }),
  z.strictObject({
    ...common,
    formatVersion: z.literal(2),
    proof: proofSchema,
    parent: checksum.nullable(),
  }),
]);
type Media = z.output<typeof schema>;
export const manifestName = "manifest.json";

/** Raw data have no transfer manifest. The storage readers determine the entire copy set. */
export function inspectData(directory: string): Answer<Inventory> {
  const root = rootFolder(directory);
  if (!root.ok) return root;
  const reader = new InventoryReader(root.value);
  const scenes = inspectScenes(reader);
  if (!scenes.ok) return scenes;
  const villages = inspectVillages(reader);
  if (!villages.ok) return villages;
  if (!reader.files.length) return err("INCOMPLETE");
  const files = reader.files.sort((a, b) => (a.path < b.path ? -1 : Number(a.path > b.path)));
  return ok({
    files,
    proof: { versions: dependencies(), scenes: scenes.value, villages: villages.value },
  });
}

function media(root: string): Answer<Media> {
  const raw = bytesAt(root, manifestName);
  if (!raw.ok) return raw;
  const parsed = schema.safeParse(json(raw.value));
  if (!parsed.success) return err("MANIFEST");
  const { confirmation, ...body } = parsed.data;
  if (signature(body) !== confirmation) return err("CONFIRMATION");
  if (body.engine !== ENGINE_VERSION || body.presets !== PRESETS_VERSION)
    return err("READER_REQUIRED");
  if (body.formatVersion === 2 && signature(body.proof.versions) !== signature(dependencies()))
    return err("READER_REQUIRED");
  return ok(parsed.data);
}

function inspectMedium(root: string): Answer<Source> {
  const read = media(root);
  if (!read.ok) return read;
  const document = read.value;
  const version = document.formatVersion;
  const data = join(root, version === 1 ? "history" : "data");
  const checked = inspectData(data);
  if (!checked.ok) return checked;
  if (signature(checked.value.files) !== signature(document.files)) return err("INCOMPLETE");
  if (document.formatVersion === 2 && signature(checked.value.proof) !== signature(document.proof))
    return err("HISTORY");
  return ok({ ...checked.value, root, data, version, confirmation: document.confirmation });
}

/** Only a complete manifest identifies a medium. Native data may be inspected or backed up. */
export function inspectSource(path: string): Answer<Source> {
  const origin = rootFolder(path);
  if (!origin.ok) return origin;
  const root = origin.value;
  if (lstatSync(join(root, manifestName), { throwIfNoEntry: false })) return inspectMedium(root);
  const checked = inspectData(root);
  if (!checked.ok) return checked;
  return ok({ ...checked.value, root, data: root, version: 0, confirmation: null });
}

/** Version 2 keeps a commitment to the version-1 envelope when migrating in a separate copy. */
export function makeManifest(source: Source) {
  const body = {
    formatVersion: 2,
    engine: ENGINE_VERSION,
    presets: PRESETS_VERSION,
    files: source.files,
    proof: source.proof,
    parent: source.confirmation,
  };
  const confirmation = signature(body);
  const bytes = Buffer.from(canonicalize({ ...body, confirmation }));
  return { confirmation, bytes, withinLimit: bytes.byteLength <= limit };
}
