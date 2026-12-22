# Uma adoção e duas casas

O [ensaio de VID-04](<../../../scripts/eval/village-family.ts>) usa a
[fundação com duas famílias](<../foundation/two-families.json>), a API pública
do motor e a chave sintética `{ low: 101, high: 202 }`. O cenário preserva
os seis vínculos `PARENT` e as datas exatas existentes. Antes de abrir o
estado de vida, registra o morador 8, irmão de 2, nascido quatro anos antes
da época. Os dois têm os genitores 0 e 1.

Os fundadores 3 e 7 recebem intervalos centrados em 62 anos. Os outros
fundadores sem data recebem intervalos centrados em 35 anos. A margem
sintética de um ano em cada direção permite verificar a imputação de VID-01
em três gerações com folga para o limite adulto. Um ano tem 365 dias no
calendário da fundação.

O morador 4 adota o morador 2 e assume a filiação legal em fatos separados.
O cuidado cabe a 5 e a convivência inicial ocorre com 0. O irmão 8 vive com 1.
No segundo 31.536.000, o cuidado e a convivência anteriores de 2 terminam.
O morador 4 assume ambos em dois novos fatos. A tentativa posterior de fazer
2 adotar 3 fecharia o caminho parental `3 → 0 → 2 → 3`.

## Como repetir

Com Node 24 e as dependências já instaladas, execute na raiz do projeto.

```bash
node scripts/eval/village-family.ts
npx vitest run --project engine --project scripts src/village/family.test.ts src/index.test.ts scripts/eval/village-family.test.ts --maxWorkers=1
```

O script compara um lote único com a gravação e reabertura em JSON antes da
mudança. O [contrato](<../../../docs/engineering/village-family.md>) define
as hipóteses e as limitações. Nenhuma etapa consulta relógio, rede ou modelo.

## Resultado observado em 2026-12-22

O documento reuniu nove moradores. Antes e depois da mudança, a consulta
ao morador 2 lista os genitores 0 e 1, o adotante 4 e o responsável legal 4.
O cuidado passa de 5 para 4 e a convivência de 0 para 4. A consulta ao
morador 8 só registra convivência com 1 entre os quatro papéis sociais.

| Morador | Eixo | Base (bp) | Sorteio | Valor (bp) |
| --- | --- | --- | --- | --- |
| 2 | Novidade | 5437 | 3899 | 4668 |
| 8 | Novidade | 5437 | 7329 | 6383 |
| 2 | Ritmo | 3315 | 5679 | 4497 |
| 8 | Ritmo | 3315 | 4465 | 3890 |

A revisão final preservou a variação de todos os moradores. O motor recusou
o fato 25 com `FAMILY_CYCLE`. As execuções contínua e retomada produziram
o mesmo hash canônico `bc179d5d477f5889`. O
[relatório da verificação](<../../../docs/evaluation/2026-12-22-vid-04-village-family.md>)
relaciona os testes aos critérios de aceite.
