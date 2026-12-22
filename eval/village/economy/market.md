# ECO-04 · Feira de grão

O [contrato do mercado](<../../../docs/engineering/village-market.md>)
e o [ADR 0063](<../../../docs/architecture/adr/0063-village-market.md>)
descrevem as regras de reserva e liquidação. Os
[quatro livros](<market.json>) transcrevem os dados de `teste_feira()`
em `ensaio_contas.py` do [arquivo de ensaios](<../../../docs/studies/AI-Fantasy-Ensaios.zip>).
O avaliador lê o JSON com esquema estrito. Não executa o arquivo Python.

## Repetição

Na raiz do projeto com Node 24 e dependências instaladas, execute
`node scripts/eval/village-market.ts`. O comando dispensa chave, modelo e rede.
Para verificar as expectativas, execute o teste em
[`scripts/eval/village-market.test.ts`](<../../../scripts/eval/village-market.test.ts>).

Em cada livro, a praça 4 abre no segundo 28.800 e fecha no 36.000.
A cotação anunciada é 10 por quilo. Cada vendedor de 0 a 2 guarda
um lote de 1 kg de grão em condições plenas na praça. Os compradores
3 a 5 começam com 20 unidades monetárias cada. A conta, a ordem e o
morador têm o mesmo ID. A validade de cada proposta termina no segundo
36.001. Todos declaram expectativa 7. Os IDs indicam a ordem de
prioridade já definida no estudo. Por isso o ensaio soma um segundo
por ID ao instante de abertura para representar a fila.

| Livro | Vendas | Compras | Pares esperados de compra e venda | Preço | Arranjos |
| --- | --- | --- | --- | --- | ---: |
| 1 | 6, 9, 12 | 13, 10, 5 | 3 com 0 e 4 com 1 | 9 | 720 |
| 2 | 6, 13, 14 | 10, 10, 10 | 3 com 0 | 8 | 720 |
| 3 | 11, 12, 13 | 10, 10, 9 | Nenhum | Ausente | 720 |
| 4 | Nenhuma | 8, 7, 6 | Nenhum | Ausente | 6 |

Em cada arranjo, a ordenação e o índice recebem a mesma abertura.
O registro `divergence` identifica o primeiro livro e a primeira permutação
com divergência, ambos contados a partir do zero. Interrompa a integração
se houver diferença. Repita esse arranjo com os mesmos IDs, prazos e
chave de sorteio. O livro vazio e as políticas de preço anunciado e
arredondamento alternado usam controles adicionais fora das 2.166 permutações.

O [teste de empate](<../../../packages/engine/src/village/market.test.ts>)
iguala também o instante dos três lances de 10 pelo último lote.
Confere a igualdade do extrato e dos dois sorteios ao inverter a entrada
e trocar o método. A espera, sozinha, resolve a disputa com instantes distintos.

## Medidas

Somente o avaliador conhece os benefícios de 12, 14 e 11 dos compradores
3, 4 e 5 e os custos de 5, 9 e 12 dos vendedores 0, 1 e 2. A renda
sintética de 11, 19 e 14 serve para ler a fila dos compradores depois
do fechamento. O excedente soma benefício menos custo por par. Para
obter o máximo legal o avaliador enumera pares disjuntos com lance
suficiente, inclusive a escolha de abster-se. Com máximo zero a
eficiência fica indefinida. O resultado mantém numerador e denominador
inteiros nos demais casos.

A [medição](<../../../docs/evaluation/2026-12-22-eco-04-village-market.md>)
registra hashes, fila, excedentes, recusas e limites do ensaio.
