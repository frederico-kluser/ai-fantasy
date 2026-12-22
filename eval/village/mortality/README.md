# VID-06 — A pessoa morre antes de receber pelo turno

Na raiz do projeto, com Node 24 e as dependências instaladas, execute
`node scripts/eval/village-mortality.ts`. O programa lê
[payday.json](<payday.json>), reabre os livros de
[duas famílias](<../foundation/two-families.json>), mantém uma conta pessoal
com 20 unidades de moeda e atribui a ela um empréstimo de 7. A pessoa 0
tem o título da casa e cuida de 2. O primeiro turno dura 5.400 segundos.
A pessoa começa outro turno e, no segundo 36.000, há duas causas de
saída e uma oferta de atividade. A testemunha 1 informa 3 após 120 segundos.

Antes da execução, o controle exige um único óbito, 7.200 segundos de
exposição, salário de 9 ainda pendente, dívida de 7 e saldo de 27. A
projeção de 3 deve mudar só ao receber a notícia. A abertura refeita com
o pedido serializado e a repetição com a ordem inversa das atividades e
choques devem reproduzir o mesmo estado.

A interface de linha de comando mede o caso vinte vezes após o primeiro
resultado. Ela compara as aberturas, o estado final, a média e o p95 de
tempo decorrido. As medições externas ficam fora dos hashes e dos testes.

O segundo controle usa um adulto no passo 8, um ano de exposição sem choques
ou episódios, chaves de 0 a 1.023 na parte baixa e 23 na alta. O programa
confere os limiares usando o logaritmo na camada de avaliação e verifica
o tempo e o saldo contra a primeira passagem calculada diretamente.
A contagem de mortes é descritiva. O teste de PR usa as primeiras 64
chaves dessa sequência.

Consulte o [perfil](<../../../docs/engineering/village-mortality.md>) e o
[relatório](<../../../docs/evaluation/2026-12-22-vid-06-village-mortality.md>).
