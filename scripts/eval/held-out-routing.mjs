/** Freezes pre-call rules and compares the archived holdout with its provisional labels. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, readdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import process from "node:process";
import { URL } from "node:url";

import { z } from "zod";

import { SOCIAL_DECISION_PROFILE } from "../../apps/server/src/config.ts";
import { interval, scoreModel, sum } from "./held-out-metrics.mjs";
import {
  attitudeCue,
  exactBoundary,
  MINIMUM_ACCURACY_BP,
  MINIMUM_SUPPORT,
  proposeSocialRoute,
  smoothedEvidence,
  SOCIAL_ATTITUDES,
  SOCIAL_ROUTING_VERSION,
} from "./social-routing.ts";

const directory = new URL("../../eval/social/decisions/", import.meta.url);
const probability = z.number().min(0).max(1);
const attitude = z.enum(SOCIAL_ATTITUDES);
const inputs = z.object({ id: z.string(), state: z.object({ trecho: z.string() }) });
const reviewed = inputs.extend({
  expected: z.object({
    atitude: attitude,
    limite_explicito: z.boolean(),
    tensao_observavel: z.int().min(0).max(8),
  }),
});
const decisions = z.object({
  atitude: z.object({
    choice: attitude,
    probabilities: z.record(attitude, probability).optional(),
  }),
  limite_explicito: z.object({ noul: probability }),
  tensao_observavel: z.object({
    score: z.number().min(0).max(8),
    probabilities: z.record(z.string(), probability).optional(),
  }),
});
const reference = z.object({
  id: z.string(),
  status: z.string(),
  datasetHash: z.string(),
  cells: z.array(
    z.object({
      caseId: z.string(),
      rep: z.union([z.literal(0), z.literal(1)]),
      status: z.string(),
      generationId: z.string().nullish(),
      answers: decisions.nullish(),
    }),
  ),
});
const receipts = z.array(
  z.object({
    generationId: z.string().nullish(),
    requestHash: z.string(),
    resolved: z.string().nullish(),
    provider: z.string().nullish(),
    costUsd: z.number().nonnegative().nullish(),
    inputTokens: z.int().nonnegative().nullish(),
    outputTokens: z.int().nonnegative().nullish(),
    status: z.number().nullable(),
  }),
);

async function json(path) {
  return JSON.parse(await readFile(path, "utf8"));
}

async function reviewedHoldout() {
  return z
    .object({ cases: z.array(reviewed).length(25) })
    .parse(await json(new URL("holdout.json", directory))).cases;
}

function familyOf(id) {
  return id.slice(0, 3);
}

function digest(record) {
  return createHash("sha256").update(JSON.stringify(record)).digest("hex");
}

function frozenPrediction(row, development) {
  const text = row.state.trecho;
  const proposed = attitudeCue(text);
  const family = familyOf(row.id);
  const bin = development.filter((e) => e.family === family && e.cue === proposed);
  const hits = bin.filter(({ label }) => label === proposed).length;
  const estimate = smoothedEvidence(hits, bin.length);
  const route = proposeSocialRoute({
    utterance: text,
    evidence: "classified",
    allowPaid: true,
    stats: { correct: hits, observed: bin.length },
    tableApproved: false,
  });
  return {
    id: row.id,
    family,
    proposed,
    exactBoundary: exactBoundary(text),
    fieldRoute: route.route,
    support: bin.length,
    accuracyBp: estimate,
    exploratoryTable:
      proposed !== null &&
      bin.length >= MINIMUM_SUPPORT &&
      estimate !== null &&
      estimate >= MINIMUM_ACCURACY_BP,
    bundle: "consult",
  };
}

async function freeze() {
  const raw = await json(new URL("holdout.json", directory));
  const input = z.object({ cases: z.array(inputs).length(25) }).parse(raw).cases;
  const train = z
    .object({ cases: z.array(reviewed) })
    .parse(await json(new URL("development.json", directory))).cases;
  const development = train.map((e) => ({
    family: familyOf(e.id),
    cue: attitudeCue(e.state.trecho),
    label: e.expected.atitude,
  }));
  return {
    policy: SOCIAL_ROUTING_VERSION,
    inputDigest: digest(input),
    policyDigest: digest({
      routeVersion: SOCIAL_ROUTING_VERSION,
      profile: SOCIAL_DECISION_PROFILE,
      source: await readFile(new URL("./social-routing.ts", import.meta.url), "utf8"),
      predictor: frozenPrediction.toString(),
      development,
    }),
    predictions: input.map((row) => frozenPrediction(row, development)),
  };
}

function repeatAgreement(cases, cells) {
  const pairs = cases
    .map(({ id }) => cells.filter(({ caseId }) => caseId === id))
    .filter((pair) => pair.length === 2);
  return {
    complete: pairs.length,
    agree: pairs.filter(([a, b]) => a.answers.atitude.choice === b.answers.atitude.choice).length,
  };
}

function compareRules(predictions, truth) {
  const exact = predictions.filter(({ exactBoundary }) => exactBoundary);
  const cue = predictions.filter(({ proposed }) => proposed !== null);
  const matching = cue.filter(({ id, proposed }) => truth.get(id).atitude === proposed).length;
  return {
    literal: {
      applicable: exact.length,
      correct: exact.filter(({ id }) => truth.get(id).limite_explicito).length,
    },
    cue: { applicable: cue.length, correct: matching, interval: interval(matching, cue.length) },
    exploratoryTable: predictions.filter((prediction) => prediction.exploratoryTable).length,
    physicalCallsAvoidable: predictions.filter(({ bundle }) => bundle !== "consult").length * 2,
  };
}

function summarize(cases, predictions, cells) {
  const truth = new Map(cases.map(({ id, expected }) => [id, expected]));
  const primary = cells
    .filter(({ rep }) => rep === 0)
    .map((cell) => ({ cell, truth: truth.get(cell.caseId) }));
  return {
    stories: cases.length,
    validCalls: cells.length,
    repetitions: repeatAgreement(cases, cells),
    ...scoreModel(primary),
    ...compareRules(predictions, truth),
    confirmedCellUsd: Number(sum(cells, (row) => row.costUsd).toFixed(7)),
  };
}

function summarizeFamilies(cases, predictions, cells) {
  return [...new Set(cases.map(({ id }) => familyOf(id)))].sort().map((family) => ({
    family,
    ...summarize(
      cases.filter(({ id }) => familyOf(id) === family),
      predictions.filter((prediction) => prediction.family === family),
      cells.filter(({ caseId }) => familyOf(caseId) === family),
    ),
    promotion: "inconclusive",
  }));
}

async function readCollection(folder) {
  const files = (await readdir(resolve(folder, "jev-runs"))).filter((file) =>
    file.endsWith(".json"),
  );
  assert.equal(files.length, 1, "exactly one run may consume this holdout");
  const run = reference.parse(await json(resolve(folder, "jev-runs", files[0])));
  const log = receipts.parse(await json(resolve(folder, "attempts.json")));
  const withId = log.filter(({ generationId }) => typeof generationId === "string");
  const tracked = new Map(withId.map((receipt) => [receipt.generationId, receipt]));
  assert.equal(tracked.size, withId.length, "a generation receipt is duplicated");
  const normalized = run.cells
    .filter(({ status, answers }) => status === "ok" && answers !== null)
    .flatMap((cell) => {
      const receipt = tracked.get(cell.generationId);
      if (typeof receipt?.costUsd !== "number" || !cell.answers) return [];
      assert(
        SOCIAL_DECISION_PROFILE.revisions.includes(receipt.resolved),
        "unexpected decision revision",
      );
      assert.equal(receipt.outputTokens, 0);
      return [{ ...cell, ...receipt, status: cell.status }];
    });
  assert.equal(
    new Set(normalized.map(({ caseId, rep }) => `${caseId}:${rep}`)).size,
    normalized.length,
  );
  return { run, log, normalized };
}

function accounting(log) {
  const confirmed = log.filter(({ costUsd }) => typeof costUsd === "number");
  return {
    attempts: log.length,
    confirmed: confirmed.length,
    uncertainReceipts: log.length - confirmed.length,
    confirmedUsd: Number(sum(confirmed, ({ costUsd }) => costUsd).toFixed(7)),
    inputTokens: sum(confirmed, ({ inputTokens }) => inputTokens ?? 0),
    outputTokens: sum(confirmed, ({ outputTokens }) => outputTokens ?? 0),
  };
}

function mismatches(cases, cells) {
  const truth = new Map(cases.map(({ id, expected }) => [id, expected]));
  return cells
    .filter(({ rep }) => rep === 0)
    .flatMap(({ caseId, answers }) => {
      const expected = truth.get(caseId);
      const predicted = {
        atitude: answers.atitude.choice,
        limite_explicito: answers.limite_explicito.noul >= 0.5,
      };
      const issues = Object.keys(predicted).filter((key) => predicted[key] !== expected[key]);
      return issues.length ? [{ caseId, issues, expected, predicted }] : [];
    });
}

function auditControls() {
  const direct = { utterance: "Não me toque.", evidence: "classified", allowPaid: true };
  const partial = { ...direct, evidence: "partial" };
  const noBudget = { ...direct, utterance: "A pessoa hesita.", allowPaid: false };
  const newFamily = { ...direct, utterance: "Posso ajudar?" };
  const controls = [direct, partial, noBudget, newFamily].map(proposeSocialRoute);
  assert.deepEqual(
    controls.map(({ route }) => route),
    ["exact", "abstain", "abstain", "consult"],
  );
  return controls.map(({ route }) => route);
}

async function assess(folder, frozen) {
  assert.deepEqual(await freeze(), frozen, "predictions or policy changed after freezing");
  const { run, log, normalized } = await readCollection(folder);
  const cases = await reviewedHoldout();
  assert(normalized.every(({ caseId }) => cases.some(({ id }) => id === caseId)));
  const totals = summarize(cases, frozen.predictions, normalized);
  const families = summarizeFamilies(cases, frozen.predictions, normalized);
  return {
    format: "social-decision-holdout@1",
    sourceRun: process.env.GITHUB_RUN_ID ?? null,
    evaluatorRun: run.id,
    datasetHash: run.datasetHash,
    totals,
    families,
    mismatches: mismatches(cases, normalized),
    auditControls: auditControls(),
    runStatus: run.status,
    accounting: accounting(log),
    freeze: {
      policy: frozen.policy,
      inputDigest: frozen.inputDigest,
      policyDigest: frozen.policyDigest,
    },
    predictions: frozen.predictions,
    cells: normalized,
  };
}

async function verifyArchive(path) {
  const archive = await json(path);
  const { predictions, ...frozen } = await freeze();
  const cases = await reviewedHoldout();
  const cells = archive.cells;
  assert.equal(archive.format, "social-decision-holdout@1");
  assert.deepEqual(archive.freeze, frozen);
  assert.deepEqual(archive.predictions, predictions);
  assert.deepEqual(archive.totals, summarize(cases, predictions, cells));
  assert.deepEqual(archive.families, summarizeFamilies(cases, predictions, cells));
  assert.deepEqual(archive.mismatches, mismatches(cases, cells));
  if (archive.accounting.uncertainReceipts === 0 && archive.accounting.confirmed === cells.length) {
    assert.equal(archive.accounting.confirmedUsd, archive.totals.confirmedCellUsd);
  }
  process.stdout.write(`${cases.length} archived stories, ${cells.length} reconciled cells.\n`);
}

const [phase, path] = process.argv.slice(2);
if (phase === "freeze") {
  auditControls();
  await writeFile(path, JSON.stringify(await freeze(), null, 2) + "\n", { flag: "wx" });
} else if (phase === "verify") {
  await verifyArchive(path);
} else {
  assert.equal(phase, "assess");
  const report = await assess(path, await json(resolve(path, "freeze.json")));
  process.stdout.write(JSON.stringify(report, null, 2) + "\n");
}
