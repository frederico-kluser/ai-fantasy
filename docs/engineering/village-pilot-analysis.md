# Análise prévia do piloto anual

O [plano registrado](<../../eval/village/performance/pilot-v1.json>) e a
[lista de casos](<village-pilot.md>) antecedem a abertura dos doze blocos.
O ensaio de instrumentação com 300 moradores, feira e chave (2242, 1) serviu
para conferir a publicação, o inspetor e o custo do próprio coletor. Esse
ensaio e o caso de teste (2241, 1) não entram em nenhuma distribuição.

## Captura

Executar `node scripts/eval/pilot-run.ts pilot` uma única vez na raiz, em
fila serial. O primeiro registro fixa as entradas e as identidades de todos
os pares. A referência sem relógio guarda a assinatura do diário inteiro e
os três cortes. O aquecimento usa um novo bloco por célula, uma passagem
de referência e o par completo descartado. Usar Chromium completo em modo
sem janela. Medir a inicialização uma vez e, em cada par, uma página nova
de 1280 × 800, offline, com o resumo dos contadores fechados. Esperar dois
quadros e reler o hash e a exposição. O resumo testa a leitura passiva
de um ano, sem medir os componentes do painel completo de OBSERV-01.

O diagnóstico conserva a assinatura de cada rastro diário de fases, turnos,
alternativas, motivos, compras e ordens. O diário causal é obrigatório nos
dois braços. O delta do tempo das fases inclui a sobrecarga indireta. Os
dois braços executam na mesma máquina sem intercalação de I/O do arquivo.
A diferença das variações de RSS entre entrada e saída é pareada e pode
ser negativa. Os picos por processo são cumulativos. O supervisor também
mede o grupo inteiro por amostragem, somando inclusive páginas possivelmente
compartilhadas. A soma é conservadora nos instantes observados e não garante
a captura de todo pico. Interromper este ensaio a partir de 2.304 MiB no
grupo, antes do limite geral de 2.600 MiB.

No custo total de cada par, descontar as fases dos dois braços, o tempo
integral do [arquivo](<village-pilot-storage.md>), a verificação do ramo
e a página. O restante cobre cronômetros, coleta, oráculos, identidades de
quadros e demais operações de controle. A CPU cobre o processo principal
e o trabalho relatado pelos leitores. A parede cobre também o navegador,
a criação de processos e o descarte. A gravação só ocorre depois de
comparar as duas trajetórias. O tempo anual com gravação usa cada braço
e a mesma publicação. Restauração e reexecução não entram nessa soma.

A unidade planejada é o par. Um teto vale também para o par inteiro.
A primeira diferença ou limite interrompe a coleta. Guardar o início,
o último corte, o motivo e os itens restantes como não iniciados. Uma
interrupção externa sem encerramento é falha do ambiente salvo evidência
de cancelamento ou limite. Em qualquer desses casos não congelar o
orçamento. Aplicar as [classes de BASE-03](<village-performance.md>).
Uma repetição após correção exige nova identidade e a manutenção dos
registros anteriores.

## Margens anteriores à medição

Para o perfil próprio, usar como teto anual combinado T de R16 os 60, 120
e 180 segundos em ordem de população. O valor intermediário é uma meta
local. A campanha tem tetos de 50, 100 e 150 minutos para média e p95.
São prazos de produto independentes da duração medida neste piloto.
Usar a mesma tabela de referência para comparar com o perfil de
desenvolvimento e preservar os prazos dobrados no portátil.

Para cada tamanho, tomar o maior valor entre as quatro densidades.
Arredondar para cima ao segundo, aplicando o teto por último.

| Dimensão | Regra para o perfil medido |
| --- | --- |
| Média do motor | Dez vezes a maior média sem diagnóstico, piso de 25% de T e teto de 60% de T |
| p95 do motor | Dez vezes o maior p95 sem diagnóstico, piso de 50% de T e teto de 70% de T |
| Acréscimo do diagnóstico | Quatro vezes o maior p95 das diferenças pareadas, piso de 1 s e teto de 10% de T |
| Publicação | Quatro vezes o maior p95 da gravação verificada, piso de 10% de T e teto de 20% de T |
| Bytes por ano | Quatro vezes o maior p95 gravado, arredondado ao MiB, piso de 16 MiB e teto de 256 MiB |
| Tela | Quatro vezes o maior p95 de abertura até leitura, arredondado ao centésimo de segundo, piso de 0,5 s e teto de 5 s |

Os pisos deixam espaço para a integração de VIL-04. O fator dez admite a
entrada de outras famílias de decisões. O fator quatro reserva margem para
mais registros e variação de serviço. Ambos são escolhas de engenharia.
Cada distribuição é descritiva e usa o posto superior. A média das cinco
diferenças e a variância com divisor quatro orientam o custo dos controles.
Para planejar contraste de diagnóstico, tomar como efeito relevante 1 s,
erro bilateral de 5% e potência de 80%. Informar o planejamento aproximado
de R12 com 7,84 vezes a maior variância em segundos quadrados, arredondado
para cima. Cinco repetições técnicas continuam distintas de blocos
independentes.

Manter picos de 2.304 MiB, retomadas frias de 2 e 15 s e espaço da campanha
de 16, 32 e 48 GB decimais. Conservar os limites de operação do plano e
exigir conclusão integral. Os limites de busca de E3 e E4 continuam os da
bancada, sem inferência a partir deste ano. Reportar qualquer extrapolação
dos tetos como falha da respectiva comparação. Não liberar o perfil
portátil nem a cauda de retomada com base no piloto.

## Custódia

VIL-05 recebe o espaço de chaves com palavra alta 7705 e base baixa 970000,
mesmo deslocamento por tamanho e densidade. Nenhuma fundação da reserva
será calculada durante VIL-03. As identidades são públicas para auditoria.
O material de confirmação começa a existir quando o responsável de VIL-05
gera a primeira população depois da revisão. O registro de acesso deve
preceder essa chamada. Sementes escolhidas pelo resultado e
substituições de uma execução lenta não fazem parte da amostra.
