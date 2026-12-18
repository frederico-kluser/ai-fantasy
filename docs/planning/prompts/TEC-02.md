# TEC-02 — Medir efeitos indiretos da inovação

Execute apenas TEC-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P07 · Cultura, instituições e mudança tecnológica
- **Dependências diretas** — TEC-01, POD-03, ECO-07
- **Branch** — `test/tec-02-trace-invention-effects-through-households`
- **Título do PR** — `test(society): trace invention effects through households`

## Objetivo

Medir efeitos indiretos da inovação. Observar novas formas de poder e cooperação a partir dos direitos e das ações dos habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R08, R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare o uso de um moinho familiar e compartilhado, alterando um único fator em cada par. Siga emprego, tempo livre, preços e poder de negociação até o primeiro efeito indireto.

Mantenha a regra de partilha dentro do par. Reduzir de 20 para 10 horas o trabalho de um lote pode deslocar renda para o proprietário sem aumentar o lazer dos empregados.

Não force adoção de costumes, queda de governo ou aumento de bem-estar para tornar o exemplo interessante.

## Entregáveis

Matriz de cenários e auditoria de trabalho deslocado ou liberado. Área prevista — packages/engine/src/ e eval/village/society/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Sem interessados na técnica.
- Proprietário retém o ganho.
- Trabalhadores mudam de profissão.

## Critérios de aceite

- [ ] Os relatórios distinguem disponibilidade, uso e impacto observado.
- [ ] Queda de preço ou concentração de renda são hipóteses, nunca roteiros obrigatórios.

## Bloqueios e retomada

- **Sinal de bloqueio** — Duas condições iniciais variam juntas.
- **Retomada** — Separar os ensaios e identificar o primeiro desvio. Repita o caso afetado e anexe a evidência.

## Cuidados

O nome dado a uma instituição pelo narrador nunca é condição para o motor aplicar uma regra.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
