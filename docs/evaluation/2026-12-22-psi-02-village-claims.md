# PSI-02 — revisão de alegações e retratação privada de E1

## Caso e procedimento

A [regra](<../engineering/village-claims.md>) e o
[ADR 0052](<../architecture/adr/0052-village-private-claims.md>) foram
exercitados na revisão de PSI-02 sobre `7539ed6`. O perfil de pagamento roda
com Node 24, sem IA, rede, sorteio ou relógio real no motor. O arquivo de
ARQ-01, as impressões, as anotações de alegação e as projeções usam os
respectivos formatos v1. A regra usa votos por origem reconhecida.

O [cenário reproduzível](<../../eval/village/claims/README.md>) registra
o pagamento de 7 em 1.295.999 s, no fim do dia 15. B recebe dez cópias da
versão 1 e C recebe uma. A variante entrega uma retratação a B em
1.296.000 s. O controle termina no mesmo segundo, sem essa entrega.
A retomada começa pelo arquivo e pelos dois documentos de anotações
gravados em JSON. O motor valida novamente os recibos. O cenário recompõe
o alvo a partir das entregas de B e reaplica o sufixo.

## Resultados observados

| Entrada | Esperado | Observado |
| --- | --- | --- |
| Dez relatos da mesma origem | Um voto | Uma raiz e 5.200 pontos para B. |
| Controle sem retratação | B e C mantêm o apoio | Ambos aceitaram a versão 1. |
| Retratação entregue só a B | Só B perde o apoio | B ficou em dúvida e C conservou a versão 1. O hash de C e os fatos permaneceram iguais aos do controle. |
| Retomada do dia 15 | Mesmo alvo e mesma decisão | O alvo recuperado foi o recibo 1 de B. A leitura final coincidiu. |
| Volta A → B → C → A | Preservar a testemunha | C atribuiu o relato a A, com 4.160 pontos. A conservou apenas a própria observação de 10.000 pontos. |
| Dez versões sucessivas da mesma fonte | Evitar o retorno de uma versão superada | A décima obteve 5.200 pontos. Depois da retirada não restou apoio. |
| Duas fontes contrárias | Dúvida no empate e com margem inferior a 1.000 | 5.200 contra 5.200 devolveu `TIE`. 6.000 contra 5.200 devolveu `NARROW_LEAD`. |
| Mudança de autor oculto, intenção e número de raízes reais | Mesmas pistas, mesmo resultado | As projeções privadas foram idênticas entre rumor, mentira e equívoco, inclusive com duas raízes ocultas. |

| Estado comparado | Hash canônico |
| --- | --- |
| Prefixo no dia 15, antes e depois da restauração | `f61c1f604f9aff82` |
| Controle dos dois irmãos no corte final | `fddb1ca245f9a7d7` |
| Com retratação, execução contínua e retomada | `c0bbe7a48296ad65` |

As duas condições terminaram no corte previsto. As verificações dos
prefixos e dos resultados finais coincidiram, sem intervalo de divergência.

## Ciclo e custo medido

O primeiro vermelho detectou o módulo e a função pública ausentes.
Com a interface mínima, 14 dos 21 testes falharam. Os 37 testes com
PSI-01 passaram após a implementação. O teste adicional de dez versões
expôs o retorno da nona após a retirada da décima. O índice passou a
registrar o instante de substituição. O teste da retomada completa também
falhou antes de o ensaio recompor o alvo a partir do documento salvo.

No Mac mini, com um worker, as duas primeiras execuções verdes dos 40 testes
em cinco arquivos levaram 4,78 s e 5,23 s no Vitest, com picos de 422 e
407 MiB no monitor externo. A segunda incluiu a restauração dos três
documentos. A média foi 5,005 s e o p95 empírico por posto superior foi
5,23 s. O processo do ensaio completo levou 1,1 s com pico de 122 MiB,
incluindo a inicialização. O ESLint dos dez arquivos TypeScript terminou
sem avisos. As três configurações do motor passaram no TypeScript.

## Retratação na conversa do mês de LAR-07

O [teste cruzado](<../../scripts/eval/village-claims-speech.test.ts>) partiu
da revisão `0440365`, com o [ensaio mensal](<2026-12-22-lar-07-first-month.md>)
de `25d8bf9`. As duas execuções usam salário pontual, a fila de eventos,
restauração do dia 15 e as sementes 11 e 23. A única intervenção é entregar
ou omitir a segunda fala na reunião 2025. A prova anterior dos dez ecos
continua a tratar do pagamento em um arquivo separado.

