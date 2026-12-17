/** The evaluation summary and its export, with no conversation text. */
import { useState, type JSX } from "react";

import { measureBenchmark, type Benchmark } from "./benchmark.ts";
import type { EvaluationTotals } from "./metrics.ts";

const number = new Intl.NumberFormat("pt-BR", { maximumFractionDigits: 2 });
const percentage = new Intl.NumberFormat("pt-BR", { style: "percent", maximumFractionDigits: 1 });
const dollars = new Intl.NumberFormat("pt-BR", {
  style: "currency",
  currency: "USD",
  maximumFractionDigits: 6,
});

function shown(value: number | null, formatter = number): string {
  return value === null ? "—" : formatter.format(value);
}

function rubricMeasures(totals: EvaluationTotals): readonly (readonly [string, string])[] {
  return [
    ["Fatias", shown(totals.slices)],
    ["Falas avaliadas", shown(totals.ratedLines)],
    ["Soa natural", shown(totals.natural)],
    ["Parece gente", shown(totals.human)],
    ["Coerência", shown(totals.coherence, percentage)],
    ["Fatos inventados na rubrica", shown(totals.markedInventions)],
    ["Interesse da cena", shown(totals.interest)],
    ["Consequências da cena", shown(totals.consequences)],
  ];
}

function technicalMeasures(totals: EvaluationTotals): readonly (readonly [string, string])[] {
  return [
    ["Suspeitas na validação", shown(totals.flaggedFacts)],
    ["Leituras do SOM sem correção", shown(totals.somAccuracy, percentage)],
    ["Tempo de exibição p95 em ms", shown(totals.p95Ms)],
    ["Custo médio medido por fatia", shown(totals.averageUsd, dollars)],
    ["Maior custo medido por fatia", shown(totals.maxUsd, dollars)],
    ["Custo total medido", shown(totals.totalUsd, dollars)],
    ["Chamadas sem custo informado", shown(totals.unknownCharges)],
  ];
}

function useBenchmark() {
  const [report, setReport] = useState<Benchmark | null>(null);
  const [error, setError] = useState("");
  const [pending, setPending] = useState(false);
  const measure = async () => {
    setPending(true);
    setError("");
    const result = await measureBenchmark();
    if (result.ok) setReport(result.value);
    else setError(result.error);
    setPending(false);
  };
  return { report, error, pending, measure };
}

function TechnicalTools({ totals }: { readonly totals: EvaluationTotals }): JSX.Element {
  const { report, error, pending, measure } = useBenchmark();
  const exportData = encodeURIComponent(
    JSON.stringify({ formatVersion: 1, totals, benchmark: report }),
  );
  return (
    <>
      <button type="button" onClick={() => void measure()} disabled={pending}>
        {pending ? "Medindo passo do motor…" : "Medir passo com 8 personagens"}
      </button>
      {report === null ? null : (
        <p role="status">
          Passo do motor em {report.steps} passos. Média de {shown(report.meanMs)} ms e p95 de{" "}
          {shown(report.p95Ms)} ms.
        </p>
      )}
      {error.length === 0 ? null : <p role="alert">{error}</p>}
      <a
        href={`data:application/json;charset=utf-8,${exportData}`}
        download="metricas-ai-fantasy.json"
      >
        Exportar métricas
      </a>
    </>
  );
}

/** The package B metrics for the selected slices and an independent engine benchmark. */
export function MetricsPanel({
  totals,
  showTechnical = true,
}: {
  readonly totals: EvaluationTotals;
  readonly showTechnical?: boolean;
}): JSX.Element {
  const measures = [...rubricMeasures(totals), ...(showTechnical ? technicalMeasures(totals) : [])];
  return (
    <section aria-labelledby="metrics-heading">
      <h3 id="metrics-heading">Métricas</h3>
      <dl className="evaluation-metrics">
        {measures.map(([label, value]) => (
          <div key={label}>
            <dt>{label}</dt>
            <dd>{value}</dd>
          </div>
        ))}
      </dl>
      {showTechnical ? <TechnicalTools totals={totals} /> : null}
    </section>
  );
}
