# Histórias de dívida, recusa e rumor contestado

## Plano de testes de FUT-14

1. Financiar uma compra, registrar atraso e ouvir o relato. Usar a avaliação privada numa conversa posterior. Exigir a recusa, a percepção citada e a mudança de juízo. Remover só a citação e exigir ausência do padrão. Repetir e permutar os comprovantes.
2. Confirmar o emprego na rotina e na biografia. Comparar duas histórias com e sem a contratação privada. Conferir igualdade de conteúdo, texto, tamanho e ordem da vista pessoal antes da divulgação. Restringir comprovantes técnicos ao diagnóstico. Testar o leitor externo e outra pessoa do contrato.
3. Ler a dívida antes da entrega, após a entrega, no pagamento parcial, no vencimento, na mora e após a quitação. Repetir os cortes históricos sem alterar os diários, o relógio nem os sorteios.
4. Entregar versões incompatíveis em dois turnos com autores distintos. Conferir a fronteira do segundo recebimento, recuperar as duas cadeias autorizadas e preservar a distinção entre alegação e pagamento. Conferir o intervalo e a preferência de ordenação.
5. Recusar autoridade inválida, corte futuro, janela invertida, excesso de registros e projeções com dados ocultos. Testar os formatos locais com quadros fixos. Repetir a prova nas larguras 64, 128 e 256.

## Uma consulta e uma perspectiva

O coordenador associa as [fontes de uma história](<../../crates/engine/src/stories.rs>) a uma revisão confirmada. `Sources` recebe a [biografia](<native-biography.md>), um [contrato](<native-loans.md>), o [diário de relatos](<native-rumors.md>) de uma pessoa, até oito respostas de conversas e uma [rotina](<native-routines.md>) opcional. O diário local usa a chave do pedido original como proposição. O contrato pode ter nascido em um ancestral da biografia atual. O coordenador autentica essa ancestralidade, os fatos de conversa e o pertencimento das fontes ao ramo. A consulta não exige que uma compra anterior à bifurcação seja lançada de novo.

O coordenador escolhe uma única perspectiva ao criar a sessão. `reader` recebe a identidade já autenticada. `diagnostics` exige autorização técnica externa. Entregue ao jogo apenas os resultados da sessão pessoal autorizada. As fontes e a sessão permanecem com o coordenador. Consultar outro instante não altera evidências, estado, sorteios, agenda ou disposição para negociar.

`Session::find` recebe um intervalo inclusivo e a modalidade de interesse. O primeiro despacho usa o índice por papel de ator da biografia. A seleção inclui somente registros sobre o devedor na janela, com as permissões acumuladas até o corte. O [programa 14](<../../kernels/src/society/stories.rs>) verifica as autorizações financeira e pessoal antes de ligar as evidências. O devedor e o credor têm acesso aos lançamentos. Só o titular da avaliação recebe suas causas e os relatos que ouviu. Um terceiro sem acesso recebe um vetor vazio. As leituras técnicas incluem os identificadores mundiais e as referências às origens.

A contratação só entra como contexto com a identificação das duas pessoas, coincidência de local e início com a rotina confirmada e vigência na data considerada. O intervalo de emprego é fechado no início e aberto no fim. Um registro parcial que só identifique a trabalhadora não revela o empregador, nem altera a quantidade ou a ordem das histórias. A contratação não constitui evidência causal de recusa.

## Padrões suportados

| Padrão | Evidência no corte |
| --- | --- |
| `Debt` | A entrega financiada abriu a obrigação. A GPU lê o saldo e o prazo das operações até o corte, inclusive as prorrogações. Zero indica quitação na janela. |
| `Breach` | A dívida continua positiva depois do último segundo de pagamento em dia. A situação atual muda com uma extensão válida ou a baixa. O registro original da mora pertence ao contrato. |
| `Refusal` | A percepção de atraso alterou a disposição de aceitar para recusar. A resposta posterior, ligada ao pedido e ao recibo local, usou essa avaliação com prazo válido, recursos disponíveis e sem outro modificador social. |
| `Contested` | Dois relatos do mesmo assunto afirmam cumprimento e atraso, com ou sem explicação. A retirada ou substituição do relato afasta a versão anterior. A consulta registra as alegações e suas cadeias, sem decidir qual descreve o acontecimento real. |

Dívidas em curso podem ter começado antes da janela. Uma dívida quitada antes do primeiro segundo consultado não entra. Para os padrões sociais, ambas as pontas da sequência devem estar dentro da janela. A visão privada conserva os números locais e as fontes reconhecidas. Raiz, referências técnicas da transmissão, fato de fala, emprego técnico, pedido e número da operação de retirada ficam restritos ao diagnóstico.

O programa prioriza a modalidade solicitada. As demais seguem na ordem da tabela. Dentro da mesma modalidade vem primeiro o término mais recente. Empates usam a ordem lexicográfica da projeção já autorizada. O dispositivo elimina repetições dos mesmos comprovantes e testa cada par incompatível uma vez. O formato de saída não contém posição global, total antes da autorização ou espaços reservados para fatos omitidos.

## Registrar uma decisão

Para uma nova negociação, o coordenador conserva a [captura](<../../crates/engine/src/staging.rs>) do pedido e fornece a oportunidade seguinte a `Reply::answer`. A posição indicada nas vontades deve pertencer ao titular da avaliação, que também deve ser o destinatário do pedido. O requerente deve ser a pessoa avaliada. A GPU recupera o juízo no segundo reservado pela conversa. A confiança dirigida usada no turno corresponde ao valor revisado. As demais vontades, recursos e condições continuam sob as [regras da conversa](<native-turns.md>).

A resposta conserva o ato selecionado e a captura imutável para encenação posterior. Pode haver interrupção, silêncio ou pedido de esclarecimento. Não se exige notícia recente para consultar uma avaliação anterior. O reconhecimento de recusa compara na GPU os dois identificadores do pedido, o autor, o destinatário, a proposição, o número e o fato do recibo, a ordem temporal, a mudança de juízo e o ato efetivo. O controle `without_citation` remove somente a referência local. A proximidade temporal entre dano e fala não substitui a referência ausente.

## Limites e reprodução

Há uma contratação contextual por história, um contrato com até 64 operações, até 64 referências de biografia, 16 recebimentos e oito decisões por consulta. O quadro HCS1 tem 1.176 palavras de entrada. Até 32 resultados de 42 palavras cabem na resposta. Excesso de capacidade recusa a consulta inteira. O trabalho sobre os relatos tem limite fixo de 120 pares. As relações familiares complexas e rivalidades recíprocas continuam fora deste perfil.

Execute `cargo test --frozen -p hermeneutic-core --lib stories::` para conferir os [quadros locais](<../../crates/engine/src/stories/tests.rs>). O [consumidor](<../../crates/engine/examples/check_stories.rs>) usa sementes 91 no relógio e 11 nas conversas. O [plano de prova](<../../scripts/metal/plans/stories.py>) prevê 138 despachos por largura e 414 por execução. Na revisão limpa, sob supervisão do [perfil Metal](<native-metal.md#execução-local>), execute `bash scripts/metal/qualify.sh stories DIRETORIO_NOVO SHA_BASE` e confira `python3 -B scripts/metal/record.py stories DIRETORIO_NOVO`.
