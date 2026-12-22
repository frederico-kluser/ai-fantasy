# BAS-07 — Reduzir tempo até a primeira consulta e o primeiro passo

[Etapa 15 · Produzir um Mundo Base pronto para continuar](<../../../ROADMAP.md#bas>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 119 de 136.
- **Pré-requisito** — [BAS-06](<BAS-06.md>) integrada e comprovada.
- **Branch** — `perf/bas-07-accelerate-base-startup`.
- **Título do PR** — `perf(bas): accelerate base startup`.
- **Área prevista** — `crates/world-builder`, `crates/archive`, `kernels/history`.

## História e escopo

Quem pedir uma história pré-simulada precisa abrir a base rapidamente, observar seu passado e seguir de qualquer revisão preservada sem repetir a formação inteira.

- **Entrada** — Base instalada, primeira pergunta, páginas disponíveis e estado dos caches.
- **Entrega** — Sequência limitada de carregamento com tempo até leitura e habilitação do avanço.
- **Referências** — [Conteúdo da base](<../../../ROADMAP.md#o-que-compõe-um-mundo-base>) · [Operações](<../../../ROADMAP.md#contrato-público-proposto>).

## Funcionamento

Distinguir verificação integral de instalação, montagem, carregamento de páginas, reconstrução de índices e execução. Pré-carregar somente o conjunto necessário ao primeiro pedido. Validar cada bloco antes do uso e o manifesto global antes de continuar. Cronometrar em processo novo e com cache quente identificado.

## Testes obrigatórios

1. Abrir uma vila e consultar uma família antes de tocar o restante do histórico.
2. Pedir em seguida um intervalo distante e verificar carregamento sob demanda.
3. Corromper uma página que só o segundo pedido utiliza e impedir a resposta ou avanço afetado.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] A primeira leitura e o primeiro avanço atendem aos limites do protocolo sem gerar novamente território nem anos passados.
- [ ] Nenhuma otimização omite verificação obrigatória ou confunde primeira leitura com disponibilidade para escrita.
- [ ] A leitura de uma página corrompida fora da primeira consulta invalida a operação afetada e preserva a raiz anterior.

## Evidência e retomada

Entregar tempos separados, páginas tocadas e resultado da falha tardia. Se a abertura for lenta, localizar a fase dominante e repetir a medição.

**Bloqueio.** Qualquer pendência em `BAS-07` impede [BAS-08](<BAS-08.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
