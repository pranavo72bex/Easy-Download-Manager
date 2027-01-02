// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Options' rules, for every window: its seven pages (B43) and the settings
//! each puts back with Restore defaults, the lists a person types as words,
//! what OK keeps (only what Options changed, over what is in force now) and
//! what it refuses, with the page to show the reason on. The pages' fields
//! and their layout are each window's.

use edm_shell::settings::Settings;

use crate::i18n::{t, tf};
use crate::Error;

/// The pages of Options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tab {
    /// The General page.
    General,
    /// The File types page.
    FileTypes,
    /// The Save to page.
    SaveTo,
    /// The Downloads page.
    Downloads,
    /// The expert settings, in one page: the connection's and the proxy's.
    Advanced,
    /// The programs beside EDM that find or fetch a link's file.
    Connectors,
    /// The Sign-ins page.
    SiteLogins,
}

/// Every page of Options, with the name it shows.
pub const TABS: [(Tab, &str); 7] = [
    (Tab::General, "General"),
    (Tab::FileTypes, "Browser"),
    (Tab::SaveTo, "Folders"),
    (Tab::Downloads, "Downloads"),
    (Tab::Advanced, "Advanced"),
    (Tab::Connectors, "Connectors"),
    (Tab::SiteLogins, "Sign-ins"),
];

/// Options › General's looks: the setting's word, and what the choice says.
pub const THEMES: [(&str, &str); 5] = [
    ("system", "Auto"),
    ("light", "Light"),
    ("dark", "Dark"),
    ("classic", "Classic"),
    ("amoled_black", "AMOLED Black"),
];

/// Options › Downloads' connection presets (B56): the words, and the count.
pub const CONNECTION_PRESETS: [(&str, u32); 5] = [
    // By the file's size (0): two slices under 20 MB, eight to 200 MB, sixteen to 1 GB, 32
    // past it (the maintainer, 2026-12-14).
    ("Auto", 0),
    ("Slow (2)", 2),
    ("Normal (8)", 8),
    ("Fast (16)", 16),
    ("Maximum (32)", 32),
];

/// The sound languages of Options › Connectors › Video pages: the setting's value (a language tag)
/// and the language's own name, untranslated, as the window's languages are named. The pop-up
/// offers "The video’s own" (an empty value) above them.
pub const SOUND_LANGUAGES: [(&str, &str); 16] = [
    ("en", "English"),
    ("es", "Español"),
    ("fr", "Français"),
    ("de", "Deutsch"),
    ("it", "Italiano"),
    ("pt-BR", "Português (Brasil)"),
    ("pt", "Português"),
    ("ru", "Русский"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("zh", "中文"),
    ("hi", "हिन्दी"),
    ("ar", "العربية"),
    ("tr", "Türkçe"),
    ("pl", "Polski"),
    ("nl", "Nederlands"),
];

/// Where the sound language `value` stands in its pop-up: 0 for the video's
/// own (empty), then each of [`SOUND_LANGUAGES`] in turn; none for a value the list lacks,
/// which the pop-up shows as itself and keeps.
pub fn sound_language_at(value: &str) -> Option<usize> {
    if value.is_empty() {
        return Some(0);
    }
    SOUND_LANGUAGES
        .iter()
        .position(|(tag, _)| *tag == value)
        .map(|i| i + 1)
}

/// The sound language at `index` of its pop-up, as [`sound_language_at`]
/// counts: empty for the video's own; none past the list's end.
pub fn sound_language_of(index: usize) -> Option<&'static str> {
    match index {
        0 => Some(""),
        i => SOUND_LANGUAGES.get(i - 1).map(|(tag, _)| *tag),
    }
}

/// Options › Downloads' "On a metered connection" pop-up: the setting's words,
/// in the pop-up's order.
pub const ON_METERED: [&str; 3] = [
    edm_shell::settings::METERED_GO,
    edm_shell::settings::METERED_ASK,
    edm_shell::settings::METERED_WAIT,
];

/// What the pop-up says for each of [`ON_METERED`], in English.
pub const ON_METERED_WORDS: [&str; 3] = ["Go on", "Ask", "Wait"];

