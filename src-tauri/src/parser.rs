use reqwest::Client;
use scraper::{Html, Selector};

/// чистит строку с ценой (например, "119 999 ₽" или "119999.00") и превращает в f64
fn clean_price_str(raw: &str) -> Option<f64> {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
        .map(|c| if c == ',' { '.' } else { c })
        .collect();

    let value: f64 = cleaned.parse().ok()?;
    if value > 0.0 { Some(value) } else { None }
}

/// пытается вытащить цену из HTML-документа через стандартные мета-теги и Schema.org
fn extract_price_from_html(html: &str) -> Option<f64> {
    let document = Html::parse_document(html);

    // 1. OpenGraph и Schema.org мета-теги (атрибут content)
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
                        return Some(price);
                    }
                }
            }
        }
    }

    // 2. HTML-элементы с атрибутом itemprop="price"
    if let Ok(selector) = Selector::parse(r#"[itemprop="price"]"#) {
        for el in document.select(&selector) {
            if let Some(content) = el.value().attr("content") {
                if let Some(price) = clean_price_str(content) {
                    return Some(price);
                }
            }
            let text = el.text().collect::<String>();
            if let Some(price) = clean_price_str(&text) {
                return Some(price);
            }
        }
    }

    extract_price_from_json_text(html)
}

/// Загружает страницу по URL и возвращает актуальную цену товара в рублях
pub async fn fetch_price_from_url(client: &Client, url: &str) -> Result<f64, String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("http://") && !trimmed.starts_with("https://") {
        return Err(String::from(
            "Ссылка должна начинаться с http:// или https://",
        ));
    }

    let response = client
        .get(trimmed)
        .header(
            reqwest::header::USER_AGENT,
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
        )
        .header(reqwest::header::ACCEPT_LANGUAGE, "ru-RU,ru;q=0.9,en-US;q=0.8")
        .send()
        .await
        .map_err(|e| format!("Ошибка сети при загрузке страницы: {}", e))?;

    if !response.status().is_success() {
        return Err(format!(
            "Магазин отклонил запрос (код {}). Введите цену вручную",
            response.status()
        ));
    }

    let html = response
        .text()
        .await
        .map_err(|e| format!("Не удалось прочитать ответ страницы: {}", e))?;

    extract_price_from_html(&html).ok_or_else(|| {
        String::from("Цена не найдена в разметке страницы (возможно, защита от ботов). Обновите цену вручную")
    })
}

fn extract_price_from_json_text(text: &str) -> Option<f64> {
    let keys = [r#""finalPrice""#, r#""salePrice""#, r#""price""#];
    for key in keys {
        let mut search_start = 0;
        while let Some(pos) = text[search_start..].find(key) {
            let after_key = search_start + pos + key.len();
            let slice = &text[after_key..text.len().min(after_key + 40)];
            if let Some(colon_idx) = slice.find(':') {
                let raw_val = slice[colon_idx + 1..].trim_start().trim_start_matches('"');
                let num_str: String = raw_val
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
                    .map(|c| if c == ',' { '.' } else { c })
                    .collect();
                if let Ok(val) = num_str.parse::<f64>() {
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
