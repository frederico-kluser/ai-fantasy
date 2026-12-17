import { sceneSetupSchema } from "@ai-fantasy/engine";

import type { GoldenScene } from "./scenes.ts";

export interface SocialPair {
  readonly id: string;
  readonly a: GoldenScene;
  readonly b: GoldenScene;
}

/** Entry point for prepared autonomous social scenarios. */
export function materializeSocialPairs(castSeed: number, sceneSeed: number): SocialPair[] {
  sceneSetupSchema.shape.seeds.parse({ castSeed, sceneSeed });
  return [];
}
