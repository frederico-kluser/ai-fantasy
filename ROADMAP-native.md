# ROADMAP — Hermeneutic Core em Rust e GPU

**O produto é uma biblioteca Rust nativa que gera um Mundo Base na GPU.** Quem a usa escolhe uma semente, cria uma história, consulta o que aconteceu e continua a simulação a partir de uma revisão salva. O criador do próximo produto escolhe como apresentar esses dados.

**Registro da pausa de 31/12/2026** · [Dependências](#dependências-técnicas) · [Dívidas e PRs](<docs/planning/technical-debt.md>) · [Fila de aceite](#dag) · [Qualificação por plataforma](<docs/engineering/multiplatform-qualification.md>)

## Estado do desenvolvimento

**Retomada pelo [DAG de sociedade](<ROADMAP.md#dag>).** A [auditoria de VRM-08](<docs/evaluation/2026-12-31-vrm-08-gpu.md>) elevou o total a 16 fichas concluídas e encerrou as pendências de memória no Apple M1. DET-01 aparece disponível apenas na sequência histórica. A próxima etapa do DAG ativo é RIT-01. A [tabela de recibos](#dag) incorpora os aceites posteriores. Os números e a fila descritos abaixo registram a situação na pausa.

O [#197](https://github.com/frederico-kluser/ai-fantasy/pull/197) concluiu VRM-02 e o [#199](https://github.com/frederico-kluser/ai-fantasy/pull/199) concluiu VRM-03 no Apple M1. O [#198](https://github.com/frederico-kluser/ai-fantasy/pull/198) demonstrou a [criação e continuação de uma vila por regras e cálculos](<docs/evaluation/2026-12-31-metal-village.md>) com 300 moradores e 75 lares durante 365 dias. O arquivo retomado no dia 181 coincidiu byte a byte com o ano direto.

A [instrumentação das transferências](<docs/engineering/native-metal-arenas.md#matriz-de-quitação-de-vrm-04-no-m1>) cobre dois formatos de teste, com 1 e 257 linhas. A pausa interrompeu a preparação da prova física de VRM-04 antes da coleta. A ficha mantém a conferência funcional anterior e continua sem recibo físico.

**11 das 136 fichas estão concluídas. Quatro passaram pela conferência funcional e aguardam prova física. A VRM-08 está bloqueada. As 120 seguintes aguardam.** A contagem considera as fichas da [fila formal](#dag). As comparações e os pilotos abaixo fornecem casos de teste para várias delas.

| Situação | Fichas | O que já existe | O que falta |
| --- | ---: | --- | --- |
| Concluídas | 11 | [RIG-01 a RIG-08](#rig) têm recibos integrados. [VRM-01](<docs/evaluation/2026-12-30-vrm-01-gpu.md>) mediu o custo de memória em 42 cargas no M1. [VRM-02](<docs/evaluation/2026-12-31-vrm-02-gpu.md>) reutilizou três páginas por processo em séries de 10 mil passos com blocos de 64, 128 e 256. [VRM-03](<docs/evaluation/2026-12-31-vrm-03-gpu.md>) recusou as referências vencidas nas duas posições recicladas e aposentou ambas ao esgotar as gerações. | Manter os controles cumulativos nas etapas seguintes. |
| Conferidas e pendentes de aceite | 4 | [VRM-04](<docs/evaluation/2026-12-30-vrm-04-sim.md>) preservou os leitores, [VRM-05](<docs/evaluation/2026-12-30-vrm-05-sim.md>) publicou revisões inteiras, [VRM-06](<docs/evaluation/2026-12-30-vrm-06-sim.md>) impediu emissões parciais e [VRM-07](<docs/evaluation/2026-12-30-vrm-07-sim.md>) manteve a última revisão confirmada sob pressão. | Medir e anexar os recibos no M1 ou na RTX, começando por VRM-04. |
| Bloqueada | 1 | [VRM-08](<docs/evaluation/2026-12-30-vrm-08-status.md>) mediu 12.351 escritas HCVM e cinco pares de controles em três larguras no Apple M1. | Completar a cobertura dos acessos, as guardas, a autoria das escritas em publicação e filas e o balanço de recursos. |
| Ainda não iniciadas | 120 | De [DET-01](<docs/planning/prompts/DET-01.md>) a LIB-08. | Aguardar a qualificação da antecessora. |

### Suporte a GPUs

A [API LocalGpu](<crates/engine/src/local.rs>) seleciona **uma GPU por execução**. O dispositivo precisa passar pela admissão do supervisor. Uma falha encerra a operação. A distribuição simultânea da mesma simulação entre várias GPUs fica fora da cobertura atual.

| Sistema | Caminho de execução | Cobertura atual |
| --- | --- | --- |
| macOS no Apple M1 | [Metal](<docs/engineering/native-metal.md>) | [Piloto anual de vila](<docs/evaluation/2026-12-31-metal-village.md>), despacho, memória, filas, publicação, supervisão, sorteios e [seis regras de história](<docs/evaluation/2026-12-30-metal-index.md>). As [arenas](<docs/engineering/native-metal-arenas.md>) passaram em três séries de 10 mil passos no M1. |
| Linux com NVIDIA | [CUDA](<docs/engineering/native-device.md#simulação-na-placa-local>) | O caminho local admite capacidade de computação 8.9. A RTX 4070 Laptop é o perfil de qualificação. O mês de dois lares e as cenas sociais ainda dependem de CUDA. |

O [PR #194](https://github.com/frederico-kluser/ai-fantasy/pull/194) permite qualificar uma ficha em qualquer um dos dois perfis. O [PR #195](https://github.com/frederico-kluser/ai-fantasy/pull/195) integrou a primeira prova física de memória no M1. Cada resultado vale para a plataforma medida. O diagnóstico parcial de segurança continua separado dos recibos.

**Fila na pausa.** Há quatro das oito vagas de [conferência funcional](<docs/engineering/functional-qualification.md>) ocupadas. Na `main` atualizada, `cargo xtask roadmap audit` confere a fila e `cargo xtask roadmap qualify` consulta a primeira prova pendente, [VRM-04](<docs/planning/prompts/VRM-04.md>). O desenvolvimento segue bloqueado em [VRM-08](<docs/evaluation/2026-12-30-vrm-08-status.md>) até completar os diagnósticos. DET-01 aguarda.

### Trabalho iniciado fora da fila de aceite

| Frente | Já feito | Falta e onde retomar |
| --- | --- | --- |
| Qualificação no Mac | A decisão do [#174](https://github.com/frederico-kluser/ai-fantasy/pull/174) e o verificador do [#182](https://github.com/frederico-kluser/ai-fantasy/pull/182) separam prova funcional e física. | A [qualificação v3](<docs/engineering/multiplatform-qualification.md>) admite recibos do Metal. Manter separadas as medições da [sessão Linux](<docs/planning/technical-debt.md#quando-pagar-cada-dívida>). |
| GPU local | No [Apple M1 com Metal](<docs/engineering/native-metal.md>), a GPU executou despacho, geração de índices e dois passos de memória, sete cópias, [interrupção sob pressão](<docs/engineering/native-pressure.md>), [contagem e emissão de filas](<docs/engineering/native-capacity.md>), [64 comandos de publicação](<docs/engineering/native-publication.md>) e [seis regras de história](<docs/evaluation/2026-12-30-metal-index.md>) nos três tamanhos de bloco. No Linux, o [modo CUDA local](<docs/engineering/native-device.md#simulação-na-placa-local>) escolhe uma placa com capacidade 8.9. | Comparar os programas completos em cada perfil e qualificar as transferências com leitores lentos. |
| Vila e dois lares | O [piloto anual no M1](<docs/engineering/native-metal-village.md>) gera a vila, reproduz os arquivos e continua o ano. A comparação inclui as cotas e a correção de crédito do [#176](https://github.com/frederico-kluser/ai-fantasy/pull/176). | [Revalidar as cotas na RTX](<docs/planning/prompts/POP-04.md#trabalho-anterior>), [repetir o mês](<docs/planning/prompts/POP-08.md#trabalho-anterior>) e [medir a vila](<docs/planning/prompts/VDA-04.md#trabalho-anterior>). |
| Cenas e campanhas | Gravação e leitura passaram. O rastreio de carga a frio está integrado. | [Localizar a falha de retomada e verificar o futuro](<docs/planning/prompts/SAV-04.md#trabalho-anterior>). |
| Migração das regras | O [#178](https://github.com/frederico-kluser/ai-fantasy/pull/178) corrigiu casos de agenda, publicação e crédito. | Revalidar [agenda](<docs/planning/prompts/DET-05.md#trabalho-anterior>), [diário](<docs/planning/prompts/SAV-02.md#trabalho-anterior>) e [crédito](<docs/planning/prompts/TRC-05.md#trabalho-anterior>). Completar a [triagem do legado](<docs/planning/technical-debt.md#triagem-do-legado>). |
| Protótipo arquivado | Cinco [cópias recuperáveis](<docs/planning/legacy/README.md>) preservam os ensaios e o código das tarefas antigas. | Reutilizar os casos indicados na [transição](#transição). A aplicação web fica no acervo. |

Para ver um ano de vila no M1, execute `bash kernels/metal/check.sh --village` com as [ferramentas instaladas](<kernels/metal/README.md>). Na RTX, é possível [salvar, consultar e continuar uma vila](<docs/engineering/native-migration.md#usar-a-biblioteca-e-o-observador-local>) de 300 pessoas. A primeira entrega pública exige o ciclo completo de [API-08](<docs/planning/prompts/API-08.md>). [BAS-08](<docs/planning/prompts/BAS-08.md>) exige continuar do ano 50 ao 55. [LIB-08](<docs/planning/prompts/LIB-08.md>) exige todos os recibos e a distribuição verificada.

## Um segundo muda a história

No [experimento de dois lares](<docs/engineering/native-migration.md#primeiro-mês-no-contrato-histórico>), o aluguel é 7 e o salário é 9. Ao fim do dia 15, a ordem dos pagamentos muda o que ocorreu. No fim do mês, só o histórico permite distinguir as duas trajetórias.

| Salário | Dia 15 · saldos do inquilino e do credor | Dívida no vencimento | Dia 30 · saldos | Dia 30 · dívida | Cobranças recusadas até o dia 30 |
| --- | --- | ---: | --- | ---: | ---: |
| Pontual | 2 e 14 | 0 | 2 e 14 | 0 | 0 |
| Um segundo depois | 0 e 16 | 7 | 2 e 14 | 0 | 1 |

No Mac ou no Linux, leia as linhas 18 e 26 dos [vetores históricos](<eval/native/month.txt>) na raiz do projeto. O comando só lê os dois [cabeçalhos do mês](<docs/engineering/native-rules.md#resposta-privada-e-diário-hcm1>). Para gerar uma trajetória nova, use a biblioteca na GPU.

```bash
awk -F ' => ' 'NR == 18 || NR == 26 {
  split($2, v, " ")
  fim = 2 + v[17]
  print (v[22] ? "atrasado" : "pontual"), "dia 15", v[4], v[5], "dívida", v[6],
        "dia 30", v[fim+2], v[fim+3], "dívida", v[fim+4], "recusas", v[fim+5]
}' eval/native/month.txt
```

Na placa, o [exemplo de vila](<crates/engine/examples/village.rs>) permite parar no dia 120, atravessar a crise no 121, consultar pessoa e lar e continuar até o dia 365. Compare o arquivo final com o ano direto usando `cmp`. Use a receita padrão do guia. Para usar cotas personalizadas com pouco dinheiro, concluir a [validação física do crédito de abertura](<docs/planning/technical-debt.md#quando-pagar-cada-dívida>).

## Dependências técnicas

A coluna **Requer** no [índice](#dag) fixa a ordem de integração e de aceite. A tabela abaixo identifica o dado ou a garantia que cada entrega consome. Serve para delimitar correções, aproveitar testes existentes e evitar que toda a migração do protótipo vire pré-requisito de cada tarefa. A autorização continua sendo de uma ficha por vez.

| Entrega | O que precisa receber | O que pode esperar |
| --- | --- | --- |
| [Memória](#vrm) | VRM-01 usa os limites e o despacho de RIG. VRM-02 usa a reserva calculada. VRM-03 protege a reutilização. VRM-04 e 05 preservam leitores e revisões. VRM-06 a 08 exercitam falha, interrupção e auditoria. | Cobertura integral das regras sociais e econômicas. A cifra real de VRAM continua na sessão física. |
| [Determinismo](#det) | Tempo e identidade alimentam sorteios e ordenação. DET-05 usa a agenda, DET-06 resolve disputas, DET-07 sela o futuro e DET-08 compara as 18 execuções. | Relevo, demografia e texto. Levar a [regressão de agenda](<docs/evaluation/2026-12-27-legacy-comparison.md#agenda-e-contadores>) para DET-05. |
| [Território](#geo) e [povoamento](#pop) | Receita, coordenadas, sorteios e páginas produzem relevo, água e sítios. POP-01 consome os sítios elegíveis. Para POP-08, juntar lares, direitos, livros e rotinas por 30 dias. | O ensaio de dois lares já ilustra o vencimento. A formação geográfica e as três fundações de POP-08 têm prova própria. |
| [Persistência](#sav) | SAV-01 usa o esquema de colunas e a revisão íntegra. SAV-02 e 03 precisam de fatos selados e páginas publicadas. SAV-04 compara o corte de POP-08 em outro processo. | Ramificação, retenção e migração entram em SAV-05 a 07. A recuperação após perda de contexto fecha SAV-08. |
| [Biblioteca](#api) | Abertura exige manifesto e escritor único. Avanço exige agenda e revisão. Consultas e cursores exigem páginas estáveis. API-07 e 08 comparam o futuro observado com o direto. | A primeira integração dispensa décadas de história, regiões, interface e IA. |
| [Vida](#bio), [cognição](#cog), [trocas](#trc) e [instituições](#org) | Idade usa calendário. Percepção usa presença. Estoque usa titularidade. Autoridade usa vigência. O espólio em TRC-07 cruza óbito e direitos. ORG-07 cruza notícias, técnica e propriedade. | A comparação integral de cada família entra com seu consumidor. A integração dos antigos PRs de TypeScript é dispensável. |
| [Vila](#vda), [região](#loc) e [escala mundial](#esc) | VDA-01 reúne as regras anteriores. Separar reservas antes das medições. LOC-02 precisa de trajetórias da vila. ESC-05 precisa de perfis regionais aprovados. | LOC-01 reaproveita os casos finitos de RET-00. Um ano de piloto não certifica uma vila de 50 anos. |
| [Mundo Base](#bas), [desempenho](#vel) e [distribuição](#lib) | BAS-08 precisa da base congelada e do controle até o ano 55. VEL-01 congela a referência correta antes da otimização. LIB-08 confere o artefato distribuído e toda a cadeia de recibos. | A aplicação consumidora fica fora desta entrega. Nenhuma dívida de qualificação passa para a entrega. |

## Conversão do protótipo após RIG-08

A frente de [migração das simulações históricas](<docs/engineering/native-migration.md>) preserva o comportamento anterior em uma biblioteca Rust experimental. Há três cenários executáveis na GPU.

| Cenário | O que já se pode verificar | Limite atual |
| --- | --- | --- |
| [Ano de uma vila](<docs/engineering/native-migration.md#usar-a-biblioteca-e-o-observador-local>) | Gerar os fundadores, avançar o calendário, consultar turnos, contatos e contas, reabrir e continuar um recorte. | 100 a 300 fundadores até o dia 365. [Medição](<docs/evaluation/2026-12-23-port-village.md>) com até 64 vilas por lote e verificação separada de 32 continuações. |
| [Mês de dois lares](<docs/engineering/native-migration.md#primeiro-mês-no-contrato-histórico>) | Distinguir uma dívida vencida de um salário atrasado, reproduzir o dia 15 e comparar uma fala com a sua correção. | Fundação e agenda do experimento de 30 dias. |
| [Cenas e campanhas](<docs/engineering/native-migration.md#sessões-observação-e-ramos>) | Gerar um elenco, acompanhar decisões, consultar perspectivas privadas e reabrir o grupo depois de um intervalo. | Até oito cenas independentes e 64 entradas por cena no lote. |

Os [contratos das regras](<docs/engineering/native-rules.md>) e os [vetores](<eval/native/>) registram as comparações. A fila formal contabiliza oito fichas concluídas. As tarefas seguintes continuam exigindo as próprias provas, inclusive ao unir os cenários. O objetivo de um mundo contínuo por 50 anos permanece aberto.

### Ponto de retomada em 23/12/2026

**Registro histórico.** Na pausa de 23/12, a base era `8dbe8f5` e o motor ensaiado era `464940e`. A conversão já entrou na `main`. Os [resultados da época](<docs/evaluation/2026-12-23-port-verification.md>) delimitam o que foi testado antes das correções seguintes. Consulte o [estado dos PRs e das provas](<docs/planning/technical-debt.md>) para retomar.

| Frente | Resultado preservado | O que o resultado permite afirmar |
| --- | --- | --- |
| Inventário | [447 funções públicas em 192 arquivos](<docs/engineering/native-exports.csv>) do protótipo, com origem, contrato e referências. | 298 ligadas a regras, 83 a composições, 49 a formato, 15 a suporte e 2 ao cliente. A equivalência integral ainda exige trajetórias e casos de erro. |
| Rust e GPU | 50 modos, [122 operações](<docs/evaluation/2026-12-23-port-operations.csv>), 48 famílias de regras e uma imagem de vila. Duas construções limpas reproduziram os 49 módulos PTX e seus manifestos. | 698 testes do workspace na revisão do motor. Cobertura do núcleo no host de 94,5% das linhas e 84,9% dos ramos. Mais um teste independente cobre os pares de controle. |
| Execução na RTX 4070 Laptop | [251 verificações de infraestrutura](<docs/evaluation/2026-12-23-port-verification.md#na-placa>), incluindo 100 ciclos repetidos e 15 falhas de sincronização induzidas. | 180 aceites e 71 recusas previstas. A execução manteve os limites de supervisão. |
| Regras herdadas | [16.391 casos e 345.055 chamadas](<docs/evaluation/2026-12-23-port-families.csv>), 109.304 pares alterados e 69.317 recusas estáveis. Comparação adicional de 122 pedidos sem campos com 122 vizinhos válidos. | Conferência de valores por módulo na GPU. As chamadas incompletas retornaram `Invalid` sem dados parciais. A integração de todas as regras em uma história contínua segue aberta. |
| Histórico e continuidade | 18.250 dias de calendário, 4.096 junções de históricos, 16.777.216 limiares de exposição e 16 receitas de vila. Reabertura de 64 cortes e avanço de 32. | A continuação anual coincidiu com a execução direta. A recusa de um arquivo alterado foi verificada. Os 18.250 dias são um teste de calendário. |
| Cenas e mês | [Sessões residentes](<docs/architecture/adr/0091-resident-scene.md>), [cache privado](<docs/architecture/adr/0092-private-jit-cache.md>) e [mês de dois lares](<docs/architecture/adr/0093-household-month.md>) com gravação e reabertura. | Há ensaios anteriores de campanhas, observação privada e retomada. A verificação atual de cena parou em `resume` depois de `write` e `read`. |
| Desempenho | [60 medições anteriores](<docs/evaluation/2026-12-23-port-village.csv>) no mesmo Linux. Para 64 vilas, mediana de 5.354 ms no TypeScript e 570 ms no Rust com GPU. Pico de RSS de 594 e 188 MiB, respectivamente. | Ganho de 9,39× em lote. Uma vila isolada levou 248 e 521 ms, respectivamente. Há custo de inicialização, transferência, leitura e gravação. O resultado vale para esse piloto. |

### Pendências por cenário

Para declarar a continuidade de cenas, reproduzir a falha a frio e repetir a sequência completa. Para alegar equivalência do legado, revalidar os módulos corrigidos e conferir os casos ainda sem referência. Os [débitos técnicos](<docs/planning/technical-debt.md>) identificam o primeiro consumidor, a prova de encerramento e os trabalhos de origem. Nenhum item dessa lista vale como recibo de ficha.

**Segurança na retomada.** Manter uma carga supervisionada por vez e [os limites de RAM e VRAM](#capacidade-e-interrupção). Uma tentativa foi interrompida preventivamente com 14.332 MiB de RAM disponíveis em queda rápida. A memória continuou caindo com a carga parada. O grupo só foi refeito após estabilização. Não executar cargas sob pressão ou com telemetria vencida.

### Quanto falta por marco

A [fila formal](#dag) tem **8 de 136 fichas concluídas (5,9%) e 128 restantes (94,1%)**, distribuídas por 16 etapas. São 384 cenários e 384 critérios vinculados às fichas restantes. Cada ficha vale uma unidade nesta contagem. O esforço e o tempo de desenvolvimento variam entre fichas.

| Próxima entrega | Etapas ainda necessárias | Fichas no trecho | Total pendente até o marco |
| --- | --- | ---: | ---: |
| Primeiro ciclo público pela biblioteca | VRM, DET, GEO, POP, SAV e API | 48 | 48 |
| Vila integrada por 50 anos | BIO, COG, TRC, ORG e VDA | 40 | 88 |
| Mundo Base no ano 50 e continuação até o ano 55 | LOC, ESC e BAS | 24 | 112 |
| Desempenho qualificado e distribuição da biblioteca | VEL e LIB | 16 | 128 |

## A experiência que o motor precisa permitir

Escolha um território com um rio, duas vilas e uma oficina. Gere cinquenta anos. No ano 32 uma família vende o moinho. O irmão conserva o trabalho por contrato e só conhece uma cláusula no ano seguinte. Ao abrir a base, consulte a propriedade, a dívida, a água usada, o emprego e o que o irmão podia saber em cada data. Uma aplicação externa poderá transformar esses registros em uma tela ou em uma história.

Continue até o ano 55. Em outro processo, abra a mesma base, consulte as lembranças do irmão e avance até a mesma data. Os dois percursos precisam chegar aos mesmos fatos, saldos, direitos, agenda e próximo sorteio. Crie um ramo e apresente uma oferta diferente. Somente o ramo poderá mudar, a partir da primeira consequência válida da nova entrada.

### O que compõe um Mundo Base

| Parte | O que fica disponível |
| --- | --- |
| Receita | Semente, dimensões, população inicial, catálogo de regras, perfis por escala e horizonte de formação. |
| Território | Células, relevo, bacias, estações, biomas, reservas, assentamentos e caminhos com custo e capacidade. |
| Sociedade | Habitantes, famílias, necessidades, memória, intenções, relações, cultura, instituições, conhecimento, bens e obrigações. |
| Passado observável | Fatos, causas, versões conhecidas, eventos em trânsito, lacunas, direitos por data e projeções autorizadas por perspectiva. |
| Futuro executável | Relógio, resto de cada cálculo, agenda, sorteios endereçados, contratos pendentes e dados suficientes para continuar sem gerar novamente a história. |
| Pacote | Manifesto versionado, páginas verificáveis, índices, checkpoints e diário. Uma base é imutável. Cada sessão grava as próprias diferenças. |

### Contrato público proposto

Os nomes representam operações da biblioteca que ainda será construída. O exemplo de integração será apenas um consumidor de teste. Nenhuma API exige HTTP, navegador ou conta.

| Operação | Entrada | Resultado observável | Falha que precisa ser testada |
| --- | --- | --- | --- |
| Avaliar capacidade | Receita e limites | Pico previsto por memória, reserva e perfil admitido | Recusa antes de reservar se qualquer teto for excedido. |
| Gerar | Receita aprovada e destino livre | Progresso e manifesto íntegro na data pedida | Cancelar no meio mantém a revisão durável anterior. |
| Abrir e observar | Raiz, ramo, data, perspectiva, filtro e cursor | Página de dados com revisão, unidades, causas e próximo cursor | Uma consulta antiga não recebe o conhecimento de amanhã. |
| Seguir mudanças | Cursor confirmado e limite de bytes | Efeitos publicados em ordem, com sinalização de lacunas | Leitor lento perde a posição na fila com aviso e pode reler o diário. |
| Avançar, pausar e retomar | Revisão esperada, identificador do pedido e destino | Último instante confirmado, trabalho pendente e motivo de parada | Repetição do pedido jamais duplica um fato. |
| Propor | Ator, ato permitido, validade e chave de repetição | Recibo de execução, espera ou recusa decidido na GPU | Nem o consumidor dono do mundo pode escrever diretamente um saldo. |
| Salvar, ramificar e continuar | Corte íntegro e área de escrita própria | Novo manifesto independente, com o mesmo passado | Erro de escrita, versão ou dispositivo preserva a base e os ramos irmãos. |

## Decisões

1. **Todo o código de produto em Rust.** Biblioteca, ferramentas nativas e kernels escritos em Rust. A primeira rota técnica é Rust para PTX em `sm_89`, com a API de driver da NVIDIA. O [ADR 0095](<docs/architecture/adr/0095-local-gpu.md>) acrescenta a GPU local e a via Rust para Metal no Apple M1. [ADR 0090](<docs/architecture/adr/0090-native-gpu-engine.md>).
2. **100% da simulação na GPU.** Geração, seleção de eventos, sorteios, resolução de conflitos, escrita de estado, validação das transições, balanços, reconstrução e projeção de dados executam no dispositivo. A CPU valida o formato de entrada, gerencia recursos, submete trabalho, move bytes, supervisiona e faz I/O. Uma GPU indisponível impede criar ou avançar. Não há simulação alternativa na CPU.
3. **Resultado reproduzível.** Tempo lógico inteiro, sorteio por endereço, ordem total explícita e uma revisão publicada por vez. A ocupação da GPU, o relógio da máquina e o ritmo do observador não podem decidir o futuro. A exigência de 100% se refere à localização das regras. Utilização da placa, ganho e latência são medidos separadamente.
4. **Memória como condição de progresso.** Contar antes de reservar, separar revisão publicada e candidata, limitar páginas residentes e cópias em voo. Sem memória suficiente, preservar o último estado íntegro e explicar o limite. Parar é preferível a ocultar um morador, uma dívida ou uma escolha.
5. **A mesma história em várias escalas.** A localidade em foco acompanha indivíduos. Outras escalas podem usar agregados computados na GPU dentro do domínio comprovado. Fatos com efeito externo exigem continuidade conjunta. Reconstruções preservam fatos conhecidos e fixam as escolhas aceitas. Cada aproximação tem custo, erro e condições de uso declarados.
6. **História independente da apresentação.** Um encontro gera intenção, ação, gesto, omissão e consequências observáveis. A biblioteca entrega registros estruturados. Texto, imagem, áudio ou qualquer aplicação futura pertencem ao consumidor.

## Marcos

| Fim da etapa | O que já deve ser possível | O que ainda precisa ser demonstrado |
| --- | --- | --- |
| [03 · DET](#det) | Executar kernels Rust com controle de memória e repetir uma disputa em 18 combinações. | Fundar um território e uma sociedade. |
| [05 · POP](#pop) | Formar uma vila e resolver o primeiro mês na GPU. | Continuação em processo novo. |
| [07 · API](#api) | Criar, observar, salvar, reabrir e continuar usando só uma biblioteca Rust. | Integrar vida, relações, economia e poder no horizonte longo. |
| [12 · VDA](#vda) | Comprovar 50 anos com 100 e 300 habitantes iniciais, inclusive interrupções e retomadas. | Região, planeta e retorno ao indivíduo com fatos preservados. |
| [14 · ESC](#esc) | Cruzar escalas com um conjunto residente limitado. | Formação acelerada e compartilhamento de bases prontas. |
| [15 · BAS](#bas) | Distribuir uma cópia de teste, reabrir no ano 50 e seguir até o 55. | Ganho sustentado, instalação e limite de uso certificado. |
| [17 · LIB](#lib) | Entregar pacote e contrato independentes de cliente com desempenho demonstrado. | O consumidor define o próximo produto. |

## Contrato de execução

**Desenvolvimento e aceite têm contagens separadas.** [D-48](<docs/planning/decisions.md#motor-nativo-em-rust-e-gpu>) permite avançar com até oito provas físicas pendentes após conferência funcional. Uma falha, divergência ou prova funcional incompleta interrompe a fila. O [protocolo v2](<docs/engineering/functional-qualification.md>) conserva os limites e os controles de aceite da [versão 1](<docs/engineering/gpu-qualification.md>).

1. Na `main` limpa, use `cargo xtask roadmap audit` e `cargo xtask roadmap next`. Leia a ficha e o [guia](<docs/planning/prompts/README.md>). Registre testes, entradas, resultados e métricas antes do código.
2. Mantenha uma branch por tarefa, TDD e os três cenários. Para avançar antes da prova física, vincule o [registro funcional](<docs/engineering/functional-qualification.md#registro-funcional>) e o PR. Mantenha os critérios de aceite abertos. Com oito conferidas, quite a primeira antes de abrir outra vaga.
3. Execute a sessão física em ordem no perfil Metal ou CUDA conforme [D-50](<docs/architecture/adr/0096-portable-qualification.md>). Anexe o [recibo](<docs/engineering/multiplatform-qualification.md#recibo-físico>) e marque A1 a A3 só após cumprir todos os controles. Preserve os relatórios anteriores.
4. Cada transição vale após o squash, os checks verdes e a conferência online da árvore integrada. Regressão reabre a primeira responsável e suspende as seguintes até correção e nova prova. Nenhum marco é anunciado com dívida física aberta.

| Estado | Significado |
| --- | --- |
| Disponível | Primeira ficha liberável para desenvolvimento. O plano por si só não autoriza iniciar código. |
| Em andamento | A execução começou. O prompt registra o trabalho feito, o que falta e como validar. |
| Bloqueada | A coluna de evidência aponta o impedimento. |
| Aguarda | A predecessora ainda precisa de prova ou as oito vagas estão ocupadas. |
| Conferida | Testes funcionais e controles negativos passaram. Falta a prova física. |
| Concluída | Todos os critérios, controles e evidências passaram e a integração está confirmada. |

### Capacidade e interrupção

Os valores abaixo são limites de projeto a verificar na máquina indicada. O [protocolo de qualificação](<docs/engineering/gpu-qualification.md>) define contagem, amostragem, falhas, tempos de criação e latências.

| Recurso | Regra de operação |
| --- | --- |
| RAM disponível no Linux | Com 10 GiB ou menos, suspender novos lotes e recuar. Com 5 GiB ou menos, pressão crítica ou telemetria perdida, interromper imediatamente o executor. |
| VRAM | Teto de 5.120 MiB para o processo, respeitando também reserva mínima de 2.048 MiB livres para o restante da máquina. Vale o limite mais restritivo. |
| RAM do trabalho | Até 4.096 MiB de RSS do grupo monitorado, incluindo até 256 MiB de memória fixada para transferências. |
| Risco de travamento | Uma carga de cada vez, supervisor independente, lotes curtos. Ensaiar falta de memória por injeção de falhas e tetos artificiais. Nunca saturar a máquina para simular erro. |
| Dispositivo perdido | Fechar a admissão, descartar a candidata, sinalizar a última revisão durável. Reabrir somente após nova verificação. Nenhum reinício automático da placa. |

## DAG

A predecessora formal está em **Requer**. Para desenvolver, aplique a [janela de conferência](#contrato-de-execução). Para concluir, exija o prefixo integral de recibos. As fichas contêm o funcionamento, os testes, os critérios bloqueantes, a prova e a retomada. A tabela abaixo é a única fonte de estado da fila.

| Fundação técnica | Mundo e continuação | Sociedade | Escala e entrega |
| --- | --- | --- | --- |
| [01 · Rust e dispositivo](#rig) | [04 · Território](#geo) | [08 · Vida](#bio) | [13 · Região e retorno](#loc) |
| [02 · Memória](#vrm) | [05 · Povoamento](#pop) | [09 · Cognição](#cog) | [14 · Países e planeta](#esc) |
| [03 · Determinismo](#det) | [06 · Persistência](#sav) | [10 · Economia](#trc) | [15 · Mundo Base](#bas) |
| | [07 · Biblioteca](#api) | [11 · Instituições](#org) | [16 · Desempenho](#vel) |
| | | [12 · Vila integrada](#vda) | [17 · Distribuição](#lib) |

### RIG

**01 · Provar Rust na placa de referência.** Quem integra o motor precisa conseguir reproduzir uma execução real e detectar uma máquina inadequada antes de abrir um mundo.

**Saída da etapa.** Fixar a revisão de ferramentas e do driver, fechar o contrato de entrada e executar um kernel escrito em Rust na RTX 4070 Laptop.

**Prova exigida.** Inventário, versões, código PTX gerado e recibo da placa.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [RIG-01](<docs/planning/prompts/RIG-01.md>) | Fixar o contrato do motor e os casos herdados | — | Concluída | [Recibo](<docs/evaluation/2026-12-22-rig-01-gpu.md>) · [#160](https://github.com/frederico-kluser/ai-fantasy/pull/160) |
| [RIG-02](<docs/planning/prompts/RIG-02.md>) | Isolar o workspace nativo | RIG-01 | Concluída | [Recibo](<docs/evaluation/2026-12-22-rig-02-gpu.md>) · [#162](https://github.com/frederico-kluser/ai-fantasy/pull/162) |
| [RIG-03](<docs/planning/prompts/RIG-03.md>) | Impedir avanço com evidência incompleta | RIG-02 | Concluída | [Recibo](<docs/evaluation/2026-12-22-rig-03-gpu.md>) · [#163](https://github.com/frederico-kluser/ai-fantasy/pull/163) |
| [RIG-04](<docs/planning/prompts/RIG-04.md>) | Proteger a máquina antes do primeiro despacho | RIG-03 | Concluída | [Recibo](<docs/evaluation/2026-12-22-rig-04-gpu.md>) · [#164](https://github.com/frederico-kluser/ai-fantasy/pull/164) |
| [RIG-05](<docs/planning/prompts/RIG-05.md>) | Selecionar a GPU correta e recusar incompatibilidade | RIG-04 | Concluída | [Recibo](<docs/evaluation/2026-12-22-rig-05-gpu.md>) · [#165](https://github.com/frederico-kluser/ai-fantasy/pull/165) |
| [RIG-06](<docs/planning/prompts/RIG-06.md>) | Compilar kernels Rust para a arquitetura medida | RIG-05 | Concluída | [Recibo](<docs/evaluation/2026-12-22-rig-06-gpu.md>) · [#166](https://github.com/frederico-kluser/ai-fantasy/pull/166) |
| [RIG-07](<docs/planning/prompts/RIG-07.md>) | Conferir o contrato binário entre host e GPU | RIG-06 | Concluída | [Recibo](<docs/evaluation/2026-12-22-rig-07-gpu.md>) · [#169](https://github.com/frederico-kluser/ai-fantasy/pull/169) |
| [RIG-08](<docs/planning/prompts/RIG-08.md>) | Provar o ciclo de vida do primeiro despacho | RIG-07 | Concluída | [Recibo](<docs/evaluation/2026-12-22-rig-08-gpu.md>) · [#170](https://github.com/frederico-kluser/ai-fantasy/pull/170) |

### VRM

**02 · Garantir memória limitada e recuperação.** Quem cria um mundo precisa conhecer o pico antes de ocupar a placa e conservar o último estado válido mesmo sob pressão.

**Saída da etapa.** Rejeitar um mundo grande demais antes da primeira escrita e sobreviver a uma falha em cada ponto de alocação.

**Prova exigida.** Planilha de bytes, curva de ocupação e matriz de falhas injetadas.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [VRM-01](<docs/planning/prompts/VRM-01.md>) | Calcular o custo completo de um lote | RIG-08 | Concluída | [Recibo](<docs/evaluation/2026-12-30-vrm-01-gpu.md>) · [#195](https://github.com/frederico-kluser/ai-fantasy/pull/195)<br>[Simulação](<docs/evaluation/2026-12-28-vrm-01-sim.md>) · [#173](https://github.com/frederico-kluser/ai-fantasy/pull/173) |
| [VRM-02](<docs/planning/prompts/VRM-02.md>) | Reutilizar arenas sem alocação no passo | VRM-01 | Concluída | [Recibo](<docs/evaluation/2026-12-31-vrm-02-gpu.md>) · [#197](https://github.com/frederico-kluser/ai-fantasy/pull/197)<br>[Simulação](<docs/evaluation/2026-12-30-vrm-02-sim.md>) · [#183](https://github.com/frederico-kluser/ai-fantasy/pull/183) |
| [VRM-03](<docs/planning/prompts/VRM-03.md>) | Impedir acesso a posições recicladas | VRM-02 | Concluída | [Recibo](<docs/evaluation/2026-12-31-vrm-03-gpu.md>) · [#199](https://github.com/frederico-kluser/ai-fantasy/pull/199)<br>[Simulação](<docs/evaluation/2026-12-30-vrm-03-sim.md>) · [#185](https://github.com/frederico-kluser/ai-fantasy/pull/185) |
| [VRM-04](<docs/planning/prompts/VRM-04.md>) | Conter transferências e leitores lentos | VRM-03 | Concluída | [Recibo](<docs/evaluation/2026-12-31-vrm-04-gpu.md>) · [#205](https://github.com/frederico-kluser/ai-fantasy/pull/205)<br>[Simulação](<docs/evaluation/2026-12-30-vrm-04-sim.md>) · [#187](https://github.com/frederico-kluser/ai-fantasy/pull/187) |
| [VRM-05](<docs/planning/prompts/VRM-05.md>) | Publicar uma revisão inteira por vez | VRM-04 | Concluída | [Recibo](<docs/evaluation/2026-12-31-vrm-05-gpu.md>) · [#206](https://github.com/frederico-kluser/ai-fantasy/pull/206)<br>[Simulação](<docs/evaluation/2026-12-30-vrm-05-sim.md>) · [#190](https://github.com/frederico-kluser/ai-fantasy/pull/190) |
| [VRM-06](<docs/planning/prompts/VRM-06.md>) | Recusar estouros de filas e falta de memória | VRM-05 | Concluída | [Recibo](<docs/evaluation/2026-12-31-vrm-06-gpu.md>) · [#207](https://github.com/frederico-kluser/ai-fantasy/pull/207)<br>[Simulação](<docs/evaluation/2026-12-30-vrm-06-sim.md>) · [#192](https://github.com/frederico-kluser/ai-fantasy/pull/192) |
| [VRM-07](<docs/planning/prompts/VRM-07.md>) | Interromper carga com trabalho pendente | VRM-06 | Concluída | [Recibo](<docs/evaluation/2026-12-31-vrm-07-gpu.md>) · [#208](https://github.com/frederico-kluser/ai-fantasy/pull/208)<br>[Simulação](<docs/evaluation/2026-12-30-vrm-07-sim.md>) · [#193](https://github.com/frederico-kluser/ai-fantasy/pull/193) |
| [VRM-08](<docs/planning/prompts/VRM-08.md>) | Auditar memória e sincronização do dispositivo | VRM-07 | Concluída | [Recibo](<docs/evaluation/2026-12-31-vrm-08-gpu.md>) · [#209](https://github.com/frederico-kluser/ai-fantasy/pull/209) |

### DET

**03 · Resolver o tempo e os eventos com resultado reproduzível.** Quem retoma a campanha precisa obter o mesmo futuro quando repete as mesmas entradas, ainda que mude a divisão em lotes.

**Saída da etapa.** Executar a mesma disputa na GPU com ordens e tamanhos de bloco distintos e localizar a primeira diferença induzida.

**Prova exigida.** Vetores canônicos, sequência de sorteios e rastro das fases de cada instante.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [DET-01](<docs/planning/prompts/DET-01.md>) | Fixar unidades, arredondamento e tempo civil | VRM-08 | Disponível | — |
| [DET-02](<docs/planning/prompts/DET-02.md>) | Separar identidade de posição física | DET-01 | Aguarda | — |
| [DET-03](<docs/planning/prompts/DET-03.md>) | Endereçar sorteios pelo significado do evento | DET-02 | Aguarda | — |
| [DET-04](<docs/planning/prompts/DET-04.md>) | Ordenar propostas e reduzir sem corrida | DET-03 | Aguarda | — |
| [DET-05](<docs/planning/prompts/DET-05.md>) | Avançar por eventos até o instante solicitado | DET-04 | Aguarda | — |
| [DET-06](<docs/planning/prompts/DET-06.md>) | Resolver concorrência por bens, lugares e tempo | DET-05 | Aguarda | — |
| [DET-07](<docs/planning/prompts/DET-07.md>) | Selar fatos e estado futuro no dispositivo | DET-06 | Aguarda | — |
| [DET-08](<docs/planning/prompts/DET-08.md>) | Comparar reexecuções e localizar o primeiro desvio | DET-07 | Aguarda | — |

### GEO

**04 · Gerar o território do Mundo Base na GPU.** Quem escolhe uma semente precisa reproduzir o mesmo território habitável e conseguir distinguir ausência de espaço de falha da placa.

**Saída da etapa.** Entregar um território com água, clima, recursos, regiões e fundações conectadas por rotas válidas, sem renderização.

**Prova exigida.** Mapas de células em formato de dados, balanços físicos e relatório de conectividade.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [GEO-01](<docs/planning/prompts/GEO-01.md>) | Versionar a receita de fundação | DET-08 | Aguarda | — |
| [GEO-02](<docs/planning/prompts/GEO-02.md>) | Dividir a grade em blocos com fronteiras exatas | GEO-01 | Aguarda | — |
| [GEO-03](<docs/planning/prompts/GEO-03.md>) | Produzir relevo contínuo entre blocos | GEO-02 | Aguarda | — |
| [GEO-04](<docs/planning/prompts/GEO-04.md>) | Construir drenagem e reservas de água | GEO-03 | Aguarda | — |
| [GEO-05](<docs/planning/prompts/GEO-05.md>) | Evoluir estações e choques ambientais | GEO-04 | Aguarda | — |
| [GEO-06](<docs/planning/prompts/GEO-06.md>) | Relacionar biomas, reservas e regeneração | GEO-05 | Aguarda | — |
| [GEO-07](<docs/planning/prompts/GEO-07.md>) | Selecionar sítios e ligar rotas transitáveis | GEO-06 | Aguarda | — |
| [GEO-08](<docs/planning/prompts/GEO-08.md>) | Validar a geração completa do território | GEO-07 | Aguarda | — |

### POP

**05 · Fundar uma vila que funciona sozinha.** Quem recebe um mundo precisa encontrar pessoas com história, lugar, vínculos e meios para viver desde a primeira revisão.

**Saída da etapa.** Fundar 100, 200 e 300 habitantes e rodar o primeiro mês com duas famílias de controle, sem intervenção humana.

**Prova exigida.** Recenseamento inicial, recibos do primeiro mês e mapa de obrigações pendentes.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [POP-01](<docs/planning/prompts/POP-01.md>) | Distribuir os fundadores sem arredondar pessoas | GEO-08 | Aguarda | — |
| [POP-02](<docs/planning/prompts/POP-02.md>) | Criar famílias e vínculos de cuidado possíveis | POP-01 | Aguarda | — |
| [POP-03](<docs/planning/prompts/POP-03.md>) | Distribuir moradias, locais e direitos de acesso | POP-02 | Aguarda | — |
| [POP-04](<docs/planning/prompts/POP-04.md>) | Abrir livros de bens e saldos iniciais | POP-03 | Aguarda | — |
| [POP-05](<docs/planning/prompts/POP-05.md>) | Indexar contatos e obrigações por relevância | POP-04 | Aguarda | — |
| [POP-06](<docs/planning/prompts/POP-06.md>) | Resolver trajetos, presença e encontros | POP-05 | Aguarda | — |
| [POP-07](<docs/planning/prompts/POP-07.md>) | Organizar jornadas, refeições e repouso | POP-06 | Aguarda | — |
| [POP-08](<docs/planning/prompts/POP-08.md>) | Fechar o primeiro mês e as duas casas de controle | POP-07 | Aguarda | — |

### SAV

**06 · Salvar e continuar sem perder o futuro.** Quem encerra o processo precisa reabrir o mesmo mundo, inclusive eventos ainda não resolvidos, após uma falha ou troca de diretório.

**Saída da etapa.** Recuperar o mês de controle em processo novo, sobreviver a interrupções de escrita e abrir dois ramos isolados.

**Prova exigida.** Arquivo portátil, matriz de pontos de corte e comparação com avanço contínuo.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [SAV-01](<docs/planning/prompts/SAV-01.md>) | Definir o formato portátil da campanha | POP-08 | Aguarda | — |
| [SAV-02](<docs/planning/prompts/SAV-02.md>) | Gravar comandos e consequências confirmadas | SAV-01 | Aguarda | — |
| [SAV-03](<docs/planning/prompts/SAV-03.md>) | Publicar checkpoints resistentes a interrupções | SAV-02 | Aguarda | — |
| [SAV-04](<docs/planning/prompts/SAV-04.md>) | Restaurar o estado executável em outra sessão | SAV-03 | Aguarda | — |
| [SAV-05](<docs/planning/prompts/SAV-05.md>) | Criar alternativas sem copiar o mundo inteiro | SAV-04 | Aguarda | — |
| [SAV-06](<docs/planning/prompts/SAV-06.md>) | Conter o crescimento do arquivo histórico | SAV-05 | Aguarda | — |
| [SAV-07](<docs/planning/prompts/SAV-07.md>) | Ler versões compatíveis e isolar migrações | SAV-06 | Aguarda | — |
| [SAV-08](<docs/planning/prompts/SAV-08.md>) | Recuperar a campanha após perda do contexto | SAV-07 | Aguarda | — |

### API

**07 · Observar e dirigir o avanço pela biblioteca.** Quem construir um cliente depois precisa abrir uma base, observar fatos e continuar a história sem conhecer CUDA ou editar o estado interno.

**Saída da etapa.** Uma aplicação Rust mínima, sem rede ou janela, cria, observa, pausa, salva, reabre e continua a mesma campanha.

**Prova exigida.** Contrato de chamadas, sequência de recibos e execução do consumidor externo.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [API-01](<docs/planning/prompts/API-01.md>) | Expor o ciclo de vida da campanha | SAV-08 | Aguarda | — |
| [API-02](<docs/planning/prompts/API-02.md>) | Avançar até uma data, pausar e continuar | API-01 | Aguarda | — |
| [API-03](<docs/planning/prompts/API-03.md>) | Consultar uma revisão imutável | API-02 | Aguarda | — |
| [API-04](<docs/planning/prompts/API-04.md>) | Acompanhar fatos confirmados por cursor | API-03 | Aguarda | — |
| [API-05](<docs/planning/prompts/API-05.md>) | Rastrear a origem de uma mudança | API-04 | Aguarda | — |
| [API-06](<docs/planning/prompts/API-06.md>) | Permitir pedidos de um futuro consumidor | API-05 | Aguarda | — |
| [API-07](<docs/planning/prompts/API-07.md>) | Demonstrar que observar não altera a história | API-06 | Aguarda | — |
| [API-08](<docs/planning/prompts/API-08.md>) | Entregar o primeiro percurso completo sem interface | API-07 | Aguarda | — |

### BIO

**08 · Simular ciclos de vida e população.** Quem observa uma família precisa entender quando uma pessoa nasce, depende de cuidados, muda de residência e deixa de participar da rotina.

**Saída da etapa.** Reconciliar dez anos de vida individual, cuidados e migração com um balanço por localidade e uma linha do tempo por pessoa.

**Prova exigida.** Coortes, intervalos de exposição, registros de cuidado e balanço de entradas e saídas.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [BIO-01](<docs/planning/prompts/BIO-01.md>) | Atualizar idade, autonomia e capacidades | API-08 | Aguarda | — |
| [BIO-02](<docs/planning/prompts/BIO-02.md>) | Integrar alimentação, água, sono e higiene | BIO-01 | Aguarda | — |
| [BIO-03](<docs/planning/prompts/BIO-03.md>) | Registrar incapacidade, lesão e retorno à atividade | BIO-02 | Aguarda | — |
| [BIO-04](<docs/planning/prompts/BIO-04.md>) | Disputar tempo de cuidado no domicílio | BIO-03 | Aguarda | — |
| [BIO-05](<docs/planning/prompts/BIO-05.md>) | Registrar nascimento e continuidade familiar | BIO-04 | Aguarda | — |
| [BIO-06](<docs/planning/prompts/BIO-06.md>) | Encerrar uma vida preservando obrigações | BIO-05 | Aguarda | — |
| [BIO-07](<docs/planning/prompts/BIO-07.md>) | Mover residentes entre localidades sem dupla contagem | BIO-06 | Aguarda | — |
| [BIO-08](<docs/planning/prompts/BIO-08.md>) | Fechar a primeira década demográfica | BIO-07 | Aguarda | — |

### COG

**09 · Dar escolhas e perspectivas próprias aos moradores.** Quem investiga uma ação precisa separar o fato ocorrido, a lembrança de quem agiu e o que outra pessoa podia inferir naquele momento.

**Saída da etapa.** Reproduzir uma divergência de comportamento causada pela história de vida e manter iguais os pares sem acesso à diferença.

**Prova exigida.** Linha de evidência por participante, escolhas explicáveis e pares cegos.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [COG-01](<docs/planning/prompts/COG-01.md>) | Filtrar percepção por lugar, época e atenção | BIO-08 | Aguarda | — |
| [COG-02](<docs/planning/prompts/COG-02.md>) | Manter memória, rumor, correção e esquecimento | COG-01 | Aguarda | — |
| [COG-03](<docs/planning/prompts/COG-03.md>) | Distinguir emoção, estresse, hábito e traço | COG-02 | Aguarda | — |
| [COG-04](<docs/planning/prompts/COG-04.md>) | Priorizar necessidades, lazer e princípios | COG-03 | Aguarda | — |
| [COG-05](<docs/planning/prompts/COG-05.md>) | Planejar e refletir com conhecimento incompleto | COG-04 | Aguarda | — |
| [COG-06](<docs/planning/prompts/COG-06.md>) | Simular encontros e conversas por atos estruturados | COG-05 | Aguarda | — |
| [COG-07](<docs/planning/prompts/COG-07.md>) | Sustentar confiança, conflito, reparação e ensino | COG-06 | Aguarda | — |
| [COG-08](<docs/planning/prompts/COG-08.md>) | Provar consequências da história de vida | COG-07 | Aguarda | — |

### TRC

**10 · Fechar a economia e a transmissão de patrimônio.** Quem acompanha uma família precisa conferir de onde veio cada bem, quem tinha direito de usá-lo e por que o saldo mudou.

**Saída da etapa.** Auditar uma década de produção, contratos, atrasos, propriedade e herança sem criação implícita de valor material.

**Prova exigida.** Partidas por unidade, titularidade por intervalo e reconciliação das duas famílias.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [TRC-01](<docs/planning/prompts/TRC-01.md>) | Conservar lotes e peças únicas em trânsito | COG-08 | Aguarda | — |
| [TRC-02](<docs/planning/prompts/TRC-02.md>) | Converter insumos e tempo em produção | TRC-01 | Aguarda | — |
| [TRC-03](<docs/planning/prompts/TRC-03.md>) | Contratar, medir jornada e remunerar | TRC-02 | Aguarda | — |
| [TRC-04](<docs/planning/prompts/TRC-04.md>) | Formar preços e liquidar ofertas concorrentes | TRC-03 | Aguarda | — |
| [TRC-05](<docs/planning/prompts/TRC-05.md>) | Conciliar orçamento, crédito e mora por contrato | TRC-04 | Aguarda | — |
| [TRC-06](<docs/planning/prompts/TRC-06.md>) | Transferir patrimônio mantendo direitos independentes | TRC-05 | Aguarda | — |
| [TRC-07](<docs/planning/prompts/TRC-07.md>) | Liquidar espólios entre gerações | TRC-06 | Aguarda | — |
| [TRC-08](<docs/planning/prompts/TRC-08.md>) | Auditar dez anos de economia doméstica | TRC-07 | Aguarda | — |

### ORG

**11 · Simular cultura, organização e inovação.** Quem estuda mudanças sociais precisa ver quem sabia de uma prática, quem tinha autoridade e quem pagou o custo da transformação.

**Saída da etapa.** Explicar a adoção ou recusa de uma técnica e separar seu efeito de uma venda, de uma notícia e da coerção.

**Prova exigida.** Vínculos temporais, decisões de adoção e incidência econômica por grupo.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [ORG-01](<docs/planning/prompts/ORG-01.md>) | Aprender e contestar costumes | TRC-08 | Aguarda | — |
| [ORG-02](<docs/planning/prompts/ORG-02.md>) | Formar e dissolver relações domésticas | ORG-01 | Aguarda | — |
| [ORG-03](<docs/planning/prompts/ORG-03.md>) | Conferir autoridade e delegação por ato | ORG-02 | Aguarda | — |
| [ORG-04](<docs/planning/prompts/ORG-04.md>) | Resolver vacância, sucessão e perda de poder | ORG-03 | Aguarda | — |
| [ORG-05](<docs/planning/prompts/ORG-05.md>) | Financiar e manter bens coletivos | ORG-04 | Aguarda | — |
| [ORG-06](<docs/planning/prompts/ORG-06.md>) | Inventar, praticar e transmitir técnicas | ORG-05 | Aguarda | — |
| [ORG-07](<docs/planning/prompts/ORG-07.md>) | Separar inovação, propriedade e conhecimento | ORG-06 | Aguarda | — |
| [ORG-08](<docs/planning/prompts/ORG-08.md>) | Verificar a mudança institucional por trajetórias | ORG-07 | Aguarda | — |

### VDA

**12 · Qualificar a vila por cinquenta anos.** Quem gera uma história longa precisa saber que a vila mantém as próprias contas e que as medições cobrem falhas e anos difíceis.

**Saída da etapa.** Aprovar a vila completa nos dois extremos de fundação, com os limites congelados, antes de ampliar a escala.

**Prova exigida.** Plano de amostra, campanha de cinquenta anos e parecer de validade com limites.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [VDA-01](<docs/planning/prompts/VDA-01.md>) | Integrar ciclos materiais, pessoais e coletivos | ORG-08 | Aguarda | — |
| [VDA-02](<docs/planning/prompts/VDA-02.md>) | Ligar contagens coletivas a fatos individuais | VDA-01 | Aguarda | — |
| [VDA-03](<docs/planning/prompts/VDA-03.md>) | Separar pilotos e reservas de confirmação | VDA-02 | Aguarda | — |
| [VDA-04](<docs/planning/prompts/VDA-04.md>) | Medir um ano completo de vila na RTX | VDA-03 | Aguarda | — |
| [VDA-05](<docs/planning/prompts/VDA-05.md>) | Comparar cinquenta anos diretos e retomados | VDA-04 | Aguarda | — |
| [VDA-06](<docs/planning/prompts/VDA-06.md>) | Executar a confirmação fechada de cinquenta anos | VDA-05 | Aguarda | — |
| [VDA-07](<docs/planning/prompts/VDA-07.md>) | Comparar as vilas gêmeas ao longo de décadas | VDA-06 | Aguarda | — |
| [VDA-08](<docs/planning/prompts/VDA-08.md>) | Decidir a passagem da vila à região | VDA-07 | Aguarda | — |

### LOC

**13 · Simular regiões e retornar a uma localidade.** Quem volta a uma cidade precisa encontrar os compromissos já conhecidos e uma história individual compatível com o que ocorreu fora dela.

**Saída da etapa.** Comparar detalhe integral e transição reduzida na GPU incluindo certificação, custo de retorno, suporte e reabertura de uma história aceita.

**Prova exigida.** Restrições conjuntas, distribuição de passados, custos e comparação cega.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [LOC-01](<docs/planning/prompts/LOC-01.md>) | Portar os controles finitos de histórias possíveis | VDA-08 | Aguarda | — |
| [LOC-02](<docs/planning/prompts/LOC-02.md>) | Separar trajetórias detalhadas e perfis regionais | LOC-01 | Aguarda | — |
| [LOC-03](<docs/planning/prompts/LOC-03.md>) | Propor transições regionais com suporte declarado | LOC-02 | Aguarda | — |
| [LOC-04](<docs/planning/prompts/LOC-04.md>) | Vincular localidades numa única decisão de fronteira | LOC-03 | Aguarda | — |
| [LOC-05](<docs/planning/prompts/LOC-05.md>) | Atribuir eventos individuais no retorno | LOC-04 | Aguarda | — |
| [LOC-06](<docs/planning/prompts/LOC-06.md>) | Reconstruir obrigações, cotidiano e vida mental | LOC-05 | Aguarda | — |
| [LOC-07](<docs/planning/prompts/LOC-07.md>) | Consolidar o retorno sem reescrever o passado | LOC-06 | Aguarda | — |
| [LOC-08](<docs/planning/prompts/LOC-08.md>) | Medir ganho e fidelidade na troca de escala | LOC-07 | Aguarda | — |

### ESC

**14 · Ampliar de regiões a países e planeta.** Quem alterna entre população global e uma família precisa reconhecer o mesmo tempo, as mesmas pessoas fixadas e os mesmos fluxos.

**Saída da etapa.** Simular a carga mundial de referência sem duplicar eventos entre escalas, com páginas residentes limitadas e retorno comprovado.

**Prova exigida.** Balanços entre escalas, custo de troca de foco, uso de páginas e limites de validade.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [ESC-01](<docs/planning/prompts/ESC-01.md>) | Representar fronteiras, países e jurisdição | LOC-08 | Aguarda | — |
| [ESC-02](<docs/planning/prompts/ESC-02.md>) | Distinguir coerção, direitos e saída de instituições | ESC-01 | Aguarda | — |
| [ESC-03](<docs/planning/prompts/ESC-03.md>) | Simular acordos, conflitos e efeitos materiais | ESC-02 | Aguarda | — |
| [ESC-04](<docs/planning/prompts/ESC-04.md>) | Validar países antes da agregação mundial | ESC-03 | Aguarda | — |
| [ESC-05](<docs/planning/prompts/ESC-05.md>) | Gerar transições mundiais e choques comuns | ESC-04 | Aguarda | — |
| [ESC-06](<docs/planning/prompts/ESC-06.md>) | Sincronizar relógios e trocar a cidade em foco | ESC-05 | Aguarda | — |
| [ESC-07](<docs/planning/prompts/ESC-07.md>) | Simular mundos além da memória residente | ESC-06 | Aguarda | — |
| [ESC-08](<docs/planning/prompts/ESC-08.md>) | Conferir múltiplas histórias e a troca de escala | ESC-07 | Aguarda | — |

### BAS

**15 · Produzir um Mundo Base pronto para continuar.** Quem pedir uma história pré-simulada precisa abrir a base rapidamente, observar seu passado e seguir de qualquer revisão preservada sem repetir a formação inteira.

**Saída da etapa.** Gerar, transportar, abrir duas vezes e continuar um Mundo Base imutável com anos de história, agenda e provas de integridade.

**Prova exigida.** Manifesto de base, cronologia de geração, custos frios e comparações de continuidade.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [BAS-01](<docs/planning/prompts/BAS-01.md>) | Contratar o mundo de entrega e sua data inicial | ESC-08 | Aguarda | — |
| [BAS-02](<docs/planning/prompts/BAS-02.md>) | Gerar múltiplas sementes com isolamento de campanhas | BAS-01 | Aguarda | — |
| [BAS-03](<docs/planning/prompts/BAS-03.md>) | Pré-simular anos até o início da observação | BAS-02 | Aguarda | — |
| [BAS-04](<docs/planning/prompts/BAS-04.md>) | Indexar datas, habitantes e acontecimentos da base | BAS-03 | Aguarda | — |
| [BAS-05](<docs/planning/prompts/BAS-05.md>) | Congelar e conferir a base reutilizável | BAS-04 | Aguarda | — |
| [BAS-06](<docs/planning/prompts/BAS-06.md>) | Continuar uma base por sessões independentes | BAS-05 | Aguarda | — |
| [BAS-07](<docs/planning/prompts/BAS-07.md>) | Reduzir tempo até a primeira consulta e o primeiro passo | BAS-06 | Aguarda | — |
| [BAS-08](<docs/planning/prompts/BAS-08.md>) | Provar que a entrega continua além do horizonte | BAS-07 | Aguarda | — |

### VEL

**16 · Medir o custo real por plataforma e otimizar onde houver ganho.** Quem usa a máquina para criar mundos precisa de ganho verificável, consumo previsível e margem para continuar usando o computador.

**Saída da etapa.** Aprovar tempo ponta a ponta, vazão, latência de observação, memória e estabilidade prolongada na placa de referência.

**Prova exigida.** Amostras brutas pareadas, rastros de GPU e relatório com limites e dispersão.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [VEL-01](<docs/planning/prompts/VEL-01.md>) | Congelar o ponto de comparação antes de otimizar | BAS-08 | Aguarda | — |
| [VEL-02](<docs/planning/prompts/VEL-02.md>) | Determinar onde tempo e memória são gastos | VEL-01 | Aguarda | — |
| [VEL-03](<docs/planning/prompts/VEL-03.md>) | Reduzir bytes por entidade e acesso disperso | VEL-02 | Aguarda | — |
| [VEL-04](<docs/planning/prompts/VEL-04.md>) | Agrupar despachos sem perder capacidade de parar | VEL-03 | Aguarda | — |
| [VEL-05](<docs/planning/prompts/VEL-05.md>) | Sobrepor cópias e gravação com cálculo independente | VEL-04 | Aguarda | — |
| [VEL-06](<docs/planning/prompts/VEL-06.md>) | Medir aceleração real da criação da base | VEL-05 | Aguarda | — |
| [VEL-07](<docs/planning/prompts/VEL-07.md>) | Demonstrar estabilidade sob criação e descarte repetidos | VEL-06 | Aguarda | — |
| [VEL-08](<docs/planning/prompts/VEL-08.md>) | Certificar a revisão otimizada em reserva inédita | VEL-07 | Aguarda | — |

### LIB

**17 · Entregar o motor independente de qualquer cliente.** Quem desenvolver outro produto precisa receber uma biblioteca Rust documentada, um Mundo Base verificável e liberdade de criar o consumidor depois.

**Saída da etapa.** Em instalação limpa, um projeto externo abre, consulta, salva e continua o mundo só pela API publicada. Toda a qualificação é reproduzível.

**Prova exigida.** Pacote candidato, consumidor independente, matriz de compatibilidade e parecer final.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [LIB-01](<docs/planning/prompts/LIB-01.md>) | Estabilizar a superfície pública em Rust | VEL-08 | Aguarda | — |
| [LIB-02](<docs/planning/prompts/LIB-02.md>) | Permitir configurações externas sem executar código alheio | LIB-01 | Aguarda | — |
| [LIB-03](<docs/planning/prompts/LIB-03.md>) | Provar usos futuros com consumidores de dados | LIB-02 | Aguarda | — |
| [LIB-04](<docs/planning/prompts/LIB-04.md>) | Endurecer a leitura de arquivos e pedidos externos | LIB-03 | Aguarda | — |
| [LIB-05](<docs/planning/prompts/LIB-05.md>) | Preparar uma distribuição mínima e identificável | LIB-04 | Aguarda | — |
| [LIB-06](<docs/planning/prompts/LIB-06.md>) | Retirar o protótipo da cadeia de entrega | LIB-05 | Aguarda | — |
| [LIB-07](<docs/planning/prompts/LIB-07.md>) | Ensaiar instalação, atualização e reversão | LIB-06 | Aguarda | — |
| [LIB-08](<docs/planning/prompts/LIB-08.md>) | Emitir o parecer final do Hermeneutic Core | LIB-07 | Aguarda | — |

## Transição

A [fotografia do roteiro anterior](<ROADMAP-legacy.md>) conserva os 125 IDs, os prompts e as provas da rodada TypeScript. Na revisão `e7da73d` do protótipo, 60 tarefas haviam entrado na `main`. Elas fornecem exemplos e resultados de comparação. A contagem nativa considera apenas as fichas integradas do roteiro atual. O protótipo permanece consultável até a retirada controlada em [LIB-06](<docs/planning/prompts/LIB-06.md>).

| Trabalho salvo em 22/12/2026 | Uso no plano nativo |
| --- | --- |
| [CUL-01 · PR #158](https://github.com/frederico-kluser/ai-fantasy/pull/158) em `a5f6322`, fechado sem integração em 26/12 | Usar o cenário das normas e da influência em [ORG-01](<docs/planning/prompts/ORG-01.md>). A integração desse PR deixou de ser pré-requisito do roteiro. |
| DIL-03 em `e4ab18c` e TEC-01 em `30bd331` | Portar os pares de histórias para [COG-08](<docs/planning/prompts/COG-08.md>) e o [caso do inventor](<docs/planning/retomada-2026-12-22-inventor.patch>) para [ORG-06](<docs/planning/prompts/ORG-06.md>). |
| ECO-07 em `01a3fc9` e correção de RET-00 em `9bd7702` | Reutilizar os requisitos de propriedade em [TRC-06](<docs/planning/prompts/TRC-06.md>) e os casos de extremidades em [LOC-01](<docs/planning/prompts/LOC-01.md>). |
| OBSERV-03 em `a939150` | Preservar as comparações e lacunas em [VDA-02](<docs/planning/prompts/VDA-02.md>). O painel web fica no acervo. |
| Medições do Mac mini, pilotos, reservas e avaliações humanas | Manter identificados como históricos. As medições de aceite são novas e identificam o perfil físico usado. |
| Tarefas de site, encenação, IA, autoria e integração visual | Retiradas do produto. [API](#api) e [LIB](#lib) oferecem ao futuro cliente atos, projeções e causas em dados estruturados. |

Os identificadores acima são do [inventário da pausa](<ROADMAP-legacy.md#trabalho-salvo>). As [cinco cópias recuperadas](<docs/planning/legacy/README.md>) indicam bases presentes no Git, conteúdo e forma de conferir cada cópia. ECO-07 tinha apenas uma branch preparada. O código do protótipo permanece separado do workspace nativo.

## Protocolos de decisão

A [pesquisa sobre os mecanismos](<docs/planning/research-findings.md>) continua útil para escolher experiências. O [protocolo nativo](<docs/engineering/functional-qualification.md>) rege sua execução e seu aceite.

### E1

Dois lares e um moinho. [POP-08](<docs/planning/prompts/POP-08.md>) executa o mês, [SAV-04](<docs/planning/prompts/SAV-04.md>) retoma o dia 15 e [TRC-08](<docs/planning/prompts/TRC-08.md>) confere a década. [Cenário original](<ROADMAP-legacy.md#e1>).

### E2

Separar a mudança de proprietário, a notícia e a oferta de inovação com as mesmas oportunidades de sorteio. [ORG-07](<docs/planning/prompts/ORG-07.md>) mede o mecanismo e [VDA-07](<docs/planning/prompts/VDA-07.md>) compara décadas. [Cenário original](<ROADMAP-legacy.md#e2>).

### E3

O retorno a uma cidade precisa preservar os fatos externos e atribuir probabilidades corretas aos passados possíveis. [LOC-07](<docs/planning/prompts/LOC-07.md>) publica apenas uma trajetória reexecutada. [Cenário original](<ROADMAP-legacy.md#e3>).

#### Referência finita

[LOC-01](<docs/planning/prompts/LOC-01.md>) verifica os [casos exatos e massas](<ROADMAP-legacy.md#referência-finita>) antes de qualquer redução de escala. Possibilidade, probabilidade e falta de orçamento têm diagnósticos próprios.

### E4

[LOC-08](<docs/planning/prompts/LOC-08.md>) compara a previsão, a reconstrução e o custo total da troca de escala. Inclui falhas, preparação, certificação e retorno frio. [Cenário original](<ROADMAP-legacy.md#e4>).

### Correspondência com os marcos antigos

Os identificadores a seguir preservam os atalhos usados pelas decisões anteriores. Eles não participam da fila de execução.

#### P00

[Fundação e pesquisa anteriores](<ROADMAP-legacy.md#p00>). A nova contratação de evidências começa em [RIG](#rig).

#### LAR-07

[Primeiro mês do protótipo](<ROADMAP-legacy.md#lar-07>). O ensaio correspondente está em [POP-08](<docs/planning/prompts/POP-08.md>).

#### INT-01

[Intenção de reparar](<docs/planning/prompts/INT-01.md>). A consequência durável passa para [COG-07](<docs/planning/prompts/COG-07.md>).

#### GRP-01

[Oportunidade de falar](<docs/planning/prompts/GRP-01.md>). A disputa de turno passa para [COG-06](<docs/planning/prompts/COG-06.md>).

#### DIA-01

[Ecos de relatos](<docs/planning/prompts/DIA-01.md>). A revisão de crenças passa para [COG-02](<docs/planning/prompts/COG-02.md>).

#### COR-01

[Reação e corpo](<docs/planning/prompts/COR-01.md>). Os efeitos persistentes passam para [BIO](#bio) e [COG](#cog).
