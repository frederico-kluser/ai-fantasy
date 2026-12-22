# LIB-01 — Estabilizar a superfície pública em Rust

[Etapa 17 · Entregar o motor independente de qualquer cliente](<../../../ROADMAP.md#lib>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 129 de 136.
- **Pré-requisito** — [VEL-08](<VEL-08.md>) integrada e comprovada.
- **Branch** — `feat/lib-01-stabilize-native-library`.
- **Título do PR** — `feat(lib): stabilize native library`.
- **Área prevista** — `crates/engine`, `examples/consumer`, `docs`, `ci`.

## História e escopo

Quem desenvolver outro produto precisa receber uma biblioteca Rust documentada, um Mundo Base verificável e liberdade de criar o consumidor depois.

- **Entrada** — Fachada experimentada, casos de uso, erros, concorrência e consumidores independentes.
- **Entrega** — Contrato público Rust estável com documentação de uso, propriedade e evolução.
- **Referências** — [Decisão de entrega](<../../architecture/adr/0090-native-gpu-engine.md>) · [Recibo final](<../../engineering/gpu-qualification.md#recibo-de-aceite>).

## Funcionamento

Inventariar símbolos públicos, versões dos tipos e limites de compatibilidade. Tornar opacos os recursos internos. Documentar propriedade, tempo de vida, segurança entre threads, cancelamento e estados de erro. Impedir escape de referências a páginas da GPU e dependências do backend na API.

## Testes obrigatórios

1. Compilar um consumidor que conhece apenas a biblioteca e seus tipos públicos.
2. Manter uma resposta válida após fechar o mundo, conforme a posse documentada.
3. Tentar compartilhar um escritor indevidamente e obter erro de compilação ou recusa segura.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Todos os símbolos públicos têm contrato e exemplo ou teste de uso. Nenhuma chamada pública exige código inseguro do consumidor.
- [ ] O cliente consegue completar o ciclo de vida e tratar toda categoria de falha sem acessar drivers diretamente.
- [ ] A documentação define explicitamente o destino dos leitores, cópias e comandos pendentes ao fechar uma sessão.

## Evidência e retomada

Anexar inventário e testes de compilação válidos e inválidos. Reduzir a superfície pública se um detalhe interno se tornar obrigatório.

**Bloqueio.** Qualquer pendência em `LIB-01` impede [LIB-02](<LIB-02.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
