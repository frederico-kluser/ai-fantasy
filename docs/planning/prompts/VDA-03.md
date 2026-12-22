# VDA-03 — Separar pilotos e reservas de confirmação

[Etapa 12 · Qualificar a vila por cinquenta anos](<../../../ROADMAP.md#vda>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 091 de 136.
- **Pré-requisito** — [VDA-02](<VDA-02.md>) integrada e comprovada.
- **Branch** — `test/vda-03-freeze-village-population-trials`.
- **Título do PR** — `test(vda): freeze village population trials`.
- **Área prevista** — `kernels/village`, `crates/engine`, `benches/village`.

## História e escopo

Quem gera uma história longa precisa saber que a vila mantém as próprias contas e que as medições cobrem falhas e anos difíceis.

- **Entrada** — Catálogo de receitas, fontes autorizadas, hipóteses, linhagens e orçamento de referência.
- **Entrega** — Plano congelado com exclusões, critérios e reservas nativas independentes.
- **Referências** — [Perfis e amostras](<../../engineering/gpu-qualification.md#matriz-de-qualificação>) · [Hipóteses](<../../engineering/historical-validation.md>).

## Funcionamento

Pré-registrar versões, hipóteses, dados sintéticos e fontes históricas com licença, intervalo e incerteza. Separar sementes por linhagem entre ajuste, piloto e confirmação nativa. Reservar amostras inéditas para medições após otimização. Manter o protocolo antigo e suas reservas intactos.

## Testes obrigatórios

1. Reutilizar descendente do piloto como confirmação e recusar a divisão.
2. Trocar regra ou orçamento após lacre e exigir uma versão nova.
3. Incluir fonte sem denominador ou licença e marcar uso impeditivo para o teste correspondente.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Interseção de linhagens entre conjuntos igual a zero. Plano, versão, calendário, análise e exclusões têm registro anterior ao acesso.
- [ ] Cada métrica histórica possui unidade, população sob risco e limites de interpretação verificáveis.
- [ ] Os identificadores da reserva histórica do protótipo permanecem intocados e ausentes da confirmação nativa.

## Evidência e retomada

Publicar manifesto sem expor sementes reservadas. Em contaminação, classificar a amostra como vista e registrar nova reserva antes de prosseguir.

**Bloqueio.** Qualquer pendência em `VDA-03` impede [VDA-04](<VDA-04.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
