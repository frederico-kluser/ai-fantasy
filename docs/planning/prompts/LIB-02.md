# LIB-02 — Permitir configurações externas sem executar código alheio

[Etapa 17 · Entregar o motor independente de qualquer cliente](<../../../ROADMAP.md#lib>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 130 de 136.
- **Pré-requisito** — [LIB-01](<LIB-01.md>) integrada e comprovada.
- **Branch** — `feat/lib-02-version-declarative-rules`.
- **Título do PR** — `feat(lib): version declarative rules`.
- **Área prevista** — `crates/engine`, `examples/consumer`, `docs`, `ci`.

## História e escopo

Quem desenvolver outro produto precisa receber uma biblioteca Rust documentada, um Mundo Base verificável e liberdade de criar o consumidor depois.

- **Entrada** — Pacotes de custos, requisitos, operações permitidas e limites de execução.
- **Entrega** — Formato declarativo versionado e duas demonstrações de regras verificáveis.
- **Referências** — [Decisão de entrega](<../../architecture/adr/0090-native-gpu-engine.md>) · [Recibo final](<../../engineering/gpu-qualification.md#recibo-de-aceite>).

## Funcionamento

Definir pacotes de dados limitados para custos, capacidades, relações e receitas. Validar versão, unidades, profundidade e referências antes do envio. Na GPU interpretar somente operações conhecidas e limitadas. Fixar o pacote no mundo e exigir ramo novo quando mudar a causalidade.

## Testes obrigatórios

1. Descrever produção fantástica de alimento com insumo, limite e tempo e reconciliar o custo.
2. Recusar operação desconhecida, ciclo sem custo e referência quebrada.
3. Mudar apenas o nome de apresentação da regra e preservar efeitos.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Os dois perfis de exemplo executam pelas mesmas primitivas Rust na GPU e o pacote nunca injeta código, rede ou caminho arbitrário.
- [ ] Toda alteração de significado é versionada e nenhuma reabertura usa regras diferentes em silêncio.
- [ ] A troca apenas de rótulo mantém os saldos, os prazos e as escolhas do perfil de produção de alimento.

## Evidência e retomada

Publicar esquema, exemplo mínimo e lista de rejeições. Se a extensão exigir execução arbitrária, limitar a gramática antes de liberar.

**Bloqueio.** Qualquer pendência em `LIB-02` impede [LIB-03](<LIB-03.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
