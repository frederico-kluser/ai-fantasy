# Trabalho recuperado do protótipo

[Estado do desenvolvimento](<../../../ROADMAP.md#estado-do-desenvolvimento>) · [Inventário original](<../archive/ROADMAP-legacy.md#trabalho-salvo>)

Em 28/12/2026 foram recuperadas cinco cópias locais com código, testes, entradas e relatórios. Cada patch guarda apenas a diferença em relação à base indicada. Por exemplo, CUL-01 já continha ECO-06, por isso a base escolhida inclui esse trabalho. A árvore reproduzida inclui os arquivos rastreados e os novos arquivos das tarefas, sem os caches ignorados. A comparação foi feita pelo identificador Git da árvore completa.

| Prompt e situação histórica | Patch | Base para aplicar | Arquivos no patch | Árvore reproduzida |
| --- | --- | --- | ---: | --- |
| [CUL-01](<../prompts/CUL-01.md#retomada-do-protótipo-arquivado>) · PR antigo fechado | [Costumes](<cul-01.patch>) | `e7da73d` | 22 | `e737c9d2740262d0d9568e450d4489c248148d4c` |
| [DIL-03](<../prompts/DIL-03.md#retomada-do-protótipo-arquivado>) · ensaio salvo | [Histórias de vida](<dil-03.patch>) | `343c5ba` | 11 | `f9766e50d2efbc041824c9e824b6138280544488` |
| [OBSERV-03](<../prompts/OBSERV-03.md#retomada-do-protótipo-arquivado>) · painel arquivado | [Comparação de vilas](<observ-03.patch>) | `9513b84` | 31 | `4bf5de55390858ae6c547c9d19ae3943f3d71f34` |
| [RET-00](<../prompts/RET-00.md#retomada-do-protótipo-arquivado>) · correção adicional | [Extremidades dos intervalos](<ret-00.patch>) | `9513b84` | 6 | `99a38a2612856b23ffb2bfd97465ae75169399fb` |
| [TEC-01](<../prompts/TEC-01.md#retomada-do-protótipo-arquivado>) · adoção em teste | [Técnicas](<tec-01.patch>) | `b37e886` | 24 | `6a07de928954758f7a9ff32d66395b9a53a86524` |

O [caso adicional do inventor](<../retomada-2026-12-22-inventor.patch>) permanece separado. Para [ECO-07](<../prompts/ECO-07.md#retomada-do-protótipo-arquivado>) há somente o registro de preparação da branch. A comparação de árvores comprova a recuperação do conteúdo. Os resultados dos relatórios continuam históricos e cada consumidor nativo deve repetir as provas.

## Como conferir

Na raiz de um clone com histórico completo, use Bash e substitua o nome e a base pelos valores da mesma linha. A verificação usa um índice temporário, preserva o índice atual e não troca arquivos do projeto.

```bash
(
  set -eu
  nome=cul-01
  base=e7da73d
  arquivo="docs/planning/legacy/$nome.patch"
  temporario=$(mktemp -d)
  export GIT_INDEX_FILE="$temporario/index"
  git read-tree "$base"
  git apply --cached --check "$arquivo"
  git apply --cached "$arquivo"
  git write-tree
)
```

Compare o último identificador com a coluna **Árvore reproduzida**. Para consultar um arquivo, use `git show <árvore>:<caminho>`. Os patches são referências para extração de cenários em cópias separadas. Sua aplicação sobre a biblioteca atual poderia repor o antigo roadmap, o cliente web e configurações antigas de CI.
