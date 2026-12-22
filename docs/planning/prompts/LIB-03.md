# LIB-03 — Provar usos futuros com consumidores de dados

[Etapa 17 · Entregar o motor independente de qualquer cliente](<../../../ROADMAP.md#lib>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 131 de 136.
- **Pré-requisito** — [LIB-02](<LIB-02.md>) integrada e comprovada.
- **Branch** — `test/lib-03-verify-independent-consumers`.
- **Título do PR** — `test(lib): verify independent consumers`.
- **Área prevista** — `crates/engine`, `examples/consumer`, `docs`, `ci`.

## História e escopo

Quem desenvolver outro produto precisa receber uma biblioteca Rust documentada, um Mundo Base verificável e liberdade de criar o consumidor depois.

- **Entrada** — Pacote aprovado, um solicitante de ação e um leitor de trajetória sem dependência de cliente.
- **Entrega** — Dois consumidores mínimos reproduzíveis com permissões e efeitos documentados.
- **Referências** — [Decisão de entrega](<../../architecture/adr/0090-native-gpu-engine.md>) · [Recibo final](<../../engineering/gpu-qualification.md#recibo-de-aceite>).

## Funcionamento

Construir dois programas mínimos de teste fora do motor. Um consulta fatos e propõe uma ação de NPC, outro solicita trajetória e relações com fontes por época. Usar só dados estruturados. Mostrar que a aplicação pode escolher apresentação própria sem importar código do simulador além da API.

## Testes obrigatórios

1. Ler a mesma venda como testemunha e como pessoa informada meses depois.
2. Enviar duas vezes a mesma ação e verificar idempotência.
3. Desconectar os leitores durante um avanço e comparar com a execução silenciosa.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Os consumidores compilam separadamente, respeitam conhecimento e obtêm o mesmo núcleo factual quando autorizados.
- [ ] Não existe dependência de janela, áudio, renderização, servidor, IA ou adaptador de jogo no pacote de produção.
- [ ] Os dois consumidores usam o mesmo manifesto e divergem apenas no conteúdo permitido pela época e pela perspectiva.

## Evidência e retomada

Arquivar projetos de exemplo e respostas anotadas. Se um caso exigir acesso ao estado mutável, reformular a consulta ou proposta.

**Bloqueio.** Qualquer pendência em `LIB-03` impede [LIB-04](<LIB-04.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
