# Fundação de duas famílias

Este diretório guarda o caso reproduzível de LAR-01. O contrato é a
[fundação da vila](<../../../docs/engineering/village-foundation.md>); a
decisão estrutural, o
[ADR 0040](<../../../docs/architecture/adr/0040-village-foundation-and-households.md>).

O arquivo [two-families.json](<two-families.json>) é o documento canônico
`VillageFoundation`: calendário de referência, registro de identidades de
TEM-01, duas famílias em dois domicílios, três casas (uma vazia), uma oficina,
uma praça, parentesco, residências, propriedade, entrada, ofertas,
conhecimento e ocupação inicial. Nenhum nome, descrição ou outro texto de
apresentação entra no estado; os números abaixo servem só à leitura deste
documento.

## Pessoas e vínculos

| Residente | Leitura sintética | Residência | Propriedade | Presença no instante 0 |
| --- | --- | --- | --- | --- |
| 0 | adulto responsável pela família A | domicílio 0 (casa 0) | casa 0 | casa 0 até 21.600 |
| 1 | parceiro sem imóvel próprio | domicílio 0 (casa 0) | nenhuma | casa 0 até 21.600 |
| 2 | filho da família A | domicílio 0 (casa 0) | nenhuma | casa 0 até 25.200 |
| 3 | parente conhecido ausente | domicílio 0 (casa 0) | nenhuma | ausente |
| 4 | adulto responsável pela família B | domicílio 1 (casa 1) | casa 1 e oficina 3 | casa 1 até 21.600 |
| 5 | parceiro sem imóvel próprio | domicílio 1 (casa 1) | nenhuma | casa 1 até 21.600 |
| 6 | filho da família B | domicílio 1 (casa 1) | nenhuma | casa 1 até 25.200 |
| 7 | parente conhecido ausente | domicílio 1 (casa 1) | nenhuma | ausente |

- **Parentesco.** 0 e 1 são genitores de 2; 3 é genitor de 0; 4 e 5 são
  genitores de 6; 7 é genitor de 4. O grafo é acíclico.
- **Domicílios e residência.** Cada domicílio tem quatro residentes e uma casa
  de capacidade 5. Os residentes 1 e 5 não possuem nenhum lugar.
- **Casa vazia.** O lugar 2 é uma casa de capacidade 2, sem domicílio, sem
  ocupação, sem ninguém na lista de entrada e com a oferta de abrigo conhecida
  por ninguém.
- **Oficina.** O lugar 3 é a oficina, de capacidade 2: entrada permitida para
  0 e 4; oferta `WORK` conhecida por 0, 4 e 5. O residente 5 conhece a oferta
  sem poder entrar.
- **Praça.** O lugar 4 é a praça pública, de capacidade 12, com todos os oito
  residentes na lista de entrada. `LEISURE` é conhecida por 0, 1, 4 e 5;
  `MEET`, por todos.
- **Presença.** Só a ocupação ativa no instante 0 é declarada; os residentes 3
  e 7 são conhecidos ausentes e mantêm id, parentesco, residência e
  conhecimento das ofertas.

## Executar

```bash
node scripts/eval/village-foundation.ts
npx vitest run --project scripts scripts/eval/village-foundation.test.ts
npx vitest run --project engine src/village/foundation.test.ts
```

O script lê o JSON pelo esquema público do motor e imprime a observação:
oito residentes, dois domicílios, cinco lugares, seis vínculos de parentesco,
oito residências e três propriedades; o residente 1 sem imóvel próprio; a casa
2 vazia e inacessível; os ausentes 3 e 7; a oficina com conhecimento sem
entrada; a ocupação do residente 2 terminando em 25.200 (ausente no próprio
instante de término); e a mudança do residente 3 do domicílio 0 para o
domicílio 1 preservando o registro de identidades. Nenhum passo usa rede,
chave, relógio real ou modelo.
