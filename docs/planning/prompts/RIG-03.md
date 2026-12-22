# RIG-03 — Impedir avanço com evidência incompleta

[Etapa 01 · Provar Rust na placa de referência](<../../../ROADMAP.md#rig>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 003 de 136.
- **Pré-requisito** — [RIG-02](<RIG-02.md>) integrada e comprovada.
- **Branch** — `ci/rig-03-validate-task-evidence`.
- **Título do PR** — `ci(rig): validate task evidence`.
- **Área prevista** — `xtask`, `.github/workflows`.

## História e escopo

Quem integra o motor precisa conseguir reproduzir uma execução real e detectar uma máquina inadequada antes de abrir um mundo.

- **Entrada** — Índice, fichas, relatórios versionados e estado das integrações.
- **Entrega** — Validador Rust com código de saída bloqueante, ID, campo divergente e próximo ID válido.
- **Referências** — [Decisão de plataforma](<../../architecture/adr/0090-native-gpu-engine.md>) · [Transição](<../../../ROADMAP.md#transição>).

## Funcionamento

Criar verificador Rust para a ordem publicada, relatórios, versão do protocolo e identidade do código ensaiado. Validar a base dos PRs e a conclusão de todo o prefixo. Integrar ao agregador obrigatório preservando os controles existentes. A verificação desta própria tarefa começa pelo protocolo manual.

## Testes obrigatórios

1. Usar roteiro sintético com três linhas e liberar apenas a segunda após aprovar a primeira.
2. Retirar um anexo ou trocar o identificador do binário e bloquear.
3. Inserir ciclo, ID repetido ou conclusão após falha e informar a primeira divergência.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [x] Toda adulteração do conjunto de teste produz falha e identifica ID e campo.
- [x] Um check pendente ou relatório de outra revisão jamais produz autorização. O CI comum consegue conferir o recibo offline.
- [x] Os [oito defeitos de estrutura e os seis casos de decisão](<../../engineering/gpu-qualification.md#casos-de-controle-do-verificador>) possuem saídas verificadas.

## Evidência e retomada

[Recibo de aceite](<../../evaluation/2026-12-22-rig-03-gpu.md>) · [PR 163](https://github.com/frederico-kluser/ai-fantasy/pull/163)

Anexar matriz de decisões, relatório de autoavaliação e prova do agregador. Corrigir o validador antes de utilizá-lo nos demais PRs.

**Bloqueio.** Qualquer pendência em `RIG-03` impede [RIG-04](<RIG-04.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
