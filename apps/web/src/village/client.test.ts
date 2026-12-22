import { expect, it } from "vitest";
import { connections, onward, resume } from "../../test/village.ts";

it("given a pending batch when pausing then the clock only moves after confirmation and no next batch is sent", async () => {
  const { client, sent, confirm } = await connections();
  client.send(onward);
  client.stop("PAUSE");
  expect(client.state()).toMatchObject({ phase: "PAUSING", view: { revision: 1, at: 0 } });
  await confirm();
  expect(client.state()).toMatchObject({ phase: "PAUSED", view: { revision: 2, at: 7776000 } });
  expect(sent).toHaveLength(2);
  client.send(resume);
  await confirm();
  expect(client.state()).toMatchObject({ phase: "RUNNING", view: { revision: 3, at: 15552000 } });
  expect(sent).toHaveLength(4);
});

it("given a pending cancellation when the worker finishes then no progress beyond the confirmed batch is displayed", async () => {
  const { client, sent, confirm } = await connections();
  client.send(onward);
  client.stop("CANCEL");
  expect(client.state()).toMatchObject({ phase: "CANCELLING", view: { revision: 1, at: 0 } });
  await confirm();
  expect(client.state()).toMatchObject({
    phase: "CANCELLED",
    view: { revision: 2, date: "01/04/0001" },
  });
  expect(sent).toHaveLength(2);
});

it("given an older answer or a foreign revision when advancing then neither replaces the confirmed state", async () => {
  const { client, deliver } = await connections();
  client.send(onward);
  const view = client.state().view;
  deliver({ v: 1, id: 1, ok: true, view });
  expect(client.state().phase).toBe("RUNNING");
  deliver({ v: 1, id: 2, ok: true, view: { ...view, revision: 4 } });
  expect(client.state()).toMatchObject({
    phase: "FAILED",
    error: "PROTOCOL",
    view: { revision: 1, at: 0 },
  });
});

it("given a crashed worker when observing the error then the previous date remains recoverable", async () => {
  const { client, port } = await connections();
  client.send(onward);
  port.onerror?.();
  expect(client.state()).toMatchObject({
    phase: "FAILED",
    error: "WORKER",
    view: { revision: 1, date: "01/01/0001" },
  });
  client.close();
  expect(port.terminate).toHaveBeenCalled();
});

it("given an inconsistent date label when the worker replies then the clock stays at the confirmed instant", async () => {
  const { client, deliver } = await connections();
  const view = client.state().view;
  client.send({ kind: "OPEN", campaign: 133 });
  deliver({ v: 1, id: 2, ok: true, view: { ...view, date: "01/01/0002" } });
  expect(client.state()).toMatchObject({
    phase: "FAILED",
    error: "PROTOCOL",
    view: { revision: 1, at: 0, date: "01/01/0001" },
  });
});

it.each([
  { date: "02/04/0001", days: 91, targetDate: "01/01/0002", targetDays: 365 },
  { date: "01/04/0001", days: 90, targetDate: "02/01/0002", targetDays: 366 },
])(
  "given an advance when the worker returns day $days toward day $targetDays then the original cut remains visible",
  async ({ date, days, targetDate, targetDays }) => {
    const { client, deliver } = await connections();
    const view = client.state().view;
    client.send(onward);
    deliver({
      v: 1,
      id: 2,
      ok: true,
      view: {
        ...view,
        revision: 2,
        date,
        targetDate,
        at: days * 86400,
        target: targetDays * 86400,
        personDays: days * 100,
      },
    });
    expect(client.state()).toMatchObject({
      phase: "FAILED",
      error: "PROTOCOL",
      view: { revision: 1, at: 0 },
    });
  },
);

it("given a resume when the original start changes then the progress denominator stays intact", async () => {
  const { client, deliver, confirm } = await connections();
  client.send(onward);
  client.stop("PAUSE");
  await confirm();
  client.send(resume);
  const view = client.state().view;
  deliver({
    v: 1,
    id: 3,
    ok: true,
    view: {
      ...view,
      revision: 3,
      from: 7776000,
      at: 15552000,
      date: "30/06/0001",
      personDays: 18000,
    },
  });
  expect(client.state()).toMatchObject({
    phase: "FAILED",
    error: "PROTOCOL",
    view: { revision: 2, from: 0, at: 7776000 },
  });
});
