# MEN-04 — O risco de sustentar o filho

Com Node 24 e as dependências instaladas, na raiz do projeto execute
o [ensaio](<../../../scripts/eval/village-risk.ts>).

```bash
node scripts/eval/village-risk.ts
```

O [cenário](<../../../scripts/eval/village-risk-fixtures.ts>) reúne as
opções do morador 0 no segundo 86.400. A pessoa pode ganhar três num
trabalho certo, esperar ou aceitar uma missão com saldo de +10 ou −10.
Dois de cinco informantes apoiam a versão favorável. A pessoa acertou
duas de três tentativas comparáveis e a última fracassou.

| Controle | Esperado |
| --- | --- |
| Última tentativa ou todas | A estimativa pessoal passa de 3.333 a 6.000 pontos-base. Aumentar a confiança sem evidência mantém essa chance. |
| Risco da missão | Valor esperado 2 e perda esperada 4. Com 25% de coragem a tolerância produz −1. Com 100%, produz 2. A aversão assimétrica produz −2. |
| Alimentar o filho | O saldo em caso de sucesso aumenta dez pontos. A missão passa a valer oito. Repetir a parcela preserva o painel. |
| Perder um bem | Se o fracasso também custar dez pontos pela perda de um objeto, o valor esperado da missão passa de oito a quatro. |
| Espera | Com três fracassos anteriores, perder dez ao esperar tem probabilidade percebida de 80%. A pressão máxima reduz o valor de −8 a −18. |
| Urgência material | Uma missão recusada conserva peso zero mesmo com o benefício do filho. Com paralisia máxima o sorteio só admite esperar. |
| Reprodução | Acrescentar uma notícia futura e reabrir os registros em JSON preserva a proposta e o recibo. |

A [grade de comparação](<../../../scripts/eval/village-risk-grid.ts>)
confere 506 combinações de diferença de utilidade e temperatura, depois
compara seis alternativas com o máximo e a regra dos cinco candidatos
da conversa. O limite de erro absoluto é 0,001 por opção.

A saída JSON contém o painel resumido, o recibo, hashes, intervalos de
divergência e tempos de 20 repetições. As entradas são sintéticas.
Consulte a [especificação](<../../../docs/engineering/village-risk.md>)
e o [relatório](<../../../docs/evaluation/2026-12-22-men-04-village-risk.md>).
