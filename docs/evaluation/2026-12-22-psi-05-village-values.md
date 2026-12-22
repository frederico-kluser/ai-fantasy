# Valor do anel, da casa vendida e do cuidado de outra pessoa

**PSI-05 · 2026-12-22.** Árvore de trabalho sobre `f217a1c`, contratos
de arquivo, formação, moradia e valor pessoal v1. A família usa a chave
101 e 202. O [caso dirigido](<../../eval/village/values/README.md>) usa a
pessoa 0, recebimentos entre os segundos 101 e 118, transferência em 1.000
e encerramento no horizonte de 2.000. As duas alternativas de alimentação
usam o intervalo comum de 120 a 180 segundos. Não há modelo, relógio
externo no motor ou seleção aleatória de opção.

## Controles e resultados

| Controle | Resultado esperado | Observação |
| --- | --- | --- |
| Anel 7 | Preço e utilidade não anulam o apego | Cotação 2, utilidade 700, apego 8.998. Outra cotação de 1 preservou os dois eixos pessoais. |
| Casa 0 | Perder o título e preservar o apego | Titular antes, sem título depois. O apego foi de 7.198 nas duas datas. |
| Pai 2 no controle de infância | Admitir baixa confiança e raiva ao lado do apego | Apego 8.998, raiva 9.000, confiança 500 e dever 2.000. A notícia da morte preservou o histórico. |
| Ideal 1 | Manter identidade sem preço inventado | Identidade 2.000. Troca desconhecida. |
| Dever diante de uma pessoa | Usar a formação disponível na data | O mesmo estímulo 8.000 produziu 2.000 antes de consolidar empatia e 2.012 depois do passo de 500. |
| Leitura alheia | Recusar outra pessoa ou outro sujeito | A troca de titular do recibo e a troca da casa na experiência deram `INVALID_EVIDENCE`. |
| Cuidado duplicado | Contar a mesma causa uma vez | Duas entradas iguais deram 6.000 e uma duplicata. Com outro beneficiário, 12.000. Uma versão contraditória foi recusada. |

O caso de R06 mantém 8.000 pontos físicos ao comer só, ou 7.000 físicos
mais 6.000 sociais antes da supressão ao dividir.

| Alteração isolada | Comer só | Dividir | Diferença prevista | Observada |
| --- | ---: | ---: | ---: | ---: |
| Piso zero sem promessa | 8.000 | 7.000 | −1.000 | −1.000 |
| Piso de 20% | 8.000 | 8.200 | +200 | +200 |
| Piso zero e quebra de promessa de 1.500 | 6.500 | 7.000 | +500 | +500 |

O segundo perfil preservou 1.200 pontos de cuidado. No terceiro, o termo
social continuou zerado e a penalidade recaiu em comer só. Retirar apenas
a promessa recuperou −1.000. Com curva quadrática, reduzir o déficit em
2.000 a partir de 9.000 e 3.000 produziu ganhos de 3.200 e 800.

## Reprodução e custo

O comando `node scripts/eval/village-values.ts` recuperou a abertura
`a7bc469424b3adc6` e o fechamento `0405a74475e2f5d1`. A restauração repetiu
o fechamento. Não houve divergência nos cortes conferidos. Após a primeira
execução, vinte repetições deram média de 9,21 ms e p95 de 17,75 ms pelo
posto 19. O processo no Mac mini levou 1,1 s e atingiu pico de 141 MiB.
A medição inclui a leitura dos livros e as três comparações. Não mede a
vila inteira.

A API mínima falhou nos 18 comportamentos iniciais. O teste do relatório
também falhou antes da existência do comando. A revisão final local passou
em 92 testes de seis arquivos, com um worker, pico de 427 MiB e 7,9 s.
O [ADR 0065](<../architecture/adr/0065-village-values.md>) descreve a
reversão. Os parâmetros servem ao controle sintético. O ensaio não estima
frequências de partilha na população.
