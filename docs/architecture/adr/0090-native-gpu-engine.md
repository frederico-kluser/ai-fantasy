# ADR 0090 — Executar o Hermeneutic Core em Rust nativo com simulação integral na GPU

- **Estado** — direção aceita pelo maintainer em 22/12/2026. Implementação e desempenho ainda sem homologação.
- **Escopo** — [D-44 a D-47](<../../planning/decisions.md#motor-nativo-em-rust-e-gpu>), [roteiro ativo](<../../../ROADMAP.md>) e [protocolo de aceite](<../../engineering/gpu-qualification.md>).
- **Transição** — substitui a escolha de produto e plataforma dos ADRs [0013](<0013-product-is-a-conversation-simulator.md>) e [0014](<0014-typescript-core-and-local-web.md>) para o novo motor. Os contratos de [autoridade](<0016-engine-decides-models-translate.md>), [reprodução](<0017-determinism-replay-and-forced-paths.md>) e [perspectiva](<0023-perspective-and-report-source.md>) continuam relevantes.

## Contexto

O maintainer quer construir primeiro um motor reutilizável. O caso central é entregar uma história pré-simulada que possa ser examinada e continuada. A execução anterior ligava o produto a um navegador. Sua medição de [um ano no Mac mini](<../../evaluation/2026-12-22-vil-03-village-pilot.md>) qualifica apenas aquele ensaio. A equipe precisa de outra base de medição para geração, memória e persistência.

A decisão recupera Rust por outro caminho. O [ADR 0002](<0002-rust-flecs-deterministic-core.md>) permanece histórico. Flecs, um cliente gráfico, uma simulação regional na CPU e uma porta WebAssembly não entram por consequência da escolha de linguagem.

## Decisão

Todo código de produto mantido pelo projeto, inclusive kernels de simulação, será Rust. A primeira plataforma é Linux x86-64 com NVIDIA GeForce RTX 4070 Laptop GPU. A via escolhida é compilar Rust de dispositivo para PTX, arquitetura `sm_89`, e usar a API do driver por um adaptador Rust auditável. A cadeia de compilação e o driver do fabricante continuam pré-requisitos externos. PTX é artefato gerado. Não haverá regras escritas à mão em C++, CUDA C, WGSL ou linguagens de script.

A [documentação do alvo Rust](https://doc.rust-lang.org/rustc/platform-support/nvptx64-nvidia-cuda.html) orienta o uso de `no_std`, do ligador de bitcode e da mesma arquitetura em todas as dependências, incluindo `core`. O ensaio [RIG-06](<../../planning/prompts/RIG-06.md>) fixa a revisão de nightly e os componentes do alvo. A presença de `sm_89` na lista do compilador local apenas motivou a escolha. Compilar, carregar, executar e reproduzir um módulo são provas separadas. A ausência de suporte bloqueia o avanço. Alterar a cadeia exige repetir essas provas mantendo kernels Rust e execução na GPU.

### Fronteira de execução

| Componente previsto | Responsabilidade | Proibido |
| --- | --- | --- |
| `crates/engine` e `crates/protocol` | API Rust, validação estrutural, autorização da sessão, entrega de cópias imutáveis e erros. | Escolher ação, vencedor, elegibilidade social ou valores simulados. |
| `crates/driver` e `crates/memory` | Dispositivo, orçamento, filas, eventos, cópias, posse e liberação de recursos. | Ordenar eventos do mundo segundo disponibilidade física ou improvisar processamento no host. |
| `crates/schema` e `crates/world-schema` | Tipos de tamanho fixo, escalas, campos e versões. | Depender de ponteiros, alinhamento implícito ou preenchimento não inicializado. |
| `kernels/` | Geração, desenho territorial, evolução, calendário, aleatoriedade, disputas, transações, perfil regional, reconstrução, índices, filtros, projeções e selos de estado. | Rede, arquivos, dependência de tempo físico, decisões por ordem de chegada das threads. |
| `crates/archive` e `crates/page-store` | Integridade dos bytes, gravação, leitura, transporte e recuperação de gerações publicadas. | Completar um passado, corrigir saldos ou ressuscitar um efeito sem recibo do dispositivo. |
| `crates/world-builder` | Orquestrar formação, lotes, pausa e empacotamento. | Fabricar decisões, populações ou anos intermediários para acelerar a entrega. |
| `xtask`, `benches/` e `examples/` | Qualificação, observação e prova de integração. | Tornar uma simulação de referência em CPU um caminho de produção ou um substituto de aceite físico. |

Os caminhos acima são alvos de planejamento. A biblioteca deve funcionar sem React, TypeScript, Node, navegador, rede, modelos, chave de API, servidor ou janela. Ferramentas do repositório antigo podem permanecer durante a transição. Um teste em CPU pode validar formatos, bytes, aritmética de orçamento, vetores fixos e relatórios. As trajetórias e os dois lados de comparações de simulação executam na GPU.

## Como uma revisão avança

1. **Admitir.** O host confere versão e tamanhos do pedido, reserva o orçamento completo e identifica a revisão alvo. O dispositivo calcula o conjunto ativo, os próximos prazos e o tamanho das saídas.
2. **Propor.** Cada kernel lê a revisão aceita e produz propostas identificadas por instante, fase, entidade, causa e versão. A disponibilidade de um recurso da máquina nunca altera a preferência de um morador.
3. **Resolver.** Contar, calcular prefixos, ordenar por chave total e agrupar conflitos. Cada faixa tem dono de escrita ou redução inteira especificada. Efeitos causais posteriores aguardam a barreira apropriada. Ordenação, redução e validação semântica pertencem à GPU.
4. **Conferir.** Verificar na GPU invariantes, contagens, referências, tetos lógicos e resumos canônicos. Confirmar erros do lançamento e do término assíncrono. Uma falha descarta a candidata, conserva a raiz publicada e registra a última revisão durável.
5. **Publicar.** Trocar uma raiz por vez, expondo apenas páginas validadas. O estado confirmado na sessão e a última revisão persistida têm números distintos e visíveis. Uma resposta de salvamento depende de gravação e sincronização completas.
6. **Observar.** O cliente pede uma projeção limitada por época, perspectiva e bytes. O kernel filtra antes de transferir. Uma consulta nunca consome sorteio, cria fato, promove hipótese ou prolonga indefinidamente a retenção em VRAM.

O leitor pode inspecionar metadados já exportados sem GPU. Gerar um recorte novo de domínio, reconstruir um intervalo, criar ou continuar um mundo requer a placa. Quando faltar capacidade, paginar com fronteiras conferidas ou recusar antes de publicar. Uma simulação integral de região usada para substituir uma aproximação sem suporte também ocorre na GPU.

## Modelo de memória e falhas

- Dispor dados por colunas e páginas. Distinguir ID estável de posição, geração de alocação de revisão do mundo e referência de arquivo de ponteiro do dispositivo. Todos os intervalos usam aritmética verificada antes de virarem endereços.
- Proibir `unsafe` na fachada e nas regras de domínio. Limitar as exceções às ligações do driver e primitivas de dispositivo auditadas. Cada ocorrência precisa declarar alinhamento, inicialização, validade, exclusividade, sincronização e teste que exerce seus limites.
- A conclusão de uma chamada no host não libera a memória de um kernel em voo. Vincular empréstimos a eventos de conclusão. Impedir reuso antes da última leitura e manter contador de recursos. Com contexto inválido, cancelar a sessão, isolar o executor e recuperar pelo último checkpoint íntegro.
- Validar o orçamento na admissão e continuamente. A [API de memória da NVIDIA](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__MEM.html) fornece observações do dispositivo. Tratar toda leitura como instantânea e toda alocação como falível. Conservar limites próprios mesmo com memória livre.
- Usar o [Compute Sanitizer](https://docs.nvidia.com/compute-sanitizer/ComputeSanitizer/index.html) junto a sentinelas, verificação da posse de cada escrita global e repetição com outras geometrias. O detector de corridas em memória compartilhada não estabelece segurança global de um algoritmo.
- Reabertura exige manifesto, páginas, regras, agenda, restos, fatos e endereços de sorteio compatíveis. Preservar originais. Instalação, abertura de pacote já validado e continuação são operações mensuradas separadamente.

## Consequências e alternativas

A primeira versão depende de GPU NVIDIA qualificada. A escolha permite especializar e medir um único alvo, ao custo de portabilidade e manutenção da cadeia Rust de dispositivo. Não há promessa de execução no Mac mini. Eventos escassos e cópias pequenas podem custar mais que o cálculo. Por isso a aprovação mede a criação de uma base utilizável e cada etapa de ponta a ponta.

Uma porta apenas de funções lentas deixaria parte da evolução no host. Um caminho automático para processador esconderia ausência de cobertura na placa. Um cliente gráfico acoplaria a primeira entrega a uma aplicação específica. Essas alternativas ficam fora do contrato. Uma arquitetura futura deve conservar o formato observável e passar novamente pelo protocolo.

## Critérios de verificação

- O inventário de regras identifica entrada Rust do kernel, módulo, teste na GPU e recibo de execução para toda mutação. Nenhuma transição pode existir exclusivamente no host.
- A mesma receita, versões e entradas reproduzem estado, agenda, efeitos e sorteios sob paginação, reabertura e consulta. Sem GPU compatível, a criação e o avanço falham de modo explícito.
- A matriz de pressão, falha, retomada, sanitização e desempenho da [qualificação](<../../engineering/gpu-qualification.md>) é obrigatória para o perfil anunciado.
- [LIB-07](<../../planning/prompts/LIB-07.md>) ensaia o que será entregue em ambiente limpo. [LIB-08](<../../planning/prompts/LIB-08.md>) identifica a versão realmente aprovada e seus limites.

Documentação técnica externa consultada em 22/12/2026. O perfil de construção registrará as versões efetivamente verificadas.
