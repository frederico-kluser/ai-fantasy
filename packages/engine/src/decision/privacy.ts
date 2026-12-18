import type { CharacterId } from "../domain/ids.ts";
import { privateWhisper } from "../space/privacy.ts";
import type { DecisionScene } from "./scene.ts";

/** A secret candidate needs exactly one isolated listener. */
export function canSharePrivately(scene: DecisionScene, target: CharacterId | undefined): boolean {
  return (
    target !== undefined && privateWhisper(scene.grid, scene.author.cell, target, scene.others)
  );
}
