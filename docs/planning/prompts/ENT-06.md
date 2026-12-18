# ENT-06 — Emitir o parecer de entrega do produto completo

Execute apenas ENT-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P17 · Qualidade, distribuição e manutenção
- **Dependências diretas** — ENT-05
- **Branch** — `docs/ent-06-document-end-to-end-release-readiness`
- **Título do PR** — `docs(product): document end-to-end release readiness`

## Objetivo

Emitir o parecer de entrega do produto completo. Fechar o produto completo com evidência reproduzível, limites conhecidos e recuperação de campanhas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/{testing-strategy,code-quality,evaluation}.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md, SECURITY.md. Leia docs/planning/research-findings.md e as seções R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Revise as 20 decisões e todos os marcos. Vincule PR, revisão, testes, replays, limitações, custo, rubricas e reversão. Separe capacidade entregue, hipótese reprovada e domínio sem evidência. Planeje o próximo ciclo de revisão.

Vincule cada alegação à combinação de escala, horizonte, perfil, população e reserva aprovada. Mostre os resultados negativos, as condições de recusa e a rota de recuperação.

Não envie o candidato a terceiros nem o publique como efeito da verificação.

## Entregáveis

Parecer final em docs/evaluation/, matriz de compatibilidade, guia de operação e proposta de lançamento. Área prevista — docs/, apps/, packages/ e scripts/ conforme a tarefa. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Revise os casos no documento e aponte a seção que resolve cada um.

- Simular bloqueio de entrega por falta de evidência.
- Seguir um caso desde o calendário até o livro.
- Recuperar versão após regressão.

## Critérios de aceite

- [ ] Toda alegação de entrega tem evidência navegável e responsável pela manutenção.
- [ ] Nenhum bloqueio crítico aberto para declarar o produto completo e publicação continua separada.

## Bloqueios e retomada

- **Sinal de bloqueio** — Critério sem prova, dado histórico inconclusivo generalizado ou regressão crítica.
- **Retomada** — Emitir parecer parcial e reabrir os IDs responsáveis. Repita o caso afetado e anexe a evidência.

## Cuidados

Preparar um lançamento não autoriza publicar, alterar repositórios remotos, contratar serviços ou distribuir modelos e históricos privados.

## Encerramento

Confira referências e coerência com as decisões. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
