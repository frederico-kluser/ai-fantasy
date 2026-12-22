# Direitos de moradia das duas famílias

Este diretório guarda o caso reproduzível de LAR-05. O contrato é a
[especificação dos direitos de moradia](<../../../docs/engineering/village-rights.md>);
a decisão estrutural, o
[ADR 0048](<../../../docs/architecture/adr/0048-village-housing-rights.md>).

O arquivo [domestic.json](<domestic.json>) é o documento de abertura
`VillageHousingOpening`: os custos inteiros declarados por casa da
[fundação de duas famílias](<../foundation/README.md>) — 600 na casa 0, 900 na
casa 1 e 400 na casa 2. A fundação fornece os oito moradores, os dois
domicílios, as três casas, a oficina e a praça; a abertura só declara custos,
sem pagamento, dívida ou mercado.

O roteiro `node scripts/eval/village-housing.ts` lê a fundação de LAR-01 e esta
abertura, aplica os casos abaixo e imprime a observação:

1. **Abertura e convite.** Onze direitos iniciais: três títulos (casas 0 e 1 e
   oficina) e oito ocupações. O titular 0 concede ao morador 3 um direito de uso
   `DWELLING` na casa 0, vigente de 0 até 1.000.000, com causas `CONTRACT_END`,
   `VOLUNTARY_EXIT` e `TERM_END` — sem `TRANSFER`.
2. **Venda de casa ocupada e direito de uso.** A venda do título da casa 0 do
   titular 0 para o morador 4 em 1.000 preserva os quatro ocupantes e o uso do
   morador 3. Tentar revogar o uso na transferência devolve `RIGHT_NOT_ENDABLE`
   com a cadeia `[0, 11, 3, 4, 5, 6]`: título 0, uso 11 e as ocupações 3 a 6. A
   venda sem revogação cria o título 12 e encerra só o título 0.
3. **Notícias em datas diferentes.** O morador 3 recebe a notícia da venda
   (fato 102) em 2.000 e a notícia da cláusula de uso (direito 11) em 3.000. A
   venda continua valendo em 1.000, o titular em 1.000 é 4 e o uso continua
   ativo em 3.000; as notícias não alteram os direitos.
4. **Expulsão sem e com poder.** O morador 5, sem título, pede a expulsão do
   morador 1 em 1.500 e recebe `EVICTION_NOT_AUTHORIZED` com a cadeia
   `[12, 11, 3, 4, 5, 6]`; o morador 1 continua morando. O titular 4 expulsa o
   morador 1 em 2.000 por `EVICTION`; o expulso fica sem moradia, sem direitos
   ativos e com alternativas de casas com vaga (casa 0 com 2, casa 1 com 1 e casa
   2 com 2), preservando o id entre os oito moradores.
5. **Mudança com dependente.** O titular 4 convida o morador 5 para a casa 0 em
   1.000 (uso 13). O morador 5 muda com o filho 6 para a casa 0 em 2.500: as
   ocupações 8 e 9 da casa 1 terminam por `VOLUNTARY_EXIT` e nascem as ocupações
   14 e 15 na casa 0. A casa 0 fecha em cinco ocupantes (0, 2, 3, 5 e 6) e a casa
   1 em dois (4 e 7); o dependente 6 está morando na casa 0.
6. **Registro por período e fechamento.** As transições entre 0 e 3.000 são as
   cinco aceitas: fatos 100 (`GRANT`), 102 (`TRANSFER`), 107 (`GRANT`), 106
   (`EVICTION`) e 108 (`MOVE`). O registro por período devolve 12, 13, 12 e 12
   direitos nos quatro intervalos; o estado final fecha com 16 direitos, 5
   transições, 2 notícias, `nextRight` 16 e ida e volta por JSON.

## Executar

```bash
node scripts/eval/village-housing.ts
npx vitest run --project scripts scripts/eval/village-housing.test.ts
npx vitest run --project engine src/village/housing.test.ts
```

Nenhum passo usa rede, chave, relógio real, arquivo de campanha ou modelo; os
instantes, custos e ids são sintéticos e inteiros.
