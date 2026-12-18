# REG-03 — Avançar períodos com totais condicionados

Execute apenas REG-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P12 · Estado, país e localidades fora de foco
- **Dependências diretas** — REG-02, APR-05
- **Branch** — `feat/reg-03-simulate-feasible-aggregate-intervals`
- **Título do PR** — `feat(region): simulate feasible aggregate intervals`

## Objetivo

Avançar períodos com totais condicionados. Projetar resultados nas cidades afastadas e conciliar trocas com a localidade acompanhada.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/engineering/historical-validation.md, packages/engine/src/session/. Leia docs/planning/research-findings.md e as seções R13, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Aplique a política congelada a nascimentos, mortes, uniões, produção, consumo e mudanças sociais. Construa restrições de viabilidade por período, grupo e saldo. Reserve margens para fatos já comprometidos.

Antes de expor um total, prove que as restrições de todos os períodos e cidades têm continuação comum. Use uma construção com estado residual, uma trajetória testemunha completa reexecutável ou detalhe direto no componente. Sem garantia, retenha a proposta sem efeito e a última revisão íntegra. Registre rejeições por classe.

Atribua somente as identidades já obrigatórias no intercâmbio entre localidades. Deixe o restante para a volta.

## Entregáveis

Executor agregado e certificado de totais por janela. Área prevista — packages/engine/src/ e eval/scales/region/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Mais divórcios que uniões disponíveis.
- Falta generalizada de alimento.
- Choque durante janela curta.
- Fechar F7 em posse de C e abrir a janela seguinte em D sem transferência. Ambos os balanços isolados fecham.

## Critérios de aceite

- [ ] Resultados incompatíveis são recusados antes de se tornarem fatos.
- [ ] Uma janela sem interação externa deixa os envolvidos individuais em aberto até o retorno.
- [ ] Nenhum total vinculante carece de prova conjunta. A demonstração de existência permanece separada da escolha probabilística do passado.

## Bloqueios e retomada

- **Sinal de bloqueio** — Não se encontra distribuição viável.
- **Retomada** — Subdividir a janela ou manter o último estado íntegro com diagnóstico. Repita o caso afetado e anexe a evidência.

## Cuidados

O que atravessa uma fronteira deixa lastro. Totais, fatos observados e identidades que já produziram efeitos limitam reconstruções futuras.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
