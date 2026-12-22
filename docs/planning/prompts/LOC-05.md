# LOC-05 — Atribuir eventos individuais no retorno

[Etapa 13 · Simular regiões e retornar a uma localidade](<../../../ROADMAP.md#loc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 101 de 136.
- **Pré-requisito** — [LOC-04](<LOC-04.md>) integrada e comprovada.
- **Branch** — `feat/loc-05-restore-conditional-life-events`.
- **Título do PR** — `feat(loc): restore conditional life events`.
- **Área prevista** — `kernels/region`, `kernels/return`, `benches/region`.

## História e escopo

Quem volta a uma cidade precisa encontrar os compromissos já conhecidos e uma história individual compatível com o que ocorreu fora dela.

- **Entrada** — Âncoras confirmadas, totais demográficos e candidatos elegíveis por época.
- **Entrega** — Atribuição individual condicionada com massas e escolhas persistidas.
- **Referências** — [Casos exatos](<../../engineering/reconstruction-oracle.md>) · [Domínio de validade](<../../engineering/gpu-qualification.md#validade-de-simulações-reduzidas>).

## Funcionamento

Classificar fatos fixos, variáveis livres e possibilidades descartadas. Resolver nascimentos, mortes, uniões e migrações por elegibilidade em cada data. Sortear na GPU com massas condicionadas às janelas futuras. Guardar suporte, tentativa e escolha confirmada em domínios isolados.

## Testes obrigatórios

1. Fixar uma morte anterior à união proposta e excluí-la do suporte.
2. Preservar um viajante já identificado na cidade vizinha.
3. Esgotar a busca de um caso viável e manter a revisão externa inalterada.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Todos os eventos atribuídos pertencem ao suporte temporal correto e respeitam o balanço por grupo e data.
- [ ] Nenhuma tentativa de busca consome o próximo sorteio da campanha. O resultado aceito pode ser repetido sem nova busca.
- [ ] Uma pessoa com óbito anterior à união proposta recebe massa zero nessa atribuição em todas as ordens de visita.

## Evidência e retomada

Arquivar elegíveis, massas e decisões por intervalo. Se houver viés em favor do primeiro candidato, rever a amostragem antes de ampliar a cena.

**Bloqueio.** Qualquer pendência em `LOC-05` impede [LOC-06](<LOC-06.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
