# Parecer técnico do Hermeneutic Core

O motor toma as decisões da cena assistida, preserva uma perspectiva por NPC
e reproduz a trajetória com sementes e entradas registradas. As coortes
simbólicas foram executadas no GitHub Actions com zero inferências. O parecer
avalia coerência das regras, capacidade de diagnóstico e riscos observados.
A avaliação humana de naturalidade continua pendente. Nenhuma invariante
crítica falhou nos controles verificados e todos os replays fecharam.
[Coortes, perfil e recibos](<2026-12-17-composed-social-cohorts.md>).

## Resultados e controles por família

| Família | Episódio reproduzível | Exceção ou tradeoff | Evidência de execução |
| --- | --- | --- | --- |
| S01 · Segredo | Carta em voz baixa e variação de posição da ouvinte. Compare a ocorrência ouvida com a versão detalhada. | Uma retratação precisa alcançar cada destinatário. Um fragmento mantém a ocorrência e limita o conteúdo utilizável. | [Memória e retratação](<2026-12-17-belief-revision.md>) |
| S02 · Reencontro | Três dias juntos ou separados. Compare o déficit de intimidade dirigido a Nilo na primeira decisão de Iara. | O recorte curto limita conclusões sobre naturalidade. Promessas persistiram nos controles com aceite e ficaram ausentes na amostra espontânea anterior. | [Reencontros](<2026-12-17-directed-reunions.md>) |
| S03 · Reparação | Compare o que uma testemunha pode propor quando ouve o conflito. | A intervenção pode gerar resposta ou atrito. Os atos hostis ficaram frequentes depois das intervenções. | [Mediação](<2026-12-17-witness-mediation.md>) |
| S04 · Reunião | Observe Cid elegível, selecionado ou aguardando a próxima oportunidade para avisar. | Um aviso pode perder o sorteio. O potencial efeito da hierarquia pede controles com mais cenas. | [Oportunidades de fala](<2026-12-17-speaking-opportunities.md>) |
| S05 · Urgência | Compare a pontuação antes da saída de Iara e a saída no recorte de 40 passos. | A via de saída e a pressão corporal podem encurtar a conversa. Uma saída é uma transição física, com efeito social a avaliar. | [Pressão e saída](<2026-12-17-social-urgency.md>) |
| S06 · Conversas próximas | Verifique quem acompanhava a outra voz apesar do alcance acústico. | Afinidade e continuidade favorecem atenção local. Uma rota reservada pode ultrapassar o limite de procura. | [Atenção e privacidade](<2026-12-17-nearby-conversations.md>) |
| S07 · Conversa comum | Compare o relato repetido a quem já tinha ouvido com a mesma notícia dirigida a recém-chegado. | O desconto evita alternativas duplicadas. Correções e reconhecimentos de destinatário têm função própria. | [Ecos e audiência](<2026-12-17-report-echoes.md>) |
| S08 · Contato | Confira admissibilidade, finalistas e eventos em distâncias variadas. | A proximidade aumenta o conjunto de opções. A amostra espontânea terminou sem contato selecionado. | [Limites do contato](<2026-12-17-contact-boundaries.md>) |

Para reproduzir o primeiro episódio de cada família, use o elenco indicado
no [índice de pares](<../../eval/social/observations/composed-2026-12-17.json>)
e a semente de cena 1. Para comparar saídas raras, use o elenco 11 com as
sementes 9 em S03, 1 em S05 e S06, 48 em S07 e 2 e 17 em S08.
Os relatórios da tabela guardam os controles isolados para as exceções de
perspectiva, acordo, atenção e contato. A diferença entre versões no primeiro
evento comparável permite selecionar o trecho para revisão humana cega.

## Respostas ao caderno de decisão

| Tema | Decisão técnica | Próxima evidência |
| --- | --- | --- |
| Q01 · Primeiro experimento | Manter os oito pares, suas sementes e o replay como referência. | Revisão dos episódios longos e das exceções. |
| Q02 · Intenção e tomada de decisão | Manter intenções de reparação curtas e dependentes de pistas observadas. | Comparar interrupção útil, desistência e reparação em situações novas. |
| Q03 · Assunto, novidade e consequência | Manter o progresso do tópico por audiência e o desconto de ecos. | Comparar correções úteis e insistência repetitiva na avaliação humana. |
| Q04 · Percepção, memória e mentira | Manter retenção por perspectiva e revisão privada por fonte. | Avaliar pistas ambíguas com testemunhas e ouvintes parciais. |
| Q05 · Participação, poder e silêncio | Manter oportunidades individuais e atenção seletiva. A redução de tensão por mediação fica em aberto. | Repetir cenas com hierarquia e refazer a rubrica de recuperação após conflito. |
| Q06 · Corpo, emoção e espaço | Manter pressão antes da saída e reação dirigida com decaimento. | Ampliar os controles de caminhos bloqueados e sobreposição de causas. |
| Q07 · Laços, personalidade e reencontros | Manter compromisso bilateral, perdão separado da confiança e histórico dirigido. | Observar mais compromissos espontâneos e avaliações de reencontro. |
| Q08 · O que explicar | Manter rastros privados e o contraste entre admissibilidade, sorteio e ato realizado. | Revisar com humanos quais trechos explicam a mudança de decisão. |

## Condições para rever regras

Use um PR de reversão sobre a menor mudança causal verificada. Preserve os
artefatos anteriores, os recibos e a capacidade de replay da versão gravada.

| Sinal observado em uma regressão | Regra a isolar antes de reverter |
| --- | --- |
| Ouvinte retém detalhes que jamais percebeu ou retratação corrige um terceiro ausente | Projeção de fontes de MEM-01 e revisão privada de MEM-02. Use o caso de escuta parcial ou testemunho direto. |
| Reparação insiste após aceite ou induz mais hostilidade | Continuidade da intenção de INT-01 e peso da mediação de MED-01. Reaplique situações com e sem testemunha. |
| Cid deixa de ter oportunidade ou um eco continua bloqueando atos novos | Elegibilidade de GRP-01 e deduplicação por audiência de DIA-01. Use as mesmas sementes e registre a primeira decisão divergente. |
| Emoção aparece em observador sem evidência ou a saída precede a regra de pressão | Encaminhamento da reação dirigida e pontuação de saída de COR-01. Isole o evento no controle corporal. |
| Escuta parcial vira atenção integral ou o compromisso muda a confiança sem cumprir a condição | Alcance de GRP-02, aceite e cumprimento de VIN-01, histórico dirigido de VIN-02. Reproduza a quebra com o mesmo alvo. |
| Aparece uma ação de contato inadmissível | Verificação física já existente e os controles de LIM-01. Reproduza distância, visibilidade e percepção antes de uma mudança de regra. |

## Pendências

1. Anotação independente de perspectiva e naturalidade em episódios selecionados.
2. Repetição do ensaio de mediação com conflitos e vínculos mais variados.
3. Mais casos naturais para compromisso, privacidade e situações de contato.
4. Monitoramento do passo médio conforme o contrato de PERF-01.

A trilha de inferência permanece no [relatório de referência](<2026-12-17-social-decisions.md>).
EVAL-03 segue com avaliação humana pendente na
[segunda rodada histórica](<2026-12-17.md>). PERF-01 segue condicional.
A mediana das médias com oito presentes foi de 14,28 ms sem diagnóstico.
A fatia longa de oito NPCs chegou a 49,25 MB de log e média de 29,41 ms no
último bloco completo com diagnóstico.
