// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The toolbar, a row of its own under the top bar (`titlebar.rs`), as a
//! code editor keeps its bars under its title bar: a picture with its word
//! under it (Finder's "Icon and Text"). The buttons are the application's
//! (`commands::toolbar_shown`: the person's order, less what they hid).

use edm_desktop_base::i18n::t;
use edm_shell::app::commands::Command;
use gpui::{div, prelude::*, svg, Context, Role, Window};

use crate::widgets::space;
use crate::window::a11y::Told;
use crate::window::list::Downloads;
use crate::window::menus::Run;
use crate::window::screen::Screen;
use crate::window::theme::Theme;
use crate::window::zoom::px;

mod more;

/// The picture on a toolbar command's button.
pub fn icon(command: Command) -> &'static str {
    match command {
        Command::AddUrl => "icons/add.svg",
        Command::DownloadNow => "icons/resume.svg",
        Command::StopDownload => "icons/stop.svg",
        Command::StopAll => "icons/stop-all.svg",
        Command::Remove => "icons/delete.svg",
        Command::DeleteCompleted => "icons/delete-completed.svg",
        Command::Options => "icons/options.svg",
        Command::Scheduler => "icons/scheduler.svg",
        Command::StartQueue => "icons/start-queue.svg",
        Command::StopQueue => "icons/stop-queue.svg",
        _ => "icons/grabber.svg",
    }
}

/// The toolbar.
/// A button's face under the pointer: the main action's accent a shade toward the text, any
/// other the stripe.
fn hovered(main: bool, theme: Theme) -> gpui::Rgba {
    if main {
        theme.answering(theme.accent, crate::window::theme::HOVERED)
    } else {
        theme.stripe
    }
}

/// A toolbar button's face pressed (gaps row V25): the filled one's as a push button's, the
/// rest a step past their hover.
fn pressed(main: bool, theme: Theme) -> gpui::Rgba {
    if main {
        theme.answering(theme.accent, crate::window::theme::PRESSED)
    } else {
        theme.pressed_soft()
    }
}

