# API-05 — Rastrear a origem de uma mudança

[Etapa 07 · Observar e dirigir o avanço pela biblioteca](<../../../ROADMAP.md#api>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 053 de 136.
- **Pré-requisito** — [API-04](<API-04.md>) integrada e comprovada.
- **Branch** — `feat/api-05-inspect-causal-history`.
- **Título do PR** — `feat(api): inspect causal history`.
- **Área prevista** — `crates/engine`, `crates/protocol`, `examples/native`.

## História e escopo

Quem construir um cliente depois precisa abrir uma base, observar fatos e continuar a história sem conhecer CUDA ou editar o estado interno.

- **Entrada** — Fato selecionado, escopo autorizado, data de corte e orçamento de percurso.
- **Entrega** — Cadeia de causas e consequências paginada, com omissões justificadas por acesso ou limite.
- **Referências** — [Fachada prevista](<../../../ROADMAP.md#contrato-público-proposto>) · [Perspectivas](<../../engineering/village-archive.md>).

## Funcionamento

Permitir consultas de um evento para suas causas e consequências, por pessoa, objeto e período. A GPU limita a travessia por profundidade, bytes e perspectiva. Identificar vínculos omitidos sem expor informação protegida. Manter a verdade registrada separada de alegações pessoais.

## Testes obrigatórios

1. Rastrear a redução de um estoque até uma entrega confirmada.
2. Consultar antes da entrega e impedir leitura do futuro.
3. Limitar a travessia a dois níveis e recuperar o restante com cursor válido.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada consequência visível tem causa navegável ou limite de acesso declarado e nenhuma ligação aponta para revisão futura.
- [ ] Consultar o histórico deixa intactos relógio, memória das pessoas e agenda.
- [ ] A página obtida após limite de profundidade continua a mesma travessia sem duplicar nem omitir uma ligação permitida.

## Evidência e retomada

Entregar árvore de causas de uma família por duas perspectivas. Rever o filtro antes da travessia se ele revelar identificadores privados.

**Bloqueio.** Qualquer pendência em `API-05` impede [API-06](<API-06.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
