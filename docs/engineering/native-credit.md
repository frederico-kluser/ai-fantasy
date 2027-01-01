# Confiança no fiado

## Plano de testes de FAL-03

1. T1 · O morador 7 pergunta por comida no balcão e compra a crédito. A testemunha direta ouve a promessa. Até o vencimento inclusive, a dívida permanece aberta e a confiança inicial é zero. Só a quitação transfere dinheiro. Recusar venda à vista, outro autor e observação anterior ao recibo.
2. T2 · Após o prazo, a testemunha no balcão perde 3.000 pontos de confiança no comprador e nega novo fiado. Incorporar a percepção ao morador e verificar a emoção e a memória. Pagar em dia eleva a confiança em 1.000. Pagar com atraso quita a dívida e preserva a quebra da promessa.
3. T3 · Uma pessoa fora da escuta direta conserva a confiança inicial e a decisão nas continuações pontual e inadimplente. Testar fragmento, ausência e distância do balcão no momento da consulta. Conferir a resposta nas três larguras e a recusa de vazamentos no transporte.

## Do pedido à nova decisão

[MER-02](<native-trade.md>) emite a promessa no recibo da venda a crédito. O evento da pergunta e o da venda têm IDs diferentes. Neste cenário, quem escuta diretamente a pergunta pública do comprador no [encontro](<native-encounter.md>) acompanha também os termos acordados naquele balcão e naquele segundo. Ao voltar ao balcão, a pessoa pode conferir o cumprimento pelo registro local. O cenário não inclui boatos, pagamentos parciais ou reputação global.

Use `LocalGpu::review_credit` com a versão vigente de `Sale`, o `Encounter` da pergunta e o `MealPlan` atual de quem decide. Os três registros pertencem ao mesmo ramo. O plano fornece lugar, hora e traço inicial. O recibo completo fica com o coordenador. Cada linha da GPU produz uma resposta particular a um novo pedido de fiado.

| Evidência disponível | Promessa | Variação da confiança | Percepção |
| --- | --- | --- | --- |
| Ausente, fragmento ou consulta longe do balcão | Unknown | 0 | Nenhuma |
| Prazo em curso, inclusive o segundo do vencimento | Open | 0 | Surpresa |
| Quitação até o prazo | Kept | +1.000 | Ganho |
| Prazo ultrapassado com saldo em aberto | Broken | −3.000 | Ameaça |
| Quitação tardia | Late | −3.000 | Ameaça |

A [regra de comércio](<../../kernels/src/history/trade.rs>) limita a confiança a ±10.000 e responde com `Act::Refuse` a partir de 3.000 pontos de desconfiança. Nos outros casos responde com `Act::Accept`. Esses valores são parâmetros fixos desta prova. A resposta vale para uma obrigação e um comprador. O traço pessoal permanece intacto. Uma consulta repetida ao mesmo recibo não acumula penalidades. Só uma nova venda autorizada movimenta estoque, dinheiro ou dívida.

Guarde o resultado privado e aplique sua percepção uma vez em [advance_residents](<native-resident.md>) junto às demais percepções daquele instante. O ID é o da venda, a fonte é o comprador e o assunto identifica o balcão. Se mudar de local, guarde as lembranças anteriores. Uma consulta fora do balcão avalia apenas o acesso atual ao registro. A aplicação é responsável por conservar o histórico dos encontros e não reenviar a mesma notícia.

## Transporte e controles

A operação 4 de `Trade` usa palavras de 32 bits e pares de parte baixa e alta para eventos e segundos. A ordem de entrada é operação, evento, comprador, local, compra, vencimento, pagamento ou zero, instante do recibo mais recente, autor, lugar do encontro, escuta, leitor, lugar atual, instante atual, confiança inicial e indicador de pergunta pública. A escuta vale zero na ausência, um no contato direto e dois no fragmento.

Cada resposta contém operação, evento, leitor, comprador, estado na ordem da tabela a partir de zero, confiança assinada, ato e sinal de NPC-01 acrescido de um. Zero indica ausência de percepção. O transporte recusa campos truncados, identidades trocadas, datas incompatíveis e divulgação sem acesso. O coordenador descarta o lote em falha de transporte.

## Repetição

Prepare o [perfil Metal](<native-metal.md#execução-local>) e rode o [consumidor local](<../../crates/engine/examples/check_credit.rs>) com o supervisor da mesma revisão.

```bash
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
cargo run --frozen --release -p hermeneutic-core --example check_credit -- target/release/hc-guard
```
