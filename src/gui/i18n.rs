use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub enum Language {
    #[serde(rename = "pt")]
    Portuguese,
    #[serde(rename = "en")]
    English,
    #[serde(rename = "zh-CN")]
    SimplifiedChinese,
}

impl Language {
    pub const ALL: [Self; 3] = [Self::Portuguese, Self::English, Self::SimplifiedChinese];

    pub fn name(self) -> &'static str {
        match self {
            Self::Portuguese => "Português",
            Self::English => "English",
            Self::SimplifiedChinese => "简体中文",
        }
    }

    pub fn from_locale(locale: &str) -> Self {
        let locale = locale
            .split(['.', ':', '@'])
            .next()
            .unwrap_or_default()
            .replace('_', "-")
            .to_ascii_lowercase();
        match locale.split('-').next() {
            Some("pt") => Self::Portuguese,
            Some("zh")
                if !locale
                    .split('-')
                    .any(|part| matches!(part, "hant" | "tw" | "hk" | "mo")) =>
            {
                Self::SimplifiedChinese
            }
            _ => Self::English,
        }
    }
}

static LANGUAGE: OnceLock<Language> = OnceLock::new();

pub fn init(language: Language) {
    LANGUAGE
        .set(language)
        .expect("language already initialized");
}

pub(super) fn language() -> Language {
    LANGUAGE.get().copied().unwrap_or(Language::Portuguese)
}

pub fn t(pt: &'static str, en: &'static str, zh: &'static str) -> &'static str {
    match language() {
        Language::Portuguese => pt,
        Language::English => en,
        Language::SimplifiedChinese => zh,
    }
}

macro_rules! tf {
    ($pt:literal, $en:literal, $zh:literal $(, $arg:expr)* $(,)?) => {
        match $crate::i18n::language() {
            $crate::i18n::Language::Portuguese => format!($pt $(, $arg)*),
            $crate::i18n::Language::English => format!($en $(, $arg)*),
            $crate::i18n::Language::SimplifiedChinese => format!($zh $(, $arg)*),
        }
    };
}
pub(super) use tf;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translations_keep_values_and_format_arguments() {
        if std::env::var_os("F87_TEST_I18N_CHINESE").is_some() {
            init(Language::SimplifiedChinese);
            assert_eq!(t("Tecla", "Key", "按键"), "按键");
            let number = 3;
            assert_eq!(
                tf!("Camada {number}", "Layer {number}", "第 {number} 层"),
                "第 3 层"
            );
            assert_eq!(tf!("Tecla {}", "Key {}", "{} 键", "A"), "A 键");
            assert_eq!(crate::assignments::describe([0; 4]), "已禁用");
            assert!(
                crate::session::error_status("Permission denied")
                    .0
                    .starts_with("没有访问")
            );
        } else if std::env::var_os("F87_TEST_I18N_ENGLISH").is_some() {
            init(Language::English);
            assert_eq!(t("Tecla", "Key", "按键"), "Key");
            let number = 3;
            assert_eq!(
                tf!("Camada {number}", "Layer {number}", "第 {number} 层"),
                "Layer 3"
            );
            assert_eq!(tf!("Tecla {}", "Key {}", "{} 键", "A"), "Key A");
            assert_eq!(crate::assignments::describe([0; 4]), "Disabled");
            assert_eq!(crate::assignments::describe([2, 0, 0, 0xe2]), "Mute");
            assert!(
                crate::session::error_status("Permission denied")
                    .0
                    .starts_with("No permission")
            );
        } else {
            assert_eq!(t("Tecla", "Key", "按键"), "Tecla");
            assert_eq!(tf!("Tecla {}", "Key {}", "{} 键", "A"), "Tecla A");
            // Each language gets its own process; concurrent tests keep the default Portuguese UI.
            for lang in ["F87_TEST_I18N_ENGLISH", "F87_TEST_I18N_CHINESE"] {
                let status = std::process::Command::new(std::env::current_exe().unwrap())
                    .args([
                        "--exact",
                        "i18n::tests::translations_keep_values_and_format_arguments",
                    ])
                    .env(lang, "1")
                    .status()
                    .unwrap();
                assert!(status.success());
            }
        }
    }
}
