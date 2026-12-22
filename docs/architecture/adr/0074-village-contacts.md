# ADR 0074 — Reconstruir os contatos a cada leitura confirmada

- **Status** — Proposto
- **Data** — 2026-12-22
- **Decisores** — @frederico-kluser
- **Relacionado** — [VIL-02](<../../planning/prompts/VIL-02.md>),
  [população](<0070-village-population.md>),
  [índices de contato](<../../engineering/village-contacts.md>),
  [R01, R04 e R12](<../../studies/AI-Fantasy-Pesquisa.md>)

## Contexto

Consultar apenas os presentes na praça perde compromissos a distância. Por outro
lado, gerar todas as duplas cria estado sem encontro, parentesco conhecido ou
relato recebido. Usar a genealogia ou a cadeia de transmissão completa para
preencher essas lacunas revelaria informação privada.

## Decisão

1. Derivar listas temporárias de um instante confirmado. A identidade existe
   mesmo sem vínculos. A presença obedece aos intervalos de LAR-02. Uma pessoa
   conhece um vínculo direto a partir da divulgação dirigida e uma fonte a partir
   da lembrança identificada de PSI-01.
2. Cruzar compromissos divulgados com a revisão exata de TEM-03. Preservar a ordem
   da agenda para vencimentos, inclusive entre fases. Um cancelamento reconhecido
   retira o compromisso. Uma revisão desconhecida invalida o corte.
3. Conservar uma entrada por participante e lugar, listas por destinatário,
   vencimentos e o próximo prazo pessoal. Expandir apenas as opções da consulta.
   Unir motivos por identidade e registrar descartes, pesos e sorteio endereçado.
4. A varredura de referência e o índice compartilham a leitura das fontes e a
   regra de escolha. O inspetor recebe o custo separado da decisão. Nenhuma
   consulta cria encontro, envia comunicação ou move a agenda.

## Consequências e reversão

A reconstrução tem custo próprio. Uma praça lotada continua a gerar muitas
alternativas se todos decidirem ao mesmo tempo. A avaliação deve separar esse
custo do de percorrer opções. As listas vivem fora dos arquivos de campanha.
Após mudança de instante, agenda ou conhecimento, o coordenador abre outro
índice. Em caso de divergência pode usar a varredura no mesmo corte, preservar
a primeira diferença e comparar de novo antes de voltar ao índice.
