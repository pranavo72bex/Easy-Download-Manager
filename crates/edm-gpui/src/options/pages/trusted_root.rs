// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Options' Browser page, and on Windows who opens magnet links and
//! `.torrent` files.

use super::*;

/// A certificate to trust beside the public roots, for a company's proxy (gaps row H18).
pub(super) fn trusted_root(
    o: &mut Options,
    p: &mut Page,
    window: &mut Window,
    cx: &mut Context<Options>,
) {
    p.words(t(
        "Behind a company’s proxy that signs what it passes on: a PEM file with its certificate. EDM trusts it beside the public ones when it next starts.",
    ));
    let field = input(
        o,
        window,
        cx,
        "trusted_root",
        "Also trust this certificate",
        260.0,
        true,
        false,
        |o| o.draft.advanced.trusted_root.clone(),
    );
    let choose =
        button(p, "trusted-root-choose", t("Choose…")).on_click(cx.listener(|_, _, _, cx| {
            crate::platform::services::ask_then(
                crate::platform::services::Asked {
                    filter: Some(("certificate", &["pem", "crt", "cer"])),
                    ..Default::default()
                },
                cx,
                |o: &mut Options, file, cx| {
                    o.put("trusted_root", &file.display().to_string());
                    o.forget_field("trusted_root");
                    cx.notify();
                },
            );
        }));
    let has_root = !o.draft.advanced.trusted_root.is_empty();
    let clear =
        destructive(p, "trusted-root-clear", t("Clear")).on_click(cx.listener(|o, _, _, cx| {
            o.put("trusted_root", "");
            o.forget_field("trusted_root");
            cx.notify();
        }));
    p.labelled(
        t("Also trust this certificate"),
        true,
        div()
            .flex()
            .items_center()
            .gap(px(native::LABEL_GAP))
            .child(field)
            .child(choose)
            .when(has_root, |d| d.child(clear)),
    );
}
