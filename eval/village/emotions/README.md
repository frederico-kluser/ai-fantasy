# PSI-03 — medo antes do sono e controle diário de justiça

O [ensaio reproduzível](<../../../scripts/eval/village-emotions.ts>) usa
a fundação de [VID-02](<../needs/README.md>) às 8 horas. Para isolar três
horas de sono contínuo, a sede inicial vale 2.500 pontos. A percepção de
uma ameaça no segundo 28.800 tem importância 8.000 e fidelidade 10.000.
A base de medo é 1.000. O sono começa nesse segundo e termina em 39.600.
A leitura inicial deve indicar tensão e a final deve mostrar medo 5.000.

A segunda execução reconstrói o corpo pelas entradas até o segundo 32.707.
Nesse corte, valida a continuação emocional gravada em JSON. Os hashes
de corpo e emoções no corte e na saída precisam coincidir com a referência.
O teste independente de interrupção começa com 7.499 de sede e registra
somente os dez segundos de sono realmente cumpridos.

O controle diário usa a cena sintética com sementes 11 e 23. A campanha
começa com déficit de justiça 1.000 de 0 em relação a 1. A versão antiga
percorre as transições reais de fatia. A vila carrega a fração de dia para
a próxima janela. A comparação cobre um dia e duas metades.

Rode na raiz com Node 24 e dependências instaladas.

```bash
node scripts/eval/village-emotions.ts
```

Consulte a [especificação](<../../../docs/engineering/village-emotions.md>)
e o [relatório](<../../../docs/evaluation/2026-12-22-psi-03-village-emotions.md>).
