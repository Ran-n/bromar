/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:47.791361
+ Revised: 	2026/12/27 21:30:47.791361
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
    PickHome: "Pick your home on the map", "Escolle o teu fogar no mapa";
    HomeIs: "Your home: {}", "O teu fogar: {}";
    HowMany: "Rivals", "Rivais";
    Begin: "Begin", "Comezar";
    Quit: "Quit", "Saír";
    Intro1: "Everyone gives orders in secret, and then they all happen at once.",
        "Todos dan ordes en segredo e logo ocorren todas á vez.";
    Intro2: "There is no luck: one soldier cancels one soldier.",
        "Non hai sorte: cada soldado anula outro soldado.";
    Intro3: "You see only your land and what lies next to it.",
        "Só ves a túa terra e a que está ao seu carón.";

    Turn: "Turn {}", "Quenda {}";
    Food: "Food", "Comida";
    Gold: "Gold", "Ouro";
    Army: "Soldiers", "Soldados";
    Regions: "Regions", "Rexións";
    Goal: "Hold {} regions to win, or {} together with your allies.",
        "Para gañar cómpren {} rexións, ou {} entre ti e os teus aliados.";
    EndTurn: "End turn", "Rematar a quenda";
    Marching: "The armies march…", "Os exércitos marchan…";
    Leave: "Leave the game", "Deixar a partida";
    ReallyLeave: "Really leave? It is not saved", "Deixar de verdade? Non se garda";

    Dark: "Terra incognita. You cannot see who is here.",
        "Terra incógnita. Non podes ver quen hai aquí.";
    FreeLand: "Free land", "Terra libre";
    Yours: "Your land", "Terra túa";
    HeldBy: "Held by {}", "En mans de {}";
    Soldiers: "Soldiers: {}", "Soldados: {}";
    Gives: "Every turn: {} food, {} gold", "Cada quenda: {} de comida, {} de ouro";
    Castle: "Castle: defends like 4 soldiers", "Castelo: defende coma 4 soldados";
    Wild: "Forest and marsh: defends like 1 soldier", "Bosque e lameiro: defende coma 1 soldado";
    Mountains: "Mountains: defend like 2 soldiers", "Montañas: defenden coma 2 soldados";
    PickRegion: "Click one of your regions to give it orders.",
        "Preme nunha das túas rexións para darlle ordes.";
    MarchHint: "To attack, click a region next to it.",
        "Para atacar, preme nunha rexión veciña.";
    Move: "Move soldiers…", "Mover soldados…";
    MoveHint: "Now click where they should go.", "Agora preme onde deben ir.";
    Recruit: "Recruit ({} gold each)", "Recrutar ({} de ouro cada un)";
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
    WeHave: "You will have {} there.", "Terás {} alí.";
    WouldBetray: "This breaks your treaty with {}. It costs {} gold, and rivals will trust you less.",
        "Isto rompe o teu tratado con {}. Cústache {} de ouro, e os rivais fiaranse menos de ti.";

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
    SecretPact: "secret", "segredo";
    Propose: "Propose a treaty", "Propoñer un tratado";
    AsPublic: "Everyone will know", "Saberano todos";
    AsSecret: "In secret", "En segredo";
    Signed: "“Agreed.”", "«Trato feito.»";
    Distrust: "“You break your word. No.”", "«Ti non cumpres a palabra. Non.»";
    TooStrong: "“You are too strong already. No.”", "«Xa es forte de máis. Non.»";
    NoUse: "“What would I gain? No.”", "«E eu que gaño? Non.»";
    Impossible: "That treaty is not possible.", "Ese tratado non é posible.";
    Offers: "{} offers you: {}", "{} ofréceche: {}";
    OffersSecret: "{} offers you in secret: {}", "{} ofréceche en segredo: {}";
    Accept: "Accept", "Aceptar";
    Decline: "Decline", "Rexeitar";

    YouWithin: "you", "ti";
    News: "What happened", "O que pasou";
    Quiet: "A quiet turn.", "Unha quenda tranquila.";
    NewsBetrayed: "{} betrayed {}!", "Traizón! {} contra {}";
    NewsYouTook: "{}: yours, with {} left", "{}: é túa, quedan {}";
    NewsYouLost: "{}: lost to {}", "{}: perdida ante {}";
    NewsTook: "{}: taken by {}", "{}: tomada por {}";
    NewsYouHeld: "{}: you held, {} left", "{}: aguantaches, quedan {}";
    NewsHeld: "{}: the attack failed, {} left", "{}: fallou o ataque, quedan {}";
    NewsMet: "Two armies met between {} and {}: {} against {}",
        "Dous exércitos batéronse entre {} e {}: {} contra {}";
    NewsBuilt: "{}: a new castle", "{}: un novo castelo";
    NewsHunger: "No food: {} soldiers left you", "Sen comida: marcháronche {} soldados";
    NewsPactEnded: "Treaty ended, {} and {}: {}", "Remata o tratado, {} e {}: {}";
    NewsFallen: "{} has no land left", "{} quedou sen terra";

    YouWin: "You win!", "Gañaches!";
    YouWinWith: "You win, together with {}!", "Gañaches, xunto con {}!";
    YouLose: "You lost your last region.", "Perdiches a túa última rexión.";
    TheyWin: "{} wins.", "Gaña {}.";
    PlayAgain: "Play again", "Xogar outra vez";
}
