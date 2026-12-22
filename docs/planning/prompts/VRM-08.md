# VRM-08 — Auditar memória e sincronização do dispositivo

[Etapa 02 · Garantir memória limitada e recuperação](<../../../ROADMAP.md#vrm>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 016 de 136.
- **Pré-requisito** — [VRM-07](<VRM-07.md>) integrada e comprovada.
- **Branch** — `test/vrm-08-qualify-memory-safety`.
- **Título do PR** — `test(vrm): qualify memory safety`.
- **Área prevista** — `crates/memory`, `kernels/memory`, `xtask`.

## História e escopo

Quem cria um mundo precisa conhecer o pico antes de ocupar a placa e conservar o último estado válido mesmo sob pressão.

- **Entrada** — Kernels de sonda, entradas negativas isoladas e conjunto correto equivalente.
- **Entrega** — Laudos separados por ferramenta, mapa de escritores globais e balanço de alocações do host.
- **Referências** — [Memória, pressão e interrupção](<../../engineering/gpu-qualification.md#máquina-e-limites-de-memória>).

## Funcionamento

Executar as sondas pequenas com as quatro ferramentas do Compute Sanitizer em rodadas separadas. Acrescentar sentinelas por coluna, detecção de escritas concorrentes globais por proprietário e contagem de recursos do host. Registrar as limitações de cada ferramenta.

## Testes obrigatórios

1. Usar cópias negativas descartáveis para detectar acesso fora da faixa e leitura sem inicialização.
2. Exercitar barreira e memória compartilhada com bloco parcial e validar a detecção de erro induzido.
3. Repetir a suíte correta em duas formas de bloco e comparar saídas.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada controle negativo aciona o detector previsto. A suíte correta registra zero erro, perigo de corrida ou leitura não inicializada.
- [ ] Zero recursos vazados e todas as escritas globais atribuídas a uma única redução ou proprietário válido.
- [ ] As verificações negativas estão isoladas do pacote distribuível e os erros induzidos nunca contam como sucesso da carga original.

## Evidência e retomada

Arquivar versões, comandos, códigos de saída e relatórios completos. Falta de ferramenta ou de cobertura bloqueia a qualificação.

**Bloqueio.** Qualquer pendência em `VRM-08` impede [DET-01](<DET-01.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
