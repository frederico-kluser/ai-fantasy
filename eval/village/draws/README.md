# Vetores de referência dos sorteios da vila

O arquivo [reference.json](<reference.json>) fixa o sorteio endereçado de TEM-02:
os vetores conhecidos do gerador por contador Philox4x32-10 e os recibos de
alguns sorteios de referência. A especificação está em
[sorteios endereçados](<../../../docs/engineering/village-draws.md>).

Os vetores de Philox marcados **Random123 KAT** reproduzem
`tests/kat_vectors` de [DEShawResearch/random123](https://github.com/DEShawResearch/random123).
Os demais vetores e os sorteios foram conferidos por
[scripts/eval/village-draws-oracle.ts](<../../../scripts/eval/village-draws-oracle.ts>),
uma implementação independente com `BigInt`, e comparados com o motor no
[teste de referência](<../../../scripts/eval/village-draws.test.ts>).

## Reproduzir

```bash
npx vitest run scripts/eval/village-draws.test.ts
npx vitest run packages/engine/src/village
```

O teste de referência confere os vetores publicados, 4.096 casos de Philox e
1.024 sorteios gerados de forma determinística contra o oráculo. Nenhum caso
depende de rede, relógio, chave ou modelo.

## Formato

- `format` — `village-draws-reference-v1`.
- `philox` — `counter` (quatro palavras u32), `key` (duas palavras u32),
  `output` (quatro palavras u32) e, nos vetores publicados, a primeira palavra
  em hexadecimal.
- `draws` — chave de campanha, endereço, especificação (faixa uniforme ou pesos),
  limite de rejeição e o resultado esperado, com o recibo completo quando há
  aceitação.
- Os campos do endereço estão em ordem fixa e as palavras do contador também:
  a versão, a tentativa, a posição e o domínio; a causa e o propósito; a
  entidade; o instante. Um valor que não caiba é recusado, nunca truncado.
