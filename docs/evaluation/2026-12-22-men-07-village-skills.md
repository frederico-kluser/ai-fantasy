# MEN-07 — O gesto que a criança entendeu

## Condições e reprodução

Execução de 2026-12-22 no Mac mini, Node 24.22.3, sobre `9513b84`
com as alterações de MEN-07. O [perfil](<../engineering/village-skills.md>)
e o [roteiro](<../../eval/village/skills/README.md>) registram as hipóteses
e os controles. O [ensaio](<../../scripts/eval/village-skills.ts>)
reconstrói os contratos v1 de vida, família, arquivo, impressões,
formação, visitas, livro, aprendizagem e ação. O cenário é sintético.
Para reproduzir na raiz com as dependências instaladas, sem IA ou rede,
executar os comandos abaixo.

```bash
node scripts/eval/village-skills.ts
npx vitest run --project engine src/village/skills.test.ts src/index.test.ts --maxWorkers=1
npx vitest run --project scripts scripts/eval/village-skills.test.ts --maxWorkers=1
```

A família de VID-04 usa a chave 101 e 202. A reflexão no contexto da
oferta de MEN-06 usa 17 e 23. A cronologia de aprendizagem dispensa
sorteio. O primeiro gesto é lido no segundo 85.400 e o corte final é
86.400. O mestre 4 tem acesso às duas etapas do método 10 e à única
etapa do método 20 por três cópias próprias. Precisa demonstrar
competência em 10 antes de praticar 20. As duas práticas de 10
elevam a destreza de 2.000 a 2.600 e 3.140. O mestre já pode ensinar.

## O caminho da aprendizagem

Os genitores de 2 e 8 são 0 e 1. A pessoa 4 adotou 2 e o cuidado
inicial cabe a 5. O irmão 8 convive com 1. Cada um tem ferramenta,
dez unidades de material e lugar na praça. A demonstração termina
em 85.540. A primeira prática própria do aprendiz está marcada para
85.630 e o primeiro uso para 85.660. Os gestos corretos são 4 e 9.
No equívoco o primeiro é entendido como 8. A qualidade percebida é
8.000 mesmo se o exercício der errado.

| Intervenção | Previsão | Observado |
| --- | --- | --- |
| Ver apenas o fim | Não compreender o primeiro gesto | O aprendiz pôde imitar o fim. Nenhum irmão dominou a sequência. |
| Observar a sequência completa | Aprender após praticar | Apenas 2 a aprendeu entre os irmãos. A primeira prática chegou a 2.600. Após o uso, 2 já pôde ensinar a 0. |
| Entender mal o primeiro gesto | Possível aumento de confiança sem êxito | Uma prática errada em uma tentativa da criança. A destreza estimada foi 2.600. Nenhuma habilidade adquirida pelo aprendiz. |
| Explicar e corrigir | Retorno de 8.000 com taxa 3.000 | A prática chegou a 3.800, sem erro. O primeiro êxito veio após 90 s e o primeiro uso após 120 s. |
| Entregar o mesmo ensino ao irmão 8 | Capacidade acompanha o contato | Apenas 8 aprendeu entre os irmãos. Obteve 3.800 na primeira prática, êxito e uso nos mesmos intervalos. |
| Partida do mestre antes de mostrar | Nenhuma transmissão | Zero praticantes locais. As três práticas anteriores do mestre continuaram no livro. |

O controle sem ajuda e o controle com correção produziram o mesmo
estado antes da lição. O primeiro desvio ocorreu no evento 10, em
[85.570, 85.570]. A correção permitiu a 2 praticar e realizar a
amostra. Depois do ensino por 2 e da própria prática, o morador 0
pôde considerar o trabalho 10 em MEN-06. Com a técnica incompleta ou
equivocada a escolha ficou na espera 0. A atuação também foi testada
no instante anterior ao esquecimento e no vencimento. O emprego ainda
cabia na agenda, mas deixou de ser viável no vencimento.

## Custos e pré-requisitos

Amostra é uma execução correta de uso. O numerador inclui o material
de imitação, prática e uso de todos os participantes. A coluna de tempo
soma a duração admitida de cada evento uma vez. Uma lição ocupa tanto
o professor quanto o aluno. Para obter segundos de ocupação somados
por pessoa, somar outra vez os segundos de aula ao tempo dos eventos.
Estas colunas não incluem o tempo de observação passiva ou leitura.

| Caso | Material | Amostras | Material por amostra | Eventos em s | Ensino em s |
| --- | --- | --- | --- | --- | --- |
| Só o fim | 5 | 1 | 5 | 90 | 0 |
| Demonstração completa | 9 | 3 | 3 | 190 | 20 |
| Equívoco | 6 | 1 | 6 | 110 | 0 |
| Correção para 2 | 9 | 3 | 3 | 210 | 40 |
| Correção para 8 | 9 | 3 | 3 | 210 | 40 |
| Partida | 3 | 0 | Sem denominador | 50 | 0 |

Os livros fecharam. A referência de pré-requisitos varreu os recibos
de prática disponíveis antes de cada uma das duas solicitações.
Tanto a consulta por índice quanto a varredura recusaram a primeira
e admitiram a segunda. Trocar os identificadores 10 e 20 por 45 e 46
e inverter a ordem do catálogo preservou as decisões.

## Retomada e tempo de execução

Na primeira execução, o gerador de entradas atribuiu 11 ao segundo
método. Um controle adicional reproduziu o desvio. Após restaurar
o identificador 20 previsto no roteiro, repetimos os mesmos pares.
Os estados de aprendizagem, escolhas, custos simulados e decisões de
pré-requisito comparados na saída do ensaio foram os mesmos. O resumo
da bateria anterior era `349d73dda07f26ca`. Os números abaixo pertencem
à repetição com a identificação corrigida.

O livro inicial teve `cf6bb80833ea9768`. A abertura revalidou família,
arquivo, impressões e livro após JSON e refez os índices e as formações.
No caso de correção, o resultado completo de pessoas, livro e recibos
foi `7d1d9b5021a8e2c8` tanto na execução original quanto na reabertura.
O primeiro desvio entre recibos foi nulo.

Depois de uma passagem de aquecimento, a bateria repetiu dez vezes
o resumo `95d039b204880e22`. A média externa foi 111,10 ms e o p95
151,40 ms pelo posto superior, o décimo tempo entre dez. O processo
atingiu 200 MiB de memória residente na fila de um trabalhador. A
execução encerrou ao concluir a décima comparação. Divergência de
reprodução, da varredura ou do balanço interrompe a medição.

Os números descrevem o microcaso, incluindo abertura, restauração
e decisões. Uma tentativa por condição não estima uma frequência
populacional. O perfil não mede produtividade comercial nem
benefício causal do ensino humano. A amostra não cria estoque
vendável. O [ADR 0085](<../architecture/adr/0085-village-skills.md>)
registra as decisões e a reversão.
