# Arquivo de exemplo dos checkpoints da vila

Este diretório é o exemplo executável de ARQ-02. O contrato é
[pontos de restauração e replay incremental](<../../../docs/engineering/village-checkpoints.md>);
a decisão estrutural é o [ADR 0041](../../../docs/architecture/adr/0041-village-checkpoints.md).
O script [scripts/eval/village-checkpoints.ts](<../../../scripts/eval/village-checkpoints.ts>)
gera e confere os arquivos; o cenário está em
[scripts/eval/village-checkpoints-scenario.ts](<../../../scripts/eval/village-checkpoints-scenario.ts>),
as leituras e as linhas de evidência em
[scripts/eval/village-checkpoints-example.ts](<../../../scripts/eval/village-checkpoints-example.ts>) e o
teste em
[scripts/eval/village-checkpoints.test.ts](<../../../scripts/eval/village-checkpoints.test.ts>).

## Cenário

Uma campanha sintética de id 7 usa o calendário civil de ano 2, contas 1 e 2,
um recurso de capacidade 1 e dois contadores passivos com restos. O log tem
cinco comandos em três páginas:

| Posição | Comando | Efeito observável |
| --- | --- | --- |
| 1 | `ADVANCE` até o dia 15 | Duas intenções iguais no dia 10 criam uma reserva e um sorteio de desempate; a entrada do dia 12 cancela o evento 4; o instantâneo do dia 15 é gravado. |
| 2–3 | `ADVANCE` até o dia 22; `PAUSE true` | O salário, a cobrança e o aniversário do dia 20 fecham; a reserva termina e é liberada; o instantâneo pausado é gravado depois da pausa. |
| 4–5 | `PAUSE false`; `ADVANCE` até o dia 25 | A pausa é retirada e o tempo é projetado até o dia 25; os eventos do dia 30 ficam pendentes. |

Os arquivos são:

| Arquivo | Documento |
| --- | --- |
| [manifest.json](manifest.json) | Manifesto confirmado, com uma referência por página e por instantâneo. |
| [checkpoint-day-15.json](checkpoint-day-15.json) | Instantâneo assinado no fim da página 0 (posição 1). |
| [checkpoint-paused.json](checkpoint-paused.json) | Instantâneo assinado depois da pausa, no fim da página 1 (posição 3). |
| [segments/000.json](segments/000.json), [segments/001.json](segments/001.json), [segments/002.json](segments/002.json) | Páginas de 1, 2 e 2 registros; cada uma tem o intervalo, a página anterior e o digest. |

O manifesto tem raiz `bc379b8ec4d8d1c7` e confirmação `ad80d4b291eeafa3`; os
instantâneos do dia 15 e pausado têm assinaturas `f699dfd6f3384652` e
`f8133c5bfb1ae7b5`. A raiz de origem do log é `8c3baf81ce50b127`.

## Evidência

Saída de `node scripts/eval/village-checkpoints.ts` em 2026-12-19. `records`
é o número de registros reaplicados; `processed`, `effects`, `receipts` e
`draws` são as somas do histórico reaplicado; `nextDraw` é o próximo recibo
de sorteio depois de continuar até os eventos pendentes do dia 30.

| Leitura | Registros | Páginas | Processados | Efeitos | Recibos | Sorteios | Hash | Próximo sorteio | Paridade |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- | --- |
| Integral | 5 | 3 | 6 | 6 | 5 | 1 | `ecb2a3008b050805` | `TIE_BREAK:1:8:2591999:0` | Sim |
| Retomada do dia 15 | 4 | 2 | 3 | 5 | 3 | 0 | `ecb2a3008b050805` | `TIE_BREAK:1:8:2591999:0` | Sim |
| Retomada pausada | 2 | 1 | 0 | 0 | 0 | 0 | `ecb2a3008b050805` | `TIE_BREAK:1:8:2591999:0` | Sim |

A retomada do dia 15 lê somente as páginas 1 e 2; a retomada pausada lê
somente a página 2. As duas convergem para o mesmo estado, hash, livro de
sorteios e próximo despertar da leitura integral. A cópia truncada e a cópia
com versão alterada são exercitadas pelos testes do motor; o exemplo não
guarda arquivos corrompidos.

## Reproduzir

```bash
node scripts/eval/village-checkpoints.ts
node scripts/eval/village-checkpoints.ts --write
npx vitest run --project scripts scripts/eval/village-checkpoints.test.ts
npx vitest run --project engine src/village/checkpoint.test.ts
```

O primeiro comando também falha se os arquivos publicados estiverem ausentes
ou diferentes do cenário; `--write` regrava os JSON com a formatação do
Prettier. O hash é FNV-1a de 64 bits do texto canônico, não uma prova
criptográfica. O cenário é sintético e não mede tempo de parede, memória ou
campanhas reais; não há rede, chave, relógio ou modelo.
