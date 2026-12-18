# TEM-02 — Separar sorteios por propósito e entidade

Execute apenas TEM-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P01 · Tempo, identidade e arquivo da vila
- **Dependências diretas** — TEM-01
- **Branch** — `feat/tem-02-isolate-random-draws-across-village-events`
- **Título do PR** — `feat(engine): isolate random draws across village events`

## Objetivo

Separar sorteios por propósito e entidade. Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Leia docs/planning/research-findings.md e as seções R04, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina subfluxos reprodutíveis por campanha, domínio e evento estável. Registre propósito, intervalo e resultado. Isole choques externos de decisões individuais em experimentos pareados.

Distinga choque compartilhado, escolha direta, escolha condicionada e tentativa privada de busca. Enderece cada ocasião por versão, domínio, finalidade, causa estável, entidade, instante e posição. Registre suporte e massa, limite de rejeição e próximo endereço. Compare um gerador por contador com a referência por vetores conhecidos. Recuse estouro antes de truncar.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Extensão versionada do sorteador e vetores de referência. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Mudar ordem de cadastro.
- Inserir observação passiva.
- Alterar só uma decisão mantendo a chuva.
- Incluir leitura, ramificação e proposta de retorno rejeitada. Comparar a chuva da mesma bacia e os sorteios ainda comuns.

## Critérios de aceite

- [ ] Nada observacional consome sorteios.
- [ ] Mesmo conjunto independente gera as mesmas sequências em ordem de iteração oposta.
- [ ] Zero colisão nos casos de limite, desvio nas ocasiões comuns ou resultado fora do suporte. Repetir uma tentativa descartada não avança o mundo.

## Bloqueios e retomada

- **Sinal de bloqueio** — Colisão de chaves ou sequência histórica alterada.
- **Retomada** — Versionar o domínio novo e separar sua inicialização. Repita o caso afetado e anexe a evidência.

## Cuidados

O núcleo só calcula com inteiros e dados validados. A leitura de arquivos pertence ao servidor.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
