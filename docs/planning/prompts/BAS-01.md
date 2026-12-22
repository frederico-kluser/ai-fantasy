# BAS-01 — Contratar o mundo de entrega e sua data inicial

[Etapa 15 · Produzir um Mundo Base pronto para continuar](<../../../ROADMAP.md#bas>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 113 de 136.
- **Pré-requisito** — [ESC-08](<ESC-08.md>) integrada e comprovada.
- **Branch** — `feat/bas-01-specify-base-world-recipes`.
- **Título do PR** — `feat(bas): specify base world recipes`.
- **Área prevista** — `crates/world-builder`, `crates/archive`, `kernels/history`.

## História e escopo

Quem pedir uma história pré-simulada precisa abrir a base rapidamente, observar seu passado e seguir de qualquer revisão preservada sem repetir a formação inteira.

- **Entrada** — Receitas geográficas e sociais, regra de retenção, perfis aceitos e data de observação.
- **Entrega** — Descrição imutável da edição pretendida e custo completo antes da geração.
- **Referências** — [Conteúdo da base](<../../../ROADMAP.md#o-que-compõe-um-mundo-base>) · [Operações](<../../../ROADMAP.md#contrato-público-proposto>).

## Funcionamento

Consolidar geografia, povoamento, regras, perfis por escala, semente, horizonte de formação e retenção de fatos em uma receita versionada. Distinguir relógio de criação, instante de início da observação e horizonte seguinte. Estimar capacidades e custo de armazenamento antes da geração.

## Testes obrigatórios

1. Solicitar uma base recém-fundada e outra com cinquenta anos da mesma origem.
2. Mudar a versão de uma única regra e impedir reaproveitamento indevido.
3. Pedir retenção incompatível com o espaço livre e recusar antes de escrever.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] A receita identifica sem ambiguidade todas as escolhas de domínio e o instante disponibilizado ao consumidor.
- [ ] Uma estimativa insuficiente não reduz anos, famílias ou evidência sem nova receita explícita.
- [ ] A mesma fundação com dois horizontes produz duas edições identificáveis com origem comum e datas de abertura distintas.

## Evidência e retomada

Anexar as duas receitas e orçamentos calculados. Revisar o manifesto se duas bases incompatíveis aceitarem a mesma identificação.

**Bloqueio.** Qualquer pendência em `BAS-01` impede [BAS-02](<BAS-02.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
