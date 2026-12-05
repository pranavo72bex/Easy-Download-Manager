// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! [`crate::phone::Java`] over JNI: notifications, the media index, opening a file, the
//! system's Downloads, the clipboard, the ongoing notification (the foreground service's,
//! `service`), the wake lock, the schedule's alarm (`receivers`), a finished file published to
//! the shared Download folder (`storage`) and the connection and battery (`network`). Every
//! call comes from one of EDM's threads; a failure is said in EDM's words, never a panic.

use std::path::{Path, PathBuf};

use edm_desktop_base::phone::PhoneNetwork;
use jni::objects::JObject;
use jni::{jni_sig, jni_str, Env, JValue};

use super::storage::Storage;
use super::{jvm, network, notify, open, receivers, service};
use crate::phone::Java;

/// The phone's Java side, as EDM's services call it, with the phone's storage worked out at
/// start.
pub(crate) struct Jni {
    storage: Storage,
}

impl Jni {
    /// The Java side, publishing finished files as `storage` says.
    pub(crate) fn new(storage: Storage) -> Self {
        Jni { storage }
    }
}

impl Java for Jni {
    fn post(&self, title: &str, body: &str, open: Option<&str>) -> Result<(), String> {
        notify::post(title, body, open)
    }

    fn post_failed(&self, title: &str, body: &str, row: u64) -> Result<(), String> {
        notify::post_failed(title, body, row)
    }

    fn index(&self, path: &str) -> Result<(), String> {
        open::scan(path)
    }

    fn feel(&self) {
        // EdmActivity's `feel`, which runs the view's haptic feedback on the UI thread.
        let _ = jvm::with("feel a long press", |env, activity| {
            env.call_method(activity, jni_str!("feel"), jni_sig!("()V"), &[])?;
            Ok(())
        });
    }

    fn secure(&self, on: bool) {
        // EdmActivity's `secure`, which sets or clears FLAG_SECURE on the UI thread.
        let _ = jvm::with("keep the window out of the recent apps", |env, activity| {
            env.call_method(
                activity,
                jni_str!("secure"),
                jni_sig!("(Z)V"),
                &[JValue::Bool(on)],
            )?;
            Ok(())
        });
    }

    fn ask_unlock(&self) -> Result<(), String> {
        // EdmActivity's `askUnlock`: the system's own screen lock, answered to `unlockResult`.
        jvm::with("ask for the phone's screen lock", |env, activity| {
            env.call_method(activity, jni_str!("askUnlock"), jni_sig!("()V"), &[])?;
            Ok(())
        })
    }

    fn reduced_motion(&self) -> bool {
        // Settings.Global.ANIMATOR_DURATION_SCALE, 0 where Remove animations is on.
        jvm::with("read the animation setting", |env, context| {
            let resolver = env
                .call_method(
                    context,
                    jni_str!("getContentResolver"),
                    jni_sig!("()Landroid/content/ContentResolver;"),
                    &[],
                )?
                .l()?;
            let name = env.new_string("animator_duration_scale")?;
            env.call_static_method(
                jni_str!("android/provider/Settings$Global"),
                jni_str!("getFloat"),
                jni_sig!("(Landroid/content/ContentResolver;Ljava/lang/String;F)F"),
                &[
                    JValue::Object(&resolver),
                    JValue::Object(&name),
                    JValue::Float(1.0),
                ],
            )?
            .f()
        })
        .is_ok_and(|scale| scale == 0.0)
    }

    fn in_front(&self) -> bool {
        // gpui-android's own: set as the activity resumes or gains the focus, cleared as it
        // pauses or loses it.
        gpui_android::android::jni::platform().is_some_and(|platform| platform.is_active())
    }

    fn clipboard(&self) -> Option<String> {
        // Android 10 and up answer only while EDM's window has the focus; `None` otherwise.
        jvm::with("read the clipboard", |env, context| {
            let manager = jvm::service(env, context, "clipboard")?;
            // Android 12 and up show "EDM pasted from your clipboard" at every read, link or
            // not: Add URL said so over an empty field when the clipboard held a sentence. What
            // the clipboard holds is asked first, which shows nothing (unslop review): where
            // the system has looked at it and finds no link in it, it is not read.
            if jvm::sdk(env)? >= 31 && !may_be_a_link(env, &manager)? {
                return Ok(None);
            }
            let clip = env
                .call_method(
                    &manager,
                    jni_str!("getPrimaryClip"),
                    jni_sig!("()Landroid/content/ClipData;"),
                    &[],
                )?
                .l()?;
            if clip.is_null() {
                return Ok(None);
            }
            let count = env
                .call_method(&clip, jni_str!("getItemCount"), jni_sig!("()I"), &[])?
                .i()?;
            if count < 1 {
                return Ok(None);
            }
            let item = env
                .call_method(
                    &clip,
                    jni_str!("getItemAt"),
                    jni_sig!("(I)Landroid/content/ClipData$Item;"),
                    &[JValue::Int(0)],
                )?
                .l()?;
            let text = env
                .call_method(
                    &item,
                    jni_str!("coerceToText"),
                    jni_sig!("(Landroid/content/Context;)Ljava/lang/CharSequence;"),
                    &[JValue::Object(context)],
                )?
                .l()?;
            jvm::chars_of(env, text)
        })
        .ok()
        .flatten()
    }

