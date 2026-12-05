// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A time as two pop-ups, hour and minute (gaps row U32).

use gpui::{div, prelude::*, Div, SharedString};

use crate::widgets::space;
use crate::window::screen::Screen;
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// A time as two pop-ups, hour and minute, in the system's clock (gaps row U32), named by
/// `fields` (the hour's, the minute's) for the view's `popup::Pick` to set: typed, a wrong one
/// was refused only at OK.
pub fn time_picker(
    fields: (&'static str, &'static str),
    time: &str,
    theme: Theme,
    screen: &Screen,
) -> Div {
    time_picker_of(fields, 0, time, theme, screen)
}

/// [`time_picker`] for row `item` of a list of them (Options' queue start times).
pub fn time_picker_of(
    fields: (&'static str, &'static str),
    item: usize,
    time: &str,
    theme: Theme,
    screen: &Screen,
) -> Div {
    use edm_desktop_base::scheduler::{hour_choices, minute_choices, time_parts};
    let hour12 = edm_desktop_base::region::system().is_some_and(|r| r.hour12);
    let (h, m) = time_parts(time);
    let hours: Vec<SharedString> = hour_choices(hour12).into_iter().map(Into::into).collect();
    let minutes: Vec<SharedString> = minute_choices().into_iter().map(Into::into).collect();
    div()
        .flex()
        .items_center()
        .gap(px(space::XS))
        .child(crate::widgets::popup::button_of(
            fields.0,
            item,
            hours[h as usize].clone(),
            hours,
            Some(h as usize),
            theme,
            screen,
        ))
        .child(screen.label(":"))
        .child(crate::widgets::popup::button_of(
            fields.1,
            item,
            minutes[m as usize].clone(),
            minutes,
            Some(m as usize),
            theme,
            screen,
        ))
}

/// The time `time` ("HH:MM") with its hour (`hour`) or minute set to `to`: what a time pop-up's
/// choice does.
pub fn time_picked(time: &mut String, hour: bool, to: usize) {
    use edm_desktop_base::scheduler::{time_of, time_parts};
    let (h, m) = time_parts(time);
    let to = to as u32;
    *time = if hour { time_of(to, m) } else { time_of(h, to) };
}
