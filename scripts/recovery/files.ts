/** Paths enter this module only after the corresponding campaign reader validated each id. */
import { isUtf8 } from "node:buffer";
import { lstatSync, readFileSync, readdirSync, realpathSync } from "node:fs";
import { join } from "node:path";
import { err, ok } from "@ai-fantasy/engine";
import { digest, limit, type FileEntry, type Answer } from "./model.ts";

/** Resolve the chosen source once; a link may never stand for the source or an internal path. */
export function rootFolder(path: string): Answer<string> {
  const info = lstatSync(path, { throwIfNoEntry: false });
  if (!info) return err("INCOMPLETE");
  if (!info.isDirectory()) return err("UNSAFE_PATH");
  return ok(realpathSync(path));
}

function checkedPath(root: string, path: string): Answer<string | null> {
  let current = root;
  for (const segment of path.split("/")) {
    if (!/^[a-z0-9][a-z0-9.-]*$/.test(segment)) return err("UNSAFE_PATH");
    current = join(current, segment);
    const info = lstatSync(current, { throwIfNoEntry: false });
    if (!info) return ok(null);
    if (info.isSymbolicLink()) return err("UNSAFE_PATH");
  }
  return ok(current);
}

/** Absence is distinct from an existing empty or corrupt directory. */
export function names(root: string, path: string): Answer<readonly string[]> {
  const current = checkedPath(root, path);
  if (!current.ok) return current;
  if (!current.value) return ok([]);
  if (!lstatSync(current.value).isDirectory()) return err("UNSAFE_PATH");
  const entries = readdirSync(current.value, { withFileTypes: true });
  if (entries.some((entry) => entry.isSymbolicLink())) return err("UNSAFE_PATH");
  return ok(entries.map((entry) => entry.name).sort());
}

/** Admit only named regular files and bound the allocation before requesting the body. */
export function bytesAt(root: string, path: string): Answer<Buffer> {
  const file = checkedPath(root, path);
  if (!file.ok) return file;
  if (!file.value) return err("INCOMPLETE");
  const info = lstatSync(file.value);
  if (!info.isFile() || info.nlink !== 1) return err("UNSAFE_PATH");
  if (info.size > limit) return err("LIMIT");
  const bytes = readFileSync(file.value);
  if (bytes.byteLength !== info.size) return err("CHANGED");
  return ok(bytes);
}

/** A malformed external document is never a usable state or metadata object. */
export function json(bytes: Buffer): unknown {
  if (!isUtf8(bytes)) return null;
  try {
    return JSON.parse(bytes.toString("utf8"));
  } catch {
    return null;
  }
}

/** Build the transfer inventory from files admitted by native readers, never from media paths. */
export class InventoryReader {
  readonly root: string;
  readonly files: FileEntry[] = [];
  constructor(root: string) {
    this.root = root;
  }
  read(path: string) {
    const bytes = bytesAt(this.root, path);
    if (bytes.ok)
      this.files.push({ path, bytes: bytes.value.byteLength, digest: digest(bytes.value) });
    return bytes;
  }
  document(path: string): Answer<unknown> {
    const bytes = this.read(path);
    return bytes.ok ? ok(json(bytes.value)) : bytes;
  }
}
