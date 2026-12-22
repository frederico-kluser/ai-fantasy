/** Real storage for one isolated annual archive. Only the index is replaced. */
import { closeSync, fsyncSync, openSync, renameSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { INDEX_NAME, measured, storageFailure, type Charges } from "./pilot-storage-contract.ts";

const DISK_LIMIT = 256 * 1024 * 1024;

/** Check both transferred bytes and peak allocated file bytes, including the next index. */
export function checkDiskLimit(used: number, added: number) {
  if (used + added > DISK_LIMIT) storageFailure("DISK_LIMIT");
}

function syncDirectory(directory: string, cost: Charges) {
  const handle = measured(cost, "commitMs", () => openSync(directory, "r"));
  try {
    measured(cost, "fsyncMs", () => {
      fsyncSync(handle);
    });
  } finally {
    measured(cost, "commitMs", () => {
      closeSync(handle);
    });
  }
}

function write(path: string, data: Buffer, cost: Charges) {
  const handle = measured(cost, "commitMs", () => openSync(path, "wx", 0o600));
  try {
    measured(cost, "commitMs", () => {
      writeFileSync(handle, data);
    });
    measured(cost, "fsyncMs", () => {
      fsyncSync(handle);
    });
  } finally {
    measured(cost, "commitMs", () => {
      closeSync(handle);
    });
  }
  return statSync(path).blocks * 512;
}

/** One writer owns a newly created directory; counts include both generations of index writes. */
export class PilotFiles {
  readonly directory: string;
  private indexAllocation = 0;
  writtenBytes = 0;
  physicalBytes = 0;
  peakDiskBytes = 0;

  constructor(directory: string) {
    this.directory = directory;
  }

  put(file: string, data: Buffer, cost: Charges) {
    checkDiskLimit(this.writtenBytes, data.byteLength);
    checkDiskLimit(this.physicalBytes, data.byteLength);
    const allocation = write(join(this.directory, file), data, cost);
    checkDiskLimit(this.physicalBytes, allocation);
    this.writtenBytes += data.byteLength;
    this.physicalBytes += allocation;
    this.peakDiskBytes = Math.max(this.peakDiskBytes, this.physicalBytes);
    return allocation;
  }

  commit(index: Buffer, cost: Charges) {
    const allocation = this.put("index.next", index, cost);
    syncDirectory(this.directory, cost);
    measured(cost, "commitMs", () => {
      renameSync(join(this.directory, "index.next"), join(this.directory, INDEX_NAME));
    });
    this.physicalBytes -= this.indexAllocation;
    this.indexAllocation = allocation;
    syncDirectory(this.directory, cost);
  }
}
