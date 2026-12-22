# ECO-04 — Liquidação de uma feira de grão

Em 22 de dezembro de 2026, a branch partiu da revisão `d88e5de` com
ECO-02 e LAR-04 integradas. O [contrato](<../engineering/village-market.md>)
e o [ADR 0063](<../architecture/adr/0063-village-market.md>) definem
o perfil 1. O [caso reproduzível](<../../eval/village/economy/market.md>)
usa os quatro livros de R10 e uma abertura sintética de 3 kg de grão
e 60 unidades monetárias no total. A rodada 1 encerra-se na praça 4
no segundo 36.000. A chave TEM-02 contém as palavras 101 e 202.

## Preço, pares e contas

O hash do estoque inicial foi `422cdefeead1837c`. Os pares representam
ordens de compra e venda, nessa ordem. Os hashes finais abrangem o
extrato privado completo de cada rodada.

| Livro | Arranjos | Preço esperado | Preço observado | Pares esperados e obtidos | Recusas | Hash final |
| --- | ---: | --- | --- | --- | ---: | --- |
| 1 | 720 | 9 | 9 | 3 com 0 e 4 com 1 | 2 | `550a3067c5729b12` |
| 2 | 720 | 8 | 8 | 3 com 0 | 4 | `38fe87ccfa4ce343` |
| 3 | 720 | Ausente | Ausente | Nenhum | 6 | `ad5b732588bab71d` |
| 4 | 6 | Ausente | Ausente | Nenhum | 3 | `5be727f612801fb1` |

As 2.166 permutações deram 4.332 liquidações com a ordenação completa
e o índice de 14 preços. Em cada uma o ensaio comparou o resultado com
a referência do livro, inclusive propostas, sorteios, recusas, reservas,
autorizações, lotes, saldos e recibos. Nenhuma divergência. Os preços
observados distaram uma unidade e dois livros ficaram sem cotação. O
livro vazio também devolveu preço ausente. No primeiro livro o anúncio
de 10 e o arredondamento alternado da rodada par produziram preço 10.

O [teste de liquidação](<../../packages/engine/src/village/market.test.ts>)
conferiu seis reservas e seis liberações no primeiro livro. Duas entregas
de 1 kg e dois pagamentos de 9 completaram 16 operações. O comprador 3
recuperou quatro unidades do limite de 13 e terminou com 11 livres.
O livro fechou sem diferenças. O controle de repetição rejeitou uma
segunda liquidação da mesma rodada.

O teste de produção negociou um lote de 10 kg de ECO-02 por 9. A conta
da oficina reteve 20 kg, o lar recebeu os 10 kg com a origem preservada
e a folha continuou pendente. As reservas externas, a oferta vencida
e as duas contas de um mesmo titular também foram exercitadas.

## Espera e excedente

| Comprador | Renda sintética | Espera até o fechamento | Livros com compra |
| --- | ---: | ---: | --- |
| 3 | 11 | 7.197 s | 1 e 2 |
| 4 | 19 | 7.196 s | 1 |
| 5 | 14 | 7.195 s | Nenhum |

Os valores individuais são privados do avaliador. O primeiro livro
realizou 12 de 12 unidades de excedente possível. O segundo realizou
7 de 9. O comprador 3 esperava havia mais tempo, embora a troca com
o comprador 4 desse maior excedente. Nos livros 3 e 4 o máximo legal
foi zero e a eficiência ficou indefinida. Esses números dependem de
valores sintéticos e da fila escolhida. A amostra não mede equidade
nem demonstra que os lances representem as avaliações privadas.

## Verificação, custo e limites

O vermelho inicial revelou a ausência da API e do avaliador. Após
ordenar os saldos da abertura sintética, a interface mínima falhou
em 19 dos 30 testes iniciais. A revisão com comparação integral de
extratos passou nos 102 testes focados de API, mercado, estoque,
livro, produção e avaliação. O Vitest usou um worker e levou 8,07 s,
com pico de 505 MiB observado pelo monitor.

Duas execuções de `node scripts/eval/village-market.ts` com Node 24 no
Mac mini repetiram os hashes. Cada execução levou 1,7 s e atingiu
169 e 186 MiB respectivamente. A média e o p95 pelo posto superior
foram 1,7 s para o comando completo. A amostra pequena inclui a
inicialização do processo e a validação do livro. A medição não
isola a velocidade do índice nem estima o custo de uma vila por ano.
O ensaio dispensa modelos e chamadas de rede.

Uma divergência exige preservar os quatro livros, a abertura e o
índice do primeiro arranjo afetado. Refaça-o com a chave original
e compare as operações antes de liberar o dependente. Para recuar,
reabra o estoque anterior à rodada e mantenha os recibos em arquivo.
