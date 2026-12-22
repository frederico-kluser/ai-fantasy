# VDA-05 — Comparar cinquenta anos diretos e retomados

[Etapa 12 · Qualificar a vila por cinquenta anos](<../../../ROADMAP.md#vda>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 093 de 136.
- **Pré-requisito** — [VDA-04](<VDA-04.md>) integrada e comprovada.
- **Branch** — `test/vda-05-verify-long-village-resume`.
- **Título do PR** — `test(vda): verify long village resume`.
- **Área prevista** — `kernels/village`, `crates/engine`, `benches/village`.

## História e escopo

Quem gera uma história longa precisa saber que a vila mantém as próprias contas e que as medições cobrem falhas e anos difíceis.

- **Entrada** — Duas fundações públicas extremas, calendário de reinícios e leitura de auditoria.
- **Entrega** — Comparação de 100 pares de fechamentos anuais e teste da primeira decisão posterior.
- **Referências** — [Perfis e amostras](<../../engineering/gpu-qualification.md#matriz-de-qualificação>) · [Hipóteses](<../../engineering/historical-validation.md>).

## Funcionamento

Usar as fundações públicas para percorrer 18.250 dias de 365 por ano. Em processo separado, reiniciar nos anos 1, 10, 25 e 49. Auditar o calendário dos primeiros e últimos dez anos, crescimento acima do início, obrigações de longo prazo e arquivo. Manter a reserva fechada.

## Testes obrigatórios

1. Comparar cada fechamento anual nas vilas de 100 e 300 iniciais.
2. Acompanhar o mesmo objeto em três gerações com mudanças de uso.
3. Reabrir na última véspera e comparar a primeira escolha após o ano 50.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Todos os 100 pares de fechamentos anuais coincidem em estado e próximo trabalho. O ano 50 permite continuação.
- [ ] Não há limite artificial de população, descarte de idosos ou limpeza de dívida para cumprir tempo ou memória.
- [ ] O avanço contínuo e o reiniciado produzem o mesmo primeiro evento após o ano 50 nos dois tamanhos.

## Evidência e retomada

Anexar selos anuais e trilhas das três gerações. Reduzir divergência ao primeiro evento antes de abrir a reserva.

**Bloqueio.** Qualquer pendência em `VDA-05` impede [VDA-06](<VDA-06.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
