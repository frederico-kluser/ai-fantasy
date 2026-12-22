import { it, expect } from "vitest";
import { value } from "../../test/support/village.ts";
import { accountId, resourceId } from "../../test/support/village-ledgers.ts";
import { NOW } from "../../test/support/village-outcomes.ts";
import { THINK, apprentice } from "../../test/support/village-plans.ts";
import {
  FIRST,
  SECOND,
  BEGIN,
  AGAIN,
  BASE,
  WATCH,
  SHOW,
  TEACH,
  COPY,
  TRY,
  USE,
  PASS,
  LEAVE,
  JOB,
  METHOD,
  personal,
  skill,
  curriculum,
  dependencies,
  school,
} from "../../test/support/village-skills.ts";
import { composeLearnedVillagePlan, replayVillageSkills } from "../index.ts";
import { hashState } from "../session/hash.ts";
import { balanceOf, ledgerReport } from "./ledger.ts";

const world = school();
const taught = [...BASE, TEACH, TRY];
const request = { ...THINK, actions: [JOB] };
const wrong = [
  { index: 1, understood: 8 },
  { index: 2, understood: 9 },
];
const mistaken = { ...SHOW, observers: [{ ...WATCH, parts: wrong }] };

function run(events: readonly unknown[], context = world, at = NOW) {
  return value(replayVillageSkills(context, curriculum(events, at)));
}
function plan(result: ReturnType<typeof run>, at = NOW) {
  return value(
    composeLearnedVillagePlan(apprentice(undefined, at), personal(result), { ...request, at }),
  );
}
function left(result: ReturnType<typeof run>) {
  return balanceOf(result.ledger, accountId(0), resourceId(2));
}

it("given the end of a demonstration when a sibling is merely nearby then only the observer recalls the visible part", () => {
  const result = run(BASE);
  expect(skill(result)).toMatchObject({
    id: 10,
    status: "PARTIAL",
    canTeach: false,
    parts: [
      {
        index: 2,
        observed: 9,
        understood: 9,
        quality: 8000,
        via: "SEEN",
        by: 2,
        meeting: 50,
        source: 4,
      },
    ],
  });
  expect(personal(result, 1).skills).toEqual([]);
  expect(skill(result, 2)).toMatchObject({ status: "KNOWN", dexterity: 3140, canTeach: true });
  expect(plan(result).selected.source).toBe("WAIT");
});

it("given a fragment when imitating then the attempt uses material without conferring mastery", () => {
  const result = run([...BASE, COPY, TRY]);
  expect(left(result)).toBe(9);
  expect(result.receipts.at(-1)?.reason).toBe("INCOMPLETE");
  expect(skill(result).attempts).toMatchObject([{ kind: "IMITATE", correct: false }]);
  expect(skill(result).learnedAt).toBeNull();
});

it("given a full demonstration or teaching when the first practice succeeds then use the perceived mode and preserve the source", () => {
  const seen = run([...BASE, SHOW, TRY]);
  const lesson = run(taught);
  expect(skill(seen)).toMatchObject({ dexterity: 2600, canTeach: false, status: "KNOWN" });
  expect(skill(lesson)).toMatchObject({
    dexterity: 3800,
    canTeach: true,
    status: "KNOWN",
    learnedAt: TRY.at,
    cause: 8,
  });
  expect(skill(lesson).parts).toMatchObject([
    { by: 2, via: "TAUGHT", source: 6 },
    { by: 2, via: "TAUGHT", source: 6 },
  ]);
  expect(lesson.receipts.find((row) => row.event === 6)).toMatchObject({
    seconds: 20,
    reason: null,
  });
  expect(plan(lesson).route?.steps).toEqual([{ ...JOB, owner: 0, learnedAt: TRY.at, cause: 8 }]);
});

it("given exposure and imitation without independent practice when requesting a job then the planner still has no learned method", () => {
  const result = run([...BASE, TEACH, COPY]);
  expect(skill(result)).toMatchObject({ status: "READY", canTeach: false, learnedAt: null });
  expect(plan(result).selected.source).toBe("WAIT");
  expect(composeLearnedVillagePlan(apprentice(), personal(result, 2), request).ok).toBe(false);
  expect(
    composeLearnedVillagePlan(apprentice(), personal(result), {
      ...request,
      actions: [{ ...JOB, owner: 0 }],
    }).ok,
  ).toBe(false);
});

