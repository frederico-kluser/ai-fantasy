/** Reproducible two-family property audit (ECO-01). The engine receives only synthetic facts. */
import { readFileSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";

import {
  createVillageHousing,
  createVillageLedger,
  economyAt,
  grantHousingRight,
  hashState,
  parseVillageLedgerFoundation,
  transferHousingTitle,
  type EconomyContext,
  type VillageEconomy,
} from "@ai-fantasy/engine";
import { z } from "zod";

import {
  factId,
  instant,
  loadFoundation,
  loadOpening,
  placeId,
  residentId,
} from "./village-housing-support.ts";

const seconds = [0, 1, 3, 4, 5, 6, 7, 10, 14, 15, 16] as const;
const envelope = z.looseObject({ events: z.array(z.unknown()) });
type Book = z.infer<typeof envelope>;

function readFile(name: "opening" | "domestic"): unknown {
  const path = new URL(`../../eval/village/economy/${name}.json`, import.meta.url);
  return JSON.parse(readFileSync(path, "utf8"));
}

function checked<T>(
  result:
    | { readonly ok: true; readonly value: T }
    | { readonly ok: false; readonly error: { code: string } },
): T {
  if (!result.ok) throw new Error(`Invalid economic case: ${result.error.code}`);
  return result.value;
}

function context(): EconomyContext {
  const foundation = loadFoundation();
  const registry = checked(createVillageHousing(foundation, loadOpening()));
  const use = checked(
    grantHousingRight(foundation, registry, {
      fact: factId(100),
      place: placeId(0),
      grantor: residentId(0),
      holder: residentId(3),
      kind: "USE",
      scope: "DWELLING",
      effectiveAt: instant(0),
      until: instant(50),
      endCauses: ["CONTRACT_END", "VOLUNTARY_EXIT", "TERM_END"],
    }),
  );
  const sale = checked(
    transferHousingTitle(foundation, use.housing, {
      fact: factId(101),
      place: placeId(0),
      seller: residentId(0),
      buyer: residentId(4),
      effectiveAt: instant(15),
    }),
  );
  const opening = checked(parseVillageLedgerFoundation(readFile("opening")));
  return {
    foundation,
    housing: sale.housing,
    ledger: checked(createVillageLedger(foundation, opening)),
  };
}

function negative(ctx: EconomyContext, book: Book, event: unknown) {
  const result = economyAt(ctx, { ...book, events: [...book.events, event] }, instant(16));
  if (result.ok) throw new Error("An invalid property change was accepted");
  return result.error.code;
}

function amount(view: VillageEconomy, id: number): number {
  return view.lots.find((row) => row.id === id)?.amount ?? 0;
}

function title(view: VillageEconomy) {
  return view.buildings[0]?.rights.find((row) => row.kind === "TITLE")?.holder;
}

function reconcileRoot(view: VillageEconomy, root: number) {
  const count = (rows: readonly { readonly root: number; readonly amount: number }[]) =>
    rows.filter((row) => row.root === root).reduce((total, row) => total + row.amount, 0);
  const stock = count(view.lots.flatMap((row) => row.origins));
  const lost = count(view.losses.flatMap((row) => row.origins));
  return { root, stock, lost, total: stock + lost };
}

function firstDifference(ctx: EconomyContext, book: Book) {
  const reversed = { ...book, events: [...book.events].reverse() };
  let previous = 0;
  for (const second of seconds) {
    const normal = checked(economyAt(ctx, book, instant(second)));
    const replay = checked(economyAt(ctx, reversed, instant(second)));
    if (!isDeepStrictEqual(normal, replay)) return [previous, second];
    previous = second;
  }
  return null;
}

/** Verify the original split, the rejected controls, the two titles and the closing roots. */
export function observeVillageEconomy() {
  const ctx = context();
  const book = envelope.parse(readFile("domestic"));
  const at = (second: number) => checked(economyAt(ctx, book, instant(second)));
  const initial = at(0);
  const split = at(1);
  const final = at(16);
  const tool = final.tools[0];
  if (!tool) throw new Error("Missing tool");
  const roots = [reconcileRoot(final, 10), reconcileRoot(final, 11)];
  return {
    formatVersion: final.formatVersion,
    seconds,
    opening: [amount(initial, 10), amount(initial, 11)],
    split: [amount(split, 10), amount(split, 12)],
    closing: [amount(final, 10), amount(final, 12), amount(final, 11)],
    roots,
    losses: roots.map((row) => row.lost),
    tool: { id: tool.id, condition: tool.condition, shares: tool.shares.map((row) => row.amount) },
    titles: [title(at(14)), title(at(15))],
    incompatible: negative(ctx, book, { kind: "MERGE", fact: 300, at: 16, source: 11, target: 10 }),
    duplicate: negative(ctx, book, { kind: "SETTLE", fact: 301, at: 16, authorization: 206 }),
    hashes: { initial: hashState(initial), final: hashState(final) },
    divergence: firstDifference(ctx, book),
  };
}

if (import.meta.main) console.log(JSON.stringify(observeVillageEconomy(), null, 2));
