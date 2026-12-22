# MEN-07 — Aprender uma técnica por contato

O [perfil 1](<../architecture/adr/0085-village-skills.md>) implementa a
[ficha de transmissão, uso e perda](<../studies/AI-Fantasy-Pesquisa.md#ficha-de-transmissão-uso-e-perda>).
Uma habilidade abre uma ação no [planejador](<village-plans.md>).
A origem do conhecimento, a execução física e a interpretação do
retorno são registros distintos.

## Hipóteses anteriores aos dados

- O catálogo v1 define até 128 técnicas com um a oito gestos em
  ordem, tempo por gesto, material consumido, ferramenta facultativa
  e até 16 dependências obrigatórias. Os identificadores são opacos.
  Recusar referências ausentes, ciclos e identificadores repetidos.
  O catálogo completo permanece com o coordenador.
- A primeira fonte pode ser um registro acessível. Exigir a cópia
  direta de [PSI-01](<village-episodes.md>) do próprio titular no
  instante da leitura. Os quatro campos visíveis são `FLAG` 707,
  `COUNT` técnica, `TERM` etapa a partir de um e `VALUE` gesto.
  O número da cópia é local. A leitura de um gesto não concede os
  demais. O coordenador registra o entendimento, inclusive um erro.
- Observar exige um encontro de [LAR-02](<village-visits.md>) com
  atenção de ambos durante a etapa inteira. Uma demonstração decorre
  de uma tentativa que realmente ocorreu. A cópia conserva o gesto
  feito, o entendido, o transmissor, o instante, o encontro e a
  qualidade percebida. O espectador pode se enganar ou ver só o fim.
  Não recebe uma avaliação do professor, o plano privado ou os
  requisitos que não observou.
- Ensinar é intencional. O mestre precisa conhecer a sequência correta,
  conservar os pré-requisitos e ter pelo menos 3.000 pontos de destreza.
  A lição ocupa a duração da sequência para os dois participantes.
  A correção pode substituir um gesto mal aprendido. Alterar o
  entendimento exige nova prática antes de voltar a usar a habilidade.
- Imitar repete os gestos acessíveis e ocupa uma tentativa. Praticar
  exige a sequência inteira e seus pré-requisitos. Usar exige o domínio
  pela prática e preserva a origem da aprendizagem. Cada tentativa
  admitida exige tempo, lugar, acesso à ferramenta e material livre
  do titular no [livro](<village-ledgers.md>). Mesmo o erro consome
  tempo e material. A amostra física não gera receita ou mercadoria.
- Comparar a execução com o gabarito da técnica, gesto a gesto. Apenas
  a prática correta concede domínio. No primeiro contato, a destreza
  começa em 2.000 pontos-base. Ao praticar ou usar, atualizar para
  `k + trunc(α × (q − k) ÷ 10.000)`, com retorno percebido `q` de
  zero a 10.000. A taxa α é 3.000 se todos os passos vieram de aula,
  1.000 nos demais casos. Um retorno enganoso pode aumentar a destreza
  estimada sem produzir acerto físico.
- Cada gesto vale por uma janela inteira em segundos, ancorada no
  contato ou no último exercício que o utilizou. Dada a retenção base
  `r`, a janela é `r + trunc(r × ritmo ÷ 10.000)`. Usar a sensibilidade
  estável de ritmo de [PSI-04](<village-traits.md>) para distinguir
  pessoas. A leitura do painel não renova o prazo. Esquecer um gesto
  impede a execução completa. Esquecer todos retorna a destreza à
  condição inicial na próxima exposição. A partida encerra a atuação
  local. O parentesco, a convivência e o equipamento não criam cópias.
- As durações, taxas e limiares são hipóteses do ensaio. O cenário
  não estima padrões humanos ou ganhos industriais.

## Lista de testes antes da implementação

1. Exigir origem verificável inclusive do mestre. Retirar o recibo,
   trocar seu titular ou duplicar a leitura. Verificar formato v1,
   ciclo, ausência e limite de pré-requisitos, ordem e reabertura.
2. Mostrar a uma criança apenas a última parte, depois o processo
   completo. Conferir que o primeiro contato não concedeu a primeira
   etapa. Verificar imitação, prática, uso e ensino separadamente.
   A cópia de um erro pode viajar com a demonstração seguinte.
3. Comparar os retornos de 8.000 de uma tentativa após demonstração
   e de outra após aula. Esperar 2.600 e 3.800. Distinguir um erro
   reforçado de um êxito. Exigir correção e nova prática.
4. Retirar mestre, encontro, ferramenta, tempo, material e domínio
   dos pré-requisitos. Negar o ensino sem habilitação. Não gastar
   duas vezes nem creditar uma operação recusada. Exigir que a
   sequência mal executada consuma o mesmo material da correta.
5. Comparar o filho e o irmão com os mesmos genitores, apenas um
   deles criado pelo grupo que ensina. Trocar a exposição, preservar
   o parentesco e conferir que a aprendizagem acompanha os exemplos.
6. Entregar o repertório ao planejador. Uma tarefa desconhecida,
   esquecida ou de outro titular não entra. Conferir o instante exato
   da perda, a memória de uso posterior e o desaparecimento local
   depois da saída do único praticante.
7. No ensaio sintético comparar varredura direta e índice dos pré-
   requisitos com rótulos trocados. Medir tempo até o primeiro êxito,
   erros na geração seguinte, custo por amostra, média e p95. Reabrir
   registro e livro, comparar hashes e localizar o primeiro desvio.

## Ajuste do relógio do controle

Na primeira rodada de 13 casos, a leitura de esquecimento atravessou o
fim do projeto usado pelo cenário de MEN-02. A janela de um dia inteiro
tornou impossível consultar de novo a mesma oferta. Para isolar a
retenção, usar 1.800 segundos de base nessa bateria e verificar a
véspera e o segundo exato do vencimento dentro da duração da oferta.
O perfil continua aceitando a janela original. Os demais 12 casos
passaram na primeira implementação.

## Controles na revisão do primeiro perfil

Depois dos 13 casos, conferir duas fronteiras da visão parcial.
A ficha da pessoa que só viu o fim não deve revelar o equipamento
exigido pelo catálogo. Variar também o retorno privado do mestre
sem trocar o gesto demonstrado. Conservar o mesmo registro do aluno.
O encontro pode mostrar o primeiro gesto antes do término da ação.
Como o diário publica a demonstração ao concluí-la, a próxima tentativa
não pode começar retrospectivamente no meio do processo. Guardar os
instantes distintos de observação e entrega. Conferir que uma prática
de outra técnica com os mesmos movimentos não herda o histórico.

## Conferência de fronteiras

Depois do primeiro ensaio dos irmãos, localizar nos recibos a primeira
diferença entre o equívoco sem ajuda e o equívoco seguido de correção.
Antes do evento 10, as percepções e os gastos devem coincidir. A aula
termina em 85.570 s. A aceitação da nova sequência pelo morador 0
deve usar a formação pessoal da mesma família. Repetir a consulta de
pré-requisitos com 16 requisitos distintos, depois rejeitar 17.

## API e revisão autenticada

`replayVillageSkills(context, request)` opera sobre uma abertura
autenticada pelo coordenador. `context` traz fundação e visitas,
livro na abertura, leitor de episódios e uma formação PSI-04 por
participante no instante de encerramento. O perfil consulta somente
a sensibilidade estável ao ritmo. A personalidade que a pessoa
desenvolveria até o encerramento não volta ao passado. O livro e
os encontros passam pelos validadores dos respectivos contratos.

O documento v1 identifica o corte final `at`, o `catalog` e até 4.096
`events`. Uma técnica tem `id`, sequência `steps`, duração `seconds`
por etapa de 1 a 3.600, recurso `material` e `amount` positivo,
`tool` distinto ou nulo, `retention` base de 1 a 31.536.000 segundos
e `prerequisites`. Números de pessoas, recursos, contas, eventos e
instantes de entrada são inteiros sem sinal de 32 bits. Técnicas,
eventos e gestos usam identificadores positivos. Cada evento informa
`id` único no diário, `actor` e `at`. O instante é o fim da atividade.
Exceto na saída, há também um identificador `technique`.

| Evento | Compromisso e efeito |
| --- | --- |
| `READ` | No instante de entrega, usar `alias`, `index`, `understood` e `quality`. Não reutilizar o mesmo recibo do titular. |
| `IMITATE` | Copiar um ou mais movimentos retidos. O exercício ocupa o tempo de uma tentativa completa e paga o insumo. A imitação não certifica nem muda a destreza. |
| `PRACTICE` | Tentar a sequência completa. O acerto fornece data e causa da prática para o planejamento. |
| `USE` | Executar uma técnica já dominada. No êxito registrar uma amostra demonstrativa e a data do uso. |
| `TEACH` | Transmitir as etapas indicadas ao aluno do encontro. A autorização vale para esta oportunidade. |
| `LEAVE` | Sair do recorte local. Uma ação posterior desse titular não altera o livro ou as habilidades. |

Cada imitação, prática ou uso informa `account`, `quality` e
`observers`, até 32 observadores distintos. O registro de observador
ou aluno traz `student`, `meeting`, `quality` e `parts` com pares
de `index` e `understood`. O índice começa em um. O recebimento não
pode preceder o fim da demonstração. Uma pessoa pode perceber só os
movimentos cujos intervalos o encontro cobriu, sem conflito com
outra atividade aqui registrada. A lição deliberada requer cobertura
de toda a duração. O começo pode coincidir com o fim da ocupação
anterior. Empates de encerramento seguem o identificador do evento.
As etapas são ordenadas por índice e a audiência por morador.

O coordenador registra a oportunidade depois de conferir a
disponibilidade de cada participante no restante da simulação. Um
encontro reservado em agenda ainda exige a demonstração ou a aula
explícita. Pensar em ensinar, fazer um pedido ou ser parente não
publica oportunidade. Uma imitação, prática ou uso exige permanência
contínua fora do repouso, saldo livre e a conta pessoal indicada.
O livro baixa o insumo por uma ordem de perda com o número do evento.
A ferramenta permanece com o titular. A saída local e o esquecimento
diminuem o repertório disponível, preservando as evidências.

O resultado reúne o novo `ledger`, os `receipts` do coordenador
e as leituras individuais `people`. O coordenador guarda a versão,
os documentos, os cortes e o resumo de integridade. Somente a ficha
do próprio titular pode entrar na deliberação. A ficha contém as
etapas retidas e o histórico autorizado, a interpretação, o autor,
o canal, os tempos, a fonte, a qualidade, as práticas, o último uso
e a permissão de ensinar. A ferramenta exigida só aparece na ficha
de uma técnica dominada. O histórico permite explicar esquecimento
sem conceder nova exposição por consulta. Ocultar o histórico e o
catálogo dos demais habitantes e dos modelos.

`composeLearnedVillagePlan(context, person, request)` aceita a vista
pessoal do mesmo corte e o pedido de MEN-06 sem `owner`, `learnedAt`
ou `cause` nas ofertas. O coordenador autentica os termos disponíveis.
Cada oferta de técnica usa o identificador do método, uma oportunidade
da agenda e a ferramenta correspondente. O motor cruza as ofertas com
a ficha individual e acrescenta titular, instante e causa da prática.
Métodos não adquiridos, esquecidos, bloqueados ou parciais ficam fora.
A possibilidade de planejar continua sujeita aos custos, prazo, risco
e orçamento de MEN-06. Antes de executar, o coordenador relê o domínio
e a autorização no mundo. Apenas um planejamento imaginado não renova
a memória.

## Falhas e restauração

O documento malformado ou com grafo inválido recebe `INVALID_SKILLS`.
Revisões incompatíveis de participantes e visitas recebem
`INVALID_CONTEXT`. Uma fonte direta ausente ou reutilizada recebe
`INVALID_SOURCE`. Falta de integridade ou de confirmação de um
lançamento obrigatório recebe `INVALID_LEDGER`. Esses erros descartam
o lote inteiro. Ausência, agenda ocupada, ferramenta em falta,
receita incompleta ou proibição de ensinar geram recibos de recusa,
sem custos ou transmissão. Uma tentativa admitida com gesto errado
continua registrada e paga.

O diário completo parte do livro anterior à primeira oportunidade.
Ao reabrir, validar a família, o arquivo, as impressões e o livro,
restabelecer os leitores e repetir a versão original da sequência
sobre essa abertura. Conferir o resumo antes de publicar o livro e
o repertório juntos. A [bateria registrada](<../../eval/village/skills/README.md>)
e a [medição](<../evaluation/2026-12-22-men-07-village-skills.md>)
mostram esse procedimento. Para a verificação do grafo, visitar cada
técnica e cada dependência uma vez. O exame de domínio usa as técnicas
alcançáveis com um índice local e memória do resultado durante a
consulta. Os registros pessoais só existem depois de uma exposição.
