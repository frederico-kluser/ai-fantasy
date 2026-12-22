# API-06 — Permitir pedidos de um futuro consumidor

[Etapa 07 · Observar e dirigir o avanço pela biblioteca](<../../../ROADMAP.md#api>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 054 de 136.
- **Pré-requisito** — [API-05](<API-05.md>) integrada e comprovada.
- **Branch** — `feat/api-06-validate-external-intents`.
- **Título do PR** — `feat(api): validate external intents`.
- **Área prevista** — `crates/engine`, `crates/protocol`, `examples/native`.

## História e escopo

Quem construir um cliente depois precisa abrir uma base, observar fatos e continuar a história sem conhecer CUDA ou editar o estado interno.

- **Entrada** — Ator, ação proposta, validade, chave de repetição e revisão esperada.
- **Entrega** — Recibo estável do pedido e vínculo ao fato produzido ou à recusa explicada.
- **Referências** — [Fachada prevista](<../../../ROADMAP.md#contrato-público-proposto>) · [Perspectivas](<../../engineering/village-archive.md>).

## Funcionamento

Descrever propostas tipadas com ator, revisão esperada, validade, parâmetros e chave de repetição. Validar a forma no host e elegibilidade na GPU junto com as propostas autônomas. A resposta distingue recebimento, execução, recusa e expiração. Proibir escrita direta do estado.

## Testes obrigatórios

1. Dois clientes propõem uso da mesma ferramenta e apenas uma ação vence.
2. Reenviar proposta idêntica e obter o mesmo resultado sem consumo adicional.
3. Alterar o conteúdo sob a mesma chave ou usar revisão vencida e obter recusa específica.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada efeito confirmado remete a uma proposta elegível e ao mecanismo normal de conflito do mundo.
- [ ] Comando inválido ou repetido não consome sorteio nem altera o resultado de terceiro.
- [ ] Uma nova proposta sob chave já usada nunca substitui o conteúdo do pedido aceito originalmente.

## Evidência e retomada

Anexar contrato, registros de disputa e matriz de erros. Em dupla aplicação, corrigir a identidade e persistência dos recibos.

**Bloqueio.** Qualquer pendência em `API-06` impede [API-07](<API-07.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
