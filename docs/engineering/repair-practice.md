# OFC-01 · Prática de reparo

## Plano de testes antes do código

1. **T1** · Formar a [vila de CAL-01](<village-parameters.md>) com uma semente fixa e usar um morador equipado. Pedir um reparo antes do contato, depois de conhecer a sequência e após uma tentativa errada. Exigir uma prática correta antes da primeira entrega. Recusar uma lembrança de outro titular, indireta ou sem fonte reconhecida no corte. Conferir que aprender não gasta insumos. Confirmar o atendimento quando todos os requisitos estiverem presentes.
2. **T2** · Comparar zero, 20 e 40 segundos de treino da técnica de [MEN-07](<village-skills.md>). Exigir destreza estimada de 2.000, 2.600 e 3.140 pontos com retorno de 8.000, inclusive o primeiro erro. Cada tentativa deve baixar um insumo e fechar 20 segundos na oficina. Verificar a queda de 48 para 46 unidades e, após o reparo de 300 segundos, 45. Recusar sobreposição, repetição, falta de tempo, material ou ferramenta. Preservar a revisão anterior nas recusas.
3. **T3** · Partir da mesma prática correta. Comparar treino contínuo, pausa de um dia e pausa de 30 dias. Conferir a perda de 24 e 720 pontos, a recuperação com treino novo e a manutenção da teoria e da habilitação. Intercalar leituras em segundos não múltiplos de uma hora. Exigir o mesmo próximo resultado, a mesma memória e as mesmas baixas da continuação direta.

No host, usar quadros gravados para conferir identidade, autoridade, cronologia, custódia de insumos, sigilo, erros de transporte e registro do programa 22. No dispositivo, exigir as três larguras 64, 128 e 256, incluindo recusas entre linhas válidas e a comparação com o [primeiro vetor de Skills](<../../eval/native/skill.txt>).

No controle de compatibilidade com a biografia de VIV-02, apresentar referências 65 e 68 ao novo ensino, continuar a partir da 65 e recusar a 69. Tentar apresentar uma entrega anterior sem qualquer treino bem-sucedido. Ao mudar os gestos, preservar o instante do último treino correto como vínculo histórico e retirar a autorização vigente.

Antes de aceitar uma consulta que declare o serviço disponível, confrontar o recibo com as condições da própria solicitação. Testar o segundo que falta na janela, a oficina ocupada, a falta de material, a ausência de acesso à ferramenta e uma entrega sem habilitação. Manter válida a resposta de indisponibilidade no mesmo horário.

## Hipóteses fixadas para o ensaio

A técnica de reparo tem dois gestos, 4 e 9, na ordem. O coordenador entrega a interpretação do morador sobre uma demonstração direta de trabalho. Uma [lembrança de FUT-05](<native-recall.md>) reconhecida no corte é requisito para aprender ou corrigir o procedimento. A observação pode estar errada. Conhecer uma sequência não comprova seu acerto.

Só a prática correta concede habilitação. No primeiro contato a estimativa inicia em 2.000 pontos de 10.000. Cada exercício ou atendimento usa a taxa de aprendizagem direta de [MEN-07](<../../kernels/src/skill/exercise.rs>), com truncamento em direção a zero. A destreza estimada perde um ponto por hora inteira sem exercício, até zero. A referência é o fim do último exercício. A consulta não move essa referência. A precisão potencial é a parte inteira de três vezes a destreza atual mais a aptidão de reparo de CAL-01, divididas juntas por quatro. A fórmula é uma hipótese de trabalho para comparar o mesmo morador em ensaios dirigidos.

