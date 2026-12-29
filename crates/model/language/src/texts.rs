/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:47.791361
+ Revised: 	2026/12/29 12:02:10.378193
*/

//! The texts themselves.

use crate::Language;

macro_rules! texts {
    ($($name:ident: $english:literal, $galician:literal;)*) => {
        /// Something the game can say. Values take the place of each `{}`.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Text { $($name,)* }

        impl Text {
            /// Every text, for checks.
            pub const ALL: &[Self] = &[$(Self::$name,)*];

            pub(crate) const fn in_language(self, language: Language) -> &'static str {
                match (self, language) {
                    $((Self::$name, Language::English) => $english,
                    (Self::$name, Language::Galician) => $galician,)*
                }
            }
        }
    };
}

texts! {
    NewGame: "New game", "Partida nova";
    Continue: "Continue", "Continuar";
    ContinueFrom: "{}, turn {}", "{}, quenda {}";
    SavedGames: "Saved games", "Partidas gardadas";
    HowToPlay: "How to play", "Como se xoga";
    Settings: "Settings", "Axustes";
    About: "About Bromar", "Sobre Bromar";
    Back: "Back", "Volver";
    Resume: "Back to the game", "Volver á partida";
    SaveAndLeave: "Save and leave", "Gardar e saír da partida";
    SavedAlways: "The game is saved by itself after every change.",
        "A partida gárdase soa despois de cada cambio.";

    NoGames: "There are no saved games.", "Non hai partidas gardadas.";
    GameLine: "Regions: {} · Rivals: {} · {}", "Rexións: {} · Rivais: {} · {}";
    GameOver: "finished", "rematada";
    TurnOf: "turn {}", "quenda {}";
    Open: "Open", "Abrir";
    Delete: "Delete", "Borrar";
    ReallyDelete: "Really delete?", "Borrar de verdade?";
    JustNow: "just now", "agora mesmo";
    MinutesAgo: "{} min ago", "hai {} min";
    HoursAgo: "{} h ago", "hai {} h";
    DaysAgo: "{} days ago", "hai {} días";
    Yesterday: "yesterday", "onte";
    CannotRead: "This game is damaged and cannot be opened.",
        "Esta partida está estragada e non se pode abrir.";
    TooNew: "A newer version of Bromar made this game. Update Bromar to open it.",
        "Esta partida é dunha versión de Bromar máis nova. Actualiza Bromar para abrila.";
    NotSaved: "The game could not be saved. Check that the disk has free space.",
        "Non se puido gardar a partida. Comproba que haxa sitio no disco.";
    Fine: "All right", "De acordo";

    Updates: "Updates", "Actualizacións";
    BySource: "This copy was built from source. Update it with git pull and a new build.",
        "Esta copia compilouse desde o código fonte. Actualízaa con git pull e compilando de novo.";
    NotChecked: "Bromar has not looked for updates yet.",
        "Bromar aínda non buscou actualizacións.";
    LastChecked: "Last checked {}.", "Última comprobación: {}.";
    Checking: "Looking for updates…", "Buscando actualizacións…";
    UpToDate: "Bromar is up to date (checked {}).", "Bromar está ao día (comprobado {}).";
    Available: "Bromar {} is available.", "Xa está dispoñible Bromar {}.";
    NoBuild: "Bromar {} is out, but not for this system yet.",
        "Saíu Bromar {}, pero aínda non para este sistema.";
    Skipped: "Bromar {} is available. You chose to skip it.",
        "Xa está dispoñible Bromar {}. Escolliches saltar esta versión.";
    CheckFailed: "Could not look for updates. {}", "Non se puideron buscar actualizacións. {}";
    NoAnswer: "{} did not answer in time.", "{} non respondeu a tempo.";
    NoWay: "{} could not be reached.", "Non se puido conectar con {}.";
    OddAnswer: "{} gave an unexpected answer.", "{} deu unha resposta inesperada.";
    Fetching: "Downloading Bromar {}… {}", "Descargando Bromar {}… {}";
    Percent: "{} %", "{} %";
    Megabytes: "{} MB", "{} MB";
    Installing: "Installing Bromar {}…", "Instalando Bromar {}…";
    Installed: "Bromar {} is installed. It starts when you close Bromar.",
        "Bromar {} xa está instalado. Ábrese cando peches Bromar.";
    Arrived: "Updated to Bromar {}.", "Bromar actualizouse á versión {}.";
    Changelog: "What is new", "Novidades";
    BrokeOff: "The download of Bromar {} broke off. Check the connection and try again.",
        "Cortouse a descarga de Bromar {}. Mira a conexión e proba outra vez.";
    NotTrusted: "The download of Bromar {} did not pass the safety checks, so it was not installed.",
        "A descarga de Bromar {} non pasou as comprobacións de seguridade, así que non se instalou.";
    DiskFull: "There is no room on the disk for Bromar {}. Make some room and try again.",
        "Non hai sitio no disco para Bromar {}. Fai sitio e proba outra vez.";
    NotInPlace: "Bromar {} could not be put in place. You can download it from its web page.",
        "Non se puido instalar Bromar {}. Podes descargalo da súa páxina web.";
    NoPermission: "Bromar {} was not installed, because Windows was not given permission.",
        "Bromar {} non se instalou porque non se lle deu permiso a Windows.";
    PartWay: "The installer of Bromar {} stopped before the end. You can download it from its web page.",
        "O instalador de Bromar {} parou antes de rematar. Podes descargalo da súa páxina web.";
    UpdateAndRestart: "Update and restart", "Actualizar e reiniciar";
    RestartNow: "Restart now", "Reiniciar agora";
    SkipThis: "Skip this version", "Saltar esta versión";
    StopSkipping: "Stop skipping it", "Deixar de saltala";
    NotNow: "Not now", "Agora non";
    CheckNow: "Check now", "Buscar agora";
    WebPage: "Open its web page", "Abrir a súa páxina web";
    LookAlone: "Look for updates", "Buscar actualizacións";
    Alone: "By itself", "Automaticamente";
    OnlyWhenAsked: "Only when I ask", "Só cando eu o pida";

    LicenceOf: "Licence", "Licenza";
    LicenceTitle: "Enter your licence key", "Escribe a túa clave de licenza";
    Activate: "Activate", "Activar";
    CheckLicence: "Check now", "Comprobar agora";
    HowToGetKey: "How to get a key", "Como conseguir unha clave";
    KeyHelp: "Need a key, or help with yours? Write to {}.",
        "Precisas unha clave, ou axuda coa túa? Escribe a {}.";
    AskForKey: "Bromar needs a licence key. Enter the key you received to start using it.",
        "Bromar precisa unha clave de licenza. Escribe a que recibiches para comezar a xogar.";
    InvalidKey: "That isn't a Bromar licence key. Check it and try again.",
        "Esa non é unha clave de licenza de Bromar. Revísaa e téntao de novo.";
    KeyInUse: "This key is already in use on another computer. To move it to this one, write to {} and ask for it to be freed.",
        "Esta clave xa se está a usar noutro ordenador. Para pasala a este, escribe a {} e pide que a liberen.";
    LicenceRevoked: "This licence was cancelled, or this computer was released from it. Enter a new key, or write to {}.",
        "Esta licenza cancelouse, ou este ordenador deixou de tela. Escribe unha clave nova ou contacta con {}.";
    LicenceEnded: "This licence has ended. To extend it, write to {}.",
        "Esta licenza rematou. Para ampliala, escribe a {}.";
    LicenceEndedOn: "This licence ended on {}. To extend it, write to {}.",
        "Esta licenza rematou o {}. Para ampliala, escribe a {}.";
    LicencesWithdrawn: "Bromar licences can't be used at the moment. Write to {} for help.",
        "Agora mesmo non se poden usar as licenzas de Bromar. Escribe a {} se precisas axuda.";
    LicenceNeedsInternet: "Bromar needs to confirm its licence online. Connect to the internet and press Check now.",
        "Bromar ten que confirmar a súa licenza en liña. Conéctate a internet e preme Comprobar agora.";
    TooManyAttempts: "Too many attempts. Try again in {} min.",
        "Demasiados intentos. Téntao de novo en {} min.";
    LicenceUnreachable: "The licence server can't be reached. Check your internet connection and try again.",
        "Non se pode contactar co servidor de licenzas. Comproba a conexión a internet e téntao de novo.";
    LicenceNotSaved: "The licence couldn't be saved on this computer. Try again; if it keeps failing, write to {}.",
        "Non se puido gardar a licenza neste ordenador. Téntao de novo; se segue fallando, escribe a {}.";
    LicenceNotConfirmed: "The licence couldn't be confirmed: the licence server can't be reached. Check your internet connection and try again.",
        "Non se puido confirmar a licenza: non se pode contactar co servidor de licenzas. Comproba a conexión a internet e téntao de novo.";
    LicenceActive: "Active", "Activa";
    LicenceTest: "Test licence", "Licenza de proba";
    Permanent: "permanent", "permanente";
    EndsOn: "ends on {}", "remata o {}";
    WorksOffline: "Works without internet until {}; it renews itself whenever you're online.",
        "Funciona sen internet ata o {}; renóvase soa cando tes conexión.";
    ConnectBefore: "Connect to the internet before {}, or Bromar will stop until it can confirm its licence.",
        "Conéctate a internet antes do {}, ou Bromar parará ata que poida confirmar a súa licenza.";
    EnterKey: "Enter a key", "Escribir unha clave";
    TrialLeft: "Trial: {} left", "Proba: quedan {}";
    TrialEnding: "{} of trial left. Your game will be saved, and you can go on with a licence key.",
        "Quedan {} de proba. A túa partida gardarase, e poderás seguir cunha clave de licenza.";
    TrialStarting: "Starting the trial…", "Comezando a proba…";
    TrialNotStarted: "Connect to the internet to start the trial, or enter a licence key.",
        "Conéctate a internet para comezar a proba, ou escribe unha clave de licenza.";
    TrialEnded: "The trial is over. Enter a licence key to go on where you were.",
        "A proba rematou. Escribe unha clave de licenza para seguir onde estabas.";
    NoTrialHere: "The trial doesn't work in a virtual machine. Enter a licence key.",
        "A proba non funciona nunha máquina virtual. Escribe unha clave de licenza.";
    TryAgain: "Try again", "Tentar de novo";

    WorldSize: "Regions of the world", "Rexións do mundo";
    WorldHelp: "More regions make a longer game.", "Con máis rexións a partida é máis longa.";
    SkillOf: "How they play", "Como xogan";
    Gentle: "Gentle", "Tranquilos";
    Fair: "Fair", "Normais";
    Fierce: "Fierce", "Feroces";
    GentleHelp: "They leave you alone for the first 15 turns, grow slowly and take few risks.",
        "Déixante en paz as 15 primeiras quendas, medran amodo e arriscan pouco.";
    FairHelp: "They play well and see no more than you do.",
        "Xogan ben e non ven máis ca ti.";
    FierceHelp: "They waste no soldier and turn against whoever is winning.",
        "Non desperdician ningún soldado e van contra quen vai gañando.";
    Clock: "Time for each turn", "Tempo por quenda";
    NoClock: "No limit", "Sen límite";
    Minutes: "{} min", "{} min";
    Seconds: "{} s", "{} s";

    HelpGoalTitle: "The goal", "O obxectivo";
    HelpGoal: "Conquer the world: nobody else may be left, or only allies who hold all of it with you. Rivals with next to nothing left surrender to whoever holds half of the world. For a shorter game, choose half of the world as the goal; two thirds together with your allies then win too.",
        "Conquistar o mundo: que non quede ninguén máis, ou só aliados que o teñan enteiro contigo. Os rivais aos que case non lles queda nada réndense a quen ten medio mundo. Para unha partida máis curta, escolle medio mundo como obxectivo; daquela tamén gañan dous terzos entre ti e os teus aliados.";
    HelpTurnTitle: "Turns", "As quendas";
    HelpTurn: "Everyone gives orders in secret. When you end the turn, all orders happen at the same time: recruits arrive, armies march, they fight, castles are finished, and then food and gold come in.",
        "Todos dan ordes en segredo. Ao rematares a quenda ocorren todas á vez: chegan os recrutas, marchan os exércitos, loitan, remátanse os castelos e logo entran a comida e o ouro.";
    HelpMoveTitle: "Moving", "Os movementos";
    HelpMove: "Soldiers attack the regions next to theirs. Within your own connected land they reach any region in one turn, and arrive after the fights.",
        "Os soldados atacan as rexións veciñas. Dentro da túa terra, se está unida, chegan a calquera rexión nunha quenda, despois dos combates.";
    HelpFightTitle: "Fights", "Os combates";
    HelpFight: "There is no luck: the stronger side wins, and a tie keeps the land. Attack from several sides to be stronger. Land cut off from the rest and without a castle defends worse. Charge beats sortie, flank beats shield wall and siege beats ambush; the other way round you lose strength. Watch what your rivals do: they have habits. Foot soldiers beat riders, riders beat siege engines, and engines beat foot soldiers and bring walls down.",
        "Non hai azar: gaña o lado máis forte, e co empate a terra non cambia de mans. Ataca dende varios lados para ser máis forte. A terra illada do resto e sen castelo defende peor. A carga gáñalle á saída, o flanqueo ao muro de escudos e o asedio á emboscada; ao revés perdes forza. Fíxate no que fan os teus rivais: teñen costumes. A infantería gáñalles aos xinetes, os xinetes ás máquinas de asedio, e estas á infantería, e botan abaixo as murallas.";
    HelpFoodTitle: "Food and gold", "Comida e ouro";
    HelpFoodText: "One food feeds two soldiers each turn. Without food, soldiers go home. Gold pays for recruits and castles. Recruits cannot march in the turn in which they arrive.",
        "Unha de comida mantén dous soldados cada quenda. Sen comida, os soldados vanse. O ouro paga recrutas e castelos. Os recrutas non poden marchar na quenda en que chegan.";
    HelpRealmTitle: "The realm", "O reino";
    HelpRealm: "Food and gold are one store for all your land. Say once how new gold is shared out, and each turn soldiers, farms, mines and castles are ordered by themselves where they are most needed. You can always change it, for the realm or for one region.",
        "A comida e o ouro son un só almacén para toda a túa terra. Di unha vez en que se gasta o ouro novo, e cada quenda encárganse sós os soldados, as granxas, as minas e os castelos onde máis falta fan. Sempre o podes cambiar, para o reino ou para unha rexión.";
    HelpDarkTitle: "The dark", "A escuridade";
    HelpDark: "You see your land, that of your allies and what lies next to either. The rest is dark, and the map does not remember what you saw there. You have to.",
        "Ves a túa terra, a dos teus aliados e o que está ao carón. O resto está ás escuras, e o mapa non lembra o que viches alí. Tes que lembralo ti.";
    HelpPactTitle: "Treaties", "Os tratados";
    HelpPact: "Click a rival to propose one. Every treaty also means peace. Attacking a partner breaks it: everyone hears of it, it costs you gold, and rivals trust you less for the rest of the game.",
        "Preme nun rival para propoñerlle un. Todo tratado é tamén de paz. Se atacas un socio, o tratado rompe: entéranse todos, cústache ouro e os rivais fíanse menos de ti o resto da partida.";
    HelpKeysTitle: "Mouse and keys", "Rato e teclado";
    HelpKeys: "Wheel: closer or farther. Drag or arrows: move the map. Right click: send soldiers. Tab: next region with soldiers. R: the realm. H: food and gold on the map. Ctrl+Z: undo. Enter: end the turn. Esc: menu. F11: window or whole screen.",
        "Roda: achegar ou afastar. Arrastrar ou frechas: mover o mapa. Botón dereito: enviar soldados. Tab: seguinte rexión con soldados. R: o reino. H: comida e ouro no mapa. Ctrl+Z: desfacer. Intro: rematar a quenda. Esc: menú. F11: xanela ou pantalla completa.";

    LookOf: "Look", "Aspecto";
    Painted: "Painted world", "Mundo pintado";
    OldAtlas: "Old atlas", "Atlas antigo";
    WarRoom: "War room", "Sala de guerra";
    SchemeOf: "Light or dark", "Claro ou escuro";
    AsSystem: "As the system", "Coma o sistema";
    Light: "Light", "Claro";
    Dim: "Dark", "Escuro";
    Music: "Music", "Música";
    Effects: "Sounds", "Sons";
    Screen: "Screen", "Pantalla";
    WholeScreen: "Whole screen", "Completa";
    InWindow: "In a window", "Nunha xanela";
    MarchSpeed: "Marching armies", "Marcha dos exércitos";
    Calm: "Calm", "Con calma";
    Fast: "Fast", "Rápida";
    HarvestOnMap: "Food and gold", "Comida e ouro";
    Shown: "On the map", "No mapa";
    Hidden: "Hidden", "Agochados";
    LanguageOf: "Language", "Lingua";

    AboutLine: "Conquer the world with plans, treaties and betrayal.",
        "Conquista o mundo con plans, tratados e traizóns.";
    Version: "Version {}", "Versión {}";
    MadeBy: "Made by {}", "Feito por {}";
    Licence: "PayBack License 2.1", "PayBack License 2.1";
    Source: "Source code", "Código fonte";
    Changes: "What is new", "Novidades";
    Report: "Report a problem", "Avisar dun problema";
    ThirdParty: "Third-party licences", "Licenzas de terceiros";
    NameStory: "Bromar is an invented word, from old Celtic roots for land and great.",
        "Bromar é unha palabra inventada, con raíces celtas antigas que significan terra e grande.";
    MapNote: "Land shapes: Natural Earth.", "Formas da terra: Natural Earth.";

    BoldHint: "Bold: attacks with little to spare.", "Ousado: ataca co xusto.";
    LoyalHint: "Loyal: never breaks a treaty.", "Leal: nunca rompe un tratado.";
    SlyHint: "Sly: likes to deal, and breaks its word when that pays.",
        "Astuto: gústalle negociar, e falta á palabra cando lle convén.";
    CarefulHint: "Careful: defends itself well before it goes further.",
        "Prudente: deféndese ben antes de ir máis lonxe.";

    Growth: "Regions, turn by turn", "Rexións, quenda a quenda";
    LookAtMap: "Look at the map", "Mirar o mapa";

    PickHome: "Pick your home on the map", "Escolle o teu fogar no mapa";
    HomeIs: "Your home: {}", "O teu fogar: {}";
    AnotherPlace: "Another place", "Outro lugar";
    HowMany: "Rivals", "Rivais";
    Begin: "Begin", "Comezar";
    Quit: "Quit", "Saír";
    Intro1: "Everyone gives orders in secret, and then they all happen at once.",
        "Todos dan ordes en segredo e logo ocorren todas á vez.";
    Intro2: "There is no luck: you win by where and how you fight.",
        "Non hai azar: gáñase por onde e como se loita.";
    Intro3: "You see only your land and what lies next to it.",
        "Só ves a túa terra e a que está ao seu carón.";

    Turn: "Turn {}", "Quenda {}";
    Food: "Food", "Comida";
    Gold: "Gold", "Ouro";
    Army: "Soldiers", "Soldados";
    Regions: "Regions", "Rexións";
    VictoryBy: "How to win", "Como se gaña";
    Conquest: "Total conquest", "Conquista total";
    Dominion: "Half of the world", "Medio mundo";
    ConquestHelp: "Until no rival is left, or you and your allies hold the whole world.",
        "Ata que non quede ningún rival, ou ata que o mundo enteiro sexa teu e dos teus aliados.";
    DominionHelp: "A shorter game. Two thirds together with your allies win too.",
        "Unha partida máis curta. Tamén se gaña con dous terzos entre ti e os teus aliados.";
    Sweep: "Attack wherever it is sure", "Atacar onde é seguro";
    EndTurn: "End turn", "Rematar a quenda";
    Marching: "The armies march…", "Os exércitos marchan…";
    Menu: "Menu", "Menú";
    Undo: "Undo", "Desfacer";
    NextRegion: "Next region with soldiers", "Seguinte rexión con soldados";
    TimeLeft: "{} s left", "Quedan {} s";

    Dark: "Terra incognita. You cannot see who is here.",
        "Terra incógnita. Non podes ver quen hai aquí.";
    FreeLand: "Free land", "Terra libre";
    Yours: "Your land", "Terra túa";
    HeldBy: "Held by {}", "En mans de {}";
    Soldiers: "Soldiers: {}", "Soldados: {}";
    Gives: "Every turn:", "Cada quenda:";
    Castle: "Castle: defends like 4 soldiers", "Castelo: defende coma 4 soldados";
    Wild: "Forest and marsh: defends like 1 soldier", "Bosque e lameiro: defende coma 1 soldado";
    Mountains: "Mountains: defend like 2 soldiers", "Montañas: defenden coma 2 soldados";
    PickRegion: "Click one of your regions to give it orders.",
        "Preme nunha das túas rexións para darlle ordes.";
    MarchHint: "To attack, click a region next to it. From several sides you are stronger.",
        "Para atacar, preme nunha rexión veciña. Dende varios lados es máis forte.";
    HowToAttack: "Attack", "Ataque";
    HowToDefend: "Defence", "Defensa";
    Charge: "Charge", "Carga";
    Flank: "Flank", "Flanqueo";
    Siege: "Siege", "Asedio";
    ShieldWall: "Shield wall", "Muro de escudos";
    Ambush: "Ambush", "Emboscada";
    Sortie: "Sortie", "Saída";
    BeatsAndLoses: "Beats: {}. Loses to: {}.", "Gáñalle a: {}. Perde contra: {}.";
    LastDefended: "{} last defended with: {}", "A última defensa de {}: {}";
    LastAttacked: "{} last attacked with: {}", "O último ataque de {}: {}";
    HowFought: "{} against {}", "{} contra {}";
    Landing: "They come over the sea and fight a quarter weaker.",
        "Chegan por mar e loitan cun cuarto menos de forza.";
    CutOff: "No supplies reach this land: it defends much worse.",
        "A esta terra non lle chegan subministracións: defende moito peor.";
    Move: "Move soldiers…", "Mover soldados…";
    MoveHint: "Now click where they should go. They can cross all your connected land in one turn.",
        "Agora preme onde deben ir. Nunha quenda poden cruzar toda a túa terra que estea unida.";
    Recruit: "Recruit", "Recrutar";
    Prices: "Gold for each: foot {}, riders {}, engines {}",
        "Ouro por cada un: infantería {}, xinetes {}, máquinas {}";
    Raise: "Raise", "Recrutar";
    BestKind: "What fits best", "O que mellor cadre";
    Foot: "Foot", "Infantería";
    Riders: "Riders", "Xinetes";
    Engines: "Engines", "Máquinas";
    KindsHelp: "Foot beats riders, riders beat siege engines, engines beat foot and bring walls down.",
        "A infantería gáñalles aos xinetes, os xinetes ás máquinas de asedio, e estas á infantería, e botan abaixo as murallas.";
    BuildCastle: "Build a castle ({} gold)", "Construír un castelo ({} de ouro)";
    CastleOrdered: "Castle ordered. Undo", "Castelo encargado. Desfacer";
    March: "{} → {}", "{} → {}";
    Half: "Half", "Metade";
    All: "All", "Todos";
    CancelMarch: "Cancel", "Cancelar";
    WeTake: "From what you can see, you win with {} left.",
        "Polo que ves, gañas e quédanche {}.";
    TheyHold: "From what you can see, they hold with {} left.",
        "Polo que ves, aguantan e quédanlles {}.";
    WeTakeWith: "From what you can see, you win with {} to {} left.",
        "Polo que ves, gañas e quédanche entre {} e {}.";
    TheyHoldWith: "From what you can see, they hold with {} to {} left.",
        "Polo que ves, aguantan e quédanlles entre {} e {}.";
    Depends: "It depends on how they defend: at best you win with {} left, at worst they hold with {}.",
        "Depende de como defendan: no mellor caso gañas e quédanche {}, no peor aguantan e quédanlles {}.";
    WeHave: "You will have {} there.", "Terás {} alí.";
    MayBetray: "Nobody can see who holds that land. If it is {}, this breaks your treaty and costs {} gold.",
        "Non se ve de quen é esa terra. Se é de {}, isto rompe o voso tratado e custa {} de ouro.";
    WouldBetray: "This breaks your treaty with {}. It costs {} gold, and rivals will trust you less.",
        "Isto rompe o teu tratado con {}. Cústache {} de ouro, e os rivais fiaranse menos de ti.";

    WorkHere: "Work", "Traballo";
    AsRealm: "As the realm", "Coma o reino";
    Both: "Both", "Os dous";
    BuildFarm: "Farm: +{} food ({} gold)", "Granxa: +{} comida ({} ouro)";
    BuildMine: "Mine: +{} gold ({} gold)", "Mina: +{} ouro ({} ouro)";
    FarmOrdered: "Farm ordered. Undo", "Granxa encargada. Desfacer";
    MineOrdered: "Mine ordered. Undo", "Mina encargada. Desfacer";
    HasFarm: "Farm: {} more food every turn", "Granxa: {} máis de comida cada quenda";
    HasMine: "Mine: {} more gold every turn", "Mina: {} máis de ouro cada quenda";
    BringAll: "Bring idle soldiers here", "Traer aquí os soldados parados";
    PlantFlag: "New soldiers gather here", "Xuntar aquí os soldados novos";
    TakeFlag: "Stop gathering here", "Deixar de xuntalos aquí";

    Realm: "The realm", "O reino";
    Close: "Close", "Pechar";
    InStore: "In store", "No almacén";
    FromMarket: "Market", "Mercado";
    ForSoldiers: "New soldiers", "Soldados novos";
    ForCastles: "Castles", "Castelos";
    ForWorks: "Farms and mines", "Granxas e minas";
    ForTreason: "Broken treaties", "Tratados rotos";
    FromLand: "The land gives", "A terra dá";
    FromTreaties: "Treaties", "Tratados";
    ArmyEats: "The army eats", "O exército come";
    NextTurn: "Next turn", "Próxima quenda";
    Hunger: "There will not be enough food, and soldiers will leave. Put more people to work at food, or buy some.",
        "Non vai chegar a comida e marcharán soldados. Pon máis xente a traballar na comida, ou merca algunha.";
    PlanOf: "Where new gold goes", "En que se gasta o ouro novo";
    PlanGrow: "Grow", "Medrar";
    PlanEven: "Balanced", "Equilibrio";
    PlanWar: "War", "Guerra";
    PlanNone: "By hand", "Á man";
    Saved: "{} % is saved.", "Gárdase o {} %.";
    ThisTurn: "This turn: {}", "Nesta quenda: {}";
    OrderedSoldiers: "{} soldiers", "{} soldados";
    OrderedFarm: "farm ({})", "granxa ({})";
    OrderedMine: "mine ({})", "mina ({})";
    OrderedCastle: "castle ({})", "castelo ({})";
    OrderedNothing: "nothing", "nada";
    WorkOf: "What people work at", "En que traballa a xente";
    WorkFitting: "They grow the food the army needs, and make gold with the rest.",
        "Producen a comida que precisa o exército, e ouro co resto.";
    Market: "Market: {} for 1", "Mercado: {} por 1";
    GatherAt: "New soldiers gather here: {}", "Os soldados novos xúntanse aquí: {}";
    GatherInDanger: "New soldiers go where the danger is. To choose the place, click a region of yours.",
        "Os soldados novos van onde hai perigo. Para escoller o lugar, preme nunha rexión túa.";
    IdleSoldiers: "Idle soldiers", "Soldados parados";
    GoForward: "Go to the border", "Van á fronteira";
    StayPut: "Stay", "Quedan";

    Rivals: "Rivals", "Rivais";
    RegionsOf: "Regions: {}", "Rexións: {}";
    PactWith: "With {}: {}", "Con {}: {}";
    Lost: "defeated", "derrotado";
    BrokenPacts: "Treaties broken: {}", "Tratados rotos: {}";
    NoPacts: "You have no treaty.", "Non tedes ningún tratado.";
    Peace: "Peace", "Paz";
    Alliance: "Alliance", "Alianza";
    Trade: "Trade", "Comercio";
    Passage: "Passage", "Paso libre";
    PayTribute: "Pay them {} gold", "Pagarlle {} de ouro";
    AskTribute: "Ask them for {} gold", "Pedirlle {} de ouro";
    TributeOf: "Tribute: {} gold", "Tributo: {} de ouro";
    HelpPeace: "Neither attacks the other for 5 turns.",
        "Ningún ataca o outro durante 5 quendas.";
    HelpAlliance: "8 turns: share sight, help each other defend, and win together.",
        "8 quendas: compartides a vista, axudádesvos a defender e gañades xuntos.";
    HelpTrade: "6 turns: 2 more food and 2 more gold a turn for both.",
        "6 quendas: 2 máis de comida e 2 máis de ouro por quenda para os dous.";
    HelpPassage: "5 turns: armies may cross one region of the other.",
        "5 quendas: os exércitos poden cruzar unha rexión do outro.";
    HelpTribute: "5 turns of peace, paid every turn.", "5 quendas de paz, pagadas cada quenda.";
    TurnsLeft: "{} turns left", "quedan {} quendas";
    LastTurn: "last turn", "última quenda";
    SecretPact: "secret", "en segredo";
    Propose: "Propose a treaty", "Propoñer un tratado";
    AsPublic: "Everyone will know", "Saberano todos";
    AsSecret: "In secret", "En segredo";
    Signed: "“Agreed.”", "«Trato feito.»";
    Distrust: "“You break your word. No.”", "«Ti non cumpres a palabra. Non.»";
    TooStrong: "“You are too strong already. No.”", "«Xa es forte de máis. Non.»";
    NoUse: "“What would I gain? No.”", "«E eu que gaño? Non.»";
    Stranger: "“I hardly know you.”", "«Case non te coñezo.»";
    Prey: "“I would rather have your land.”", "«Prefiro quedar coas túas terras.»";
    Taken: "“I have an ally already.”", "«Xa teño un aliado.»";
    Unthreatened: "“Whom would we fight together?”", "«E contra quen iriamos xuntos?»";
    Unafraid: "“Pay you? What for?”", "«Pagarche? E por que?»";
    LastFoe: "“Then nobody would be left to fight.”", "«Daquela non quedaría con quen loitar.»";
    DistrustHint: "Only a large gain outweighs a broken treaty. Try offering gold.",
        "Só unha boa ganancia pesa máis ca un tratado roto. Proba a ofrecerlle ouro.";
    TooStrongHint: "You hold too much of the world. Until that changes, they only take gold.",
        "Tes demasiado mundo nas mans. Mentres sexa así, só acepta ouro.";
    NoUseHint: "Peace alone gives them nothing. Pay them gold, and they will leave you in peace.",
        "A paz por si soa non lle dá nada. Págalle ouro e deixarate en paz.";
    StrangerHint: "Sign another treaty with them first, such as trade, and ask again.",
        "Asina antes outro tratado, como o de comercio, e volve preguntarlle.";
    PreyHint: "They live next door and hold at least 3 regions more than you. Grow, and ask again.",
        "Vive ao teu carón e ten polo menos 3 rexións máis ca ti. Medra e volve preguntarlle.";
    TakenHint: "Ask again when that alliance has ended.",
        "Volve preguntarlle cando remate esa alianza.";
    UnthreatenedHint: "They only ally when somebody else is 3 regions ahead of you both.",
        "Só se alía cando outro vos leva 3 rexións de vantaxe aos dous.";
    UnafraidHint: "Only a neighbour much smaller than you pays: about 5 regions less.",
        "Só paga un veciño moito máis pequeno ca ti: unhas 5 rexións menos.";
    LastFoeHint: "The world is full, and you are the last one they can still take land from.",
        "O mundo está cheo, e ti es a única persoa á que aínda lle pode quitar terra.";
    Impossible: "That treaty is not possible.", "Ese tratado non é posible.";
    Offers: "{} offers you: {}", "{} ofréceche: {}";
    OffersSecret: "{} offers you in secret: {}", "{} ofréceche en segredo: {}";
    Accept: "Accept", "Aceptar";
    Decline: "Decline", "Rexeitar";

    YouWithin: "you", "ti";
    News: "What happened", "O que pasou";
    Quiet: "A quiet turn.", "Unha quenda tranquila.";
    NewsBetrayed: "{} betrayed {}!", "Traizón! {} contra {}";
    NewsYouTook: "{}: yours, with {} left", "{}: gañaches, quedan {}";
    NewsYouLost: "{}: lost to {}", "{}: perdiches contra {}";
    NewsTook: "{}: taken by {}", "{}: en mans de {}";
    NewsYouHeld: "{}: you held, {} left", "{}: aguantaches, quedan {}";
    NewsHeld: "{}: the attack failed, {} left", "{}: fallou o ataque, quedan {}";
    NewsMet: "Two armies met between {} and {}: {} against {}",
        "Dous exércitos batéronse entre {} e {}: {} contra {}";
    NewsBuilt: "{}: a new castle", "{}: un novo castelo";
    NewsImproved: "{}: the works are done and the land gives more",
        "{}: remataron as obras e a terra dá máis";
    NewsHunger: "No food: {} soldiers left you", "Sen comida: marcháronche {} soldados";
    NewsPactEnded: "{} and {}: the treaty ended ({})", "{} e {}: rematou o tratado ({})";
    NewsSurrendered: "{} surrenders, and all their land goes to {}",
        "{} réndese, e toda a súa terra é agora para {}";
    NewsFallen: "{} has no land left", "{} quedou sen terra";

    YouWin: "You win!", "Gañaches!";
    YouWinWith: "You win, together with {}!", "Gañaches, xunto con {}!";
    YouLose: "You lost your last region.", "Perdiches a túa última rexión.";
    TheyWin: "Victory for {}.", "Vitoria de {}.";
    PlayAgain: "Play again", "Xogar outra vez";
}
