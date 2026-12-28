# POP-08 — Fechar o primeiro mês e as duas casas de controle

[Etapa 05 · Fundar uma vila que funciona sozinha](<../../../ROADMAP.md#pop>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 040 de 136.
- **Pré-requisito** — [POP-07](<POP-07.md>) integrada e comprovada.
- **Branch** — `test/pop-08-prove-first-autonomous-month`.
- **Título do PR** — `test(pop): prove first autonomous month`.
- **Área prevista** — `kernels/foundation`, `kernels/households`, `crates/world-schema`.

## Trabalho anterior

**O que já foi feito.** O [piloto de dois lares](<../../engineering/native-migration.md#primeiro-mês-no-contrato-histórico>) distingue o aluguel vencido do salário um segundo atrasado e conserva o corte do dia 15.

**O que falta.** Revalidar o mês salvo e comparar os seis percursos das três fundações. Conferir as obrigações que sobrevivem ao mês, inclusive quando os saldos finais coincidem. Esta ficha permanece na [fila nativa](<../../../ROADMAP.md#dag>) e exige os próprios testes e recibo.

## História e escopo

Quem recebe um mundo precisa encontrar pessoas com história, lugar, vínculos e meios para viver desde a primeira revisão.

- **Entrada** — Três fundações com duas casas rastreáveis e o mesmo ensaio de 30 dias.
- **Entrega** — Seis percursos, referência do corte no dia 15 e mapa de obrigações que sobrevivem ao mês.
- **Referências** — [Fundação](<../../engineering/village-foundation.md>) · [Contatos](<../../engineering/village-contacts.md>) · [Primeiro mês](<../../engineering/village-first-month.md>).

## Funcionamento

Executar 30 dias de cada fundação com duas casas identificadas, uma dívida inicial, uma disputa de uso e uma rota comum. Registrar consumos e prazos sem introduzir decisões do host. Repetir com parada em memória no dia 15. Guardar o caso para o teste posterior em disco.

## Testes obrigatórios

1. Comparar avanços contínuo e fracionado nos três tamanhos.
2. Vencer uma dívida durante uma viagem e reconciliar os dois titulares.
3. Acompanhar um encontro e conferir quem estava ausente.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Os seis percursos concordam por par no relógio, direitos, agenda, posições e totais por unidade.
- [ ] Nenhum vencimento é apagado por uma parada e nenhum observador ausente recebe presença indevida.
- [ ] O corte do dia 15 inclui precisamente as obrigações ainda não liquidadas necessárias para reproduzir o restante do mês.

## Evidência e retomada

Publicar os seis selos e a primeira diferença por fase se houver. Reexecutar os 30 dias após corrigir a menor divergência.

**Bloqueio.** Qualquer pendência em `POP-08` impede [SAV-01](<SAV-01.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
