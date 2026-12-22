/** The adoption fixture of VID-04, with explicit access to a manual and limited meetings. */
import {
  advanceLife,
  consolidateArchiveFact,
  createVillageLedger,
  emptyVillageArchive,
  emptyVillageVisits,
  familyAt,
  formVillageTraits,
  indexVillageEpisodes,
  parseVillageArchive,
  parseVillageFamily,
  parseVillageLedger,
  parseVillageLedgerFoundation,
  recordArchiveNews,
  recordFamilyEvents,
  type ArchiveField,
  type VillageArchive,
  type VillageFoundation,
  type VillageSkillRequest,
} from "@ai-fantasy/engine";
import {
  instantOf,
  loadFoundation,
  meeting,
  must,
  nineResidentFoundation,
  residentOf,
  stay,
} from "./village-encounter-fixtures.ts";
import { familyRoleChanges, openFamilyScenario } from "./village-family.ts";
import { NOW } from "./village-plans-fixtures.ts";

export const FIRST = NOW - 1000;
const teacher = 4;
const setting = { seconds: 10, amount: 1, material: 2, tool: 1, retention: 1800 };
const direct = { quality: 8000, actor: teacher, kind: "READ" } as const;
const moves = [
  { index: 1, understood: 4 },
  { index: 2, understood: 9 },
];
const bad = [
  { index: 1, understood: 8 },
  { index: 2, understood: 9 },
];
export type Case = "SEEN" | "LATE" | "ERROR" | "TAUGHT" | "SWAP" | "LEFT";

function saved(data: unknown): unknown {
  return JSON.parse(JSON.stringify(data)) as unknown;
}

function families(reopen: boolean) {
  const seed = openFamilyScenario();
  const life = must(advanceLife(seed.life, instantOf(NOW)));
  const { initial } = familyRoleChanges(seed);
  const start = must(recordFamilyEvents(life, seed.family, initial));
  const family = reopen ? must(parseVillageFamily(saved(start), life)) : start;
  const children = [2, 8].map((id) => familyAt(family, residentOf(id), life.instant));
  const parents = children.map((view) => view?.parents ?? []);
  const adopters = children.map((view) => view?.adopters ?? []);
  const foundation = { ...nineResidentFoundation(loadFoundation()), identities: seed.registry };
  return { family, life, foundation, adopters, parents };
}

function materials(foundation: VillageFoundation, reopen: boolean) {
  const accounts = Array.from({ length: 9 }, (_, resident) => ({
    account: resident,
    holder: { kind: "RESIDENT", resident },
  }));
  const resources = [
    { resource: 0, kind: "CURRENCY" },
    { resource: 1, kind: "GOODS" },
    { resource: 2, kind: "GOODS" },
  ];
  const balances = accounts.flatMap(({ account }) => [
    { account, resource: 0, amount: 20 },
    { account, resource: 1, amount: 1 },
    { account, resource: 2, amount: 10 },
  ]);
  const opening = must(
    parseVillageLedgerFoundation({ formatVersion: 1, accounts, resources, balances }),
  );
  const ledger = must(createVillageLedger(foundation, opening));
  return reopen ? must(parseVillageLedger(saved(ledger))) : ledger;
}

function classroom(foundation: VillageFoundation, student: number, late: boolean) {
  let visits = emptyVillageVisits();
  for (const id of [0, 2, 4, 8]) visits = stay(foundation, visits, 200 + id, id, [FIRST, NOW]);
  visits = meeting(
    foundation,
    visits,
    300,
    [teacher, student],
    [FIRST + (late ? 130 : 120), FIRST + 140],
  );
  visits = meeting(foundation, visits, 301, [teacher, student], [FIRST + 150, FIRST + 170]);
  return meeting(foundation, visits, 302, [student, 0], [FIRST + 270, FIRST + 290]);
}

function dependent(basic: number) {
  if (basic === 10) return 20;
  if (basic === 45) return 46;
  throw new Error("Unknown technique in the evaluation profile");
}

function exposeManual(archive: VillageArchive, topic: number, alias: number) {
  const at = instantOf(FIRST + alias - 1);
  const resident = residentOf(teacher);
  const attributes = ["FLAG", "COUNT", "TERM", "VALUE"] as const;
  const codes = [
    707,
    alias === 3 ? dependent(topic) : topic,
    alias === 2 ? 2 : 1,
    alias === 3 ? 2 : alias === 2 ? 9 : 4,
  ];
  const fields = attributes.map((attribute, i): ArchiveField => ({
    attribute,
    value: codes[i] ?? 0,
    subject: { kind: "SELF" },
    origin: "DIRECT_HISTORY",
    visibleAt: at,
    readers: [{ kind: "RESIDENT", resident }],
    cause: null,
  }));
  const entry = must(
    consolidateArchiveFact(archive, {
      kind: "OBSERVATION",
      occurredAt: at,
      consolidatedAt: at,
      author: { kind: "AUTHORITY", authority: "ENGINE" },
      participants: [resident],
      causes: [],
      fields,
    }),
  );
  return must(
    recordArchiveNews(entry.archive, {
      source: { kind: "FACT", fact: entry.fact.id, perspective: "DIRECT", perceivedAt: at },
      receipt: { resident, receivedAt: at },
      allegedVersion: { version: 1, origin: "DIRECT_HISTORY" },
    }),
  );
}

