# Crenças, rumores e correções na vila (PSI-02)

## Contrato do morador

Uma alegação pode ser lembrada e continuar em dúvida. O coordenador abre
`indexVillageClaims(archive, document, impressions)` com a revisão de
[ARQ-01](<village-archive.md>) e as impressões de [PSI-01](<village-episodes.md>).
As impressões são opcionais. O índice recompõe o estado a partir dos recibos
validados. Só o coordenador escolhe a pessoa, a proposição e o corte em
`read({ resident, proposition, at })`. Apenas esse resultado entra na decisão.

O documento v1 tem `formatVersion: 1` e `claims`. A regra que registra a
percepção grava uma linha por recibo relevante. O resultado de um modelo
de texto nunca escreve uma linha.

| Campo | O que significa |
| --- | --- |
| `news`, `resident` | Recibo e destinatário de ARQ-01. Não pode haver dois registros do mesmo recibo. |
| `proposition` | Número positivo de uma questão percebida pelo próprio destinatário. A versão afirmada é o número de `allegedVersion` recebido por ele. |
| `action` | `OBSERVE` registra percepção própria, `REPORT` uma declaração, `RETRACT` retira apoio e `CORRECT` retira apoio e apresenta uma versão substituta. |
| `cue` | `SELF` para observação direta, `SPEAKER` para quem se declara fonte, `CITED` para a atribuição que acompanha um relato ou `UNKNOWN` para origem incerta. |
| `target` | Recibo local expressamente citado numa retratação ou correção. Nulo nas demais linhas. |
| `trust` | Confiança pessoal no informante no recebimento, de −10.000 a 10.000. O valor só pesa enquanto o informante pode ser identificado. |
| `diagnosis` | Anotação técnica do motor. `OBSERVATION`, `RUMOR`, `MISTAKE` ou `LIE`. Não entra no cálculo de crença. |

Para reconstruir as [relações dirigidas](<village-relationships.md>),
o coordenador pode chamar `revisionTimes` com a mesma pergunta. As
datas de recepção com detalhe acessível e de retirada vinculada
aparecem uma vez em ordem crescente, somente até o corte. O índice
continua privado. A revisão em cada data usa `read`.

A raiz real de uma cadeia de notícias é o primeiro recibo. A ocorrência
por si só não distingue duas testemunhas. O diagnóstico guarda a raiz,
a ocorrência, o autor do fato e a classificação técnica. Uma mentira
deliberada e um equívoco podem produzir exatamente a mesma percepção.
O morador não recebe a raiz técnica, o autor oculto nem a classificação.

## Pistas e revisão

A observação própria exige percepção direta. Ouvir uma fala só comprova que
houve a declaração. Um informante imediato precisa estar reconhecido na
memória para ser nomeado. Uma citação só transmite uma atribuição já
reconhecida pelo informante e que ele ainda podia nomear no repasse. O
destinatário precisa conservar precisão suficiente para nomeá-la. Sem
essa pista, a origem é incerta, mesmo quando o arquivo distingue as fontes.
Um registro sem detalhes disponíveis não sustenta uma versão.

O índice classifica as entregas por instante e, no mesmo instante, pela
sequência de criação do recibo. A retratação ou correção precisa citar
um relato anterior do mesmo destinatário sobre a mesma questão. Uma
identificação incompatível ou um detalhe já esquecido impedem o vínculo.
Uma retratação vinculada invalida o apoio daquela origem e os ecos
anônimos compatíveis anteriores. Preserva as origens reconhecidas
independentes e não cria prova da versão contrária. O esquecimento da
retratação não restaura automaticamente o apoio retirado.

Cada origem reconhecida tem um voto por proposição. Para a mesma versão
vale o mais forte. Uma nova versão da mesma fonte substitui a anterior.
Ecos anônimos com a mesma versão formam um bloco incerto que não se soma
a apoios identificados dessa versão. Uma testemunha com detalhes próprios
preserva a observação. O empate conserva a dúvida. As versões e os votos
têm ordem canônica. O resultado inclui os apoios, a decisão, a versão aceita
ou nula e o motivo. O cálculo só lê pistas privadas, sem consultar o
acerto da versão no arquivo.

## Calibração inicial

O perfil usa sinais inteiros. Faltam taxas independentes de acerto e erro
para estimar probabilidades. A pontuação de uma observação é sua fidelidade
na memória. Para um relato, a pontuação é `mulBp(fidelidade, 6500 + div(confiança, 4))`.
A confiança de um informante não identificado entra na conta como zero.
O tempo e o esquecimento seguem PSI-01, com o mesmo corte para cada pessoa.

