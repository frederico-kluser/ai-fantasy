# Agenda privada de projetos e obrigações

MEN-02 reúne [metas materiais](<village-material-goals.md>),
[lazer](<village-leisure.md>), [reflexão](<village-reflections.md>) e
[necessidades](<village-needs.md>) do mesmo morador. A projeção é
privada. O coordenador mantém o diário de decisões da própria pessoa e
os cortes autenticados das quatro projeções. A agenda conserva os
motivos e os custos anteriores à escolha. Os demais consumidores tratam
da previsão, do sorteio da ação e da execução sobre o mundo.

## Perfil 1 registrado antes dos testes

As hipóteses sintéticas seguem os controles de
[R01](<../studies/AI-Fantasy-Pesquisa.md#r01--the-sims-e-a-disputa-por-uma-oportunidade>),
[R07](<../studies/AI-Fantasy-Pesquisa.md#r07--o-que-a-pessoa-sabe-e-o-que-a-leva-a-agir>)
e [R08](<../studies/AI-Fantasy-Pesquisa.md#r08--até-onde-planejar-e-como-uma-técnica-se-espalha>).
Cada revisão usa uma janela comum do lazer conhecida naquela ocasião.
As durações contam segundos e os valores monetários ficam na moeda da
rotina. O perfil distingue esses custos dos pontos de prioridade.

| Regra | Hipótese |
| --- | --- |
| Projetos | Cada estudo, vocação, compromisso ou cuidado de cônjuge nasce de uma decisão pessoal com identificador, causa, importância de 0 a 10.000, prazo e custo de adiamento por hora de 0 a 10.000. |
| Prioridade | Importância mais 1.500 para compromisso ou cuidado, mais 1.000 na última hora antes do prazo. Uma reflexão concluída sobre a proposição pessoal desde a abertura acrescenta 500 uma vez, mesmo com várias retomadas. |
| Agenda | Uma tarefa identificada por obrigação pode servir a vários projetos. Somar as prioridades desses projetos. Uma reserva ocupa um único intervalo semiaberto, independentemente do número de beneficiários. |
| Custo de adiar | Multiplicar os segundos sem serviço pela taxa horária e dividir por 3.600 com truncamento. Levar os restos até o próximo corte. Suspensão não apaga custo. A contagem cessa no primeiro encerramento. |
| Espera | Sempre visível, inclusive sem oportunidade. O custo de esperar até o fim da janela inclui os projetos abertos até o respectivo prazo. Cada opção desconta a parcela de adiamento que continua sem cobertura se executada. |
| Necessidades | Usar o limiar de urgência 7.500 de VID-02. Cada pedido urgente de reavaliação entra com 10.000 mais o déficit. Uma urgência impede comprometer a janela com outra ação. Solicitar revisão não alivia a carência. |
| Material e lazer | Preservar a prioridade de PSI-06 e a pontuação pessoal de PSI-07, que já considera o preço. Conservar recusas e opções de baixa pontuação. O rascunho de lazer não é adotado ao consultar a agenda. |
| Pesos | Para cada opção viável, subtrair a menor pontuação viável e somar um. Recusas têm peso zero. Publicar a soma exata dos pesos e a razão das exclusões. O perfil não realiza sorteios. |
| Revisão | Sem oferta aplicável, adiar até a próxima revisão ou o prazo, o que vier antes. Conferir presença, duração, reservas e reflexão em curso. Uma atividade externa não encerra por si só um objetivo. |
| Limites | Até 4.096 registros por lista do diário e por lista de projetos atendidos, com inteiros sem sinal de 32 bits para identificadores e relógios. O produto dos segundos pela taxa permanece inteiro seguro. |

## Lista de testes anterior à implementação

1. Comparar compra da casa com estudo no mesmo horário. Preservar a proposta
   material e a espera, a alternativa mais fraca e os pesos relativos ao
   pior candidato. Repetir com ordem de entrada invertida.
2. Comparar visita aceita e recusa documentada. Introduzir sede urgente
   sem retirar a opção de lazer. Conferir a mudança de prioridade e a
   ausência de alterações na agenda pública e no livro do morador.
3. Suspender uma vocação durante o cuidado do cônjuge. Manter a mesma
   decisão até a notícia pessoal do falecimento. Retomar a vocação com
   a origem anterior e o motivo de encerramento do cuidado. Uma notícia
   enviada apenas a outra pessoa deve ficar invisível.
4. Servir dois objetivos em uma única hora. Impedir a segunda reserva
   da obrigação, sobreposição por outra obrigação e consumo durante
   estadia, deslocamento, atividade ou reflexão. Aceitar os extremos
   contíguos. Conferir o custo de esperar e o custo após serviço.
5. Fazer uma meta cara ou sem horário ceder a outra. Retomar ao surgir
   uma ocasião possível. Expirar no segundo exato apesar de avanço em
   lote. Registrar desistência, conclusão, substituição e revisão.
6. Conservar o projeto durante outra atividade. Comparar a conclusão de
   um minuto de PSI-08 com uma reflexão ainda em curso e impedir que
   repetições multipliquem a prioridade.
7. Rejeitar documentos inválidos, identidades misturadas, datas
   incompatíveis, causas repetidas e reservas sem oportunidade.
   Conferir equivalência de cortes parciais, reabertura em JSON e
   neutralidade de fatos privados alheios.
8. Reproduzir a disputa e a urgência por comando, com hashes, custos,
   intervalos, contagens de alternativas e primeiro corte divergente.

## Contrato de revisão

`villageGoalsAt(context, request, at)` recebe um instante de VID-02 e
retorna `Result<VillageGoalAgenda, VillageGoalError>`. O coordenador
reconstrói os cortes da pessoa sem compartilhar o diário com terceiro.
O diário e o arquivo atravessam a validação estrita da entrada. A lista
`context.frames` contém valores confiáveis gerados pelos motores.

| Entrada pessoal | Regra de consistência |
| --- | --- |
| `context.archive` | Arquivo ARQ-01. Ler só as notícias da projeção do titular até cada corte. |
| `body` | Estado de VID-02 com instante da revisão, conta autorizada pelo titular ou pela família, agenda e caixa válidos em LAR-06. |
| `material` | Projeção de PSI-06 no último fechamento. Sua janela diária deve conter a janela desta revisão. |
| `leisure` | Projeção de PSI-07 na moeda, conta e data da pessoa. `from` e `until` definem a janela comum, mesmo sem ofertas. |
| `reflections` | Projeção de PSI-08 na mesma data, com assinatura íntegra. Só contam eventos concluídos até o corte. Uma reflexão ativa já ocupa tempo. |
| `request` | Versão 1 com `resident` e as quatro listas pessoais `projects`, `changes`, `offers` e `reservations`. Todas podem estar vazias. |

Cada decisão ou oferta até o corte exige uma revisão nesse instante.
A leitura ordena as revisões, recusa horários duplicados e exige um
quadro final exatamente em `at`. Uma reabertura usa o arquivo e o
diário preservados e reconstrói as quatro projeções nas datas originais.
Uma revisão futura válida pode ser omitida ao consultar um prefixo.
A estrutura dos dados externos deve ser válida mesmo quando incluir
decisões posteriores. O coordenador conserva as causas e só fornece
quadros de um titular autorizado a decidir naquela ocasião.

## Diário pessoal

- `projects` inicia um estudo (`STUDY`), uma vocação (`VOCATION`),
  um compromisso (`COMMITMENT`) ou o cuidado do cônjuge
  (`PARTNER_CARE`). Cada linha traz `id`, `at`, `cause`, `motive`,
  `importance`, `deadline` e `delayPerHour`. O prazo é posterior à
  abertura. O campo opcional `topic` identifica uma proposição do
  próprio morador. Só o cuidado inclui `partner`, que identifica outra
  pessoa já registrada. O pedido registra a intenção pessoal de cuidar.
  O registro familiar conserva a autoridade sobre o casamento.
- `changes` traz `id`, `at`, `cause` e `kind`. `SUSPEND` inclui
  `blockedBy`, nulo para pausa livre ou o identificador de outro
  projeto aberto. A suspensão recusa ciclos. `RESUME` encerra uma pausa.
  `REPLACE` indica em `successor` o novo projeto iniciado naquele
  instante. `ABANDON` registra desistência e `COMPLETE` exige uma
  reserva de serviço já transcorrida. Causas pessoais e identificadores
  de projetos são únicos nos respectivos conjuntos. Só cabe uma mudança
  por projeto e instante.
- `offers` informa `at`, o identificador de obrigação `id`, os projetos
  beneficiados em `goals`, a duração positiva `seconds` e o custo
  `money`. Cada par de obrigação e instante é único. Uma nova oferta
  pode corrigir o preço. Os beneficiários e a duração conservam a
  identidade da obrigação. Servir vários projetos requer que todos
  estejam disponíveis.
- `reservations` registra a opção efetivamente assumida no diário,
  com `source`, `id` e `at`. Só se admite um intervalo positivo e viável
  por revisão. A chave `(source, id)` é única. A origem `TASK` usa a
  obrigação local, `MATERIAL` usa o alias pessoal da proposta e
  `LEISURE` usa o evento proposto.

A projeção retorna `INVALID_GOALS` quando o diário contradiz a estrutura,
as causas ou os estados do projeto. `INVALID_CONTEXT` cobre arquivo,
agenda ou cortes inconsistentes. `INVALID_RESERVATION` cobre conflitos
de uso e tentativas de reservar uma alternativa inelegível. A recusa
não publica estado parcial.

## Ordem e perspectiva

Resolver em cada ocasião os encerramentos automáticos pelo instante
mais antigo. O vencimento acontece no próprio prazo, inclusive quando
o próximo quadro vier horas depois. Uma confirmação de serviço já
prestado no segundo exato do prazo prevalece sobre a expiração.
Para o cuidado, a notícia de falecimento precisa conter
`DEATH_NOTICE` com valor 1 sobre a pessoa cuidada. O efeito data do
mais tardio entre a entrega e a visibilidade da afirmação. Em empate
com o vencimento, usa-se o prazo. O morador não consulta o livro de
saídas, os óbitos globais, as expectativas alheias ou a data de um
episódio futuro marcada pelo programador de saúde.

O primeiro encerramento preserva a data e a causa, que pode ser a
decisão de quem encerra, o motivo de abertura no vencimento ou o
alias pessoal da notícia de perda. A suspensão vinculada termina nesse
instante. Depois entram aberturas e mudanças explícitas, cada grupo
em ordem de identificador. `history` registra a sequência com o
identificador relacionado em uma suspensão, retomada ou substituição.

`projects` distingue um projeto ativo, adiado por falta de oportunidade
ou suspenso. Os estados finais são conclusão, abandono, substituição e
expiração. Um serviço ainda em curso mantém ativo o projeto atendido.
O instante de revisão é o mais próximo entre o fim da janela, um
despertar pessoal conhecido, o fim de uma reflexão, a liberação de
agenda e o próximo prazo. Um quadro posterior pode trazer ofertas novas.

## Alternativas, tempo e dinheiro

`options` conserva a comparação imediatamente anterior à reserva deste
corte. A saída `reservations` já contém a reserva indicada no diário.
A ordem das alternativas é tarefa, material, lazer, necessidade e espera.
Dentro de cada origem usa-se o identificador numérico. As necessidades
seguem fadiga, fome, sede e higiene. A espera tem identificador zero.

A agenda consulta somente o próprio calendário de estadias, viagens,
atividades e reflexões. Um intervalo `[from, until)` pode encostar no
próximo. Tanto a admissão quanto uma reabertura conferem conflitos com
o uso real nos cortes representados. Um compromisso do diário ocupa
tempo privado. O coordenador conserva o diário que justifica a decisão
e trata da execução posterior. Sobrepor uma estadia executada ao mesmo
tempo reservado como se fossem dois usos independentes invalida esse
diário.

Uma reserva é estimada uma vez em segundos e em moeda. Para não gastar
duas vezes o orçamento do dia, usar o menor entre o saldo livre da conta
na revisão e o caixa inicial de PSI-06 menos o valor dos compromissos
desse dia, com limite inferior zero. O crédito de PSI-06 só contribui
para o material no instante de abertura. A estimativa individual não
coordena dois titulares do mesmo caixa. A execução exige uma nova
validação pelo livro da família e pela agenda de lugares.

A pontuação `score` de uma alternativa viável é a prioridade menos o
custo adicional de adiar todos os projetos restantes até o horizonte
comum. O custo é a diferença entre os totais truncados no horizonte
e agora, preservando os restos. Uma ação a serviço de dois projetos
reduz o tempo de adiamento de ambos. Somam-se os segundos reservados
uma única vez em `reservedSeconds`, incluindo o trecho comprometido
ainda por transcorrer. `postponed` soma apenas o custo já incorrido.

Uma recusa traz `reason`, pontuação nula e peso zero. Primeiro vale o
impedimento já identificado por PSI-06 ou PSI-07 ou pelo projeto. Em
seguida vêm repetição de compromisso, urgência, sobreposição, reflexão,
caixa e duração. Um convite recusado em PSI-07 conserva o identificador
e o motivo. Preço e prioridade ficam zerados quando ausentes na recusa.
A espera segue elegível mesmo durante uma urgência. O pedido `NEED`
pede avaliação do corpo e não executa o alívio.

O [ADR 0072](<../architecture/adr/0072-village-goals.md>) registra as
decisões. O [ensaio](<../../eval/village/goals/README.md>) e o
[relatório](<../evaluation/2026-12-22-men-02-village-goals.md>) detalham
o cenário e os controles.
