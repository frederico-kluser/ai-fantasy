# Memória individual após o sussurro

Este caso sintético de [PSI-01](<../../../docs/engineering/village-episodes.md>)
reutiliza o [encontro de LAR-03](<../encounters/README.md>) e a fundação de
duas famílias. As sementes de elenco e cena são 11 e 23. O morador 0
sussurra ao morador 1 às 25.200 s. O morador 2 chega às 25.206 s, quando
a fala já começou.

## Leituras esperadas

| Instante em segundos | Leitor | Observação |
| --- | --- | --- |
| 25.215 | Ouvinte 1 | O primeiro episódio conserva os cinco campos recebidos. |
| 25.215 | Recém-chegado 2 | A chegada não cria um recibo do sussurro. |
| 284.400 | Ouvinte 1 | Três dias após a emissão restam 2.500 pontos de fidelidade e nenhum detalhe. |
| 25.215 após reabrir | Ouvinte 1 | O mesmo corte no arquivo reaberto por JSON produz o mesmo hash. |

A leitura posterior usa o tempo simulado em segundos. Não é necessário
esperar três dias nem avançar a vila para projetar a idade da cópia.

## Reprodução

Na raiz do projeto, com Node 24 e dependências instaladas, execute o
[observador](<../../../scripts/eval/village-episodes.ts>) e o teste do cenário.

```bash
node scripts/eval/village-episodes.ts
npx vitest run --project scripts scripts/eval/village-episodes.test.ts --maxWorkers=1
```

A saída JSON inclui os hashes do arquivo antes e depois das consultas e da
leitura inicial e reaberta. Nenhuma etapa exige chave, inferência ou relógio real.
