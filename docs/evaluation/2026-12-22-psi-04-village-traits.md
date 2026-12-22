# Verificação da formação de traços

**PSI-04 · 2026-12-22.** Árvore de trabalho sobre `cbb584c`. O
[caso de duas casas](<../../eval/village/traits/README.md>) usa o
[perfil de formação 1](<../engineering/village-traits.md>) e os documentos
v1 de vida, família, arquivo, impressões e experiências. A única chave
de sorteio é a da família, com partes 101 e 202. A entrada de ensino é
fixa. A execução encerra por horizonte em 630.720.000 s, vinte anos do
calendário sintético.

## Critérios e controles

| Entrada | Esperado | Observado |
| --- | --- | --- |
| Uma prática direta na infância | Resposta passageira | Tendência e valor efetivo positivos no recebimento. Ambos voltaram a zero na vida adulta, sem mudança fixa. |
| Duas séries de 25 lições para 2, com troca de cuidador | Uma mudança explicável e limitada | As amostras 8 a 49 forneceram 42 práticas qualificadas entre 189.163.200 e 189.262.800 s. A tendência atingiu 9.864 antes da perda diária. O fechamento em 189.302.400 s moveu a empatia de 0 a 500. |
| As mesmas predisposições de 2 sem acesso às lições | Isolar o efeito do ensino | As sensibilidades ficaram idênticas. Aos 21 anos, os traços de empatia foram 500 e 0. A tendência já tinha voltado a zero nos dois casos. |
| Irmão 8 criado em outra casa, sem aulas | Não herdar a resposta de 2 | Empatia e tendência permaneceram em zero. A filiação não concedeu experiência. |
| Mesma lição de 3, sem o ajuste de cuidador para os dois irmãos | Possibilidade de trajetórias distintas | Tendências de 773 e 910 ao fim do primeiro dia de aulas. |
| Mudança de cuidador no segundo de uma lição | Aplicar o vínculo da data correta | O peso adicional cessou para o informante anterior e passou ao reconhecido após a troca. |
| Práticas concentradas em torno da meia-noite | Recusar a consolidação precoce | Mesmo com 30 ou mais exemplos qualificados em dois dias, o intervalo curto manteve o traço em zero. |
| Ameaça simultânea em PSI-03 | Preservar pressão e personalidade em campos próprios | Medo 10.000 e pressão 5.000. O traço fixo continuou em zero. |

O [ADR 0059](<../architecture/adr/0059-village-traits.md>) registra as
hipóteses. O ensaio não representa uma escola real nem permite inferir
um efeito causal fora deste perfil de simulação.

## Reconstituição

A abertura cobre a vida e a família. Os marcos seguintes também incluem
arquivo, impressões, experiências e projeção privada de formação.
A primeira divergência entre os marcos conferidos foi `null`.

| Instante | Execução contínua | Reabertura |
| --- | --- | --- |
| 0 | `70367a2f2cd5b2ee` | Abertura comum |
| 189.215.999 | `b8136015eb7e30d9` | `b8136015eb7e30d9` |
| 630.720.000 | `6e3e6dee4e4074e9` | `6e3e6dee4e4074e9` |

## Procedimento e custo

O primeiro vermelho acusou dois módulos e duas exportações ausentes.
Após usar datas imputadas para os fundadores sem data exata e conferir
os códigos das recusas, a interface mínima produziu 18 falhas em 22 testes.
O motor passou nos 20 testes de formação e da API. A primeira execução
com as dependências passou nos 87 testes de sete arquivos em 13,43 s,
com um worker e pico de 505 MiB no Mac mini. O ensaio isolado levou 1,1 s
e o pico amostrado foi de 140 MiB. Essas medidas se aplicam a esse caso
pequeno e variam com a carga da máquina.

## Reversão

Conservar a revisão do diário e dos documentos que o fundamentam. Retirar
as projeções de formação e de disposição em conjunto e recuperar a revisão
anterior do motor. Os documentos das conversas e as gravações das tarefas
anteriores continuam nos formatos originais.
