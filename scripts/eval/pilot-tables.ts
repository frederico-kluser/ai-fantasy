/** Convert only group statistics to plain decimal CSV. The CLI never publishes raw pairs. */
import { readFileSync } from "node:fs";
import { type distribution, summarizePilot } from "./pilot-report.ts";

type Result = ReturnType<typeof summarizePilot>;
type Group = Result["cells"][number];
type Stats = ReturnType<typeof distribution>;

function tableLine(prefix: string, name: string, row: Stats) {
  const { mean, p50, p95, min, max, variance } = row;
  const values = [mean, p50, p95, min, max, variance].map((value) => value.toFixed(6));
  return [prefix, name, ...values].join(",");
}

function series(group: Group) {
  const { population, density, key } = group.cell;
  const prefix = [population, density, key.low, group.ids.length].join(",");
  const list: string[] = [];
  function append(path: string, dict: Record<string, Stats>) {
    for (const [k, row] of Object.entries(dict)) list.push(tableLine(prefix, path + k, row));
  }
  append("", group.stats);
  const { firstPublication, secondPublication, ...layers } = group.costs;
  for (const [name, costs] of Object.entries(layers)) append(name + ".", costs);
  append("", { firstPublication, secondPublication });
  return list;
}

/** One row per opening, mechanism and metric. Order is the registered cell permutation. */
export function seriesTable(result: Result) {
  return (
    [
      "population,density,low,n,measure,mean,p50,p95,min,max,variance",
      ...result.cells.flatMap(series),
    ].join("\n") + "\n"
  );
}

function cutLines({ cell, proof, proofHash, bytes }: Group) {
  const prefix = [
    cell.population,
    cell.density,
    cell.key.low,
    cell.key.high,
    proof.block,
    proofHash,
    proof.journal,
  ];
  const frames = [undefined, ...bytes.frames];
  return [proof.start, proof.june, proof.end].map((cut, i) => {
    const frame = frames[i],
      { count, personDays } = cut.census.residents;
    return [
      ...prefix,
      cut.census.until / 86400,
      count,
      personDays,
      cut.hash,
      cut.agenda,
      cut.next.outcome,
      frame?.stateHash,
      frame?.root,
      frame?.blocks,
      frame?.writtenBytes,
      frame?.canonicalBytes,
      frame?.journalBytes,
      frame?.snapshotBytes,
      bytes.reads[(i - 1) * 2],
      bytes.reads[(i - 1) * 2 + 1],
    ].join(",");
  });
}

/** Incremental bytes since the previous anchor. Day zero has no published file. */
export function cutTable(result: Result) {
  const header =
    "population,density,low,high,block,commitment,journal,day,count,personDays,hash,agenda,draw,snapshot,root,blocks,written,canonical,journalBytes,snapshotBytes,coldRead,warmRead";
  return [header, ...result.cells.flatMap(cutLines)].join("\n") + "\n";
}

if (import.meta.main) {
  const report = summarizePilot(readFileSync(process.argv[2] ?? 0, "utf8"));
  process.stdout.write(seriesTable(report) + cutTable(report));
}
