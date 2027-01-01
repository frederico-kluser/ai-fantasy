# ADR 0099 — Desenvolver a sociedade local enquanto a portabilidade aguarda hardware

**Estado** · Expansão autorizada em 01/01/2027 pela [D-54](<../../planning/decisions.md#sociedade-viva-para-jogos>).

## Contexto

A proposta inicial usava a ida e volta entre Metal e CUDA como referência para todas as extensões. A primeira prova integrada do [mercado](<../../evaluation/poc/JOG-03.md>) já permite comparar observação, intervenção e retomada no M1. A [coleta parcial do relógio](<../../engineering/native-clock-profiles.md>) depende de uma RTX 4070 Laptop para conferir o segundo perfil.

## Decisão

A [fila vigente](<../../../ROADMAP.md#dag>) conserva as 18 fichas originais. FUT-01, FUT-02 e FUT-03 partem de JOG-03. As outras treze fichas seguem suas dependências funcionais. A [especificação](<../../engineering/society-dag.md#expansão-local>) define os casos adicionais. Cada entrega requer os três testes da ficha, execução física supervisionada no perfil local, controles cumulativos e evidência de repetição. A integração e a consulta online precedem a abertura de dependentes.

Preservar uma fonte Rust para cada regra e a fronteira de execução do [ADR 0090](<0090-native-gpu-engine.md>). Uma operação indisponível no dispositivo escolhido deve falhar explicitamente, antes de publicar estado. Os controles sobre CUDA existentes continuam obrigatórios. A expansão segue a [qualificação por perfil](<0096-portable-qualification.md>).

## Consequências

FUT-16 mede os futuros da vila e o custo local da história. Para o perfil ensaiado, registrar a carga de 100 pessoas por 30 dias e uma segunda população admitida, variar concentração e duração separadamente e publicar tempos, memória e limites. Registrar inclusive os casos em que o evento investigado não ocorreu.

POR-01 conserva a referência e os vetores do relógio. POR-02 ainda exige a transferência dos arquivos entre dispositivos nos dois sentidos e medições em duas escalas. A compatibilidade de extensões também precisa dessa comparação na mesma revisão antes de qualquer afirmação sobre dois perfis. Os resultados do M1 permanecem identificados separadamente.
