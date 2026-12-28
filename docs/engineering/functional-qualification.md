# Qualificação nativa v2 — conferir antes da sessão na RTX

**Decisão de 28/12/2026.** [D-48](<../planning/decisions.md#motor-nativo-em-rust-e-gpu>) e [ADR 0094](<../architecture/adr/0094-mac-functional-check.md>) autorizam adiar apenas as provas que dependem da RTX. Esta versão altera a liberação do desenvolvimento a partir de VRM-01. Preserva o [protocolo v1](<gpu-qualification.md>), os oito recibos RIG, os limites, os controles cumulativos e o aceite físico. Na ficha, o pré-requisito integral e a cláusula de bloqueio continuam regendo o aceite.

## Como avançar

1. Consultar [a fila](<../../ROADMAP.md#dag>) com `cargo xtask roadmap next` na `main` integrada. Preparar os três testes, os controles negativos e a lista do que só a placa mede. Trabalhar em um ID por PR.
2. Seguir o [procedimento de evidência](<native-evidence.md#como-montar-a-prova>). Para conferir, executar no Mac os testes do host e os casos funcionais de T1 a T3 no PTX revisado. Identificar o simulador, sua versão e integridade, o ambiente isolado sem rede, os módulos, as entradas e as saídas. Manter repositório somente para leitura no ensaio. Incluir os controles negativos e justificar cada falha plantada que escapou.
3. Se os resultados funcionais passarem, propor `Conferida` com o relatório abaixo. Manter A1 a A3 desmarcados. Só o squash com CI verde e a confirmação online liberam a próxima ficha. Uma candidata em PR aberto nunca libera a seguinte.
4. Conservar em ordem um prefixo de concluídas e até oito conferidas consecutivas. Depois vem uma única ficha disponível, em andamento ou bloqueada. As demais aguardam. Ao chegar a oito, deixar todas as seguintes em `Aguarda`. O verificador indica o ID mais antigo a quitar. Uma ficha com provas exclusivamente físicas exige a RTX. VDA-04, VEL-01, VEL-07, VEL-08 e o parecer final LIB-08 exigem recibo direto. RIG mantém a versão 1.
5. Na RTX, executar **uma carga supervisionada por vez**, em ordem. Repetir todos os testes, controles e medições cabíveis na revisão que será certificada. Comparar cada resultado funcional com a placa e explicar a identidade dos artefatos. Manter todas as tentativas. Uma falha suspende a sequência e todos os consumidores. Divergência com a placa suspende também o uso do simulador até correção e revalidação.
6. Para quitar, abrir um PR da primeira conferida na branch da ficha, recriada após o squash se necessário. Preparar a revisão ensaiada com o plano de coleta e as correções necessárias. Anexar novo recibo físico, marcar os critérios e preservar a conferência anterior. Cada quitação libera uma vaga. O mesmo PR não adianta outra ficha. Também se pode concluir diretamente na RTX quando não há dívida anterior.

Uma prova funcional ausente, CI pendente, regressão conhecida ou resultado inconclusivo continua bloqueante. Aplicam-se os [limites de segurança](<gpu-qualification.md#máquina-e-limites-de-memória>) em toda carga física. A biblioteca exige GPU. O simulador fica fora da distribuição. Nenhuma conferência conta para aceite, marco, anúncio de desempenho ou entrega.

## Registro funcional

Na coluna de evidência usar `[Simulação](<docs/evaluation/AAAA-MM-DD-vrm-01-sim.md>) · [#N](https://github.com/frederico-kluser/ai-fantasy/pull/N)` com data, ID e PR reais. Usar um bloco `text` único, com campos na ordem abaixo. Os totais do exemplo representam casos funcionais, inclusive quando só a placa mede o critério final.

```text
functional=1
id=VRM-01
protocol=2
contract=0090
pr=número do PR
base=SHA da base integrada
revision=SHA da revisão ensaiada
tree=SHA da árvore ensaiada
profile=PantheonSim/0.2.3
module=SHA-256 do PTX no manifesto revisado da árvore
attachment=docs/evaluation/AAAA-MM-DD-vrm-01-sim.txt
blob=objeto Git do anexo
T1=1/1
T2=1/1
T3=1/1
negative=1/1
rtx=T3, picos com e sem leitor, limites e supervisão
decision=checked
```

O anexo começa assim, com os valores completos do relatório. Numerar sem lacunas todos os casos de cada série, com a saída observada ou sua localização. Guardar os dados brutos depois da matriz. Um ensaio de reserva no simulador só demonstra o comportamento lógico. Os picos físicos de T3 ficam explicitamente em `rtx`.

```text
id=VRM-01
revision=SHA da revisão ensaiada
module=SHA-256 do PTX
profile=PantheonSim/0.2.3
T1.1=pass resultado do desenho
T2.1=pass resultado da recusa
T3.1=pass resultado funcional das fases
negative.1=pass erro induzido detectado
```

## Aceite físico

Conservar o [formato do recibo](<native-evidence.md#como-montar-a-prova>) com `receipt=1`, `protocol=2`, `profile=rtx-4070-laptop`, matriz completa, A1 a A3 e `decision=pass`. Repetir o perfil também no anexo físico imediatamente após `module`. Usar o sufixo `-gpu` e o vínculo na ficha. Na quitação, a coluna de evidência contém o novo vínculo de recibo seguido de `<br>` e do vínculo original de simulação. Ambos continuam auditáveis.

O verificador confere estrutura, origem Git, revisão, manifesto do PTX simulado, contagens e ordem. A revisão humana confere o universo de casos, as justificativas, os dados brutos e a execução real. A autorização de desenvolvimento não certifica uma medição.

## Plano de testes do verificador

1. Dada a fila real com oito recibos v1, a auditoria continua reconhecendo o prefixo e nenhuma conferência. Com uma conferência integrada, só a próxima ficha fica disponível. Um PR em revisão não libera a sucessora.
2. Com sete conferências, admitir a oitava. Com oito, bloquear a nona e indicar a dívida mais antiga. Um recibo físico dessa ficha reabre uma vaga. Recusar quitação fora de ordem, perda de evidência, salto, duas transições no mesmo PR e encerramento por simulação.
3. Em históricos Git descartáveis, testar proposta, squash, auditoria, quitação e preservação da conferência. Rejeitar arquivo solto, anexo alterado, PTX sem manifesto revisado, caso funcional omitido, controle negativo ausente, critério marcado antes da hora, troca de perfil, relatório de simulação como recibo e alteração da versão do protocolo. Repetir os controles anteriores de regressão, árvore e CI.
