# ESC-05 — Gerar transições mundiais e choques comuns

[Etapa 14 · Ampliar de regiões a países e planeta](<../../../ROADMAP.md#esc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 109 de 136.
- **Pré-requisito** — [ESC-04](<ESC-04.md>) integrada e comprovada.
- **Branch** — `feat/esc-05-derive-planetary-flows`.
- **Título do PR** — `feat(esc): derive planetary flows`.
- **Área prevista** — `kernels/scales`, `kernels/politics`, `crates/page-store`.

## História e escopo

Quem alterna entre população global e uma família precisa reconhecer o mesmo tempo, as mesmas pessoas fixadas e os mesmos fluxos.

- **Entrada** — Perfis regionais aprovados, estoques, relações entre países e choques comuns.
- **Entrega** — Transições planetárias com identidade dos fluxos, custos e limites por região.
- **Referências** — [Perfis de escala](<../../engineering/gpu-qualification.md#perfis-mínimos>) · [Fontes e limitações](<../research-findings.md>).

## Funcionamento

Agrupar regiões por atributos observáveis. Produzir na GPU fluxos internacionais, efeitos ambientais compartilhados e projeções populacionais com perfil congelado. Identificar estoques fora de trânsito e compromissos em trânsito. Restringir transições sem suporte ao caminho detalhado já qualificado.

## Testes obrigatórios

1. Três países trocam mercadoria em ciclo sem alterar a soma global.
2. Aplicar o mesmo choque climático em duas regiões e manter uma terceira fora dele.
3. Solicitar um perfil fora da faixa e comprovar execução detalhada ou parada íntegra.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Balanço planetário fecha por unidade e todo fluxo possui origem, destino e instante de liquidação.
- [ ] Os efeitos de um choque comum são contabilizados uma vez por região e o perfil é reproduzível nas retomadas.
- [ ] No ciclo de três países, o total dos estoques mais o trânsito conserva as quantidades sem duplicar importações.

## Evidência e retomada

Anexar matriz de fluxos e eventos comuns. Se surgir saldo residual, isolar a primeira ligação entre duas escalas.

**Bloqueio.** Qualquer pendência em `ESC-05` impede [ESC-06](<ESC-06.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
