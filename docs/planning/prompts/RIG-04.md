# RIG-04 — Proteger a máquina antes do primeiro despacho

[Etapa 01 · Provar Rust na placa de referência](<../../../ROADMAP.md#rig>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 004 de 136.
- **Pré-requisito** — [RIG-03](<RIG-03.md>) integrada e comprovada.
- **Branch** — `feat/rig-04-guard-machine-capacity`.
- **Título do PR** — `feat(rig): guard machine capacity`.
- **Área prevista** — `crates/driver`, `kernels/probe`, `xtask`.

## História e escopo

Quem integra o motor precisa conseguir reproduzir uma execução real e detectar uma máquina inadequada antes de abrir um mundo.

- **Entrada** — Amostras de memória, pressão, espaço, idade da leitura e consumo previsto.
- **Entrega** — Decisão registrada de admitir, recuar ou interromper, com instante e limite acionado.
- **Referências** — [Decisão de plataforma](<../../architecture/adr/0090-native-gpu-engine.md>) · [Transição](<../../../ROADMAP.md#transição>).

## Funcionamento

Amostrar RAM disponível, pressão de memória, VRAM livre, espaço e reserva do sistema antes de criar contexto e durante o uso. Isolar o monitor do processo de carga. Interpretar leitura vencida como insegura. Começar com fontes sintéticas e confirme a coleta real em repouso.

## Testes obrigatórios

1. Reproduzir 12, 10, 6 e 5 GiB disponíveis e observar admissão, recuo e interrupção.
2. Cortar a telemetria e proibir novas submissões.
3. Simular pressão crítica com 15 GiB livres e interromper mesmo assim.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [x] O monitor reage até a próxima amostra, em no máximo 250 ms no ensaio controlado, e nunca encerra processo de terceiros.
- [x] Nenhum cenário de risco inicia nova alocação. A retomada depende de nova admissão e ordem explícita.
- [x] As decisões de recuo preservam o último ponto seguro e a telemetria registra a ordem de parada antes de qualquer nova admissão.

## Evidência e retomada

[Recibo de aceite](<../../evaluation/2026-12-22-rig-04-gpu.md>) · [PR 164](https://github.com/frederico-kluser/ai-fantasy/pull/164)

Entregar série temporal com decisões e motivos. Se atrasar, reduzir o intervalo e isolar a coleta em processo supervisor.

**Bloqueio.** Qualquer pendência em `RIG-04` impede [RIG-05](<RIG-05.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
