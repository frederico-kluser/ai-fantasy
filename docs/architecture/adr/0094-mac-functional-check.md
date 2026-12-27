# ADR 0094 — Conferir os kernels no Mac mini antes do aceite na placa

- **Estado** — proposto em 26/12/2026. Nada desta página vale antes da decisão do mantenedor.
- **Vínculos** — [motor nativo](<0090-native-gpu-engine.md>), [protocolo de aceite](<../../engineering/gpu-qualification.md>), [D-45 e D-47](<../../planning/decisions.md#motor-nativo-em-rust-e-gpu>) e [ensaio que fundamenta a proposta](<../../evaluation/2026-12-26-mac-simulator.md>).

## Contexto

Cada ficha da fila exige uma execução na RTX 4070 Laptop. A placa está em um notebook com dois sistemas, e o aceite pede Linux. Em 26/12 o mantenedor pediu que tudo rodasse e fosse validado no Mac mini, para poupar esse computador. O Mac mini tem um Apple M1 e não executa CUDA. Com as regras atuais a fila para em VRM-01 até alguém reiniciar o computador em Linux, e a parada se repete em cada uma das 128 fichas restantes.

O [ensaio de 26/12](<../../evaluation/2026-12-26-mac-simulator.md>) mediu até onde o Mac chega. O PTX construído no macOS saiu igual ao revisado, byte a byte. Um simulador do driver CUDA em CPU carregou esses mesmos bytes e repetiu, nas 48 famílias de regras, os resultados que a placa deu em 23/12. O ensaio não mede tempo, memória da placa, driver nem supervisão.

## Decisão proposta

1. **Dois estados com nomes diferentes.** `Conferida` significa que os testes funcionais da ficha passaram no simulador, com o PTX revisado. `Concluída` continua a exigir o recibo da RTX. O roteiro mostra as duas contagens e nunca as soma.
2. **Registro próprio.** A conferência gera um arquivo `AAAA-MM-DD-<id>-sim.md` com simulador, versão, resumo do PTX, casos e controles negativos. O verificador da fila recusa esse arquivo no lugar de um recibo.
3. **A fila avança com limite.** Uma ficha conferida libera a seguinte. Com oito fichas conferidas sem recibo, o tamanho de uma etapa, a fila para até a próxima sessão na placa.
4. **O que o simulador não prova fica aberto.** Critérios de tempo, VRAM medida, energia, compilação pelo driver e supervisão aparecem na ficha como pendentes da placa, junto com os controles cumulativos que pedem execução física. Uma ficha feita só desses critérios não pode ser conferida.
5. **A dívida é paga em ordem.** A sessão na RTX executa as provas acumuladas na ordem da fila. A primeira falha reabre a ficha responsável e suspende todas as posteriores.
6. **Nada sai com dívida aberta.** Nenhuma versão, número de desempenho ou marco, de API-08 a LIB-08, é anunciado enquanto faltar um recibo.
7. **O produto não muda.** A biblioteca continua a exigir a GPU e a recusar a execução sem ela. O simulador é ferramenta de teste e não entra no pacote.

## Alternativas

| Caminho | O que se ganha | O que se perde |
| --- | --- | --- |
| Manter a regra atual | Cada ficha integrada já foi provada na placa. | A fila só anda quando o computador reinicia em Linux, ao menos uma vez por ficha. |
| Conferir no Mac, com dívida limitada | A fila anda sem ocupar o computador. A placa é usada em sessões curtas, uma por etapa. | Um defeito que só a placa mostra pode aparecer até oito fichas depois e obrigar a refazer trabalho. |
| Alugar uma placa da mesma arquitetura | Compilador e driver verdadeiros, sem ocupar o computador. | Custo por hora e outro modelo de placa. O código sai da rede local. A medição na RTX 4070 Laptop continua necessária. |
| Traduzir os kernels para Metal | Usa a GPU do próprio Mac e pode ser mais rápido que o simulador. | Um tradutor novo para manter e validar, com um segundo compilador capaz de introduzir erros próprios. |

A segunda opção é a recomendada.

## Regras que mudariam

| Regra atual | Mudança |
| --- | --- |
| [D-47](<../../planning/decisions.md#motor-nativo-em-rust-e-gpu>), que impede o avanço se faltar uma prova | O avanço passa a ser permitido com a prova da placa pendente, até oito fichas. |
| [Controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) de RIG-05 a RIG-07 e de VRM-08 | A execução física e as auditorias de memória na placa ficam para a sessão da etapa. |
| [Guia dos agentes](<../../planning/prompts/README.md#3-durante-a-tarefa>), que proíbe atestar a placa com uma execução no host | A proibição permanece para o recibo. A conferência recebe outro nome e outro registro. |
| [ADR 0090](<0090-native-gpu-engine.md>), que não promete execução no Mac mini | Continua valendo para o produto. |

## Consequências e custos

- O protocolo ganha uma versão 2, que preserva a anterior, e as decisões recebem uma entrada nova que limita D-47, com data e origem.
- `cargo xtask roadmap` passa a conhecer o estado `Conferida`, o limite de oito e o registro de simulação. Os testes do verificador vêm antes.
- O arnês do ensaio vira uma ferramenta versionada, separada do supervisor e fora do pacote distribuído.
- O simulador é um programa de terceiros. Ele roda em contêiner sem rede, com o repositório montado somente para leitura e o resumo do arquivo conferido.

## Alcance e limites

Uma triagem dos critérios aponta 22 fichas com ao menos um que só a placa prova. São VRM-01, VRM-02, VRM-07, DET-05, GEO-08, VDA-04, VDA-06, VDA-08, LOC-08, ESC-08, BAS-07, as oito de VEL e LIB-06 a LIB-08. Pela velocidade medida, o alcance prático termina perto de VDA-04. Dali em diante os ensaios simulam vilas inteiras por décadas, e o simulador é centenas de vezes mais lento que a placa.

O simulador só ajuda se acusar um kernel errado. No [controle negativo](<../../evaluation/2026-12-26-mac-simulator.md#falhas-plantadas>), as referências atuais perceberam 86 de 156 falhas plantadas no PTX. As outras passam por trechos sem caso de referência ou não têm efeito, e a placa usa os mesmos casos. Cada conferência futura repete esse controle no módulo alterado e justifica as falhas não percebidas.

Concordar com a placa nestas 48 famílias não garante concordância nas próximas. A primeira sessão na RTX depois da adoção compara os dois resultados caso a caso. Uma divergência encerra o uso do simulador até a causa ser encontrada.
