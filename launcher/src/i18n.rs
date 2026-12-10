//! English and Brazilian Portuguese. English is the source: `t("Play")` is the Portuguese line when that language is
//! on. The way of Deskline's i18n.rs. A test holds that every line has its Portuguese one.

use std::sync::atomic::{AtomicBool, Ordering};

static PORTUGUESE: AtomicBool = AtomicBool::new(false);

/// The chosen language, or Windows' own when none was chosen.
pub fn set(chosen: Option<&str>) {
    let lang = chosen.map_or_else(crate::win::locale, str::to_owned);
    PORTUGUESE.store(lang.to_lowercase().starts_with("pt"), Ordering::Relaxed);
}

pub fn portuguese() -> bool {
    PORTUGUESE.load(Ordering::Relaxed)
}

/// The line in the language that is on.
pub fn t(en: &str) -> String {
    let line = if portuguese() { LINES.iter().find(|(e, _)| *e == en).map(|(_, pt)| *pt) } else { None };
    line.unwrap_or(en).to_owned()
}

/// `t` with each `{}` filled in order.
pub fn tf(en: &str, args: &[&str]) -> String {
    let line = t(en);
    let mut parts = line.split("{}");
    let mut out = parts.next().unwrap_or_default().to_owned();
    for (i, part) in parts.enumerate() {
        out.push_str(args.get(i).unwrap_or(&""));
        out.push_str(part);
    }
    out
}

/// Marks a line that `t` gets later, for the test below.
pub const fn l(en: &'static str) -> &'static str {
    en
}

/// 25985 as 25,985 or 25.985.
pub fn num(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(if portuguese() { '.' } else { ',' });
        }
        out.push(c);
    }
    out
}

/// 15.84 as 15.8 or 15,8.
pub fn tenth(n: f64) -> String {
    let out = format!("{n:.1}");
    if portuguese() { out.replace('.', ",") } else { out }
}

/// A time in words: 2 min 36 s.
pub fn span(seconds: u64) -> String {
    match seconds {
        0..60 => format!("{seconds} s"),
        60..600 if !seconds.is_multiple_of(60) => format!("{} min {} s", seconds / 60, seconds % 60),
        60..3600 => format!("{} min", seconds / 60),
        3600..86400 => format!("{} h {} min", seconds / 3600, seconds % 3600 / 60),
        86400..172_800 => t("1 day"),
        _ => tf("{} days", &[&(seconds / 86400).to_string()]),
    }
}

/// `20261202-140300` as a date and a time of day.
pub fn date(stamp: &str) -> String {
    let part = |from, to| stamp.get(from..to).unwrap_or("?");
    let (y, m, d, h, min) = (part(0, 4), part(4, 6), part(6, 8), part(9, 11), part(11, 13));
    if portuguese() { format!("{d}/{m}/{y} {h}:{min}") } else { format!("{y}-{m}-{d} {h}:{min}") }
}

