# PSI-08 — dez lembranças de um único boato

O [ensaio executável](<../../../scripts/eval/village-reflections.ts>)
usa a fundação sintética de [VID-02](<../needs/README.md>) e a regra de
[PSI-02](<../claims/README.md>). O morador 1 observa um pagamento e
relata ao morador 0 a versão 1 da proposição 7. O relato chega no segundo
28.800. Confiança zero, importância 10.000 e uma fonte identificada pela
pessoa fornecem a base da comparação.

O perfil `RUMINATIVE` usa a chave 17 e 23, saliência 10.000, pendência
aberta e pressão inicial zero. A espera termina em 431.999. Os quatro
déficits iniciais de 9.000 deixam o corpo acima dos limiares de
interrupção para isolar a experiência, como no controle longo de
[PSI-03](<../emotions/README.md>). O primeiro dia começa às oito da manhã.
A previsão é chegar ao teto de duas retomadas por dia civil, continuar
com uma fonte e ocupar 600 segundos.

Em um braço separado, um pedido pessoal no instante de partida permite
comparar a primeira lembrança escolhida com a espontânea. A execução
espontânea restaura o documento de reflexão em JSON no primeiro saldo
parcial, durante o minuto e depois em cortes sucessivos até o fim do
quinto dia. Cada corte compara as três projeções com um avanço desde
a abertura. A primeira diferença deve aparecer em `divergence`, que
permanece nulo na ausência de diferenças.

Com Node 24 e dependências instaladas, rode na raiz.

```bash
node scripts/eval/village-reflections.ts
npx vitest run --project engine --project scripts src/village/reflections.test.ts scripts/eval/village-reflections.test.ts --maxWorkers=1
```

A medição repete o cenário 20 vezes após a execução de referência.
Os tempos de máquina ficam fora dos hashes e do estado da pessoa.
Consulte o [contrato](<../../../docs/engineering/village-reflections.md>)
e os [resultados](<../../../docs/evaluation/2026-12-22-psi-08-village-reflections.md>).