/// Where `on_metered` stands in the pop-up: a word it lacks is read as going on, as the
/// downloads read it.
pub fn on_metered_at(on_metered: &str) -> usize {
    ON_METERED
        .iter()
        .position(|w| *w == on_metered)
        .unwrap_or(0)
}

/// The events a sound file can be chosen for, by the settings' key.
pub const SOUND_EVENTS: [&str; 4] = ["complete", "failed", "queue_started", "queue_done"];

/// What an event is called beside its sound.
pub fn sound_words(event: &str) -> &'static str {
    match event {
        "complete" => t("Download complete"),
        "failed" => t("Download failed"),
        "queue_started" => t("Queue started"),
        _ => t("Queue finished"),
    }
}

/// The settings each tab of Options edits, by the names they are saved under:
/// what its Restore defaults puts back. Sign-ins hold a person's own logins,
/// which are not a default to go back to. Those of videos and torrents are on the Connectors
/// page, and on a phone, which has none, on the pages of downloads.
pub fn tab_settings(tab: Tab) -> Vec<&'static str> {
    let place = |on_a_phone| {
        if cfg!(target_os = "android") {
            on_a_phone
        } else {
            Tab::Connectors
        }
    };
    let moved: [(Tab, &[&str]); 3] = [
        (place(Tab::General), &["ask_panel_downloads"]),
        (
            place(Tab::Downloads),
            &[
                "prefer_h264",
                "remux_ts",
                "sound_language",
                "stream_quality",
                "subtitles",
            ],
        ),
        (
            place(Tab::Advanced),
            &[
                "peer_blocklist",
                "torrent_hide_identity",
                "torrent_no_upnp",
                "torrent_share",
                "torrent_share_minutes",
                "torrent_share_ratio",
                "torrent_upload_limit",
            ],
        ),
    ];
    let own: &[&str] = match tab {
        Tab::General => &[
            "language",
            "theme",
            "start_on_login",
            "check_updates",
            "install_updates",
            "sound_on_complete",
            "sound_on_failure",
            "mica",
            "compact_progress",
            "show_complete",
            "watch_clipboard",
            "ask_caught_downloads",
            "offer_new_link",
            "lock_edm",
            "server_dates",
            "double_click",
            "on_close",
        ],
        Tab::FileTypes => &[
            "catch",
            "click_n_load",
            "computer",
            "from_phone",
            "phone_key",
        ],
        Tab::SaveTo => &[
            "categorize",
            "category_folders",
            "download_dir",
            "parts_dir",
        ],
        Tab::Downloads => &[
            "battery_below",
            "concurrency",
            "connections",
            "connections_auto",
            "data_saver_waits",
            "forget_after_days",
            "keep_after_close",
            "not_roaming",
            "on_complete",
            "on_metered",
            "queue_limits",
            "queue_starts",
            "recheck_hours",
            "start_queue_on_launch",
            "watch_folder",
            "wifi_only",
        ],
        Tab::Advanced => &[
            "attempts",
            "cookies_file",
            "host_limits",
            "proxy",
            "read_timeout",
            "retry_wait",
            "site_rules",
            "speed_limit",
        ],
        Tab::Connectors | Tab::SiteLogins => &[],
    };
    let moved = moved.iter().filter(|(place, _)| *place == tab);
    own.iter()
        .chain(moved.flat_map(|(_, keys)| *keys))
        .copied()
        .collect()
}

/// The settings in force now, with only the settings Options changed taken
/// from its draft: each top-level setting the draft holds differently from
/// when the dialog opened. Whatever else changed meanwhile stands.
pub fn changed_only(
    opened: &Settings,
    draft: &Settings,
    now: &Settings,
) -> Result<Settings, Error> {
    let object = |s: &Settings| match serde_json::to_value(s) {
        Ok(serde_json::Value::Object(map)) => Ok(map),
        _ => Err(Error::from("the settings could not be read to save them")),
    };
    let (opened, draft, mut merged) = (object(opened)?, object(draft)?, object(now)?);
    // A setting at its default may be left out of the save (`skip_serializing_if`): one
    // opened but now absent from the draft was turned back, and is dropped from what is in force.
    for key in opened.keys().filter(|k| !draft.contains_key(*k)) {
        merged.remove(key);
    }
    for (key, value) in draft {
        if opened.get(&key) != Some(&value) {
            merged.insert(key, value);
        }
    }
    serde_json::from_value(serde_json::Value::Object(merged))
        .map_err(|e| Error::from(format!("the settings could not be saved: {e}")))
}