const LINES: &[(&str, &str)] = &[
    // pages and steps
    ("Play", "Jogar"),
    ("Video", "Vídeo"),
    ("Controls", "Controles"),
    ("Saves", "Saves"),
    ("Logs", "Registros"),
    ("Updates", "Atualizações"),
    ("something new", "tem novidade"),
    ("Your PC", "Seu PC"),
    ("Game", "Jogo"),
    ("Build", "Compilar"),
    ("First play", "1ª vez"),
    ("done", "feito"),
    ("now", "agora"),
    ("later", "depois"),
    (
        "An unofficial project by fans. Rockstar Games and Take-Two have nothing to do with it.",
        "Um projeto não oficial, feito por fãs. A Rockstar Games e a Take-Two não têm nada a ver com ele.",
    ),
    // welcome
    ("Greetings from Port Gellhorn", "Lembranças de Port Gellhorn"),
    ("Before you start", "Antes de começar"),
    ("What it keeps", "O que ele guarda"),
    (
        "This gets your PC ready to run your own copy of the game, then starts it. The first time takes a while, most of it waiting.",
        "Isto prepara seu PC pra rodar a sua própria cópia do jogo e depois abre o jogo. A primeira vez leva um tempo, quase todo de espera.",
    ),
    (
        "There are no game files here, and nothing here gets them for you. You show it the folder you have. It only reads that folder.",
        "Não tem nenhum arquivo do jogo aqui, e nada aqui busca esses arquivos pra você. Você mostra a pasta que já tem. Ela só é lida.",
    ),
    (
        "The engine, the program that runs the game, is free software with public source code. Every download is checked before it is used.",
        "O motor, o programa que roda o jogo, é software livre com código-fonte público. Tudo que é baixado é conferido antes de ser usado.",
    ),
    (
        "Nothing is sent anywhere. There is no account and nobody counts anything.",
        "Nada é enviado pra lugar nenhum. Não tem conta e ninguém conta nada.",
    ),
    (
        "You can close this at any time. It goes on where it stopped.",
        "Você pode fechar a qualquer momento. Continua de onde parou.",
    ),
    ("Saves and the game's settings", "Saves e configurações do jogo"),
    ("Shader cache", "Cache de shaders"),
    ("Logs and the launcher's settings", "Registros e configurações do launcher"),
    ("The engine and backups", "O motor e os backups"),
    ("Start", "Começar"),
    // your PC
    (
        "What the game needs, and what is here. This changes nothing.",
        "O que o jogo precisa e o que tem aqui. Isto não muda nada.",
    ),
    ("good", "bom"),
    ("may not be enough", "talvez não baste"),
    ("stops the game", "impede o jogo"),
    ("Continue", "Continuar"),
    ("Check again", "Conferir de novo"),
    ("Open Windows' settings", "Abrir as configurações do Windows"),
    ("Windows", "Windows"),
    ("Needs Windows 10 22H2 or newer.", "Precisa do Windows 10 22H2 ou mais novo."),
    ("Started", "Aberto"),
    ("as administrator", "como administrador"),
    ("normally", "normalmente"),
    (
        "Close it and start it normally. As administrator, the card's driver would not find what it prepared before.",
        "Feche e abra normalmente. Como administrador, o driver da placa não acharia o que já preparou.",
    ),
    ("Card", "Placa de vídeo"),
    (
        "8 GB or more is what it was made for. With less, it starts with the Minimum or Low profile, which nobody has tested yet.",
        "Foi feito pra 8 GB ou mais. Com menos, começa com o perfil Mínimo ou Baixo, que ninguém testou ainda.",
    ),
    (
        "This is the card it was tested on. Every number here comes from it.",
        "Esta é a placa em que foi testado. Todos os números daqui vêm dela.",
    ),
    (
        "Nobody tested this card yet. It starts with the safe settings.",
        "Ninguém testou esta placa ainda. Começa com as configurações seguras.",
    ),
    ("Driver", "Driver"),
    ("Processor", "Processador"),
    ("{} threads", "{} threads"),
    ("It lacks AVX2, instructions that the game uses.", "Ele não tem AVX2, instruções que o jogo usa."),
    ("Memory", "Memória"),
    (
        "16 GB is the least it was tested with. With 8 GB it starts with the Minimum profile, and the page file must hold 32 GB or more.",
        "16 GB é o mínimo com que foi testado. Com 8 GB começa com o perfil Mínimo, e o arquivo de paginação precisa ter 32 GB ou mais.",
    ),
    ("Page file", "Arquivo de paginação"),
    (
        "It was tested with 32 GB beside 16 GB of memory. You can change it in Windows: About, Advanced system settings, Performance, Advanced.",
        "Foi testado com 32 GB junto de 16 GB de memória. Dá pra mudar no Windows: Sobre, Configurações avançadas do sistema, Desempenho, Avançado.",
    ),
    ("Free disk", "Disco livre"),
    ("{} GB are needed to get ready.", "Precisa de {} GB pra preparar tudo."),
    // game folder
    ("Your game", "Seu jogo"),
    (
        "Show where your copy is: the file game_scarlett_master.exe in its folder. It must be version 1.0.2.1. Nothing in that folder is changed.",
        "Mostre onde está a sua cópia: o arquivo game_scarlett_master.exe na pasta dela. Precisa ser a versão 1.0.2.1. Nada nessa pasta é alterado.",
    ),
    ("Pick the file", "Escolher o arquivo"),
    ("Pick game_scarlett_master.exe", "Escolha o game_scarlett_master.exe"),
    ("{} is not the game's program.", "{} não é o programa do jogo."),
    ("Cannot read {}: {}", "Não dá pra ler {}: {}"),
    ("This is version {}. Only {} works.", "Esta é a versão {}. Só a {} funciona."),
    ("Pick the game folder first.", "Escolha a pasta do jogo primeiro."),
    // engine
    ("Get the engine", "Baixar o motor"),
    (
        "The engine is the program that runs the game on Windows. It comes ready-made from this project's page.",
        "O motor é o programa que roda o jogo no Windows. Ele vem pronto da página deste projeto.",
    ),
    (
        "It downloads one zip from github.com and one Microsoft package from nuget.org. The list of what is in the zip carries the owner's signature, and every file must be exactly as listed. Anything else is deleted.",
        "Ele baixa um zip do github.com e um pacote da Microsoft do nuget.org. A lista do que tem no zip leva a assinatura do dono, e cada arquivo precisa ser exatamente como está na lista. O resto é apagado.",
    ),
    ("Make it on this PC instead", "Fazer neste PC em vez disso"),
    ("Get the ready-made one instead", "Baixar o pronto em vez disso"),
    (
        "This engine is not for this version of the launcher. Nothing was installed.",
        "Este motor não é pra esta versão do launcher. Nada foi instalado.",
    ),
    ("Make the engine", "Fazer o motor"),
    (
        "The engine is the program that runs the game on Windows. It is made on this PC from source code at one fixed version, with this project's changes. Three free tools are needed for that.",
        "O motor é o programa que roda o jogo no Windows. Ele é feito neste PC a partir do código-fonte numa versão fixa, com as mudanças deste projeto. Pra isso precisa de três ferramentas grátis.",
    ),
    ("Tools", "Ferramentas"),
    ("What happens", "O que acontece"),
    ("gets the source code", "baixa o código-fonte"),
    ("turns it into a program", "transforma em programa"),
    ("a part of that, several GB", "uma parte disso, vários GB"),
    ("Looking for the tools…", "Procurando as ferramentas…"),
    ("there", "já tem"),
    ("Install", "Instalar"),
    (
        "Install opens a window with Microsoft's own installer (winget) and the line above. It asks you before it changes anything. It takes 5 to 30 minutes, depending on your connection.",
        "Instalar abre uma janela com o instalador da própria Microsoft (winget) e a linha acima. Ele pergunta antes de mudar qualquer coisa. Leva de 5 a 30 minutos, dependendo da sua conexão.",
    ),
    ("Only {} GB are free on this disk. {} GB are needed.", "Só tem {} GB livres neste disco. Precisa de {} GB."),
    (
        "It downloads the source code from github.com, code libraries from crates.io, one Microsoft package from nuget.org, AMD's FSR files from github.com and, if it is missing, the right version of Rust from rust-lang.org. Every download that is not source code is checked against a fixed hash and its maker's signature. Then it builds. A smaller processor needs longer.",
        "Ele baixa o código-fonte do github.com, bibliotecas de código do crates.io, um pacote da Microsoft do nuget.org, os arquivos do FSR da AMD do github.com e, se faltar, a versão certa do Rust do rust-lang.org. Tudo que é baixado e não é código-fonte é conferido com um hash fixo e com a assinatura de quem fez. Depois compila. Um processador menor demora mais.",
    ),
    ("Use a copy of the source on this PC", "Usar uma cópia do código que está neste PC"),
    (
        "For when the source code is no longer online. The copy must hold the same fixed version.",
        "Pra quando o código-fonte não estiver mais na internet. A cópia precisa ter a mesma versão fixa.",
    ),
    ("Pick Cargo.toml in the copy of larp", "Escolha o Cargo.toml na cópia do larp"),
    ("Install the missing tools first.", "Instale primeiro as ferramentas que faltam."),
    ("Get the source", "Baixar o código-fonte"),
    ("Apply the patch", "Aplicar as mudanças"),
    ("Get Microsoft's Agility SDK", "Baixar o Agility SDK da Microsoft"),
    ("Get AMD's FSR", "Baixar o FSR da AMD"),
    ("Put it in place", "Colocar no lugar"),
    ("This is done once.", "Só precisa fazer uma vez."),
    (
        "The engine is made from its source code. The processor is busy with it for a while.",
        "O motor está sendo feito a partir do código-fonte. O processador fica ocupado com isso por um tempo.",
    ),
    ("The source is {} and not {}.", "O código é {} e não {}."),
    ("The download {} is broken: {}", "O download {} veio quebrado: {}"),
    ("{} is not the file it should be. It was deleted.", "{} não é o arquivo que deveria ser. Foi apagado."),
    ("{} is not signed by {}. It was deleted.", "{} não é assinado por {}. Foi apagado."),
    ("The new engine does not start. The old one stays.", "O motor novo não abre. O antigo continua."),
    ("Cannot download {}: {}", "Não dá pra baixar {}: {}"),
    ("Cannot write {}: {}", "Não dá pra gravar {}: {}"),
    ("Cannot run {}: {}", "Não dá pra executar {}: {}"),
    ("{} ended with {}.", "{} terminou com {}."),
    // jobs
    ("Progress", "Progresso"),
    ("{} so far", "{} até agora"),
    ("{} of {}", "{} de {}"),
    ("about {} left", "faltam mais ou menos {}"),
    (
        "If you close this, the download starts over next time.",
        "Se você fechar, o download começa de novo na próxima vez.",
    ),
    ("You can close this. What is done stays done.", "Você pode fechar. O que está feito continua feito."),
    ("Stop", "Parar"),
    ("Stopped.", "Parado."),
    ("That did not work.", "Não deu certo."),
    ("Try it once more: what is done stays done.", "Tente mais uma vez: o que está feito continua feito."),
    ("Open the whole log", "Abrir o registro inteiro"),
    // first play
    ("Play for the first time", "Jogar pela primeira vez"),
    (
        "The first start is slow, and that is normal. Wait at the game's menu until it moves on.",
        "A primeira vez que abre é lenta, e isso é normal. Espere no menu do jogo até ele seguir.",
    ),
    ("Good to know", "Bom saber"),
    (
        "On the first start the engine prepares, at the menu, everything the card needs to draw the game. It keeps what it made, so later starts are quicker.",
        "Na primeira vez, o motor prepara no menu tudo que a placa precisa pra desenhar o jogo. Ele guarda o que fez, então as próximas vezes abrem mais rápido.",
    ),
    (
        "This window closes while you play, as the game needs the memory. When the game ends it comes back.",
        "Esta janela fecha enquanto você joga, porque o jogo precisa da memória. Quando o jogo termina ela volta.",
    ),
    // play
    ("Ready to play", "Tudo pronto pra jogar"),
    ("Your progress was saved {} ago.", "Seu progresso foi salvo há {}."),
    (
        "There is no save yet. The game makes one as you play.",
        "Ainda não tem nenhum save. O jogo faz um enquanto você joga.",
    ),
    ("Checking…", "Conferindo…"),
    ("How it starts", "Como começa"),
    ("The game is running", "O jogo está aberto"),
    ("The game is running already.", "O jogo já está aberto."),
    ("1 day", "1 dia"),
    ("{} days", "{} dias"),
    ("Intro movie", "Filme de abertura"),
    ("show", "mostrar"),
    ("skip", "pular"),
    ("Settings", "Configurações"),
    ("tested on this card", "testadas nesta placa"),
    ("nobody tested this card", "ninguém testou esta placa"),
    ("Picture", "Imagem"),
    ("full screen", "tela cheia"),
    ("window", "janela"),
    ("the game's own upscaler", "o upscaler do próprio jogo"),
    ("frame generation on", "geração de quadros ligada"),
    ("frame generation off", "geração de quadros desligada"),
    ("Free memory", "Memória livre"),
    ("{} GB, the game uses {}", "{} GB, o jogo usa {}"),
    ("Closing programs helps. The biggest now: {}.", "Fechar programas ajuda. Os maiores agora: {}."),
    ("larp.exe has been running for {}.", "O larp.exe está aberto há {}."),
    ("End the game", "Encerrar o jogo"),
    ("End the game?", "Encerrar o jogo?"),
    ("End the game now", "Encerrar agora"),
    ("Keep playing", "Continuar jogando"),
    ("What was not saved in the game is lost.", "O que não foi salvo no jogo se perde."),
    ("Windows did not let it be ended.", "O Windows não deixou encerrar."),
    ("The saves were not backed up: {}", "Os saves não tiveram backup: {}"),
    ("The last run ended with {}. {}", "A última vez terminou com {}. {}"),
    ("The game ended normally.", "O jogo terminou normalmente."),
    ("It stopped itself, most often because memory ran out.", "Ele mesmo parou, quase sempre porque a memória acabou."),
    ("It ran out of stack, a small part of memory.", "Acabou a pilha, uma pequena parte da memória."),
    ("It touched memory that is not its own.", "Ele mexeu em memória que não é dele."),
    ("It was closed from a console.", "Foi fechado por um console."),
    ("The card's driver lost the card.", "O driver perdeu a placa de vídeo."),
    ("It was ended from outside, or stopped with an error.", "Foi encerrado de fora ou parou com um erro."),
    ("Nobody here knows this code yet.", "Ninguém aqui conhece este código ainda."),
    ("The last run", "A última vez"),
    ("Hide this", "Esconder isto"),
    (
        "It happened as the world showed, so ray tracing now waits there a little longer: the light is wrong for the first ten seconds. There is nothing to do: just play again.",
        "Aconteceu quando o mundo apareceu, então agora o ray tracing espera um pouco mais ali: a luz fica errada nos primeiros dez segundos. Não precisa fazer nada: é só jogar de novo.",
    ),
    (
        "It happened again as the world showed, so ray tracing is off now: rooms look too bright and pink, but the game goes on. Video turns it back on.",
        "Aconteceu de novo quando o mundo apareceu, então agora o ray tracing está desligado: os ambientes ficam claros demais e rosados, mas o jogo continua. Em Vídeo dá para ligar de novo.",
    ),
    // video
    (
        "The game is running. Change these in its own menu (F10), or close it first.",
        "O jogo está aberto. Mude isto no menu dele (F10) ou feche o jogo primeiro.",
    ),
    ("Screen", "Tela"),
    ("Full screen", "Tela cheia"),
    ("Window", "Janela"),
    ("Console the game sees", "Console que o jogo vê"),
    ("Picture size", "Tamanho da imagem"),
    (
        "Full screen covers the main monitor. The game keeps the detail of the console it sees. Series S draws 1920x1080 or 2560x1440: 2560x1440 by itself on a monitor that big, from the RX 7600's profile up. Series X draws its own 3840x2160. The size changes at the next start.",
        "Tela cheia cobre o monitor principal. O jogo mantém o detalhe do console que ele vê. O Series S desenha 1920x1080 ou 2560x1440: 2560x1440 sozinho num monitor desse tamanho, do perfil da RX 7600 pra cima. O Series X desenha os 3840x2160 dele. O tamanho muda na próxima vez que o jogo abrir.",
    ),
    ("Frames", "Quadros"),
    ("Upscaler", "Upscaler"),
    ("Off", "Desligado"),
    ("Fast", "Rápido"),
    ("Middle", "Médio"),
    ("Sharp", "Nítido"),
    ("FSR version", "Versão do FSR"),
    ("Frame generation", "Geração de quadros"),
    ("On", "Ligado"),
    ("Frame limit", "Limite de quadros"),
    (
        "The upscaler draws a smaller picture and makes it big, which is faster. Off leaves it to the game's own. Frame generation adds a computed picture between every two drawn ones.",
        "O upscaler desenha uma imagem menor e a aumenta, o que é mais rápido. Desligado deixa isso pro do próprio jogo. A geração de quadros põe uma imagem calculada entre cada duas desenhadas.",
    ),
    (
        "A limit the PC holds every frame is smoother than a higher one it misses.",
        "Um limite que o PC segura em todo quadro é mais suave que um maior que ele perde.",
    ),
    ("also in the game's menu", "também no menu do jogo"),
    (
        "Those with F10 can also be changed in the game, in the menu that F10 opens. The others change at the next start.",
        "As que têm F10 também dá pra mudar dentro do jogo, no menu que o F10 abre. As outras mudam na próxima vez que abrir.",
    ),
    ("Use the recommended settings", "Usar as configurações recomendadas"),
    ("Undo", "Desfazer"),
    ("Done.", "Feito."),
    // controls
    ("How you play", "Como você joga"),
    ("Play with", "Jogar com"),
    ("Keyboard and mouse", "Teclado e mouse"),
    ("Gamepad first", "Controle primeiro"),
    (
        "A gamepad works beside keyboard and mouse. These are the usual keys.",
        "Um controle funciona junto com teclado e mouse. Estas são as teclas de sempre.",
    ),
    (
        "A gamepad that is used comes first. Keyboard and mouse work again when it rests.",
        "Um controle em uso vem primeiro. Teclado e mouse voltam a funcionar quando ele fica parado.",
    ),
    (
        "The game's hints show keys. In the driver's seat W is gas, S brakes, Shift and Ctrl lean, and the right and left mouse buttons press LB and RB.",
        "As dicas do jogo mostram teclas. No banco do motorista, W acelera, S freia, Shift e Ctrl inclinam, e os botões direito e esquerdo do mouse apertam o LB e o RB.",
    ),
    (
        "Left-click in the game to look with the mouse. F10 or Alt+Tab give it back to Windows.",
        "Clique com o botão esquerdo no jogo pra olhar com o mouse. F10 ou Alt+Tab devolvem o mouse pro Windows.",
    ),
    (
        "F10 opens the engine's menu in the game, F11 turns frame generation on and off, F9 shows how fast it runs, and Alt+Enter switches to a window without borders.",
        "F10 abre o menu do motor dentro do jogo, F11 liga e desliga a geração de quadros, F9 mostra a velocidade, e Alt+Enter troca pra uma janela sem bordas.",
    ),
    ("Gamepad", "Controle"),
    ("Keys", "Teclas"),
    ("What it does", "O que faz"),
    ("Left stick", "Analógico esquerdo"),
    ("Right stick", "Analógico direito"),
    ("Press left stick", "Apertar o esquerdo"),
    ("Press right stick", "Apertar o direito"),
    ("D-pad", "Direcional"),
    ("D-pad left and right", "Direcional pros lados"),
    ("D-pad right", "Direcional pra direita"),
    ("Mouse, I J K L", "Mouse, I J K L"),
    ("Left mouse button, X", "Botão esquerdo do mouse, X"),
    ("Right mouse button, Z", "Botão direito do mouse, Z"),
    ("Space", "Espaço"),
    ("C, middle button", "C, botão do meio"),
    ("Tab, mouse button 4", "Tab, botão 4 do mouse"),
    ("Q, mouse button 5", "Q, botão 5 do mouse"),
    ("Mouse wheel", "Rodinha do mouse"),
    ("1 to 4, arrows", "1 a 4, setas"),
    ("Walk, steer", "Andar, dirigir"),
    ("Camera", "Câmera"),
    ("Shoot, gas", "Atirar, acelerar"),
    ("Aim, brake, reverse", "Mirar, frear, ré"),
    ("Sprint, confirm", "Correr, confirmar"),
    ("Reload, back", "Recarregar, voltar"),
    ("Jump, handbrake", "Pular, freio de mão"),
    ("Enter or leave a vehicle", "Entrar ou sair do veículo"),
    ("Weapon wheel", "Roda de armas"),
    ("Cover", "Cobertura"),
    ("Change weapon", "Trocar de arma"),
    ("Crouch", "Agachar"),
    ("Look behind", "Olhar pra trás"),
    ("Phone", "Celular"),
    ("Interact, talk", "Interagir, falar"),
    ("Pause, map", "Pausa, mapa"),
    ("Camera view", "Visão da câmera"),
    // saves
    ("New backup", "Novo backup"),
    ("Save as zip", "Salvar como zip"),
    ("{} KB, saved {} ago", "{} KB, salvo há {}"),
    (
        "The game is running or something is being prepared. Saves wait until that ends.",
        "O jogo está aberto ou algo está sendo preparado. Os saves esperam isso terminar.",
    ),
    ("Name", "Nome"),
    ("Back up now", "Fazer backup agora"),
    ("The backup is made and checked.", "O backup foi feito e conferido."),
    ("The backup is deleted.", "O backup foi apagado."),
    ("It is back.", "Ele voltou."),
    ("Backups", "Backups"),
    (
        "None yet. One is made before and after each play.",
        "Nenhum ainda. Um é feito antes e depois de cada vez que você joga.",
    ),
    ("automatic", "automático"),
    ("by hand", "feito à mão"),
    ("before a restore", "antes de restaurar"),
    ("imported", "importado"),
    ("Delete", "Apagar"),
    ("Restore", "Restaurar"),
    (
        "Restored. What was there before is kept as a backup.",
        "Restaurado. O que estava antes ficou guardado como backup.",
    ),
    ("Undo the last restore", "Desfazer a última restauração"),
    ("The last restore is undone.", "A última restauração foi desfeita."),
    ("Import a zip", "Importar um zip"),
    ("From another port", "De outro port"),
    ("Played on larp or another port? Bring those saves here. What is here now is kept as a backup first, and Undo the last restore puts it back.", "Jogou no larp ou em outro port? Traga esses saves pra cá. O que está aqui agora fica num backup antes, e Desfazer a última restauração traz de volta."),
    ("{}, saved {} ago", "{}, salvo há {}"),
    ("Bring them in", "Trazer pra cá"),
    ("So the engine now copies and resets on the threads that draw, not on workers of their own, and keeps fewer texture levels: steadier, a little slower. There is nothing to do: just play again.", "Por isso o motor agora copia e reinicia nas threads que desenham, não em threads próprias, e guarda menos níveis de textura: mais estável, um pouco mais lento. Não precisa fazer nada: é só jogar de novo."),
    ("It happened again, so the engine now also keeps what the card's driver says when it loses the card: about 3 ms slower a frame. A report helps us find the cause.", "Aconteceu de novo, então o motor agora também guarda o que o driver da placa diz quando perde a placa: uns 3 ms mais lento por quadro. Um relatório ajuda a achar a causa."),
    ("Back to the fast way", "Voltar pro modo rápido"),
    ("Pick the other port's folder", "Escolher a pasta do outro port"),
    ("Your saves are in. What was here before is kept as a backup.", "Seus saves estão aqui. O que tinha antes ficou num backup."),
    ("There are no saves of this game in this folder.", "Não há saves deste jogo nesta pasta."),
    ("This folder has too many files in it. Nothing was taken from it.", "Esta pasta tem arquivos demais. Nada foi tirado dela."),
    ("These saves are too big. Nothing was taken.", "Esses saves são grandes demais. Nada foi tirado."),
    ("Imported. Press Restore to use it.", "Importado. Aperte Restaurar pra usar."),
    ("The zip is made.", "O zip está pronto."),
    ("Zip file", "Arquivo zip"),
    ("Pick a zip of saves", "Escolha um zip de saves"),
    ("Save the backup as a zip", "Salvar o backup como zip"),
    ("Open the folder", "Abrir a pasta"),
    (
        "A restore first keeps a copy of what is there. The last 20 automatic backups stay, and all others. Zips leave out your own settings.",
        "Restaurar primeiro guarda uma cópia do que está lá. Os últimos 20 backups automáticos ficam, e todos os outros. Os zips não levam as suas configurações.",
    ),
    (
        "Save states as in an emulator are not possible: the game runs directly on Windows, and Windows cannot store and rebuild a running program.",
        "Save states como num emulador não são possíveis: o jogo roda direto no Windows, e o Windows não consegue guardar e refazer um programa aberto.",
    ),
    ("Close the game first.", "Feche o jogo primeiro."),
    ("The disk is full. Nothing was changed.", "O disco está cheio. Nada foi mudado."),
    ("Cannot copy {}: {}", "Não dá pra copiar {}: {}"),
    ("The copy of {} is not the same. It does not count.", "A cópia de {} não ficou igual. Ela não vale."),
    ("The backup could not be read back.", "Não deu pra ler o backup de volta."),
    ("This backup is damaged. The saves stay as they are.", "Este backup está danificado. Os saves ficam como estão."),
    ("This zip cannot be read: {}", "Não dá pra ler este zip: {}"),
    (
        "{} does not belong in a save of this game. Nothing was taken from this zip.",
        "{} não faz parte de um save deste jogo. Nada foi tirado deste zip.",
    ),
    (
        "This zip has too many files in it. Nothing was taken from it.",
        "Este zip tem arquivos demais. Nada foi tirado dele.",
    ),
    ("This zip is too big. Nothing was taken from it.", "Este zip é grande demais. Nada foi tirado dele."),
    ("There are no saves of this game in this zip.", "Não tem save deste jogo neste zip."),
    // logs
    ("Report a problem", "Relatar um problema"),
    (
        "Makes one zip that helps to find a fault: your PC's parts, the settings and the end of the newest logs. Names and folders are taken out, and copies of memory are never in it. It stays on your disk until you send it yourself.",
        "Faz um zip que ajuda a achar um defeito: as peças do seu PC, as configurações e o fim dos registros mais novos. Nomes e pastas são tirados, e cópias da memória nunca entram. Ele fica no seu disco até você mesmo enviar.",
    ),
    ("Make a report", "Fazer um relatório"),
    (
        "The report is made. Look into it before you send it to anyone.",
        "O relatório está pronto. Dê uma olhada antes de mandar pra alguém.",
    ),
    ("On this PC", "Neste PC"),
    ("Play of {}", "Jogo de {}"),
    ("Open", "Abrir"),
    ("Engine build", "Compilação do motor"),
    ("The last 10 logs of the game stay.", "Os últimos 10 registros do jogo ficam."),
    // updates
    ("Launcher", "Launcher"),
    ("This version", "Esta versão"),
    ("Version {} is here and checked.", "A versão {} está aqui e foi conferida."),
    ("Restart to update", "Reiniciar pra atualizar"),
    (
        "This build does not look for updates: the owner's key is not in it yet.",
        "Esta versão não procura atualizações: a chave do dono ainda não está nela.",
    ),
    (
        "It looks now and every 6 hours. A new version is taken only when the owner signed it.",
        "Procura agora e a cada 6 horas. Uma versão nova só é aceita se o dono assinou.",
    ),
    (
        "This download is not signed by the owner. Nothing was installed.",
        "Este download não é assinado pelo dono. Nada foi instalado.",
    ),
    ("The new version does not start. {} stays.", "A versão nova não abre. A {} continua."),
    ("Cannot replace {}: {}", "Não dá pra trocar {}: {}"),
    ("Engine", "Motor"),
    ("In use since", "Em uso desde"),
    ("It was made", "Foi feito"),
    ("by this project", "por este projeto"),
    ("on this PC", "neste PC"),
    ("It has all the changes of this launcher.", "Ele tem todas as mudanças deste launcher."),
    ("Make the new engine", "Fazer o motor novo"),
    ("Get the new engine", "Baixar o motor novo"),
    ("Make the engine again", "Fazer o motor de novo"),
    ("Get the engine again", "Baixar o motor de novo"),
    ("Go back to the one before", "Voltar pro anterior"),
    ("About", "Sobre"),
    (
        "The only official download is github.com/luannzin/port-gellhorn/releases. Port Gellhorn never gives you the game. Any site, video or chat that offers it under this name is fake.",
        "O único download oficial é github.com/luannzin/port-gellhorn/releases. O Port Gellhorn nunca dá o jogo pra você. Qualquer site, vídeo ou chat que ofereça isso com este nome é falso.",
    ),
    (
        "Free software under the GPL, version 3 or later. The engine is larp by its authors, with AMD's FSR. Typefaces: Instrument Serif, Inter and Geist Mono, under the SIL Open Font License.",
        "Software livre sob a GPL, versão 3 ou mais nova. O motor é o larp, dos autores dele, com o FSR da AMD. Fontes: Instrument Serif, Inter e Geist Mono, sob a SIL Open Font License.",
    ),
    ("Open the official page", "Abrir a página oficial"),
    ("Open AMD's drivers", "Abrir os drivers da AMD"),
    // the shader cache
    ("Folder", "Pasta"),
    ("Size", "Tamanho"),
    ("measuring…", "medindo…"),
    (
        "The engine keeps here the shaders and pipelines it makes on the first start, about 2.5 GB. It can be on another disk, or be a cache that another install of the engine made.",
        "O motor guarda aqui os shaders e pipelines que faz na primeira vez, uns 2,5 GB. Ele pode ficar em outro disco, ou ser um cache que outra instalação do motor fez.",
    ),
    (
        "AMD's driver keeps a cache of its own, DxcCache, in your AppData folder. It stays where it is.",
        "O driver da AMD guarda um cache próprio, o DxcCache, na sua pasta AppData. Ele fica onde está.",
    ),
    ("Change folder…", "Trocar de pasta…"),
    ("Back to the default folder", "Voltar pra pasta padrão"),
    ("Pick a folder for the shader cache", "Escolha uma pasta pro cache de shaders"),
    ("New folder", "Pasta nova"),
    ("A cache is there already. It is used as it is.", "Já tem um cache lá. Ele é usado como está."),
    ("The folder is empty.", "A pasta está vazia."),
    (
        "Only {} GB are free there. The cache takes about 2.5 GB, and more as you play.",
        "Só tem {} GB livres lá. O cache ocupa uns 2,5 GB, e mais conforme você joga.",
    ),
    ("Use the cache that is there", "Usar o cache que está lá"),
    ("The cache there is in use now.", "O cache de lá está em uso agora."),
    ("Move my cache there", "Mover meu cache pra lá"),
    ("Start empty there", "Começar vazio lá"),
    (
        "The cache starts empty there. The old one stays in {} until you delete it.",
        "O cache começa vazio lá. O antigo fica em {} até você apagar.",
    ),
    ("Cancel", "Cancelar"),
    ("Move the shader cache", "Mover o cache de shaders"),
    (
        "Each file is copied to the other disk. Only then is the old cache deleted.",
        "Cada arquivo é copiado pro outro disco. Só depois o cache antigo é apagado.",
    ),
    ("Copy the shader cache", "Copiar o cache de shaders"),
    ("Each file is copied. The old folder stays as it is.", "Cada arquivo é copiado. A pasta antiga fica como está."),
    (
        "The cache is copied and in use. The old folder stays as it was.",
        "O cache foi copiado e está em uso. A pasta antiga ficou como estava.",
    ),
    (
        "A move copies the cache there. The old folder stays as it is, as another install may use it. Delete it yourself when nothing needs it.",
        "Mover copia o cache pra lá. A pasta antiga fica como está, porque outra instalação pode usar ela. Apague você mesmo quando nada precisar dela.",
    ),
    ("Copy my cache there", "Copiar meu cache pra lá"),
    ("There is a cache in that folder already. Nothing was moved.", "Já tem um cache nessa pasta. Nada foi movido."),
    (
        "This folder has a cache and other files beside it. Pick the folder with only the cache.",
        "Esta pasta tem um cache e outros arquivos junto. Escolha a pasta só com o cache.",
    ),
    (
        "This folder is inside the game's saves, which backups copy and delete.",
        "Esta pasta fica dentro dos saves do jogo, que os backups copiam e apagam.",
    ),
    (
        "If you close this or stop it, the cache stays where it was.",
        "Se você fechar isto ou parar, o cache fica onde estava.",
    ),
    ("The cache is moved.", "O cache foi movido."),
    ("Pick a folder on a disk of this PC, not on a network.", "Escolha uma pasta num disco deste PC, não numa rede."),
    ("Pick a folder, not a whole disk.", "Escolha uma pasta, não um disco inteiro."),
    ("This is the folder in use already.", "Esta já é a pasta em uso."),
    ("This folder is inside the cache in use.", "Esta pasta fica dentro do cache em uso."),
    (
        "This folder is inside the game's folder, which is only read.",
        "Esta pasta fica dentro da pasta do jogo, que só é lida.",
    ),
    (
        "This folder is inside the launcher's own folder, which it replaces and cleans.",
        "Esta pasta fica dentro da pasta do próprio launcher, que ele troca e limpa.",
    ),
    ("This folder cannot be written: {}", "Não dá pra escrever nesta pasta: {}"),
    (
        "This folder has other files in it. Pick an empty one, or make a new one.",
        "Esta pasta tem outros arquivos. Escolha uma vazia, ou crie uma nova.",
    ),
    (
        "The cache is moved and in use. The old folder could not be emptied: {}",
        "O cache foi movido e está em uso. A pasta antiga não pôde ser esvaziada: {}",
    ),
    (
        "The cache takes {} GB and only {} GB are free there. Nothing was changed.",
        "O cache ocupa {} GB e só tem {} GB livres lá. Nada foi mudado.",
    ),
    // NVIDIA's shader heap
    ("Shader heap", "Heap de shaders"),
    ("can lose the card", "pode perder a placa"),
    ("{} MiB", "{} MiB"),
    (
        "NVIDIA's driver keeps the game's compiled shaders in 512 MiB, and they do not fit: after some minutes of play the card is lost (0x887A0005). larp.exe can set more for itself only. Windows asks you first.",
        "O driver da NVIDIA guarda os shaders compilados do jogo em 512 MiB, e eles não cabem: depois de alguns minutos de jogo a placa é perdida (0x887A0005). O larp.exe pode pôr mais só pra ele mesmo. O Windows pergunta antes.",
    ),
    ("Set it to {} MiB", "Pôr {} MiB"),
    ("Back to the driver's own", "Voltar ao do driver"),
    (
        "The shader heap is {} MiB now. It counts from the next start.",
        "O heap de shaders agora tem {} MiB. Vale a partir do próximo início.",
    ),
    ("The driver's own shader heap is back.", "O heap de shaders do próprio driver voltou."),
    ("larp.exe ended with {}. Nothing was changed.", "O larp.exe terminou com {}. Nada foi mudado."),
    ("Windows was not allowed to. Nothing was changed.", "O Windows não recebeu permissão. Nada foi mudado."),
    ("Windows could not start it (error {}).", "O Windows não conseguiu abrir (erro {})."),
    // profiles and settings by hand (0.6.0)
    ("Quality", "Qualidade"),
    ("Profile", "Perfil"),
    ("For this PC: {}", "Para este PC: {}"),
    (
        "Potato: extreme, no grass, near detail only, blurry",
        "Batata: extremo, sem grama, só o detalhe de perto, borrado",
    ),
    ("Minimum: 4 GB cards, 8 GB of memory", "Mínimo: placas de 4 GB, 8 GB de memória"),
    ("Low: 6 GB cards", "Baixo: placas de 6 GB"),
    ("RX 7600, as measured", "RX 7600, como medida"),
    ("Standard: 8 GB cards", "Padrão: placas de 8 GB"),
    ("High: 12 GB cards", "Alto: placas de 12 GB"),
    ("Ultra: 16 GB cards and 32 GB of memory", "Ultra: placas de 16 GB e 32 GB de memória"),
    ("Potato", "Batata"),
    ("Fastest", "Mais rápido"),
    ("Sharpest", "Mais nítido"),
    ("Texture detail", "Detalhe das texturas"),
    ("Full", "Inteiro"),
    ("1 level down", "1 nível abaixo"),
    ("2 levels down", "2 níveis abaixo"),
    ("3 levels down", "3 níveis abaixo"),
    ("Ray tracing", "Ray tracing"),
    ("Settings file", "Arquivo de configurações"),
    ("Import settings…", "Importar configurações…"),
    ("Pick a settings file", "Escolha um arquivo de configurações"),
    ("That file is too big for a settings file.", "Esse arquivo é grande demais para um arquivo de configurações."),
    ("That file is not text.", "Esse arquivo não é de texto."),
    ("Nothing in that file is a setting of the game's.", "Nada nesse arquivo é uma configuração do jogo."),
    ("{} settings taken from {}.", "{} configurações tiradas de {}."),
    ("Left out: {}.", "Deixadas de fora: {}."),
    (
        "Import settings takes the game's settings from another larp settings.ini, a friend's or one of yours, or from one dropped on this window. The size of the picture on the screen and larp's own folders stay the launcher's. Undo puts the ones before back.",
        "Importar configurações tira as configurações do jogo de outro settings.ini do larp, de um amigo ou seu, ou de um solto nesta janela. O tamanho da imagem na tela e as pastas do próprio larp ficam com o launcher. Desfazer põe as de antes de volta.",
    ),
    (
        "A profile sets the picture's size, texture detail and the world's detail for a kind of PC, from Potato, the least the game can show, up to Ultra. Choosing one sets them all again; F10 changes them while you play.",
        "Um perfil define o tamanho da imagem, o detalhe das texturas e o detalhe do mundo para um tipo de PC, do Batata, o mínimo que o jogo consegue mostrar, até o Ultra. Escolher um define tudo de novo; o F10 muda durante o jogo.",
    ),
    (
        "Ray tracing lights rooms by real light that bounces, and the game is made for it: off, its light comes out wrong, rooms too bright and pink and the sky dark purple, though the card keeps about half a gigabyte more free. If an AMD card is lost as the world shows, the launcher first lets ray tracing wait there longer, and turns it off by itself the next time. It changes at the next start.",
        "O ray tracing ilumina os ambientes com luz de verdade que rebate, e o jogo é feito para ele: desligado, a luz sai errada, ambientes claros demais e rosados e o céu roxo escuro, mas a placa fica com cerca de meio gigabyte a mais livre. Se uma placa AMD for perdida quando o mundo aparece, o launcher primeiro faz o ray tracing esperar mais ali e, na vez seguinte, desliga sozinho. Muda no próximo início.",
    ),
    ("in the game turns frame generation on and off", "no jogo liga e desliga a geração de quadros"),
    ("By hand", "À mão"),
    (
        "Nothing here is needed to play: it is for those who know larp. Its own variables for the next start, as NAME=value apart by spaces, from its environment-variables.md. They win over the profile. Those that F10 keeps, or that set the picture's size, are left out.",
        "Nada aqui é preciso para jogar: é para quem conhece o larp. Variáveis do próprio larp para o próximo início, como NOME=valor separadas por espaços, do environment-variables.md dele. Elas valem mais que o perfil. As que o F10 guarda, ou que mudam o tamanho da imagem, ficam de fora.",
    ),
    ("Variables", "Variáveis"),
    ("Save", "Salvar"),
    ("In use", "Em uso"),
    ("none", "nenhuma"),
    ("ray tracing on", "ray tracing ligado"),
    ("ray tracing off", "ray tracing desligado"),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Every text after `t(`, `tf(`, `l(` or `.title(` in the sources.
    fn used() -> Vec<String> {
        let mut out = Vec::new();
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        for file in std::fs::read_dir(src).unwrap().flatten().filter(|f| f.file_name() != "i18n.rs") {
            let text = std::fs::read_to_string(file.path()).unwrap();
            for opener in ["t(", "tf(", "l(", ".title("] {
                for (at, _) in text.match_indices(opener) {
                    let before = text[..at].chars().last().unwrap_or(' ');
                    let whole =
                        opener.starts_with('.') || !(before.is_alphanumeric() || before == '_' || before == '.');
                    // The text itself may stand on the next line.
                    let rest = text[at + opener.len()..].trim_start().strip_prefix('"');
                    if whole && let Some((line, _)) = rest.and_then(|r| r.split_once('"')) {
                        out.push(line.to_owned());
                    }
                }
            }
        }
        out
    }

    #[test]
    fn every_line_is_in_both_languages() {
        let used = used();
        assert!(used.len() > 150);
        for line in &used {
            let found = LINES.iter().find(|(en, _)| en == line);
            let (en, pt) = found.unwrap_or_else(|| panic!("no Portuguese for {line:?}"));
            assert_eq!(en.matches("{}").count(), pt.matches("{}").count(), "{en}");
            assert!(!en.contains('\u{2014}') && !pt.contains('\u{2014}'), "{en}");
        }
        for (en, _) in LINES {
            assert_eq!(LINES.iter().filter(|(e, _)| e == en).count(), 1, "twice: {en}");
            assert!(used.iter().any(|u| u == en) || ["1 day", "{} days"].contains(en), "not used: {en}");
        }
    }

    #[test]
    fn numbers_and_times() {
        assert_eq!(num(83579), "83,579");
        assert_eq!(num(999), "999");
        assert_eq!(span(156), "2 min 36 s");
        assert_eq!(span(120), "2 min");
        assert_eq!(span(1800), "30 min");
        assert_eq!(span(7300), "2 h 1 min");
        assert_eq!(date("20261202-140300"), "2026-12-02 14:03");
        assert_eq!(tf("{} of {}", &["1 {}", "2"]), "1 {} of 2");
    }
}
