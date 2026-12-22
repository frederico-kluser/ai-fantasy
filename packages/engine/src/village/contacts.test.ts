import { expect, it } from "vitest";
import { indexVillageContacts, scanVillageContacts } from "./contacts.ts";
import { forwardedFragment } from "../../test/support/village-episodes.ts";
import { value } from "../../test/support/village.ts";
import {
  source,
  plan,
  query,
  atSquare,
  withNews,
  scheduled,
  simultaneous,
  task,
  family,
  known,
} from "../../test/support/village-contacts.ts";

it("given an isolated resident when the first occupancy ends then waiting remains the only choice", () => {
  const cut = value(indexVillageContacts(source, { ...plan, at: 1 }));
  const read = value(cut.choose({ ...query, resident: 99 }));
  expect(read.decision.options).toHaveLength(1);
  expect(read.decision.fact).toMatchObject({ kind: "WAIT", resident: 99, contact: null });
  expect(read.decision.draw.mass).toBe(1);
});

it("given a fair when looking up the first resident then all 59 peers and the wait retain the reference weights and receipt", () => {
  const fair = atSquare(60);
  const indexed = value(indexVillageContacts(fair, plan));
  const full = value(scanVillageContacts(fair, plan));
  const result = value(indexed.choose(query));
  expect(result.decision).toStrictEqual(value(full.choose(query)).decision);
  expect(result.decision.options).toHaveLength(60);
  expect(result.decision.draw.mass).toBe(119);
  expect(result.decision.options[1]).toMatchObject({ contact: 1, present: true, weight: 2 });
  expect(indexed.counts.presences).toBe(60);
  expect(indexed.counts.residents).toBe(100);
});

it("given a confirmed meeting when attention is occupied then the competing contacts remain visible at zero weight", () => {
  const index = value(indexVillageContacts(atSquare(3, true), plan));
  const result = value(index.choose(query)).decision;
  expect(result.options[2]).toMatchObject({ contact: 2, reason: "OCCUPIED", weight: 0 });
  expect(result.fact.kind).toBe("WAIT");
});

it("given a remote assignment when its deadline arrives then it survives the lack of a local encounter", () => {
  const index = value(indexVillageContacts(scheduled(), { ...plan, tasks: [task] }));
  const option = value(index.choose(query)).decision.options[1];
  expect(option).toMatchObject({
    contact: 98,
    present: false,
    work: [501],
    weight: 5,
    reason: null,
  });
});

it("given a future deadline when reading the queue then no early contact is invented", () => {
  const index = value(indexVillageContacts(scheduled(101), { ...plan, tasks: [task] }));
  expect(value(index.choose(query)).decision).toMatchObject({ next: 101, fact: { kind: "WAIT" } });
});

it("given a cancelled job when the snapshot is rebuilt then neither a deadline nor a peer survives", () => {
  const index = value(indexVillageContacts(scheduled(100, true), { ...plan, tasks: [task] }));
  expect(value(index.choose(query)).decision).toStrictEqual(
    value(value(indexVillageContacts(source, plan)).choose(query)).decision,
  );
});

it("given a named relay when the name is learned then only the informed resident finds the teller", () => {
  const named = value(indexVillageContacts(withNews(true), { ...plan, at: 101 }));
  const hidden = value(indexVillageContacts(withNews(false), { ...plan, at: 101 }));
  const observer = { ...query, resident: 2 };
  expect(value(named.choose(observer)).decision.options[1]).toMatchObject({
    contact: 1,
    news: 1,
    present: false,
    reason: "AWAY",
    weight: 0,
  });
  expect(value(hidden.choose(observer)).decision.options).toHaveLength(1);
  expect(value(named.choose(query)).decision).toStrictEqual(value(hidden.choose(query)).decision);
});

it("given a private report when reading before it arrives then no source is inferred", () => {
  const index = value(indexVillageContacts(withNews(true), { ...plan, at: 100 }));
  expect(value(index.choose({ ...query, resident: 2 })).decision.options).toHaveLength(1);
});

it("given known kin after twenty years when reunited then the two paths produce just one contact", () => {
  const context = atSquare(100);
  const cut = { ...plan, kin: [known], at: 630720000 };
  const read = { ...query, resident: family.parent };
  const result = value(value(indexVillageContacts(context, cut)).choose(read));
  expect(result.decision.options).toHaveLength(100);
  expect(result.decision.options).toContainEqual(
    expect.objectContaining({ contact: family.child, present: true, family: true, weight: 4 }),
  );
  expect(result.decision).toStrictEqual(
    value(value(scanVillageContacts(context, cut)).choose(read)).decision,
  );
});

it("given an invented family tie when building the index then the revision is refused", () => {
  expect(
    indexVillageContacts(source, { ...plan, kin: [{ resident: 0, contact: 1, since: 0 }] }),
  ).toMatchObject({ ok: false, error: { code: "INVALID_KIN" } });
});

it("given an unknown resident when asking for contacts then no view escapes", () => {
  const index = value(indexVillageContacts(source, plan));
  expect(index.choose({ ...query, resident: 100 })).toStrictEqual({
    ok: false,
    error: { code: "INVALID_OBSERVER" },
  });
});

it("given a low fidelity fragment when the name fades then the index cannot recover the private source", () => {
  const index = value(indexVillageContacts(withNews(true, forwardedFragment()), plan));
  expect(value(index.choose({ ...query, resident: 2 })).decision.options).toHaveLength(1);
});

it("given a stale revision when the new deadline lacks its own binding then the reader refuses the partial snapshot", () => {
  expect(
    indexVillageContacts(scheduled(), { ...plan, tasks: [{ ...task, revision: 2 }] }),
  ).toMatchObject({ ok: false, error: { code: "INVALID_TASK" } });
});

it("given a duplicate assignment when indexing a deadline then it cannot count twice", () => {
  expect(indexVillageContacts(scheduled(), { ...plan, tasks: [task, task] })).toMatchObject({
    ok: false,
    error: { code: "INVALID_TASK" },
  });
});

it("given two households when reading a known parent before disclosure then no family bonus appears", () => {
  const index = value(indexVillageContacts(source, { ...plan, kin: [{ ...known, since: 101 }] }));
  const read = value(index.choose({ ...query, resident: family.parent }));
  expect(read.decision.options).toHaveLength(1);
});

it("given a malformed cut when indexing contacts then the coordinator gets a validation error", () => {
  expect(indexVillageContacts(source, { ...plan, at: 0.5 })).toStrictEqual({
    ok: false,
    error: { code: "INVALID_CUT" },
  });
});

it("given a fair when reading a resident outside it then another household's presence is never traversed", () => {
  const fair = atSquare(60);
  const indexed = value(indexVillageContacts(fair, plan));
  const full = value(scanVillageContacts(fair, plan));
  const isolated = { ...query, resident: 99 };
  const result = value(indexed.choose(isolated));
  expect(result.decision).toStrictEqual(value(full.choose(isolated)).decision);
  expect(result.inspected).toBeLessThan(value(full.choose(isolated)).inspected);
});

it("given two simultaneous tasks with the same peer when deciding then phases precede ids without boosting the weight twice", () => {
  const cut = { ...plan, tasks: [task, { ...task, eventId: 502 }] };
  const index = value(indexVillageContacts(simultaneous(), cut));
  const read = value(index.choose(query)).decision;
  expect(read.options[1]).toMatchObject({ contact: 98, work: [502, 501], weight: 5 });
  expect(read).toStrictEqual(
    value(value(scanVillageContacts(simultaneous(), cut)).choose(query)).decision,
  );
});
