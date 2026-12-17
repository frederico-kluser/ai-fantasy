# REL-02 — Consolidar a política de uso do Decision 2

Você é responsável por REL-02 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Síntese
- **Dependências diretas** — REL-01, MAT-03
- **Branch** — `docs/social-decision-policy`
- **Título do PR** — `docs(eval): record selective model use and rollback rules`

## Objetivo

Produza uma decisão auditável sobre quais consultas eliminar, quais manter e quais deixar para revisão. Feche a trilha de avaliação sem modificar a autonomia dos NPCs.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e parecer de REL-01, relatório de MAT-03, docs/architecture/ai-integration.md, docs/planning/decisions.md e docs/architecture/adr/README.md. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Para cada família, registre evidência mínima, política anterior, opção proposta, amostra de auditoria, custo, qualidade, exceções e condição de retorno. Recoloque em avaliação os casos que mudaram de distribuição ou de revisão do modelo. Compare explicitamente uma decisão por regra com uma resposta do Decision que discordou do gabarito. Separe recomendações de decisões aceitas pelo maintainer.

Fica fora desta tarefa habilitar chamadas por turno, editar o Prompt Builder, substituir o modelo solicitado ou encerrar pendências humanas sem evidência.

## Entregáveis

Entregue matriz de roteamento versionada, proposta de ADR quando estrutural, plano de reversão e pendências por prioridade. Proponha como medir a economia efetiva no próximo lote autorizado.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Reveja uma dispensa válida, uma consulta necessária e uma abstenção sem crédito.
- Troque a revisão resolvida ou a versão de uma pergunta e confira a invalidação da comparação.
- Retorne à política anterior usando o mesmo conjunto de evidências e confira o replay do motor.

## Critérios de aceite

- [ ] Cada rota informa condições, versão, evidências e alternativa em caso de erro. Existe um procedimento de reversão sem corrupção dos registros.
- [ ] O custo inclui a auditoria e as falhas. A economia estimada e a observada aparecem separadamente ou como indisponíveis.
- [ ] A entrega registra somente o que foi aceito. Nenhuma aprovação implícita, promoção, alteração de produto ou execução extra é disparada.

## Cuidados

Eliminar chamadas reduz dependência externa e pode ocultar mudanças no perfil dos casos. A auditoria periódica precisa de amostra independente e limite de gasto.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
