# NAR-06 — Oferecer leitura sob demanda com custo visível

Execute apenas NAR-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P09 · Interpretação e narrativa sob demanda
- **Dependências diretas** — NAR-04, NAR-05
- **Branch** — `feat/nar-06-request-and-inspect-optional-narratives`
- **Título do PR** — `feat(web): request and inspect optional narratives`

## Objetivo

Oferecer leitura sob demanda com custo visível. Contar o mesmo mundo de perspectivas diferentes sem conceder nenhuma autoridade de simulação aos modelos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Leia docs/planning/research-findings.md e as seções R15 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Exponha período, observador, prévia do conteúdo permitido, custo conhecido e limite de gasto. Preserve a operação local sem chave. Registre recusas e interrupções sem exibir segredos.

Ofereça a ficha local também em recusa, resposta incompleta e indisponibilidade. Apresente o custo da leitura ao solicitante e mantenha os controles de tempo separados.

Não altere comportamento, relógio ou memória de um NPC para corrigir uma narração.

## Entregáveis

Leitor, cancelamento, exportação e rotas locais validadas. Área prevista — packages/ai/, apps/server/, apps/web/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Ler sem chave.
- Cancelar geração já faturada.
- Modelo recusa ou demora.

## Critérios de aceite

- [ ] A campanha continua com todos os provedores indisponíveis.
- [ ] Custo ausente aparece como desconhecido e cada cobrança conhecida conta uma vez.

## Bloqueios e retomada

- **Sinal de bloqueio** — Chave, texto privado ou autorização aparece em log ou navegador.
- **Retomada** — Suspender a rota e revisar projeções e registros. Repita o caso afetado e anexe a evidência.

## Cuidados

Decision 2 classifica fatos já consolidados para apresentação. A LLM encena. Use falsos ou gravações, com qualquer ensaio pago separado e autorizado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
