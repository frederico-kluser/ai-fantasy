/** Recheck stored rows of the native engine on the prototype. */
import { readFileSync } from "node:fs";
import { advanceAnswer } from "./native-advance.ts";
import { agendaAnswer, agendaRow } from "./native-agenda.ts";
import { publishAnswer } from "./native-archive.ts";

const USAGE = "Erro: argumentos inválidos — Solução: use `verify ARQUIVO`";
type Words = readonly number[];
/** Published values, the code of a refusal, or null for a refusal without a known code. */
type Answer = Words | number | null;
const ANSWERS: Readonly<Record<string, (words: Words) => Answer>> = {
  "5": (words) => agendaAnswer(agendaRow(words)),
  "6": advanceAnswer,
  "21": publishAnswer,
};

/** What the native engine must publish for the left side of a line. Undefined for the other rules. */
export function answerOf(row: string): Answer | undefined {
  return ANSWERS[row.split(" ", 1).join("")]?.(row.split(" ").map(Number));
}

function agrees(stored: string, answer: Answer): boolean {
  if (answer === null) return !/^0( |$)/.test(stored);
  return stored === (typeof answer === "number" ? String(answer) : ["0", ...answer].join(" "));
}

/** Lines whose stored result differs from the prototype. */
export function changedRows(text: string): readonly string[] {
  return text.split("\n").filter((line) => {
    const [row = "", stored = ""] = line.split(" => ");
    const answer = answerOf(row);
    return answer !== undefined && !agrees(stored, answer);
  });
}

function main([action, file]: readonly string[]) {
  if (action !== "verify" || file === undefined) {
    console.error(USAGE);
    process.exitCode = 2;
    return;
  }
  const changed = changedRows(readFileSync(file, "utf8"));
  console.log(`${changed.length} linhas diferentes`);
  changed.forEach((line) => {
    console.log(line);
  });
  if (changed.length > 0) process.exitCode = 1;
}

if (import.meta.main) main(process.argv.slice(2));
