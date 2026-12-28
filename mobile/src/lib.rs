#[cfg(target_os = "android")]
extern crate gpui_mobile;

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

pub mod config;
pub mod theme;
pub mod ui;
#[cfg(target_arch = "wasm32")]
pub mod web_storage;

#[cfg(target_arch = "wasm32")]
pub use web_time::Instant;
#[cfg(not(target_arch = "wasm32"))]
pub use std::time::Instant;

static RESUME_EPOCH: AtomicU64 = AtomicU64::new(0);
static VOLUME_PAGE_TURN_ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn set_volume_page_turn_active(active: bool) {
    VOLUME_PAGE_TURN_ACTIVE.store(active, Ordering::Relaxed);
}

pub fn android_resume_epoch() -> u64 {
    RESUME_EPOCH.load(Ordering::SeqCst)
}

pub fn hide_keyboard() {
    #[cfg(target_os = "android")]
    gpui_mobile::hide_keyboard();
}

pub fn keyboard_height() -> f32 {
    #[cfg(target_os = "android")]
    {
        return gpui_mobile::keyboard_height();
    }
    #[cfg(not(target_os = "android"))]
    {
        0.0
    }
}

#[cfg(target_os = "android")]
pub fn has_all_files_access() -> bool {
    use gpui_mobile::android::jni as gpui_jni;
    match gpui_jni::with_env(|env| {
        let activity = gpui_jni::activity(env)?;
        env.call_method(
            &activity,
            jni::jni_str!("gpuiHasAllFilesAccess"),
            jni::jni_sig!("()Z"),
            &[],
        )
        .and_then(|v| v.z())
        .map_err(|e| {
            env.exception_clear();
            e.to_string()
        })
    }) {
        Ok(val) => val,
        Err(err) => {
            log::warn!("Bookworm Mobile: has_all_files_access failed: {err}");
            false
        }
    }
}

#[cfg(not(target_os = "android"))]
pub fn has_all_files_access() -> bool {
    true
}

#[cfg(target_os = "android")]
pub fn request_all_files_access() {
    use gpui_mobile::android::jni as gpui_jni;
    if let Err(err) = gpui_jni::with_env(|env| {
        let activity = gpui_jni::activity(env)?;
        env.call_method(
            &activity,
            jni::jni_str!("gpuiRequestAllFilesAccess"),
            jni::jni_sig!("()V"),
            &[],
        )
        .map(drop)
        .map_err(|e| {
            env.exception_clear();
            e.to_string()
        })
    }) {
        log::warn!("Bookworm Mobile: request_all_files_access failed: {err}");
    }
}

#[cfg(not(target_os = "android"))]
pub fn request_all_files_access() {}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn Java_dev_gpui_mobile_GpuiActivity_nativeOnResume(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
) {
    RESUME_EPOCH.fetch_add(1, Ordering::SeqCst);
}

