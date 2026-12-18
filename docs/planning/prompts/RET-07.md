# RET-07 — Medir fidelidade com histórias ocultadas

Execute apenas RET-07 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P13 · Volta ao foco e reconstrução completa
- **Dependências diretas** — RET-06
- **Branch** — `test/ret-07-evaluate-hidden-interval-reconstruction`
- **Título do PR** — `test(return): evaluate hidden interval reconstruction`

## Objetivo

Medir fidelidade com histórias ocultadas. Distinguir uma história admissível de uma história provável e recuperar o cotidiano sem contrariar o que já foi observado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/architecture/adr/0033-village-and-world.md. Leia docs/planning/research-findings.md e as seções R13, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Separe a reprodução exata de uma campanha gravada da reconstrução com escolhas em aberto. Reserve as vidas diretas como referência cega. A demonstração finita pertence a RET-00.

Mantenha a avaliação cega de E3 e complete E4 com margens previstas. Oculte decisões livres e suas chaves. Compare a década seguinte por estrato de crise, duração e intercâmbio. Separe retorno sob orçamento de repetição para estimar diversidade.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Relatório cego por duração, grupo, custo e tipo de incompatibilidade. Área prevista — eval/reconstruction/oracle/ para RET-00 e packages/engine/src/ e eval/scales/return/ para a integração posterior. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Memórias antigas.
- Período de crise e migração.
- Dois passados diferentes igualmente válidos.
- Reprovar um passado admissível por não copiar a vida selada, omitir buscas expiradas ou passar a fita oculta ao candidato.

## Critérios de aceite

- [ ] Zero violação de fatos fixos ou de conservação e toda história aceita é reproduzível.
- [ ] Qualidade distribucional e cobertura são avaliadas sem exigir recuperar um único passado oculto.
- [ ] Há cobertura, diversidade, qualidade probabilística e custo por duração, inclusive fracassos. Só se promove o domínio que satisfaz E3 e a comparação integrada de E4.

## Bloqueios e retomada

- **Sinal de bloqueio** — Contaminação do intervalo oculto ou custo inviável.
- **Retomada** — Segregar a amostra e restringir o horizonte divulgado. Repita o caso afetado e anexe a evidência.

## Cuidados

O passado observado é imutável. Conserve o trecho anterior até o novo histórico inteiro passar pelas verificações e ser consolidado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
