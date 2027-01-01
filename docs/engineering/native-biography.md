# História por pessoa, lugar e papel

## Plano de testes de FUT-02

1. **T1** · Duas permanências de Ana se tocam no início do dia 3. Uma contratação no dia 4 liga Ana, o empregador e a padaria ao mesmo fato. Consultar os três papéis, o par nos dois sentidos, a causa, o lugar e a fronteira de permanências. Recusar uma causa futura e conservar a raiz anterior.
2. **T2** · Um vizinho presencia a entrada de Ana. Até o dia 7 ele ignora o contrato. No dia 8 recebe notícia que identifica Ana e omite salário, empregador e organização. A busca por um participante oculto, inclusive na paginação, deve continuar vazia. Consultar como outro leitor e tentar reutilizar o cursor fora do escopo.
3. **T3** · A partir do diário completo, abrir dois ramos no corte do dia 5. Reconstruir os índices em outro processo, variar a ordem de leitura das páginas e comparar as continuações sem intervenção. Conferir as participações, o recebimento posterior da notícia, a agenda pendente, os sorteios futuros e a preservação do original. Recusar um arquivo adulterado.

## Plano de testes de VIV-02

1. **T1** · Consultar mais de 64 fatos e experiências da mesma pessoa. Na primeira etapa, atravessar a fronteira entre os fatos 64 e 65 de duas seções HCB1 do mesmo diário, com consultas por data, lugar, causa e papel. Conferir que mudar o tamanho da página preserva os resultados. Recusar ordem invertida, concessão repetida, troca de ramo, diários diferentes e respostas com origem inválida.
2. **T2** · Perder o nome de uma fonte na memória atual e encontrá-lo no diagnóstico reservado ao coordenador. Comparar dez leituras com um controle sem leituras, inclusive o próximo sorteio. O arquivo técnico nunca completa uma lembrança privada.
3. **T3** · Salvar, bifurcar e reabrir em outro processo. Conferir o prefixo e os futuros isolados. Após uma recusa por capacidade, recuperar a última raiz válida e comparar os bytes.

