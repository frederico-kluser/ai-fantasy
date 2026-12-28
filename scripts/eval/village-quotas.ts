/** Export and recheck village references for the native engine (docs/engineering/native-migration.md). */
import { readFileSync } from "node:fs";
import { digestOf, projectVillage } from "./village-quotas-projection.ts";
import { drawRecipe, RECIPE_WORDS, type Recipe } from "./village-quotas-recipe.ts";

const USAGE =
  "Erro: argumentos inválidos — Solução: use `verify ARQUIVO` ou `draw SEMENTE QUANTAS [PRIMEIRA]`";

/** One line of a reference file. The inputs stay on the left and the result on the right. */
export function lineOf(recipe: Recipe): string {
  const { refused, state, terms } = projectVillage(recipe);
  const right = refused === null ? `${digestOf(state)} ${digestOf(terms)}` : `refused ${refused}`;
  return `${recipe.join(" ")} = ${right}`;
}

function recipeOf(line: string): Recipe {
  const words = line.split(" = ", 1).join("").split(" ").map(Number);
  if (words.length !== RECIPE_WORDS || words.some((word) => word !== word >>> 0)) {
    throw new Error(`invalid recipe: ${line}`);
  }
  return words;
}

/** Recompute a reference file on the prototype. Return the new text of every line that changed. */
export function changedLines(text: string): readonly string[] {
  const stored = text.trimEnd().split("\n");
  return stored
    .map((line) => lineOf(recipeOf(line)))
    .filter((line, index) => line !== stored[index]);
}

function draw([seed = Number.NaN, count = Number.NaN, first = 0]: readonly number[]): boolean {
  if (![seed, count, first].every((value) => value === value >>> 0)) return false;
  for (let index = first; index < first + count; index += 1) {
    console.log(lineOf(drawRecipe(seed, index)));
  }
  return true;
}

function verify(file: string | undefined): boolean {
  if (file === undefined) return false;
  const text = readFileSync(file, "utf8");
  const changed = changedLines(text);
  console.log(`${text.trimEnd().split("\n").length} linhas, ${changed.length} diferentes`);
  changed.forEach((line) => {
    console.log(line);
  });
  if (changed.length > 0) process.exitCode = 1;
  return true;
}

function main([action, ...rest]: readonly string[]) {
  const known = action === "verify" ? verify(rest[0]) : action === "draw" && draw(rest.map(Number));
  if (known) return;
  console.error(USAGE);
  process.exitCode = 2;
}

if (import.meta.main) main(process.argv.slice(2));
