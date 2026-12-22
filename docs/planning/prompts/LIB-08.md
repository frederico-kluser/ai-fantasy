# LIB-08 — Emitir o parecer final do Hermeneutic Core

[Etapa 17 · Entregar o motor independente de qualquer cliente](<../../../ROADMAP.md#lib>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 136 de 136.
- **Pré-requisito** — [LIB-07](<LIB-07.md>) integrada e comprovada.
- **Branch** — `docs/lib-08-certify-engine-readiness`.
- **Título do PR** — `docs(lib): certify engine readiness`.
- **Área prevista** — `docs/evaluation`, `docs/planning`.

## História e escopo

Quem desenvolver outro produto precisa receber uma biblioteca Rust documentada, um Mundo Base verificável e liberdade de criar o consumidor depois.

- **Entrada** — Prefixo aprovado, versão do pacote, matriz de capacidades e recibos obrigatórios.
- **Entrega** — Parecer de prontidão ou bloqueio com versão, máquinas atendidas e primeiro motivo impeditivo.
- **Referências** — [Decisão de entrega](<../../architecture/adr/0090-native-gpu-engine.md>) · [Recibo final](<../../engineering/gpu-qualification.md#recibo-de-aceite>).

## Funcionamento

Reconciliar as 135 fichas anteriores e a prova desta revisão. Auditar o caminho da semente ao ano observado e do checkpoint ao futuro, com tempos, integridade, memória e dispositivo. Declarar exatamente quais perfis foram comprovados, as restrições de uso e o procedimento de recuperação. Separar a aprovação técnica de uma publicação externa.

## Testes obrigatórios

1. Excluir uma evidência ou inserir uma pendência e exigir veredito bloqueado.
2. Substituir o pacote ensaiado por outro e recusar a cadeia.
3. Reconstruir o parecer em leitura independente a partir dos recibos e exemplos reproduzíveis.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] O parecer favorável exige o prefixo integral aprovado, os controles desta tarefa e zero bloqueio em aberto. O encerramento só se confirma após a integração desta ficha.
- [ ] A entrega contém somente motor, dados, documentação e provas. Nenhuma aplicação final ou publicação automática integra o aceite.
- [ ] Um revisor consegue reproduzir o veredito somente com os recibos e os artefatos identificados, sem depender do ambiente do autor.

## Evidência e retomada

Depositar matriz final por ID, versão e perfil, inclusive falhas históricas. Em qualquer falta, emitir parecer bloqueado e reabrir a primeira tarefa responsável.

**Bloqueio.** Qualquer pendência em `LIB-08` impede o encerramento técnico. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
