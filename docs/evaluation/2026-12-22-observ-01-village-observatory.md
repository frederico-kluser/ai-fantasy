# OBSERV-01 — Controle local da vila no navegador

## Resultado

Na [aba Vila](<../engineering/village-observatory.md>), as 15 reaberturas medidas
conservaram a revisão, a data, os quatro totais de idade, o bloco da fundação e o
hash do estado da abertura. O avanço de um ano fechou em 01/01/0002, revisão 6.
Cada percurso teve 365 dias, com quatro cortes de 90 e um de cinco. A ordem das
contagens é crianças, adolescentes, adultos e idosos.

| População | Semente | Revisão 1 | Revisão 6 | Pessoa-dias do grupo fixo |
| --- | --- | --- | --- | --- |
| 100 | 711 | 15 / 10 / 75 / 0 | 14 / 11 / 75 / 0 | 36.500 |
| 200 | 712 | 37 / 13 / 150 / 0 | 36 / 14 / 146 / 4 | 73.000 |
| 300 | 713 | 58 / 17 / 225 / 0 | 54 / 17 / 223 / 6 | 109.500 |

| População | Bloco preservado | Hash da abertura | Hash após um ano |
| --- | --- | --- | --- |
| 100 | `83a13e302b82857c` | `d52efe7cfcf4b99c` | `83b9666546be9db1` |
| 200 | `15ae429c6a14c752` | `fe40257f5bc34839` | `32aa23727c0d4a6e` |
| 300 | `41f51053ef5247c7` | `cb84c1cd73fc0958` | `aa2d53991fcf2c50` |

As entradas usam o [perfil de VIL-01](<2026-12-22-vil-01-village-population.md>),
com palavra alta 70, dois pais por menor e seis vagas por casa. O hash do observatório
inclui vida, relógio e bloco. O código técnico da campanha fica fora do estado lógico.
As chaves pertencem ao desenvolvimento.

## Controles e recuperação

O [teste no navegador](<../../apps/web/e2e/village.spec.ts>) confirmou ausência de
chave no servidor. A rede de inferência permaneceu sem pedidos. O teste reteve a
publicação da revisão 2, mantendo a primeira data em 01/01/0001. Ao solicitar pausa
e liberar a publicação, a data passou a 01/04/0001. O cancelamento durante o lote
seguinte deixou o arquivo em 30/06/0001. Recarregar, reabrir e retomar completou
365 de 365 dias. A revisão só avançou depois do recibo.

Com 300 pessoas, painel pausado e tema escuro, o dia 31/02/0001 gerou um erro
legível. O avanço válido manteve o painel em 01/01/0001 enquanto o relógio mostrou
02/01/0001. A atualização alinhou os dois, preservando a revisão 2. Reabrir a vila
com uma cena ativa preservou o hash da conversa.

Tab percorreu navegação, tema, moradores, semente, detalhes de composição e criação.
Enter criou e reabriu as campanhas. Na abertura em tela estreita, o calendário recebeu
o foco com a última data visível. Tab alcançou o destino. Ao término do primeiro ano,
o campo sugeriu 01/01/0003. As nove capturas de entrada, origem e fim de ano em três
larguras não apresentaram rolagem horizontal. Nenhum erro de página ou tentativa de
chamada externa foi registrado. Leitores de tela e ampliação permanecem no backlog.

## Custo de reabertura

O [protocolo](<../../eval/village/observatory/README.md>) cronometrou a tecla Enter
até a data visível no DOM com `process.hrtime.bigint()`. Cada série teve um
aquecimento e cinco reaberturas do mesmo arquivo local. A tabela dá as durações em
milissegundos e o p95 descritivo pela quinta posição. A leitura da revisão inicial
não adiciona eventos nem pessoa-dias simulados.

| População | Área e tema | Durações ordenadas | Média | p95 |
| --- | --- | --- | --- | --- |
| 100 | 1280 × 860 claro | 79,24 · 79,71 · 79,84 · 80,83 · 180,09 | 99,94 | 180,09 |
| 200 | 320 × 660 claro | 77,70 · 78,90 · 80,94 · 180,17 · 182,67 | 120,07 | 182,67 |
| 300 | 360 × 740 escuro | 179,61 · 179,81 · 182,01 · 182,44 · 183,23 | 181,42 | 183,23 |