A oficina trabalha em série. Um treino ocupa 20 segundos, um reparo ocupa 300 segundos e ambos gastam uma unidade de insumo. O coordenador confirma o acesso à ferramenta pessoal e o prazo de liberação de outras atividades. O ensaio mede a competência para prestar o serviço. A contratação, o preço, a reputação e o desgaste posterior pertencem a [OFC-02](<society-dag.md#ofc-02>) e [OFC-03](<society-dag.md#ofc-03>).

## Contrato para o jogo

O coordenador abre uma [Practice](<../../crates/engine/src/practice.rs>) por morador da formação de CAL-01 e por ramo da biografia. Conserva esse registro junto da memória, do livro e do único `Workshop` vigente naquele local. Os identificadores da lembrança e da tentativa são locais, positivos e crescentes. As janelas usam segundos inteiros de 32 bits, com o início incluído e o fim excluído. Uma oficina que já ultrapassou esse alcance exige outro formato. A operação falha antes de truncar o relógio.

- `study` consulta os oito primeiros episódios da memória no corte da biografia. O [programa de reparo](<../../kernels/src/society/practice.rs>) exige testemunho direto, no mesmo local, do assunto trabalho e compromisso 22, com outra pessoa ainda reconhecida como fonte. A lembrança pode manter o local depois de perder o nome. Nesse caso, o ensino é recusado. Uma sequência diferente retira a habilitação anterior. A data do treino correto persiste para comprovar serviços passados. Esquecer a fonte depois do ensino não apaga o que foi aprendido.
- `inspect` fornece ao coordenador o conhecimento, o primeiro impedimento, a destreza, a precisão potencial e o tempo exigido. O treino exige a teoria. O reparo exige também a habilitação. O horário deve respeitar o fechamento da oficina e a liberação do trabalhador. A posse inicial de ferramenta e o acesso durante a janela são requisitos distintos. O cliente do jogo precisa de autorização própria para ver dados privados.
- `execute` publica o novo estado da prática junto da próxima revisão da oficina. O [leitor](<../../crates/engine/src/practice/wire.rs>) confere identidade, causa, intervalo, contadores e baixa antes da publicação. Uma recusa mantém os dois registros. O recibo informa tentativa, tipo, fim, acerto e destreza antes e depois do retorno. A causa da habilitação é o último treino bem-sucedido. Um atendimento conserva essa causa. Os totais separam quantidade de treinos, de reparos e segundos ocupados.
- O ensaio especializado usa a mesma atualização de prática direta de MEN-07. A GPU acrescenta à estimativa a décima parte da diferença entre o retorno e a estimativa. O retorno é uma entrada do ensaio em pontos de 0 a 10.000. Ainda não há cliente que o calcule. O acerto depende da sequência dos gestos. Um retorno alto pode acompanhar um erro.

A continuação é privada e em memória. O coordenador garante a procedência das anotações e mantém a revisão da oficina compartilhada com a produção, sem reapresentar versões adulteradas. A cada execução aceita, o saldo baixa uma unidade, a revisão sobe uma e o fechamento recebe o fim da atividade. Porções e caixa são preservados. O registro não agenda outros moradores, não reserva tempo em calendários externos e não paga salário. O recorte abrange uma técnica, uma oficina, ferramentas emitidas na formação e uma única classe de material. A aptidão de reparo afeta a precisão potencial, sem substituir treino. A perda por inatividade começa depois da primeira tentativa, inclusive se ela falhar. Cada conclusão de treino ou atendimento passa a ser a referência de tempo e destreza para a próxima consulta.

## Valores esperados e limites da prova

O [consumidor](<../../crates/engine/examples/check_practice.rs>) forma 100 moradores com a semente `0x5a1700000000005b` e dois fundadores. Ele compara um aprendiz equipado com um fundador sem ferramenta emitida. O primeiro treino interpreta 4 e 7, o segundo usa a correção para 4 e 9. O controle de MEN-07 fixa os dois fins de treino, o retorno de 8.000 e a causa 4 da primeira habilitação. O ensaio reutiliza essa parte da regra em um programa Metal separado. Os demais mecanismos de difusão, expiração e pré-requisitos do catálogo geral de MEN-07 seguem fora deste recorte.

| Etapa | Janela em segundos | Destreza ao fim | Insumos | Revisão | Segundos ocupados |
| --- | --- | ---: | ---: | ---: | ---: |
| Primeiro contato | 85.601 | 2.000 | 48 | 0 | 0 |
| Treino com erro | 85.620 a 85.640 | 2.600 | 47 | 1 | 20 |
| Treino após correção | 85.650 a 85.670 | 3.140 | 46 | 2 | 40 |
| Atendimento | 85.670 a 85.970 | 3.626 | 45 | 3 | 340 |

As alternativas seguintes saem do fim do segundo treino, antes do atendimento. Cada uma gasta mais 20 segundos e um insumo. Nas cinco leituras antes da última alternativa, a comparação inclui o estado completo, o recibo e os saldos.

| Pausa | Destreza na retomada | Perda de precisão potencial | Destreza após retomar |
| --- | ---: | ---: | ---: |
| Nenhuma | 3.140 | 0 | 3.626 |
| 1 dia | 3.116 | 18 | 3.604 |
| 30 dias | 2.420 | 540 | 2.978 |

O [plano practice](<../../scripts/metal/plans/practice.py>) prevê 64 submissões e 73 linhas por largura. As chamadas 5, 9, 25, 54 e 59 usam o relógio. A submissão 64 reúne dez linhas. Cinco devem ser recusadas por ramo incorreto, data futura, nome perdido, referência 69 e entrega sem treino correto. As referências 65 e 68 vêm de quadros independentes compatíveis com a expansão de VIV-02. O teste de fronteira dispensa a geração de 68 episódios pelo cenário curto. São 192 submissões e 219 linhas por modo, nas larguras 64, 128 e 256. O limite de execução do consumidor é 450 segundos por modo. O [coletor](<../../scripts/metal/record.py>) exige a função `hc_history_v1` de `history` e `hc_society_v1` de `parameters`, `authored`, `biography`, `recall` e `practice`. O [teste do plano](<../../scripts/metal/test_practice.py>) troca e omite cada entrada com as identidades mantidas. A saída pública contém somente controles fixos do cenário.

A [prova física do programa 22](<../evaluation/poc/OFC-01.md>) no M1 confirmou a progressão, as recusas e a perda de destreza em quatro passagens. Cada passagem completou 192 despachos e 219 linhas no trabalhador Metal supervisionado. CUDA não implementa esse programa HCS1. Sem esse transporte, a biblioteca informa erro e encerra a operação.

## Conferências de desenvolvimento

Os testes iniciais apontaram a ausência da API, do programa e do plano. O teste do coletor reproduziu as 12 omissões ou trocas de entrada. Os controles adicionais reproduziram a aceitação de quadros incompatíveis com o horário, a ferramenta, o conhecimento e a oficina, além da perda indevida da data histórica e da referência além do limite. A correção restringe a publicação de quadros. A GPU continua decidindo o resultado do exercício.

A primeira verificação completa no Linux passou pelo Clippy e foi interrompida pelo supervisor por pressão de memória durante a compilação da suíte. A limpeza automática preservou o alvo interrompido para conferência. Após o inventário, foram removidos os 1.138 arquivos gerados, 4.180.064.084 bytes. A passagem interrompida não vale como resultado.

Na nova admissão com os mesmos limites e alvo vazio, passaram a formatação, o Clippy com avisos tratados como erros, os 1.752 testes do espaço de trabalho e a verificação do grafo. A suíte teve zero falhas e zero ignorados, incluindo os 21 testes do módulo de prática e a seleção de programa no driver. A memória disponível mínima amostrada foi 16.218 MiB. A limpeza removeu 1.327 arquivos gerados, 4.576.211.281 bytes. A atribuição a uma variável reservada do shell depois do encerramento do supervisor falhou. Os totais vêm do relatório gravado pela própria verificação. Em separado, passaram os 17 testes de integridade de Metal e os 26 testes do plano e do coletor.

No M1, duas compilações independentes produziram os mesmos bytes de LLVM, AIR e biblioteca Metal para a [fonte revisada](<../../kernels/src/society/practice.rs>). O [registro do programa 22](<../../kernels/metal/society_bridge.py>) exige 23 pontos terminais de interrupção e a identidade da fonte. A [compilação](<../../kernels/metal/build.py>) exige as identidades completas do LLVM e da biblioteca.

Na revisão da consulta, cinco quadros declararam disponibilidade apesar da janela curta, oficina ocupada, falta de insumo, ausência de acesso ou falta de habilitação. Os cinco testes falharam. A leitura e a execução passaram a conferir os recursos da mesma autorização antes de publicar o resultado. A GPU continua responsável por escolher qual impedimento registrar. Uma sexta prova confirmou a leitura normal da janela curta. Os 27 testes dirigidos passaram.