/// Where the room before the rest of the toolbar goes (gaps row E3): after the leading run of
/// Add URL and what acts on the chosen rows, then the rest stand at the end. Where a person
/// moved the buttons, the run ends where they put another command.
fn rest_after(buttons: &[(Command, &'static str)]) -> Option<usize> {
    let leading = buttons
        .iter()
        .take_while(|(c, _)| {
            matches!(
                c,
                Command::AddUrl | Command::DownloadNow | Command::StopDownload | Command::Remove
            )
        })
        .count();
    (leading > 0 && leading < buttons.len()).then_some(leading)
}

pub fn toolbar(
    view: &Downloads,
    theme: Theme,
    screen: &Screen,
    window: &mut Window,
    cx: &mut Context<Downloads>,
) -> impl IntoElement {
    let settings = &view.known.drawn;
    let buttons = edm_shell::app::commands::toolbar_shown(settings);
    let none_chosen = view.chosen().is_empty();
    // View › Customize toolbar: a picture with its word, the picture alone
    // (its word on hover), or the word alone.
    let style = edm_desktop_base::toolbar::ToolStyle::named(&settings.toolbar_style);
    let picture = style != edm_desktop_base::toolbar::ToolStyle::Text;
    let worded = style != edm_desktop_base::toolbar::ToolStyle::Icons;
    // Resume says what it will do for the rows chosen (Retry, Start now), as
    // the menus do.
    let resume = edm_desktop_base::rows::resume_word(&view.chosen());
    // As many as fit across the window; the rest under More (gaps row E3).
    let widths: Vec<f32> = buttons
        .iter()
        .map(|&(command, words)| more::button_width(command, t(words), picture, worded))
        .collect();
    // The search field stands at the end of the row (the reference's), so the buttons have less.
    // Queue ▾ stands beside it: its word, its chevron and its padding.
    let queue_room = more::button_width(Command::StartQueue, t("Queue"), false, true)
        + crate::widgets::native::ICON_TOOL;
    let search_room =
        crate::window::titlebar::search::BOX_OPEN + 2.0 * space::M + queue_room + space::M;
    // Inside the title bar, what it holds besides the buttons takes room too.
    let room = f32::from(window.viewport_size().width) / crate::window::zoom::factor()
        - search_room
        - crate::window::titlebar::beside_toolbar();
    let mut buttons = buttons;
    let mut rest = buttons.split_off(more::fitting(
        &widths,
        room,
        more::more_width(picture, worded),
    ));
    // Where the buttons crowd under More, Queue ▾ gives its room up and its items go there too.
    let queue_shown = rest.is_empty();
    if !queue_shown {
        rest.extend([
            (Command::StartQueue, "Start queue"),
            (Command::StopQueue, "Stop queue"),
        ]);
    }
    let rest_after = rest_after(&buttons);
    let focused = crate::window::titlebar::search::search_focused(view, window, cx);
    // More stands at the end, after the room, where the room is not already before it.
    let more = (!rest.is_empty()).then(|| {
        div()
            .flex()
            .when(rest_after.is_none(), |d| d.ml_auto())
            .child(more::more_button(
                rest,
                view,
                theme,
                (picture, worded),
                screen,
            ))
    });
    let (mut first, mut last) = (Vec::new(), Vec::new());
    for (at, (command, words)) in buttons.into_iter().enumerate() {
        let drawn = button(
            view,
            (at, command, words),
            rest_after,
            resume,
            (picture, worded),
            theme,
            screen,
            cx,
        );
        if command == Command::StopAll {
            last.push(drawn);
        } else {
            first.push(drawn);
        }
    }
    div()
        .id("toolbar")
        .role(Role::Toolbar)
        .aria_label(t("Toolbar"))
        // One line inside the title bar (merged 2026-12-14): where the buttons do not fit
        // across the window (a narrow one, a larger text size), those at the end go under More
        // (`more.rs`).
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        // The buttons from the right where the window is mirrored (gaps row U35).
        .map(crate::window::mirror::row)
        .items_center()
        .gap_2()
        .when(!none_chosen, |bar| {
            bar.child(
                div()
                    .text_sm()
                    .text_color(theme.muted)
                    .child(edm_desktop_base::i18n::tf(
                        "{} selected",
                        &[&view.list.selected.len()],
                    )),
            )
        })
        .children(first)
        .children(more)
        .child(crate::window::titlebar::drag_space().flex_1())
        // Queue ▾ and Stop all stand beside the search, as the design spec has them (2026-12-14).
        .when(queue_shown, |bar| {
            bar.child(queue_menu(view, theme, screen))
        })
        .children(last)
        .child(crate::window::titlebar::search::search_box(
            view,
            Some(crate::window::zoom::of(
                crate::window::titlebar::search::BOX_OPEN,
            )),
            false,
            focused,
            theme,
            screen,
            cx,
        ))
}

/// One toolbar button, `at` its place among those drawn: its picture and word as the style has
/// them, greyed where it cannot act, dragged to a new place, and the room before it where the
/// rest begin (`rest_after`).
#[allow(clippy::too_many_arguments)]
fn button(
    view: &Downloads,
    (at, command, words): (usize, Command, &'static str),
    rest_after: Option<usize>,
    resume: &'static str,
    (picture, worded): (bool, bool),
    theme: Theme,
    screen: &Screen,
    cx: &mut Context<Downloads>,
) -> gpui::AnyElement {
    // The window's main action, filled with the accent, the one filled button there
    // (`docs/ui-design.md`, rule 1).
    let main = command == Command::AddUrl;
    let enabled = view.enabled(command);
    let why_off = view.why_off(command);
    let words = if command == edm_shell::app::commands::Command::DownloadNow
        && matches!(resume, "Retry" | "Start now")
    {
        t(resume)
    } else {
        t(words)
    };
    // Start Queue and Stop Queue have an arrow beside them that
    // lists the queues; the one chosen is started or stopped,
    // whatever the list shows (B64).
    let queues = matches!(command, Command::StartQueue | Command::StopQueue)
        .then(|| view.known.queue_list.clone());
    let arrow = queues.map(|queues| queue_arrow(command, queues, theme));
    let queues_named = matches!(command, Command::StartQueue | Command::StopQueue)
        .then(|| edm_desktop_base::i18n::name(&view.current_queue()).to_string());
    let button = div()
        .id(command.id())
        .role(Role::Button)
        .aria_label(words)
        // Greyed, told off to a screen reader too (gaps row U23).
        .off_if(!enabled)
        // Dragged onto another button, it takes that one's place, as
        // a column's heading does (View › Customize toolbar shows or
        // hides each).
        .on_drag(
            DraggedButton {
                command,
                words,
                theme,
            },
            |dragged, _, _, cx| cx.new(|_| dragged.clone()),
        )
        .drag_over::<DraggedButton>(move |style, _, _, _| style.bg(theme.stripe))
        .on_drop(cx.listener(move |view, dragged: &DraggedButton, _, cx| {
            view.move_toolbar_button(dragged.command, command, cx)
        }))
        .flex()
        .when(!(picture && worded), |b| b.flex_col())
        .items_center()
        .gap(px(if picture && worded {
            more::INLINE_GAP
        } else {
            space::LINE
        }))
        .px_2()
        .py_1()
        .rounded(px(crate::widgets::native::RADIUS))
        .when(!main, |b| b.bg(theme.stripe))
        // A toolbar item's label: the system's small size.
        .text_size(px(crate::widgets::native::SMALL_TEXT))
        .when(main, |b| b.bg(theme.accent).text_color(theme.on_accent))
        // Add URL is the spec's charcoal pill: 34 high, 16 either side, semibold.
        .when(main && picture && worded, |b| {
            b.rounded_full()
                .h(px(space::PILL_HEIGHT))
                .px(px(space::XL))
                .font_weight(gpui::FontWeight::SEMIBOLD)
        })
        .when(!enabled, |b| b.opacity(0.4))
        .when(enabled, |b| {
            b.hover(move |s| s.bg(hovered(main, theme)))
                .active(move |s| s.bg(pressed(main, theme)))
                .on_click(cx.listener(move |_, _, window, cx| {
                    window.dispatch_action(Box::new(Run(command)), cx);
                }))
        })
        .when(picture, |b| {
            b.child(
                svg()
                    .path(icon(command))
                    .size(px(crate::widgets::native::ICON_TOOL))
                    .text_color(if main { theme.on_accent } else { theme.text }),
            )
        })
        // The word, as wide as the widest of its words where it changes (Resume, Retry, Start
        // now), so the buttons after it stay put: the others take room under it, unseen.
        .when(worded, |b| {
            b.child(div().flex().flex_col().child(screen.label(words)).when(
                command == edm_shell::app::commands::Command::DownloadNow,
                |d| {
                    d.child(
                        div().h(px(0.0)).overflow_hidden().invisible().children(
                            ["Resume", "Retry", "Start now"]
                                .into_iter()
                                .map(|word| div().whitespace_nowrap().child(t(word))),
                        ),
                    )
                },
            ))
        })
        // Its words on hover where the button shows none, and why it is greyed where
        // it is.
        // Start queue and Stop queue name the queue they act on, the one shown or the Main
        // queue: the button's word alone left it to be guessed.
        .when(
            !worded || why_off.is_some() || queues_named.is_some(),
            |b| {
                let said = match (why_off, queues_named.clone()) {
                    (Some(why), _) => format!("{words}: {why}"),
                    (None, Some(queue)) => format!("{words}: {queue}"),
                    (None, None) => words.to_string(),
                };
                b.tooltip(move |window, cx| {
                    gpui_component::tooltip::Tooltip::new(gpui::SharedString::from(said.clone()))
                        .build(window, cx)
                })
            },
        );
    div()
        .flex()
        .map(crate::window::mirror::row)
        // The queues' arrow as tall as its button, one split button (it floated beside it).
        .items_stretch()
        // Room before the rest, which stand at the end (gaps row E3).
        .when(rest_after == Some(at), |d| d.ml_auto())
        .child(button)
        .children(arrow)
        .into_any_element()
}

/// The arrow beside Start Queue or Stop Queue (`command`) that lists the `queues`; the one
/// chosen is started or stopped. A split button's: a menu opens under it, so it points down
/// (the up-and-down mark is a pop-up's, which picks a value), as tall as its button.
/// Its width: WCAG 2.2's least target (2.5.8), as it stands against its button (it was 16).
pub(super) const QUEUE_ARROW: f32 = space::TARGET;

fn queue_arrow(command: Command, queues: Vec<String>, theme: Theme) -> impl IntoElement {
    // Named by what it does, each its own: both arrows were "Queues" to a screen reader.
    let named = edm_desktop_base::i18n::t(if command == Command::StopQueue {
        "Choose a queue to stop"
    } else {
        "Choose a queue to start"
    });
    div()
        .id((command.id(), 1usize))
        .role(Role::Button)
        .aria_label(named)
        .w(px(QUEUE_ARROW))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(crate::widgets::native::RADIUS))
        .hover(move |s| s.bg(theme.stripe))
        .active(move |s| s.bg(theme.pressed_soft()))
        .tooltip(move |window, cx| {
            gpui_component::tooltip::Tooltip::new(gpui::SharedString::from(named)).build(window, cx)
        })
        .child(
            svg()
                .path("icons/chevron-down.svg")
                .size(px(crate::widgets::native::ICON_SMALL))
                .text_color(theme.muted),
        )
        .on_click(move |event, window, cx| {
            let menu = queues.iter().fold(
                gpui_component::native_menu::NativeMenu::new(),
                |menu, queue| {
                    menu.menu(
                        edm_desktop_base::i18n::name(queue),
                        Box::new(crate::window::menus::RunOnQueue {
                            command,
                            queue: queue.clone(),
                        }),
                    )
                },
            );
            menu.show(event.position(), window, cx);
        })
}

/// A toolbar button being dragged to a new place: its word, under the
/// pointer meanwhile.
#[derive(Clone)]
pub struct DraggedButton {
    command: Command,
    words: &'static str,
    theme: Theme,
}

impl Render for DraggedButton {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_2()
            .py(px(space::XXS))
            .rounded(px(space::CORNER_S))
            .border_1()
            .border_color(self.theme.separator)
            .bg(self.theme.window)
            .text_size(px(crate::widgets::native::SMALL_TEXT))
            .text_color(self.theme.text)
            .child(self.words)
    }
}

impl Downloads {
    /// A toolbar button dropped on another: it takes that one's place in the
    /// person's order (hidden buttons keep theirs), kept in the settings.
    pub(crate) fn move_toolbar_button(
        &mut self,
        moved: Command,
        onto: Command,
        cx: &mut Context<Self>,
    ) {
        if moved == onto {
            return;
        }
        let now = self.backend.settings();
        let order: Vec<Command> = edm_shell::app::commands::toolbar_in(&now.toolbar_order)
            .into_iter()
            .map(|(c, _)| c)
            .collect();
        let Some(order) = crate::window::table::moved_onto(order, moved, onto) else {
            return;
        };
        // The window's look alone: the file is written off its thread.
        self.backend.keep_look(|settings| {
            settings.toolbar_order = order.iter().map(|c| c.id().to_string()).collect();
        });
        self.read();
        cx.notify();
    }
}

/// The Queue ▾ button (the design spec, 2026-12-14): a menu of Start queue and Stop queue for
/// the queue chosen, each greyed where it cannot act now. Its picture-less words and chevron.
fn queue_menu(view: &Downloads, theme: Theme, screen: &Screen) -> impl IntoElement {
    let items: Vec<(Command, &'static str, bool)> = [
        (Command::StartQueue, "Start queue"),
        (Command::StopQueue, "Stop queue"),
    ]
    .into_iter()
    .map(|(command, words)| (command, t(words), view.enabled(command)))
    .collect();
    let said = t("Queue");
    div()
        .id("toolbar-queue")
        .role(Role::Button)
        .aria_label(said)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(space::LINE))
        .px_2()
        .py_1()
        .rounded(px(crate::widgets::native::RADIUS))
        .text_size(px(crate::widgets::native::SMALL_TEXT))
        .hover(move |s| s.bg(theme.pressed_soft()))
        .active(move |s| s.bg(theme.pressed_soft()))
        .child(screen.label(said))
        .child(
            svg()
                .path("icons/chevron-down.svg")
                .size(px(crate::widgets::native::ICON_TOOL))
                .text_color(theme.text),
        )
        .on_click(move |event, window, cx| {
            let menu = items.iter().fold(
                gpui_component::native_menu::NativeMenu::new(),
                |menu, &(command, words, enabled)| {
                    menu.menu_with_disabled(words, !enabled, Box::new(Run(command)))
                },
            );
            menu.show(event.position(), window, cx);
        })
}
