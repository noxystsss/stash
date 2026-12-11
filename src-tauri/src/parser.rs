use reqwest::Client;
use scraper::{Html, Selector};

fn clean_price_str(raw: &str) -> Option<f64> {
    let mut filtered: String = raw
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
        .collect();

    if let (Some(dot_idx), Some(comma_idx)) = (filtered.rfind('.'), filtered.rfind(',')) {
        if comma_idx < dot_idx {
            filtered.retain(|c| c != ',');
        } else {
            filtered.retain(|c| c != '.');
            filtered = filtered.replace(',', ".");
        }
    } else {
        filtered = filtered.replace(',', ".");
    }

    let value: f64 = filtered.parse().ok()?;
    if value.is_finite() && value > 0.0 {
        Some(value)
    } else {
        None
    }
}

fn detect_currency_multiplier(html: &str, rate_usd: f64, rate_eur: f64) -> f64 {
    let upper = html.to_uppercase();
    if upper.contains(r#""PRICECURRENCY":"USD""#)
        || upper.contains(r#""PRICECURRENCY": "USD""#)
        || upper.contains(r#"CONTENT="USD""#)
    {
        return rate_usd;
    }
    if upper.contains(r#""PRICECURRENCY":"EUR""#)
        || upper.contains(r#""PRICECURENCY": "EUR""#)
        || upper.contains(r#"CONTENT="EUR""#)
    {
        return rate_eur;
    }
    1.0
}

fn extract_price_from_json_text(text: &str) -> Option<f64> {
    let keys = [r#""finalPrice""#, r#""salePrice""#, r#""price""#];
    for key in keys {
        let mut search_start = 0;
        while let Some(pos) = text[search_start..].find(key) {
            let after_key = search_start + pos + key.len();
            let slice: String = text[after_key..].chars().take(40).collect();

            if let Some(colon_idx) = slice.find(':') {
                let raw_val = slice[colon_idx + 1..].trim_start().trim_start_matches('"');
                let num_str: String = raw_val
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
                    .collect();

                if let Some(val) = clean_price_str(&num_str) {
                    if val >= 10.0 {
                        return Some(val);
                    }
                }
            }
            search_start = after_key;
        }
    }
    None
}

fn extract_price_from_html(html: &str, rate_usd: f64, rate_eur: f64) -> Option<f64> {
    let document = Html::parse_document(html);
    let multiplier = detect_currency_multiplier(html, rate_usd, rate_eur);

    let meta_selectors = [
        r#"meta[property="product:price:amount"]"#,
        r#"meta[property="og:price:amount"]"#,
        r#"meta[itemprop="price"]"#,
    ];

    for sel_str in meta_selectors {
        if let Ok(selector) = Selector::parse(sel_str) {
            if let Some(el) = document.select(&selector).next() {
                if let Some(content) = el.value().attr("content") {
                    if let Some(price) = clean_price_str(content) {
                        return Some(price * multiplier);
                    }
                }
            }
        }
    }

    if let Ok(selector) = Selector::parse(r#"[itemprop="price"]"#) {
        for el in document.select(&selector) {
            if let Some(content) = el.value().attr("content") {
                if let Some(price) = clean_price_str(content) {
                    return Some(price * multiplier);
                }
            }
            let text = el.text().collect::<String>();
            if let Some(price) = clean_price_str(&text) {
                return Some(price * multiplier);
            }
        }
    }

    if let Ok(script_sel) = Selector::parse(r#"script[type="application/ld+json"]"#) {
        for script in document.select(&script_sel) {
            let json_text = script.text().collect::<String>();
            if let Some(price) = extract_price_from_json_text(&json_text) {
                return Some(price * multiplier);
            }
        }
    }

    extract_price_from_json_text(html).map(|p| p * multiplier)
}

#[cfg(desktop)]
async fn fetch_html_via_webview(app: &tauri::AppHandle, url: &str) -> Result<String, String> {
    use std::time::Duration;
    use tauri::{Listener, Manager, WebviewUrl, WebviewWindowBuilder};
    use tokio::sync::oneshot;
    use uuid::Uuid;

    let parsed_url: tauri::Url = url
        .parse()
        .map_err(|e| format!("Некорректный URL для WebView: {}", e))?;

    let label = format!("parser_{}", Uuid::new_v4().simple());
    let event_name = format!("scraped_{}", label);
    let (tx, rx) = oneshot::channel::<String>();
    let tx_mutex = std::sync::Mutex::new(Some(tx));

    let listener_id = app.listen(event_name.clone(), move |event| {
        if let Some(sender) = tx_mutex.lock().ok().and_then(|mut g| g.take()) {
            let _ = sender.send(event.payload().to_string());
        }
    });

    let init_script = format!(
        r#"
        window.addEventListener('DOMContentLoaded', () => {{
            setTimeout(() => {{
                if (window.__TAURI_INTERNALS__) {{
                    window.__TAURI_INTERNALS__.invoke('plugin:event|emit', {{
                        event: '{}',
                        payload: document.documentElement.outerHTML
                    }});
                }}
            }}, 3500);
        }});
        "#,
        event_name
    );

    let window = WebviewWindowBuilder::new(app, &label, WebviewUrl::External(parsed_url))
        .visible(false)
        .initialization_script(&init_script)
        .build()
        .map_err(|e| format!("Не удалось запустить фоновый WebView: {}", e))?;

    let result = tokio::time::timeout(Duration::from_secs(12), rx).await;

    app.unlisten(listener_id);
    if let Some(win) = app.get_webview_window(&label) {
        let _ = win.close();
    } else {
        let _ = window.close();
    }

    match result {
        Ok(Ok(raw_json_payload)) => {
            serde_json::from_str::<String>(&raw_json_payload).or(Ok(raw_json_payload))
        }
        _ => Err(String::from("Таймаут загрузки страницы в фоновом WebView")),
    }
}

pub async fn fetch_price_from_url(
    app: &tauri::AppHandle,
    client: &Client,
    url: &str,
    rate_usd: f64,
    rate_eur: f64,
) -> Result<f64, String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("http://") && !trimmed.starts_with("https://") {
        return Err(String::from(
            "Ссылка должна начинаться с http:// или https://",
        ));
    }

    let fast_html = match client
        .get(trimmed)
        .header(
            reqwest::header::USER_AGENT,
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
        )
        .header(reqwest::header::ACCEPT_LANGUAGE, "ru-RU,ru;q=0.9,en-US;q=0.8")
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => resp.text().await.ok(),
        _ => None,
    };

    if let Some(ref html) = fast_html {
        if let Some(price) = extract_price_from_html(html, rate_usd, rate_eur) {
            return Ok(price);
        }
    }

    #[cfg(desktop)]
    {
        let wv_html = fetch_html_via_webview(app, trimmed).await?;
        if let Some(price) = extract_price_from_html(&wv_html, rate_usd, rate_eur) {
            return Ok(price);
        }
    }

    let _ = app;
    Err(String::from(
        "Цена не найдена на странице (возможно, капча магазина). Укажите цену вручную",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clean_price_formats_and_utf8() {
        assert_eq!(clean_price_str("1 299,50 ₽"), Some(1299.5));
        assert_eq!(clean_price_str("1,299.00"), Some(1299.0));
        let sample = r#"{"price": 45990, "title": "Видеокарта игровая супер мощная кириллица"}"#;
        assert_eq!(extract_price_from_json_text(sample), Some(45990.0));
    }
}
