/** Personal attachment through a sale and three deprivation contrasts from R06. */
import { readFileSync } from "node:fs";
import {
  advanceLife,
  consolidateArchiveFact,
  createVillageHousing,
  emptyVillageArchive,
  formVillageTraits,
  hashState,
  indexVillageEpisodes,
  recordArchiveNews,
  recordFamilyEvents,
  rightsOfResident,
  scoreVillageBenefits,
  transferHousingTitle,
  valueOfTarget,
  villageValuesAt,
  type ArchiveField,
  type ArchiveSubject,
  type VillageArchive,
  type VillageValueRequest,
} from "@ai-fantasy/engine";
import { z } from "zod";
import { must } from "./village-encounter-fixtures.ts";
import { openFamilyScenario } from "./village-family.ts";
import {
  factId,
  instant,
  loadFoundation,
  loadOpening,
  placeId,
  residentId,
} from "./village-housing-support.ts";

const share = z.strictObject({ food: z.uint32(), care: z.uint32() });
const policy = z.strictObject({ floor: z.uint32(), brokenCost: z.uint32() });
const sample = z
  .strictObject({
    formatVersion: z.literal(1),
    instant: z.uint32(),
    end: z.uint32(),
    profiles: z.array(policy).length(3),
    alone: share,
    share,
  })
  .parse(
    JSON.parse(
      readFileSync(new URL("../../eval/village/values/sharing.json", import.meta.url), "utf8"),
    ),
  );

function scored(
  profile: z.output<typeof policy>,
  portion: z.output<typeof share>,
  broken: boolean,
) {
  const { floor, brokenCost } = profile;
  const promise = brokenCost === 0 ? null : { cause: 3, cost: brokenCost, broken };
  return must(
    scoreVillageBenefits({
      formatVersion: 1,
      from: sample.instant,
      until: sample.end,
      available: true,
      lowerDeficit: 10000,
      floor,
      curve: "LINEAR",
      cost: 0,
      promise,
      benefits: [
        {
          beneficiary: 0,
          dimension: "FOOD",
          cause: 1,
          before: 10000,
          after: 10000 - portion.food,
          weight: 10000,
        },
        {
          beneficiary: 1,
          dimension: "CARE",
          cause: 2,
          before: 6000,
          after: 6000 - portion.care,
          weight: 10000,
        },
      ],
    }),
  );
}

type Row = VillageValueRequest["experiences"][number];
const ring = { kind: "OBJECT", id: 7 } as const;
const home = { kind: "HOME", id: 0 } as const;

function receipt(archive: VillageArchive, row: Row, level: number) {
  const at = instant(row.at);
  const resident = residentId(0);
  const subject: ArchiveSubject =
    row.target.kind === "HOME" ? { kind: "PLACE", place: placeId(0) } : { kind: "SELF" };
  const field = (attribute: ArchiveField["attribute"], value: number): ArchiveField => ({
    attribute,
    value,
    subject,
    visibleAt: at,
    origin: "DIRECT_HISTORY",
    cause: null,
    readers: [{ kind: "RESIDENT", resident }],
  });
  const fact = must(
    consolidateArchiveFact(archive, {
      kind: "OBSERVATION",
      occurredAt: at,
      consolidatedAt: at,
      author: { kind: "AUTHORITY", authority: "ENGINE" },
      participants: [resident],
      causes: [],
      fields: [
        field("COUNT", row.cause),
        field("TERM", row.target.id),
        field("FLAG", 1),
        field(row.axis === "EXCHANGE" ? "AMOUNT" : "VALUE", level),
      ],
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

function impressions() {
  let archive = emptyVillageArchive();
  const experiences: Row[] = [];
  function add(axis: Row["axis"], target: Row["target"], level: number) {
    const alias = experiences.length + 1;
    const row = { axis, target, at: 100 + alias, alias, cause: 1000 + alias };
    archive = receipt(archive, row, level);
    experiences.push(row);
  }
  for (let step = 0; step < 8; step += 1) {
    add("ATTACHMENT", ring, 10000);
    add("ATTACHMENT", home, 8000);
  }
  add("EXCHANGE", ring, 2);
  add("UTILITY", ring, 700);
  const document = { formatVersion: 1, resident: 0, experiences };
  return { archive, document };
}

function formationAtEnd(archive: VillageArchive) {
  const opening = openFamilyScenario();
  const life = must(advanceLife(opening.life, instant(2000)));
  const family = must(recordFamilyEvents(life, opening.family, []));
  const episodes = must(indexVillageEpisodes(archive));
  return must(
    formVillageTraits(
      { life, family, episodes },
      { formatVersion: 1, resident: 0, experiences: [] },
    ),
  );
}

function title() {
  const foundation = loadFoundation();
  const housing = must(createVillageHousing(foundation, loadOpening()));
  const seller = residentId(0);
  const sale = must(
    transferHousingTitle(foundation, housing, {
      seller,
      buyer: residentId(4),
      place: placeId(0),
      effectiveAt: instant(1000),
      fact: factId(100),
    }),
  );
  const owns = (at: number) =>
    rightsOfResident(sale.housing, seller, instant(at)).some(
      (right) => right.place === 0 && right.kind === "TITLE",
    );
  return { ownsBefore: owns(999), ownsAfter: owns(1000) };
}

/** Hold the food profiles, receipt sequence and price fixed across reopens. */
export function observeValues() {
  const { archive, document } = impressions();
  const formation = formationAtEnd(archive);
  const ctx = { archive, formation };
  const first = must(villageValuesAt(ctx, document, instant(0)));
  const prior = must(villageValuesAt(ctx, document, instant(999)));
  const final = must(villageValuesAt(ctx, document, instant(2000)));
  const restored = { formation, archive: JSON.parse(JSON.stringify(archive)) as unknown };
  const replay = must(
    villageValuesAt(restored, JSON.parse(JSON.stringify(document)), instant(2000)),
  );
  const object = valueOfTarget(final, ring);
  if (!object) throw new Error("Missing the personal valuation");
  const { exchange, attachment, utility } = object;
  const controls = sample.profiles.map((input) => ({
    alone: scored(input, sample.alone, true),
    share: scored(input, sample.share, false),
  }));
  return {
    initial: hashState(first),
    final: hashState(final),
    replayed: hashState(replay),
    ring: { exchange, attachment, utility },
    home: {
      ...title(),
      before: valueOfTarget(prior, home)?.attachment,
      after: valueOfTarget(final, home)?.attachment,
    },
    controls,
    deltas: controls.map((row) => row.share.total - row.alone.total),
  };
}

if (import.meta.main) {
  const result = observeValues();
  const samples = Array.from({ length: 20 }, () => {
    const start = performance.now();
    const next = observeValues();
    if (next.final !== result.final || next.replayed !== result.final)
      throw new Error("Unstable valuation");
    return performance.now() - start;
  }).sort((a, b) => a - b);
  const meanMs = samples.reduce((sum, n) => sum + n, 0) / samples.length;
  console.log(
    JSON.stringify({
      ...result,
      controls: result.controls.map((row) => [row.alone.total, row.share.total]),
      runs: samples.length,
      meanMs,
      p95Ms: samples[18],
    }),
  );
}
