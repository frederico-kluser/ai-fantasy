/** Compare authoritative private reads before measuring their cost (VIL-02). */
import assert from "node:assert/strict";
import {
  canonicalize,
  hashState,
  indexVillageContacts,
  scanVillageContacts,
  type VillageContactIndex,
} from "@ai-fantasy/engine";
import { contactCases, contactPlan, type ContactCase } from "./village-contacts-fixture.ts";
import { must } from "./village-encounter-fixtures.ts";

type Method = "indexed" | "scan";
const builders = { indexed: indexVillageContacts, scan: scanVillageContacts };

function open(world: ContactCase, method: Method) {
  return must(builders[method](world.context, world.plan));
}

function readings(world: ContactCase, index: VillageContactIndex) {
  const { context, key } = world;
  return context.foundation.identities.residents.map(({ id: resident }) =>
    must(index.choose({ resident, key, cause: 0 })),
  );
}

function compare(world: ContactCase) {
  const canonical = open(world, "indexed");
  const current = readings(world, canonical);
  const expected = readings(world, open(world, "scan"));
  const decisions = current.map((r) => r.decision);
  const reference = expected.map((r) => r.decision);
  assert.deepEqual(decisions, reference, world.scene.name);
  const { kin, tasks } = world.plan;
  const plan = { ...world.plan, kin: [...kin].reverse(), tasks: [...tasks].reverse() };
  const restored = readings(
    world,
    must(indexVillageContacts(world.context, JSON.parse(JSON.stringify(plan)))),
  );
  assert.deepEqual(restored, current);
  const options = decisions.flatMap((d) => d.options);
  const active = options.filter((o) => o.contact !== null && o.weight !== 0);
  const pairs = options.filter((o) => o.present).length / 2;
  assert.equal(pairs, (world.scene.present * Math.max(0, world.scene.present - 1)) / 2);
  return {
    name: world.scene.name,
    decisions: decisions.length,
    pairs,
    active: active.length,
    rejected: options.filter((o) => o.reason !== null).length,
    indexed: current.reduce((n, r) => n + r.inspected, 0),
    scan: expected.reduce((n, r) => n + r.inspected, 0),
    input: hashState({
      key: world.key,
      plan: world.plan,
      scene: world.scene,
      foundation: world.context.foundation,
      visits: world.context.visits,
      agenda: world.context.agenda,
      report: world.report,
    }),
    output: hashState(decisions),
    counts: canonical.counts,
  };
}

/** Each decision includes all excluded choices, their order, weights, draw and recorded fact. */
export function checkContactCases() {
  return contactCases().map(compare);
}

function time(world: ContactCase, method: Method) {
  const before = performance.now();
  const index = open(world, method);
  const ready = performance.now();
  const all = readings(world, index);
  const end = performance.now();
  return {
    method,
    buildMs: ready - before,
    queryMs: end - ready,
    totalMs: end - before,
    hash: hashState(all.map((r) => r.decision)),
  };
}

function distribution(values: number[]) {
  const ordered = values.toSorted((a, b) => a - b);
  return {
    mean: values.reduce((n, v) => n + v, 0) / values.length,
    p95: ordered[Math.ceil(values.length * 0.95) - 1],
  };
}

function summarize(rows: ReturnType<typeof time>[], method: Method, count: number) {
  const runs = rows.filter((r) => r.method === method);
  const buildMs = distribution(runs.map((r) => r.buildMs));
  const queryMs = distribution(runs.map((r) => r.queryMs));
  const totalMs = distribution(runs.map((r) => r.totalMs));
  return {
    method,
    buildMs,
    queryMs,
    totalMs,
    usPerActive: count > 0 ? (1000 * queryMs.mean) / count : null,
  };
}

function measure(world: ContactCase, parity: ReturnType<typeof compare>) {
  const { warmups, pairs } = contactPlan();
  const arms: Method[] = ["scan", "indexed"];
  const rows: ReturnType<typeof time>[] = [];
  for (let i = 0; i < warmups + pairs; i++) {
    const order = i % 2 === 0 ? arms : arms.toReversed();
    for (const method of order) {
      const result = time(world, method);
      assert.equal(result.hash, parity.output);
      if (i >= warmups) rows.push(result);
    }
  }
  return { name: parity.name, summary: arms.map((m) => summarize(rows, m, parity.active)), rows };
}

function memory(world: ContactCase) {
  const gc = globalThis.gc;
  assert.ok(gc, "Run memory observation with --expose-gc");
  const copies = 24;
  const sample = () => {
    gc();
    const before = process.memoryUsage().heapUsed;
    const indices = Array.from({ length: copies }, () => open(world, "indexed"));
    gc();
    const delta = process.memoryUsage().heapUsed - before;
    assert.equal(indices.at(-1)?.counts.residents, 100);
    return delta / copies;
  };
  sample();
  const bytes = Array.from({ length: 5 }, sample);
  const { scene, context, plan } = world;
  const payload = {
    kin: plan.kin,
    tasks: plan.tasks,
    visits: context.visits,
    agenda: context.agenda,
  };
  return {
    name: scene.name,
    bytes,
    median: bytes.toSorted((a, b) => a - b)[2],
    sourceBytes: Buffer.byteLength(canonicalize(payload)),
  };
}

if (import.meta.main) {
  const cases = contactCases();
  const parity = cases.map(compare);
  const memoryOnly = process.argv.includes("--memory");
  const observations = memoryOnly
    ? cases.map(memory)
    : cases.map((c, i) => {
        const row = parity[i];
        assert.ok(row);
        return measure(c, row);
      });
  console.log(
    JSON.stringify({
      plan: contactPlan(),
      parity,
      observations,
      rssKiB: process.resourceUsage().maxRSS,
    }),
  );
}
