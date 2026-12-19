# Visitas, presença e encontros locais

Este diretório guarda o caso reproduzível de LAR-02. O contrato é
[visitas da vila](<../../../docs/engineering/village-visits.md>); a decisão
estrutural é o
[ADR 0042](<../../../docs/architecture/adr/0042-village-visits-and-local-encounters.md>).
O caso parte da
[fundação de duas famílias](<../foundation/README.md>) e exercita os três casos
do prompt, a interseção comum de tempo e lugar e a determinismo da agenda.

## O que o caso observa

- **Porta fechada.** O residente 5 conhece a oferta de trabalho da oficina,
  mas não está na lista de entrada; planejar uma visita devolve `ENTRY_DENIED`
  e nenhuma estadia entra na agenda.
- **Compromissos coincidentes.** O residente 0 já trabalha na oficina; uma
  segunda estadia sobreposta de lazer na praça devolve `AGENDA_CONFLICT`.
- **Saída da oficina antes do segredo.** Os residentes 0, 4 e 5 trabalham na
  oficina; o 0 sai às 30.000 s com 600 s de indisponibilidade e chega em casa
  às 30.600 s. Um encontro anterior às 22.000 s é visto por 0, 4 e 5; o
  segredo às 31.000 s é visto apenas por 4 e 5. A projeção de 0 não contém o
  fato do segredo, e a presença dele é nula durante todo o trânsito.
- **Interseção comum de lugar.** Casa, oficina e praça formam um ciclo de
  acessos: cada dupla tem um lugar comum e o trio 0, 1 e 2 não tem nenhum
  (`NO_COMMON_PLACE`).
- **Interseção comum de tempo.** Três estadias na praça se sobrepõem duas a
  duas, mas nunca as três; o encontro do trio devolve `NOT_PRESENT` e a dupla
  continua válida.
- **Determinismo e validade externa.** Planejar o mesmo dia em ordens opostas
  produz o mesmo estado, o mesmo índice de presença e o mesmo JSON; o estado
  conflui pelo esquema estrito e pelo `parseVillageVisits`.

## Executar

```bash
node scripts/eval/village-visits.ts
npx vitest run --project scripts scripts/eval/village-visits.test.ts
npx vitest run --project engine src/village/visits.test.ts
```

O script lê o JSON da fundação pelo esquema público do motor e imprime a
observação em JSON. Nenhum passo usa rede, chave, relógio real ou modelo.
