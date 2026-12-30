# ADR 0096 — Qualificar a execução por plataforma

- **Decisão de 30/12/2026** · [D-50](<../../planning/decisions.md#motor-nativo-em-rust-e-gpu>)
- **Aplica-se a** recibos físicos a partir de VRM-01, conforme a [qualificação v3](<../../engineering/multiplatform-qualification.md>).

## Contexto

O [ADR 0095](<0095-local-gpu.md>) permite usar a GPU da máquina. O protocolo anterior só reconhecia uma placa NVIDIA para o aceite. O mantenedor prioriza terminar o motor com suporte a diferentes GPUs e preservar os resultados em cada uma. Extrair o desempenho máximo de uma placa específica tem prioridade menor.

## Decisão

Uma ficha pode obter aceite em uma GPU física com perfil habilitado. A execução seleciona um dispositivo compatível por vez. A biblioteca continua a executar a simulação inteira na GPU. As regras e os vetores de resultado são comuns. As ferramentas de diagnóstico, a contabilidade de memória e as medições identificam a plataforma. As metas exclusivas de rendimento da RTX só determinam alegações de desempenho dessa placa. Continuam obrigatórios o trabalho completo, a medição, a correção, a segurança e os prazos de supervisão.

A primeira dupla de perfis reúne Metal no M1 e CUDA na RTX 4070 Laptop. A fila registra o resultado da ficha para o perfil ensaiado. Antes de distribuir uma plataforma, comprovar nessa plataforma todos os caminhos necessários ao pacote e repetir os controles cumulativos. Uma mudança de perfil exige revalidar os pré-requisitos que a nova execução usa. Uma lacuna limita as capacidades anunciadas e bloqueia a entrega que dependa delas.

## Consequências

As oito provas RIG continuam no protocolo original. As conferências v2 mantêm seus anexos e sua ordem. A versão 3 vincula perfil, módulo e controles negativos à revisão ensaiada. Suporte a outras placas exige um adaptador compatível, identificação do artefato e provas próprias. O uso simultâneo de várias GPUs fica fora desta decisão.
