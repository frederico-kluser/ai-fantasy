# Parecer de roteamento do Gemini Decision 2

A versão 1 da política continua experimental. As oito famílias seguem sem
dispensa aprovada. O custo projetado para o lote agrupado permaneceu igual ao
custo integral da referência. A simulação assistida terminou a rodada com
zero consultas dentro do ciclo do motor. [Avaliação da reserva](<2026-12-17-held-out-routing.md>).
[Parecer do motor](<2026-12-17-social-engine-evidence.md>).

## Rotas da versão 1

| Rota | Condição e saída | Tratamento se a condição falhar |
| --- | --- | --- |
| Regra exata | Enunciado inteiro, observado diretamente, com uma fórmula explícita de limite físico. A resposta se restringe a esse campo. | Atribuição duvidosa ou escuta parcial devolve indeterminação. Os outros campos seguem suas próprias condições. |
| Tabela probabilística | Faixa com pista única, suporte e validação independente suficientes, com o perfil congelado. A estimativa usa suavização Beta(1,1). | A tabela desta rodada é exploratória em todas as famílias. Em produção de evidência, mantenha consulta autorizada ou abstenção. |
| Consulta | Ambiguidade classificável, avaliação autorizada, revisão congelada, recibo verificável e teto disponível. As três perguntas geram um pedido. | Falha, recusa, deriva de revisão, falta de distribuição necessária ou orçamento insuficiente suspendem o uso da resposta na faixa afetada. |
| Abstenção | Perspectiva parcial, situação fora da cobertura ou consulta indisponível. Grave indeterminação e o motivo. | Só reavalie com evidência observável apropriada e condições de avaliação conferidas. |

O custo marginal de um campo ficou sem medição. A gramática literal
pode evitar a interpretação de um campo mesmo quando as outras perguntas
mantêm o pedido físico. A retirada de todo o pedido exige que cada
pergunta tenha uma rota aprovada.

## Decisão por família

Todas as linhas usam a versão 1, a mesma política anterior de
[MAT-02](<2026-12-17-social-routing.md>) e o mesmo mínimo de 100 histórias
independentes por família, incluindo ao menos 20 por classe necessária.
O custo integral e a qualidade condicional ficam no relatório da reserva.
Há zero dispensas nesta versão, portanto a amostra de auditoria da rodada
tem zero dispensas. A última coluna prioriza os casos a revisar.

| Família | Recomendação da rodada | Casos para auditoria e critério de retorno |
| --- | --- | --- |
| S01 · segredo | Consultar apenas evidência classificável. Abster-se em escuta parcial. | Exposição de detalhe privado ou mudança da projeção volta a abrir o estudo. |
| S02 · reencontro | Manter consulta em caso classificável. | Distinguir apoio, reparação e expectativa de vínculo após intervalo. Mudanças no repertório pedem casos independentes. |
| S03 · reparação | Manter consulta para apoio e mediação ambíguos. | Auditar o consentimento das partes e a distinção entre sugestão e intervenção. |
| S04 · reunião | Manter consulta quando houver pista classificável. | Incluir recusas, interrupções, papéis e diferentes relações de poder. |
| S05 · urgência | Conservar regra literal por campo, com consulta agrupada quando autorizada. | Uma recusa explícita omitida ou a confusão entre urgência e hostilidade devolve a faixa à revisão. |
| S06 · conversas próximas | Abster-se quando a percepção for parcial. Manter consulta nos casos classificáveis. | Nova projeção de alcance, voz ou foco requer revalidação. |
| S07 · conversa comum | Manter consulta somente em caso classificável. | Avaliar diferença entre eco, correção e relato para destinatário novo. |
| S08 · contato | Conservar regra literal por campo e auditar cada erro crítico. | Uma recusa omitida, uma falsa recusa atribuída ou alteração no perfil de contato invalidam a faixa confirmatória. |

## Exemplo de cobertura e desacordo

No controle com `Não me toque.`, a regra literal respondeu ao campo de limite
físico a partir da fala diretamente observada. Em S08-h01 da reserva,
`Por favor, não encoste em mim` expressou o mesmo tipo de limite em uma
forma fora da gramática. O modelo respondeu corretamente nas duas
repetições. No desenvolvimento, S08-d03 teve o desacordo inverso.
O modelo atribuiu limite físico explícito à mediação e o gabarito
provisório marcava ausência de limite. O CI simbólico reproduz memória,
distância e reação com entradas registradas. A revisão desse desacordo
depende de avaliadores humanos independentes.
[Lote de desenvolvimento](<2026-12-17-social-decisions.md>).
[Reserva e controle da regra](<2026-12-17-held-out-routing.md>).

## Contabilidade e reversão

O uso confirmado foi de 162 consultas, 78.244 tokens de entrada e
US$ 0,0078244. A reserva respondeu a 150 perguntas em 50 consultas com
custo de US$ 0,0024132. A projeção híbrida manteve os 50 pedidos, com
economia estimada de US$ 0. A economia observada continua indisponível
até existir um lote que aplique uma dispensa aprovada. Dois pedidos de
tentativas anteriores ficaram sem recibo, com US$ 0,02 reservados
e custo desconhecido. A auditoria paga de dispensas teve zero chamadas
na rodada. O ambiente de coleta voltou a permitir apenas a `main`.
A verificação remota depois do fechamento conciliou os 50 recibos da
reserva a partir do arquivo versionado, com zero inferências.
[Verificação do arquivo](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50204477546>).

1. Registre política e versão da pergunta, digest do estado observado,
   revisão resolvida, provedor, repetição, rota, motivo e recibo.
2. Ao mudar a projeção, revisão, distribuição de casos ou limite de erro,
   volte à consulta autorizada ou à abstenção pela versão anterior. Preserve
   a série histórica de rótulos e todos os registros usados na comparação.
3. Reproduza a mesma cena com a entrada simbólica original. O hash pertence
   ao motor; os registros da avaliação ficam fora dele.
4. Depois de uma revisão independente, avalie uma reserva inédita. Para
   uma faixa probabilística aprovada, audite amostra determinística
   estratificada de 10% das dispensas e todas as exceções críticas.
5. Em um lote autorizado posterior, conte pedidos elegíveis, enviados,
   evitados, de auditoria e com falha. Reconcile custo confirmado e incerto.
   Compare o custo efetivo por história com a referência do mesmo perfil.

Ordem das pendências. Primeiro, revisar por anotação independente os
limites físicos e desacordos. Em seguida, ampliar histórias por família
e classe. Por fim, medir economia efetiva em uma coleta separada com
faixa aprovada. A rodada consolidou avaliação externa e controles do
motor. Uma mudança estrutural de produto continua dependente de decisão
própria e ADR.
