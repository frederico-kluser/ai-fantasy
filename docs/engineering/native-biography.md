# História por pessoa, lugar e papel

## Plano de testes de FUT-02

1. **T1** · Duas permanências de Ana se tocam no início do dia 3. Uma contratação no dia 4 liga Ana, o empregador e a padaria ao mesmo fato. Consultar os três papéis, o par nos dois sentidos, a causa, o lugar e a fronteira de permanências. Recusar uma causa futura e conservar a raiz anterior.
2. **T2** · Um vizinho presencia a entrada de Ana. Até o dia 7 ele ignora o contrato. No dia 8 recebe notícia que identifica Ana e omite salário, empregador e organização. A busca por um participante oculto, inclusive na paginação, deve continuar vazia. Consultar como outro leitor e tentar reutilizar o cursor fora do escopo.
3. **T3** · A partir do diário completo, abrir dois ramos no corte do dia 5. Reconstruir os índices em outro processo, variar a ordem de leitura das páginas e comparar as continuações sem intervenção. Conferir as participações, o recebimento posterior da notícia, a agenda pendente, os sorteios futuros e a preservação do original. Recusar um arquivo adulterado.

## Plano de testes de VIV-02

1. **T1** · Consultar mais de 64 fatos e experiências da mesma pessoa. Na primeira etapa, atravessar a fronteira entre os fatos 64 e 65 de duas seções HCB1 do mesmo diário, com consultas por data, lugar, causa e papel. Conferir que mudar o tamanho da página preserva os resultados. Recusar ordem invertida, concessão repetida, troca de ramo, diários diferentes e respostas com origem inválida.
2. **T2** · Perder o nome de uma fonte na memória atual e encontrá-lo no diagnóstico reservado ao coordenador. Comparar dez leituras com um controle sem leituras, inclusive o próximo sorteio. O arquivo técnico nunca completa uma lembrança privada.
3. **T3** · Salvar, bifurcar e reabrir em outro processo. Conferir o prefixo e os futuros isolados. Após uma recusa por capacidade, recuperar a última raiz válida e comparar os bytes. O mesmo processo filho deve reabrir os dois ramos, conferir as 64 origens herdadas, os lugares 42 e 77 do fato 65 e devolver as duas gerações para comparação.

