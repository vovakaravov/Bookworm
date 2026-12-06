use crate::config::BookwormMobileConfig;
use crate::ui::image_util::decode_bytes_image;
use anyhow::Result;
use bookworm_core::epub::{EpubBook, EpubProbe, create_sample_epub_bytes, probe_epub_bytes};
use bookworm_core::library::{BookRecord, LibraryStore, build_book_record_from_probe};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__bookwormBridge"], js_name = pickEpubFiles)]
    fn js_pick_epub_files();

    #[wasm_bindgen(js_namespace = ["window", "__bookwormBridge"], js_name = saveBook)]
    fn js_save_book(key: &str, bytes: &[u8]);

    #[wasm_bindgen(js_namespace = ["window", "__bookwormBridge"], js_name = deleteBook)]
    fn js_delete_book(key: &str);

    #[wasm_bindgen(js_namespace = ["window", "__bookwormBridge"], js_name = saveLibraryJson)]
    fn js_save_library_json(json: &str);

    #[wasm_bindgen(js_namespace = ["window", "__bookwormBridge"], js_name = saveConfigJson)]
    fn js_save_config_json(json: &str);

    #[wasm_bindgen(js_namespace = ["window", "__bookwormBridge"], js_name = downloadText)]
    fn js_download_text(filename: &str, content: &str);

    #[wasm_bindgen(js_namespace = ["window", "__bookwormBridge"], js_name = onReady)]
    fn js_on_ready();

    #[wasm_bindgen(js_namespace = ["window", "__bookwormBridge"], js_name = onError)]
    fn js_on_error(msg: &str);
}

#[derive(Clone)]
struct WebStoredBook {
    rel_path: String,
    bytes: Vec<u8>,
    probe: EpubProbe,
    cover_image: Option<Arc<gpui::Image>>,
}

#[derive(Default)]
struct WebBookVault {
    books: HashMap<String, WebStoredBook>,
    library_json: Option<String>,
    config_json: Option<String>,
}

thread_local! {
    static WEB_VAULT: RefCell<WebBookVault> = RefCell::new(WebBookVault::default());
}

fn sanitize_book_key(filename: &str) -> String {
    let base = std::path::Path::new(filename)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("book.epub")
        .trim();
    if base.is_empty() {
        "book.epub".to_string()
    } else if base.to_ascii_lowercase().ends_with(".epub") {
        base.to_string()
    } else {
        format!("{base}.epub")
    }
}

pub fn seed_state(library_json: Option<String>, config_json: Option<String>) {
    WEB_VAULT.with(|vault| {
        let mut v = vault.borrow_mut();
        v.library_json = library_json;
        v.config_json = config_json;
    });
}

pub fn seed_book(key: String, bytes: Vec<u8>) -> Result<()> {
    let rel_path = sanitize_book_key(&key);
    let vpath = PathBuf::from(&rel_path);
    let probe = probe_epub_bytes(&bytes, &vpath)?;
    let cover_image = probe
        .cover
        .as_ref()
        .and_then(|c| decode_bytes_image(&c.media_type, &c.zip_path, &c.bytes));
    WEB_VAULT.with(|vault| {
        vault.borrow_mut().books.insert(
            rel_path.clone(),
            WebStoredBook {
                rel_path,
                bytes,
                probe,
                cover_image,
            },
        );
    });
    Ok(())
}

pub fn upsert_book(filename: &str, bytes: Vec<u8>) -> Result<String> {
    let rel_path = sanitize_book_key(filename);
    seed_book(rel_path.clone(), bytes.clone())?;
    js_save_book(&rel_path, &bytes);
    Ok(rel_path)
}

pub fn create_sample_book_stored() -> Result<String> {
    let bytes = create_sample_epub_bytes()?;
    upsert_book("Notes from the Signal.epub", bytes)
}

pub fn remove_book(rel_path: &str) {
    let removed = WEB_VAULT.with(|vault| vault.borrow_mut().books.remove(rel_path).is_some());
    if removed {
        js_delete_book(rel_path);
    }
}

pub fn load_library_store() -> LibraryStore {
    WEB_VAULT.with(|vault| {
        vault
            .borrow()
            .library_json
            .as_deref()
            .and_then(LibraryStore::from_json_str)
            .unwrap_or_default()
    })
}

pub fn save_library_store(store: &LibraryStore) {
    if let Ok(json) = store.to_json_pretty() {
        WEB_VAULT.with(|vault| {
            vault.borrow_mut().library_json = Some(json.clone());
        });
        js_save_library_json(&json);
    }
}

pub fn load_config() -> BookwormMobileConfig {
    WEB_VAULT.with(|vault| {
        vault
            .borrow()
            .config_json
            .as_deref()
            .and_then(|raw| serde_json::from_str::<BookwormMobileConfig>(raw).ok())
            .unwrap_or_default()
    })
}

pub fn save_config(cfg: &BookwormMobileConfig) {
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        WEB_VAULT.with(|vault| {
            vault.borrow_mut().config_json = Some(json.clone());
        });
        js_save_config_json(&json);
    }
}

pub fn scan_web_books(store: &LibraryStore) -> Vec<BookRecord> {
    let mut records: Vec<BookRecord> = WEB_VAULT.with(|vault| {
        vault
            .borrow()
            .books
            .values()
            .map(|entry| {
                build_book_record_from_probe(
                    entry.rel_path.clone(),
                    PathBuf::from(&entry.rel_path),
                    entry.probe.clone(),
                    store,
                )
            })
            .collect()
    });
    records.sort_by(|a, b| {
        a.display_title()
            .to_ascii_lowercase()
            .cmp(&b.display_title().to_ascii_lowercase())
    });
    records
}

pub fn cover_image_for(rel_path: &str) -> Option<Arc<gpui::Image>> {
    WEB_VAULT.with(|vault| {
        vault
            .borrow()
            .books
            .get(rel_path)
            .and_then(|b| b.cover_image.clone())
    })
}

pub fn notify_ready() {
    js_on_ready();
}

pub fn notify_error(msg: &str) {
    js_on_error(msg);
}

pub fn load_epub_book(rel_path: &str) -> Result<EpubBook> {
    WEB_VAULT.with(|vault| {
        let v = vault.borrow();
        let entry = v
            .books
            .get(rel_path)
            .ok_or_else(|| anyhow::anyhow!("EPUB not found in browser library: {rel_path}"))?;
        EpubBook::load_from_bytes(&entry.bytes, std::path::Path::new(&entry.rel_path))
    })
}

pub fn trigger_pick_epub_files() {
    js_pick_epub_files();
}

pub fn download_exported_markdown(filename: &str, content: &str) {
    js_download_text(filename, content);
}