it("given a misread gesture when positive feedback rewards a failed practice then the error is costly and can be transmitted", () => {
  const demo = {
    ...TRY,
    at: USE.at,
    observers: [{ ...WATCH, student: 1, meeting: 53, parts: wrong }],
  };
  const result = run([...BASE, mistaken, demo]);
  expect(skill(result)).toMatchObject({ status: "READY", dexterity: 2600, learnedAt: null });
  expect(skill(result).attempts).toMatchObject([{ correct: false, quality: 8000, operation: 8 }]);
  expect(skill(result, 1).parts[0]).toMatchObject({ by: 0, observed: 8, understood: 8 });
  expect(left(result)).toBe(9);
  expect(ledgerReport(result.ledger).closes).toBe(true);
});

it("given a correction when the learner practices and later uses it then the new generation can be taught but must practise", () => {
  const result = run([...BASE, mistaken, TEACH, TRY, USE, PASS]);
  expect(skill(result)).toMatchObject({ status: "KNOWN", lastUse: USE.at, learnedAt: TRY.at });
  expect(skill(result).history[1]).toMatchObject({ observed: 4, understood: 8 });
  expect(skill(result, 1)).toMatchObject({ status: "READY", learnedAt: null, canTeach: false });
  expect(skill(result, 1).parts[0]).toMatchObject({ by: 0, meeting: 54, understood: 4 });
  expect(result.receipts.find((row) => row.event === 9)).toMatchObject({ units: 1 });
  expect(left(result)).toBe(8);
});

it("given departure before instruction when no one else practised then the craft can disappear locally", () => {
  const lost = run([...BASE, LEAVE, TEACH]);
  expect(lost.receipts.at(-1)?.reason).toBe("LEFT");
  expect(personal(lost, 2).active).toBe(false);
  expect(skill(lost, 2).canTeach).toBe(false);
  expect(skill(lost).status).toBe("PARTIAL");
  expect(personal(lost, 1).skills).toEqual([]);
});

it("given a missing teacher or no contact or overlapping actions when teaching then a name alone cannot grant skill", () => {
  const weak = run([FIRST, SECOND, BEGIN, TEACH]);
  expect(weak.receipts.at(-1)?.reason).toBe("UNQUALIFIED");
  const absent = run([...BASE, { ...TEACH, student: 1 }]);
  expect(absent.receipts.at(-1)?.reason).toBe("NO_CONTACT");
  expect(personal(absent, 1).skills).toEqual([]);
  expect(run([...BASE, TEACH, { ...TRY, at: TEACH.at + 1 }]).receipts.at(-1)?.reason).toBe("BUSY");
});

it("given missing equipment or material when trying then availability is checked against the actual account", () => {
  const noTool = run(taught, school(NOW, false));
  const empty = run(taught, school(NOW, true, 0));
  expect(noTool.receipts.at(-1)?.reason).toBe("TOOL");
  expect(empty.receipts.at(-1)?.reason).toBe("MATERIAL");
  expect(left(noTool)).toBe(10);
  expect(run([...BASE, TEACH, { ...TRY, account: 2 }]).receipts.at(-1)?.reason).toBe("ACCOUNT");
  expect(run([...BASE, TEACH, USE]).receipts.at(-1)?.reason).toBe("UNQUALIFIED");
});

it("given a certified learner when the retention window elapses then the action no longer reaches the planner", () => {
  const known = run(taught);
  const until = skill(known).parts[0]?.expiresAt ?? 0;
  const before = run(taught, school(until - 1), until - 1);
  const after = run(taught, school(until), until);
  expect(skill(before).status).toBe("KNOWN");
  expect(plan(before, until - 1).selected.id).toBe(10);
  expect(skill(after)).toMatchObject({
    status: "LOST",
    parts: [],
    learnedAt: null,
    canTeach: false,
  });
  expect(skill(after).attempts).toEqual(skill(known).attempts);
  expect(plan(after, until).selected.source).toBe("WAIT");
});

