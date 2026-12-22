# VIL-02 — Contatos e prazos em um instante confirmado

## Lista e plano antes da coleta

1. Em um dia tranquilo, isolar a pessoa 99 da fundação de 100 e preservar a espera.
   A presença inicial termina em 1, com intervalo fechado no início e aberto no fim.
2. Colocar 60 pessoas na praça, conferir 1.770 pares e repetir a busca com as 100.
   Incluir um familiar distante conhecido, um relato identificado, atenção ocupada e
   o mesmo contato com várias origens. Comparar cada motivo de descarte, empate, peso,
   sorteio, escolha e assinatura com a varredura integral.
3. Reencontrar um familiar depois de 20 anos. Vencer um compromisso remoto,
   reagendá-lo e cancelar outro. Verificar o próximo prazo e a revisão exata. Para um único contato com dois
   compromissos simultâneos, manter a precedência de fase de TEM-03.
4. Reabrir os documentos, permutar entradas, esconder um relato e mudar só o
   segundo de entrega. Rejeitar vínculos impossíveis e consultas inválidas.

O [plano](../../eval/village/contacts/plan.json) fixa a chave, a população,
os presentes e as repetições. Cada corte usa a mesma abertura de VIL-01 nos dois
métodos. Primeiro verificar a paridade integral. Depois descartar um aquecimento
e alternar a ordem em dez pares. Separar construção e consultas. Medir média,
p95 empírico por posto superior, linhas visitadas, contatos relevantes por consulta,
tempo por contato e bytes de uma representação das listas. Em uma execução
separada, medir a variação da memória de heap com GC explícito e o pico do processo.
Não extrapolar uma consulta isolada para um ano de campanha.

## Contrato público

O coordenador entrega a fundação, as visitas confirmadas, a agenda de TEM-03 e
o leitor de episódios de PSI-01. São objetos tipados das respectivas fronteiras.
O argumento externo de `indexVillageContacts` e `scanVillageContacts` é um
documento estrito na versão 1, com tempo `at` em segundos, `kin` e `tasks`.

- `kin` descreve o destinatário, o parente direto conhecido e o instante `since`.
  O sentido inverso exige uma divulgação própria. A árvore só valida a ligação.
- `tasks` aponta um compromisso por evento, revisão, titular, contato e início
  do conhecimento. Os dois precisam existir e ter identidades distintas. Uma
  revisão cancelada correspondente desaparece. Uma revisão obsoleta ou um
  evento desconhecido recusam a abertura. Um compromisso entre várias pessoas
  exige eventos pessoais distintos na agenda.
- Uma fonte identificada conta a partir do recebimento da notícia. A consulta
  exclui notícias de terceiros e fontes anônimas. O total de relatos fica
  registrado, mas pesa no máximo uma vez.
- `choose({ resident, key, cause })` exige identidade cadastrada, a chave dos
  sorteios e uma causa de 24 bits. Devolve a decisão e a contagem diagnóstica
  `inspected` em campos separados. Erros esperados voltam como valores.

### Alternativas

A espera vem primeiro e pesa 1. Os contatos seguem por identidade numérica.
Cada um tem peso inicial 1 e recebe mais 1 por presença, 2 por parentesco conhecido,
1 por fonte identificada e 4 por compromisso vencido. Cada motivo entra uma vez.
Os identificadores dos compromissos seguem a ordem de TEM-03, inclusive onda e fase.
A primeira data futura conhecida aparece em `next`. O coordenador reconstrói as
listas na mudança de tempo, revisão ou divulgação.

A atenção ocupada de quem decide zera os contatos com `OCCUPIED`.
Na falta de presença e de vencimento, o contato permanece com `AWAY` e peso zero.
Um lembrete pode se referir a alguém distante. A regra não concede um canal
de comunicação nem presume que o outro esteja disponível.

O sorteio usa `DIRECT_CHOICE`, propósito 74, pessoa, segundo, causa e posição 0.
O recibo e os motivos acompanham a intenção de esperar, abordar ou lembrar.
A decisão não confirma uma ação. As opções, os recibos e os custos pertencem
ao coordenador, que mantém o painel separado da perspectiva individual.

## Custo, reprodução e recuperação

Para uma pessoa, a busca simples lê a presença duas vezes, os vínculos conhecidos,
os relatos identificados e os compromissos ativos uma vez. O índice lê a lista
do lugar, incluindo a própria pessoa se presente, os vínculos e os relatos pessoais,
os compromissos vencidos e, se existir, uma data futura. A contagem mede registros
lógicos. O tempo inclui consultas aos mapas, ordenação, validação e sorteio.
Um contato relevante é uma opção distinta de outra pessoa com peso positivo,
por direção e por decisão. Sem opções desse tipo, o custo por contato fica indefinido.

A abertura consulta o arquivo por pessoa e valida as visitas. Os locais guardam
identidades. Para um local com `n` pessoas o custo de enumerar todas as opções
de todos pode chegar a `n × (n − 1)`, mesmo sem uma matriz persistente.
A [medição](<../evaluation/2026-12-22-vil-02-village-contacts.md>) distingue
abertura, consulta e memória. Se uma alternativa, um peso, uma ordem ou uma
assinatura divergir, usar a varredura no mesmo corte e aplicar a recuperação
do [ADR 0074](<../architecture/adr/0074-village-contacts.md>).
