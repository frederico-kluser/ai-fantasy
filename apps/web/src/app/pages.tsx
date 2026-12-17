import type { JSX } from "react";

/** What an unknown address shows. */
export function NotFoundPage(): JSX.Element {
  return (
    <section aria-labelledby="page-heading">
      <h2 id="page-heading">Página não encontrada</h2>
      <p>Esse endereço não existe. Escolha uma tela no menu.</p>
    </section>
  );
}
