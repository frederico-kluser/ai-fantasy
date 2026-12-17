import type { GoldenScene } from "./scenes.ts";

export interface SocialPair {
  readonly id: string;
  readonly a: GoldenScene;
  readonly b: GoldenScene;
}

/** Entry point for prepared autonomous social scenarios. */
export function materializeSocialPairs(_castSeed: number, _sceneSeed: number): SocialPair[] {
  return [];
}
