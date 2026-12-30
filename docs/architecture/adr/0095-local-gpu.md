# ADR 0095 — Executar na GPU disponível e qualificar cada plataforma

- **Estado** — direção de produto definida em 30/12/2026. Cobertura parcial no Apple M1.
- **Escopo** — [D-49](<../../planning/decisions.md#motor-nativo-em-rust-e-gpu>), [produto](<../../product.md>) e [protocolo Metal](<../../engineering/native-metal.md>).

## Contexto

A máquina do usuário tem uma GPU Apple M1. O caminho original do [ADR 0090](<0090-native-gpu-engine.md>) exige NVIDIA e Linux. O simulador do [ADR 0094](<0094-mac-functional-check.md>) permite conferir instruções PTX no Mac, mas não usa a GPU Apple para simular o mundo.

## Decisão

O motor deve usar a GPU disponível na máquina por uma interface nativa compatível. O primeiro caminho adicional é Metal no macOS. A escolha do dispositivo depende da plataforma, das capacidades e do kernel solicitado. A falta de uma combinação compatível produz erro antes de entregar qualquer estado. A CPU conserva as responsabilidades de controle, transporte e supervisão.

Um único fonte Rust define cada regra. A primeira ponte Metal aceita três entradas revisadas e verifica os resumos do fonte, do LLVM IR e da biblioteca. A ponte de compilação em Python fica fora da execução. O programa cliente e as chamadas ao driver continuam em Rust. A versão inicial de `LocalGpu` expõe a operação comum de contador. Os cenários que dependem de outras operações continuam na interface CUDA.

O perfil físico registra plataforma, placa, compilador, código gerado, limites da máquina e casos medidos. Cada perfil precisa comprovar suas operações. O perfil RTX segue como referência para os recibos v2 já definidos. O perfil Metal terá de demonstrar os mesmos critérios de cada ficha, incluindo pressão, falha, recuperação e identidade dos resultados. A inclusão de um novo tipo de recibo no verificador exige versão própria e testes de rejeição cruzada. As medições de um perfil não podem quitar o outro.

## Consequências

O Mac pode executar operações nativas sem PTX externo ou máquina virtual. A distribuição das funções entre threads pode variar, mas os dados publicados precisam coincidir. A fronteira de compilação exige repetir a qualificação ao mudar compilador ou kernel. Antes de ampliar a carga, medir memória unificada, comparar os vetores por operação e implementar o controle de interrupção correspondente. A tabela de [cobertura](<../../engineering/native-metal.md#cobertura>) delimita as funções disponíveis.
