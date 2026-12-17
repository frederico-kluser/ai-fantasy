/** Stable jobs for the autonomous social evaluation. */
import { sceneSetupSchema } from "@ai-fantasy/engine";
import { z } from "zod";

/** Stable identity of one independent A/B comparison. */
export interface SocialJob {
  readonly key: string;
  readonly family: string;
  readonly castSeed: number;
  readonly sceneSeed: number;
}

/** Families kept in the same order as the evaluation protocol. */
export const SOCIAL_FAMILIES = ["S01", "S02", "S03", "S04", "S05", "S06", "S07", "S08"] as const;

export function jobKey(job: Omit<SocialJob, "key">): string {
  return `${job.family}-${String(job.castSeed).padStart(10, "0")}-${String(job.sceneSeed).padStart(10, "0")}`;
}

const seedSchema = sceneSetupSchema.shape.seeds.shape.castSeed;

export const socialJobSchema = z
  .strictObject({
    key: z.string().regex(/^S0[1-8]-[0-9]{10}-[0-9]{10}$/u),
    family: z.enum(SOCIAL_FAMILIES),
    castSeed: seedSchema,
    sceneSeed: seedSchema,
  })
  .refine((job) => job.key === jobKey(job));

export const socialPlanSchema = z
  .array(socialJobSchema)
  .min(1)
  .refine((jobs) => new Set(jobs.map(({ key }) => key)).size === jobs.length);

/** Builds the same canonical manifest for one or many workers. */
export function buildSocialPlan(seedCount: number, castSeed: number): SocialJob[] {
  const total = z.int().min(1).max(50).parse(seedCount);
  const seeds = Array.from({ length: total }, (_, i) => i + 1);
  return socialPlanSchema.parse(
    SOCIAL_FAMILIES.flatMap((family) =>
      seeds.map((sceneSeed) => {
        const job = { family, castSeed, sceneSeed };
        return { ...job, key: jobKey(job) };
      }),
    ),
  );
}
