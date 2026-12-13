# Port Gellhorn

[English](README.md) | **Português**

## [⬇ Baixar port-gellhorn.exe](https://github.com/luannzin/port-gellhorn/releases/latest/download/port-gellhorn.exe)

Um arquivo só, sem instalação. Abra: ele confere o PC, pede a sua cópia do jogo, baixa o motor sozinho e abre o jogo.

*A cidade esquecida de Leonida, e este port para PC: GTA VI no hardware que ninguém planejou.*

![A primeira página do launcher: um pôr do sol em pixel art sobre a água com palmeiras, "Greetings from Port Gellhorn" e o botão de começar](launcher/pictures/welcome.png)

O [ReVIctory](https://github.com/ReTerryDavis/ReVIctory) roda a versão de Xbox Series de Grand Theft Auto VI no Windows,
com a sua própria cópia. Ele pede pelo menos 32 GB de RAM e foi feito numa RX 9070 XT. Este projeto o faz rodar num PC
bem mais fraco: Radeon RX 7600 de 8 GB, um Xeon E5-2680 v4 de 2016, 16 GB de RAM e Windows 10. A versão 0.3.0 troca o
motor pelo [larp](https://github.com/gamingwithhomie/larp), e a 0.5.0 desenha **uns 25 quadros por segundo** no mesmo ponto da cidade,
parado, e uns 26 dentro de uma casa. Desde então a camada própria de PC (`crates/gellhorn-pc`) levou o perfil da RX 7600 a
**36,0 quadros por segundo** na cidade (0.11.0; 32,3 na 0.10.2), 33,6 numa casa e 33 a 38 na cela conforme a cena (com teto 60: a meta é 60 no
High, e todo quadro acima de 30 aparece; a 0.8.6 ligou o Anti-Lag 2 e tirou a espera de 20 ms por quadro que o Anti-Lag
do próprio driver da AMD fazia), e o detalhe de mundo próprio do jogo a 28,1. A 0.9.0 também devolve 832 MB de memória,
e o launcher traz saves de outros ports com um clique. A 0.10.0 trouxe o visual do Port Gellhorn pra dentro do jogo ([configurações no F10, painel de desempenho no F9 e um aviso enquanto os shaders carregam](#no-jogo)), mas o F10 ainda abria o painel do larp até a 0.10.1, que também deixa os dois legíveis sobre a cidade clara; a geração de quadros mostra cada quadro feito na sua vez (58 a 61 por segundo, antes 22 a 43). A 0.11.0 faz a placa rodar a conta em float de 16 bits do console como conta de 16 bits de verdade, não como conta de 32 bits arredondada na mão ([4,5 ms a menos por quadro na cidade](RESEARCH.md#packed-half-floats-run-as-single-floats-a-measure-first)). A 0.12.0 mostra **2560x1440** num monitor desse tamanho: 36,2 quadros por segundo na cidade com o perfil da RX 7600 contra 37,6 em 1920x1080, e com geração de quadros 60 na tela a partir de 30 travados por dez minutos ali ([os testes](RESEARCH.md#the-players-picture-at-2560x1440-prediction)). Os interiores são iluminados por ray tracing de verdade, e nenhum pipeline é montado
durante o jogo. Em placas AMD ele segura os primeiros quadros com ray tracing pra placa não cair quando o mundo
aparece, e desde a 0.6.1 o launcher resolve sozinho se ela cair mesmo assim. O F11 liga e desliga a geração de quadros
dentro do jogo, e o launcher escolhe um perfil de qualidade pro PC, até placas de 4 GB e 8 GB de memória. O jogador
não precisa escrever nada.

> Este repositório e suas versões não têm nenhum arquivo nem código do jogo. Você precisa da sua própria cópia, com os
> arquivos legíveis no disco. Nada aqui descriptografa nada.

## O que é e como roda

A partir da versão 0.3.0 o motor é o [larp](https://github.com/gamingwithhomie/larp), do canal dele para placas AMD:
a versão 1.2.3-amd.2 dele, commit `dfb8574` (desde a versão 0.4.0; a 0.3.x era a 1.1.12-amd, `ce34809`), GPL-3.0-or-later. Até a versão 0.2.0 era o ReVIctory com o meu patch, e todos os
números de [O que funciona](#o-que-funciona) pra baixo são daquele motor. O larp é outro fork do VIctory. Como o
ReVIctory, ele carrega o próprio código da versão de Xbox Series e responde o que o jogo pede ao console. Diferente do
meu patch no ReVIctory, ele leva a memória gráfica do jogo pra placa sem páginas vigiadas nem comparação de cópias, faz
ray tracing de verdade e monta todos os pipelines no menu do jogo.

Como um jogo começa aqui:

1. O `setup.ps1`, ou o Compilar do launcher, clona o larp nesse commit e aplica o `patches\larp-rx7600.patch`: as
   minhas correções e as mudanças de outros forks do larp que eu portei, cada uma desligada no larp a não ser que o
   preset abaixo ligue. Ele compila o `larp.exe` e põe do lado o D3D12 Agility SDK 1.621.0 da
   Microsoft em `D3D12\` e os arquivos do FSR 2.4.0 da AMD em `fsr\`. Cada um desses arquivos precisa ter o seu
   SHA-256 e a assinatura de quem o fez. A compilação também compila os shaders de troca do larp, com o dxc do Windows
   SDK. O launcher pode, em vez disso, baixar o mesmo motor pronto do release dele (`engine-v<versão>`), assinado por mim. Nenhum
   arquivo da NVIDIA é baixado nem empacotado.
2. O launcher abre `larp.exe run game_scarlett_master.exe --execute --console series-s` com os valores do
   `presets\larp-rx7600.txt`: FSR 3.1 desenhando na metade do tamanho e mostrando 1920x1080 (2560x1440 num monitor desse tamanho, do perfil da RX 7600 pra cima, desde a 0.12.0), geração de frames
   desligada, limite de 30 frames por segundo, sem mods, o detalhe do mundo do jogo pela metade e mantido assim, e as
   chaves do patch, cada linha com o seu motivo. Os quatro que o menu no jogo (F10) também muda ficam no `settings.ini` do larp, os outros vão como
   variáveis de ambiente. Numa RX 7600 ele soma `--stream-budget 2500`, 2.500 MB pra texturas e geometria carregadas
   aos poucos, que é o conselho do próprio larp pra placas de 8 GB. Desde a 0.13.1 o motor limita isso a um terço do
   orçamento que o Windows dá à placa, em placas com menos de 10 GB: 2.455 MB no Windows 10 deste PC, 2.152 MB no
   Windows 11 de um jogador que deu 6.456 MB à placa e passou disso com 2.500 (issue #4).
3. A primeira vez que abre é lenta: o larp monta os pipelines da placa no menu do jogo e guarda no cache dele. Não tem
   passo de shaders nem aquecimento antes, como tinha com o ReVIctory.
4. O larp guarda caches, saves e configurações em `%LOCALAPPDATA%\larp`. No primeiro jogo o launcher copia os saves do
   ReVIctory pra lá. Nada do ReVIctory é movido nem apagado.
5. O cache de shaders, uns 2,5 GB depois da primeira vez, pode ficar em outra pasta. A seção "Cache de shaders" do
   launcher, no passo 1ª vez e em Atualizações, move ele pra lá, ou começa vazio lá, ou aponta pra um cache que
   outra instalação já fez, o que poupa a longa primeira vez. Só as pastas de cache do próprio larp se movem, e um
   cache numa pasta que você escolheu é copiado, não movido, porque outra instalação pode usar ele. Nós passamos a
   pasta pro larp como `LARP_CACHE_DIR`. O `%LOCALAPPDATA%\AMD\DxcCache` da própria AMD fica onde está.

Neste PC, com o larp:

| | |
|---|---|
| Primeira vez, até o menu do jogo com os pipelines prontos | Uns 23 minutos na versão 0.4.0, medidos em duas partes (15 minutos como lançada, depois os últimos 17.470 pipelines em 7,6 minutos com 8 compilações do driver ao mesmo tempo em vez de 4); 11 minutos quando o cache do driver da AMD já tem o código da placa. 34 a 35 minutos até a 0.3.3 |
| Das outras vezes, até o menu do jogo | 34 a 46 segundos; os pipelines em si carregam em 10 a 16 segundos |
| A cidade, parado (o ponto de todo teste City1) | 25,5 quadros por segundo desenhados (39,2 ms no meio) no motor da versão 0.5.0 em 3 minutos, 1 quadro acima de 100 ms. 25,5 (39,2 ms) na versão 0.4.0, 1 quadro acima de 100 ms em 15 minutos. 25,1 (39,9 ms) na versão 0.3.3, 1 quadro acima de 100 ms em 3 minutos. 25,3 (39,5 ms) na versão 0.3.2, 1 quadro acima de 100 ms em 15 minutos. 23,9 (41,9 ms) na versão 0.3.1. 21,1 (47,3 ms) na versão 0.3.0, com os dados de dispositivo removido ligados |
| O mesmo, larp puro com FSR no Qualidade | 18,5 quadros por segundo |
| O mesmo, antes dos cortes de CPU portados, do envio só das páginas mudadas e do detalhe do mundo mantido | 19,5 quadros por segundo (51,3 ms), 54 quadros acima de 100 ms |
| O interior de uma casa, com a luz certa | 26,0 a 26,7 quadros por segundo (37,4 a 38,5 ms no meio) na versão 0.5.0, que entrou nela em 8 de 8 boots. Até a versão 0.3.2 a placa caiu ao entrar nela em 3 de 3 boots; a 0.3.3 entrou em 6 de 6 e a 0.4.0 em 1 de 1, mas testadas de novo em 2026-12-07 e 08, a 0.3.3 caiu em 1 de 3 boots e o motor da própria 0.4.0 em 1 de 1. 22,3 quadros por segundo (44,9 ms) na 0.3.x com os dados de dispositivo removido ligados |
| Primeira sala jogável | ainda não medida no larp |

## O que funciona

Medido nesse único PC, perfil do Series S, na versão 0.6.2 com o larp, até 2026-12-08. As linhas ainda não medidas
no larp dão o motor da versão 0.2.0 (ReVIctory 0.5.0) e dizem isso:

| Parte | Como está |
|---|---|
| Menus, com o teclado | Funciona |
| A cidade, parado | Funciona: 25,5 quadros por segundo desenhados (39,2 ms no meio) nas versões 0.4.0 e 0.5.0, 1 quadro acima de 100 ms em 15 minutos na 0.4.0 |
| Entrar no mundo com placa AMD | Corrigido na 0.5.0: um save dentro de uma casa passou em 8 de 8 boots com os primeiros quadros de ray tracing segurados. Até a 0.3.2 a placa caía (0x887A0006) em uns 3 de 4; da 0.3.3 à 0.4.1 ainda caía de vez em quando. Desde a 0.6.1, se a placa cair ali mesmo assim, o launcher segura o ray tracing por mais tempo no início seguinte, e depois desliga |
| Luz indireta | Funciona: o larp faz ray tracing de verdade, os interiores ficam com a luz certa. O interior de uma casa a uns 26 quadros por segundo |
| Geração de frames FSR | Funciona, no ritmo certo (0.10.0): cerca do dobro na tela, sem o HUD nos quadros feitos. O F11 liga e desliga no jogo (0.6.0). Desde a 0.10.0 cada quadro feito chega na tela na sua vez, por uma fila própria do Port Gellhorn: 58 a 61 mostrados por segundo, contra 22 a 43 de 54 antes, sem DLL de fora. Desde a 0.12.1 o FSR faz seus quadros numa fila de compute própria, ao lado do próximo quadro do jogo: em 2560x1440 dentro de uma casa 0,8 ms a menos por quadro e 58,7 na tela por segundo contra 57,2; na cela do prólogo 29,3 quadros por segundo contra 28,8 com teto 30 |
| A imagem em 2560x1440 | Funciona (0.12.0): no Series S o launcher mostra 2560x1440 sozinho num monitor desse tamanho, do perfil da RX 7600 pra cima; a linha Tamanho da imagem da página Vídeo escolhe 1920x1080 ou 2560x1440. Na cidade com o perfil da RX 7600: 36,2 quadros por segundo contra 37,6 em 1920x1080 (1280x720 desenhados contra 960x544). Com geração de quadros e teto 30: 30 travados e 60 na tela por dez minutos na cidade; uma casa e a cela do prólogo ficam 1 a 2 quadros abaixo. Desde a 0.12.2 o filme da televisão dentro de uma casa sobe pela fila de cópia da placa em vez da fila principal: lá em 2560x1440 com geração de quadros 29,1 quadros por segundo em média contra 28,0, a fila principal da placa 1,4 ms a menos por quadro |
| Ray tracing desligado | Luz errada: o desligar do próprio larp libera uns 450 MB da placa, mas os ambientes ficam estourados e rosados e o céu da cidade roxo escuro. Todo perfil deixa ligado; o launcher só desliga pra uma placa AMD que caiu duas vezes quando o mundo aparece |
| Perfis para placas de 4 e 6 GB e 8 GB de memória | Não testados: o Mínimo e o Baixo baixam o detalhe das texturas; ninguém rodou num PC assim ainda |
| Pipelines | Funciona: todos montados no menu do jogo; a primeira vez leva uns 23 minutos na 0.4.0, e o cache da 0.4.x serve à 0.5.0 também (34 a 35 até a 0.3.3), depois 34 a 46 segundos. Os shaders da 0.11.0 são novos pro driver da placa, então a primeira vez dela leva uns 25 minutos, uma vez só. A pasta do cache pode ser escolhida no launcher. Desde a 0.11.1 o launcher apaga antes de abrir o jogo o que o motor nunca mais lê: as traduções de um tradutor anterior (cada versão assim deixava de 1 a 2,5 GB pra trás) e os pipelines de um driver anterior. Baixar o motor pronto pede 3 GB livres, não 10 |
| 60 quadros por segundo no High | A meta (40 primeiro): a 0.9.0 sobe o teto pra 60; a 0.11.0 roda 36,0 a 37,5 quadros por segundo na cidade com o perfil da RX 7600 (32,1 na 0.10.3), com a conta em float de 16 bits do console feita em 16 bits de verdade na placa: até três quartos dos shaders mais pesados eram o arredondamento na mão de resultados de 32 bits |
| Memória da placa numa placa de 8 GB | 290 a 580 MB de volta na 0.10.3: o driver da AMD dá a cada buffer pelo menos 256 KiB, então as cópias pequenas do jogo ocupavam quatro vezes o tamanho; a 0.10.3 junta quatro por heap (correção do próprio larp) e mantém os alvos de render do jogo residentes primeiro. No detalhe de mundo do próprio jogo na cidade, 6.383 MB em uso contra 6.785, e 18 quadros acima de 50 ms em cinco minutos contra 168; a cela do prólogo 37,3 quadros por segundo contra 35,1 |
| Memória | 832 MB de volta na 0.9.0: o larp segura 15,3 GB de memória privada na carga da cidade e 17,0 GB no máximo, sem vazamento. Disso, o código dos shaders traduzidos era 0,84 GB, só usado pra montar pipelines: a 0.9.0 relê do cache de shaders no disco (heap do processo 2.488 MB contra 3.320). Os pipelines do próprio driver da AMD seguram mais 0,95 GB |
| O visual do Port Gellhorn no jogo | Funciona (0.10.1): as configurações (F10), o painel de desempenho (F9) e um aviso enquanto os shaders carregam, no visual e na língua do launcher, conferidos na tela do jogo; a janela tem o ícone do Port Gellhorn. Na 0.10.0 o F10 ainda abria o painel do larp. Trocar o upscaler no F10 vale no próximo início: trocado jogando, o jogo guardava a memória da placa da imagem anterior e caía pra 9 quadros por segundo |
| Quedas aleatórias num notebook com RX 7600S | Respondido pelo launcher (0.10.0): depois de uma queda jogando, ele liga sozinho as configurações que o Sherlock achou, e placas de notebook não recebem mais as da RX 7600 de mesa. A causa ainda não foi achada |
| Cena do prólogo | Funciona, devagar: 8 a 16 frames por segundo (motor da 0.2.0) |
| Primeira sala jogável | Funciona: cerca de 27 frames por segundo (motor da 0.2.0); ainda não medida no larp |
| Som e saves | Funcionam. Desde a 0.9.0 a página Saves acha os saves de outros ports neste PC e traz com um botão, depois de um backup |
| Desenhado em 1440p, mostrado em 4K (Series X) | Funciona, devagar: 10 a 11 frames por segundo na primeira sala (motor da 0.2.0) |
| "Gone Fishing", o crash da [issue #3](https://github.com/luannzin/port-gellhorn/issues/3) | Passa: joguei até o fim no motor 0.5.0, a ilha inclusive; ainda não no larp |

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

**Versão 0.3.0: o motor é o canal AMD do [larp](https://github.com/gamingwithhomie/larp)** (decidido em
2026-12-06). O larp tem as três coisas que o meu patch no ReVIctory não tem, cada uma semanas de trabalho aqui: a
memória gráfica do jogo vai pra placa sem páginas vigiadas nem comparação de cópias, ray tracing de verdade (os
interiores ficam com a luz certa) e todos os pipelines feitos no menu (sem travadas de pipeline jogando). Por cima
dele vão as configurações deste PC, o launcher, as minhas correções (o alocador de faixas, a contagem de travadas,
os perfis de save, três pra este Xeon) e mudanças de outros forks do larp: os cortes de CPU do pull request #424 do
larp, feitos pelo kirksw, o detalhe do mundo do jogo mantido pela metade e a memória do jogo enviada à placa só nas
páginas de 4 KiB que mudaram.

Onde está neste PC (2026-12-06, o mesmo ponto da cidade, parado): 21,1 a 22,9 quadros por segundo (47,3 e 43,7 ms), contra 19,5
antes dessas últimas mudanças, 18,5 do larp puro e 24 a 28 do motor da versão 0.2.0. Então, parado na cidade, ainda
é um pouco mais lento que a 0.2.0, com os interiores iluminados certo e 10 quadros acima de 100 ms em 3 minutos,
contra 54 antes dessas mudanças. O que segura o quadro é a thread principal do próprio jogo neste Xeon de núcleo
lento (74 a 92 % de um núcleo); a placa faz uns 20 ms de trabalho por quadro e espera por ela. Um save dentro de
uma casa derrubava a placa ao entrar no mundo em 3 de 3 boots, o tipo de remoção de dispositivo AMD da issue #430 do
larp. Com os dados de dispositivo removido do D3D12 forçados, passou em 2 de 2, então o preset da 0.3.0 ligava isso
(`LARP_D3D12_DRED=1`), a uns 3,6 ms por quadro. Depois o meu próprio save derrubou a placa com ele ligado, então
não é cura.

**Versão 0.3.1**: os dados de dispositivo removido voltam a ficar desligados, e entra uma correção minha pra este
Xeon, `LARP_CLZERO_PATCH`. O jogo zera memória com a instrução `clzero` da AMD, que processadores Intel não têm, então
cada um desses laços passava pelo tratador de exceções do larp, umas 30.000 vezes por segundo na cidade. Agora cada
laço é trocado uma vez por x86-64 comum e nunca mais cai na exceção. Parado na cidade: 23,9 quadros por segundo
(41,9 ms), contra 22,9 na mesma noite sem ela. Os saves que derrubavam a placa quando o mundo aparecia (o jogo
fechava com 0x887A0006) foram corrigidos em parte na versão 0.3.3 e de vez na 0.5.0, abaixo.

**Versão 0.3.2**: uma segunda correção minha pra processadores Intel, `LARP_MWAITX_PATCH`: as esperas do jogo usam
`monitorx` e `mwaitx` da AMD, umas 24.000 exceções por segundo na cidade, agora trocadas uma vez no lugar. Também o
detalhe do mundo em 0,35 e a espera curta do pull request #1629 do larp (50 µs, do vanya890). Parado na cidade: 25,3
quadros por segundo (39,5 ms) em 15 minutos.

**Versão 0.3.3** corrige a queda da placa ao entrar no mundo (o jogo fechava com 0x887A0006,
`DXGI_ERROR_DEVICE_HUNG`), vista em placas AMD no Windows 10 desde a 0.3.0, mais com um save dentro de uma casa. O
larp guarda parte dos buffers em memória reservada, ligada à placa pedaço por pedaço. Deixando cada tipo inteiro, um
de cada vez, com esse save: com a memória das estruturas de ray tracing inteira passou em 6 de 6 boots, contra uns um
em quatro antes; posições ou geometria inteiras não ajudaram, e nenhum pedaço tinha sido desligado antes da queda.
Então, em placas AMD, o larp agora deixa essa memória inteira (`LARP_WHOLE`, meu), sem custo na cidade: 40,1 ms
contra 39,9, e 6,9 GB na placa contra 7,0. Os dados de dispositivo removido continuam desligados. A versão também traz
cinco mudanças de outros forks do larp pra um PC como este: as threads do DirectStorage limitadas pela RAM (4 com
16 GB, não 28) e com prioridade menor (pull request #1549, do Zeref), uma variante de pipeline que nunca segura o
quadro do jogo enquanto é montada (#1277 e #1640, do Bud-Open e do hederbrian) e três cortes nas threads do próprio
larp (#1576 e parte do #1587, do eyyun, e #1447, do ExzoTikStyle). Parado na cidade: 25,1 quadros por segundo
(39,9 ms) com tudo isso, 1 quadro acima de 100 ms em 3 minutos.

**Versão 0.4.0** passa o motor para a versão 1.2.3-amd.2 do larp para AMD (`dfb8574`), com o patch refeito em cima
dela, e corta a primeira vez de 34 a 35 minutos para uns 23. Entra a aceleração do tradutor de shaders do larp (pull
request #2233), e enquanto o jogo espera no menu os pipelines são montados em 12 threads com 16 GB (16 até 64 GB, 24
acima) em vez de 4, mas só tantos quanto antes chegam ao driver da AMD ao mesmo tempo, então o pico de memória fica
abaixo de 10 GB. No launcher, o cache de shaders pode ficar numa pasta que você escolhe: mover pra outro disco, ou
apontar pra um cache que outra instalação já fez. Os shaders do motor novo são diferentes dos da 0.3.x, então a
primeira vez acontece de novo. Parado na cidade: 25,5 quadros por segundo (39,2 ms), 1 quadro acima de 100 ms em 15
minutos.

**Versão 0.5.0** corrige de vez a queda da placa ao entrar no mundo em placas AMD, até onde 8 de 8 boots dentro de
uma casa mostram. Ela voltava de vez em quando desde a 0.3.3: testadas de novo, a 0.3.3 caiu em 1 de 3 boots e a
0.4.0 em 1 de 1. Uma série de testes com esse save achou a causa no tempo, não no conteúdo: seja o que for que os
primeiros quadros com ray tracing tenham, mesmo uma cena vazia, a placa trava uns dois terços de segundo depois
enquanto o mundo ainda carrega, e sem ray tracing nesses quadros ela nunca trava. Então, em placas AMD, o larp agora
segura os primeiros 60 quadros com ray tracing (uns dois segundos), e de novo depois de 30 quadros sem nenhum
(`LARP_RT_HOLD_FRAMES`, meu). Nesses dois segundos a luz fica errada, como com o ray tracing desligado; depois a imagem é a mesma.
`LARP_RAY_TRACING=off` desliga o ray tracing de vez, como numa placa sem ele. A versão também traz dez mudanças
feitas para o larp por outras pessoas: desligar memória reservada só depois das cópias (#2378), escopos de barreira
(#2389), corridas nas leituras de volta (#1774), a contagem de uma realocação (#2537), o vigia do título parado
antes de descarregar (#2248), leituras de mip descartadas avisadas (#2231), o heap de shaders da NVIDIA no
`play.log` (#2988), prioridades de residência pra placa manter o que o quadro precisa (#1450), cópias pequenas em
heaps compartilhados (#1717) e o piso de RAM do host pela RAM do PC (2 GB com 16 GB; vanya890). Uma leitura do
DirectStorage cujos bytes não descomprimem, como a RX 6600 XT de um jogador viu, agora é lida mais uma vez, e o log
diz o arquivo. Nada disso mexe no tradutor de shaders, então **o cache de shaders da 0.4.x continua valendo**: sem
primeira vez de novo. Dentro da casa: 26,0 a 26,7 quadros por segundo (37,4 a 38,5 ms).

**Versão 0.6.0** é sobre configurações. No jogo, o **F11** liga e desliga a geração de quadros, com uma linha no topo
da imagem dizendo o que fez. A página Vídeo do launcher tem um **perfil** pra cada tipo de PC, escolhido pela memória
da placa e do PC: Mínimo para placas de 4 GB ou 8 GB de memória, Baixo para placas de 6 GB, a RX 7600 como medida
aqui, Padrão para placas de 8 GB e Alto para 12 GB ou mais. O perfil define o tamanho da imagem e o detalhe das
texturas, que o F10 muda durante o jogo; as linhas do preset medidas só na RX 7600 vêm só com o perfil dela. Uma caixa
**À mão** recebe as variáveis do próprio larp, que valem por cima do preset: as variáveis do Windows nunca chegavam ao
jogo, porque o launcher passa ao larp só o básico do Windows, então a dica das notas da 0.5.0 de criar uma não fazia
nada. E uma chave de **Ray tracing**, que não é uma configuração mais leve: o desligar do próprio larp deixa sem
escrever a luz que o jogo traça, então os ambientes ficam estourados e rosados e o céu da cidade roxo escuro, mas a
placa fica com uns 450 MB a mais livres; uma cena vazia pra traçar derrubou a placa ao entrar no mundo, e as
configurações de ray tracing do próprio jogo já estão no mínimo no Series S. Por isso todo perfil deixa o ray tracing
ligado, e a chave existe pra uma placa que cai quando o mundo aparece ou fica sem memória. O Mínimo e o Baixo não foram
testados num PC assim. O tradutor de shaders é o mesmo, então **o cache de shaders da 0.4.x e da 0.5.0 continua
valendo**.

**Versão 0.6.1** não deixa nada pro jogador escrever nem mexer. Quando uma placa AMD cai na hora em que o mundo
aparece (uma das duas últimas contagens de desenhos do larp antes do fim é de um menu ou de uma tela de carregamento),
o launcher responde sozinho no início seguinte: primeiro segura os quadros com ray tracing por dez segundos ali em vez
de dois (`LARP_RT_HOLD_FRAMES=300`), e se a placa cair ali de novo, desliga o ray tracing. A página Jogar diz o que
ele mudou, e a página Vídeo liga o ray tracing de novo. Uma queda depois de um tempo no mundo não muda nada, nem uma
em placa de outra marca. Só o launcher mudou: o motor é o mesmo, e **o cache de shaders da 0.4.x até a 0.6.0
continua valendo**.

**Versão 0.6.2** corrige a página Vídeo do launcher. As seis escolhas de perfil ficavam numa linha larga demais pra
janela, o que empurrava a seção Qualidade inteira pra esquerda e cortava as palavras. Agora elas ficam uma embaixo da
outra quando não cabem numa linha, nas duas línguas e na menor janela. A página Controles fala do F11 também. De novo
só o launcher: o mesmo motor e o mesmo cache de shaders.

Se a placa ainda cair ao entrar no mundo, é só jogar de novo: o launcher cuida disso. Se chegar a desligar o ray
tracing, me conte numa issue.

Os problemas conhecidos, todas as medições e o que não deu certo estão no [README em inglês](README.md).

## Como usar

1. Baixe o **[port-gellhorn.exe](https://github.com/luannzin/port-gellhorn/releases/latest/download/port-gellhorn.exe)** (clique e ele baixa). É um
   arquivo só, sem instalação, em português e inglês.
2. Abra. São quatro passos: ele confere o PC, pede a sua cópia do jogo (`game_scarlett_master.exe`, versão 1.0.2.1),
   baixa o motor pronto e abre o jogo.
3. A primeira vez é lenta, e isso é normal: espere no menu do jogo até ele seguir (uns 23 minutos neste PC). Quer o
   cache de shaders em outro disco, ou já tem um feito por outra instalação? Escolha a pasta em "Cache de shaders",
   no passo 1ª vez ou em Atualizações.
4. Já tem uma versão anterior? O launcher oferece a nova na página Atualizações. Aperta **Reiniciar pra atualizar**.
   Se a versão trouxer um motor novo, ele pede, **Baixar o motor novo**. Da 0.4.0 em diante o cache de shaders continua
   valendo, então o primeiro jogo depois disso não é lento de novo. Os seus saves do ReVIctory vêm junto como cópias. Jogou em
   outro port? Na página Saves, "De outro port" acha os saves dele e traz com um botão.
5. Se o jogo fechar com erro, não precisa mexer em nada: a página Jogar diz o que aconteceu e o que o launcher mudou
   sozinho pro próximo início.

O launcher confere a assinatura de tudo o que baixa, não envia nada, não muda nada no Windows e não carrega DLL sem
assinatura. O Windows pode avisar que não conhece o programa, porque ele não tem um certificado pago. Para conferir o
arquivo: `gh attestation verify port-gellhorn.exe -R luannzin/port-gellhorn`.

**Qualquer site, vídeo ou chat que ofereça "GTA VI para PC" com este nome é falso.** O único download oficial é o deste
repositório.

## No jogo

Desde a 0.10.1 o motor fala o visual do launcher também (a 0.10.0 desenhava, mas o F10 ainda abria o painel do larp). O **F10** abre as configurações: o que cada uma faz, e se vale
na hora ou no próximo início. O **F9** passa pelos tamanhos do painel de desempenho: quadros por segundo, o tempo dos
últimos quadros, o 1% e o 0,1% low, o processador, a placa, a memória do PC e a da placa pelo que a ocupa. Enquanto os
shaders carregam ou são montados, um aviso no alto mostra quanto falta.
Desde a 0.13.0 o aviso também diz quando uma conquista é desbloqueada, pelo número dela (o jogo não manda nomes). O
progresso fica no PC, em `achievements.txt` ao lado do `settings.ini`. Ainda não foi visto numa partida.

| | |
|---|---|
| ![O menu F10: "Configurações" em letras serifadas grandes, abas gráficos, HUD e estatísticas, tela, controles e avançado, depois qualidade, sombras, texturas, água e volumétricos do próprio jogo; o upscaler AMD FSR e o modo desempenho em 960 x 544, cada um marcado pro próximo início, e geração de quadros 2x](pictures/f10.png) | ![O painel F9 na cidade: 30 quadros por segundo, 33,3 ms, 60 na tela com a geração de quadros do FSR, um gráfico dos últimos quadros, 1% low 18, processador 36%, placa 96%, memória 13,4 de 15,8 GB e a da placa 6,6 de 7,0 GB pelo que a ocupa](pictures/f9.png) |
| **F10** no jogo neste PC (os botões no pé são de controle porque o teste iniciou o jogo com um; no teclado aparecem teclas). | **F9**, o mesmo jogo uns segundos depois. |

![O aviso no alto: o pôr do sol do Port Gellhorn, "Carregando shaders salvos", 84200 de 84200 e a barra cheia](pictures/toast.png)

## Rodou no seu PC?

Só foi testado num PC, então o seu resultado ajuda, bom ou ruim. Conte em
[Discussions](https://github.com/luannzin/port-gellhorn/discussions), em português se quiser: placa, processador, RAM,
Windows e os frames por segundo. A página Logs do launcher faz um relatório sem nomes nem pastas.

Valeu, [Sherlock](https://discord.com/users/605865353494659108): relatou as quedas aleatórias num notebook com RX 7600S
e achou as configurações que seguraram o jogo lá. Desde a 0.10.0 o launcher liga essas configurações sozinho depois de
uma queda, e placas de notebook não recebem mais as configurações próprias da RX 7600 de mesa.

## Licença

GPL-3.0-or-later, como o larp e o ReVIctory. Projeto de fãs, sem ligação com a Rockstar Games nem com a Take-Two.