O ensaio mediu 1.007 MiB de pico RSS na fila, com mínimo de 6.286 MiB recuperáveis.
As séries incluem o arquivo local em cache, o worker e a renderização em áreas diferentes.
A amostra é de desenvolvimento e não estabelece teto de latência nem desempenho
comparável das populações. A [qualificação de desempenho](<../engineering/village-performance.md>)
exige outros perfis e tentativas independentes.

## Reprodução e limites

Base `cadd5e5b143b74d6cc98f6d744a356b67ddfcab7`. Regras 0.12.0 e presets 0.1.0.
Abertura, vida, calendário, arquivo, protocolo e perfil `FOUNDING_LIFE` na versão 1.
Servidor em modo sintético com armazenamento temporário e chave vazia. A população
permanece fixa. VIL-04 cobre o futuro executor integrado. Se houver divergência,
preservar a revisão e a entrada, suspender o avanço e conferir o primeiro corte
divergente. Reverter a aba por PR mantém intactos os arquivos de campanha.

Mac mini Apple M1, oito núcleos lógicos, 16 GiB, macOS 27.2, Darwin 27.2.0, APFS
em unidade USB, 1.023 GiB livres na leitura posterior. O sistema não informou o
modelo da unidade nem o plano de energia. Sem aviso térmico registrado. Carga média
posterior em 1, 5 e 15 minutos de 44,58, 40,98 e 45,11. Node 24.22.3, um trabalho
por vez, GC padrão e Chromium 161.0.8219.4. A fila recua com menos de 3.584 MiB
recuperáveis e limita a árvore do processo a 2.600 MiB.

```bash
npx vitest run --project web apps/web/src/app/routes.test.ts apps/web/src/App.test.tsx apps/web/src/village --maxWorkers=1
npm run typecheck --workspace @ai-fantasy/web
npx playwright test apps/web/e2e/village.spec.ts --workers=1
```

No Mac, o terceiro comando usou uma cópia temporária da configuração com canal
`chromium` completo, sem repetição e com saída isolada. A primeira rodada vermelha
detectou ausência da rota, dos módulos e do comando de criação. Os controles adicionais
falharam antes das correções de foco, próximo alvo, rótulo de data, cadeia incompleta,
salto de lote, mudança de alvo e reinício indevido do progresso.

Passaram 62 testes focados em seis arquivos, com pico de 562 MiB e mínimo de 6.314 MiB
recuperáveis. Os três cenários de navegador passaram com pico de 1.413 MiB e mínimo
de 6.055 MiB recuperáveis. Tipos, ESLint e Prettier passaram. O Vite manteve um
aviso sobre arquivos minificados acima de 500 kB.

| Artefato | SHA-256 |
| --- | --- |
| Código da aplicação alterado | `9dcf0f6bb4a62651ba0001ee092e7313e88cefe5887126d9523d2aadc2a67111` |
| Teste de navegador | `a797c34f2e98279f6df40181091cb74f07c3190fdeced50dd2e54dc7dbcda058` |
| Coleta externa de telas e tempos | `133da1096e63351614023c6035567c0b49dc8ca18f609e05e329ffa024ce0f88` |
| Seleção do Chromium completo | `13282774bc1b179f25eeac422015316031845a35e33a213a77b7b67ade134eee` |
| Fila de execução | `33edcd1f5800b4eaf518db70aa2c1306ef2532debb2c0e0cfe137d6ab87fd7d0` |

O primeiro digest aplica `sha256sum` à lista de saídas de `sha256sum` por arquivo,
com caminhos relativos à raiz ordenados por `LC_ALL=C`. Inclui `apps/web/src/App.tsx`,
`apps/web/src/app/routes.ts` e a pasta `apps/web/src/village` sem testes.

## Fim do calendário e concorrência entre abas

