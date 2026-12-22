# Nascimento durante a mudança de família

O plano [household.json](<household.json>) descreve um caso dirigido.
O [ensaio](<../../../scripts/eval/village-births.ts>) parte da fundação
sintética de [duas famílias](<../foundation/two-families.json>), com
o [registro de moradia](<../housing/domestic.json>) e a chave `17, 23`.
Os fundadores sem data recebem datas de 30 anos antes da abertura ou
55 anos para os moradores 3 e 7. O controle usa 365 dias por ano para
fixar essas datas. O calendário de VID-01 determina o estágio em vigor.

A casa 1 tem seis vagas neste controle. A pessoa 4, titular, concede uso
de moradia à pessoa 0 no segundo zero. A pessoa 5 já cuida de 6. A
oportunidade de 0 tem fato 20, com filiação conhecida a 0 e cuidado
atribuído a 1. A mudança ocorre na metade do curso, o nascimento no
segundo 20.736.000 e a perda do responsável no segundo seguinte.

Esperamos oito identidades antes do desfecho e nove depois. A nova
identidade 8 deve receber o ordinal 2 da família 1 e manter os 80 minutos
diários sem atribuição após a perda. O ensaio compara quatro prefixos
independentes com o avanço cortado e reaberto em JSON. O primeiro corte
divergente, se houver, aparece em `divergence`.

O controle `natural` usa uma nova abertura. Quatro oportunidades
independentes e elegíveis em `STEADY` recebem os fatos de 30 a 33, em
ordem das pessoas 0, 1, 4 e 5. Cada caso iniciado deve ter um sorteio
de desfecho. A contagem serve para conferir os recibos deste cenário.

Na raiz, com Node 24 e dependências instaladas, execute o ensaio.

```bash
node scripts/eval/village-births.ts
```

Consulte a [especificação](<../../../docs/engineering/village-births.md>)
e o [relatório](<../../../docs/evaluation/2026-12-22-vid-05-village-births.md>).
