# RIG-08 — Provar o ciclo de vida do primeiro despacho

[Etapa 01 · Provar Rust na placa de referência](<../../../ROADMAP.md#rig>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 008 de 136.
- **Pré-requisito** — [RIG-07](<RIG-07.md>) integrada e comprovada.
- **Branch** — `test/rig-08-trace-native-dispatch`.
- **Título do PR** — `test(rig): trace native dispatch`.
- **Área prevista** — `crates/driver`, `kernels/probe`, `xtask`.

## História e escopo

Quem integra o motor precisa conseguir reproduzir uma execução real e detectar uma máquina inadequada antes de abrir um mundo.

- **Entrada** — Módulo da sonda, comprimentos de teste e dados com bordas protegidas.
- **Entrega** — Executor mínimo com criação, submissão, conclusão, diagnóstico e destruição conferidos.
- **Referências** — [Decisão de plataforma](<../../architecture/adr/0090-native-gpu-engine.md>) · [Transição](<../../../ROADMAP.md#transição>).

## Funcionamento

Encapsular contexto, módulo, fila, evento e buffers com donos Rust e destruição em ordem inversa após conclusão. Lançar uma transformação inteira com vetor conhecido. Vincular recibo ao módulo e kernel e propagar falhas assíncronas na sincronização. Delimitar chamadas inseguras com precondições verificáveis.

## Testes obrigatórios

1. Executar tamanhos 0, 1, 31, 32, 33 e 1.025 com resultado previsto.
2. Injetar erro após a submissão e impedir um falso sucesso.
3. Criar e destruir 100 contextos em série verificando os recursos vivos.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [x] Todos os vetores físicos coincidem com os esperados e o rastro confirma a execução no dispositivo.
- [x] Ao fim de cada ciclo restam zero recursos próprios vivos e zero erros sem classificação.
- [x] O lote de zero itens não lança trabalho inválido e cada lote não vazio tem conclusão positiva ou erro confirmado.

## Evidência e retomada

[Recibo de aceite](<../../evaluation/2026-12-22-rig-08-gpu.md>) · [PR 170](https://github.com/frederico-kluser/ai-fantasy/pull/170)

Anexar rastros de sucesso e aborto e inventário de chamadas inseguras. Corrigir a propriedade do primeiro recurso órfão antes de avançar.

**Bloqueio.** Qualquer pendência em `RIG-08` impede [VRM-01](<VRM-01.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