function manuals(topic: number, reopen: boolean) {
  let archive = emptyVillageArchive();
  const impressions = [];
  for (const alias of [1, 2, 3]) {
    const entry = exposeManual(archive, topic, alias);
    archive = entry.archive;
    impressions.push({
      resident: teacher,
      reportedBy: null,
      importance: 10000,
      news: entry.news.id,
    });
  }
  const checked = reopen ? must(parseVillageArchive(saved(archive))) : archive;
  const document = { formatVersion: 1, impressions };
  return must(indexVillageEpisodes(checked, reopen ? saved(document) : document));
}

function opening(technique: number) {
  const common = { ...direct, technique };
  return [
    { ...common, id: 1, alias: 1, index: 1, understood: 4, at: FIRST },
    { ...common, id: 2, alias: 2, index: 2, understood: 9, at: FIRST + 1 },
    {
      ...common,
      id: 3,
      alias: 3,
      index: 1,
      understood: 2,
      at: FIRST + 2,
      technique: dependent(technique),
    },
  ];
}

function demonstration(mode: Case, student: number, technique: number) {
  const mistaken = mode === "ERROR" || mode === "TAUGHT" || mode === "SWAP";
  const parts = mistaken ? bad : moves;
  const witness = { student, meeting: 300, quality: 8000, parts };
  const practice = {
    actor: teacher,
    quality: 8000,
    account: teacher,
    kind: "PRACTICE" as const,
    technique,
    observers: [],
  };
  return [
    { ...practice, id: 4, at: FIRST + 25, technique: dependent(technique) },
    { ...practice, id: 5, at: FIRST + 50 },
    { ...practice, id: 6, at: FIRST + 80 },
    { ...practice, id: 7, at: FIRST + 110, technique: dependent(technique) },
    ...(mode === "LEFT"
      ? [{ kind: "LEAVE" as const, actor: teacher, id: 8, at: FIRST + 115 }]
      : []),
    { ...practice, id: 9, kind: "USE" as const, at: FIRST + 140, observers: [witness] },
  ];
}

function course(mode: Case, student: number, technique: number): VillageSkillRequest["events"] {
  const correct = ["TAUGHT", "SWAP", "LEFT"].includes(mode);
  const lesson = {
    kind: "TEACH" as const,
    technique,
    student,
    actor: teacher,
    quality: 8000,
    parts: moves,
    meeting: 301,
  };
  const trial = { actor: student, account: student, technique, quality: 8000, observers: [] };
  return [
    ...(correct ? [{ ...lesson, id: 10, at: FIRST + 170 }] : []),
    { ...trial, id: 11, at: FIRST + 200, kind: "IMITATE" },
    { ...trial, id: 12, at: FIRST + 230, kind: "PRACTICE" },
    { ...trial, id: 13, at: FIRST + 260, kind: "USE" },
    { ...lesson, id: 14, at: FIRST + 290, meeting: 302, student: 0, actor: student },
    { ...trial, id: 15, at: FIRST + 320, actor: 0, account: 0, kind: "PRACTICE" },
    { ...trial, id: 16, at: FIRST + 350, actor: 0, account: 0, kind: "USE" },
  ];
}

function document(mode: Case, student: number, id: number): VillageSkillRequest {
  const catalog = [
    { ...setting, id, steps: [4, 9], prerequisites: [] },
    { ...setting, id: dependent(id), steps: [2], prerequisites: [id] },
  ];
  return {
    formatVersion: 1,
    at: NOW,
    catalog: id === 10 ? catalog : catalog.toReversed(),
    events: [...opening(id), ...demonstration(mode, student, id), ...course(mode, student, id)],
  };
}

export function classroomCase(mode: Case, reopen = false, id = 10) {
  const { life, family, foundation, parents, adopters } = families(reopen);
  const episodes = manuals(id, reopen);
  const student = mode === "SWAP" ? 8 : 2;
  const formations = [0, 2, 4, 8].map((resident) =>
    must(
      formVillageTraits(
        { life, family, episodes },
        { formatVersion: 1, resident, experiences: [] },
      ),
    ),
  );
  const visits = classroom(foundation, student, mode === "LATE");
  const ledger = materials(foundation, reopen);
  const context = { foundation, episodes, formations, visits, ledger };
  const input = document(mode, student, id);
  return {
    context,
    parents,
    adopters,
    student,
    journal: input,
    input: reopen ? saved(input) : input,
  };
}
