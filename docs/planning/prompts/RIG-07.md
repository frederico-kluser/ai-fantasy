# RIG-07 — Conferir o contrato binário entre host e GPU

[Etapa 01 · Provar Rust na placa de referência](<../../../ROADMAP.md#rig>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 007 de 136.
- **Pré-requisito** — [RIG-06](<RIG-06.md>) integrada e comprovada.
- **Branch** — `feat/rig-07-enforce-device-abi`.
- **Título do PR** — `feat(rig): enforce device abi`.
- **Área prevista** — `crates/driver`, `kernels/probe`, `xtask`.

## História e escopo

Quem integra o motor precisa conseguir reproduzir uma execução real e detectar uma máquina inadequada antes de abrir um mundo.

- **Entrada** — Catálogo de tipos compartilhados e vetores com padrões binários conhecidos.
- **Entrega** — Layout canônico e sonda de leitura e escrita que falha em diferença de largura ou alinhamento.
- **Referências** — [Decisão de plataforma](<../../architecture/adr/0090-native-gpu-engine.md>) · [Transição](<../../../ROADMAP.md#transição>).

## Funcionamento

Descrever offsets, alinhamento, tamanho, versão e ordem dos bytes dos campos compartilhados. Usar inteiros de largura fixa, índices validados e preenchimento inicializado. Uma sonda escreve de volta os campos e tamanhos interpretados no dispositivo. Concentrar os acessos inseguros no adaptador e em primitivas auditadas.

## Testes obrigatórios

1. Transportar zero, máximo e padrão alternado em lote de 33 registros.
2. Alterar um offset ou a versão e recusar antes do despacho de domínio.
3. Verificar sentinelas nas duas pontas e em lacunas de alinhamento.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [x] Todos os campos retornam bit a bit iguais e todas as sentinelas permanecem intactas.
- [x] Zero ponteiros do host, enumeração inválida ou byte não inicializado cruza a interface de dados.
- [x] Um contrato incompatível não chega ao primeiro kernel de regras, mesmo que o tamanho total do registro permaneça igual.

## Evidência e retomada

[Recibo de aceite](<../../evaluation/2026-12-22-rig-07-gpu.md>) · [PR 169](https://github.com/frederico-kluser/ai-fantasy/pull/169)

Entregar desenho dos registros e laudo da sonda. Em divergência, bloquear a versão inteira e corrigir o layout.

**Bloqueio.** Qualquer pendência em `RIG-07` impede [RIG-08](<RIG-08.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
