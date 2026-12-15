// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! How Download details opens (`open_now`): the row begun at once and the
//! server asked before the window is made, what is done once it is, and
//! what a window that will not open leaves to undo.

use super::*;

/// Begun at once while it asks, where Options says so, before the window
/// is made: its first request then does not wait for a new window (its
/// Direct3D or Metal surface, its fields) to be drawn.
pub(super) fn begun_early(
    backend: &Backend,
    settings: &Settings,
    urls: &[String],
    first: &str,
    handed: &Handed,
) -> Option<Id> {
    let form = Form {
        quality: handed.quality.clone(),
        post: handed.post.clone(),
        ..Form::default()
    };
    let video_page = urls.len() == 1 && edm_core::videopage::provider::is_page(first);
    file_info::begins_early(settings, urls, &form, video_page)
        .then(|| {
            backend
                .add_with(
                    first,
                    edm_core::AddOptions {
                        referrer: handed.referrer.clone(),
                        title_hint: Some(handed.title.clone()).filter(|t| !t.trim().is_empty()),
                        cookies: handed.cookies.clone(),
                        cookies_once: handed.cookies_once,
                        headers: handed.headers.clone(),
                        keep_no_record: handed.keep_no_record,
                        ..edm_core::AddOptions::default()
                    },
                )
                .ok()
        })
        .flatten()
}

/// Once the dialog is made: Start now given the keyboard, the server's
/// answer heard, a video's qualities asked, the ZIP's files drawn as they
/// are read, and the list read again where a row was begun early.
pub(super) fn first_moves(
    details: &Entity<Details>,
    view: &WeakEntity<Downloads>,
    told: Option<async_channel::Receiver<Probed>>,
    early: Option<Id>,
    window: &mut Window,
    cx: &mut App,
) {
    // Start now has the keyboard.
    details.update(cx, |d, cx| window.focus(&d.focus, cx));
    hear_server(details, told, window, cx);
    // A YouTube video's qualities are asked at once, from its own
    // data; a page's once the server says it is one.
    details.update(cx, |d, cx| d.ask_choices(window, cx));
    if early.is_some() {
        let _ = view.update(cx, |v, cx| {
            v.read();
            cx.notify();
        });
    }
}

/// As Cancel ends it: the row begun for it goes, and the next
/// hand-off is not held back behind one that is never asked.
pub(super) fn never_opened(
    early: Option<Id>,
    gone_with: &Backend,
    gone_view: &WeakEntity<Downloads>,
    was_handed: bool,
    cx: &mut App,
) {
    if let Some(id) = early {
        gone_with.remove_later(id);
    }
    let _ = gone_view.update(cx, |view, cx| {
        if was_handed {
            view.handed_closed();
        }
        view.read();
        cx.notify();
    });
}

/// The server asked what it calls the file and how big it is, once, as the
/// dialog opens (not a torrent's: what the server says of a .torrent is the
/// metainfo's few kilobytes and its file name). Asked before the dialog's
/// window is made, so the request is not held up by it; `None` where there
/// is nothing to ask, which is known at once.
pub(super) fn ask_server(
    backend: &Backend,
    url: &str,
    count: usize,
    remux: bool,
    handed: &Handed,
) -> Option<async_channel::Receiver<Probed>> {
    let web = url.starts_with("http://") || url.starts_with("https://");
    if count != 1 || !web || edm_core::is_torrent(url) {
        return None;
    }
    let (tell, told) = async_channel::bounded(1);
    // A typed address tries its https:// form first; one a browser handed over
    // is the browser's, as it was sent.
    let probe = if handed.handed {
        edm_shell::app::lookups::probe_later
    } else {
        edm_shell::app::lookups::probe_upgrading
    };
    probe(
        backend,
        url.to_string(),
        handed.referrer.clone(),
        handed.sign_in(&backend.settings(), url),
        remux,
        move |found| {
            let _ = tell.try_send(found);
        },
    );
    Some(told)
}