    fn set_clipboard(&self, text: &str) {
        let _ = jvm::with("put the link on the clipboard", |env, context| {
            let manager = jvm::service(env, context, "clipboard")?;
            let label = env.new_string("EDM")?;
            let text = env.new_string(text)?;
            let clip = env
                .call_static_method(
                    jni_str!("android/content/ClipData"),
                    jni_str!("newPlainText"),
                    jni_sig!(
                        "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;"
                    ),
                    &[JValue::Object(&label), JValue::Object(&text)],
                )?
                .l()?;
            env.call_method(
                &manager,
                jni_str!("setPrimaryClip"),
                jni_sig!("(Landroid/content/ClipData;)V"),
                &[JValue::Object(&clip)],
            )?;
            Ok(())
        });
    }

    fn open(&self, path: &str) -> Result<(), String> {
        let name = std::path::Path::new(path)
            .file_name()
            .map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned());
        jvm::with("open the file", |env, context| {
            let intent = open::view(env, context, path)?;
            start(env, context, &intent)
        })
        .map_err(|why| no_app(why, &format!("no app on this phone opens {name}")))
    }

    fn open_with(&self, path: &str) -> Result<(), String> {
        let name = std::path::Path::new(path)
            .file_name()
            .map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned());
        jvm::with("offer the file to the apps that open it", |env, context| {
            let intent = open::choose(env, context, path)?;
            start(env, context, &intent)
        })
        .map_err(|why| no_app(why, &format!("no app on this phone opens {name}")))
    }

    fn share(&self, path: &str) -> Result<(), String> {
        let name = std::path::Path::new(path)
            .file_name()
            .map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned());
        jvm::with("share the file", |env, context| {
            let intent = open::share(env, context, path)?;
            start(env, context, &intent)
        })
        .map_err(|why| no_app(why, &format!("no app on this phone takes {name}")))
    }

    fn share_many(&self, paths: &[String]) -> Result<(), String> {
        jvm::with("share the files", |env, context| {
            let intent = open::share_many(env, context, paths)?;
            start(env, context, &intent)
        })
        .map_err(|why| no_app(why, "no app on this phone takes these files together"))
    }

    fn reveal(&self, _path: &str) -> Result<(), String> {
        // A phone shows no one folder of a file: its Downloads app lists what was downloaded.
        jvm::with("show the phone's Downloads", |env, context| {
            let intent = jvm::intent(env, "android.intent.action.VIEW_DOWNLOADS")?;
            jvm::add_flags(env, &intent, jvm::FLAG_ACTIVITY_NEW_TASK)?;
            start(env, context, &intent)
        })
        .map_err(|why| no_app(why, "this phone has no Downloads app to show the file in"))
    }

    fn ongoing(&self, title: &str, body: &str) -> Result<(), String> {
        service::show(title, body)
    }

    fn end_ongoing(&self) -> Result<(), String> {
        service::hide()
    }

    fn alarm(&self, at: Option<i64>) -> Result<(), String> {
        receivers::arm(at)
    }

    fn stay_awake(&self, on: bool) -> Result<(), String> {
        notify::stay_awake(on)
    }

    fn publish(&self, path: &Path) -> Result<Option<PathBuf>, String> {
        self.storage.publish(path)
    }

    fn network(&self) -> PhoneNetwork {
        network::read()
    }

    fn screen_on(&self) -> Option<bool> {
        // PowerManager.isInteractive(): true while the screen is on and awake.
        jvm::with("read whether the screen is on", |env, context| {
            let power = jvm::service(env, context, "power")?;
            env.call_method(&power, jni_str!("isInteractive"), jni_sig!("()Z"), &[])?
                .z()
        })
        .ok()
    }
}

/// `context.startActivity(intent)`.
fn start(
    env: &mut Env<'_>,
    context: &JObject<'_>,
    intent: &JObject<'_>,
) -> jni::errors::Result<()> {
    env.call_method(
        context,
        jni_str!("startActivity"),
        jni_sig!("(Landroid/content/Intent;)V"),
        &[JValue::Object(intent)],
    )?;
    Ok(())
}

/// `why`, or `instead` when it is Android's "no activity found" (no app takes the intent).
fn no_app(why: String, instead: &str) -> String {
    if why.contains("No Activity found") || why.contains("ActivityNotFoundException") {
        instead.to_owned()
    } else {
        why
    }
}

/// `ClipboardManager.getPrimaryClipDescription()`'s answer (Android 12, API 31, and up): false
/// only where the system has classified the clipboard's text and is under half sure it holds a
/// link (`TextClassifier.TYPE_URL`); true where it has not classified it yet, so a link copied a
/// moment ago is still read. Asking for the description is no read: no notice is shown.
fn may_be_a_link(env: &mut Env<'_>, manager: &JObject<'_>) -> jni::errors::Result<bool> {
    /// `ClipDescription.CLASSIFICATION_COMPLETE`.
    const COMPLETE: i32 = 3;
    let description = env
        .call_method(
            manager,
            jni_str!("getPrimaryClipDescription"),
            jni_sig!("()Landroid/content/ClipDescription;"),
            &[],
        )?
        .l()?;
    if description.is_null() {
        return Ok(false);
    }
    let status = env
        .call_method(
            &description,
            jni_str!("getClassificationStatus"),
            jni_sig!("()I"),
            &[],
        )?
        .i()?;
    if status != COMPLETE {
        return Ok(true);
    }
    let url = env.new_string("url")?;
    let score = env
        .call_method(
            &description,
            jni_str!("getConfidenceScore"),
            jni_sig!("(Ljava/lang/String;)F"),
            &[JValue::Object(&url)],
        )?
        .f()?;
    Ok(score >= 0.5)
}