/// The words of a list as typed: split on spaces, commas and semicolons
/// ("xlsx;" was kept as a type), each without a leading dot, in lower case.
pub fn words(text: &str) -> Vec<String> {
    text.split(|c: char| c.is_whitespace() || c == ',' || c == ';')
        .map(|w| w.trim().trim_start_matches('.').to_ascii_lowercase())
        .filter(|w| !w.is_empty())
        .collect()
}

/// Sites as the rules match them, by host name: an address pasted whole,
/// scheme and path and all, was kept as it was and matched nothing.
/// A bare name, or one with a leading dot, is kept.
pub fn sites(words: &[String]) -> Vec<String> {
    words
        .iter()
        .map(|w| {
            let host = if w.contains("://") {
                url::Url::parse(w)
                    .ok()
                    .and_then(|u| u.host_str().map(str::to_string))
            } else {
                // "example.com/path" or "example.com:8080": the name alone.
                w.split(['/', ':']).next().map(str::to_string)
            };
            host.filter(|h| !h.is_empty())
                .unwrap_or_else(|| w.clone())
                .to_ascii_lowercase()
        })
        .collect()
}

/// The lists Options shows as words typed: the file types taken, the sites
/// never taken from, the sites whose links work once, the proxy's bypass
/// list, and a person's own categories (name, file types, sites).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Typed {
    /// File types, separated by spaces.
    pub types: String,
    /// The hosts to skip.
    pub skip: String,
    /// Sites whose links work once.
    pub once: String,
    /// The proxy's bypass list.
    pub bypass: String,
    /// A person's own categories: name, file types, sites.
    pub custom: Vec<[String; 3]>,
}

impl Typed {
    /// The lists of `settings`, as Options shows them.
    pub fn of(settings: &Settings) -> Typed {
        Typed {
            types: settings.browser.catch.extensions.join(" "),
            skip: settings.browser.catch.skip_hosts.join(" "),
            once: settings.browser.catch.once_hosts.join(" "),
            bypass: settings.advanced.proxy.bypass.join(" "),
            custom: settings
                .custom_categories
                .iter()
                .map(|c| [c.name.clone(), c.extensions.join(" "), c.sites.join(" ")])
                .collect(),
        }
    }
}

/// Restore defaults on `tab`: the draft with that page's settings put back
/// to what a new install has. OK keeps them, Cancel leaves everything as it
/// was; the words typed for the lists are read again from what they hold.
pub fn restore_defaults(tab: Tab, draft: &Settings) -> Settings {
    let (Ok(serde_json::Value::Object(mut now)), Ok(serde_json::Value::Object(fresh))) = (
        serde_json::to_value(draft),
        serde_json::to_value(Settings::default()),
    ) else {
        return draft.clone();
    };
    for key in tab_settings(tab) {
        match fresh.get(key) {
            Some(value) => now.insert(key.to_string(), value.clone()),
            // Some are saved only while they are on.
            None => now.remove(key),
        };
    }
    serde_json::from_value(serde_json::Value::Object(now)).unwrap_or_else(|_| draft.clone())
}

/// Why OK kept nothing, and the page to say it on.
#[derive(Debug, Clone, PartialEq)]
pub struct Refused {
    /// What is wrong, in the language in force.
    pub says: String,
    /// The page that holds what is wrong; `None` where it is on no page
    /// (the settings could not be written), and the page stays as it is.
    pub tab: Option<Tab>,
    /// Advanced is to open at its proxy section.
    pub to_proxy: bool,
}

/// The draft with the lists typed read into it.
pub fn as_typed(draft: &Settings, typed: &Typed) -> Settings {
    let mut wanted = draft.clone();
    wanted.browser.catch.extensions = words(&typed.types);
    wanted.browser.catch.skip_hosts = sites(&words(&typed.skip));
    wanted.browser.catch.once_hosts = sites(&words(&typed.once));
    wanted.advanced.proxy.bypass = words(&typed.bypass);
    // A sign-in's host as the rules read it: an address pasted whole
    // matched nothing.
    for login in &mut wanted.site_logins {
        if let Some(host) = sites(&[login.host.trim().to_string()]).pop() {
            login.host = host;
        }
    }
    wanted.custom_categories = typed
        .custom
        .iter()
        .filter(|[name, ..]| !name.trim().is_empty())
        .map(|[name, types, only]| edm_core::Custom {
            name: name.trim().to_string(),
            extensions: words(types),
            sites: sites(&words(only)),
        })
        .collect();
    wanted
}

