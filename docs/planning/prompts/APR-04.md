# APR-04 — Congelar e carregar uma política de transição

Execute apenas APR-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P11 · Aprendizado entre escalas
- **Dependências diretas** — APR-03
- **Branch** — `feat/apr-04-load-deterministic-transition-profiles`
- **Título do PR** — `feat(scales): load deterministic transition profiles`

## Objetivo

Congelar e carregar uma política de transição. Aprender com vilas observadas diretamente e definir quando uma aproximação pode entrar numa campanha.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/historical-validation.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md. Leia docs/planning/research-findings.md e as seções R13 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina formato e assinatura de versão, domínio de validade, algoritmo de amostragem, limites numéricos e retorno seguro. Para rede candidata, avaliar representação inteira e paridade antes de permitir uso. Mantenha pesos externos fora do Git.

Confronte os vetores de saída antes e depois da representação inteira. Registre largura do acumulador, arredondamento, versão de inferência e política de recusa por falta de suporte.

Esta frente não autoriza um novo provedor, nova dependência estrutural ou treino dentro de campanha.

## Entregáveis

Leitor validado, vetores de paridade e suporte à referência matemática sem rede. Área prevista — scripts/eval/, eval/scales/ e docs/evaluation/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Perfil adulterado.
- Tempo futuro além do suporte.
- Ambientes com ordens diferentes de leitura.

## Critérios de aceite

- [ ] Cada perfil válido devolve os mesmos sorteios e saídas em plataformas suportadas.
- [ ] Perfil ausente não troca silenciosamente a versão de uma campanha existente.

## Bloqueios e retomada

- **Sinal de bloqueio** — Arredondamento divergente ou direito de uso incerto.
- **Retomada** — Impedir a promoção e testar o perfil analítico. Repita o caso afetado e anexe a evidência.

## Cuidados

Treino fica fora da sessão. Um algoritmo aprendido é opcional. A campanha usa apenas regras ou artefatos locais determinísticos, congelados e autorizados pelo contrato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
