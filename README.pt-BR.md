# Port Gellhorn

[English](README.md) | **Português**

*A cidade esquecida de Leonida, e este port para PC: GTA VI no hardware que ninguém planejou.*

![A primeira página do launcher: um pôr do sol em pixel art sobre a água com palmeiras, "Greetings from Port Gellhorn" e o botão de começar](launcher/pictures/welcome.png)

O [ReVIctory](https://github.com/ReTerryDavis/ReVIctory) roda a versão de Xbox Series de Grand Theft Auto VI no Windows,
com a sua própria cópia. Ele pede pelo menos 32 GB de RAM e foi feito numa RX 9070 XT. Este projeto o faz rodar num PC
bem mais fraco: Radeon RX 7600 de 8 GB, um Xeon E5-2680 v4 de 2016, 16 GB de RAM e Windows 10.

> Este repositório e suas versões não têm nenhum arquivo nem código do jogo. Você precisa da sua própria cópia, com os
> arquivos legíveis no disco. Nada aqui descriptografa nada.

## O que é e como roda

A partir da versão 0.3.0 o motor é o [larp](https://github.com/gamingwithhomie/larp), do canal dele para placas AMD:
branch `amd-test`, commit `ce34809` (a versão 1.1.12-amd dele), GPL-3.0-or-later. Até a versão 0.2.0 era o ReVIctory com o meu patch, e todos os
números de [O que funciona](#o-que-funciona) pra baixo são daquele motor. O larp é outro fork do VIctory. Como o
ReVIctory, ele carrega o próprio código da versão de Xbox Series e responde o que o jogo pede ao console. Diferente do
meu patch no ReVIctory, ele leva a memória gráfica do jogo pra placa sem páginas vigiadas nem comparação de cópias, faz
ray tracing de verdade e monta todos os pipelines no menu do jogo.

Como um jogo começa aqui:

1. O `setup.ps1`, ou o Compilar do launcher, clona o larp nesse commit e aplica o `patches\larp-rx7600.patch`, que
   fica vazio enquanto eu não mudo nada no larp. Ele compila o `larp.exe` e põe do lado o D3D12 Agility SDK 1.621.0 da
   Microsoft em `D3D12\` e os arquivos do FSR 2.4.0 da AMD em `fsr\`. Cada um desses arquivos precisa ter o seu
   SHA-256 e a assinatura de quem o fez. A compilação também compila os shaders de troca do larp, com o dxc do Windows
   SDK. O launcher pode, em vez disso, baixar o mesmo motor pronto da página de versões, assinado por mim. Nenhum
   arquivo da NVIDIA é baixado nem empacotado.
2. O launcher abre `larp.exe run game_scarlett_master.exe --execute --console series-s` com os valores do
   `presets\larp-rx7600.txt`: FSR 3.1 no Qualidade, geração de frames desligada, limite de 30 frames por segundo, sem
   mods. Os quatro que o menu do larp no jogo (F10) também muda ficam no `settings.ini` do larp, os outros vão como
   variáveis de ambiente. Numa RX 7600 ele soma `--stream-budget 2500`, 2.500 MB pra texturas e geometria carregadas
   aos poucos, que é o conselho do próprio larp pra placas de 8 GB.
3. A primeira vez que abre é lenta: o larp monta os pipelines da placa no menu do jogo e guarda no cache dele. Não tem
   passo de shaders nem aquecimento antes, como tinha com o ReVIctory.
4. O larp guarda caches, saves e configurações em `%LOCALAPPDATA%\larp`. No primeiro jogo o launcher copia os saves do
   ReVIctory pra lá. Nada do ReVIctory é movido nem apagado.

Neste PC, com o larp:

| | |
|---|---|
| Compilar com o `setup.ps1` | [a medir] |
| Primeira vez, até o menu do jogo com os pipelines prontos | [a medir] |
| Das outras vezes, até o menu do jogo | [a medir] |
| Primeira sala jogável, frames por segundo desenhados | [a medir] |
| A cidade, parado | [a medir] |
| Memória da placa no pico | [a medir] |

## O que funciona

Medido nesse único PC, perfil do Series S (1280x720 desenhado, 1920x1080 na tela), na versão 0.2.0, até 2026-12-06:

| Parte | Como está |
|---|---|
| Menus, com o teclado | Funciona |
| Cena do prólogo | Funciona, devagar: 8 a 16 frames por segundo |
| Primeira sala jogável | Funciona: cerca de 27 frames por segundo na versão 0.2.0 (22 na 0.1.1) |
| Geração de frames FSR | Funciona: cerca do dobro na tela |
| Som e saves | Funcionam |
| Desenhado em 1440p, mostrado em 4K (Series X) | Funciona, devagar: 10 a 11 frames por segundo na primeira sala |
| A cidade | Funciona, devagar: joguei uns 100 minutos, 15 a 20 frames por segundo na minha contagem, com travadas. Parado, a versão 0.2.0 desenha 24 a 28 (35 a 41 ms por frame). Os interiores ficam claros ou escuros demais |
| "Gone Fishing", o crash da [issue #3](https://github.com/luannzin/port-gellhorn/issues/3) | Passa: joguei até o fim no motor 0.5.0, a ilha inclusive |
| 30 frames por segundo de verdade | Ainda não: só em alguns testes na primeira sala |

Desde a versão 0.2.0 o motor do launcher é o ReVIctory 0.5.0 com as minhas mudanças e as correções de crash. A
primeira sala levou 36,7 e 37,6 ms por frame em dois testes da versão 0.2.0 (27,2 e 26,6 frames por segundo). Em
2026-12-05 liguei o Resizable BAR na BIOS e, com um driver mais novo, o
processador passou a ver os 7,98 GB da placa. Três testes assim deram 35,9, 33,9 e 35,2 ms: nada mudou no frame. O
ReVIctory pede ao Direct3D 12 memória da placa que o processador escreve, e neste Windows 10 a resposta é que não tem
suporte, então os dois caminhos dele pro Resizable BAR ficam fechados aqui. Nem ajudariam muito: o que deixa os
últimos 460 a 880 MB da memória do jogo fora da placa é espaço na placa, e essa memória ocupa o mesmo espaço. A lista
de views maior que o Resizable BAR agora permite, tirar o nível mais alto das texturas grandes, guardar menos espaço
pros render targets e a janela em tela cheia sem borda não deram nada, medidos pelos próprios contadores. Do 0.6.0 do
upstream peguei duas correções de imagem (um céu que ficava preto por um frame e um cache de valores dos shaders);
imagens certas com elas.

De 41 testes entre a noite de 2026-12-04 e 2026-12-05, 5 foram rápidos (31,6 a 32,6 ms) e 32 lentos (34,3 a 36,2):
o lento é o normal, e nenhuma linha do log separa os dois. Como eu testo, o que aprendi e a lista do que falta
tentar estão em [playbook/](playbook/README.md), em inglês.

**Próximo passo: o motor vai para o canal AMD do [larp](https://github.com/gamingwithhomie/larp)** (decidido em
2026-12-06). O larp tem as três coisas que o meu patch no ReVIctory não tem, cada uma semanas de trabalho aqui: a
memória gráfica do jogo vai pra placa sem páginas vigiadas nem comparação de cópias, ray tracing de verdade (os
interiores ficam com a luz certa) e todos os pipelines feitos no menu (sem travadas de pipeline jogando). Os fixes
menores dele, portados um a um, quase não mudaram nada neste PC. Estou levando as configurações deste PC, o launcher
e as minhas correções pro larp; a versão 0.3.0 sai com ele quando rodar aqui e passar a 0.2.0. A 0.2.0 fica
como está até lá.

Onde o larp está neste PC (2026-12-06, o mesmo ponto da cidade, parado): 19,3 quadros por segundo (51,6 a 51,9 ms),
contra 24 a 28 na 0.2.0, com os interiores iluminados certo. Medindo o trabalho da placa pelo que rodou: ela desenha
uns 20 ms por quadro e espera o resto, 10 a 17 ms pelo processador mandar o próximo trabalho e uns 7 a 11 ms por
envios da memória do jogo pelo PCIe 3.0 x8. Por isso resolução menor, texturas mais grossas e as configurações do
próprio jogo deram no máximo 1,7 ms. O trabalho agora é o lado do processador, o volume desses envios e a versão AMD
mais nova do larp (1.1.12), que devolve memória mais cedo num PC de 16 GB como este.

Os problemas conhecidos, todas as medições e o que não deu certo estão no [README em inglês](README.md).

## Como usar

1. Baixe o **port-gellhorn.exe** na [página de versões](https://github.com/luannzin/port-gellhorn/releases/latest). É um
   arquivo só, sem instalação, em português e inglês.
2. Abra. São quatro passos: ele confere o PC, pede a sua cópia do jogo (`game_scarlett_master.exe`, versão 1.0.2.1),
   baixa o motor pronto e abre o jogo.
3. A primeira vez é lenta, e isso é normal: espere no menu do jogo até ele seguir.
4. Já tem uma versão anterior? O launcher oferece a nova na página Atualizações. Aperta **Reiniciar pra atualizar**.
   Depois ele pede o motor novo, **Baixar o motor novo**. O primeiro jogo depois disso é lento de novo, como da
   primeira vez, e os seus saves do ReVIctory vêm junto como cópias.

O launcher confere a assinatura de tudo o que baixa, não envia nada, não muda nada no Windows e não carrega DLL sem
assinatura. O Windows pode avisar que não conhece o programa, porque ele não tem um certificado pago. Para conferir o
arquivo: `gh attestation verify port-gellhorn.exe -R luannzin/port-gellhorn`.

**Qualquer site, vídeo ou chat que ofereça "GTA VI para PC" com este nome é falso.** O único download oficial é o deste
repositório.

## Rodou no seu PC?

Só foi testado num PC, então o seu resultado ajuda, bom ou ruim. Conte em
[Discussions](https://github.com/luannzin/port-gellhorn/discussions), em português se quiser: placa, processador, RAM,
Windows e os frames por segundo. A página Logs do launcher faz um relatório sem nomes nem pastas.

## Licença

GPL-3.0-or-later, como o larp e o ReVIctory. Projeto de fãs, sem ligação com a Rockstar Games nem com a Take-Two.
