# BAS-08 — Provar que a entrega continua além do horizonte

[Etapa 15 · Produzir um Mundo Base pronto para continuar](<../../../ROADMAP.md#bas>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 120 de 136.
- **Pré-requisito** — [BAS-07](<BAS-07.md>) integrada e comprovada.
- **Branch** — `test/bas-08-continue-sealed-worlds`.
- **Título do PR** — `test(bas): continue sealed worlds`.
- **Área prevista** — `crates/world-builder`, `crates/archive`, `kernels/history`.

## História e escopo

Quem pedir uma história pré-simulada precisa abrir a base rapidamente, observar seu passado e seguir de qualquer revisão preservada sem repetir a formação inteira.

- **Entrada** — Pacote do ano 50, calendário de comandos e controle contínuo de 55 anos.
- **Entrega** — Demonstração de mais cinco anos por sessão nova e de ramificação sem alterar a origem.
- **Referências** — [Conteúdo da base](<../../../ROADMAP.md#o-que-compõe-um-mundo-base>) · [Operações](<../../../ROADMAP.md#contrato-público-proposto>).

## Funcionamento

Gerar uma base no ano 50 e controlar mais cinco anos sem parar. Em outro processo abrir a base, observar o passado, continuar até o ano 55 e comparar as revisões. Testar uma intervenção adicional em ramo irmão e a retomada após cópia para outro diretório.

## Testes obrigatórios

1. Comparar diretamente os anos 51 a 55 e o primeiro vencimento com a base transportada.
2. Revisitar a infância de uma pessoa e comprovar independência do futuro.
3. Alterar uma ordem apenas no segundo ramo e isolar a primeira diferença legítima.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Todas as revisões de controle, inclusive o próximo sorteio do ano 55, concordam no mesmo ramo lógico.
- [ ] A sessão com intervenção preserva a história anterior e a base original, sem reconstruir a formação inicial.
- [ ] O primeiro evento causado pela nova proposta fica restrito ao ramo alternativo e é posterior à intervenção aceita.

## Evidência e retomada

Publicar pacote sintético reproduzível, comandos e comparação anual. Em divergência, abrir o menor corte que contenha a primeira causa.

**Bloqueio.** Qualquer pendência em `BAS-08` impede [VEL-01](<VEL-01.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
