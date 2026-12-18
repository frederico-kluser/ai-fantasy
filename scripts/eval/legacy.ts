/** Verifies the frozen conversation reference (BASE-02). */
import { verifyLegacyReference } from "./legacy-verify.ts";

function main(): number {
  const report = verifyLegacyReference(process.cwd());
  if (!report.ok) {
    console.error(
      "Erro: a referência de conversa não repetiu todos os recibos — Solução: preserve o original e identifique a primeira divergência.",
    );
    for (const problem of report.diagnostics) {
      console.error(
        `  - ${problem.code}: ${problem.message}${problem.field === undefined ? "" : ` (${problem.field})`}`,
      );
    }
    return 1;
  }
  console.log(
    `Referência de conversa: ${String(report.cases)} casos, ${String(report.goldenFiles)} transcrições de ouro e ${String(report.inventoryFiles)} arquivos conferidos; todos os recibos repetem.`,
  );
  return 0;
}

/* v8 ignore start -- @preserve: process entry point, run by `npm run eval:legacy` */
if (import.meta.main) {
  process.exitCode = main();
}
/* v8 ignore stop -- @preserve */
