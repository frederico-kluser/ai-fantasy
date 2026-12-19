# Comparação do avanço da vila

Este diretório documenta o cenário de um mês de TEM-05. O contrato é o
[avanço da vila](<../../../docs/engineering/village-advance.md>); a decisão estrutural, o
[ADR 0038](<../../../docs/architecture/adr/0038-village-advance.md>).

O script [scripts/eval/village-advance.ts](<../../../scripts/eval/village-advance.ts>)
executa um mês sintético de 30 dias com refeições, salários, cobranças, um contador com
limiar e outro sem limiar. Compara o avanço contínuo, quatro cortes por dia, os cortes
7/43.200/86.399/86.400 e uma referência independente de passos de 1 s. A paridade exige o
mesmo estado, histórico, restos, agenda, próxima chave e hash canônico. A métrica é a
contagem de avanços, registros, eventos processados, efeitos, recibos e cruzamentos; não usa
relógio, rede, chave ou modelo. A referência está em
[scripts/eval/village-advance-reference.ts](<../../../scripts/eval/village-advance-reference.ts>)
e o teste em
[scripts/eval/village-advance.test.ts](<../../../scripts/eval/village-advance.test.ts>).

## Reproduzir

```bash
node scripts/eval/village-advance.ts
npx vitest run --project scripts scripts/eval/village-advance.test.ts
npx vitest run --project engine src/village/advance.test.ts
```

Saída em 2026-12-19 (paridade verdadeira nas quatro linhas):

| Execução | Avanços/passos | Registros | Processados | Efeitos | Recibos | Cruzamentos | Fome | Outro contador | Hash |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- | --- |
| Contínua | 7 | 66 | 90 | 90 | 60 | 6 | 12200+7/60 | 1110864+3/7 | `9e7d2abeda31de2b` |
| Quatro cortes por dia | 126 | 66 | 90 | 90 | 60 | 6 | 12200+7/60 | 1110864+3/7 | `9e7d2abeda31de2b` |
| Cortes 7/43.200/86.399/86.400 | 126 | 66 | 90 | 90 | 60 | 6 | 12200+7/60 | 1110864+3/7 | `9e7d2abeda31de2b` |
| Passos de 1 s | 2.592.000 | 66 | 90 | 90 | 60 | 6 | 12200+7/60 | 1110864+3/7 | `9e7d2abeda31de2b` |

O hash é o `hashState` canônico de replay (FNV-1a de 64 bits), não criptográfico. O mês é
sintético e não mede tempo de parede nem memória; a medição de campanhas reais pertence a
VIL-03.
