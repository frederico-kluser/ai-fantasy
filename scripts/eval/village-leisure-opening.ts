/** A resident's own trust receipt, one announced square, and two domestic accounts. */
import { readFileSync } from "node:fs";
import {
  advanceLife,
  consolidateArchiveFact,
  createVillageLedger,
  emptyVillageArchive,
  emptyVillageVisits,
  formVillageTraits,
  indexVillageEpisodes,
  recordArchiveNews,
  recordFamilyEvents,
  villageValuesAt,
  type ArchiveField,
  type VillageArchive,
} from "@ai-fantasy/engine";
import { z } from "zod";
import { instantOf, must, residentOf, stay } from "./village-encounter-fixtures.ts";
import { openFamilyScenario } from "./village-family.ts";
import { loadFoundation, loadOpening } from "./village-ledgers.ts";

const bp = z.uint32().max(10000);
const input = z.strictObject({
  formatVersion: z.literal(1),
  resident: z.literal(0),
  account: z.literal(0),
  currency: z.literal(0),
  from: z.uint32(),
  until: z.uint32(),
  boredom: bp,
  loneliness: bp,
  lowerDeficit: bp,
  budget: z.uint32(),
  trust: bp,
  ticket: z.uint32().positive(),
  practice: z.array(z.uint32()).length(4),
});
const file = new URL("../../eval/village/leisure/hour.json", import.meta.url);
const { trust, ticket, practice, ...hour } = input.parse(JSON.parse(readFileSync(file, "utf8")));
export { hour, ticket, practice };

function rememberedTrust() {
  const at = instantOf(100);
  const resident = residentOf(hour.resident);
  const field = (attribute: ArchiveField["attribute"], value: number): ArchiveField => ({
    attribute,
    value,
    visibleAt: at,
    origin: "DIRECT_HISTORY",
    cause: null,
    readers: [{ kind: "RESIDENT", resident }],
    subject: { kind: "RESIDENT", resident: residentOf(1) },
  });
  const fact = must(
    consolidateArchiveFact(emptyVillageArchive(), {
      kind: "OBSERVATION",
      occurredAt: at,
      consolidatedAt: at,
      author: { kind: "AUTHORITY", authority: "ENGINE" },
      participants: [resident, residentOf(1)],
      causes: [],
      fields: [field("COUNT", 1001), field("VALUE", trust)],
    }),
  );
  return must(
    recordArchiveNews(fact.archive, {
      source: { kind: "FACT", fact: fact.fact.id, perspective: "DIRECT", perceivedAt: at },
      receipt: { resident, receivedAt: at },
      allegedVersion: { version: 1, origin: "DIRECT_HISTORY" },
    }),
  ).archive;
}

function valuesOfResident(archive: VillageArchive) {
  const opening = openFamilyScenario();
  const at = instantOf(2000);
  const life = must(advanceLife(opening.life, at));
  const family = must(recordFamilyEvents(life, opening.family, []));
  const episodes = must(indexVillageEpisodes(archive));
  const formation = must(
    formVillageTraits(
      { life, family, episodes },
      { formatVersion: 1, resident: 0, experiences: [] },
    ),
  );
  const target = { kind: "PERSON", id: 1 };
  return must(
    villageValuesAt(
      { formation, archive },
      {
        formatVersion: 1,
        resident: 0,
        experiences: [{ at: 100, alias: 1, cause: 1001, axis: "TRUST", target }],
      },
      at,
    ),
  );
}

/** A reusable authorized opening for paired leisure and household budget controls. */
export function openLeisureScenario() {
  const foundation = loadFoundation();
  const opening = loadOpening();
  const balances = opening.balances.filter(
    (row) => row.account !== hour.account || row.resource !== hour.currency,
  );
  const ledger = must(createVillageLedger(foundation, opening));
  const empty = must(createVillageLedger(foundation, { ...opening, balances }));
  const values = valuesOfResident(rememberedTrust());
  const visits = emptyVillageVisits();
  const together = stay(foundation, visits, 15, 1, [hour.from, hour.until]);
  return { ctx: { foundation, visits, ledger, values }, empty, together };
}
