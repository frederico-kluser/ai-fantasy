# Referência legada de conversa

Congelamento da modalidade de conversa do Hermeneutic Core `0.12.0`, com presets `0.1.0`,
[manifesto](<manifest.json>), recibos em `receipts/` e fixtures de apoio em `fixtures/`. A
especificação, o roteiro de conferência e os limites estão em
[referência legada de conversa](<../../docs/engineering/legacy-reference.md>).

## Conteúdo

- `manifest.json` — inventário de 53 arquivos com `sha256`, formatos, versões, sementes e
  classificação entre controles determinísticos e métricas exploratórias; também fixa a
  tolerância por versão, os oito fluxos e os cinco casos.
- `receipts/` — recibos congelados por caso: comandos tipados, tick depois de cada comando,
  hashes por passo, hash final, cópias privadas, compromissos e os oito fluxos (inicial e final).
- `fixtures/` — gravações novas de `secret-parts`, `retraction` e `promise`, além da fixture de
  `0.2.0` preservada de `e0613db`; a fixture manual continua em
  `packages/engine/test/replay/fixtures/three-characters.session.jsonl`.

## Conferir

```text
npm run eval:legacy
npx vitest run --project scripts scripts/eval/legacy.test.ts
```

O verificador não escreve no arquivo de origem, não usa rede e não chama modelo. Versão de motor,
presets ou formato fora da referência produz diagnóstico (`ENGINE_VERSION`, `PRESETS_VERSION` ou
`FORMAT_VERSION`) antes de qualquer alteração; divergência de hash para no primeiro passo e
informa o esperado e o observado. Para regravar uma versão nova, crie caso, versão e recibo
próprios; não sobrescreva os arquivos congelados.
