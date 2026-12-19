# Livros das duas famílias

Este diretório guarda o caso reproduzível de LAR-04. O contrato é a
[especificação dos livros da vila](<../../../docs/engineering/village-ledgers.md>); a
decisão estrutural, o
[ADR 0043](<../../../docs/architecture/adr/0043-village-ledgers.md>).

O arquivo [domestic.json](<domestic.json>) é o documento de abertura
`VillageLedgerFoundation`: duas contas de domicílio (as famílias 0 e 1 da
[fundação de duas famílias](<../foundation/README.md>)), a moeda `CURRENCY`
(recurso 0) e o alimento `GOODS` (recurso 1), com abertura de 20 de moeda e 10
de alimento para a família 0 e 130 de moeda para a família 1. A abertura é uma
origem `FOUNDATION`: cada unidade criada tem lançamento com origem e destino.

O roteiro `node scripts/eval/village-ledgers.ts` lê a fundação de LAR-01 e esta
abertura, aplica os casos abaixo e imprime a observação:

1. **Primeiro empréstimo.** A família 1 empresta 130 de moeda à família 0 com
   vencimento no dia 16 do mês 1 do calendário de referência, resolvido por
   `contractDeadline` (TEM-01): a dívida e o direito ficam em 130, os caixas em
   150 e 0 e o vencimento em 1.296.000 s.
2. **Pagamento parcial.** A família 0 paga 60. Os caixas fecham em 90 e 60, a
   dívida e o direito em 70. Reaplicar o mesmo recibo devolve o recibo anterior
   sem mudar saldo nem obrigação; o mesmo identificador com 50 é conflito
   (`OPERATION_CONFLICT`) e não muda nada. Comparar só o total de moeda (150)
   não distinguiria o pagamento de uma segunda baixa.
3. **Dois pagamentos simultâneos do saldo final.** Já com 70 em aberto, duas
   ordens de 70 no mesmo instante: a de menor identificador quita a obrigação e
   a outra é recusada como `OBLIGATION_SETTLED`; os caixas fecham em 20 e 130 e
   a dívida em zero.
4. **Perda de alimento reservado.** A família 0 reserva 4 dos 10 de alimento.
   A perda de 8 é recusada porque só 6 estão livres (`INSUFFICIENT_FREE`). A
   reserva é liberada, a perda de 8 se aplica, a produção de 5 entra com origem
   `PRODUCTION` e o alimento fecha em 7 = 10 + 5 − 8. O relatório de recursos
   fecha por recurso e fonte.

## Executar

```bash
node scripts/eval/village-ledgers.ts
npx vitest run --project scripts scripts/eval/village-ledgers.test.ts
npx vitest run --project engine src/village/ledger.test.ts
```

Nenhum passo usa rede, chave, relógio real, arquivo de campanha ou modelo; os
instantes e valores são sintéticos e inteiros.
