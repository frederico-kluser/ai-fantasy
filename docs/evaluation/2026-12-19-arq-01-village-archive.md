# Verificação do arquivo canônico e das projeções da vila

**2026-12-19 · ARQ-01.** Relatório do arquivo canônico de fatos, das cópias
privadas de notícia, dos diagnósticos técnicos separados e das projeções
versionadas. A especificação é
[arquivo da vila](<../engineering/village-archive.md>); o ADR,
[0039](<../architecture/adr/0039-village-archive-and-projections.md>). Nenhum
caso depende de rede, chave, relógio real ou modelo.

## Resultado

O [PR #104](<https://github.com/frederico-kluser/ai-fantasy/pull/104>) entrega
`emptyVillageArchive`, `consolidateArchiveFact`, `recordArchiveNews`,
`recordArchiveDiagnostic`, `projectVillageArchive`, `checkVillageArchive` e
`parseVillageArchive`, os esquemas `villageArchiveSchema` e
`archiveProjectionSchema`, as constantes de versão e o vocabulário fechado,
exportados por `@ai-fantasy/engine`. O teste do ponto de entrada confere a
lista completa da API pública.

Os testes de `packages/engine/src/village/` passam: a suíte tem 114 testes, dos
quais 10 são novos de `archive.test.ts`. Com `src/index.test.ts`, são 117
testes. O `npm run coverage` passou com 4.001 testes em 223 arquivos, 90,42%
de linhas e 79,33% de ramos, e os limiares do motor (85% de linhas e 75% de
ramos) passaram. O `npm run coverage:diff` mediu 63,66% das linhas novas
(375 de 589; mínimo 60%). `npm run lint`, `npm run typecheck` e
`npm run docs:lint` foram executados na mesma árvore.

## Casos pedidos

| Caso pedido | Entrada sintética | Resultado verificado |
| --- | --- | --- |
| Fato sem testemunha | Fato `SALE` com campo de leitura restrita ao arquivista, sem notícia | O fato permanece no arquivo; a projeção do morador fica vazia e a do arquivista lista um fato com o campo autorizado. |
| Mesma causa em dois desfechos | Raiz sem causa e dois fatos de desfecho com a mesma causa e causa de campo | Os dois desfechos citam a raiz, ambos ficam na geração 1 e a raiz permanece igual. |
| Referência circular malformada | Documento externo com dois fatos que se citam e contador denso | `parseVillageArchive` devolve `FUTURE_REFERENCE` com fato 0 e referência 1; a causa futura no redutor também é recusada sem alterar o arquivo. |
| Dez cópias de notícia privada e venda antes da entrega da cláusula | Venda em 100 com `AMOUNT` visível e `TERM` visível em 200; dez cópias em cadeia, de 100 a 109 | Todas as notícias têm a raiz igual ao id da venda e profundidades 0 a 9; a projeção em 150 mostra só `AMOUNT` e não contém `TERM`. Em 200 o vendedor vê `AMOUNT` e `TERM`; a cópia posterior para quem não tem o direito leva só `AMOUNT`. |

## Invariantes verificadas

- **Fechamento de referências.** Ids de causa são estritamente menores, fatos e
  sujeitos de evento estão consolidados, a ocorrência não é posterior e o
  documento canônico ordena participantes, causas, campos, leitores e
  diagnósticos. Um ciclo forjado no documento externo falha como referência
  futura antes do uso.
- **Geração e temporalidade.** A geração sai das causas: zero na raiz e uma
  unidade acima da maior causa nos desfechos. O instante de consolidação não
  pode ser anterior à ocorrência; o corte de leitura usa ocorrência,
  visibilidade e recebimento, não o relógio de arquivo.
- **Direitos por campo.** Leitores são moradores ou o arquivista, ordenados e
  sem repetição; o arquivista só lê quando listado. A projeção omite campos sem
  direito ou fora do corte, usa aliases locais contíguos, anula referências a
  fatos ocultos e não projeta a lista de leitores.
- **Notícia separada do fato.** Ocorrência, percepção, recebimento, versão
  alegada e linhagem ficam em campos próprios. A cópia herda ocorrência,
  percepção e raiz, incrementa a profundidade e não adiciona campo ausente do
  pai; o destinatário sem nenhum campo autorizado recebe `PROHIBITED_COPY`.
- **Origens preservadas.** Origem direta, reconstituída e hipótese de
  apresentação ficam no campo e na versão alegada; a cópia privada conserva a
  classificação ao ser projetada.
- **Diagnósticos técnicos.** Diagnósticos ordenados ficam em coleção própria,
  referenciam apenas fato ou notícia consolidados e não aparecem nos fatos,
  notícias ou projeção.
- **Determinismo e validação externa.** Documento válido faz ida e volta pelo
  esquema; versão desconhecida devolve `UNSUPPORTED_ARCHIVE_VERSION` e forma
  inválida devolve `INVALID_ARCHIVE`. Não há relógio, aleatoriedade, rede ou
  modelo no caminho.

## Critérios de aceite

- **Toda referência aponta para evento já consolidado.** O teste da referência
  circular malformada lê um documento externo e obtém `FUTURE_REFERENCE`; o
  teste do redutor com causa ainda não consolidada obtém o mesmo diagnóstico
  e o arquivo anterior permanece intacto. A ordem canônica e os contadores
  densos são conferidos na leitura do documento.
- **Um observador parcial recebe somente atributos autorizados.** O fato sem
  testemunha só é projetado para o arquivista listado. Na venda, o morador
  parcial vê apenas `AMOUNT` em 150; o vendedor vê `TERM` só em 200; a cópia
  privada e a projeção do morador não contêm `TERM`. Aliases locais e
  referências anuladas impedem vazamento por id, contagem ou causa oculta.
- **Nenhuma referência ao futuro e nenhum dado privado em cópia proibida. Uma
  raiz factual sustenta os dez ecos.** A projeção antes da ocorrência fica
  vazia; as dez notícias compartilham a raiz da venda com profundidades 0 a 9;
  a cópia do vendedor que já carregava a cláusula é filtrada para `AMOUNT` ao
  ir para um leitor sem o direito; um destinatário sem campo autorizado é
  `PROHIBITED_COPY`.

## Limites

O arquivo não persiste nem lê disco, não grava no servidor e não cria rotas; a
gravação, os pontos de restauração e os blocos ficam com ARQ-02/ARQ-03 e o
servidor. Não há regras econômicas, contratos, dívidas, sucessão ou sorteio
neste contrato. O valor de campo é um inteiro opaco, cuja verdade pertence à
regra que o produziu; uma origem `PRESENTATION_HYPOTHESIS` é preservada como
classificação, não promovida a fato por este módulo. A projeção percorre o
arquivo completo e ainda não tem índice incremental; o cabeçalho do fato
acompanha a projeção quando há ao menos um campo autorizado, decisão registrada
na especificação e no PR. Nenhum arquivo de sessão, preset, calendário ou
transação foi alterado.

## Reprodução

```bash
npx vitest run --project engine src/village/archive.test.ts
npx vitest run --project engine src/village src/index.test.ts
npm run coverage
npm run coverage:diff
npm run lint
npm run typecheck
npm run docs:lint
```
