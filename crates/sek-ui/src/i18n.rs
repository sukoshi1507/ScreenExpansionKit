// SPDX-License-Identifier: MIT
//! French and English strings.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    Fr,
    En,
}

impl Lang {
    /// From a locale such as `fr_FR.UTF-8` or `en`; anything unknown gives English.
    pub fn from_code(code: &str) -> Lang {
        if code.to_lowercase().starts_with("fr") {
            Lang::Fr
        } else {
            Lang::En
        }
    }
    pub fn code(self) -> &'static str {
        match self {
            Lang::Fr => "fr",
            Lang::En => "en",
        }
    }
    pub fn next(self) -> Lang {
        match self {
            Lang::Fr => Lang::En,
            Lang::En => Lang::Fr,
        }
    }
    /// Face of the Noto Sans CJK collection; the Latin letters are the same in every face.
    pub fn cjk_face(self) -> u32 {
        0
    }
}

macro_rules! strings {
    ($($name:ident => $fr:expr, $en:expr;)*) => {
        #[derive(Clone, Copy, Debug)]
        pub enum Str { $($name),* }
        pub fn tr(lang: Lang, s: Str) -> &'static str {
            match s { $(Str::$name => match lang { Lang::Fr => $fr, Lang::En => $en }),* }
        }
    };
}

strings! {
    Title => "Écran externe", "External screen";
    Mirror => "Miroir de l'écran", "Screen mirror";
    OnBoot => "Au démarrage", "At startup";
    On => "activé", "on";
    Off => "désactivé", "off";
    Yes => "oui", "yes";
    No => "non", "no";
    Starting => "démarrage…", "starting…";
    Failed => "en échec", "failed";
    Unknown => "inconnu", "unknown";
    NotInstalled => "service non installé", "service not installed";
    PortFree => "Port EXT libre, 5 V coupé", "EXT port free, 5 V off";
    PortBusy => "Le port EXT est utilisé par le miroir", "The EXT port is used by the mirror";
    HintMove => "Haut/Bas", "Up/Down";
    HintChange => "Changer", "Change";
    HintHelp => "Aide", "Help";
    HintQuit => "Quitter", "Quit";
    HintLang => "Langue", "Lang";
    HintBack => "Retour", "Back";
    HintScene => "Scène", "Scene";
    Frees => "Désactiver libère le port EXT et coupe le 5 V.", "Turning off frees the EXT port and cuts 5 V.";
    Panel => "Écran 320×240 · SPI 50 MHz", "320×240 screen · SPI 50 MHz";
    ErrorPrefix => "Erreur", "Error";
    FreePort => "Libérer le port EXT", "Free the EXT port";
    PortFreed => "Port libéré : 5 V coupé", "Port freed: 5 V cut";
    Running => "actif", "running";
    Stopped => "arrêté", "stopped";
}
