# Hermeneutic Core · Vila local

Este pacote abre uma vila já formada de 100 moradores e 25 lares. O servidor
local recebe comandos de texto pela entrada padrão e responde pela saída
padrão. O executor `hc-guard` usa a GPU para decidir e registrar os atos.
O cenário tem escassez de alimentos. Uma conta que fecha corretamente ainda
pode deixar moradores com fome.

## Antes de abrir

Use um Mac com Apple M1, 16 GiB de memória e macOS 27.2, conectado à tomada.
Guarde juntos `hc-game`, `hc-guard`, `world.hcu`, `README.md` e `LICENSE`.
Obtenha o pacote inteiro de uma fonte confiável e confira os hashes publicados.
Mantenha as permissões de execução dos dois programas. Não há conexão de rede,
instalação de compilador nem chave de serviço para configurar.

O exemplo abaixo parte do Terminal já aberto na pasta do pacote. A partida
usa outra pasta, vazia e privada. Execute uma partida por vez.

```sh
pacote="$PWD"
partida=$(mktemp -d "$HOME/vila.XXXXXXXX")
printf '%s\n' "$partida"
cd "$partida" && "$pacote/hc-game" --width 64
```

Guarde os dois caminhos. O servidor aguarda a primeira linha sem imprimir
uma saudação. Use a largura padrão 64 ou escolha 128 ou 256. Digite cada
comando em uma linha, em ASCII e com letras maiúsculas como abaixo.

```text
CAPS
STATUS
WAIT
```

`CAPS` informa os locais e as permissões do momento. `STATUS` mostra ramo,
dias completos, segundo simulado, posição do jogador, área ativa e pendência.
`LOCATE 0 42` posiciona o jogador em 0 e ativa a área 42. `LOCATE 0 none`
retira o foco da área. Os locais da vila são 0, 1, 2 e 42.

## Responder ao mundo

- `DAY` avança um dia. `WAIT` tenta parar em uma caminhada delegável.
  Sem caminhada disponível, a resposta `DAY` traz os dias completos e o
  segundo da virada do dia.
- A resposta `WALK` traz, nesta ordem, ramo, revisão, identificador, morador,
  origem, destino, início, prazo e trechos separados por vírgulas. A partida
  aguarda o jogo. Repetir `WAIT` devolve a mesma pendência.
- Use `REPORT ramo revisão identificador arrived prazo` ou substitua
  `arrived` por `blocked`. Substitua os quatro campos numéricos pelos
  valores da resposta `WALK`. O prazo é um segundo simulado. A resposta
  `EVENT` confirma o resultado. Não há cobrança dupla pelo mesmo retorno.
- Use `NEXT ramo revisão identificador posição` para consultar os avisos a
  partir de uma posição. 0 pede a caminhada e 1 pede o resultado se já
  estiver disponível. `END` indica o fim dos avisos disponíveis.
- `ERR` indica recusa. Confira `STATUS` e `CAPS` antes de continuar.
  `QUIT` encerra com `BYE`.

## Salvar, continuar e transferir

Cada mudança aceita grava `live.hcu` na pasta da partida antes da resposta.
Depois de encerrar, execute `"$pacote/hc-game" --continue` nessa mesma pasta.
Para guardar outra cópia, envie `SAVE 0`. A resposta `SAVED 0` confirma
`save-0.hcu`. Escolha um número de 0 a 99 ainda livre.

Para continuar em outra instalação compatível, transfira o pacote completo
e a cópia salva. Crie outra pasta privada e vazia e coloque nela a cópia
com o nome `save.hcu`. Atualize a variável `pacote` com o caminho absoluto da
segunda instalação e execute `"$pacote/hc-game" --resume` na nova pasta.
Para abrir um ramo a partir de uma pausa do ramo 1, use
`"$pacote/hc-game" --resume --fork 2`. Escolha um número maior que o ramo de
origem. Mantenha os arquivos de partida privados, pois incluem o histórico
integral.

## Escopo

O servidor fornece uma interface local para um jogo externo. Não inclui
interface gráfica, criação de mundos, edição de parâmetros ou exportação
de personagens. O cenário cobre até 30 dias. A verificação de integridade
dos arquivos não autentica o distribuidor. A licença do código acompanha
o pacote em `LICENSE`.