| Parâmetro | Valor e motivo |
| --- | --- |
| Base de credibilidade e divisor da confiança | 6.500 e 4, do [ADR 0028](<../architecture/adr/0028-private-claim-revision.md>). |
| Apoio e vantagem mínimos | 3.000 e 1.000 pontos da regra de revisão das conversas. |
| Máximo de blocos | 16 por proposição, conforme a hipótese de [R07](<../planning/research-findings.md>). Acima disso o perfil devolve dúvida explícita. |

O índice é derivado e descartável. Para reabrir, guarde juntos o arquivo,
o documento e as impressões na mesma revisão. A inspeção não escreve no
arquivo, nas obrigações ou na agenda. Planejamento e previsão são decisões
dos consumidores. A reconstrução respeita os recibos fixos, conforme R14.

## Erros, custo e limites

O coordenador recebe `INVALID_ARCHIVE` ou `INVALID_IMPRESSIONS` na falha
da revisão de PSI-01. Um documento malformado, uma anotação duplicada ou a
referência a um recibo inválido retorna `INVALID_CLAIMS`. Uma consulta com
campos externos, um instante negativo ou uma questão inválida retorna
`INVALID_READ`. A ausência de evidência autorizada resulta em dúvida com
`NO_EVIDENCE`. Uma retratação entregue por outra fonte ou sem detalhe
suficiente continua registrada no arquivo, sem invalidar o apoio alheio.

O motivo da aceitação é `CLEAR`. Os demais motivos de dúvida são `TIE`,
`NARROW_LEAD`, `WEAK` e `TOO_MANY_SOURCES`. Acima do limite, o resultado
omite as alternativas em vez de escolher um subconjunto por conveniência.

A construção usa espaço linear em recibos e alegações. Após validar o
arquivo, ordena os recibos e as entregas em tempo O(n log n). Ao retirar
um bloco, marca cada contribuição uma única vez. Uma leitura examina as
mensagens da questão desse morador até o corte e ordena os votos. O perfil
e os limites ainda exigem medição na vila completa.

## Lista de testes antes da implementação

1. Fazer a notícia voltar à testemunha em A → B → C → A. A citação só
   transmite uma pista reconhecida e o retorno não duplica o voto.
2. Fazer circular dez relatos compatíveis e conferir a raiz técnica única.
   Comparar com duas origens reais ocultas e com outro autor escondido.
   A percepção e o resultado privados precisam permanecer idênticos.
3. Apresentar relatos contrários de fontes igualmente fortes. Preservar
   dúvida no empate e explicitar os dois apoios.
4. Entregar a retratação de E1 apenas a um dos irmãos. Conferir os cortes
   antes, depois e após reabrir o dia 15. O outro irmão conserva sua versão.
   Reabrir em conjunto o arquivo, os registros de alegações e as impressões.
   Conferir o hash do prefixo e recompor o alvo da entrega pelos recibos.
5. Retirar uma contribuição sem concluir a versão oposta. Oferecer uma
   correção explícita, preservar outra origem independente e o fato inicial.
6. Recusar referências cruzadas, recibos repetidos, observação inventada
   e formatos desconhecidos. Conferir o esquecimento e o limite de blocos.
7. Separar mentira, equívoco e rumor no diagnóstico. As mesmas pistas
   produzem os mesmos rastros individuais nas três condições.
8. Fazer a mesma fonte apresentar dez versões sucessivas. Ao retirar a
   última, nenhuma versão superada pode voltar a valer. Verificar também
   que uma citação sem atribuição inicial não revela a fonte e que uma
   vantagem insuficiente conserva a dúvida.
9. Reabrir as duas variantes do mês de LAR-07 e comparar os prefixos.
   Usar os recibos diretos de fala 1 e 3 da pessoa 1 para retirar o
   relato da negação no instante da segunda entrega. Conferir a cópia
   de 1 antes e depois do corte e a ausência de entregas para 2 e o
   outro domicílio. Preservar o ensaio de dez ecos do pagamento.

A [reflexão privada](<village-reflections.md>) consulta apenas a revisão
pessoal no instante da lembrança. O retorno de uma hipótese jamais
acrescenta uma entrega às alegações.

Os casos adicionais ficam no [backlog](<test-backlog.md>). Consulte o
[ADR 0052](<../architecture/adr/0052-village-private-claims.md>), o
[cenário de E1](<../../eval/village/claims/README.md>) e a
[verificação](<../evaluation/2026-12-22-psi-02-village-claims.md>).
