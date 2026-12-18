# Controle de independência da narração

Pré-registro de BASE-05 (2026-12-18). O [manifesto](<manifest.json>) fixa os casos, as
entradas, as sementes, as versões, os controles e as métricas antes da coleta. Os casos
reutilizam a gravação manual congelada em
[`packages/engine/test/replay/fixtures/three-characters.session.jsonl`](<../../packages/engine/test/replay/fixtures/three-characters.session.jsonl>)
e a cena com continuação `05-tres-dias-fora` de `eval/scenes/` e `eval/golden/`; nenhum
artefato publicado é reescrito.

A especificação, o mapa de importações e entradas, a comparação única de saída e volta e os
limites estão em
[independência da narração](<../../docs/engineering/independence-control.md>). O controle é
executado por:

```text
npx vitest run --project scripts scripts/eval/independence.test.ts
```

O mesmo controle deverá ser repetido com a campanha da vila em VIL-05 e com a reconstrução
em RET-05, usando o mesmo manifesto de comparação de hashes, agenda lógica e próximo
sorteio. Nenhum comando chama modelo, lê chave ou depende de rede.
