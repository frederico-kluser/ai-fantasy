# MAT-02 — Calibrar quando uma regra basta

Você é responsável por MAT-02 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Decisão
- **Dependências diretas** — MAT-01, DEC-03
- **Branch** — `feat/social-decision-routing`
- **Título do PR** — `feat(eval): calibrate selective social classification`

## Objetivo

Aprenda em quais tipos de interpretação uma regra transparente tem qualidade suficiente para dispensar o Decision 2. Separe esse problema da probabilidade de ocorrência de um ato.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e seções 6 e 7 do ROADMAP, dados de DEC-03, gabaritos de DEC-02, métricas de OBS-02 e packages/ai/src/answers.ts. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Compare uma regra exata, uma tabela por faixas de evidência e o Decision 2 nos mesmos casos. Em desenvolvimento, use desacordos e probabilidades disponíveis para propor variáveis. Ajuste as frequências contra rótulos independentes, calibre os limiares apenas na calibração e mantenha o teste final fechado. Derive uma política por família com saída exata, matemática, consulta ou abstenção. Analise o custo dos dois tipos de erro. Na primeira proposta, suavize frequências com (acertos + 1) / (observações + 2). O exemplo 18/20 dá 19/22, ou 8636 pontos-base com truncamento, e continua insuficiente para aprovar sozinho.

Fica fora desta tarefa treinar pesos de LLM, usar decisões futuras na entrada, promover automaticamente ou executar o classificador dentro de step.

## Entregáveis

Produza tabela de coeficientes e limites inteiros versionada, relatório de erros por família, curva cobertura versus risco e ficha de decisão com opção de reversão.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare 18 acertos em 20 com uma classe rara que só tem dois exemplos.
- Examine um rótulo do modelo de alta confiança que discorda dos avaliadores.
- Remova probabilities, introduza evidência fora das faixas conhecidas e varie um detalhe oculto.

## Critérios de aceite

- [ ] Cada estimativa identifica o grupo de origem, tamanho efetivo, versão e regra de arredondamento. Nenhum rótulo do Decision é tomado como verdade independente.
- [ ] A política reproduz o exemplo da seção 7. Casos insuficientes e classes sensíveis permanecem encaminhados ou em abstenção.
- [ ] A reserva está intacta. A projeção de economia informa cobertura, chamadas, tokens, recusas, risco e custos de auditoria sem alegar economia realizada.

## Cuidados

Alta concordância com o modelo pode reproduzir seus erros. Uma família com dados escassos fica sem promoção.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
