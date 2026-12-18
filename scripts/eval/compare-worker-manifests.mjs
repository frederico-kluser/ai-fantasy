/** Compares each scheduled pair and decoded artifact receipt across worker counts. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import process from "node:process";

import { z } from "zod";

const receipt = z.object({
  key: z.string(),
  sha256: z.string().regex(/^[a-f0-9]{64}$/u),
});
const manifest = z.object({ pairs: z.literal(40), artifacts: z.array(receipt).length(40) });
const paths = process.argv.slice(2);
assert.equal(paths.length, 2, "expected the one-worker and two-worker manifests");

async function readManifest(path) {
  const { artifacts } = manifest.parse(JSON.parse(await readFile(path, "utf8")));
  assert.equal(new Set(artifacts.map(({ key }) => key)).size, 40);
  return artifacts.toSorted((left, right) =>
    left.key < right.key ? -1 : Number(left.key !== right.key),
  );
}

const [one, two] = await Promise.all(paths.map(readManifest));
assert.deepEqual(one, two);
process.stdout.write(
  JSON.stringify({ workers: [1, 2], pairs: one.length, identicalReceipts: true }, null, 2) + "\n",
);
