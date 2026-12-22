# edm-gpui context

Scope: `crates/edm-gpui/` — the GPUI desktop window.

## Key paths
- `src/window/`: `list.rs`, `tick.rs`, `table.rs`, `menus.rs`, `theme.rs`, `narrow.rs`
- `src/dialogs/`: one file per dialog beside the main window
- `src/options.rs`, `src/options/pages.rs`, `src/pages/`: Options tabs
- `src/widgets/`: controls GPUI lacks
- `src/platform/`: `syswindow/`, tray, services, drag and drop
- `src/port.rs`, `src/probe.rs`: control port; `src/harness.rs`: test harness
- `src/window_tests/`: window tests through the control port methods

## Key types & invariants
- `error::Error(String)`: the sentence shown to a person, kept word for word; converts to and from `String` and `&str`.
- `run_app(args, application)`: the library's one entry point; desktop `main.rs` and Android call it.
- `Keyboard` (re-exported) is set once by `set_keyboard_requester`; a computer has none.
- The window reads state from `edm_shell::app` and draws only changed state.

## Conventions
- Use `edm_shell::app::commands` for commands, labels, and keys.
- The window draws and asks; `edm_shell::app` holds what it shows and does.
- Never block render functions or event handlers. Slow work goes to the app's errand thread or runtime.
- Read changed state only; a wake with no screen change draws nothing.
- Commands, menus, toolbar, row menu, keys, and control protocol must use the same named command.
- Window tests run with `cargo test -p edm-gpui window_tests`.

## Common mistakes
- Calling the file system, network, or a blocking `Backend` call directly in UI code.
- Rebuilding the whole window state on one download's progress.
- Changing layout, dialogs, or wording to make work easier.
- Changing visible behaviour without the maintainer's approval.
- UI changes without before/after screenshots in the PR description.
- Adding UI code without a window test or control-port check.

## Real idioms (`src/dialogs/about.rs`)
```rust
pub struct About { view: WeakEntity<Downloads>, focus: gpui::FocusHandle, screen: Screen }
impl Render for About {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement { /* ... */ }
}
// Change state on a view, from a listener:
let _ = self.view.update(cx, |view, cx| { view.check_for_updates(cx); cx.notify(); });
.on_click(cx.listener(|this, _, _, cx| { let _ = this.view.update(cx, |v, cx| v.check_for_updates(cx)); cx.notify(); }))
cx.spawn(async move |this, cx| {
    let _ = told.recv().await;
    let _ = this.update(cx, |this, cx| { this.refresh_about(cx); cx.notify(); });
}).detach();
```

## Do Not Hallucinate
- Do not copy APIs from newer GPUI docs or other projects. This repo pins `gpui-pre =0.3.12` (crate name `gpui`) and `gpui-component =0.10.0`.
- Use `div()` with `.flex()`/`.flex_col()` and `Theme` colours plus `window::zoom::px`; there are no `h_flex!`/`v_flex!` macros in this repo.
- Change state with `Entity`/`WeakEntity::update(cx, ...)` then `cx.notify()`. Start tasks with `cx.spawn(async move |this, cx| { ... }).detach()`. Do not invent `update_global`, `Model`, `View`, or un-detached spawns.
