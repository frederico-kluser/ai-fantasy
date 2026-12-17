# MED-01 — Mediar um conflito sem conhecer intenções privadas

Você é responsável por MED-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — DIA-01, GRP-02, VIN-01
- **Branch** — `feat/spontaneous-social-mediation`
- **Título do PR** — `feat(engine): weigh witness mediation and de-escalation`
- **Alternativas do caderno** — Q05-D

## Objetivo

Permita que uma terceira pessoa intervenha, ofereça apoio, mantenha distância ou espere quando percebe tensão. O efeito da intervenção depende da leitura de cada participante.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e decision/candidates.ts, decision/utility.ts, acts/resolve.ts, turns/urge.ts e signals/interpret.ts em packages/engine/src/, seção 7 e S03. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Calcule a oportunidade e o valor de mediar com os sinais percebidos, vínculos dirigidos, risco pessoal e custo de interromper. Compare a proposta numérica da seção 7 com os atos já disponíveis. Use a melhor forma existente de expressar a intervenção. Aplique custo ou intervalo após tentativas ineficazes e avalie reação, retratação, recusa e saída sem presumir sucesso. Use a nota de oportunidade definida em MAT-01 e compare o efeito com e sem esse termo. Conte os seis atos seguintes, anotando separadamente encerramento antes da janela e a reação de cada participante.

Fica fora desta tarefa adicionar um árbitro onisciente, enviar a conversa ao modelo em cada turno ou garantir que toda mediação reduza a tensão.

## Entregáveis

Entregue tabela de correspondência entre estratégias e atos existentes, pontuação explicável, janela pós-intervenção e indicador de domínio indevido de terceiros.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare a testemunha que ouviu o conflito com a que só viu o final ou nada percebeu.
- Troque apenas o vínculo da mediadora com um dos lados. Compare neutralidade e defesa parcial.
- Aplique uma mediação recusada e verifique se novas tentativas ficam limitadas. Inclua caso em que se afastar é plausível.

## Critérios de aceite

- [ ] Sem pista válida não existe mediação motivada por conhecimento oculto. Cada parcela da nota é rastreável.
- [ ] A testemunha pode perder a disputa. Os dois envolvidos mantêm autonomia e podem interpretar o gesto de maneiras opostas.
- [ ] O relatório compara evolução da tensão, recaída, recusa, espaço dos envolvidos e saída em uma janela declarada. Não se mede sucesso apenas pelo silêncio.

## Cuidados

Intervenção demais rouba protagonismo de quem está em conflito. Acompanhe tentativas por terceiro e oportunidades que restaram à dupla.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
