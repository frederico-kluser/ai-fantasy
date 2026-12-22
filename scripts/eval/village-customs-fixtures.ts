/** CUL-01 uses the same family, instruction, material receipts and attention as MEN-07. */
import {
  advanceLife,
  consolidateArchiveFact,
  emptyVillageArchive,
  indexVillageClaims,
  parseVillageArchive,
  parseVillageFamily,
  recordArchiveNews,
  recordFamilyEvents,
  replayVillageSkills,
  villageRelationshipAt,
  type ArchiveField,
  type VillageArchive,
  type VillageCustomRequest,
} from "@ai-fantasy/engine";
import { instantOf, meeting, must, residentOf } from "./village-encounter-fixtures.ts";
import { familyRoleChanges, openFamilyScenario } from "./village-family.ts";
import { NOW } from "./village-plans-fixtures.ts";
import { classroomCase, FIRST } from "./village-skills-fixtures.ts";

export const FIRST_CHOICE = NOW - 300;
export const SECOND_CHOICE = NOW - 100;
const group = { id: 1, resident: 2, from: 0, until: null, group: 1 };
const local = {
  id: 1,
  group: 1,
  founder: 4,
  since: 1,
  until: null,
  practice: 1,
  expected: "DO",
} as const;
const occasion = { id: 1, at: FIRST_CHOICE, practice: 1, meeting: 400, other: null };
export const input: VillageCustomRequest = {
  formatVersion: 1,
  resident: 2,
  practices: [{ id: 1, kind: "GESTURE", technique: 10, index: 2, gesture: 9 }],
  memberships: [
    group,
    { ...group, id: 2, resident: 4 },
    { ...group, id: 3, resident: 8, group: 2 },
    { ...group, id: 4, group: 2 },
  ],
  norms: [local, { ...local, id: 2, group: 2, founder: 8, expected: "REFUSE" }],
  occasions: [occasion, { ...occasion, id: 2, at: SECOND_CHOICE }],
};
export const threat = { norm: 1, issuer: 4, at: NOW - 400, cost: 5, cause: 1 };
export const rival = { ...threat, norm: 2, issuer: 8, cause: 2 };
export const withdrawal = { ...threat, cost: 0, at: NOW - 200, cause: 3 };

export function saved(value: unknown): unknown {
  return JSON.parse(JSON.stringify(value)) as unknown;
}

function add(archive: VillageArchive, note: typeof threat) {
  const at = instantOf(note.at);
  const resident = residentOf(input.resident);
  const attributes = ["FLAG", "COUNT", "TERM", "AMOUNT", "VALUE"] as const;
  const data = [8801, note.norm, note.issuer, note.cost, note.cause];
  const fields = attributes.map((attribute, i): ArchiveField => ({
    attribute,
    value: data[i] ?? 0,
    visibleAt: at,
    origin: "DIRECT_HISTORY",
    subject: { kind: "RESIDENT", resident },
    cause: null,
    readers: [{ kind: "RESIDENT", resident }],
  }));
  const row = must(
    consolidateArchiveFact(archive, {
      author: { kind: "AUTHORITY", authority: "ENGINE" },
      participants: [resident],
      causes: [],
      kind: "OBSERVATION",
      occurredAt: at,
      consolidatedAt: at,
      fields,
    }),
  );
  return must(
    recordArchiveNews(row.archive, {
      source: { kind: "FACT", fact: row.fact.id, perspective: "DIRECT", perceivedAt: at },
      receipt: { resident, receivedAt: at },
      allegedVersion: { version: 1, origin: "DIRECT_HISTORY" },
    }),
  ).archive;
}

export function messages(notes: (typeof threat)[], reopen = false) {
  const opened = notes.reduce(add, emptyVillageArchive());
  return reopen ? must(parseVillageArchive(saved(opened))) : opened;
}

function learner(reopen: boolean) {
  const seed = openFamilyScenario();
  const life = must(advanceLife(seed.life, instantOf(NOW)));
  const initial = must(recordFamilyEvents(life, seed.family, familyRoleChanges(seed).initial));
  return reopen ? must(parseVillageFamily(saved(initial), life)) : initial;
}

function regard(trust: number, reopen: boolean) {
  const archive = emptyVillageArchive();
  const claims = must(indexVillageClaims(archive, { formatVersion: 1, claims: [] }));
  const raw = {
    formatVersion: 1,
    resident: 2,
    other: 4,
    since: 0,
    trust,
    disputes: [],
    promises: [],
  };
  return must(
    villageRelationshipAt(
      { archive, claims, exchanges: [] },
      reopen ? saved(raw) : raw,
      instantOf(FIRST + 170),
    ),
  );
}

export function course(quality: number | null, trust = 4000, reopen = false) {
  const { journal, context } = classroomCase("TAUGHT", reopen);
  const visits = meeting(context.foundation, context.visits, 400, [0, 2, 4, 8], [FIRST + 400, NOW]);
  const events = journal.events
    .filter((row) => row.id <= (quality === null ? 10 : 12))
    .map((row) =>
      row.kind === "PRACTICE" && row.id === 12 ? { ...row, quality: quality ?? 0 } : row,
    );
  const source = { ...journal, events };
  const skills = must(replayVillageSkills({ ...context, visits }, reopen ? saved(source) : source));
  const relationships = [regard(trust, reopen)];
  return { foundation: context.foundation, visits, skills, relationships, family: learner(reopen) };
}
