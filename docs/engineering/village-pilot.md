# VIL-03 — Piloto anual da vila

## Lista de testes e plano anterior à coleta

1. Nas pontas de 100 e 300 moradores, verificar a fundação, o balanço e a
   exposição, os períodos com e sem feira, a atenção exclusiva e o próximo
   sorteio. Conferir também 200 no plano completo.
2. No dia de crise, cobrar as dívidas anteriores, testar ordens de despejo
   contra os direitos reais, aplicar o choque terminal e retirar a pessoa
   das escolhas seguintes. Verificar o instante e os dias efetivos.
3. Encerrar o sexto mês no dia 181, restaurar em outro processo e comparar
   o fim do ano com a execução contínua. Mudar o diagnóstico sem mudar
   estado, agenda ou sorteio. Corromper uma cópia e recusar a retomada.
4. Recusar ano incompleto, cena de oito pessoas, repetição omitida, mistura
   com a reserva, ajuste com dados de confirmação e reabertura antecipada.
   Se um teto encerrar uma tentativa, manter o custo e o último marco íntegro.
5. Separar os custos de trabalho diário, leitura, decisão, atualização de
   lembranças, escrita, reabertura e apresentação passiva. Conferir os hashes
   antes de comparar tempos. Medir uma gravação com arquivos reais.

O [plano v1](<../../eval/village/performance/pilot-v1.json>) congela a entrada
de desenvolvimento. Adota o [protocolo de BASE-03](<village-performance.md>),
os parâmetros a seguir e o [ADR 0077](<../architecture/adr/0077-village-pilot.md>).
As doze fundações cruzam três populações e quatro densidades. Para o índice
de densidade `i` começando em zero, a palavra baixa da chave é 770000 mais
1000 vezes `i` mais a população. A outra palavra é 7703. Trocar a base por
870000 no aquecimento. Fundação, variantes, ramo e repetições pertencem ao
mesmo bloco e ficam fora da reserva. Nenhum resultado confirma uma hipótese
histórica ou autoriza o acesso à reserva.

## Ambiente e interrupção

Em 22/12/2026, o Mac mini Apple M1 com oito núcleos lógicos e 16 GiB usou
macOS 27.2, Darwin 27.2.0, alimentação de rede, suspensão desativada, Node
24.22.3 e Chromium 161 completo. O armazenamento local é um volume APFS
externo de 2 TB por USB, ASMT ASM225, blocos de 512 bytes, com 1,099 TB livres.
A ponte não identifica o meio físico. O perfil próprio `m1-8c-16g-usb-v1`
separa os resultados do piso SSD declarado em R16. Sem aviso térmico ou de
desempenho no inventário, carga de fundo em 1, 5 e 15 minutos de 39,76,
41,57 e 46,90. Máquina compartilhada, um processo de trabalho por vez,
prioridade +15, heap do Node de até 1.600 MiB, sem GC forçada nem limpeza
de cache do sistema. O processo frio abre cada arquivo pela primeira vez.

Cada tentativa mede um ano de 365 dias por braço, com limites de 180 s de
parede e CPU, 15 s por retomada, 2.304 MiB de pico, 256 MiB gravados e
32 MiB canônicos por trecho. Há no máximo 65.536 operações por instante,
4.194.304 por lote anual, 64 ondas, sete fases e 256 filhos por evento.
O limite é verificado entre cortes íntegros e não altera uma decisão.
Um supervisor externo interrompe o grupo se a pressão deixar de ser normal,
se a memória livre mais inativa cair abaixo de 3.584 MiB ou se o RSS do grupo
atingir 2.600 MiB. A máquina de controle recua com menos de 10 GiB disponíveis.
O supervisor observa o grupo aproximadamente a cada 400 ms mais o custo das
consultas. Registrar também o máximo do processo e dos leitores.
Uma interrupção de segurança prevalece imediatamente e invalida qualquer
corte ainda não publicado.

## Regras do perfil 1

