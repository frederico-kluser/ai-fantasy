# PSI-02 — revisão de alegações e retratação privada de E1

## Caso e procedimento

A [regra](<../engineering/village-claims.md>) e o
[ADR 0052](<../architecture/adr/0052-village-private-claims.md>) foram
exercitados na revisão de PSI-02 sobre `7539ed6`. O perfil sintético roda
com Node 24, sem IA, rede, sorteio ou relógio real no motor. O arquivo de
ARQ-01, as impressões, as anotações de alegação e as projeções usam os
respectivos formatos v1. A regra usa votos por origem reconhecida.

O [cenário reproduzível](<../../eval/village/claims/README.md>) registra
o pagamento de 7 em 1.295.999 s, no fim do dia 15. B recebe dez cópias da
versão 1 e C recebe uma. A variante entrega uma retratação a B em
1.296.000 s. O controle termina no mesmo segundo, sem essa entrega.
A retomada começa pelo arquivo e pelos dois documentos de anotações
gravados em JSON. O motor valida novamente os recibos. O cenário recompõe
o alvo a partir das entregas de B e reaplica o sufixo.

## Resultados observados

| Entrada | Esperado | Observado |
| --- | --- | --- |
| Dez relatos da mesma origem | Um voto | Uma raiz e 5.200 pontos para B. |
| Controle sem retratação | B e C mantêm o apoio | Ambos aceitaram a versão 1. |
| Retratação entregue só a B | Só B perde o apoio | B ficou em dúvida e C conservou a versão 1. O hash de C e os fatos permaneceram iguais aos do controle. |
| Retomada do dia 15 | Mesmo alvo e mesma decisão | O alvo recuperado foi o recibo 1 de B. A leitura final coincidiu. |
| Volta A → B → C → A | Preservar a testemunha | C atribuiu o relato a A, com 4.160 pontos. A conservou apenas a própria observação de 10.000 pontos. |
| Dez versões sucessivas da mesma fonte | Evitar o retorno de uma versão superada | A décima obteve 5.200 pontos. Depois da retirada não restou apoio. |
| Duas fontes contrárias | Dúvida no empate e com margem inferior a 1.000 | 5.200 contra 5.200 devolveu `TIE`. 6.000 contra 5.200 devolveu `NARROW_LEAD`. |
| Mudança de autor oculto, intenção e número de raízes reais | Mesmas pistas, mesmo resultado | As projeções privadas foram idênticas entre rumor, mentira e equívoco, inclusive com duas raízes ocultas. |

| Estado comparado | Hash canônico |
| --- | --- |
| Prefixo no dia 15, antes e depois da restauração | `f61c1f604f9aff82` |
| Controle dos dois irmãos no corte final | `fddb1ca245f9a7d7` |
| Com retratação, execução contínua e retomada | `c0bbe7a48296ad65` |

As duas condições terminaram no corte previsto. As verificações dos
prefixos e dos resultados finais coincidiram, sem intervalo de divergência.

## Ciclo e custo medido

O primeiro vermelho detectou o módulo e a função pública ausentes.
Com a interface mínima, 14 dos 21 testes falharam. Os 37 testes com
PSI-01 passaram após a implementação. O teste adicional de dez versões
expôs o retorno da nona após a retirada da décima. O índice passou a
registrar o instante de substituição. O teste da retomada completa também
falhou antes de o ensaio recompor o alvo a partir do documento salvo.

No Mac mini, com um worker, as duas primeiras execuções verdes dos 40 testes
em cinco arquivos levaram 4,78 s e 5,23 s no Vitest, com picos de 422 e
407 MiB no monitor externo. A segunda incluiu a restauração dos três
documentos. A média foi 5,005 s e o p95 empírico por posto superior foi
5,23 s. O processo do ensaio completo levou 1,1 s com pico de 122 MiB,
incluindo a inicialização. O ESLint dos dez arquivos TypeScript terminou
sem avisos. As três configurações do motor passaram no TypeScript.

## Reprodução e limites

Execute na raiz do projeto com dependências instaladas.

```bash
npx vitest run --project engine --project scripts src/village/claims.test.ts src/index.test.ts scripts/eval/village-claims.test.ts src/village/episodes.test.ts scripts/eval/village-episodes.test.ts --maxWorkers=1
node scripts/eval/village-claims.ts
npm run typecheck --workspace @ai-fantasy/engine
```

As duas amostras da suíte descrevem verificações focadas. O alcance se
limita à revisão privada do episódio, com as combinações de rotina e
orçamento do mês reservadas à [LAR-07](<../planning/prompts/LAR-07.md>).
A calibração é sintética. O agrupamento conservador pode subestimar apoio
independente sem origem reconhecível. Para reverter, retire o índice e a
API derivados e preserve os documentos e o arquivo da última revisão válida.
