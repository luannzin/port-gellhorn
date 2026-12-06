# Port Gellhorn

[English](README.md) | **Português**

*A cidade esquecida de Leonida, e este port para PC: GTA VI no hardware que ninguém planejou.*

![A primeira página do launcher: um pôr do sol em pixel art sobre a água com palmeiras, "Greetings from Port Gellhorn" e o botão de começar](launcher/pictures/welcome.png)

O [ReVIctory](https://github.com/ReTerryDavis/ReVIctory) roda a versão de Xbox Series de Grand Theft Auto VI no Windows,
com a sua própria cópia. Ele pede pelo menos 32 GB de RAM e foi feito numa RX 9070 XT. Este projeto o faz rodar num PC
bem mais fraco: Radeon RX 7600 de 8 GB, um Xeon E5-2680 v4 de 2016, 16 GB de RAM e Windows 10.

> Este repositório e suas versões não têm nenhum arquivo nem código do jogo. Você precisa da sua própria cópia, com os
> arquivos legíveis no disco. Nada aqui descriptografa nada.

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
2. Abra. São seis passos: ele confere o PC, pede a sua cópia do jogo (`game_scarlett_master.exe`, versão 1.0.2.1), baixa
   o motor pronto, prepara os shaders, abre o jogo e faz o aquecimento.
3. A primeira vez é lenta, e isso é normal. Jogue de 5 a 10 minutos, feche o jogo e deixe o aquecimento terminar.
4. Já tem a 0.1.0 ou a 0.1.1? O launcher oferece a 0.2.0 na página Atualizações. Aperta **Reiniciar pra atualizar**.
   Depois ele pede o motor novo, **Baixar o motor novo**, e os shaders de novo, **Traduzir os shaders**. O primeiro
   jogo depois disso é lento de novo, como da primeira vez.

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

GPL-3.0-or-later, como o ReVIctory. Projeto de fãs, sem ligação com a Rockstar Games nem com a Take-Two.
