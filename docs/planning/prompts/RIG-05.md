# RIG-05 — Selecionar a GPU correta e recusar incompatibilidade

[Etapa 01 · Provar Rust na placa de referência](<../../../ROADMAP.md#rig>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 005 de 136.
- **Pré-requisito** — [RIG-04](<RIG-04.md>) integrada e comprovada.
- **Branch** — `feat/rig-05-select-reference-device`.
- **Título do PR** — `feat(rig): select reference device`.
- **Área prevista** — `crates/driver`, `kernels/probe`, `xtask`.

## História e escopo

Quem integra o motor precisa conseguir reproduzir uma execução real e detectar uma máquina inadequada antes de abrir um mundo.

- **Entrada** — Seletor local, dispositivos enumerados, recursos mínimos e limites do monitor.
- **Entrega** — Dispositivo escolhido e perfil de capacidades verificado, ou erro antes da abertura.
- **Referências** — [Decisão de plataforma](<../../architecture/adr/0090-native-gpu-engine.md>) · [Transição](<../../../ROADMAP.md#transição>).

## Funcionamento

Consultar a API do driver em Rust. Identificar dispositivo por seletor estável local, capacidade de computação, memória e limites por lançamento. Exigir seleção inequívoca. Expor só perfil anonimizado nos relatórios. Diferenciar ausência, permissão, capacidade e memória insuficiente.

## Testes obrigatórios

1. Enumerar a 4070 Laptop ao lado da integrada e escolher a NVIDIA autorizada.
2. Trocar a ordem de enumeração e preservar a escolha.
3. Usar lista vazia, duas candidatas sem seletor ou driver indisponível e obter erros distintos.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [x] Recibo físico confirma capacidade 8.9 e capacidade de memória medida antes da criação.
- [x] Nenhuma GPU substituta ou caminho de CPU executa uma simulação recusada.
- [x] O relatório identifica a placa de referência sem expor número de série, identificador privado ou caminho pessoal.

## Evidência e retomada

[Recibo de aceite](<../../evaluation/2026-12-22-rig-05-gpu.md>) · [PR 165](https://github.com/frederico-kluser/ai-fantasy/pull/165)

Guardar matriz de capacidades e erros tipados. Em seleção ambígua, exigir identificação local explícita antes do contexto.

**Bloqueio.** Qualquer pendência em `RIG-05` impede [RIG-06](<RIG-06.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
