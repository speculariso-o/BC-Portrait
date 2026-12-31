//! UI strings for the tray and both windows, in the OS language.

use serde::Serialize;
use std::sync::OnceLock;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Strings {
    /// BCP 47 tag for `<html lang>`.
    pub lang: &'static str,
    // Tray
    pub top: &'static str,
    pub bottom: &'static str,
    pub through: &'static str,
    pub toggle: &'static str,
    pub open_settings: &'static str,
    pub quit: &'static str,
    // Errors, followed by the address and the OS error
    pub listen_failed: &'static str,
    pub bad_addr: &'static str,
    // Windows
    pub waiting: &'static str,
    pub settings: &'static str,
    pub info: &'static str,
    pub addr_label: &'static str,
    pub save: &'static str,
    pub version: &'static str,
    pub listen_addr: &'static str,
    pub listening: &'static str,
    pub tabs: &'static str,
    pub last_frame: &'static str,
    pub no_frame: &'static str,
}

static EN: Strings = Strings {
    lang: "en",
    top: "Always on top",
    bottom: "Always on bottom",
    through: "Click-through",
    toggle: "Show/Hide",
    open_settings: "Settings / Info…",
    quit: "Quit",
    listen_failed: "Listening failed",
    bad_addr: "Invalid address",
    waiting: "Waiting for the game…",
    settings: "Settings",
    info: "Info",
    addr_label: "Listen address (host:port)",
    save: "Save and restart",
    version: "Version",
    listen_addr: "Listen address",
    listening: "listening",
    tabs: "Connected tabs",
    last_frame: "Last frame",
    no_frame: "None yet",
};

static ZH_TW: Strings = Strings {
    lang: "zh-TW",
    top: "置頂",
    bottom: "置底",
    through: "滑鼠穿透",
    toggle: "顯示/隱藏",
    open_settings: "設定／資訊…",
    quit: "結束",
    listen_failed: "監聽失敗",
    bad_addr: "無效的位址",
    waiting: "等待遊戲連線…",
    settings: "設定",
    info: "資訊",
    addr_label: "監聽位址 (host:port)",
    save: "儲存並重啟",
    version: "版本",
    listen_addr: "監聽位址",
    listening: "監聽中",
    tabs: "已連線分頁",
    last_frame: "最後收到畫面",
    no_frame: "尚未收到",
};

static ZH_CN: Strings = Strings {
    lang: "zh-CN",
    top: "置顶",
    bottom: "置底",
    through: "鼠标穿透",
    toggle: "显示/隐藏",
    open_settings: "设置／信息…",
    quit: "退出",
    listen_failed: "监听失败",
    bad_addr: "无效的地址",
    waiting: "等待游戏连接…",
    settings: "设置",
    info: "信息",
    addr_label: "监听地址 (host:port)",
    save: "保存并重启",
    version: "版本",
    listen_addr: "监听地址",
    listening: "监听中",
    tabs: "已连接标签页",
    last_frame: "最后收到画面",
    no_frame: "尚未收到",
};

static FR: Strings = Strings {
    lang: "fr",
    top: "Toujours au premier plan",
    bottom: "Toujours à l'arrière-plan",
    through: "Ignorer les clics",
    toggle: "Afficher/Masquer",
    open_settings: "Réglages / Infos…",
    quit: "Quitter",
    listen_failed: "Échec de l'écoute",
    bad_addr: "Adresse invalide",
    waiting: "En attente du jeu…",
    settings: "Réglages",
    info: "Infos",
    addr_label: "Adresse d'écoute (host:port)",
    save: "Enregistrer et redémarrer",
    version: "Version",
    listen_addr: "Adresse d'écoute",
    listening: "à l'écoute",
    tabs: "Onglets connectés",
    last_frame: "Dernière image",
    no_frame: "Aucune pour l'instant",
};

static RU: Strings = Strings {
    lang: "ru",
    top: "Поверх всех окон",
    bottom: "Позади всех окон",
    through: "Пропускать клики",
    toggle: "Показать/скрыть",
    open_settings: "Настройки / Сведения…",
    quit: "Выход",
    listen_failed: "Ошибка прослушивания",
    bad_addr: "Недопустимый адрес",
    waiting: "Ожидание игры…",
    settings: "Настройки",
    info: "Сведения",
    addr_label: "Адрес прослушивания (host:port)",
    save: "Сохранить и перезапустить",
    version: "Версия",
    listen_addr: "Адрес прослушивания",
    listening: "прослушивается",
    tabs: "Подключено вкладок",
    last_frame: "Последний кадр",
    no_frame: "Пока нет",
};

/// Strings for the OS language, detected once per run.
pub fn t() -> &'static Strings {
    static CURRENT: OnceLock<&Strings> = OnceLock::new();
    CURRENT.get_or_init(|| pick(sys_locale::get_locales()))
}

/// The first of the user's preferred locales that we have, else English.
fn pick(locales: impl IntoIterator<Item = String>) -> &'static Strings {
    locales.into_iter().find_map(|l| strings_for(&l)).unwrap_or(&EN)
}

/// Accepts BCP 47 ("zh-Hant-TW") and POSIX ("zh_TW.UTF-8") locales.
fn strings_for(locale: &str) -> Option<&'static Strings> {
    let locale = locale.to_ascii_lowercase();
    let mut subtags = locale.split(|c: char| !c.is_ascii_alphanumeric());
    match subtags.next()? {
        "en" => Some(&EN),
        "fr" => Some(&FR),
        "ru" => Some(&RU),
        // The script or region, whichever comes first, decides: zh-Hans-HK is Simplified.
        "zh" => Some(match subtags.next() {
            Some("hant" | "tw" | "hk" | "mo") => &ZH_TW,
            _ => &ZH_CN,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_first_supported_locale() {
        let lang = |locales: &[&str]| pick(locales.iter().map(|l| l.to_string())).lang;
        assert_eq!(lang(&["en-TW", "zh-Hant-TW"]), "en");
        assert_eq!(lang(&["ja-JP", "fr-CA", "en-US"]), "fr");
        assert_eq!(lang(&["ru_RU.UTF-8"]), "ru");
        assert_eq!(lang(&["zh-Hant-HK"]), "zh-TW");
        assert_eq!(lang(&["zh-TW"]), "zh-TW");
        assert_eq!(lang(&["zh-Hans-HK"]), "zh-CN");
        assert_eq!(lang(&["zh-CN"]), "zh-CN");
        assert_eq!(lang(&["zh"]), "zh-CN");
        assert_eq!(lang(&["ja-JP"]), "en");
        assert_eq!(lang(&[]), "en");
    }
}
