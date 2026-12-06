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
    ("Shaders", "Shaders"),
    ("First play", "1ª vez"),
    ("Warm up", "Aquecer"),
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
        "This gets your PC ready to run your own copy of the game, then starts it. The first time takes half an hour or more, most of it waiting.",
        "Isto prepara seu PC pra rodar a sua própria cópia do jogo e depois abre o jogo. A primeira vez leva meia hora ou mais, quase toda de espera.",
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
    ("Saves, logs and caches", "Saves, registros e caches"),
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
    ("8 GB or more is what it was made for.", "Foi feito pra 8 GB ou mais."),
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
    ("16 GB is the least it was tested with.", "16 GB é o mínimo com que foi testado."),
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
        "It downloads one zip from github.com and one Microsoft package from nuget.org. The list of what is in the zip carries the owner's signature, and every file must be exactly as listed. Anything else is deleted. The shaders follow by themselves.",
        "Ele baixa um zip do github.com e um pacote da Microsoft do nuget.org. A lista do que tem no zip leva a assinatura do dono, e cada arquivo precisa ser exatamente como está na lista. O resto é apagado. Os shaders vêm em seguida, sozinhos.",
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
        "It downloads the source code from github.com, code libraries from crates.io, one Microsoft package from nuget.org and, if it is missing, the right version of Rust from rust-lang.org. Then it builds, which took 6 minutes on the PC it was tested on. A smaller processor needs longer. The shaders follow by themselves.",
        "Ele baixa o código-fonte do github.com, bibliotecas de código do crates.io, um pacote da Microsoft do nuget.org e, se faltar, a versão certa do Rust do rust-lang.org. Depois compila, o que levou 6 minutos no PC em que foi testado. Um processador menor demora mais. Os shaders vêm em seguida, sozinhos.",
    ),
    ("Use a copy of the source on this PC", "Usar uma cópia do código que está neste PC"),
    (
        "For when the source code is no longer online. The copy must hold the same fixed version.",
        "Pra quando o código-fonte não estiver mais na internet. A cópia precisa ter a mesma versão fixa.",
    ),
    ("Pick Cargo.toml in the copy of ReVIctory", "Escolha o Cargo.toml na cópia do ReVIctory"),
    ("Install the missing tools first.", "Instale primeiro as ferramentas que faltam."),
    ("Get the source", "Baixar o código-fonte"),
    ("Apply the patch", "Aplicar as mudanças"),
    ("Get Microsoft's Agility SDK", "Baixar o Agility SDK da Microsoft"),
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
    ("You can close this. It goes on where it stopped.", "Você pode fechar. Continua de onde parou."),
    ("Stop", "Parar"),
    ("Stopped.", "Parado."),
    ("That did not work.", "Não deu certo."),
    ("Try it once more: what is done stays done.", "Tente mais uma vez: o que está feito continua feito."),
    ("Open the whole log", "Abrir o registro inteiro"),
    // shaders, first play, warm
    ("Translate shaders", "Traduzir os shaders"),
    (
        "Shaders are small programs that draw the picture. The game's are made for a console, so each one is translated for Windows.",
        "Shaders são pequenos programas que desenham a imagem. Os do jogo são feitos pra um console, então cada um é traduzido pro Windows.",
    ),
    (
        "This took {} on the PC it was tested on. A smaller processor needs longer.",
        "Isso levou {} no PC em que foi testado. Um processador menor demora mais.",
    ),
    ("Translate", "Traduzir"),
    ("Play for the first time", "Jogar pela primeira vez"),
    (
        "The first play is slow, and that is normal. Play for 5 to 10 minutes, then close the game.",
        "A primeira vez é lenta, e isso é normal. Jogue de 5 a 10 minutos e feche o jogo.",
    ),
    ("Good to know", "Bom saber"),
    (
        "The card's driver prepares each thing when it is first needed, so the screen can stay black for minutes and the game stutters after that.",
        "O driver da placa prepara cada coisa quando ela aparece pela primeira vez, então a tela pode ficar preta por minutos e depois o jogo engasga.",
    ),
    (
        "This window closes while you play, as the game needs the memory. When the game ends it comes back and prepares what was used, so that the next play is smooth.",
        "Esta janela fecha enquanto você joga, porque o jogo precisa da memória. Quando o jogo termina ela volta e prepara o que foi usado, pra próxima vez ser lisa.",
    ),
    ("Warm up the card", "Aquecer a placa"),
    (
        "The card's driver prepares everything the game has used so far. Then it does not stutter while you play.",
        "O driver da placa prepara tudo que o jogo usou até agora. Assim ele não engasga enquanto você joga.",
    ),
    (
        "{} parts are left, about {} on the PC it was tested on.",
        "Faltam {} partes, mais ou menos {} no PC em que foi testado.",
    ),
    ("Do it later", "Fazer depois"),
    // play
    ("Ready to play", "Tudo pronto pra jogar"),
    ("Prepared", "Preparado"),
    (
        "Translate them before you play. It took {} on the PC it was tested on.",
        "Traduza antes de jogar. Levou {} no PC em que foi testado.",
    ),
    ("Your progress was saved {} ago.", "Seu progresso foi salvo há {}."),
    (
        "There is no save yet. The game makes one as you play.",
        "Ainda não tem nenhum save. O jogo faz um enquanto você joga.",
    ),
    ("Checking…", "Conferindo…"),
    ("How it starts", "Como começa"),
    ("The game is running", "O jogo está aberto"),
    ("The game is running already.", "O jogo já está aberto."),
    ("The shaders are out of date", "Os shaders estão desatualizados"),
    ("out of date", "desatualizados"),
    ("up to date", "em dia"),
    ("Warm-up", "Aquecimento"),
    ("{} of {} parts ready", "{} de {} partes prontas"),
    ("1 day", "1 dia"),
    ("{} days", "{} dias"),
    ("Intro movie", "Filme de abertura"),
    ("show", "mostrar"),
    ("skip", "pular"),
    ("Settings", "Configurações"),
    ("tested on this card", "testadas nesta placa"),
    ("the safe ones, nobody tested this card", "as seguras, ninguém testou esta placa"),
    ("Picture", "Imagem"),
    ("full screen", "tela cheia"),
    ("window", "janela"),
    ("no upscaler", "sem upscaler"),
    ("frame generation on", "geração de quadros ligada"),
    ("frame generation off", "geração de quadros desligada"),
    ("Expect", "Desempenho"),
    ("about 20 frames a second drawn, up to 40 shown", "uns 20 quadros por segundo, até 40 mostrados"),
    ("Free memory", "Memória livre"),
    ("{} GB, the game uses {}", "{} GB, o jogo usa {}"),
    ("Closing programs helps. The biggest now: {}.", "Fechar programas ajuda. Os maiores agora: {}."),
    ("victory.exe has been running for {}.", "O victory.exe está aberto há {}."),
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
    // video
    (
        "The game is running. Change these in its own menu (F1), or close it first.",
        "O jogo está aberto. Mude isto no menu dele (F1) ou feche o jogo primeiro.",
    ),
    ("Screen", "Tela"),
    ("Full screen", "Tela cheia"),
    ("Window", "Janela"),
    ("Console the game sees", "Console que o jogo vê"),
    (
        "Full screen covers the main monitor. The game keeps the detail of the console it sees. Series X was too slow on the tested card.",
        "Tela cheia cobre o monitor principal. O jogo mantém o detalhe do console que ele vê. Series X ficou lento demais na placa testada.",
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
    ("None", "Nenhum"),
    (
        "The upscaler draws a smaller picture and makes it big, which is faster. Frame generation adds a computed picture between every two drawn ones. It needs the upscaler.",
        "O upscaler desenha uma imagem menor e a aumenta, o que é mais rápido. A geração de quadros põe uma imagem calculada entre cada duas desenhadas. Ela precisa do upscaler.",
    ),
    (
        "A limit the PC holds every frame is smoother than a higher one it misses. On the tested PC that is 27, and 54 shown with frame generation.",
        "Um limite que o PC segura em todo quadro é mais suave que um maior que ele perde. No PC testado é 27, e 54 na tela com a geração de quadros.",
    ),
    ("also changes while you play", "também muda enquanto você joga"),
    (
        "Those with F1 also change while you play, in the menu that F1 opens. The others change at the next start.",
        "As que têm F1 também mudam enquanto você joga, no menu que o F1 abre. As outras mudam na próxima vez que abrir.",
    ),
    ("Use the recommended settings", "Usar as configurações recomendadas"),
    ("Undo", "Desfazer"),
    ("Done.", "Feito."),
    // controls
    ("How you play", "Como você joga"),
    ("Play with", "Jogar com"),
    ("Keyboard only", "Só teclado"),
    ("Keyboard and mouse", "Teclado e mouse"),
    (
        "A gamepad works beside keyboard and mouse. The keys cannot be changed yet. The game's hints show keys with keyboard and mouse, and a gamepad's buttons with keyboard only.",
        "Um controle funciona junto com teclado e mouse. As teclas ainda não podem ser trocadas. As dicas do jogo mostram teclas com teclado e mouse, e os botões de um controle só com teclado.",
    ),
    (
        "Click in the game, or press F2 or the key left of 1, to look with the mouse. Esc and P give it back to Windows. In menus the wheel moves one step at a time.",
        "Clique no jogo, ou aperte F2 ou a tecla à esquerda do 1, pra olhar com o mouse. Esc e P devolvem o mouse pro Windows. Nos menus, a rodinha anda um passo por vez.",
    ),
    (
        "In the driver's seat W is gas, S brakes and reverses, Shift and Ctrl lean forward and back, and the left mouse button presses RB.",
        "No banco do motorista, W acelera, S freia e dá ré, Shift e Ctrl inclinam pra frente e pra trás, e o botão esquerdo do mouse aperta o RB.",
    ),
    ("Gamepad", "Controle"),
    ("Keys", "Teclas"),
    ("On the keyboard", "No teclado"),
    ("What it does", "O que faz"),
    ("Left stick", "Analógico esquerdo"),
    ("Right stick", "Analógico direito"),
    ("Press left stick", "Apertar o esquerdo"),
    ("Press right stick", "Apertar o direito"),
    ("D-pad up", "Direcional pra cima"),
    ("D-pad down", "Direcional pra baixo"),
    ("D-pad left", "Direcional pra esquerda"),
    ("D-pad right", "Direcional pra direita"),
    ("Mouse, I J K L", "Mouse, I J K L"),
    ("Left mouse button", "Botão esquerdo do mouse"),
    ("Right mouse button", "Botão direito do mouse"),
    ("Space, X", "Espaço, X"),
    ("C, H, Caps Lock, middle button", "C, H, Caps Lock, botão do meio"),
    ("Up arrow", "Seta pra cima"),
    ("Up arrow, M", "Seta pra cima, M"),
    ("Down arrow", "Seta pra baixo"),
    ("Down arrow, Z", "Seta pra baixo, Z"),
    ("Left arrow", "Seta pra esquerda"),
    ("Left arrow, G", "Seta pra esquerda, G"),
    ("Right arrow", "Seta pra direita"),
    ("Right arrow, E", "Seta pra direita, E"),
    ("Walk, steer", "Andar, dirigir"),
    ("Camera", "Câmera"),
    ("Shoot, attack, gas", "Atirar, atacar, acelerar"),
    ("Aim, brake, reverse", "Mirar, frear, ré"),
    ("Sprint, confirm", "Correr, confirmar"),
    ("Reload, melee, back", "Recarregar, bater, voltar"),
    ("Jump, climb", "Pular, escalar"),
    ("Enter or leave a vehicle", "Entrar ou sair do veículo"),
    ("Weapon wheel", "Roda de armas"),
    ("Cover, handbrake", "Cobertura, freio de mão"),
    ("Crouch, horn", "Agachar, buzina"),
    ("Look behind, special", "Olhar pra trás, especial"),
    ("Phone", "Celular"),
    ("Minimap, character wheel", "Minimapa, roda de personagens"),
    ("Throw", "Arremessar"),
    ("Interact, talk", "Interagir, falar"),
    ("Pause, map", "Pausa, mapa"),
    ("Camera view", "Visão da câmera"),
    (
        "F1 opens the menu in the game. That menu also uses F2, F3, F6 to F9 and F11. What each button does in this game was not checked one by one.",
        "F1 abre o menu dentro do jogo. Esse menu também usa F2, F3, F6 a F9 e F11. O que cada botão faz neste jogo não foi conferido um por um.",
    ),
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
    ("from a zip", "de um zip"),
    ("Delete", "Apagar"),
    ("Restore", "Restaurar"),
    (
        "Restored. What was there before is kept as a backup.",
        "Restaurado. O que estava antes ficou guardado como backup.",
    ),
    ("Undo the last restore", "Desfazer a última restauração"),
    ("The last restore is undone.", "A última restauração foi desfeita."),
    ("Import a zip", "Importar um zip"),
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
    ("Build, shaders and warm-up", "Compilação, shaders e aquecimento"),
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
        "Free software under the GPL, version 3 or later. The engine is ReVIctory by its authors. Typefaces: Instrument Serif, Inter and Geist Mono, under the SIL Open Font License.",
        "Software livre sob a GPL, versão 3 ou mais nova. O motor é o ReVIctory, dos autores dele. Fontes: Instrument Serif, Inter e Geist Mono, sob a SIL Open Font License.",
    ),
    ("Open the official page", "Abrir a página oficial"),
    ("Open AMD's drivers", "Abrir os drivers da AMD"),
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
