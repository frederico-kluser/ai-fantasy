# Rumores, fontes e correções

## Plano de testes de FUT-12

1. Levar uma versão de A para B, C e A em três turnos de fala. Verificar a cadeia técnica, as cópias, o peso de 6.400 no primeiro repasse e o único voto próprio na volta.
2. Ouvir duas testemunhas da mesma ocorrência. Retirar a primeira, preservar a segunda e recusar a troca de alvo ou a entrega duplicada. Comparar ecos sem atribuição e versões opostas empatadas.
3. Omitir a explicação e depois corrigir o recibo de apenas uma pessoa. Conferir cortes no mesmo dia, revisão da oferta, caixa, lembrança de quem saiu, repetição, reabertura e atualização única. Comparar erro, omissão e mentira com a mesma aparência.
4. Recusar fala de autor incompatível, episódio vencido, assunto ou destinatário cruzado e referência ausente. Exigir turno, audição direta e prazo de recuperação válidos. Preservar a revisão anterior em caso de falha.
5. Verificar códigos, limites, arquivos truncados, checksum e respostas inconsistentes sem executar regras na CPU. Repetir o consumidor nas larguras 64, 128 e 256.

## Quando a notícia pode viajar

O coordenador abre um diário [Rumors](<../../crates/engine/src/rumors.rs>) por observador, pessoa avaliada e proposição local. A chave de proposição é um identificador compartilhado da questão debatida entre os interlocutores. O nome técnico da ocorrência pode permanecer desconhecido. O coordenador autentica o ramo, a revisão, os horários, os atos, as percepções e os vínculos com os episódios. Ele conserva o diário e entrega ao leitor autorizado somente sua cópia histórica `Receipt` e sua avaliação `Reading`.

Uma observação direta já autorizada chega por `observe`. Para um episódio de [memória privada](<native-recall.md>), `remember` admite a projeção da revisão de recebimento e o sentido percebido pelo titular. O dispositivo exige canal direto de dívida ou promessa e fidelidade de pelo menos 3.000. O coordenador deve vincular o episódio ao morador correto. A projeção de FUT-05 isolada não autentica o morador. A versão pode ser cumprimento, atraso sem justificativa conhecida ou atraso explicado.

O relato precisa de um novo turno [resolvido pela conversa](<native-turns.md>) com atenção, horário, duração e ouvintes. O coordenador usa `staging::Capture::advance` e fornece essa captura imutável a `Report::speak` junto com o episódio do falante. O [programa 12](<../../kernels/src/society/rumors.rs>) exige que o autor tenha vencido o turno, dito `Tell` sobre a pessoa avaliada e recuperado o episódio de um a 604.800 segundos depois do recebimento. O perfil experimental permite sete dias para cada repasse. Cada turno tem um único tratamento registrado, comum aos ouvintes. Uma atribuição já perdida continua oculta.

O falante pode repetir a versão, omitir a atribuição ou, ao recuperar um atraso explicado, suprimir a explicação por omissão, erro ou mentira. Os três últimos casos produzem a mesma alegação privada. O motor registra a classificação técnica e resolve a versão permitida. A classificação por si só não muda o voto. A GPU mantém 80% da fidelidade do episódio em cada transmissão, truncando a divisão. Abaixo de 5.000 pontos o nome da origem se perde. Abaixo de 3.000 a tentativa não produz relato detalhado.

Cada chamada de `hear` traz o recibo do próprio titular na captura, sua confiança no falante e a referência local que ele ouviu, se houver. Acesso ausente ou fragmentário não entrega conteúdo e preserva o diário. O recibo comprova a fala. O registro técnico `trace(id)` liga o identificador local ao fato mundial de fala, ao autor e recibo anterior, à primeira testemunha e seu fato e à ocorrência mencionada quando conhecida. A ocorrência isolada pode ter duas testemunhas independentes. Os diagnósticos são reservados para investigação autorizada, inclusive a futura busca de conflitos. A cadeia de origem fica fora do cálculo de apoio.

## Revisão local e oferta