A [fundação](<village-population.md>) conserva a chave, os lares, o calendário,
o dinheiro, o estoque, o emprego e a árvore de origem. Cada dia tem uma
abertura da agenda de TEM-03, um turno de atividade por pessoa viva e um
fechamento de memória. O turno distingue descanso, trabalho e cuidado.
Quem acumula três jornadas recupera um turno. As oficinas funcionam nos
primeiros cinco dias de cada semana. Cada encontro só pode ocupar a atenção
da pessoa uma vez naquele turno. Fecham-se os saldos de moeda e alimentos e
registram-se as transferências em LAR-04.

- **QUIET** acompanha a rotina individual e uma obrigação, sem encontros
  coletivos, compras ou choques.
- **ROUTINE** acrescenta uma decisão de compra a cada três dias por rodízio
  entre os lares, com o livro e a autorização de ECO-05. A cada semana até
  oito pessoas podem se encontrar. VIL-02 considera vínculos divulgados,
  presença e um prazo da agenda. Há aceite prévio da conversa naquele turno,
  com arbitragem por identidade do proponente e exclusão de ocupados.
- **FAIR** repete a rotina e substitui o encontro por até 60 presentes
  no décimo quinto dia de cada intervalo de 30. Há seis compradores nesse
  dia. Contar separadamente pares possíveis e resolvidos.
- **CRISIS** conserva a rotina, reúne até 60 pessoas e seis compradores
  no início do 121º dia, após 120 dias inteiros. Concentra cinco obrigações
  vencidas, duas tentativas de despejo e duas mortes por choque explícito.
  A decisão de LAR-05 pode recusar uma ordem. Não há perda do título nem da
  dívida por mero pedido. VID-06 registra o fato terminal e o espólio.

O piloto usa turnos sintéticos e eventos dirigidos para medir mecanismos
existentes. Não estima efeitos de equilíbrio geral, imigração, reprodução,
herança ou inovação. Esses mecanismos ainda dependem de VIL-04. O diário
conserva as decisões, os intervalos e os custos por camada em artefatos
separados. O ramo no sexto mês, o diagnóstico e a leitura jamais geram renda,
sorteio, contato ou integrante novo.

## Ordem e análise

Antes de medir, calcular a referência sem cronometragem em cada célula.
Descartar 50 passos da cena simbólica de oito presentes e um ano da semente
de aquecimento em cada variante, inclusive a abertura dos arquivos. Ordenar
as doze células pela assinatura da semente de permutação e dos respectivos
parâmetros. Na repetição de índice `r`, rotacionar a lista por `r`. Alternar
a ordem dos braços pelo resto de `r` mais a posição original na divisão por
dois. Cada par tem diagnóstico desligado e ligado. Uma persistência e uma
leitura no navegador por par medem a mesma revisão. O trabalho de ramo é
cobrado separadamente. Os cinco pares técnicos não multiplicam o número
de fundações independentes. O custo por evento divide o tempo pelo total
de operações registradas, o custo por pessoa-dia usa exposição efetiva.

Verificar as assinaturas de abertura, do dia 181 e do dia 365, agenda,
próximo sorteio, saldos, registros e exposição. Parar na primeira diferença
e preservar a tentativa. Cada célula reporta tentativas, censura, falhas,
média, mediana, mínimo, máximo, p95 pelo posto superior e variância amostral
das diferenças pareadas. Cinco repetições dão um p95 descritivo igual ao
máximo. Um ensaio incompleto não demonstra cumprimento. Nenhum p95 de
retomada se torna garantia sem o ensaio independente de BASE-03. Usar os
limites de R16 como teto, com a margem do piloto registrada antes da reserva.
A duração de 50 anos é hipótese para medir em VIL-05. A apresentação e o
ramo restaurado não entram na média do ano contínuo. O resíduo do cronômetro
fica explícito. Guardar os registros brutos localmente, com hash e agregados
reproduzíveis no repositório.
