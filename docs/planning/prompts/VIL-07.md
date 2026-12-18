# VIL-07 — Decidir a primeira entrega da vila

Execute apenas VIL-07 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — VIL-06
- **Branch** — `docs/vil-07-assess-the-first-village-milestone`
- **Título do PR** — `docs(village): assess the first village milestone`

## Objetivo

Decidir a primeira entrega da vila. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R12, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Reúna evidências do mês, da década e dos 50 anos. Escolha histórias sem conhecer o ramo, peça avaliação de causalidade sem prosa e mostre as falhas. Delimite o que está demonstrado para o uso seguinte.

Anexe o perfil testado, condições em que o motor deve parar, cenários sem efeito, custos e incerteza. Separe aceitação da vila detalhada de uso de narrador, validade histórica, desempenho agregado e viabilidade do retorno.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Parecer da vila em docs/evaluation/ com escopo aprovado, pendências e instruções de reprodução. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Revise os casos no documento e aponte a seção que resolve cada um.

- História sem explicação suficiente.
- Análise humana ausente.
- Revisão de um ano crítico no navegador.
- Declarar naturalidade sem leitores ou rejeitar a vila somente por inexistir integração de narrativa.

## Critérios de aceite

- [ ] O parecer distingue execução, plausibilidade e avaliação pendente.
- [ ] A passagem à expansão exige invariantes aprovadas, orçamento atendido e classificação das ressalvas, com cada alegação de credibilidade limitada à evidência obtida.
- [ ] O parecer delimita versão, população inicial, horizonte, grupos e evidência de cada alegação. A entrega independe de NAR-07 e de RET-00.

## Bloqueios e retomada

- **Sinal de bloqueio** — Evidência humana ausente impede alegar credibilidade percebida.
- **Retomada** — Registrar a lacuna e concluir apenas o que os dados sustentam. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Confira referências e coerência com as decisões. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
