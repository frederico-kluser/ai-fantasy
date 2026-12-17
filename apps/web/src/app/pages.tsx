/**
 * The evaluation screen (overview §6, EVAL-01) and unknown addresses.
 */
import type { JSX } from "react";

interface Skeleton {
  readonly title: string;
  readonly text: string;
}

function SkeletonPage({ title, text }: Skeleton): JSX.Element {
  return (
    <section aria-labelledby="page-heading">
      <h2 id="page-heading">{title}</h2>
      <p>{text}</p>
    </section>
  );
}

/** The evaluation screen: ratings and the metrics panel. */
export function EvaluationPage(): JSX.Element {
  return (
    <SkeletonPage
      title="Avaliação"
      text="Em construção: aqui você dá notas às falas e às cenas e vê as métricas."
    />
  );
}

/** What an unknown address shows. */
export function NotFoundPage(): JSX.Element {
  return (
    <SkeletonPage
      title="Página não encontrada"
      text="Esse endereço não existe; escolha uma tela no menu."
    />
  );
}