/// OK: the draft with the lists typed read into it, held to the rules, and
/// only what Options changed taken over what is in force `now`. Refused
/// where a proxy is on with nowhere to connect to, or a category made or
/// renamed here cannot be a folder on every computer.
pub fn ok(
    opened: &Settings,
    draft: &Settings,
    typed: &Typed,
    now: &Settings,
) -> Result<Settings, Refused> {
    let wanted = as_typed(draft, typed);
    // A proxy turned on with nowhere to connect to was taken, and every
    // download then went out directly without a word.
    if let Some(says) = proxy_refused(&wanted.advanced.proxy) {
        return Err(Refused {
            says,
            tab: Some(Tab::Advanced),
            to_proxy: true,
        });
    }
    // A category's name is its folder: one that is not one folder would be
    // saved and then sort nothing, without a word. Only those this edit made
    // or renamed: one an older EDM saved is left out as the settings load,
    // and must not fail every OK after. Held to every computer's rules,
    // since settings travel. The built-in kinds' folders likewise, where
    // this edit renamed one; empty leaves that kind unsorted.
    let new_custom = wanted
        .custom_categories
        .iter()
        .map(|c| c.name.clone())
        .filter(|name| !opened.custom_categories.iter().any(|o| o.name == *name));
    let renamed_kinds = wanted
        .folders
        .category_folders
        .iter()
        .enumerate()
        .filter(|(i, name)| {
            !name.trim().is_empty()
                && opened.folders.category_folders.get(*i).map(|o| o.trim()) != Some(name.trim())
        })
        .map(|(_, name)| name.trim().to_string());
    if let Some(bad) = new_custom
        .chain(renamed_kinds)
        .find(|name| edm_core::portable_folder(name).is_err())
    {
        return Err(Refused {
            says: tf(
                "“{}” can’t be a category, because its name is also its folder’s. Leave out / \\ : * ? \" < > |, names like CON, and a dot or space at the end.",
                &[&bad],
            ),
            tab: Some(Tab::SaveTo),
            to_proxy: false,
        });
    }
    changed_only(opened, &wanted, now).map_err(|says| Refused {
        says: says.into(),
        tab: None,
        to_proxy: false,
    })
}

/// Why a proxy that is on cannot be used as it is set, or `None`.
fn proxy_refused(p: &edm_core::Proxy) -> Option<String> {
    use edm_core::ProxyKind as Kind;
    if !p.enabled || p.kind == Kind::System {
        return None;
    }
    let host = p.host.trim();
    if host.is_empty() {
        Some(t("Enter the proxy’s host, or untick “Connect through a proxy”.").to_string())
    } else if host.contains("://")
        || host
            .chars()
            .any(|c| c.is_whitespace() || "/@?#".contains(c))
    {
        Some(tf(
            "“{}” isn’t a valid proxy host. Enter a name like proxy.example.com; the port goes in its own field.",
            &[&host],
        ))
    } else if p.port == 0 {
        Some(t("A proxy needs a port from 1 to 65535.").to_string())
    } else {
        None
    }
}

/// A proxy kind's port where the port was the last kind's usual one: SOCKS5
/// kept 8080. A port typed in stays.
pub fn port_for_kind(was: edm_core::ProxyKind, now: edm_core::ProxyKind, port: u16) -> u16 {
    use edm_core::ProxyKind as Kind;
    let usual = |k: Kind| match k {
        Kind::Socks4 | Kind::Socks5 => Some(1080),
        Kind::Http | Kind::Https => Some(8080),
        Kind::System => None,
    };
    if usual(was).is_some_and(|usual| usual == port) || port == 0 {
        usual(now).unwrap_or(port)
    } else {
        port
    }
}

#[cfg(test)]
mod tests;