/// Minimize the Android task cleanly when Back is pressed at the root screen.
#[cfg(target_os = "android")]
pub fn minimize_android_app() {
    use gpui_mobile::android::jni as gpui_jni;
    if let Err(err) = gpui_jni::with_env(|env| {
        let activity = gpui_jni::activity(env)?;
        env.call_method(
            &activity,
            jni::jni_str!("gpuiMoveTaskToBack"),
            jni::jni_sig!("()V"),
            &[],
        )
        .map(drop)
        .map_err(|e| {
            env.exception_clear();
            e.to_string()
        })
    }) {
        log::warn!("Bookworm Mobile: minimize_android_app failed: {err}");
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AndroidImeMode {
    Prose = 0,
    Title = 1,
    Search = 2,
    Plain = 3,
}

pub fn ime_surrounding_context(text: &str, cursor_byte: usize) -> (String, String) {
    let mut cur = cursor_byte.min(text.len());
    while cur > 0 && !text.is_char_boundary(cur) {
        cur -= 1;
    }
    let before_slice = &text[..cur];
    let before_start = before_slice
        .char_indices()
        .rev()
        .nth(159)
        .map(|(ix, _)| ix)
        .unwrap_or(0);
    let after_slice = &text[cur..];
    let after_end = after_slice
        .char_indices()
        .nth(64)
        .map(|(ix, _)| ix)
        .unwrap_or(after_slice.len());
    (
        before_slice[before_start..].to_string(),
        after_slice[..after_end].to_string(),
    )
}

#[cfg(target_os = "android")]
pub fn configure_android_ime(
    mode: AndroidImeMode,
    before: &str,
    after: &str,
    restart_if_open: bool,
) {
    use gpui_mobile::android::jni as gpui_jni;
    use jni::objects::JValue;
    if let Err(err) = gpui_jni::with_env(|env| {
        let activity = gpui_jni::activity(env)?;
        let j_before = env.new_string(before).map_err(|e| e.to_string())?;
        let j_after = env.new_string(after).map_err(|e| e.to_string())?;
        env.call_method(
            &activity,
            jni::jni_str!("gpuiConfigureIme"),
            jni::jni_sig!("(ILjava/lang/String;Ljava/lang/String;Z)V"),
            &[
                JValue::Int(mode as i32),
                JValue::Object(&j_before),
                JValue::Object(&j_after),
                JValue::Bool(restart_if_open),
            ],
        )
        .map(drop)
        .map_err(|e| {
            env.exception_clear();
            e.to_string()
        })
    }) {
        log::warn!("Bookworm Mobile: configure_android_ime failed: {err}");
    }
}

#[cfg(not(target_os = "android"))]
pub fn configure_android_ime(
    _mode: AndroidImeMode,
    _before: &str,
    _after: &str,
    _restart_if_open: bool,
) {
}

#[cfg(target_os = "android")]
pub fn sync_android_ime_context(before: &str, after: &str) {
    use gpui_mobile::android::jni as gpui_jni;
    use jni::objects::JValue;
    if let Err(err) = gpui_jni::with_env(|env| {
        let activity = gpui_jni::activity(env)?;
        let j_before = env.new_string(before).map_err(|e| e.to_string())?;
        let j_after = env.new_string(after).map_err(|e| e.to_string())?;
        env.call_method(
            &activity,
            jni::jni_str!("gpuiSyncImeContext"),
            jni::jni_sig!("(Ljava/lang/String;Ljava/lang/String;)V"),
            &[JValue::Object(&j_before), JValue::Object(&j_after)],
        )
        .map(drop)
        .map_err(|e| {
            env.exception_clear();
            e.to_string()
        })
    }) {
        log::warn!("Bookworm Mobile: sync_android_ime_context failed: {err}");
    }
}

#[cfg(not(target_os = "android"))]
pub fn sync_android_ime_context(_before: &str, _after: &str) {}

#[cfg(not(target_os = "android"))]
pub fn minimize_android_app() {}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn Java_dev_gpui_mobile_GpuiActivity_nativeOnBackPressed(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
) {
    use gpui_mobile::android::jni as gpui_jni;
    log::info!("Bookworm Mobile: nativeOnBackPressed received");
    if let Some(platform) = gpui_jni::platform() {
        let dispatcher = platform.foreground_executor();
        dispatcher.dispatch_on_main_thread(move || {
            if let Some(platform) = gpui_jni::platform()
                && let Some(win) = platform.primary_window()
            {
                win.handle_key_event(gpui_mobile::android::AndroidKeyEvent {
                    key_code: gpui_mobile::android::AKEYCODE_BACK,
                    action: 0,
                    meta_state: 0,
                    unicode_char: 0,
                });
            }
        });
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn Java_dev_gpui_mobile_GpuiActivity_nativeShouldInterceptVolumeKeys(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
) -> u8 {
    u8::from(VOLUME_PAGE_TURN_ACTIVE.load(Ordering::Relaxed))
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn Java_dev_gpui_mobile_GpuiActivity_nativeOnVolumePageTurn(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    next: u8,
) {
    use gpui_mobile::android::jni as gpui_jni;
    let key_code = if next != 0 {
        gpui_mobile::android::AKEYCODE_PAGE_DOWN
    } else {
        gpui_mobile::android::AKEYCODE_PAGE_UP
    };
    if let Some(platform) = gpui_jni::platform() {
        let dispatcher = platform.foreground_executor();
        dispatcher.dispatch_on_main_thread(move || {
            if let Some(platform) = gpui_jni::platform()
                && let Some(win) = platform.primary_window()
            {
                win.handle_key_event(gpui_mobile::android::AndroidKeyEvent {
                    key_code,
                    action: 0,
                    meta_state: 0,
                    unicode_char: 0,
                });
            }
        });
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(app: android_activity::AndroidApp) {
    use gpui::{App, AppContext as _, WindowOptions};
    use gpui_mobile::android::jni;

    let log_level = if cfg!(debug_assertions) {
        log::LevelFilter::Info
    } else {
        log::LevelFilter::Warn
    };
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log_level)
            .with_tag("bookworm-mobile"),
    );

    jni::install_panic_hook();
    log::info!("Bookworm Mobile android_main starting");

    if jni::platform().is_some() {
        log::warn!(
            "Bookworm Mobile: android_main re-entered after PLATFORM initialization; exiting cleanly for fresh process"
        );
        std::process::exit(0);
    }

    let _platform = jni::init_platform(&app);
    let Some(shared) = jni::shared_platform() else {
        log::error!("Bookworm Mobile: shared_platform() returned None");
        return;
    };

    gpui::Application::with_platform(shared.into_rc())
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx: &mut App| {
            log::info!("Bookworm Mobile GPUI Application::run callback");
            gpui_kit::init(cx);
            theme::load_embedded_fonts(cx);
            theme::apply_mobile_theme(cx);
            gpui_mobile::set_system_chrome(&gpui_mobile::SystemChromeStyle {
                status_bar_color: Some(theme::kd::BG_DEEP),
                status_bar_style: gpui_mobile::StatusBarContentStyle::Light,
                navigation_bar_color: Some(theme::kd::BG_DEEP),
            });

            if let Err(err) = cx.open_window(
                WindowOptions {
                    window_bounds: None,
                    ..Default::default()
                },
                |window, cx| {
                    let root_view = cx.new(|cx| ui::BookwormMobileApp::new(window, cx));
                    cx.new(|cx| gpui_kit::component::Root::new(root_view, window, cx))
                },
            ) {
                log::error!("Bookworm Mobile open_window failed: {err:#}");
                return;
            }

            cx.activate(true);
            log::info!("Bookworm Mobile window active");
        });

    log::info!("Bookworm Mobile android_main event loop finished");
}

#[cfg(target_arch = "wasm32")]
mod web_app {
    use super::*;
    use gpui::{App, AppContext as _, Entity, WindowOptions};
    use gpui_kit::assets::icon_assets;
    use gpui_kit::web::{CanvasFontFallback, WebBackendPreference, WebPlatform};
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::Arc;
    use wasm_bindgen::prelude::*;

    icon_assets!(
        BookwormWebAssets,
        [
            ArrowLeft,
            BookOpen,
            Check,
            ChevronDown,
            ChevronLeft,
            ChevronRight,
            ChevronUp,
            CircleX,
            Close,
            File,
            Folder,
            Loader,
            Menu,
            Plus,
            RefreshCw,
            Search,
            Settings,
            Delete,
        ]
    );

    thread_local! {
        static WEB_APP_HANDLE: RefCell<Option<gpui::ApplicationHandle>> = const { RefCell::new(None) };
        static WEB_ROOT_VIEW: RefCell<Option<Entity<ui::BookwormMobileApp>>> = const { RefCell::new(None) };
        static PENDING_SAFE_AREA: RefCell<Option<ui::SafeArea>> = const { RefCell::new(None) };
    }

    #[wasm_bindgen]
    pub fn seed_web_state(library_json: Option<String>, config_json: Option<String>) {
        web_storage::seed_state(library_json, config_json);
    }

    #[wasm_bindgen]
    pub fn seed_web_book(key: String, bytes: Vec<u8>) -> bool {
        if let Err(err) = web_storage::seed_book(key, bytes) {
            log::warn!("Bookworm Web: failed to seed EPUB: {err:#}");
            return false;
        }
        true
    }

    #[wasm_bindgen]
    pub fn start_bookworm_web(
        safe_top: f32,
        safe_bottom: f32,
        safe_left: f32,
        safe_right: f32,
    ) -> Result<(), JsValue> {
        console_error_panic_hook::set_once();
        let _ = console_log::init_with_level(log::Level::Info);

        gpui_kit::platform::web_init();

        let platform = Rc::new(WebPlatform::new_with_backend_and_font_fallback(
            false,
            WebBackendPreference::Auto,
            CanvasFontFallback::EmojiAndCjk,
        ));
        let http_client = Arc::new(platform.fetch_http_client());
        let app = gpui::Application::with_platform(platform)
            .with_http_client(http_client)
            .with_assets(BookwormWebAssets);

        let initial_safe = ui::SafeArea {
            top: safe_top.max(0.0),
            bottom: safe_bottom.max(0.0),
            left: safe_left.max(0.0),
            right: safe_right.max(0.0),
        };

        PENDING_SAFE_AREA.with(|slot| {
            *slot.borrow_mut() = Some(initial_safe);
        });

        let handle = app.run_embedded(move |cx: &mut App| {
            gpui_kit::init(cx);
            theme::load_embedded_fonts(cx);
            theme::apply_mobile_theme(cx);

            if let Err(err) = cx.open_window(WindowOptions::default(), move |window, cx| {
                let effective_safe = PENDING_SAFE_AREA
                    .with(|slot| *slot.borrow())
                    .unwrap_or(initial_safe);
                let root_view = cx.new(|cx| {
                    let mut mobile_app = ui::BookwormMobileApp::new(window, cx);
                    mobile_app.safe_area = effective_safe;
                    mobile_app
                });
                WEB_ROOT_VIEW.with(|slot| {
                    *slot.borrow_mut() = Some(root_view.clone());
                });
                cx.new(|cx| gpui_kit::component::Root::new(root_view, window, cx))
            }) {
                let msg = format!("Failed to open window: {err:#}");
                log::error!("Bookworm Web {msg}");
                web_storage::notify_error(&msg);
                return;
            }
            cx.activate(true);
            web_storage::notify_ready();
        });

        WEB_APP_HANDLE.with(|slot| {
            *slot.borrow_mut() = Some(handle);
        });

        Ok(())
    }

    #[wasm_bindgen]
    pub fn import_web_epub(filename: String, bytes: Vec<u8>) -> Result<(), JsValue> {
        let rel_path = web_storage::upsert_book(&filename, bytes)
            .map_err(|e| JsValue::from_str(&format!("{e:#}")))?;
        let root_view = WEB_ROOT_VIEW.with(|slot| slot.borrow().clone());
        if let Some(view) = root_view {
            let banner = Some(format!("Added {rel_path}"));
            WEB_APP_HANDLE.with(|slot| {
                if let Some(handle) = slot.borrow().as_ref() {
                    handle.update(|cx| {
                        view.update(cx, |app, cx| {
                            app.sync_from_web_storage(banner, cx);
                        });
                    });
                }
            });
        }
        Ok(())
    }

    #[wasm_bindgen]
    pub fn update_web_safe_area(top: f32, bottom: f32, left: f32, right: f32) {
        let next = ui::SafeArea {
            top: top.max(0.0),
            bottom: bottom.max(0.0),
            left: left.max(0.0),
            right: right.max(0.0),
        };
        PENDING_SAFE_AREA.with(|slot| {
            *slot.borrow_mut() = Some(next);
        });
        let root_view = WEB_ROOT_VIEW.with(|slot| slot.borrow().clone());
        if let Some(view) = root_view {
            WEB_APP_HANDLE.with(|slot| {
                if let Some(handle) = slot.borrow().as_ref() {
                    handle.update(|cx| {
                        view.update(cx, |app, cx| {
                            app.safe_area = next;
                            cx.notify();
                        });
                    });
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ime_surrounding_context;

    #[test]
    fn ime_surrounding_context_slices_utf8_safely() {
        assert_eq!(
            ime_surrounding_context("Hello мир", 6),
            ("Hello ".to_string(), "мир".to_string())
        );
        // Non-char boundary inside Cyrillic 'м' (bytes 6..8) rounds down cleanly
        assert_eq!(
            ime_surrounding_context("Hello мир", 7),
            ("Hello ".to_string(), "мир".to_string())
        );
        // Emoji 4-byte boundary & long truncation limits (160 before / 64 after)
        let prefix = "а".repeat(200);
        let suffix = "😀".repeat(80);
        let combined = format!("{prefix}{suffix}");
        let (b, a) = ime_surrounding_context(&combined, prefix.len());
        assert_eq!(b.chars().count(), 160);
        assert_eq!(a.chars().count(), 64);
    }
}
