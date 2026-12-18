# ENT-03 — Validar uso humano e acessibilidade de ponta a ponta

Execute apenas ENT-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P17 · Qualidade, distribuição e manutenção
- **Dependências diretas** — MUN-05, USO-05
- **Branch** — `test/ent-03-assess-usability-and-narrative-fidelity`
- **Título do PR** — `test(product): assess usability and narrative fidelity`

## Objetivo

Validar uso humano e acessibilidade de ponta a ponta. Fechar o produto completo com evidência reproduzível, limites conhecidos e recuperação de campanhas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/{testing-strategy,code-quality,evaluation}.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md, SECURITY.md. Leia docs/planning/research-findings.md e as seções R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare experiências de acompanhar uma família, localizar causas, trocar foco e exportar. Separe avaliação de naturalidade, fidelidade factual, entendimento dos limites e uso por teclado. Não substituir a avaliação pendente do produto antigo.

Separe facilidade de navegação, compreensão de causa, origem da informação e naturalidade. Garanta teclado, foco visível e alternativa textual aos gráficos.

Não envie o candidato a terceiros nem o publique como efeito da verificação.

## Entregáveis

Protocolo cego, resultados agregados autorizados e relatório de acessibilidade. Área prevista — docs/, apps/, packages/ e scripts/ conforme a tarefa. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Navegação sem mouse.
- Pessoa sem conhecimento técnico.
- Narrativa com suspeita de invenção.

## Critérios de aceite

- [ ] Atribuição de falas e avaliação humana têm denominadores explícitos.
- [ ] Todos os percursos essenciais funcionam por teclado e falhas impedem alegações não comprovadas.

## Bloqueios e retomada

- **Sinal de bloqueio** — Sem avaliadores ou evidência de acessibilidade.
- **Retomada** — Marcar pendente e não declarar validação humana. Repita o caso afetado e anexe a evidência.

## Cuidados

Preparar um lançamento não autoriza publicar, alterar repositórios remotos, contratar serviços ou distribuir modelos e históricos privados.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
