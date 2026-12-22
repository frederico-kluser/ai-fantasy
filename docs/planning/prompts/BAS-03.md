# BAS-03 — Pré-simular anos até o início da observação

[Etapa 15 · Produzir um Mundo Base pronto para continuar](<../../../ROADMAP.md#bas>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 115 de 136.
- **Pré-requisito** — [BAS-02](<BAS-02.md>) integrada e comprovada.
- **Branch** — `feat/bas-03-fast-forward-world-history`.
- **Título do PR** — `feat(bas): fast forward world history`.
- **Área prevista** — `crates/world-builder`, `crates/archive`, `kernels/history`.

## História e escopo

Quem pedir uma história pré-simulada precisa abrir a base rapidamente, observar seu passado e seguir de qualquer revisão preservada sem repetir a formação inteira.

- **Entrada** — Mundo fundado, horizonte de formação, intervalos independentes e pontos de auditoria.
- **Entrega** — História pré-simulada e primeiro evento futuro, comparáveis à geração acompanhada. Preservar o binário da primeira passagem correta e o perfil de medição para VEL-01.
- **Referências** — [Conteúdo da base](<../../../ROADMAP.md#o-que-compõe-um-mundo-base>) · [Operações](<../../../ROADMAP.md#contrato-público-proposto>).

## Funcionamento

Avançar entre eventos relevantes com os mesmos kernels e regras do modo acompanhado. Reaproveitar estruturas de execução e agrupar intervalos cuja independência foi demonstrada. Preservar todas as causas observáveis, custos e sorteios. Oferecer cancelamento na última revisão durável.

## Testes obrigatórios

1. Comparar um ano acompanhado com formação acelerada a partir da mesma fundação.
2. Inserir uma obrigação no último instante de um salto e conferir sua execução.
3. Interromper aos 23 anos, abrir em processo novo e completar os 50.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada corte de auditoria reproduz os fatos do caminho equivalente e mantém o mesmo primeiro evento depois do horizonte.
- [ ] Nenhum ganho de tempo resulta de omitir regra ativa, participante, falha ou fato exigido.
- [ ] A obrigação no fim do salto recebe um único efeito antes de disponibilizar o mundo para observação.

## Evidência e retomada

Anexar contagens de efeitos, despachos e tempo dos dois modos. Desativar o agrupamento causal que alterar qualquer resultado.

**Bloqueio.** Qualquer pendência em `BAS-03` impede [BAS-04](<BAS-04.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
