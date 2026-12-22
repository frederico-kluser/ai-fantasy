# POP-05 — Indexar contatos e obrigações por relevância

[Etapa 05 · Fundar uma vila que funciona sozinha](<../../../ROADMAP.md#pop>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 037 de 136.
- **Pré-requisito** — [POP-04](<POP-04.md>) integrada e comprovada.
- **Branch** — `feat/pop-05-index-active-relations`.
- **Título do PR** — `feat(pop): index active relations`.
- **Área prevista** — `kernels/foundation`, `kernels/households`, `crates/world-schema`.

## História e escopo

Quem recebe um mundo precisa encontrar pessoas com história, lugar, vínculos e meios para viver desde a primeira revisão.

- **Entrada** — Relações dirigidas, moradias, presença e prazos de contratos.
- **Entrega** — Índices esparsos de consulta bidirecional com custo demonstrado por vínculo.
- **Referências** — [Fundação](<../../engineering/village-foundation.md>) · [Contatos](<../../engineering/village-contacts.md>) · [Primeiro mês](<../../engineering/village-first-month.md>).

## Funcionamento

Construir colunas esparsas por morador, localidade e período. Separar relações dirigidas, encontros possíveis e deveres ativos. Atualizar apenas segmentos modificados e manter ordem estável dos vizinhos. Contar entradas antes de reservar espaço.

## Testes obrigatórios

1. Uma aldeia com três relações guarda apenas as arestas declaradas.
2. Uma pessoa muda de casa e desaparece do índice de presença antigo no corte exato.
3. Uma pessoa concentra todos os contatos e o índice cheio recusa o excedente sem truncar.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Consultas por origem e destino conferem com a lista canônica em todas as revisões de teste.
- [ ] O espaço medido segue pessoas mais vínculos ativos e não reserva uma matriz quadrática vazia.
- [ ] No caso de mudança de casa, a consulta inversa de cada residência coincide com o cadastro da pessoa em ambos os cortes.

## Evidência e retomada

Anexar graus, intervalos e bytes por aresta. Rever o índice reverso se ele divergir da lista direta.

**Bloqueio.** Qualquer pendência em `POP-05` impede [POP-06](<POP-06.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
