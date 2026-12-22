# Inventário de dois lares e uma ferramenta herdada

**ECO-01 · 2026-12-22.** Base `21fe272`, com LAR-05 integrada.
[Contrato econômico](<../engineering/village-economy.md>) e
[ADR 0054](<../architecture/adr/0054-village-economy.md>).
A [reprodução](<../../eval/village/economy/README.md>) usa o perfil doméstico
sintético de oito moradores, os livros de LAR-04 e a moradia de LAR-05.
O registro, os livros e as regras do ensaio usam a versão 1. A sequência
é dirigida, sem sementes, sorteios, modelos, credenciais ou rede.

## Conferência dos critérios

| Entrada | Resultado esperado | Observado |
| --- | --- | --- |
| Lote 10 com dez sacas, separação de três no segundo 1 | Dois lotes com uma raiz | 7 no lote 10 e 3 no lote 12. O livro mantém 10. |
| Baixa no segundo 3, autorização no 4 e entrega no 5 | Uma perda da raiz 10. Mudar o titular só na entrega | A conta 0 termina com 7 sacas e a 1 com 2. A raiz fecha em 9 + 1 = 10. |
| Fusão de raízes de 2 e 8 sacas, nova separação de 3 e perda de 1 | Preservar os dois históricos de origem | O filho guarda 1 de cada raiz. A perda pertence à primeira raiz. As outras 7 pertencem à segunda. |
| Autorizar a partilha de 6.000 cotas e cumprir no segundo 7 | Uma ferramenta e 10.000 cotas em cada consulta | A pessoa 4 detém 10.000 até o segundo 6. Depois, 1 tem 6.000 e 4 tem 4.000. A custódia de 0 continua, e o uso de 3 termina no segundo 10. |
| Reparar a ferramenta 50 do segundo 12 ao 16 | Melhorar conservação, manter identidade e consumir uma peça | O ID 50, o autor 4 e a qualidade 9.000 permanecem. A conservação sobe de 4.000 a 8.000. A raiz 11 fecha em 1 peça guardada e 1 usada. |
| Vender a casa 0 no segundo 15 | Mudar o título e manter os direitos válidos | O título passa de 0 para 4. O uso de 3 e a ocupação de 1 continuam. |
| Misturar sacas e peças, depois tentar executar a mesma partilha de novo em ensaios separados | Recusar a fusão e a duplicação | `INCOMPATIBLE_LOTS` no fato 300 e `INVALID_AUTHORIZATION` no 301. |

## Vermelho e retomada

A primeira abertura de teste tinha saldos fora de ordem. Com a abertura
corrigida, os 30 casos do motor falharam pela ausência de `economyAt`, a
API falhou pelas duas exportações ausentes e a suíte do ensaio encontrou
o módulo ausente. O primeiro verde teve 34 casos. Depois, três controles
revelaram a reutilização dos fatos 0 e 101 e o aceite de uma perda já
lançada como abertura no segundo zero. O leitor passou a consultar os
fatos anteriores e a exigir apenas lançamentos de abertura na origem.

No segundo verde passaram 35 casos de inventário, três da API e um do
ensaio com um worker. O pico registrado foi 412 MiB, com pelo menos
7.830 MiB recuperáveis. ESLint e Prettier passaram nos arquivos da tarefa.

A revisão independente sobre `4fdf929` encontrou um reparo na casa 2 sem
permissão de entrada e a recusa indevida de um segundo reparo simultâneo
com duas peças disponíveis. Os dois testes falharam antes do ajuste. Agora
a casa fechada impede o reparo, e os fatos 208 e 209 consomem uma peça
cada quando atuam duas pessoas em duas ferramentas. Com apenas uma peça,
o segundo reparo é recusado. Um lote criado depois do início do trabalho
também é recusado. Passaram os 39 casos de inventário, três da API e um
do ensaio. O pico foi de 421 MiB, com pelo menos 7.028 MiB recuperáveis.

## Medição e divergência

A abertura tem hash `8ad212badd2005f5` e o fechamento `cd561bc570d0d788`.
O replay com a ordem dos fatos invertida coincidiu nos segundos 0, 1, 3,
4, 5, 6, 7, 10, 14, 15 e 16. O intervalo da primeira divergência foi
`null`. O ensaio termina no segundo 16 após o reparo e os dois controles.

O Mac mini com Node 24.22.3 executou uma vez para aquecer e depois mais
20 vezes. A média foi **7,08 ms** e o p95, **15,46 ms**. Cada amostra incluiu
leitura dos arquivos, validação, consultas, controles e replay. A comparação
estrutural com o aquecimento ocorreu fora do tempo medido. O p95 é o 19.º
tempo em ordem crescente. O pico de memória da medição foi 155 MiB.

Após o ajuste dos reparos, a mesma medição em 20 execuções devolveu os
mesmos hashes e nenhuma divergência. A média foi **6,73 ms**, o p95 foi
**11,77 ms** e o pico de memória foi de 158 MiB. As amostras descrevem
execuções diferentes e não permitem atribuir uma mudança de desempenho
à correção.

| Artefato | SHA-256 |
| --- | --- |
| Executor da fila | `8a883d216de44f360e23fb638e2a51413bace448cb7e675ab93b7e4763067d15` |
| [Ensaio](<../../scripts/eval/village-economy.ts>) | `25cf95d3e46a3591a9d43ca4651cce7bf6a355e21322f90ec023d1cc1a6b7f44` |
| [Catálogo e diário](<../../eval/village/economy/domestic.json>) | `dbe7a8dfc8cfef3f36bfdd1973184f81ebb2bd4abd21a0dcfaa8e128f3451640` |
| [Abertura](<../../eval/village/economy/opening.json>) | `ec9728f2897f7b25e97f45c9a6548df0b89bb4568bcf8e20eb64350f06a4faac` |

## Limites e reversão

A medição cobre uma história pequena. A manutenção verifica uso exclusivo
e disponibilidade de peça e tempo locais. A agenda produtiva e a reserva
de insumos entram na ECO-02. A partilha declarada testa a transmissão
da propriedade. O cálculo de herdeiros fica para a sucessão. Conserve a
abertura e o último prefixo válido. Em caso de duplicação, localize a
primeira origem comum, recuse a liquidação duplicada e repita os controles.
Se preciso, reverta o PR sem alterar a fundação, os livros ou a moradia.
