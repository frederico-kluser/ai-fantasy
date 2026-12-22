# LIB-04 — Endurecer a leitura de arquivos e pedidos externos

[Etapa 17 · Entregar o motor independente de qualquer cliente](<../../../ROADMAP.md#lib>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 132 de 136.
- **Pré-requisito** — [LIB-03](<LIB-03.md>) integrada e comprovada.
- **Branch** — `test/lib-04-harden-package-ingress`.
- **Título do PR** — `test(lib): harden package ingress`.
- **Área prevista** — `crates/engine`, `examples/consumer`, `docs`, `ci`.

## História e escopo

Quem desenvolver outro produto precisa receber uma biblioteca Rust documentada, um Mundo Base verificável e liberdade de criar o consumidor depois.

- **Entrada** — Pacotes sintéticos, deltas, regras, filtros, corpus de entradas malformadas e limites.
- **Entrega** — Relatório de rejeições seguras e regressões reproduzíveis para todas as fronteiras de dados.
- **Referências** — [Decisão de entrega](<../../architecture/adr/0090-native-gpu-engine.md>) · [Recibo final](<../../engineering/gpu-qualification.md#recibo-de-aceite>).

## Funcionamento

Limitar comprimentos, contagens, profundidade, expansão e caminhos antes de alocar. Validar tipos e referências cruzadas de mundos, regras, deltas e filtros. Usar entradas sintéticas malformadas, mutações determinísticas e um corpus mínimo de regressões. Tratar falhas como valores documentados.

## Testes obrigatórios

1. Truncar um pacote pequeno em cada posição e recusar os cortes inválidos.
2. Solicitar tamanhos extremos, páginas sobrepostas ou referências fora da raiz e conferir recusa precoce.
3. Repetir leituras válidas após uma sequência de recusas e conferir os recursos.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Zero encerramentos inesperados, espera sem limite ou gravação fora da área permitida. Toda entrada inválida do corpus é recusada sem alterar a campanha.
- [ ] A fronteira insegura tem inventário e justificativa de validade por operação com testes de limite.
- [ ] Após cada entrada recusada, uma solicitação válida subsequente produz a mesma resposta que em uma sessão limpa.

## Evidência e retomada

Entregar corpus, contagens e casos mínimos. Corrigir a primeira validação ausente e reexecutar todos os leitores afetados.

**Bloqueio.** Qualquer pendência em `LIB-04` impede [LIB-05](<LIB-05.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
