# VDA-04 — Medir um ano completo de vila na RTX

[Etapa 12 · Qualificar a vila por cinquenta anos](<../../../ROADMAP.md#vda>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 092 de 136.
- **Pré-requisito** — [VDA-03](<VDA-03.md>) integrada e comprovada.
- **Branch** — `perf/vda-04-profile-integrated-village`.
- **Título do PR** — `perf(vda): profile integrated village`.
- **Área prevista** — `kernels/village`, `crates/engine`, `benches/village`.

## Trabalho anterior

**O que já foi feito.** O [piloto de um ano](<../../evaluation/2026-12-23-port-village.md>) comparou a execução isolada e os lotes de vilas e verificou continuações em separado.

**O que falta.** Medir o cenário completo desta ficha na RTX com as reservas, todas as tentativas e a interrupção controlada. O piloto antigo não dá aceite ao perfil de 50 anos. Esta ficha permanece na [fila nativa](<../../../ROADMAP.md#dag>) e exige os próprios testes e recibo.

## História e escopo

Quem gera uma história longa precisa saber que a vila mantém as próprias contas e que as medições cobrem falhas e anos difíceis.

- **Entrada** — Seis perfis públicos de vila na RTX, amostras de aquecimento e cinco repetições por perfil.
- **Entrega** — Medição de um ano com tempo, custo por fase, memória, capacidade e causas de interrupção.
- **Referências** — [Perfis e amostras](<../../engineering/gpu-qualification.md#matriz-de-qualificação>) · [Hipóteses](<../../engineering/historical-validation.md>).

## Funcionamento

Executar o perfil nativo integrado em uma fundação de cada tamanho, 100, 200 e 300 habitantes, nos regimes de rotina e crise. Separar medição fria, aquecimento, avanços e persistência. Registrar custos por fase, bytes transferidos, pressão e tempo de parede. Não extrapolar aprovação de 50 anos.

## Testes obrigatórios

1. Repetir os seis casos cinco vezes depois do aquecimento.
2. Comparar controle sem observação com leituras periódicas do mesmo estado.
3. Injetar uma interrupção em série separada e preservar o denominador correto.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] As 30 medições principais completam sem censura, com selos reproduzíveis e picos dentro do perfil de memória.
- [ ] Todos os componentes do tempo têm medição ou resíduo identificado. Os limites da reserva estão congelados antes de abri-la.
- [ ] Os três tamanhos cumprem os tempos máximos de um ano previstos no protocolo em cada regime de carga.

## Evidência e retomada

Anexar amostras brutas, percentis por caso e ocupação. Se houver estouro, corrigir custo no piloto antes de acessar a confirmação.

**Bloqueio.** Qualquer pendência em `VDA-04` impede [VDA-05](<VDA-05.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
