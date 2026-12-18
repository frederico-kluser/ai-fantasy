# OBSERV-02 — Explorar a vida de um morador e de seus bens

Execute apenas OBSERV-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — OBSERV-01, DIL-03, ECO-07
- **Branch** — `feat/observ-02-inspect-personal-histories-and-property-chains`
- **Título do PR** — `feat(web): inspect personal histories and property chains`

## Objetivo

Explorar a vida de um morador e de seus bens. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R02, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Ligue decisões, lembranças, expectativas, transferências e efeitos por uma linha do tempo navegável. Diferencie versão pessoal, fato consolidado e hipótese. Permita voltar ao último ponto de concordância de dois ramos.

Ao abrir um fato do arquivo, mostre quem podia sabê-lo naquele instante. Uma lembrança corrigida hoje não autoriza a frase de ontem.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Inspetor de trajetória, busca por identidade estável e leitura paginada. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Filtrar notícia falsa.
- Seguir herança até a origem.
- Abrir o inspetor enquanto corre um ano.

## Critérios de aceite

- [ ] Uma venda revela causa, autor e destinatário conforme o modo de leitura.
- [ ] Ativar diagnóstico deixa sorteios e estado idênticos.

## Bloqueios e retomada

- **Sinal de bloqueio** — Informação do arquivo contamina perspectiva privada.
- **Retomada** — Separar consultas e verificar reações na simulação. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
