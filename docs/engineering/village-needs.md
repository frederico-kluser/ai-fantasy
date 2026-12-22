# Necessidades e interrupções da vila

> VID-02 · perfil doméstico 1 · 2026-12-22 · [ADR 0053](<../architecture/adr/0053-village-needs.md>)

## Regras do ensaio

O morador tem quatro déficits em pontos-base. Quanto maior o valor, maior a
necessidade. O teto de 10.000 e o limiar urgente de 7.500 vêm da
[escala corporal](<../architecture/simulation-model.md#51-corpo>). Os valores
abaixo são hipóteses sintéticas deste ensaio para testar as escolhas e
interrupções. A cena de conversa conserva seu passo de cinco segundos e seus
próprios parâmetros. Os contadores da vila não avançam em paralelo aos da
cena sobre o mesmo trecho de tempo.

| Déficit | Acréscimo por hora | Única forma de alívio neste perfil |
| --- | ---: | --- |
| Cansaço | 300 em vigília | Dormir reduz 900 por hora em vez de acumular 300 |
| Fome | 250 | Uma ou duas porções de alimento reduzem 1.200 cada |
| Sede | 360 | Beber uma unidade de água reduz 1.800 |
| Higiene por fazer | 125 | Lavar-se com uma unidade de água reduz 2.000 |

As taxas distintas tornam visíveis os restos da divisão por 3.600. Os
alívios inteiros distinguem o efeito de cada uso e permitem dividir a última
refeição. Água e alimento são bens distintos de [LAR-04](<village-ledgers.md>).
Os estoques estão na conta própria ou doméstica autorizada. O consumo no
início da atividade usa uma ordem de saída `LOSS` com operação inédita e
destino externo. O diário liga a operação ao fato, à quantidade e ao alívio.
Se o livro recusar a saída, o intervalo não começa. Os limites se aplicam ao
saldo exato, incluindo o resto. O teto e o piso descartam excesso.

A abertura lê as capacidades de [VID-01](<village-life-stages.md>). Dependência
integral requer assistência para comer, beber e lavar-se. Trabalho exige
capacidade positiva. A distribuição de minutos de cuidado cabe a VID-03.
Descanso, refeição doméstica, trabalho e lazer individual passam pela escolha
local de [LAR-06](<village-routines.md>) com o cansaço e a fome atuais. Água e
higiene exigem abrigo conhecido e visita autorizada. O salário na conclusão
exige turno completo. A espera explícita consome tempo em vigília.

O relógio usa segundos absolutos inteiros. Os contadores de
[TEM-05](<village-advance.md>) guardam nível e resto. O primeiro cruzamento de
baixo para cima interrompe no menor segundo inteiro que alcança o limiar.
Um contador já urgente só dispara de novo depois de baixar. Para dormir antes
de um compromisso, o despertador usa o início da próxima estadia do morador
menos a antecedência declarada. A cobrança programada de uma obrigação da
conta usa o livro no segundo marcado e não desperta por si só. Um empate
registra todas as urgências em ordem fixa, o despertador e o término, depois
de concluir o trabalho eventualmente devido e processar as cobranças. Nenhum
corte arbitrário cria um registro. Uma pausa preserva o instante e o estado.

## Lista de testes anterior à implementação

1. Dividir o último alimento, recusar uma porção acima da disponível, consumir
   uma vez e recusar nova operação com a mesma chave. Conferir a saída no
   livro, o alívio, a saturação no piso e a ausência de recuperação em estoque reservado.
2. Beber e lavar-se com o mesmo estoque de água, sem retirar alimento.
3. Comparar sono contínuo com cortes pequenos e uma cobrança durante o sono.
   Verificar a hora do recibo, o cansaço recuperado e os restos.
4. Acordar antes da próxima estadia, conservando o compromisso e somente o
   intervalo realmente dormido. Conferir a pausa e a espera sem recuperação.
5. A partir de 7.499 de fome, comparar um avanço longo com cortes nos
   segundos 7, 14 e 15. Conferir o primeiro cruzamento no segundo 15, a
   interrupção do turno, a ausência de salário, a agenda e o hash. Incluir
   empate de urgências, recuperação e novo cruzamento.
6. Verificar a capacidade funcional, o acesso, a rejeição de recursos
   confundidos, horários inválidos e a indisponibilidade de outro intervalo
   enquanto o primeiro estiver ativo. Conferir a preferência pela espera
   diante do cansaço, a identidade da cobrança e o bloqueio de uma chave
   já prometida. Testar a cobrança simultânea à urgência na meia-noite e
   o encontro entre pagamento de turno completo e cobrança.
7. Reproduzir um caso externo com as APIs públicas e comparar os resultados
   contínuo e fracionado, incluindo estoques e hashes.

## Operações e continuidade

`createVillageNeeds(context, request)` abre a continuação de um morador no
instante de `context.life`. O contexto contém a fundação, a agenda, o estado
de vida e o livro já analisados. A conta de estoque e a conta da moeda
pertencem ao mesmo titular. O motor recusa uma posição de vida incompatível
com a identidade ou um livro que já avançou além do relógio do morador.
As entradas externas de abertura e atividade passam por esquemas estritos.

| Campo da abertura | Contrato |
| --- | --- |
| `formatVersion` | 1 |
| `resident`, `account`, `currency` | Identidade, conta autorizada e moeda de LAR-06 |
| `food`, `water` | Dois identificadores distintos de recurso físico do livro |
| `levels` | Quatro inteiros de 0 a 10.000 em `fatigue`, `hunger`, `thirst`, `hygiene` |
| `charges` | Chamadas futuras com instante absoluto `at`, operação `operationId`, dívida `obligation` e valor positivo `amount` |

`startVillageActivity(state, request)` considera uma proposta por vez em
competição com a espera. O início é o instante atual. `until` é o fim
planejado e precisa ser posterior. O pedido de `WAIT` tem apenas esses
campos de atividade e término. As demais atividades identificam uma estadia
por `eventId` e `place`. A admissão aplica os limites de acesso, capacidade
e ocupação. As propostas de LAR-06 aceitam `preference` entre 0 e 10.000,
com padrão 10.000 para a proposta já selecionada do ensaio. O intervalo de
renovação do lazer é zero neste perfil. A preferência baixa pode levar a
`WAIT_PREFERRED`, deixando a escolha de outro intervalo para o chamador.

| `activity` | Informação adicional |
| --- | --- |
| `REST` | `lead` em segundos antes da próxima estadia. Dormir pode atravessar a meia-noite se houver vaga por todo o período. |
| `WORK` | `payment` com `operationId`, `counterparty` e `amount`. O turno termina até a meia-noite. |
| `LEISURE` | Lazer individual gratuito dentro do dia |
| `MEAL` | Refeição doméstica dentro do dia, com `operationId` e `portions` de 1 ou 2 |
| `DRINK`, `WASH` | `operationId` para a saída de uma unidade de água |

`nextNeedsWake(state)` devolve o menor instante que exige processamento, com
as marcas `urgent`, `charge`, `alarm` e `completed`. Os identificadores de
urgência seguem a ordem dos campos de `levels` na tabela. Em um intervalo
sem atividade o resultado é `null`.

`advanceVillageNeeds(state, target, { paused })` aceita um alvo inteiro no
horizonte das transações. O terceiro argumento é opcional. O avanço resolve
as cobranças até o corte ou a primeira parada. O estado resultante guarda os
níveis, `remainders`, a atividade corrente em `active`, os trechos concluídos
ou interrompidos em `history`, a vida, a agenda e o livro. A continuação
seguinte usa esse estado íntegro. A abertura cria um perfil novo com restos
zerados e não serve para restaurar o meio de uma atividade.

Exemplo do limiar de fome com nível inicial 7.499 e resto zero. Em 14 segundos,
14 × 250 dá 3.500, ainda abaixo dos 3.600 necessários para subir um ponto.
No segundo 15, o saldo sobe a 7.500 com resto 150. O turno para ali mesmo
quando o alvo pedido fica uma hora adiante. A retomada exige nova escolha.

## Limites e integração

A API confirma uma sequência de atividades de uma pessoa. A estadia ativa
é provisória até o instante de parada, quando a agenda recebe a duração
efetiva. Um coordenador de domicílio deve respeitar essa reserva e ordenar
outras operações antes de compartilhar o livro. O perfil aceita cobranças
já contratadas e salários ao fim do turno. O salário diferido e a abertura
de obrigações usam LAR-06 e LAR-04. O [perfil de VID-03](<village-health.md>)
autoriza o consumo assistido após comprovar o atendimento e pode acrescentar
a marca opcional `restriction` de interrupção por saúde ou cuidado. Os
intervalos de VID-02 sem essa marca conservam seu formato e seu hash.
Nenhum valor representa uma medida clínica.

A [recuperação emocional](<village-emotions.md>) usa o mesmo relógio.
O trecho interrompido termina na hora efetiva de parada. A leitura das
emoções não reinicia déficits nem altera os restos.

O [caso reproduzível](<../../eval/village/needs/README.md>) e o
[relatório](<../evaluation/2026-12-22-vid-02-village-needs.md>) registram
os controles, os custos e os hashes.