A [prova de VIV-02](<../evaluation/poc/VIV-02.md>) registra os resultados da [ficha](<society-dag.md#viv-02>). O ensaio integrado usa uma única raiz com 68 fatos, 68 recibos e 68 experiências da pessoa 7. Uma causa atravessa o limite anterior de 64. Conferir as páginas de 63 e 64 linhas, o acesso aos detalhes esquecidos apenas pelo coordenador, o isolamento dos dois futuros e a recusa do registro 69. Comparar a reprodução por outro processo nos blocos de 64, 128 e 256 threads. Preservar a geometria HCS1 e os limites de oito lembranças por pergunta e 64 reforços por pessoa.

## Escrita e consulta

A [API Rust](<../../crates/engine/src/biography.rs>) abre um `Book` no instante inicial do [relógio](<native-timeline.md>). O coordenador de confiança escolhe um ID inédito para cada ramo. Cada `Change` junta um comando do [diário HCJ1](<native-journal.md>), os fatos propostos pelo domínio e os recibos de percepção. A proposta indica os participantes e valores da contratação. A biografia registra o evento sem executar o pagamento. Os recibos de entrada já indicam que informação o destinatário recebeu.

A CPU confere a ligação de cada fato com uma concessão do relógio no segundo do corte, inclusive o ator, a fase e a posição entre as decisões da revisão. O [kernel](<../../kernels/src/society/biography.rs>) exige ordem de confirmação e identidade única. Uma causa precisa existir antes do fato. No mesmo segundo, a fase da causa precisa ser anterior. Duas permanências de uma pessoa podem compartilhar o limite entre saída e entrada. Sobreposição recusa a revisão inteira. Em caso de falha, preservam-se a raiz, a agenda e a posição do próximo sorteio.

O coordenador de confiança guarda `Book` e a sessão de `reader` para auditorias históricas autorizadas. Os recibos podem preservar informações esquecidas. Para a perspectiva privada corrente do jogo, use exclusivamente a [projeção da memória](<native-recall.md#quem-pode-ver-uma-lembrança>) no instante atual, sem completar campos com o arquivo histórico. Em cada consulta, a GPU une os campos dos recibos recebidos até `as_of`, aplica o filtro à informação conhecida e percorre diretamente os fatos na ordem cronológica. Cada fato pode produzir uma única linha, inclusive quando a mesma pessoa aparece em mais de um papel. O limite de 64 linhas por página independe da capacidade de 68 fatos por raiz. O intervalo de consulta é semiaberto. A projeção limita a saída ao primeiro segundo posterior ao corte de conhecimento. Assim, uma consulta durante a permanência não informa a hora futura de saída.

Os recibos dão acesso a tipo, período e lugar. Cada um pode acrescentar separadamente ator, destinatário, organização e valor. A percepção direta pertence à revisão original. O relato recebido depois vale a partir da revisão que o entregou. A fidelidade em pontos-base e o canal ficam no arquivo privado. Somente `diagnostics` revela as origens e permite seguir causas reais.

O [protocolo da página](<../../crates/engine/src/biography/wire.rs>) conserva apenas a posição no resultado autorizado. Há cursor quando existe outra linha visível. Trocar leitor, filtro, intervalo, limite ou raiz invalida o cursor antes da submissão. Cada publicação, cópia de ramo e reabertura ganha uma raiz própria. O cursor é local ao processo.

## Paginar diagnósticos do mesmo diário

O coordenador consulta seções HCB1 independentes de uma mesma execução com [DiagnosticPages](<../../crates/engine/src/biography/archive.rs>). Cada seção conserva o diário HCJ1 inteiro e anota um conjunto diferente de fatos. Todas devem pertencer ao mesmo ramo e reproduzir o mesmo diário, inclusive decisões, agenda e sorteios. A sequência das concessões deve crescer entre as seções. Repetir um evento, trocar a ordem ou misturar execuções incompatíveis invalida a consulta inteira.

Cada seção passa por `Book::diagnostics` com a mesma consulta. A GPU decide quais linhas devolver por data, lugar, causa ou papel. O coordenador confere a origem e reúne as linhas na ordem recebida. Com seções de 64 e dois fatos, uma consulta ampla com limite 63 produz duas páginas. A primeira contém os fatos 1 a 63. A segunda contém os fatos 64, 65 e 66. Uma resposta inválida ou falha de transporte descarta o resultado inteiro.

O coordenador pode guardar as seções com `Book::save` e precisa reabri-las individualmente com `Book::reopen` antes de consultar. Os dados técnicos ficam sob sua guarda. O jogo continua a consultar [Memory::inspect](<../../crates/engine/src/recall.rs>) para obter as lembranças atuais.

O [consumidor de VIV-02](<../../crates/engine/examples/check_biography_pages.rs>) usa apenas APIs públicas. Os mesmos comandos pedem 66 contratações com a pessoa 7 no papel de empregadora. Uma seção anota os eventos de 1 a 64, a outra anota 65 e 66. O consumidor salva cada uma em HCB1, reabre no mesmo processo e confere a igualdade dos bytes. Consulta as duas seções por papel, data, lugar e causa em blocos de 64, 128 e 256 threads. O caso verifica os registros de contratação e os recibos da empregadora. Salários e atos de evocação pertencem a outras operações.

Os [testes de transporte](<../../crates/engine/src/biography/tests/archive.rs>) usam quadros fixos e mantêm os filtros com a GPU. Antes da junção das linhas, a consulta sobre os três quadros retornou páginas de 63, 1 e 2 linhas, em vez de 63 e 3. A coleta no [perfil Metal](<native-metal.md#execução-local>) usou a continuação de uma única raiz descrita abaixo. O teste com três quadros cobre o transporte entre seções.

### Alcance da primeira etapa

As consultas de auditoria permitem reunir seções diferentes do mesmo diário. Cada seção valida suas próprias causas e sobreposições de permanências. Reunir os resultados preserva as raízes separadas. Para guardar a memória de um morador e avançar todos os vínculos na mesma raiz, use a continuação abaixo.

## Continuação privada de VIV-02

O coordenador usa [PersonalHistory](<../../crates/engine/src/recall/continuation.rs>) para manter uma biografia, um relógio e a memória de um único destinatário. Cada avanço confirma primeiro uma proposta de biografia, depois as impressões e os relatos em ordem. A publicação é conjunta. Se a última operação falhar, a biografia, as experiências e a posição do sorteio anterior permanecem disponíveis. O morador só recebe o resultado de `inspect` no corte corrente. O coordenador guarda a raiz, as entradas privadas e os diagnósticos.

O [arquivo HCL1](<../../crates/engine/src/recall/continuation/storage.rs>) contém os campos abaixo em little-endian. Guarde cada geração confirmada em armazenamento privado e mantenha a anterior enquanto prepara a seguinte.

| Faixa | Conteúdo |
| --- | --- |
| Cabeçalho de 16 bytes | Assinatura `HCL1LE\r\n`, ID do destinatário e quantidade de entradas |
| Até 132 entradas de seis palavras | Revisão, operação e quatro palavras da proposta. A impressão contém evento, assunto, compromisso opcional e impacto. O relato contém episódio, causa e dois zeros |
| Resultados de referência | Até 68 episódios de 12 palavras e 64 reforços de três palavras, na ordem de cada tabela |
| Biografia | HCB1 completo com o diário HCJ1 |
| Selo final | FNV-1a de 64 bits dos bytes precedentes. Detecta corrupção acidental, sem autenticar o autor |

Na reabertura, a GPU reproduz o diário, confirma a raiz e reconstitui os cortes de cada grupo de entradas. O programa de memória recebe novamente cada proposta na revisão original. O coordenador exige igualdade byte a byte com os resultados privados armazenados antes de devolver a continuação. Uma bifurcação usa somente os grupos do prefixo. O custo de retomada inclui uma confirmação por corte usado e um despacho por entrada privada. O formato abrange um destinatário por geração e mantém os limites de uma única raiz.

O [ensaio integrado](<../../crates/engine/examples/check_biography_life.rs>) registra os eventos 1 a 68 em sete grupos. O fato 65 aponta para o 64. A confirmação da experiência 68 ocupa 1.507 palavras. O episódio 64 perde a identificação do ator 74 por decaimento, mesmo após um relato autorizado. A leitura por recibos deve devolver os atores 11 a 78 em ordem, sem perdas nem duplicações. Na memória, a pista de dívida ainda corresponde e a pessoa esquecida não acrescenta relevância. A fração esperada é 5.000 em 10.000. A prova confronta dez pares de consultas com a continuação de controle sem essas leituras. Outro ramo retoma a revisão 6 e registra a contratação 65 no lugar 77. O ramo original conserva o lugar 42. Uma tentativa de inserir o 69º fato e outra de inserir a 69ª experiência devem falhar independentemente. O processo filho recebe as duas gerações HCL1 pelo mesmo canal privado. Uma palavra de 32 bits em little-endian informa o tamanho da primeira e a segunda ocupa o resto da entrada. O filho reabre primeiro o controle e retoma o relato seguinte antes de consultar a memória. Depois reabre o outro ramo e confere as 64 origens herdadas do ramo 1. O fato 65 tem a mesma causa, mas pertence ao ramo 1 no lugar 42 e ao ramo 2 no lugar 77. No segundo ramo, ainda no dia 16, a fonte 74 permanece reconhecível. O filho devolve as duas gerações. O pai exige igualdade integral dos bytes da continuação direta e da cópia preservada do ramo 2.

Os [testes do envelope](<../../crates/engine/src/recall/continuation/tests.rs>) cobrem danos e truncamentos, limites de cada tabela, ordem de revisões, campos reservados e falha de transporte. Antes da expansão, os testes da raiz completa e da tabela de recibos falharam com `Format`, e o episódio 68 com `Device(Reply)`. A API de continuação também estava ausente. A GPU confirmou as duas recusas por capacidade e a recuperação dos dois ramos em outro processo.

## Persistência e limites

O kernel materializa um ramo a partir da revisão de corte. Mantém as origens dos fatos ancestrais e exclui fisicamente os fatos e recibos posteriores. Novos fatos recebem o ID do ramo atual. O prefixo HCJ1 preserva os compromissos pendentes, os sorteios e as decisões originais. Consultas deixam a posição do relógio intacta.

O [arquivo privado HCB1](<../../crates/engine/src/biography/storage.rs>) usa a assinatura de oito bytes `HCB1LE\r\n`, ID do ramo e comprimento da seção biográfica em palavras de 32 bits. Seguem a seção, o HCJ1 completo e um FNV-1a de 64 bits dos bytes precedentes. A ordem é little-endian. O selo detecta danos acidentais e exige armazenamento de confiança. A reabertura reproduz o diário na GPU, verifica as referências e submete as tabelas para nova confirmação. Os filtros são reaplicados a cada consulta. A retomada abrange a biografia e o relógio. A [pendência DT-05](<../planning/technical-debt.md>) continua valendo para cenas.

| Faixa da seção | Conteúdo por registro |
| --- | --- |
| Cabeçalho | Quantidades de fatos e recibos |
| Até 68 fatos de 14 palavras | Evento, ramo, revisão, segundo, fase, tipo, lugar, saída exclusiva, ator, destinatário, organização, valor, causa, sequência |
| Até 68 recibos de 7 palavras | Evento, revisão, segundo, leitor, campos autorizados, canal, fidelidade |

O HCS1 acrescenta 13 palavras de controle à seção, totalizando até 1.443 palavras por linha. A geometria de 1.517 palavras por entrada HCS1 foi preservada. Os arquivos HCB1 anteriores continuam legíveis. Leitores antigos recusam as gerações que excedem 64 registros em qualquer tabela. O valor `u32::MAX` indica ausência nos campos opcionais e fica reservado para a identidade técnica na posição do leitor. Segundos de corte, IDs anotados e valores presentes ficam abaixo dele. A versão admite permanência e contratação, com até dois papéis pessoais, uma organização e uma causa por fato. O HCJ1 conserva o limite de 16 eventos simultâneos e 256 revisões.

## Reprodução

Os [testes de transporte](<../../crates/engine/src/biography/tests.rs>) exercitam quadros estáticos, vínculo com concessões, sigilo, escopo de cursores e danos no arquivo. Execute `cargo test --frozen -p hermeneutic-core --lib biography::`.

O [consumidor](<../../crates/engine/examples/check_biography.rs>) usa a semente 91. Um processo filho recebe o arquivo do dia 5 por um canal privado, consulta a causa da contratação e avança até o dia 8. O processo principal compara os bytes, o diário e as projeções. O [plano de coleta](<../../scripts/metal/plans/biography.py>) prevê 61 despachos de uma linha em cada largura 64, 128 e 256. São 15 do relógio e 46 da biografia, incluindo as recusas da causa futura e da consulta além do corte.

Na revisão técnica limpa e sob supervisão do [perfil Metal](<native-metal.md#execução-local>), use `bash scripts/metal/qualify.sh biography DIRETORIO_NOVO SHA_BASE` com destino fora da árvore. Confira o registro com `python3 -B scripts/metal/record.py biography DIRETORIO_NOVO`.

Para VIV-02, o [plano integrado](<../../scripts/metal/plans/biography_life.py>) exige 380 despachos por largura, 30 do relógio e 350 de biografia ou memória. São 1.140 despachos por modo, incluindo o processo filho e as recusas. Antes da prova do segundo ramo, o teste do plano contou somente 23 chamadas do relógio por largura e falhou ao procurar a segunda sequência de reabertura. A nova sequência exige sete confirmações do relógio, uma da biografia, seis cortes, 65 experiências e cinco consultas. Na mesma revisão limpa e sob a mesma supervisão, execute `bash scripts/metal/qualify.sh biography_life DIRETORIO_NOVO SHA_BASE` e confira a coleta com `python3 -B scripts/metal/record.py biography_life DIRETORIO_NOVO`. As provas anteriores de FUT-02 e [FUT-05](<native-recall.md#reprodução>) mantêm seus próprios vetores de saída.