it("given untrusted sources when preparing lessons then wrong owners, duplicate receipts and future data are refused", () => {
  expect(replayVillageSkills(world, curriculum([{ ...FIRST, actor: 1 }])).ok).toBe(false);
  expect(replayVillageSkills(world, curriculum([FIRST, { ...FIRST, id: 12 }])).ok).toBe(false);
  expect(replayVillageSkills(world, curriculum([FIRST, { ...SECOND, id: 1 }])).ok).toBe(false);
  expect(replayVillageSkills(world, curriculum([{ ...BEGIN, at: NOW + 1 }])).ok).toBe(false);
  expect(replayVillageSkills(world, { ...curriculum(BASE), formatVersion: 2 }).ok).toBe(false);
  expect(replayVillageSkills(world, curriculum([{ ...FIRST, privatePlan: 7 }])).ok).toBe(false);
});

it("given mandatory prerequisites when loading techniques then cycles, dangling references and missing practice are distinct", () => {
  const second = { ...METHOD, id: 20 };
  const dependent = { ...METHOD, prerequisites: [20] };
  expect(replayVillageSkills(world, curriculum([], NOW, [dependent])).ok).toBe(false);
  expect(
    replayVillageSkills(world, curriculum([], NOW, [dependent, { ...second, prerequisites: [10] }]))
      .ok,
  ).toBe(false);
  const blocked = value(
    replayVillageSkills(world, curriculum([FIRST, SECOND, BEGIN], NOW, [dependent, second])),
  );
  expect(blocked.receipts.at(-1)?.reason).toBe("PREREQUISITE");
  expect(blocked.ledger).toStrictEqual(world.ledger);
});

it("given shuffled events when reopening then practice and the final journal remain canonical", () => {
  const events = [...taught, USE, PASS];
  const before = hashState(world.ledger);
  const result = run(events);
  const raw = JSON.parse(JSON.stringify(curriculum(events.toReversed()))) as unknown;
  expect(value(replayVillageSkills(world, raw))).toStrictEqual(result);
  expect(hashState(world.ledger)).toBe(before);
  expect(replayVillageSkills({ ...world, ledger: result.ledger }, curriculum(events)).ok).toBe(
    false,
  );
});

it("given partial sight when only the teacher's feedback changes then no rating or hidden equipment reaches the apprentice", () => {
  const lower = run([FIRST, SECOND, { ...BEGIN, quality: 5000 }, AGAIN]);
  const standard = run(BASE);
  expect(skill(lower, 2).dexterity).not.toBe(skill(standard, 2).dexterity);
  expect(personal(lower)).toEqual(personal(standard));
  expect(skill(lower).tool).toBeNull();
});

it("given an early gesture when the demonstration has not finished then an imitation cannot start retroactively", () => {
  const start = { ...SHOW, observers: [{ ...WATCH, parts: [{ index: 1, understood: 4 }] }] };
  const premature = run([FIRST, SECOND, BEGIN, start, { ...COPY, at: SHOW.at + 10 }]);
  expect(premature.receipts.at(-1)?.reason).toBe("BUSY");
  expect(skill(premature).parts).toMatchObject([
    { index: 1, at: SHOW.at - 10, receivedAt: SHOW.at },
  ]);
  expect(left(premature)).toBe(10);
});

it("given another technique with identical gestures when applying the first technique's practice then keep experience separate", () => {
  const other = { ...METHOD, id: 99 };
  const events = [...taught, { ...USE, technique: 99 }];
  const result = value(replayVillageSkills(world, curriculum(events, NOW, [METHOD, other])));
  expect(result.receipts.at(-1)?.reason).toBe("UNQUALIFIED");
  expect(personal(result).skills).toHaveLength(1);
  expect(skill(result).attempts).toHaveLength(1);
  expect(left(result)).toBe(9);
});

it("given sixteen distinct prerequisites when one is added then the profile refuses the wider catalog", () => {
  expect(replayVillageSkills(world, curriculum([], NOW, dependencies(16))).ok).toBe(true);
  expect(replayVillageSkills(world, curriculum([], NOW, dependencies(17))).ok).toBe(false);
});
