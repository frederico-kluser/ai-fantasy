# ARQ-01 — Versionar fatos, evidências e registros privados

Execute apenas ARQ-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P01 · Tempo, identidade e arquivo da vila
- **Dependências diretas** — TEM-04
- **Branch** — `feat/arq-01-encode-causally-linked-village-facts`
- **Título do PR** — `feat(engine): encode causally linked village facts`

## Objetivo

Versionar fatos, evidências e registros privados. Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Leia docs/planning/research-findings.md e as seções R05, R07, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele fato ocorrido, autoria, participantes, causas, direitos de leitura e projeções privadas. Separe os diagnósticos técnicos. Garanta encadeamento temporal com vínculos entre gerações.

Separe ocorrência, percepção, recebimento, versão alegada e linhagem da notícia. Registre por campo a origem, o sujeito, a causa, os direitos de acesso e o instante de visibilidade. Preserve no arquivo privado a diferença entre histórico direto, reconstituído e hipótese de apresentação.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Formato canônico do arquivo e esquema de projeções com versão. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Fato sem testemunha.
- Mesma causa em dois desfechos.
- Referência circular malformada.
- Fazer dez cópias de uma notícia privada e consultar a venda antes da entrega da cláusula.

## Critérios de aceite

- [ ] Toda referência aponta para evento já consolidado.
- [ ] Um observador parcial recebe somente atributos autorizados.
- [ ] Nenhuma referência ao futuro e nenhum dado privado em cópia proibida. Uma raiz factual sustenta os dez ecos.

## Bloqueios e retomada

- **Sinal de bloqueio** — Vazamento pelo ID, texto ou metadados.
- **Retomada** — Reduzir a projeção e comparar casos espelhados. Repita o caso afetado e anexe a evidência.

## Cuidados

O núcleo só calcula com inteiros e dados validados. A leitura de arquivos pertence ao servidor.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
