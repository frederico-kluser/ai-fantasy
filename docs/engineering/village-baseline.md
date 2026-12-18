# Linha de base reproduzível da vila

> **BASE-01 · 2026-12-18.** Identifica a referência da modalidade de conversa e fixa o que uma
> comparação futura deve congelar para ser reproduzível. O contrato observável está em
> [contrato da vila](<../architecture/village.md>). Este documento não mede a vila nem produz
> resultados novos: ele separa o simulador que já existe da vila e preserva a referência que
> servirá de controle.

## 1. Referência existente

A referência desta rodada é a linha `main` em `1c1a951` (2026-12-18), com o Hermeneutic Core
`0.12.0`, os presets `0.1.0` e os contratos listados na [ordem de leitura](<../../AGENTS.md#4-ordem-de-leitura-obrigatória>).
Os artefatos abaixo são dados publicados; nenhum deles é reescrito por BASE-01.

| Referência | Identidade e local | O que fixa | Limite |
| --- | --- | --- | --- |
| Núcleo de conversa | `ENGINE_VERSION = 0.12.0`, `PRESETS_VERSION = 0.1.0` em `packages/engine/src/` | Estado, eventos, sorteios e replay da fatia; especificação em [modelo de simulação](<../architecture/simulation-model.md>) v1.13. | Não cobre calendário persistente, vida entre encontros nem escala de vila. |
| Manifesto da referência de conversa | [`eval/legacy/manifest.json`](<../../eval/legacy/manifest.json>), recibos e fixtures | Formatos, versões, hashes, sementes, oito fluxos, casos e leitores congelados; especificação em [referência legada](<legacy-reference.md>). | Congela o acervo e a recusa de versão; não transforma a conversa em vila nem substitui a rubrica humana. |
| Cenas douradas | `eval/scenes/` (20 roteiros) e `eval/golden/` (20 gravações) | Entradas, versões, hashes e eventos simbólicos das cenas. | Dependem das versões gravadas; não são oráculo de naturalidade. |
| Execução sem rede das cenas | `npm run eval:fake` e os testes de `scripts/eval` | Replay das vinte cenas com IA falsa, sem chave e sem rede. | Usa respostas falsas ou gravações; não chama modelo real. |
| Coortes sociais | `eval/social/observations/composed-2026-12-17.json` e [relatório](<../evaluation/2026-12-17-composed-social-cohorts.md>) | 800 execuções e 900 fatias por versão, 400 pares, zero divergências de replay e zero inferências. | Mede o motor de conversa da rodada, não uma vila de 50 anos. |
| Perfil e sessões longas | [coortes](<../evaluation/2026-12-17-composed-social-cohorts.md>) e `eval/social/observations/2026-12-17-benchmark.json` | Medianas por passo, p95, heap, log e rastro; fatia de 600 passos com oito NPCs e log de 49,25 MB. | Medição de máquina e perfil da rodada; servidor grava no máximo 32 MiB por padrão. |
| Avaliação humana | [relatório de 17/12](<../evaluation/2026-12-17.md#validação-humana>) | Registra o que foi medido e o que continua pendente. | A rubrica humana permanece pendente; nenhuma simulação simbólica a substitui. |

Os números citados são evidência do que foi executado, não promessa para a vila. Em particular,
o passo de oito presentes em 16 ms, os 32 MiB de transporte e a duração de uma fatia não são
orçamento de cinquenta anos. O protocolo de medição e orçamento está em
[village-performance](<village-performance.md>) (BASE-03); BASE-04 escolhe as
[hipóteses históricas](<historical-validation.md>); BASE-02 congela o manifesto e os leitores da
referência; BASE-05 fixa a fronteira da inferência e a assinatura de hashes, agenda lógica e
próximo sorteio em [independência da narração](<independence-control.md>). Este documento não
antecipa nenhum desses entregáveis.

## 2. Contrato de comparação

Uma comparação reproduzível registra, no mínimo: tarefa, revisão, versões de regras, presets,
esquema e calendário, perfil, sementes, cenário ou fundação, relógio simulado, hashes inicial e
final, custo observado, causa de término, primeira divergência e como repetir. A entrada, o
esperado e o observado de cada caso ficam no artefato de execução; relatos de comparação não
alteram campanhas publicadas.

| Comparação | O que congela | Igualdade exigida | O que pode diferir | Base no contrato |
| --- | --- | --- | --- | --- |
| Replay da conversa existente | Sessão, registro, versões, sementes e entradas; ouro das cenas. | Estado, hash, eventos, sorteios e recibos na mesma versão. | Texto de apresentação quando regerado; o replay usa o que foi gravado. | [modelo de simulação](<../architecture/simulation-model.md>), §15; `npm run eval:fake`. |
| Encontro da vila projetado contra o `step` legado | Os mesmos participantes, cena, setup, sementes e draws, sem evento externo. | Estado simbólico projetado, eventos, sorteios e hashes ao fim de cada ato. | Apresentação e a leitura; não é identidade entre campanhas inteiras. | LAR-03 e [R04](<../studies/AI-Fantasy-Pesquisa.md#r04--como-avançar-o-tempo-e-resolver-disputas>); futuro controle de projeção. |
| Trajetória da vila com entradas fixadas | Fundação, versões, sementes, entradas fixadas, comandos e escolhas confirmadas. | Estado canônico, hash, agenda, próximo sorteio, fatos, direitos, saldos, recibos e diário de fronteira. | Nada no estado; apresentação e relato ficam fora. | [village](<../architecture/village.md>) §8.2 e §8.5. |
| Reconstrução da vila com escolhas livres | Corte inicial, fatos e totais fixados, âncoras, restrições, versão e orçamento. | Suporte, massas condicionadas, invariantes e recibos; depois de aceita, a história escolhida. | A história escolhida entre as válidas; relato e forma. | [village](<../architecture/village.md>) §8.3 e §8.5. |
| Leitura por observador | Campanha, ramo, revisão, corte, perspectiva, autorização e rubrica. | Fatos, fontes, atribuições e lacunas permitidos; estado do mundo inalterado. | Prosa, estilo e continuação narrativa. | [village](<../architecture/village.md>) §6 e §8.4. |

Uma comparação só é válida na mesma combinação de versões; versão desconhecida ou divergente é
diagnóstico, nunca leitura permissiva. A primeira diferença é registrada com seu passo, instante
ou chave causal e o caso de regressão correspondente. Comparar narrativas nunca substitui a
comparação de estado, agenda e próximo sorteio.

## 3. O que fica congelado e o que pode mudar

- **Congelado:** o comportamento e os leitores da modalidade de conversa descritos no §1, as
  cenas, os arquivos de ouro, as coortes, os relatórios de 17/12 e a rubrica humana pendente. Alterar o
  comportamento legado por uma tarefa da vila exige versão nova, novo artefato e controle
  explícito; não é ajuste silencioso.
- **Preservado sem alteração:** campanhas, sessões e formatos já publicados. Abrir formato de
  versão desconhecida recusa antes de alterar o original; a restauração ocorre em cópia.
- **Permitido:** acrescentar contratos, formatos e artefatos novos da vila, desde que versionados
  e identificados como modalidade `vila`; atualizar documentos e controles por PR próprio; melhorar
  o narrador ou a leitura desde que o estado, a agenda e o próximo sorteio permaneçam iguais.
- **Não permitido:** mudar regra do motor legado sem ADR e versão; reescrever ouro ou coorte
  publicada; migrar campanha antiga para um formato novo; usar o resultado de uma leitura ou de
  um modelo como referência de reprodução.

O manifesto executável da referência de conversa, com seus comandos e leitores congelados, está
em [`eval/legacy/manifest.json`](<../../eval/legacy/manifest.json>) e é conferido por
`npm run eval:legacy`; a especificação e o roteiro de conferência estão em
[referência legada](<legacy-reference.md>). O `npm run eval:fake` continua sendo o controle das
cenas douradas.

## 4. Limites da referência

- A rubrica humana do simulador de conversa continua pendente; os números e relatos de 17/12
  não a substituem.
- As medições foram feitas no motor `0.12.0` e no perfil da rodada. Uma máquina ou rodada de
  execução diferente observa outro custo; o número não vira contrato de desempenho.
- A vila não está implementada. Não há, nesta linha de base, distribuição de histórias, custo de
  cinquenta anos nem taxa de reconstrução da vila; comparar esses valores agora seria inventar
  resultado.
- A referência de conversa não demonstra que um agregado regional tem uma história conjunta, nem
  que um passado oculto é identificável por totais. Esses limites são os de
  [R14](<../studies/AI-Fantasy-Pesquisa.md#r14--é-possível-voltar-dez-anos-depois-e-descobrir-o-que-cada-pessoa-fez>)
  e [R15](<../studies/AI-Fantasy-Pesquisa.md#r15--o-que-cada-narrador-pode-saber>).

## 5. Reversão

Este documento só fixa referências; não migra dados, não altera código e não congela campanhas
novas. Reverter o PR de BASE-01 restaura os documentos anteriores e mantém intactos o motor, os
artefatos de `eval/` e as campanhas publicadas. A primeira comparação que use uma regra diferente
das versões aqui identificadas deve abrir controle, versão e caso novo antes de concluir.
