/** Follow a reported belief without ever switching to another resident's perspective. */
import { mulBp } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { VillageClaimEvidence, VillageClaimReview } from "./claims.ts";
import type { InferenceBudget } from "./inference-budget.ts";
import type { AttributedBelief, InferenceQuery } from "./inference-profile.ts";

interface Declaration {
  readonly version: number;
  readonly strength: number;
  readonly cues: readonly VillageClaimEvidence[];
}

export interface Perspective {
  readonly view: VillageClaimReview;
  readonly depthLimit: number;
  readonly readsConflict: boolean;
  readonly confidenceScale: number;
  readonly budget: InferenceBudget;
}

type Failure = Exclude<InferenceQuery["reason"], "COMPLETE">;
interface Reading {
  readonly story: Declaration;
  readonly estimates: AttributedBelief[];
}

function declaration(view: VillageClaimReview, subject: number): Result<Declaration, Failure> {
  const versions = view.alternatives
    .map(({ version, evidence }) => ({
      version,
      cues: evidence.filter((row) => row.channel === "REPORT" && row.reportedBy === subject),
    }))
    .filter((row) => row.cues.length > 0);
  const [story] = versions;
  if (!story) return err("NO_CUE");
  if (versions.length > 1) return err("AMBIGUOUS");
  const strength = story.cues.reduce((best, cue) => Math.max(best, cue.strength), 0);
  return ok({ ...story, strength });
}

function aboutSpeaker(person: Perspective, subject: number, story: Declaration): AttributedBelief {
  const accepted = person.view.acceptedVersion;
  const doubt = person.readsConflict && accepted !== null && accepted !== story.version;
  return {
    subject,
    depth: 1,
    basis: doubt ? "POSSIBLE_BLUFF" : "STATED",
    version: doubt ? null : story.version,
    confidence: mulBp(story.strength, person.confidenceScale),
  };
}

function nested(person: Perspective, subject: number, story: Declaration): AttributedBelief | null {
  const listener = subject === person.view.resident;
  const strength = listener
    ? story.strength
    : story.cues.find((cue) => cue.origin === subject)?.strength;
  if (strength === undefined) return null;
  const first = mulBp(strength, person.confidenceScale);
  return {
    subject,
    depth: 2,
    basis: listener ? "EXPECTED_LISTENER" : "CITED_SOURCE",
    version: story.version,
    confidence: mulBp(first, 7500),
  };
}

function extend(
  person: Perspective,
  subject: number,
  prior: Reading | null,
): Result<Reading, Failure> {
  if (prior === null) {
    const heard = declaration(person.view, subject);
    if (!heard.ok) return heard;
    return ok({ story: heard.value, estimates: [aboutSpeaker(person, subject, heard.value)] });
  }
  // This report can support a single nested attribution. A third distinct
  // mind would require another perceived link, never an inferred source id.
  if (prior.estimates.length > 1) return err("NO_CUE");
  const deeper = nested(person, subject, prior.story);
  if (!deeper) return err("NO_CUE");
  return ok({ story: prior.story, estimates: [...prior.estimates, deeper] });
}

/** Each element asks what that person believes under the preceding hypothesis. */
export function follow(person: Perspective, path: readonly number[]): Result<Reading, Failure> {
  const visited = new Set<number>();
  let reading: Reading | null = null;
  for (const subject of path) {
    if (visited.size >= person.depthLimit) return err("DEPTH");
    if (!person.budget.take("beliefs")) return err("BUDGET");
    if (visited.has(subject)) return err("CYCLE");
    visited.add(subject);
    const next = extend(person, subject, reading);
    if (!next.ok) return next;
    reading = next.value;
  }
  return reading ? ok(reading) : err("NO_CUE");
}
