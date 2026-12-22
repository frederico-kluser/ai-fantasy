# ESC-07 — Simular mundos além da memória residente

[Etapa 14 · Ampliar de regiões a países e planeta](<../../../ROADMAP.md#esc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 111 de 136.
- **Pré-requisito** — [ESC-06](<ESC-06.md>) integrada e comprovada.
- **Branch** — `feat/esc-07-page-large-worlds-on-device`.
- **Título do PR** — `feat(esc): page large worlds on device`.
- **Área prevista** — `kernels/scales`, `kernels/politics`, `crates/page-store`.

## História e escopo

Quem alterna entre população global e uma família precisa reconhecer o mesmo tempo, as mesmas pessoas fixadas e os mesmos fluxos.

- **Entrada** — Conjunto de páginas, dependências, capacidade residente, limite de disco e revisões solicitadas.
- **Entrega** — Plano de movimento e execução paginada com barreiras e recuperação de página suja.
- **Referências** — [Perfis de escala](<../../engineering/gpu-qualification.md#perfis-mínimos>) · [Fontes e limitações](<../research-findings.md>).

## Funcionamento

Particionar colunas e temporários em páginas. Planejar dependências e trocas de fronteira no dispositivo. O host move somente páginas solicitadas e verifica integridade. Vincular cada descarte a uma gravação durável e impedir acesso a uma página de outra geração. Nunca executar uma página de regras na CPU.

## Testes obrigatórios

1. Forçar um orçamento artificial com só duas páginas úteis num caso também executável em memória.
2. Interromper durante a expulsão de uma página suja e recuperar a revisão anterior.
3. Simular fila de disco saturada e observar recuo antes do teto.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] A execução paginada preserva todos os selos da residente e a contagem de trabalho de domínio no host é zero.
- [ ] Os limites fixados abrangem bordas e cópias em voo e nenhuma página suja é perdida.
- [ ] A falha durante a gravação de uma página alterada mantém uma versão anterior restaurável sem preencher a página com zeros.

## Evidência e retomada

Arquivar sequência de carregamentos, escritas e pico por memória. Redesenhar o corte se o conjunto mínimo exceder o orçamento.

**Bloqueio.** Qualquer pendência em `ESC-07` impede [ESC-08](<ESC-08.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
