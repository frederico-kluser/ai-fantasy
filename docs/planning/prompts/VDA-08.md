# VDA-08 — Decidir a passagem da vila à região

[Etapa 12 · Qualificar a vila por cinquenta anos](<../../../ROADMAP.md#vda>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 096 de 136.
- **Pré-requisito** — [VDA-07](<VDA-07.md>) integrada e comprovada.
- **Branch** — `docs/vda-08-certify-village-evidence`.
- **Título do PR** — `docs(vda): certify village evidence`.
- **Área prevista** — `kernels/village`, `crates/engine`, `benches/village`.

## História e escopo

Quem gera uma história longa precisa saber que a vila mantém as próprias contas e que as medições cobrem falhas e anos difíceis.

- **Entrada** — Relatórios da vila, versões de regra, oráculos, amostras e limites registrados.
- **Entrega** — Decisão de passagem com matriz por hipótese e escopo das conclusões.
- **Referências** — [Perfis e amostras](<../../engineering/gpu-qualification.md#matriz-de-qualificação>) · [Hipóteses](<../../engineering/historical-validation.md>).

## Funcionamento

Reunir as provas de tempo, vida, memória, economia e instituições por revisão. Separar correção lógica, validade dos indicadores, desempenho e plausibilidade. Delimitar perfis cobertos. Auditar as hipóteses pré-registradas sem generalizar uma vila para outras sociedades. Emitir veredito reproduzível.

## Testes obrigatórios

1. Retirar uma década da matriz e exigir bloqueio.
2. Inserir uma falha de conservação em cenário rápido e impedir aprovação por desempenho.
3. Reproduzir o parecer a partir dos recibos sem acesso a uma interface.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Apenas o conjunto integral com todos os limites obrigatórios satisfeitos libera a região. Cada afirmação tem amostra e escopo identificáveis.
- [ ] Todas as ressalvas sem validação permanecem explícitas e nenhuma falha crítica é convertida em ressalva.
- [ ] O veredito reproduzido por revisão independente coincide com a matriz publicada e rejeita todos os casos de prova incompleta.

## Evidência e retomada

Publicar o parecer por hipótese e apontar o ID de origem de cada desvio. Reabrir o primeiro ID afetado e repetir a qualificação dependente.

**Bloqueio.** Qualquer pendência em `VDA-08` impede [LOC-01](<LOC-01.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