Em cada execução, `monthSpeechArchive` usa a mesma fundação e a agenda
restaurada de `runMonth`. Conferimos os recibos da conversa contra os do
arquivo, incluindo ocorrência, destinatário, instante e perspectiva.
A pessoa 1 ouve duas declarações diretamente na variante. Os recibos 1
e 3 apontam a fatos `SPEECH` sem relator intermediário. A observação
direta comprova a emissão da fala. A briga continua sendo um episódio
relatado para quem a ouviu na praça.

No índice v1, o recibo 1 sustenta a proposição local 2025 sobre a negação
da briga como `REPORT`. O recibo 3 retira esse apoio com `RETRACT` e
`target: 1`. Ambos têm pista `UNKNOWN`, confiança zero e a mesma anotação
técnica `RUMOR`. A preparação usa a ordem dos recibos do ouvinte. A verdade
da briga, o autor interno e o diagnóstico da intenção ficam fora da decisão.

O teste inicial com o arquivo real e o índice sem anotações respondeu
`null` antes da retratação. O esperado era a versão 1. Essa falha verifica
que a leitura precisa de um relato vinculado à cópia pessoal.

| Corte | Esperado | Observado |
| --- | --- | --- |
| Antes da segunda fala | O mesmo início da conversa | A restauração do mês coincidiu até a intervenção. O prefixo da cena foi `a7145927721f5bf2`. A primeira ocorrência e os dois primeiros recibos ficaram intactos. |
| Recibo 1 em 1.333.800 s | Relato sem origem reconhecida | As duas leituras da pessoa 1 em 1.333.814 s foram idênticas e aceitaram a versão 1. |
| Controle em 1.333.815 s | Preservar o apoio | Um relato deu 6.498 pontos, com origem e informante nulos. |
| Recibo 3 em 1.333.815 s | Retirar somente o apoio à negação | A pessoa 1 ficou em dúvida com `NO_EVIDENCE`, sem alternativa aceita. A retirada não atribuiu autoria da briga. |
| Outros moradores | Preservar o acesso anterior | Só 0 e 1 receberam as falas. A pessoa 2 e os moradores 4, 5, 6 e 7 do segundo domicílio não receberam nenhuma. Apenas a leitura de 1 mudou. |

Na fila do Mac mini, o teste cruzado e os dois testes originais do
pagamento passaram em 3,35 s, 3,69 s e 4,57 s no Vitest, com picos de
403, 460 e 413 MiB. A segunda execução comparou também todos os campos da
evidência privada. Na terceira, a preparação foi separada das asserções
para manter o teste sem condicionais. Nessas três medições, a média foi
3,87 s e o p95 por posto superior foi 4,57 s. Não houve divergência de recibos entre o arquivo e
a cena. As leituras privadas dos dois ramos coincidiram até 1.333.814 s
e diferiram no segundo 1.333.815, como previsto.

| Artefato | SHA-256 |
| --- | --- |
| [Preparação da conversa](<../../scripts/eval/village-claims-speech.ts>) | `ab0fb831b954b41ab423e3fa4cd290637748a258c43d9414f91e8706ba7f6680` |
| Teste final da conversa | `a36e6db48dad81bd19722496aa8ee3ae468a2568f9e1ce19e5cead25571f7425` |
| Executor da fila | `8a883d216de44f360e23fb638e2a51413bace448cb7e675ab93b7e4763067d15` |

## Reprodução e limites

Execute na raiz do projeto com dependências instaladas.

```bash
npx vitest run --project engine --project scripts src/village/claims.test.ts src/index.test.ts scripts/eval/village-claims.test.ts src/village/episodes.test.ts scripts/eval/village-episodes.test.ts --maxWorkers=1
npx vitest run --project scripts scripts/eval/village-claims-speech.test.ts scripts/eval/village-claims.test.ts --maxWorkers=1
node scripts/eval/village-claims.ts
npm run typecheck --workspace @ai-fantasy/engine
```

As duas amostras da suíte original descrevem verificações focadas. A leitura
cruzada verifica a proposição da negação no par restaurado de LAR-07.
A matriz completa de rotina e orçamento permanece no ensaio mensal.
A calibração é sintética. O agrupamento conservador pode subestimar apoio
independente sem origem reconhecível. Para reverter, retire o índice e a
API derivados e preserve os documentos e o arquivo da última revisão válida.
