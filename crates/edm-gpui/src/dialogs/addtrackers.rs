// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Add trackers (gaps row C6e): a torrent row's dialog for more tracker addresses, a window of
//! its own as the row menu's other dialogs are (`rowdialogs`).

use edm_core::Id;
use edm_desktop_base::i18n::t;
use gpui::{div, prelude::*, App, Context, Entity, SharedString, WeakEntity, Window};
use gpui_component::input::InputState;

use super::rowdialogs::{on_enter, open_window};
use crate::widgets::native;
use crate::window::list::Downloads;
use crate::window::screen::Screen;
use crate::window::theme::Theme;

/// Add trackers (gaps row C6e): tracker addresses for a torrent, kept beside its own and
/// announced to from its next start.
pub struct AddTrackers {
    view: WeakEntity<Downloads>,
    id: Id,
    /// The name the list shows.
    named: String,
    addresses: Entity<InputState>,
    says: Option<SharedString>,
    done: bool,
    screen: Screen,
}

impl AddTrackers {
    fn ok(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.done {
            return;
        }
        let typed = self.addresses.read(cx).value().to_string();
        let Some(view) = self.view.upgrade() else {
            window.remove_window();
            return;
        };
        self.done = true;
        let (id, me, dialog) = (self.id, cx.entity().downgrade(), window.window_handle());
        view.update(cx, |view, cx| {
            view.later(
                move |backend| backend.add_trackers(id, &typed).map(|_| ()),
                move |view, taken, cx| {
                    view.read();
                    match taken {
                        Ok(()) => cx.defer(move |cx| {
                            let _ = dialog.update(cx, |_, window, _| window.remove_window());
                        }),
                        Err(e) => {
                            let _ = me.update(cx, |me, cx| {
                                me.done = false;
                                me.says = Some(e.into());
                                cx.notify();
                            });
                        }
                    }
                },
                cx,
            );
        });
    }

    fn cancel(&mut self, window: &mut Window) {
        self.done = true;
        window.remove_window();
    }
}

impl Render for AddTrackers {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window.appearance());
        self.screen.begin_in(window);
        let screen = self.screen.clone();
        let root = crate::widgets::native::dialog("add-trackers", t("Add trackers"), theme, cx)
            .child(crate::widgets::fit::fitted(
                native::body(theme)
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(screen.label(self.named.clone())),
                    )
                    .child(screen.label(t(
                        "Tracker addresses, separated by spaces or commas. They are used from the torrent’s next start:",
                    )))
                    .child(native::field(&self.addresses, "udp://", theme))
                    .child(native::says(
                        "rowdialog-says",
                        self.says.clone(),
                        theme,
                        &screen,
                    ))
                    .child(native::buttons(
                        vec![native::help_button("add-trackers", theme, &screen)
                            .into_any_element()],
                        vec![
                            native::button("cancel", t("Cancel").into(), false, theme, &screen)
                                .on_click(cx.listener(|this, _, window, _| this.cancel(window)))
                                .into_any_element(),
                            native::button("ok", t("Add").into(), true, theme, &screen)
                                .on_click(cx.listener(|this, _, window, cx| this.ok(window, cx)))
                                .into_any_element(),
                        ],
                    )),
            ));
        crate::window::safe::kept_clear(root, window)
    }
}

/// Opens Add trackers for row `id`.
pub fn add_trackers(view: WeakEntity<Downloads>, id: Id, cx: &mut App) {
    open_window("Add trackers", 480.0, cx, move |window, cx, screen| {
        let downloads = view.upgrade()?;
        let named = {
            let downloads = downloads.read(cx);
            let row = downloads.rows.iter().find(|r| r.id == id)?;
            downloads.name_shown(row)
        };
        let addresses = cx.new(|cx| InputState::new(window, cx).placeholder("udp://"));
        addresses.update(cx, |a, cx| a.focus(window, cx));
        Some(cx.new(|cx| {
            on_enter(
                &addresses,
                window,
                cx,
                |this: &mut AddTrackers, window, cx| this.ok(window, cx),
                |this| this.says.take().is_some(),
            );
            AddTrackers {
                view,
                id,
                named,
                addresses,
                says: None,
                done: false,
                screen,
            }
        }))
    });
}

impl crate::widgets::native::CloseButton for AddTrackers {
    fn close_button(&mut self, window: &mut Window, _: &mut Context<Self>) {
        self.cancel(window);
    }
}
