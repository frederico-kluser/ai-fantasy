# Agenda em páginas no M1

## Plano de testes de FUT-01

1. Comparar com RIT-01 de zero a 16 eventos, em avanço direto e em duas etapas. Conferir eventos ativos, propostas pendentes e o bloco de sorteio seguinte, inclusive ao atravessar 32 bits.
2. Colocar dois concorrentes pelo mesmo recurso nas posições 16 e 17. Permutar páginas inteiras, manter a concessão única e comparar os recibos. Incluir empates, recurso independente e o limite de quatro páginas.
3. Invalidar a oferta preferida antes do prazo, reavaliar a elegibilidade na GPU, verificar uma alternativa para o instante seguinte e uma única autorização de cobrança. Rejeitar duplicação, relógio inválido, esgotamento e excesso de capacidade. Preservar a origem. Repetir a prova nas larguras 64, 128 e 256.

## Uso e limites

Na [API Rust](<../../crates/engine/src/agenda.rs>), `LocalGpu::advance_pages` recebe um `Clock`, o segundo do corte, as ofertas observadas e a largura. Use uma única linha para eventos que disputam um recurso. Cada corte devolve o mesmo `Tick` de RIT-01 e um recibo por decisão. Reapresente somente o relógio pendente com as ofertas atualizadas. Uma oferta contém o ID do evento, as revisões prevista e observada, o preço, o saldo e o estoque. O domínio fornece um retrato coerente desses valores. Um evento sem oferta segue a regra comum do relógio.

O [kernel](<../../kernels/src/society/agenda.rs>) encontra a menor chave de cada página lógica de 16, reduz as páginas, conta o grupo de prazo e fase e compacta as decisões pela chave canônica. A seleção custa no máximo uma busca sobre 64 itens por decisão e duas varreduras por grupo. Uma máscara de 64 bits pertence ao dono da linha. O corte preserva a fila de eventos futuros. Cada decisão consome um bloco Philox, inclusive uma derrota ou oferta vencida.

A oferta só é elegível quando as revisões coincidem e há estoque e saldo. A concessão exclusiva vale para aquele recurso, fase e instante. O recibo autoriza a tarifa da proposta vencedora uma vez. O livro de compras cuida do lançamento e das reservas entre instantes. Uma derrota indica o primeiro segundo disponível depois da disputa para nova decisão. Esse prazo independe do corte. Para agir nesse segundo, o consumidor deve parar na disputa e apresentar um novo evento. Se o corte já passou do prazo, o consumidor só pode agendar no futuro disponível. Avançar outra vez o relógio pendente no mesmo segundo preserva o cursor.

A continuação é em memória. O diário HCJ1 mantém seu limite de 16 eventos e não serializa ofertas ou recibos desta extensão. Reúna todos os concorrentes antes de fechar o instante. Limites observáveis incluem 64 eventos e 64 ofertas por linha. Identidade duplicada, oferta sem evento, intervalo inválido e esgotamento de cursor ou tempo recusam a candidata inteira. O [protocolo de execução](<../architecture/adr/0100-society-pages.md>) delimita a disponibilidade por dispositivo.

## Reprodução

Na revisão técnica limpa, em um M1 habilitado para a [qualificação](<multiplatform-qualification.md>), execute `bash scripts/metal/qualify.sh agenda DIRETORIO_NOVO SHA_BASE`. O diretório deve estar fora da árvore. Espere o selo de conclusão e execute `python3 -B scripts/metal/record.py agenda DIRETORIO_NOVO`. Os testes dos leitores rodam fora da GPU com `python3 -B -m unittest discover -s scripts/metal`.

## Regressões de recibo

Comparar os prazos de todos os recibos entre os avanços direto e dividido. Recusar no leitor um prazo deslocado da decisão ou a troca do preço cotado, inclusive em uma autorização sem oferta. Conferir o segundo máximo sem publicar uma decisão parcial.
