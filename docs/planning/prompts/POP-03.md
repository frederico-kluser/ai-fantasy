# POP-03 — Distribuir moradias, locais e direitos de acesso

[Etapa 05 · Fundar uma vila que funciona sozinha](<../../../ROADMAP.md#pop>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 035 de 136.
- **Pré-requisito** — [POP-02](<POP-02.md>) integrada e comprovada.
- **Branch** — `feat/pop-03-assign-dwellings-and-access`.
- **Título do PR** — `feat(pop): assign dwellings and access`.
- **Área prevista** — `kernels/foundation`, `kernels/households`, `crates/world-schema`.

## História e escopo

Quem recebe um mundo precisa encontrar pessoas com história, lugar, vínculos e meios para viver desde a primeira revisão.

- **Entrada** — Lares, lotação, direitos vigentes e oferta de locais por assentamento.
- **Entrega** — Distribuição das famílias com vagas restantes e calendário de permissões.
- **Referências** — [Fundação](<../../engineering/village-foundation.md>) · [Contatos](<../../engineering/village-contacts.md>) · [Primeiro mês](<../../engineering/village-first-month.md>).

## Funcionamento

Construir casas, fontes, oficinas e locais coletivos nos sítios válidos. Atribuir capacidade, titular, ocupante e permissão com intervalos próprios. Reservar vagas para o lar de forma indivisível. Registrar uma mudança futura sem antecipar presença.

## Testes obrigatórios

1. Disputar a última vaga com dois lares e conferir o vencedor e o motivo da recusa.
2. Permitir que uma pessoa more em imóvel de outra sem transferir propriedade.
3. Encerrar permissão no instante de entrada e rejeitar acesso posterior.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Nenhum lugar ultrapassa a lotação, nenhum morador ocupa dois locais incompatíveis e todo acesso tem fundamento vigente.
- [ ] Titularidade e moradia podem divergir e são consultáveis nos dois lados de uma mudança.
- [ ] Uma permissão vencida no instante da entrada não concede um único intervalo adicional de presença.

## Evidência e retomada

Guardar ocupação por horário e direitos ativos. Se houver sobreposição, rever as reservas antes de publicar posições.

**Bloqueio.** Qualquer pendência em `POP-03` impede [POP-04](<POP-04.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
