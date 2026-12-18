# NAR-05 — Gerar crônicas e biografias com procedência

Execute apenas NAR-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P09 · Interpretação e narrativa sob demanda
- **Dependências diretas** — NAR-03, VIL-04
- **Branch** — `feat/nar-05-compose-sourced-chronicles-and-biographies`
- **Título do PR** — `feat(narrative): compose sourced chronicles and biographies`

## Objetivo

Gerar crônicas e biografias com procedência. Contar o mesmo mundo de perspectivas diferentes sem conceder nenhuma autoridade de simulação aos modelos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Leia docs/planning/research-findings.md e as seções R15 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Selecione episódios por época, personagem e vínculos causais. Resuma trechos longos em ordem. Mantenha versões incompatíveis atribuídas, intervenções do observador identificadas e períodos desconhecidos visíveis.

Permita ao leitor alternar biografia escrita depois e reencenação da época. Datas de corte e fontes precisam sobreviver à troca de narrador.

Não altere comportamento, relógio ou memória de um NPC para corrigir uma narração.

## Entregáveis

Gerador de capítulos com índice de eventos e representação sem modelo. Área prevista — packages/ai/, apps/server/, apps/web/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Biografia de duas gerações.
- Relatos contraditórios.
- Registro incompleto após mudança de foco.

## Critérios de aceite

- [ ] Qualquer alegação verificável leva ao registro ou fica marcada como hipótese.
- [ ] Reordenar a leitura dos capítulos não muda a campanha.

## Bloqueios e retomada

- **Sinal de bloqueio** — Resumo transforma hipótese em fato.
- **Retomada** — Voltar aos episódios e publicar apenas o trecho respaldado. Repita o caso afetado e anexe a evidência.

## Cuidados

Decision 2 classifica fatos já consolidados para apresentação. A LLM encena. Use falsos ou gravações, com qualquer ensaio pago separado e autorizado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
