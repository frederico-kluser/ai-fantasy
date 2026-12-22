/** Offline, one-writer transfer. No user-provided tree is ever removed or overwritten. */
import {
  closeSync,
  fsyncSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  openSync,
  readFileSync,
  renameSync,
  rmSync,
  statfsSync,
  writeFileSync,
} from "node:fs";
import { basename, dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { err, ok } from "@ai-fantasy/engine";
import { bytesAt, rootFolder } from "./files.ts";
import { inspectData, inspectSource, type makeManifest, manifestName } from "./media.ts";
import { digest, signature, type Answer, type Source } from "./model.ts";

/** Fault controls for the isolated rehearsal. Neither can increase the real free space. */
export interface Controls {
  readonly availableBytes?: number;
  readonly interruptBeforeManifest?: boolean;
}

type Manifest = ReturnType<typeof makeManifest>;
interface Destination {
  readonly folder: string;
  readonly requiredBytes: number;
  readonly availableBytes: number;
}

function estimate(source: Source, unit: number, manifest: Manifest | null) {
  const directories = new Set<string>();
  let blocks = manifest ? 2 + Math.ceil(manifest.bytes.byteLength / unit) : 1;
  for (const file of source.files) {
    blocks += Math.ceil(file.bytes / unit);
    let directory = dirname(file.path);
    while (directory !== ".") {
      directories.add(directory);
      directory = dirname(directory);
    }
  }
  return (blocks + directories.size) * unit;
}

function outside(source: string, destination: string) {
  const path = relative(source, destination);
  return isAbsolute(path) || path === ".." || path.startsWith(".." + sep);
}

function present(path: string) {
  return lstatSync(path, { throwIfNoEntry: false }) !== undefined;
}

/** Never create a path while inspecting. Charge each allocation unit and each directory once. */
export function plan(
  source: Source,
  destination: string,
  manifest: Manifest | null,
  controls: Controls,
): Answer<Destination> {
  const requested = resolve(destination);
  const parent = rootFolder(dirname(requested));
  if (!parent.ok) return err("DESTINATION");
  const folder = join(parent.value, basename(requested));
  if (!outside(source.root, folder) || present(folder)) return err("DESTINATION");
  if (manifest && !manifest.withinLimit) return err("LIMIT");
  const volume = statfsSync(parent.value);
  const requiredBytes = estimate(source, volume.bsize, manifest);
  const availableBytes = Math.min(
    volume.bavail * volume.bsize,
    controls.availableBytes ?? Infinity,
  );
  return availableBytes >= requiredBytes
    ? ok({ folder, requiredBytes, availableBytes })
    : err("NO_SPACE");
}

function syncDirectory(folder: string) {
  const fd = openSync(folder, "r");
  try {
    fsyncSync(fd);
  } finally {
    closeSync(fd);
  }
}

function durable(file: string, data: Buffer) {
  const handle = openSync(file, "wx", 0o600);
  try {
    writeFileSync(handle, data);
    fsyncSync(handle);
  } finally {
    closeSync(handle);
  }
}

/** The cursor follows validated ids, independent of the order or paths in a media manifest. */
function copyFiles(source: Source, target: string): Answer<true> {
  const directories = new Set<string>();
  for (const entry of source.files) {
    const input = bytesAt(source.data, entry.path);
    if (!input.ok) return input;
    if (digest(input.value) !== entry.digest) return err("CHANGED");
    const file = join(target, entry.path);
    mkdirSync(dirname(file), { recursive: true, mode: 0o700 });
    durable(file, input.value);
    let current = dirname(file);
    while (current !== target) {
      directories.add(current);
      current = dirname(current);
    }
  }
  for (const directory of [...directories].sort((a, b) => b.length - a.length))
    syncDirectory(directory);
  syncDirectory(target);
  return ok(true);
}

function checkedCopy(source: Source, target: string): Answer<true> {
  const saved = copyFiles(source, target);
  if (!saved.ok) return saved;
  const copy = inspectData(target);
  if (!copy.ok) return copy;
  if (signature(copy.value.files) !== signature(source.files)) return err("INCOMPLETE");
  if (signature(copy.value.proof) !== signature(source.proof)) return err("HISTORY");
  const final = inspectSource(source.root);
  if (!final.ok || signature(final.value) !== signature(source)) return err("CHANGED");
  return ok(true);
}

function seal(stage: string, manifest: Manifest, controls: Controls): Answer<true> {
  const pending = join(stage, "manifest.next");
  durable(pending, manifest.bytes);
  if (!readFileSync(pending).equals(manifest.bytes)) return err("INCOMPLETE");
  if (controls.interruptBeforeManifest) return err("INTERRUPTED");
  renameSync(pending, join(stage, manifestName));
  syncDirectory(stage);
  return ok(true);
}

/** Install an entire closed directory at a fresh sibling name after every verification succeeds. */
export function transfer(
  source: Source,
  destination: Destination,
  manifest: Manifest | null,
  controls: Controls,
): Answer<true> {
  const parent = dirname(destination.folder);
  const stage = mkdtempSync(join(parent, ".ent-01-"));
  let installed = false;
  try {
    const target = manifest ? join(stage, "data") : stage;
    const checked = checkedCopy(source, target);
    if (!checked.ok) return checked;
    if (manifest) {
      const sealed = seal(stage, manifest, controls);
      if (!sealed.ok) return sealed;
    }
    if (present(destination.folder)) return err("DESTINATION");
    renameSync(stage, destination.folder);
    installed = true;
    syncDirectory(parent);
    return ok(true);
  } finally {
    if (!installed) rmSync(stage, { recursive: true, force: true });
  }
}
