import { z } from "zod";

import { socialPlanSchema, type SocialJob } from "./social-plan.ts";

export interface SocialSchedule {
  readonly directory: string;
  readonly revision: string;
  readonly workers: number;
}

/** Entry point for independent A/B jobs. */
export function runSocialSchedule(jobs: readonly SocialJob[], options: SocialSchedule) {
  z.int().min(1).max(2).parse(options.workers);
  socialPlanSchema.parse(jobs);
  return Promise.resolve([]);
}