/// The dialog told what the server answered (`ask_server`), when it does;
/// at once where nothing was asked.
fn hear_server(
    details: &Entity<Details>,
    told: Option<async_channel::Receiver<Probed>>,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(told) = told else {
        details.update(cx, |d, cx| d.probed(Probed::default(), window, cx));
        return;
    };
    let details = details.downgrade();
    window
        .spawn(cx, async move |cx| {
            if let Ok(found) = told.recv().await {
                let _ = details.update_in(cx, |d, window, cx| d.probed(found, window, cx));
            }
        })
        .detach();
}

/// Opens Download details for `urls` typed in Add URL (several: a batch,
/// in one).
pub fn open(view: WeakEntity<Downloads>, urls: Vec<String>, cx: &mut App) {
    // After the update that asked: the main window's view is read.
    cx.defer(move |cx| open_now(view, urls, Handed::default(), None, cx));
}

/// Opens Download details for a download the browser handed over, with
/// what the browser sent: the page, the sign-in, the quality picked in its
/// panel and its "Part" line, the browser's name.
pub fn open_handed(view: WeakEntity<Downloads>, request: edm_shell::host::Request, cx: &mut App) {
    // The form for the address it was sent to, before that is moved below.
    let post = edm_shell::shell::posted(&request.url, request.post.as_ref());
    let handed = Handed {
        handed: true,
        referrer: request.referrer,
        title: request.title,
        quality: request.quality,
        sound: request.sound,
        label: request.label,
        cookies: request.cookies,
        cookies_once: request.cookies_once,
        headers: request.headers,
        post,
        browser: request.browser,
        caught: request.caught,
        keep_no_record: request.keep_no_record,
    };
    // The panel's "Part" line: the dialog opens with the part on.
    let part = (!(request.from.is_empty() && request.to.is_empty())).then(|| {
        let from = if request.from.is_empty() && !request.to.is_empty() {
            "0:00".to_string()
        } else {
            request.from
        };
        (from, request.to, request.save_name.unwrap_or_default())
    });
    let urls = vec![request.url];
    cx.defer(move |cx| open_now(view, urls, handed, part, cx));
}

