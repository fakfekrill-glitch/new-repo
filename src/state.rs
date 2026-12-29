use crate::models::PortfolioData;
use js_sys::Function;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::Response;

const MAX_PROJECTS_JSON_BYTES: usize = 256 * 1024;
const MAX_HASH_LEN: usize = 128;

pub fn set_document_title(title: &str) {
    if let Some(document) = web_sys::window().and_then(|w| w.document()) {
        document.set_title(title);
    }
}

pub fn set_document_lang(lang: &str) {
    if let Some(root) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
    {
        let _ = root.set_attribute("lang", lang);
    }
}

pub async fn fetch_portfolio_data() -> Result<PortfolioData, String> {
    let window = web_sys::window().ok_or_else(|| {
        "Objek window browser tidak tersedia untuk memuat berkas proyek.".to_string()
    })?;

    let resp_value = JsFuture::from(window.fetch_with_str("/projects.json"))
        .await
        .map_err(|_| {
            "Gagal menghubungi /projects.json. Periksa koneksi jaringan atau pastikan server statis berjalan."
                .to_string()
        })?;

    let resp: Response = resp_value.dyn_into().map_err(|_| {
        "Respons dari /projects.json tidak dapat dibaca sebagai respons HTTP.".to_string()
    })?;

    if !resp.ok() {
        return Err(format!(
            "Permintaan /projects.json gagal dengan status HTTP {}. Pastikan berkas public/projects.json tersedia di hasil build.",
            resp.status()
        ));
    }

    let text_promise = resp
        .text()
        .map_err(|_| "Gagal membaca isi teks dari /projects.json.".to_string())?;
    let text_value = JsFuture::from(text_promise)
        .await
        .map_err(|_| "Gagal menyelesaikan pembacaan /projects.json.".to_string())?;
    let text = text_value
        .as_string()
        .ok_or_else(|| "Format teks /projects.json tidak valid.".to_string())?;
    if text.len() > MAX_PROJECTS_JSON_BYTES {
        return Err(
            "Ukuran /projects.json melebihi batas aman 256 KiB.".to_string(),
        );
    }

    serde_json::from_str::<PortfolioData>(&text).map_err(|err| {
        let detail: String = err.to_string().chars().take(160).collect();
        format!(
            "Struktur JSON pada /projects.json tidak sesuai skema: {}. Periksa koma, tanda kutip, atau nama properti.",
            detail
        )
    })
}

pub async fn copy_text_to_clipboard(text: &str) -> Result<(), String> {
    let window = web_sys::window()
        .ok_or_else(|| "Clipboard tidak tersedia di lingkungan ini.".to_string())?;
    let navigator: JsValue = window.navigator().into();

    let clipboard = js_sys::Reflect::get(&navigator, &JsValue::from_str("clipboard"))
        .map_err(|_| "Browser membatasi akses clipboard.".to_string())?;
    if clipboard.is_undefined() || clipboard.is_null() {
        return Err(
            "API clipboard tidak tersedia. Silakan salin draf secara manual dari kotak pratinjau."
                .to_string(),
        );
    }

    let write_fn = js_sys::Reflect::get(&clipboard, &JsValue::from_str("writeText"))
        .map_err(|_| "Fungsi writeText tidak tersedia di clipboard browser.".to_string())?
        .dyn_into::<Function>()
        .map_err(|_| "API clipboard browser tidak kompatibel.".to_string())?;

    let promise_value = write_fn
        .call1(&clipboard, &JsValue::from_str(text))
        .map_err(|_| "Permintaan menyalin teks ditolak browser.".to_string())?;
    let promise: js_sys::Promise = promise_value
        .dyn_into()
        .map_err(|_| "Respons penyalinan clipboard tidak valid.".to_string())?;

    JsFuture::from(promise).await.map_err(|_| {
        "Izin clipboard ditolak browser. Silakan salin draf secara manual dari kotak pratinjau."
            .to_string()
    })?;

    Ok(())
}

pub fn encode_uri_component(text: &str) -> String {
    js_sys::encode_uri_component(text)
        .as_string()
        .unwrap_or_default()
}

pub fn read_location_hash() -> String {
    web_sys::window()
        .and_then(|w| w.location().hash().ok())
        .unwrap_or_default()
}

pub fn replace_location_hash(hash: Option<&str>) -> Option<String> {
    let window = web_sys::window()?;
    let location = window.location();
    let pathname = location.pathname().unwrap_or_else(|_| "/".to_string());
    let safe_path = if pathname.starts_with('/') && !pathname.starts_with("//") && !pathname.contains('\\') {
        pathname
    } else {
        "/".to_string()
    };
    let search = location.search().unwrap_or_default();
    let origin = location.origin().unwrap_or_default();

    let next_relative = match hash {
        Some(h) if !h.is_empty() && h.len() <= MAX_HASH_LEN && h.starts_with('#') => {
            format!("{}{}{}", safe_path, search, h)
        }
        _ => format!("{}{}", safe_path, search),
    };

    if let Ok(history) = window.history() {
        let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&next_relative));
    }

    Some(format!("{}{}", origin, next_relative))
}

pub fn build_deep_link_url(hash: &str) -> Option<String> {
    let window = web_sys::window()?;
    let location = window.location();
    let origin = location.origin().ok()?;
    let pathname = location.pathname().unwrap_or_else(|_| "/".to_string());
    let search = location.search().unwrap_or_default();
    Some(format!("{}{}{}{}", origin, pathname, search, hash))
}