A [regra de crenças](<village-claims.md>) usa a fidelidade integral para a observação direta. Em relato com falante identificado, o peso é a parte inteira de `fidelidade × (6500 + confiança / 4) / 10000`. A divisão assinada trunca em direção a zero. Com confiança de 6.000, fidelidade recebida de 8.000 vale 6.400. O repasse seguinte usa fidelidade de 6.400 e vale 5.120. A incerteza da avaliação anterior não entra de novo como perda de precisão.

A própria observação direta tem prioridade sobre os relatos da mesma proposição. Mesmo se ouvir o contrário, a pessoa preserva seu voto próprio. Uma observação direta posterior passa a ser a referência. Sem observação direta, cada origem reconhecida contribui uma vez. Vale o relato mais forte da mesma versão. Uma versão posterior diferente da mesma origem substitui a antiga. Os ecos sem origem identificável formam um bloco por versão e só contribuem quando aquela versão não tem voto identificado. A aceitação exige ao menos 3.000 pontos e vantagem mínima de 1.000. Empate e vantagem insuficiente deixam dúvida.

Retirada e correção exigem um recibo ativo anterior do próprio ouvinte, identificado pela mesma origem reconhecida. Só a fonte pode iniciar a mudança. Uma pessoa que recebeu a mudança pode retransmiti-la em outro turno. A retirada retira o voto citado e os ecos anônimos anteriores compatíveis. Cada outra testemunha nomeada preserva sua contribuição. A correção também apresenta a versão substituta. Quem não ouviu a revisão conserva o estado anterior. Uma fonte diferente pode apresentar evidência contrária sem retirar o voto de outra origem.

Quando a versão aceita muda, a GPU emite uma única atualização para [Opinion](<native-loans.md>). Se a aceitação desaparece, envia a retirada da contribuição provisória. Cada reconstrução parte da confiança estável, conserva as marcas de ofensa e reaplica uma vez cada mudança do prefixo. `decision` registra o recibo local, a diferença aplicada e as disposições de oferecer crédito antes e depois da última revisão. O diário social não recebe autoridade sobre o caixa ou a dívida. Uma oferta efetiva continua sujeita à negociação e à validação financeira.

## Cortes e limites

O corte inclusivo `at` reconstrói a avaliação privada sem reforçar memória, produzir fatos ou mover o relógio. O coordenador escolhe esse corte e deve respeitá-lo ao consultar as cópias históricas por número. Os dados retornados por `copy` representam a recepção original. Para saber o que ainda pode ser contado, use o teste de recuperação na GPU. Cada diário admite uma recepção por segundo, em ordem crescente, e até 16 recepções. Fato repetido, alvo inválido, falta de capacidade ou falha de execução preservam a publicação anterior.

A seção privada HCR1 guarda a versão, oito palavras de cabeçalho, 24 palavras por entrada e a verificação de integridade do diário. Use armazenamento autenticado. A soma de verificação detecta danos acidentais. A reabertura refaz os apoios e a avaliação na GPU. O quadro de consulta ocupa até 392 palavras, com até 54 na resposta. O vínculo com uma captura usa 29 palavras de entrada e 18 de saída. O valor máximo de 64 bits na referência opcional de ocorrência representa ausência. O custo do agrupamento por diário é quadrático no número de recibos. Uma leitura usa dois despachos mais um por mudança de aceitação.

## Reprodução

Os [testes de transporte](<../../crates/engine/src/rumors/tests.rs>) usam quadros congelados. Execute `cargo test --frozen -p hermeneutic-core --lib rumors::`.

O [consumidor físico](<../../crates/engine/examples/check_rumors.rs>) usa captura de turno com semente 11, o mesmo local e atenção ativa, mudando a posição de uma das pessoas na correção. O [plano](<../../scripts/metal/plans/rumors.py>) prevê 237 despachos por largura e 711 por execução. Na revisão limpa, sob supervisão do [perfil Metal](<native-metal.md#execução-local>), execute `bash scripts/metal/qualify.sh rumors DIRETORIO_NOVO SHA_BASE` e confira `python3 -B scripts/metal/record.py rumors DIRETORIO_NOVO`.