A [ficha VIV-02](<society-dag.md#viv-02>) permanece em curso. A primeira etapa cobre somente a consulta técnica de seções previamente confirmadas pela GPU. O aceite exige também a continuidade da memória privada e a prova física.

## Escrita e consulta

A [API Rust](<../../crates/engine/src/biography.rs>) abre um `Book` no instante inicial do [relógio](<native-timeline.md>). O coordenador de confiança escolhe um ID inédito para cada ramo. Cada `Change` junta um comando do [diário HCJ1](<native-journal.md>), os fatos propostos pelo domínio e os recibos de percepção. A proposta indica os participantes e valores da contratação. A biografia registra o evento sem executar o pagamento. Os recibos de entrada já indicam que informação o destinatário recebeu.

A CPU confere a ligação de cada fato com uma concessão do relógio no segundo do corte, inclusive o ator, a fase e a posição entre as decisões da revisão. O [kernel](<../../kernels/src/society/biography.rs>) exige ordem de confirmação e identidade única. Uma causa precisa existir antes do fato. No mesmo segundo, a fase da causa precisa ser anterior. Duas permanências de uma pessoa podem compartilhar o limite entre saída e entrada. Sobreposição recusa a revisão inteira. Em caso de falha, preservam-se a raiz, a agenda e a posição do próximo sorteio.

O coordenador de confiança guarda `Book` e a sessão de `reader` para auditorias históricas autorizadas. Os recibos podem preservar informações esquecidas. Para a perspectiva privada corrente do jogo, use exclusivamente a [projeção da memória](<native-recall.md#quem-pode-ver-uma-lembrança>) no instante atual, sem completar campos com o arquivo histórico. Em cada consulta, a GPU une os campos dos recibos recebidos até `as_of`, aplica o filtro à informação conhecida e marca as referências em uma máscara de 64 bits na ordem cronológica. Um fato ocupa um único bit, inclusive quando a mesma pessoa aparece em mais de um papel. O intervalo de consulta é semiaberto. A projeção limita a saída ao primeiro segundo posterior ao corte de conhecimento. Assim, uma consulta durante a permanência não informa a hora futura de saída.

Os recibos dão acesso a tipo, período e lugar. Cada um pode acrescentar separadamente ator, destinatário, organização e valor. A percepção direta pertence à revisão original. O relato recebido depois vale a partir da revisão que o entregou. A fidelidade em pontos-base e o canal ficam no arquivo privado. Somente `diagnostics` revela as origens e permite seguir causas reais.

O [protocolo da página](<../../crates/engine/src/biography/wire.rs>) conserva apenas a posição no resultado autorizado. Há cursor quando existe outra linha visível. Trocar leitor, filtro, intervalo, limite ou raiz invalida o cursor antes da submissão. Cada publicação, cópia de ramo e reabertura ganha uma raiz própria. O cursor é local ao processo.

## Paginar diagnósticos do mesmo diário

O coordenador consulta seções HCB1 independentes de uma mesma execução com [DiagnosticPages](<../../crates/engine/src/biography/archive.rs>). Cada seção conserva o diário HCJ1 inteiro e anota um conjunto diferente de fatos. Todas devem pertencer ao mesmo ramo e reproduzir o mesmo diário, inclusive decisões, agenda e sorteios. A sequência das concessões deve crescer entre as seções. Repetir um evento, trocar a ordem ou misturar execuções incompatíveis invalida a consulta inteira.

Cada seção passa por `Book::diagnostics` com a mesma consulta. A GPU decide quais linhas devolver por data, lugar, causa ou papel. O coordenador confere a origem e reúne as linhas na ordem recebida. Com seções de 64 e dois fatos, uma consulta ampla com limite 63 produz duas páginas. A primeira contém os fatos 1 a 63. A segunda contém os fatos 64, 65 e 66. Uma resposta inválida ou falha de transporte descarta o resultado inteiro.

O coordenador pode guardar as seções com `Book::save` e precisa reabri-las individualmente com `Book::reopen` antes de consultar. Os dados técnicos ficam sob sua guarda. O jogo continua a consultar [Memory::inspect](<../../crates/engine/src/recall.rs>) para obter as lembranças atuais.

O [consumidor de VIV-02](<../../crates/engine/examples/check_biography_pages.rs>) usa apenas APIs públicas. Os mesmos comandos pedem 66 contratações com a pessoa 7 no papel de empregadora. Uma seção anota os eventos de 1 a 64, a outra anota 65 e 66. O consumidor salva cada uma em HCB1, reabre no mesmo processo e confere a igualdade dos bytes. Consulta as duas seções por papel, data, lugar e causa em blocos de 64, 128 e 256 threads. O caso verifica os registros de contratação e os recibos da empregadora. Salários e atos de evocação pertencem a outras operações.

Os [testes de transporte](<../../crates/engine/src/biography/tests/archive.rs>) usam quadros fixos e mantêm os filtros com a GPU. Antes da junção das linhas, a consulta sobre os três quadros retornou páginas de 63, 1 e 2 linhas, em vez de 63 e 3. O ensaio físico do consumidor novo permanece pendente no [perfil Metal](<native-metal.md#execução-local>).

### Alcance da primeira etapa

Esta é uma consulta de auditoria. Cada raiz mantém seu limite de 64 fatos e 64 recibos. Cada memória aceita até 64 experiências. As causas e os testes de sobreposição de permanências continuam locais a cada seção. A consulta não combina o estado dos ramos nem cria uma raiz simulável maior. Uma memória com mais de 64 experiências, a validação de vínculos entre seções e a continuação integrada continuam pendentes.

## Persistência e limites

O kernel materializa um ramo a partir da revisão de corte. Mantém as origens dos fatos ancestrais e exclui fisicamente os fatos e recibos posteriores. Novos fatos recebem o ID do ramo atual. O prefixo HCJ1 preserva os compromissos pendentes, os sorteios e as decisões originais. Consultas deixam a posição do relógio intacta.

O [arquivo privado HCB1](<../../crates/engine/src/biography/storage.rs>) usa a assinatura de oito bytes `HCB1LE\r\n`, ID do ramo e comprimento da seção biográfica em palavras de 32 bits. Seguem a seção, o HCJ1 completo e um FNV-1a de 64 bits dos bytes precedentes. A ordem é little-endian. O selo detecta danos acidentais e exige armazenamento de confiança. A reabertura reproduz o diário na GPU, verifica as referências e submete as tabelas para nova confirmação. Os índices são reconstruídos a cada consulta. A retomada abrange a biografia e o relógio. A [pendência DT-05](<../planning/technical-debt.md>) continua valendo para cenas.

| Faixa da seção | Conteúdo por registro |
| --- | --- |
| Cabeçalho | Quantidades de fatos e recibos |
| Até 64 fatos de 14 palavras | Evento, ramo, revisão, segundo, fase, tipo, lugar, saída exclusiva, ator, destinatário, organização, valor, causa, sequência |
| Até 64 recibos de 7 palavras | Evento, revisão, segundo, leitor, campos autorizados, canal, fidelidade |

O HCS1 acrescenta 13 palavras de controle à seção, totalizando até 1.359 palavras por linha. O valor `u32::MAX` indica ausência nos campos opcionais e fica reservado para a identidade técnica na posição do leitor. Segundos de corte, IDs anotados e valores presentes ficam abaixo dele. A versão admite permanência e contratação, com até dois papéis pessoais, uma organização e uma causa por fato. O HCJ1 conserva o limite de 16 eventos simultâneos e 256 revisões.

## Reprodução

Os [testes de transporte](<../../crates/engine/src/biography/tests.rs>) exercitam quadros estáticos, vínculo com concessões, sigilo, escopo de cursores e danos no arquivo. Execute `cargo test --frozen -p hermeneutic-core --lib biography::`.

O [consumidor](<../../crates/engine/examples/check_biography.rs>) usa a semente 91. Um processo filho recebe o arquivo do dia 5 por um canal privado, consulta a causa da contratação e avança até o dia 8. O processo principal compara os bytes, o diário e as projeções. O [plano de coleta](<../../scripts/metal/plans/biography.py>) prevê 61 despachos de uma linha em cada largura 64, 128 e 256. São 15 do relógio e 46 da biografia, incluindo as recusas da causa futura e da consulta além do corte.

Na revisão técnica limpa e sob supervisão do [perfil Metal](<native-metal.md#execução-local>), use `bash scripts/metal/qualify.sh biography DIRETORIO_NOVO SHA_BASE` com destino fora da árvore. Confira o registro com `python3 -B scripts/metal/record.py biography DIRETORIO_NOVO`.
