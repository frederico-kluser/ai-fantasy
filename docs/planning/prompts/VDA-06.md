# VDA-06 — Executar a confirmação fechada de cinquenta anos

[Etapa 12 · Qualificar a vila por cinquenta anos](<../../../ROADMAP.md#vda>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 094 de 136.
- **Pré-requisito** — [VDA-05](<VDA-05.md>) integrada e comprovada.
- **Branch** — `test/vda-06-qualify-reserved-villages`.
- **Título do PR** — `test(vda): qualify reserved villages`.
- **Área prevista** — `kernels/village`, `crates/engine`, `benches/village`.

## História e escopo

Quem gera uma história longa precisa saber que a vila mantém as próprias contas e que as medições cobrem falhas e anos difíceis.

- **Entrada** — Versões lacradas, fundações inéditas, três modos de execução e denominadores prévios.
- **Entrega** — Parecer de confirmação de cinquenta anos com todas as tentativas contabilizadas.
- **Referências** — [Perfis e amostras](<../../engineering/gpu-qualification.md#matriz-de-qualificação>) · [Hipóteses](<../../engineering/historical-validation.md>).

## Funcionamento

Registrar o instante de abertura e a revisão protegida. Executar a reserva nativa nos extremos em modo contínuo, com publicação e com consultas. Medir taxa de conclusão, última década, censura, custo total e memória conforme o protocolo. Preservar todos os resultados da tentativa.

## Testes obrigatórios

1. Conferir proibição de abrir antes da revisão do piloto.
2. Comparar os três modos no mesmo mundo por ano e extrair diferenças.
3. Simular uma ficha com tentativa ausente e exigir reprovação do parecer.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Todas as campanhas de confirmação previstas são contabilizadas e cumprem os limites de vila no perfil de referência, sem divergência lógica ou interrupção técnica.
- [ ] Uma extinção natural é relatada como tal e não conta como prova de custo de cinquenta anos de população ativa.
- [ ] As 24 execuções principais incluem os três modos em cada fundação e preservam a mesma trajetória por par comparável.

## Evidência e retomada

Publicar ficha de cada tentativa, lacre e parecer. Se falhar, conservar o resultado e validar a correção em nova reserva independente.

**Bloqueio.** Qualquer pendência em `VDA-06` impede [VDA-07](<VDA-07.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
