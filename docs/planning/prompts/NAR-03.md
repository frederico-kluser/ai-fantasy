# NAR-03 — Reutilizar interpretações compatíveis

Execute apenas NAR-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P09 · Interpretação e narrativa sob demanda
- **Dependências diretas** — NAR-02, ARQ-04
- **Branch** — `feat/nar-03-cache-interpretations-by-evidence-and-viewpoint`
- **Título do PR** — `feat(server): cache interpretations by evidence and viewpoint`

## Objetivo

Reutilizar interpretações compatíveis. Contar o mesmo mundo de perspectivas diferentes sem conceder nenhuma autoridade de simulação aos modelos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Leia docs/planning/research-findings.md e as seções R15 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Identifique ramo, versão da projeção, conjunto de fatos, período, perspectiva, pergunta, modelo e revisão. Preserve resultados antigos separadamente. Evite chamadas repetidas para o mesmo pedido.

Inclua campanha, ramo, intervalo, corte de conhecimento, revisão, digest da projeção, origem, autorização, perspectiva, idioma e versões de interpretação na chave. Reautorize no acesso. Uma resposta indisponível mantém a ficha local.

Não altere comportamento, relógio ou memória de um NPC para corrigir uma narração.

## Entregáveis

Cache local de interpretações com origem e invalidação explícita. Área prevista — packages/ai/, apps/server/, apps/web/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Segunda leitura idêntica.
- Mesmos fatos sob testemunha diferente.
- Mudança de pergunta no mesmo ano.
- Alterar um campo por vez e reaproveitar a interpretação do arquivista para uma testemunha ou para o ano anterior.

## Critérios de aceite

- [ ] Acerto compatível não chama a porta nem duplica custo.
- [ ] Trocar qualquer fronteira relevante evita reaproveitamento indevido.
- [ ] Zero acertos indevidos nos controles negativos e nenhum campo privado exposto. A chave idêntica autorizada reutiliza a interpretação.

## Bloqueios e retomada

- **Sinal de bloqueio** — Resultado de outro ramo ou futuro reaparece.
- **Retomada** — Isolar a chave, invalidar o índice afetado e auditar vazamento. Repita o caso afetado e anexe a evidência.

## Cuidados

Decision 2 classifica fatos já consolidados para apresentação. A LLM encena. Use falsos ou gravações, com qualquer ensaio pago separado e autorizado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
