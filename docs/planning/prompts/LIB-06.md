# LIB-06 — Retirar o protótipo da cadeia de entrega

[Etapa 17 · Entregar o motor independente de qualquer cliente](<../../../ROADMAP.md#lib>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 134 de 136.
- **Pré-requisito** — [LIB-05](<LIB-05.md>) integrada e comprovada.
- **Branch** — `ci/lib-06-retire-legacy-runtime`.
- **Título do PR** — `ci(lib): retire legacy runtime`.
- **Área prevista** — `crates/engine`, `examples/consumer`, `docs`, `ci`.

## História e escopo

Quem desenvolver outro produto precisa receber uma biblioteca Rust documentada, um Mundo Base verificável e liberdade de criar o consumidor depois.

- **Entrada** — Mapa de dependências do protótipo, equivalências de provas e procedimento de recuperação.
- **Entrega** — Cadeia de entrega nativa, arquivo do protótipo preservado e controles de integração comprovados.
- **Referências** — [Decisão de entrega](<../../architecture/adr/0090-native-gpu-engine.md>) · [Recibo final](<../../engineering/gpu-qualification.md#recibo-de-aceite>).

## Funcionamento

Catalogar referências, licenças, vetores e leitores ainda necessários. Preservar o histórico e a recuperação das campanhas antigas em cópia identificada. Migrar a construção obrigatória para o workspace Rust, verificações estáticas, testes locais na GPU e validação dos recibos. Planejar a remoção dos caminhos antigos em mudança própria com inventário prévio.

## Testes obrigatórios

1. Construir e verificar o pacote limpo sem Node, React, navegador ou servidor.
2. Restaurar uma cópia sintética antiga por seu procedimento histórico isolado.
3. Remover o recibo da GPU e confirmar que o agregador obrigatório falha.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Nenhuma dependência do antigo runtime resta na construção, teste ou execução do produto nativo. O histórico e as evidências ainda são recuperáveis.
- [ ] O agregador impede integração sem prova da placa e conserva varredura, licenças, governança e revisão.
- [ ] Uma cópia histórica conhecida ainda pode ser recuperada fora do pacote nativo depois de retirar a cadeia anterior de construção.

## Evidência e retomada

Entregar inventário anterior e posterior, restauração e matriz de CI. Se algo ficar irrecuperável, manter a cópia histórica isolada e corrigir a migração.

**Bloqueio.** Qualquer pendência em `LIB-06` impede [LIB-07](<LIB-07.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
