# LIB-05 — Preparar uma distribuição mínima e identificável

[Etapa 17 · Entregar o motor independente de qualquer cliente](<../../../ROADMAP.md#lib>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 133 de 136.
- **Pré-requisito** — [LIB-04](<LIB-04.md>) integrada e comprovada.
- **Branch** — `build/lib-05-verify-native-distribution`.
- **Título do PR** — `build(lib): verify native distribution`.
- **Área prevista** — `crates/engine`, `examples/consumer`, `docs`, `ci`.

## História e escopo

Quem desenvolver outro produto precisa receber uma biblioteca Rust documentada, um Mundo Base verificável e liberdade de criar o consumidor depois.

- **Entrada** — Biblioteca, módulos, manifesto, licenças, documentação e mundo sintético de referência.
- **Entrega** — Pacote rastreável com inventário de artefatos e procedimento de instalação offline.
- **Referências** — [Decisão de entrega](<../../architecture/adr/0090-native-gpu-engine.md>) · [Recibo final](<../../engineering/gpu-qualification.md#recibo-de-aceite>).

## Funcionamento

Empacotar biblioteca, metadados de compilação, módulos gerados de Rust, manifesto, documentação e exemplo sintético limitado. Registrar procedência e licenças de terceiros e separar pré-requisitos externos do conteúdo redistribuído. Verificar instalação limpa sem credenciais de desenvolvimento.

## Testes obrigatórios

1. Montar o pacote duas vezes com entradas fixas e comparar inventários e artefatos relevantes.
2. Instalar em pasta vazia e abrir o exemplo sem rede.
3. Remover o driver em ambiente simulado e obter orientação antes de alterar o disco.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada arquivo distribuído tem finalidade, origem, licença e versão. O pacote não contém campanhas pessoais, chaves, cliente web ou dependência de serviço.
- [ ] A reprodução identifica o mesmo módulo ensaiado e a mesma versão das regras e declara diferenças de embalagem permitidas.
- [ ] A ausência do driver é identificada pelo diagnóstico de instalação sem criar uma base vazia ou substituir arquivos.

## Evidência e retomada

Anexar inventário de componentes e roteiro de instalação. Bloquear a distribuição quando a procedência ou o direito de redistribuição for incerto.

**Bloqueio.** Qualquer pendência em `LIB-05` impede [LIB-06](<LIB-06.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
