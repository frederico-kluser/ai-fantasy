/** Authorize each numbered example at the cut at which this resident received it. */
import { TENDENCY_RATE } from "../domain/constants.ts";
import { div, mulBp } from "../domain/math.ts";
import { err, ok } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import { villageEpisodeAt, type VillageMemoryEpisode } from "./episodes.ts";
import { ageInYears } from "./events.ts";
import { familyAt, type FamilyVariation, type VillageFamily } from "./family.ts";
import type {
  Exercise,
  FormationResult,
  Practice,
  VillageFormationContext,
} from "./formation-profile.ts";

interface Student extends VillageFormationContext {
  readonly family: VillageFamily;
  readonly variation: FamilyVariation;
  readonly birth: Instant;
}

function compatible(channel: Exercise["channel"], copy: VillageMemoryEpisode): boolean {
  if (channel === "LESSON") return copy.perspective === "TOLD" && copy.reportedBy !== null;
  if (channel === "MODEL") return copy.perspective === "SEEN";
  return copy.perspective === "DIRECT";
}

function receipt(student: Student, row: Exercise): VillageMemoryEpisode | null {
  const resident = student.variation.resident;
  const view = student.episodes.read({ observer: { kind: "RESIDENT", resident }, at: row.at });
  if (!view.ok) return null;
  const copy = villageEpisodeAt(view.value, row.alias);
  if (copy?.kind !== "MEMORY" || copy.receivedAt !== row.at) return null;
  if (!compatible(row.channel, copy)) return null;
  const person = copy.reportedBy;
  if (person === resident || (person !== null && !student.family.variation[person])) return null;
  return copy;
}

function responseRate(sensitivity: number, caregiver: boolean, age: number): number {
  const rate = TENDENCY_RATE + div(sensitivity - 5000, 10);
  if (age >= 18) return div(rate, 2);
  return caregiver ? rate + 250 : rate;
}

function exerciseNumber(copy: VillageMemoryEpisode): number | null {
  const numbers = copy.details.filter((detail) => detail.attribute === "COUNT");
  const serial = numbers[0]?.value;
  return numbers.length === 1 && serial !== undefined && serial > 0 ? serial : null;
}

function practice(student: Student, row: Exercise): Practice | null {
  const { family, life, variation } = student;
  if (row.at < family.since || row.at > family.instant) return null;
  const copy = receipt(student, row);
  if (copy === null) return null;
  const exercise = exerciseNumber(copy);
  if (exercise === null) return null;
  const age = ageInYears(life.calendar, student.birth, row.at);
  if (!age.ok) return null;
  const { reportedBy: person, importance, fidelity } = copy;
  const caregiver =
    person !== null &&
    familyAt(family, variation.resident, row.at)?.caregivers.includes(person) === true;
  const sensitivity = row.channel === "HABIT" ? variation.rhythm : variation.novelty;
  const response = responseRate(sensitivity.value, caregiver, age.value);
  const rate = mulBp(mulBp(response, importance), fidelity);
  if (rate === 0) return null;
  return {
    ...row,
    exercise,
    age: age.value,
    person,
    caregiver,
    importance,
    fidelity,
    rate,
  };
}

/** No echo of an already numbered exercise can add a second qualifying practice. */
export function practicesOf(
  student: Student,
  rows: readonly Exercise[],
): FormationResult<Practice[]> {
  const seen = new Set<number>();
  const practices: Practice[] = [];
  for (const row of rows.toSorted((a, b) => a.at - b.at || a.alias - b.alias)) {
    const current = practice(student, row);
    if (current === null) return err({ code: "INVALID_EXPERIENCE" });
    if (seen.has(current.exercise)) return err({ code: "DUPLICATE_EXERCISE" });
    seen.add(current.exercise);
    practices.push(current);
  }
  return ok(practices);
}
