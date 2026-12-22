# Encontros locais embutidos no tempo da vila

Este diretório guarda o caso reproduzível de LAR-03. O contrato é
[encontros locais](<../../../docs/engineering/village-encounters.md>); a
decisão estrutural é o
[ADR 0046](<../../../docs/architecture/adr/0046-village-local-encounters.md>).
O caso parte da [fundação de duas famílias](<../foundation/README.md>), dos
presets padrão do motor e da agenda individual de
[visitas da vila](<../visits/README.md>).

## O que o caso observa

- **Terceiro entra após sussurro.** Os residentes 0 e 1 estão na atenção de um
  encontro na praça; o residente 2 chega ao segundo 6. O sussurro do residente
  0 tem como único ouvinte o residente 1, com três ticks pendentes e próximo
  ponto em 25.215 s. A chegada é registrada em 25.206 s; a projeção do entrante
  não contém o sussurro, enquanto a do ouvinte contém, e a projeção em 25.206 s
  o mostra apenas entre os observadores.
- **Interrupção por urgência.** Uma fala de 15 s (três ticks) começa no
  residente 0. A urgência em 25.207 s chega no segundo tick (25.205–25.210 s):
  o primeiro tick é executado, os dois restantes são cancelados, o resto
  corporal é 2 s, o estado da cena é o do primeiro tick e o fato do ato
  permanece com os ouvintes da emissão.
- **Chegada às 6 s e urgência e cobrança às 7 s.** Os três eventos entram na
  ordem canônica `(instante, id)` mesmo quando o chamador os passa invertidos.
  A chegada, a urgência e a cobrança são aplicadas uma vez; repetir a mesma
  lista devolve `IDLE` sem novo fato. A cobrança vira um `PAYMENT` em 25.207 s.
- **Nove pessoas em um local.** Com os residentes 0 a 8 no quadrado, a reunião
  de 0 a 7 tem o residente 8 como observador visível; a reunião de 0 a 8 tem o
  residente 8 no transbordo visível do elenco. Os dois grupos preservam a
  atenção inteira, a agenda e os nove presentes. O residente 8 ainda atende a
  uma segunda reunião no mesmo intervalo, sem ouvir a primeira por retroação.
- **Paridade com o passo antigo.** Sem eventos externos, três decisões do
  encontro produzem os mesmos eventos, os mesmos sorteios e o mesmo estado da
  cena que `step` do motor de conversa.
- **Prazo externo.** A vila avança até 25.207 s com uma entrada de agenda em
  25.207 s e um choque de −7 na conta 1. O avanço fecha o instante uma vez, o
  evento é processado uma vez, o recibo é emitido uma vez e o saldo cai de 20
  para 13, enquanto o encontro local está interrompido no mesmo instante. A
  duração local não é somada ao relógio da vila.

## Executar

```bash
node scripts/eval/village-encounters.ts
npx vitest run --project scripts scripts/eval/village-encounters.test.ts
npx vitest run --project engine src/village/encounter.test.ts src/index.test.ts
```

O script lê o JSON da fundação pelo esquema público do motor, cria a cena local
pelos presets padrão e imprime a observação em JSON. Nenhum passo usa rede,
chave, relógio real ou modelo.
