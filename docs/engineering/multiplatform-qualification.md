# Qualificação física v3 por plataforma

[ADR 0096](<../architecture/adr/0096-portable-qualification.md>) · [Fluxo Git](<native-evidence.md>) · [Fila](<../../ROADMAP.md#dag>)

## Plano de testes

1. Repetir a auditoria v1 e v2, inclusive os recibos históricos e o limite de oito conferências. Verificar que a consulta de quitação aponta a mais antiga, mesmo com fila cheia, e recusa a ausência de pendências.
2. Propor recibos de Metal e CUDA em históricos Git descartáveis. Verificar proposta, integração e preservação da conferência. Recusar versão, contrato, perfil ou artefato trocado, caso omitido, matriz incompleta, controle negativo duplicado, documento alterado e simulação apresentada como placa.
3. Exercitar a GPU local com supervisão e identificar o alcance da execução. Uma execução de diagnóstico só prova os casos efetivamente medidos.

## Como decidir

Desde VRM-01, uma execução física válida em **um** dos perfis abaixo basta para concluir a ficha. A escolha depende do que o dispositivo e o adaptador já conseguem executar. O resultado vale para a revisão, os casos e a plataforma medidos. Os controles cumulativos da [versão 1](<gpu-qualification.md#controles-cumulativos>) e a ordem da [versão 2](<functional-qualification.md#como-avançar>) continuam em vigor. Em exigências específicas da RTX nas fichas, aplicar as equivalências desta versão. Preservar os textos, critérios, evidências e limites originais para consulta.

| Perfil | Plataforma e módulo principal | Prova de identidade |
| --- | --- | --- |
| `metal-apple-m1` | Apple M1, macOS e Metal. Biblioteca compilada a partir do Rust revisado. | Registrar o SHA-256 dos bytes da biblioteca carregada, o manifesto da compilação e os identificadores das ferramentas do [perfil M1](<native-metal.md>). Conferir com `LIBRARIES` em [build.py](<../../kernels/metal/build.py>) da árvore ensaiada. |
| `cuda-rtx-4070-laptop` | RTX 4070 Laptop, Linux e CUDA. PTX revisado para a arquitetura da placa. | Conferir o SHA-256 do PTX com o manifesto e os bytes da [árvore revisada](<../../kernels/probe/reviewed/>). Registrar o driver e o artefato carregado. |

Em VRM, o módulo principal é `memory`. Identificar também cada módulo auxiliar e suas entradas no anexo. Outras placas compatíveis podem executar as operações suportadas. Para admitir novo perfil no verificador, registrar previamente adaptador, contrato de memória, artefatos revisados, instrumentos e testes que rejeitem confusão entre plataformas.

- `cargo xtask roadmap next` continua a consultar a próxima ficha de desenvolvimento. `cargo xtask roadmap qualify` consulta a primeira **conferida** para quitação, inclusive com oito vagas ocupadas. Ambos exigem a árvore integrada, confirmação no GitHub e ausência de regressão. Sem pendência, o segundo comando informa que não há quitação. A primeira disponível admite aceite direto quando todas as anteriores estiverem concluídas.
- Manter um PR por ficha, T1 a T3, os controles negativos, A1 a A3 e as tentativas com falha. Comparar resultados com os vetores congelados e com a conferência anterior. Comparar os dados lógicos entre arquiteturas e identificar os binários separadamente. Na troca de plataforma, repetir os controles cumulativos, os caminhos anteriores consumidos e a reconstrução do estado em uso.
- Manter os recibos RIG v1 e a leitura v2. A conferência funcional v2 no simulador continua opcional e ocupa uma vaga. Seu campo histórico `rtx` enumera as medições a repetir no perfil físico escolhido. Preservar o vínculo da simulação após quitação. Uma divergência, um caso omitido ou uma prova inacessível bloqueia a sequência.
- Registrar tempos, custo por carga e limites por perfil. Para metas de velocidade específicas da RTX, publicar o resultado observado e a distância até a meta. O ganho de velocidade isolado deixa de condicionar o avanço em v3. Cumprir toda a matriz e os limites de segurança, incluindo prazos de resposta, é obrigatório. Em LIB, só anunciar plataformas, tamanhos e desempenho reproduzidos no pacote entregue.

## Medição física

Executar uma única carga supervisionada por vez. Identificar placa, sistema, driver, versões das ferramentas, origem do módulo, comandos, códigos de saída e horários relativos. Aplicar o [orçamento comum](<gpu-qualification.md#orçamento-verificável>) com monitor independente, admissão antes das reservas, recuo sob pressão e preservação da última revisão confirmada. Conferir as regras por plataforma.

- CUDA mantém a contabilidade de VRAM dedicada e RAM, inclusive memória fixada, e os diagnósticos do protocolo original.
- No M1 usar os [sensores e limites de memória unificada](<native-metal.md#supervisão>). Contar cada reserva compartilhada uma vez no total e aplicar separadamente os tetos de RSS e do dispositivo. Medir o consumo visível antes e após o contexto, as alocações vivas, a variação por fase, a liberação e as margens do sistema e do conjunto recomendado. Identificar separadamente o que cada sensor cobre. Recusar pressão, leitura inválida ou atrasada e preço insuficiente.
- Para VRM-01 no M1 repetir os sete tamanhos, três larguras e dois modos de leitura da [conferência](<../evaluation/2026-12-28-vrm-01-sim.md>), verificar as cinco fases de cada caso, a liberação, as quatro recusas de contagem, os negativos e os limites aritméticos da ficha. O ensaio de 257 linhas do diagnóstico local cobre apenas parte dos caminhos.
- Desde VRM-08 exigir verificações independentes de limites, inicialização, corridas e sincronização. Para CUDA usar as quatro ferramentas do Compute Sanitizer. Para Metal usar validação de shaders e instrumentação específica para toda categoria ainda sem cobertura. Cada detector precisa apontar seu controle negativo isolado na GPU e aprovar o caso íntegro. Exigir também propriedade das escritas globais, balanço de recursos e equivalência de saídas entre geometrias. A simples ativação de uma camada de validação é insuficiente.

## Recibo físico

Usar os vínculos e os dois commits do [procedimento Git](<native-evidence.md#como-montar-a-prova>). No bloco abaixo substituir cada valor pelos dados da execução. Manter a ordem e o sufixo `-gpu`.

```text
receipt=1
id=VRM-01
protocol=3
contract=0096
pr=número do PR
base=SHA da base integrada
revision=SHA da revisão ensaiada
tree=SHA da árvore ensaiada
profile=metal-apple-m1
module=SHA-256 do módulo principal
attachment=docs/evaluation/AAAA-MM-DD-vrm-01-gpu.txt
blob=objeto Git do anexo
T1=aprovados/planejados
T2=aprovados/planejados
T3=aprovados/planejados
negative=aprovados/planejados
A1=T1,T3
A2=T2
A3=T2
decision=pass
```

O anexo começa por quatro linhas com `id`, `revision`, `module` e `profile`, nessa ordem, com o mesmo formato e os mesmos valores do recibo. Seguem as séries `T1`, `T2`, `T3` e `negative`, cada uma numerada desde 1, sem lacunas. Usar, por exemplo, `negative.1=pass recusa observada e localização do registro`. Guardar depois os dados brutos. O verificador confere os vínculos Git, a identidade declarada do módulo, os totais e a estrutura das séries. A revisão confere a coleta real, o universo de casos, a correspondência com o programa carregado e a suficiência das medições.