fn open_now(
    view: WeakEntity<Downloads>,
    urls: Vec<String>,
    handed: Handed,
    part: Option<(String, String, String)>,
    cx: &mut App,
) {
    let Some(downloads) = view.upgrade() else {
        return;
    };
    let backend = downloads.read(cx).backend.clone();
    let settings = backend.settings();
    let queues = backend.queues();
    let first = urls.first().cloned().unwrap_or_default();
    let early = opening::begun_early(&backend, &settings, &urls, &first, &handed);
    // What a window that will not open leaves to undo.
    let (gone_with, gone_view, was_handed) = (backend.clone(), view.clone(), handed.handed);
    // What the server calls the file and how big it is, asked now too,
    // before the window is made; the dialog hears the answer once it is.
    let remux = settings.downloads.remux_ts;
    let told = opening::ask_server(&backend, &first, urls.len(), remux, &handed);
    let urls_len = urls.len();
    // A card over EDM's window on a computer (the design spec, gaps row D15); a phone's own
    // screen, drawn as a sheet, there.
    let built = move |drawn_in: Option<Screen>, window: &mut Window, cx: &mut App| {
        build(
            view.clone(),
            backend,
            settings,
            queues,
            urls,
            handed,
            part,
            early,
            told,
            drawn_in,
            window,
            cx,
        )
    };
    if !crate::platform::ON_A_PHONE {
        crate::window::overlay::open_card(
            gone_view,
            t("Download details").into(),
            super::DETAILS_CARD,
            cx,
            move |screen, window, cx| built(Some(screen), window, cx),
        );
        let _ = (gone_with, was_handed);
        return;
    }
    let height = if urls_len == 1 { 360.0 } else { 300.0 };
    let bounds = Bounds::centered(None, size(px(600.0), px(height)), cx);
    let opened = crate::window::screen::open_window(
        cx,
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some(t("Download details").into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        move |window, cx| {
            let details = built(None, window, cx);
            crate::widgets::native::close_is_cancel(&details, window, cx);
            cx.new(|cx| gpui_component::Root::new(details, window, cx))
        },
    );
    if let Err(e) = opened {
        edm_core::note!(error, "edm-gpui: Download details could not be opened: {e}");
        opening::never_opened(early, &gone_with, &gone_view, was_handed, cx);
    }
}

/// Download details' view and its fields; `drawn_in` where it is a card over EDM's window,
/// whose words it then records as its own.
#[allow(clippy::too_many_arguments)]
fn build(
    view: WeakEntity<Downloads>,
    backend: edm_shell::app::backend::Backend,
    settings: edm_shell::settings::Settings,
    queues: Vec<String>,
    urls: Vec<String>,
    handed: Handed,
    part: Option<(String, String, String)>,
    early: Option<edm_core::Id>,
    told: Option<async_channel::Receiver<Probed>>,
    drawn_in: Option<Screen>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Details> {
    let remux = settings.downloads.remux_ts;
    let first = urls.first().cloned().unwrap_or_default();
    let hint = file_info::default_folder_words(&settings);
    let titled = handed.quality.is_some();
    let folder = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
    let name = cx.new(|cx| {
        InputState::new(window, cx).placeholder(file_info::name_hint(&first, titled, remux))
    });
    let note = cx.new(|cx| InputState::new(window, cx));
    let part_from = cx.new(|cx| InputState::new(window, cx).placeholder(t("m:ss")));
    let part_to = cx.new(|cx| InputState::new(window, cx).placeholder(t("m:ss")));
    let mut part_on = false;
    if let Some((from, to, save_name)) = &part {
        part_on = true;
        part_from.update(cx, |f, cx| f.set_value(from.clone(), window, cx));
        part_to.update(cx, |f, cx| f.set_value(to.clone(), window, cx));
        if !save_name.is_empty() {
            name.update(cx, |n, cx| n.set_value(save_name.clone(), window, cx));
        }
    }
    let in_window = drawn_in.is_some();
    let screen = drawn_in.unwrap_or_default();
    if !in_window {
        Screens::register(window.window_handle(), screen.clone(), true, cx);
    }
    let details =
        cx.new(|cx| {
            let focus = cx.focus_handle();
            // Return in a field is Start now; what is typed is weighed
            // again (the name's clash).
            for input in [&folder, &name, &note, &part_from, &part_to] {
                cx.subscribe_in(input, window, |this: &mut Details, _, event, window, cx| {
                    match event {
                        InputEvent::PressEnter { .. } => this.add(false, window, cx),
                        InputEvent::Change => {
                            this.offer_folder(window, cx);
                            cx.notify();
                        }
                        _ => {}
                    }
                })
                .detach();
            }
            Details {
                view: view.clone(),
                backend: backend.clone(),
                settings: settings.clone(),
                urls: urls.clone(),
                quality: handed.quality.clone(),
                label: handed.label.clone(),
                handed: handed.clone(),
                folder: folder.clone(),
                name: name.clone(),
                note,
                part_from,
                part_to,
                probed: None,
                free: None,
                folder_offered: false,
                always_here: false,
                queue: edm_core::MAIN_QUEUE.into(),
                queues,
                delete_after: None,
                unpack: false,
                slices: 0,
                in_window,
                replace: false,
                more: false,
                keep_no_record: handed.keep_no_record,
                choices: None,
                choices_asked: false,
                preview: None,
                picture: None,
                part: part_on,
                shape: None,
                gif: false,
                early,
                clash_seen: None,
                clash_looking: false,
                says: None,
                done: false,
                focus,
                screen,
            }
        });
    opening::first_moves(&details, &view, told, early, window, cx);
    details
}
