/** Historical MEN-07 cuts use the personal trail. A later assessment cannot qualify an earlier act. */
import { clampInt, div } from "../domain/math.ts";
import type { Instant } from "./calendar.ts";
import type { Example, Experience, Exposure, Practice, Scope, Skill } from "./custom-schema.ts";
import { relationship, shared } from "./custom-scope.ts";
import { familyAt } from "./family.ts";

function remembered(skill: Skill, practice: Practice, at: number) {
  const seen = skill.history.findLast((x) => x.index === practice.index && x.receivedAt <= at);
  if (!seen || seen.understood !== practice.gesture) return null;
  const retention = seen.expiresAt - seen.at;
  let expires = seen.expiresAt;
  for (const trial of skill.attempts) {
    if (trial.at > at || trial.at >= expires) break;
    if (trial.at >= seen.receivedAt && trial.sources.includes(seen.source))
      expires = trial.at + retention;
  }
  return at < expires ? seen : null;
}

function experience(skill: Skill, practice: Practice, at: number): Experience | null {
  const matches = new Set(
    skill.history
      .filter(
        (x) =>
          x.receivedAt <= at && x.index === practice.index && x.understood === practice.gesture,
      )
      .map((x) => x.source),
  );
  const trial = skill.attempts.findLast(
    (x) => x.kind !== "IMITATE" && x.at <= at && matches.has(x.sources[practice.index - 1] ?? -1),
  );
  if (!trial) return null;
  const { at: when, quality, operation } = trial;
  return { at: when, quality, operation };
}

function example(scope: Scope, seen: Exposure): Example | null {
  const { source, meeting, at, by, via, receivedAt } = seen;
  const trace = { source, meeting, at, by, via, receivedAt };
  const blank = { ...trace, prestige: 0, caregiver: false, groups: [] };
  if (by === null || seen.observed !== seen.understood) return blank;
  const { resident } = scope.input;
  const family = familyAt(scope.context.family, resident, at as Instant);
  if (!family) return null;
  const caregiver = family.caregivers.some((id) => id === by);
  const groups = shared(scope, by, at);
  if (!caregiver && !groups.length) return blank;
  const view = relationship(scope, resident, by, receivedAt);
  if (!view) return null;
  const prestige = clampInt(div(view.trust + view.reputation, 2000), 0, 5);
  return { ...trace, caregiver, groups, prestige };
}

export function assessment(scope: Scope, practice: Practice, at: number) {
  const skill = scope.person.skills.find((s) => s.id === practice.technique);
  const seen = skill ? remembered(skill, practice, at) : null;
  const own = skill ? experience(skill, practice, at) : null;
  const approval = own ? div(own.quality - 5000, 1000) : 0;
  const model = seen ? example(scope, seen) : null;
  if (seen && !model) return null;
  const influence = model && !own ? model.prestige + Number(model.caregiver) : 0;
  return { approval, example: model, experience: own, influence };
}
