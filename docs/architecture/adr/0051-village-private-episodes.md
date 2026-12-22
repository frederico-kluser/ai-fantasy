# ADR 0051 — Separar a história da vila da memória individual

- **Status:** Proposto
- **Data:** 2026-12-22
- **Decisores:** @frederico-kluser
- **Relacionado:** [PSI-01](<../../planning/prompts/PSI-01.md>),
  [ADR 0039](<0039-village-archive-and-projections.md>),
  [ADR 0046](<0046-village-local-encounters.md>),
  [R07](<../../planning/research-findings.md>)

## Contexto

Um pagamento pode alterar o saldo no livro, ser observado apenas em parte e
ser esquecido. A projeção técnica de ARQ-01 inclui metadados da ocorrência
e da linhagem úteis à auditoria. Entregá-la ao decisor permitiria identificar
uma testemunha oculta ou consultar outra versão após esquecer um detalhe.
A transição da cena antiga guarda até 50 lembranças por personagem. Esse limite
poderia eliminar o único vínculo com uma obrigação antiga.

## Decisão

1. A revisão canônica de ARQ-01 guarda as ocorrências e as cadeias de recibos.
   O livro de contas conserva a referência causal da obrigação. Uma consulta
   sobre a memória nunca escreve em nenhum dos dois.
2. Construímos um índice derivado por destinatário. Uma entrada versionada e
   esparsa guarda a importância pessoal e a identificação explícita da fonte
   imediata no recebimento. A cadeia técnica só permite validar a atribuição e
   limitar a fidelidade e o alcance de uma cópia retransmitida.
3. O coordenador escolhe a identidade e o corte autorizados. O arquivista
   recebe somente campos permitidos de ocorrências consolidadas. O decisor
   recebe somente o resumo dos próprios recibos. Um apelido só resolve uma
   entrada presente nessa leitura, sem consulta ao arquivo por id global.
4. O envelhecimento usa a [curva hiperbólica de R07](<../../studies/AI-Fantasy-Pesquisa.md>)
   com divisão inteira e tempo desde o recibo. Uma cópia pode perder o nome
   da fonte, os detalhes e, por fim, a impressão. A memória individual da
   vila independe do limite de transição da cena. PSI-02 tratará a revisão
   de crenças. Os consumidores decidirão como usar o estado na escolha de atos.

## Consequências

A mesma revisão, as mesmas impressões e o mesmo corte reproduzem a leitura,
inclusive após uma consulta posterior. Uma leitura do morador examina apenas
seus recibos. A reconstrução exige validar o arquivo inteiro e ordenar as
listas por pessoa. As impressões precisam acompanhar a revisão correta quando
um consumidor reabrir o índice. O índice é descartável e não muda os formatos
de ARQ-01, ARQ-02 ou LAR-04.

A fidelidade recebida já incorpora a perda na transmissão. A projeção omite
o caminho causal, o autor do fato e a identidade de quem o percebeu primeiro.
A taxa de perda e os limiares são calibração inicial do simulador. A
identidade do leitor continua sob responsabilidade do coordenador. Entregar
o índice a uma regra privada permitiria trocar o leitor ou retroceder o corte.

## Alternativas consideradas

- Apagar notícias antigas impediria reconstruir a perspectiva em um corte
  anterior e auditar a origem de uma obrigação.
- Aplicar desgaste a cada leitura faria o resultado depender da frequência
  das consultas.
- Reutilizar os apelidos da projeção de auditoria manteria uma ligação
  entre dados visíveis e dados que o morador já esqueceu.

## Critérios de verificação e reversão

A [especificação e lista de testes](<../../engineering/village-episodes.md>)
cobrem a reabertura de 51 lembranças, o pagamento parcial, a ocultação
da fonte e a equivalência dos cortes. Para reverter, retire a API e o índice
derivado, preservando os documentos de entrada e os livros originais.

## Referências

[Conhecimento privado da vila](<../village.md#53-conhecimento-privado>) e
[memória e perspectiva](<../simulation-model.md#12-memória-fatos-e-perspectiva>).