O controle independente usou um servidor com dados temporários, sem chave e com o modo
de IA simulado. No Chromium completo 161, em 360 × 740, criar 300 moradores com semente
30.412 e abrir a mesma campanha em outra aba. Na primeira, pausar o painel e avançar até
01/01/0051. Conferir que a data do painel continua em 01/01/0001, atualizar o painel e
somar os grupos. Na segunda, ainda na revisão 1, pedir 03/01/0001. A escrita deve falhar
por conflito, mantendo a última data que a própria aba confirmou. Trocar de vila e reabrir
a última campanha deve trazer exatamente o estado da primeira aba.

Nas duas execuções o bloco foi `5209be6db685337a`. A revisão 1 apresentou
56 crianças, 19 adolescentes, 225 adultos e nenhum idoso, com hash `b7cbbd45fc60aa8b`.
Após 203 lotes, a revisão 204 apresentou 60 adultos e 240 idosos. A segunda aba
recebeu o conflito e recuperou a revisão 204 com o mesmo hash `20a6aff7f624dd3e`.
O painel ficou na primeira data até a solicitação de atualização. A contagem se
refere apenas aos fundadores de `FOUNDING_LIFE`. A confirmação de uma campanha com
movimentação, nascimentos e mortes pertence a VIL-05.

A primeira execução encontrou uma instrução para informar uma data posterior ao fim.
O teste de regressão confirmou a presença indevida da ajuda sem o campo. Após a correção,
a página sinalizou o fim dos 50 anos sem solicitar outro destino. Passaram 63 testes
em seis arquivos, tipos, ESLint, Prettier e o build. O controle completo da revisão
corrigida terminou em 21,6 s, com pico de 1.327 MiB e mínimo de 5.999 MiB recuperáveis.
O intervalo inclui navegador, servidor e verificação, sem pretensão de medir o motor.

| Artefato complementar | SHA-256 |
| --- | --- |
| Aplicação após a correção, com a mesma seleção acima | `0738607288d57342dc098d87864f5e8412826b8280e99aad69fc17b8306d731a` |
| Controle externo de duas abas e fim do calendário | `fd70678c36a9f0aaac113b0f00709cfd5e8694963540a9c4f66a7b4b6cc186f5` |

## Regressão no teste de foco em 22/12/2026

O [CI da main](https://github.com/frederico-kluser/ai-fantasy/actions/runs/51148008848) em `27fe05a` encontrou a data confirmada e ainda leu o corpo do documento como elemento ativo. O teste antigo falhou em `VillagePage.test.tsx` na linha 97. A montagem do calendário torna a data visível e o efeito de foco ocorre em seguida. Consultar só a data pode antecipar a leitura do foco.

Plano de controle antes da correção do teste, sem alterar o aplicativo ou seu comportamento.

1. Fazer uma leitura inicial de `document.activeElement` devolver `document.body` logo após confirmar a data. Exigir a falha do teste antigo e a aprovação da observação corrigida quando a leitura real estiver disponível.
2. Impedir o foco durante toda a observação em uma cópia temporária. A expectativa deve falhar.
3. Repetir a chamada de foco na mesma seção e exigir falha de contagem. Confirmar o caminho íntegro após nova interação com o painel.
4. Executar os sete casos da página e os testes da vila com um worker. Preservar a asserção de data e a de identidade da região.

A leitura atrasada foi reproduzida com uma substituição temporária do getter por `vi.spyOn(document, "activeElement", "get").mockReturnValueOnce(document.body)` logo após a confirmação da data. O teste antigo falhou com o mesmo par corpo e seção do CI. O corrigido espera a própria condição de foco, passa com o mesmo atraso e verifica uma única chamada depois de pausar o painel. Em dois controles independentes, substituir o foco por uma função vazia falhou por corpo ativo e executar `calendar.focus()` mais uma vez falhou com duas chamadas. A instrumentação de falha ficou fora da versão íntegra.

Com Node 24 e `npx vitest run --project web apps/web/src/village --maxWorkers=1` passaram os 35 casos, incluindo os sete da página. A leitura mínima de RAM disponível no ensaio íntegro foi 19.161 MiB e o pico amostrado de RSS do grupo ficou em 495 MiB. O ajuste se limita à prova do protótipo mantida pelo CI. A fila nativa continua dependendo de seus próprios recibos.
