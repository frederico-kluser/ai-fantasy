# RIG-06 — Compilar kernels Rust para a arquitetura medida

[Etapa 01 · Provar Rust na placa de referência](<../../../ROADMAP.md#rig>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 006 de 136.
- **Pré-requisito** — [RIG-05](<RIG-05.md>) integrada e comprovada.
- **Branch** — `build/rig-06-compile-rust-device-code`.
- **Título do PR** — `build(rig): compile rust device code`.
- **Área prevista** — `crates/driver`, `kernels/probe`, `xtask`.

## História e escopo

Quem integra o motor precisa conseguir reproduzir uma execução real e detectar uma máquina inadequada antes de abrir um mundo.

- **Entrada** — Fonte Rust mínima de dispositivo, perfil de arquitetura e toolchain fixada.
- **Entrega** — Módulo PTX reproduzível e manifesto que associa símbolos às fontes e ao compilador.
- **Referências** — [Decisão de plataforma](<../../architecture/adr/0090-native-gpu-engine.md>) · [Transição](<../../../ROADMAP.md#transição>).

## Funcionamento

Produzir PTX a partir de código Rust sem biblioteca padrão, com alvo nvptx64-nvidia-cuda e sm_89. Fixar nightly, componentes e opções também para core. Registrar hash dos artefatos e contrato de símbolos. Manter o carregamento do módulo separado da execução de regras.

## Testes obrigatórios

1. Construir o mesmo módulo duas vezes em ambiente congelado e comparar o PTX normalizado.
2. Misturar alvos de arquitetura e bloquear o pacote.
3. Remover o ponto de entrada e exigir erro de carga identificável.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [x] A cadeia reproduz módulo carregável na GPU de referência sem código de simulação em outra linguagem.
- [x] Lista de entradas, arquitetura e resumo de conteúdo são validados antes da primeira execução.
- [x] Uma troca de arquitetura ou de símbolo invalida o módulo anterior antes da execução e identifica qual campo divergiu.

## Evidência e retomada

[Recibo de aceite](<../../evaluation/2026-12-22-rig-06-gpu.md>) · [PR 166](https://github.com/frederico-kluser/ai-fantasy/pull/166)

Arquivar receita e diagnóstico de carga. Em incompatibilidade, fixar versões compatíveis e repetir a construção limpa.

**Bloqueio.** Qualquer pendência em `RIG-06` impede [RIG-07](<RIG-07.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
