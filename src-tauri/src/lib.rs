mod goal;
mod parser;

use goal::Goal;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager, State};

const RATES_CACHE_TTL_SECS: u64 = 7200; // 2 часа

#[derive(Deserialize)]
struct CbrResponse {
    #[serde(rename = "Valute")]
    valute: Valutes,
}

#[derive(Deserialize)]
struct Valutes {
    #[serde(rename = "USD")]
    usd: CurrencyItem,
    #[serde(rename = "EUR")]
    eur: CurrencyItem,
}

#[derive(Deserialize)]
struct CurrencyItem {
    #[serde(rename = "Value")]
    value: f64,
}

#[derive(Serialize, Deserialize, Clone)]
struct CashflowEntry {
    amount_rub: f64,
    timestamp_secs: u64,
}

#[derive(Serialize, Deserialize, Clone)]
struct PersistedData {
    goals: Vec<Goal>,
    last_rates: (f64, f64),
    #[serde(default)]
    rates_updated_at: u64,
    #[serde(default)]
    cashflow_log: Vec<CashflowEntry>,
}

impl Default for PersistedData {
    fn default() -> Self {
        Self {
            goals: Vec::new(),
            last_rates: (82.0, 90.0),
            rates_updated_at: 0,
            cashflow_log: Vec::new(),
        }
    }
}

#[derive(Serialize)]
struct StatusBarSummary {
    total_goals: usize,
    active_goals: usize,
    total_target_rub: f64,
    total_saved_rub: f64,
    overall_percent: f64,
    usd_rate: f64,
    eur_rate: f64,
}

#[derive(Serialize)]
struct CalculationResult {
    total_goals: usize,
    remaining_rub: f64,
    effective_monthly_rub: f64,
    is_auto_pace: bool,
    months_needed: u32,
    is_over_ten_years: bool,
    usd_rate: f64,
    eur_rate: f64,
    is_cached_rates: bool,
}

#[derive(Serialize, Deserialize)]
struct CloudRoomRow {
    room_code: String,
    payload: PersistedData,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn to_rub(amount: f64, currency: &str, rates: (f64, f64)) -> f64 {
    match currency.to_uppercase().as_str() {
        "USD" => amount * rates.0,
        "EUR" => amount * rates.1,
        _ => amount,
    }
}

fn calc_avg_monthly_pace(log: &[CashflowEntry], fallback_saved_rub: f64) -> f64 {
    if log.is_empty() {
        return fallback_saved_rub.max(0.0);
    }
    let net_sum: f64 = log.iter().map(|e| e.amount_rub).sum();
    if net_sum <= 0.0 {
        return 0.0;
    }
    let first_ts = log.iter().map(|e| e.timestamp_secs).min().unwrap_or(0);
    let elapsed_secs = now_secs().saturating_sub(first_ts) as f64;
    let elapsed_months = (elapsed_secs / (30.0 * 86_400.0)).max(1.0);
    net_sum / elapsed_months
}

fn load_from_disk(path: &Path) -> PersistedData {
    let Ok(content) = fs::read_to_string(path) else {
        return PersistedData::default();
    };

    match serde_json::from_str(&content) {
        Ok(data) => data,
        Err(_) => {
            let backup_path = path.with_extension("json.bak");
            let _ = fs::copy(path, backup_path);
            PersistedData::default()
        }
    }
}

async fn save_to_disk_atomic(
    write_lock: &tokio::sync::Mutex<()>,
    path: PathBuf,
    snapshot: PersistedData,
) -> Result<(), String> {
    let _guard = write_lock.lock().await;
    tauri::async_runtime::spawn_blocking(move || {
        let json = serde_json::to_string_pretty(&snapshot).map_err(|e| e.to_string())?;
        let tmp_path = path.with_extension("json.tmp");
        fs::write(&tmp_path, json).map_err(|e| e.to_string())?;
        fs::rename(&tmp_path, &path).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

async fn fetch_rates(client: &Client) -> Result<(f64, f64), String> {
    let url = "https://cbr-xml-daily.ru/daily_json.js";
    let response = client.get(url).send().await.map_err(|e| e.to_string())?;
    let data: CbrResponse = response.json().await.map_err(|e| e.to_string())?;

    Ok((data.valute.usd.value, data.valute.eur.value))
}

struct AppState {
    data: Mutex<PersistedData>,
    write_lock: tokio::sync::Mutex<()>,
    data_path: PathBuf,
    http_client: Client,
}

#[tauri::command]
fn get_goals(state: State<'_, AppState>) -> Result<Vec<Goal>, String> {
    let data = state.data.lock().map_err(|e| e.to_string())?;
    Ok(data.goals.clone())
}

#[tauri::command]
fn get_status_summary(state: State<'_, AppState>) -> Result<StatusBarSummary, String> {
    let data = state.data.lock().map_err(|e| e.to_string())?;
    let (usd_rate, eur_rate) = data.last_rates;

    let total_goals = data.goals.len();
    let active_goals = data
        .goals
        .iter()
        .filter(|g| g.status == goal::GoalStatus::Active)
        .count();

    let mut total_target_rub = 0.0;
    let mut total_saved_rub = 0.0;

    for g in data.goals.iter() {
        total_target_rub += g.price_rub;
        let left = g.remaining_rub(usd_rate, eur_rate);
        total_saved_rub += (g.price_rub - left).max(0.0);
    }

    let overall_percent = if total_target_rub > 0.0 {
        ((total_saved_rub / total_target_rub) * 100.0).min(100.0)
    } else {
        0.0
    };

    Ok(StatusBarSummary {
        total_goals,
        active_goals,
        total_target_rub,
        total_saved_rub,
        overall_percent,
        usd_rate,
        eur_rate,
    })
}

#[tauri::command]
async fn add_goal(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
    price_rub: Option<f64>,
    currency: Option<String>,
    url: Option<String>,
) -> Result<String, String> {
    let clean_name = name.trim().to_string();
    if clean_name.is_empty() {
        return Err(String::from("Введите название цели"));
    }

    let clean_url = url.map(|u| u.trim().to_string()).filter(|u| !u.is_empty());

    let (usd_rate, eur_rate) = {
        let data = state.data.lock().map_err(|e| e.to_string())?;
        data.last_rates
    };

    let resolved_price = match (price_rub, &clean_url) {
        (Some(p), _) => {
            if !p.is_finite() || p <= 0.0 {
                return Err(String::from(
                    "Цена должна быть корректным числом больше нуля",
                ));
            }
            let curr = currency.unwrap_or_else(|| String::from("RUB"));
            to_rub(p, &curr, (usd_rate, eur_rate))
        }
        (None, Some(link)) => {
            parser::fetch_price_from_url(&app, &state.http_client, link, usd_rate, eur_rate).await?
        }
        (None, None) => {
            return Err(String::from("Укажите цену или вставьте ссылку на товар"));
        }
    };

    let (snapshot, count) = {
        let mut data = state.data.lock().map_err(|e| e.to_string())?;
        data.goals.push(Goal::new(
            clean_name.clone(),
            resolved_price,
            clean_url,
            0.0,
            0.0,
            0.0,
        ));
        (data.clone(), data.goals.len())
    };

    save_to_disk_atomic(&state.write_lock, state.data_path.clone(), snapshot).await?;

    Ok(format!(
        "Цель '{}' ({:.0} ₽) добавлена! Всего целей: {}",
        clean_name, resolved_price, count
    ))
}

#[tauri::command]
async fn deposit_goal(
    state: State<'_, AppState>,
    id: String,
    amount: f64,
    currency: String,
) -> Result<String, String> {
    if !amount.is_finite() || amount <= 0.0 {
        return Err(String::from("Сумма пополнения должна быть больше нуля"));
    }

    let (snapshot, status_msg) = {
        let mut data = state.data.lock().map_err(|e| e.to_string())?;
        let rates = data.last_rates;

        let goal = data
            .goals
            .iter_mut()
            .find(|g| g.id == id)
            .ok_or_else(|| String::from("Цель не найдена"))?;

        goal.add_funds(amount, &currency, rates.0, rates.1)?;
        let goal_name = goal.name.clone();
        let goal_status = goal.status.clone();

        data.cashflow_log.push(CashflowEntry {
            amount_rub: to_rub(amount, &currency, rates),
            timestamp_secs: now_secs(),
        });

        let msg = format!(
            "Пополнено на {:.2} {}! Статус цели '{}': {:?}",
            amount,
            currency.to_uppercase(),
            goal_name,
            goal_status
        );
        (data.clone(), msg)
    };

    save_to_disk_atomic(&state.write_lock, state.data_path.clone(), snapshot).await?;
    Ok(status_msg)
}

#[tauri::command]
async fn withdraw_goal(
    state: State<'_, AppState>,
    id: String,
    amount: f64,
    currency: String,
) -> Result<String, String> {
    if !amount.is_finite() || amount <= 0.0 {
        return Err(String::from("Сумма снятия должна быть больше нуля"));
    }

    let (snapshot, status_msg) = {
        let mut data = state.data.lock().map_err(|e| e.to_string())?;
        let rates = data.last_rates;

        let goal = data
            .goals
            .iter_mut()
            .find(|g| g.id == id)
            .ok_or_else(|| String::from("Цель не найдена"))?;

        goal.withdraw_funds(amount, &currency, rates.0, rates.1)?;
        let goal_name = goal.name.clone();

        data.cashflow_log.push(CashflowEntry {
            amount_rub: -to_rub(amount, &currency, rates),
            timestamp_secs: now_secs(),
        });

        let msg = format!(
            "Снято {:.2} {} с цели '{}'",
            amount,
            currency.to_uppercase(),
            goal_name
        );
        (data.clone(), msg)
    };

    save_to_disk_atomic(&state.write_lock, state.data_path.clone(), snapshot).await?;
    Ok(status_msg)
}

#[tauri::command]
async fn update_goal_price(
    state: State<'_, AppState>,
    id: String,
    new_price_rub: f64,
) -> Result<String, String> {
    let (snapshot, goal_name) = {
        let mut data = state.data.lock().map_err(|e| e.to_string())?;
        let rates = data.last_rates;

        let goal = data
            .goals
            .iter_mut()
            .find(|g| g.id == id)
            .ok_or_else(|| String::from("Цель не найдена"))?;
        goal.update_price(new_price_rub, rates.0, rates.1)?;
        let goal_name = goal.name.clone();
        (data.clone(), goal_name)
    };
    save_to_disk_atomic(&state.write_lock, state.data_path.clone(), snapshot).await?;
    Ok(format!(
        "Цена цели '{}' обновлена: {:.0} ₽",
        goal_name, new_price_rub
    ))
}
#[tauri::command]
async fn refresh_goal_price_by_url(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    url: Option<String>,
) -> Result<String, String> {
    let (target_url, rates) = {
        let data = state.data.lock().map_err(|e| e.to_string())?;
        let goal = data
            .goals
            .iter()
            .find(|g| g.id == id)
            .ok_or_else(|| String::from("Цель не найдена"))?;
        let custom_url = url.map(|u| u.trim().to_string()).filter(|u| !u.is_empty());
        let resolved_url = custom_url
            .or_else(|| goal.url.clone())
            .ok_or_else(|| String::from("У этой цели не указана ссылка на товар"))?;
        (resolved_url, data.last_rates)
    };
    let parsed_price =
        parser::fetch_price_from_url(&app, &state.http_client, &target_url, rates.0, rates.1)
            .await?;
    let (snapshot, goal_name) = {
        let mut data = state.data.lock().map_err(|e| e.to_string())?;
        let rates = data.last_rates;
        let goal = data
            .goals
            .iter_mut()
            .find(|g| g.id == id)
            .ok_or_else(|| String::from("Цель не найдена"))?;
        goal.url = Some(target_url);
        goal.update_price(parsed_price, rates.0, rates.1)?;
        let goal_name = goal.name.clone();
        (data.clone(), goal_name)
    };
    save_to_disk_atomic(&state.write_lock, state.data_path.clone(), snapshot).await?;
    Ok(format!(
        "Цена '{}' обновлена с сайта: {:.0} ₽",
        goal_name, parsed_price
    ))
}
#[tauri::command]
async fn delete_goal(state: State<'_, AppState>, id: String) -> Result<String, String> {
    let snapshot = {
        let mut data = state.data.lock().map_err(|e| e.to_string())?;
        let prev_len = data.goals.len();
        data.goals.retain(|g| g.id != id);
        if data.goals.is_empty() {
            data.cashflow_log.clear();
        }

        if data.goals.len() == prev_len {
            return Err(String::from("Цель не найдена"));
        }
        data.clone()
    };
    save_to_disk_atomic(&state.write_lock, state.data_path.clone(), snapshot).await?;
    Ok(String::from("Цель удалена"))
}
#[tauri::command]
async fn calculate_goal(
    state: State<'_, AppState>,
    monthly: Option<f64>,
    force_refresh: Option<bool>,
) -> Result<CalculationResult, String> {
    if let Some(m) = monthly {
        if !m.is_finite() {
            return Err(String::from("Некорректное значение ежемесячного взноса"));
        }
    }
    let now = now_secs();
    let need_fetch = {
        let data = state.data.lock().map_err(|e| e.to_string())?;
        force_refresh.unwrap_or(false)
            || now.saturating_sub(data.rates_updated_at) >= RATES_CACHE_TTL_SECS
    };
    let fetched = if need_fetch {
        Some(fetch_rates(&state.http_client).await)
    } else {
        None
    };
    let (usd_rate, eur_rate, is_cached, snapshot, should_save) = {
        let mut data = state.data.lock().map_err(|e| e.to_string())?;
        let (usd, eur, cached_flag, save_flag) = match fetched {
            Some(Ok((u, e))) => {
                data.last_rates = (u, e);
                data.rates_updated_at = now;
                for g in data.goals.iter_mut() {
                    g.sync_status(u, e);
                }
                (u, e, false, true)
            }
            Some(Err(_)) => (data.last_rates.0, data.last_rates.1, true, false),
            None => (data.last_rates.0, data.last_rates.1, false, false),
        };
        (usd, eur, cached_flag, data.clone(), save_flag)
    };
    if should_save {
        let _ =
            save_to_disk_atomic(&state.write_lock, state.data_path.clone(), snapshot.clone()).await;
    }
    let mut total_left = 0.0;
    let mut total_saved = 0.0;
    for goal in snapshot.goals.iter() {
        let left = goal.remaining_rub(usd_rate, eur_rate);
        total_left += left;
        total_saved += (goal.price_rub - left).max(0.0);
    }
    let (effective_monthly, is_auto_pace) = match monthly {
        Some(m) if m > 0.0 => (m, false),
        _ => (
            calc_avg_monthly_pace(&snapshot.cashflow_log, total_saved),
            true,
        ),
    };
    let months = if effective_monthly > 0.0 {
        (total_left.max(0.0) / effective_monthly).ceil() as u32
    } else {
        0
    };
    Ok(CalculationResult {
        total_goals: snapshot.goals.len(),
        remaining_rub: total_left,
        effective_monthly_rub: effective_monthly,
        is_auto_pace,
        months_needed: months,
        is_over_ten_years: months > 120,
        usd_rate,
        eur_rate,
        is_cached_rates: is_cached,
    })
}
#[tauri::command]
async fn sync_cloud_push(
    state: State<'_, AppState>,
    supabase_url: String,
    supabase_key: String,
    room_code: String,
) -> Result<String, String> {
    let base_url = supabase_url.trim().trim_end_matches('/');
    let code = room_code.trim();
    if base_url.is_empty() || supabase_key.trim().is_empty() || code.is_empty() {
        return Err(String::from("Заполните URL, ключ Supabase и код комнаты"));
    }
    let snapshot = {
        let data = state.data.lock().map_err(|e| e.to_string())?;
        data.clone()
    };
    let endpoint = format!("{}/rest/v1/stash_rooms?on_conflict=room_code", base_url);
    let body = CloudRoomRow {
        room_code: code.to_string(),
        payload: snapshot,
    };
    let resp = state
        .http_client
        .post(&endpoint)
        .header("apikey", supabase_key.trim())
        .header("Authorization", format!("Bearer {}", supabase_key.trim()))
        .header("Content-Type", "application/json")
        .header("Prefer", "resolution=merge-duplicates")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Ошибка сети при выгрузке в облако: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("Supabase вернул ошибку: {}", resp.status()));
    }
    Ok(format!("Данные выгружены в облако (комната '{}')", code))
}
#[tauri::command]
async fn sync_cloud_pull(
    state: State<'_, AppState>,
    supabase_url: String,
    supabase_key: String,
    room_code: String,
) -> Result<String, String> {
    let base_url = supabase_url.trim().trim_end_matches('/');
    let code = room_code.trim();
    if base_url.is_empty() || supabase_key.trim().is_empty() || code.is_empty() {
        return Err(String::from("Заполните URL, ключ Supabase и код комнаты"));
    }
    let endpoint = format!(
        "{}/rest/v1/stash_rooms?room_code=eq.{}&select=room_code,payload",
        base_url, code
    );
    let resp = state
        .http_client
        .get(&endpoint)
        .header("apikey", supabase_key.trim())
        .header("Authorization", format!("Bearer {}", supabase_key.trim()))
        .send()
        .await
        .map_err(|e| format!("Ошибка сети при загрузке из облака: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("Supabase вернул ошибку: {}", resp.status()));
    }
    let rows: Vec<CloudRoomRow> = resp
        .json()
        .await
        .map_err(|e| format!("Ошибка разбора ответа Supabase: {}", e))?;
    let remote = rows
        .into_iter()
        .next()
        .ok_or_else(|| format!("Комната '{}' не найдена в облаке", code))?;
    {
        let mut data = state.data.lock().map_err(|e| e.to_string())?;
        *data = remote.payload.clone();
    }
    save_to_disk_atomic(&state.write_lock, state.data_path.clone(), remote.payload).await?;
    Ok(format!("Данные загружены из облака (комната '{}')", code))
}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_dir = app
                .path()
                .app_data_dir()
                .expect("не удалось получить папку данных приложения");
            fs::create_dir_all(&app_dir).ok();
            let data_path = app_dir.join("stash_data.json");
            let initial_data = load_from_disk(&data_path);
            let http_client = Client::builder()
                .cookie_store(true)
                .timeout(Duration::from_secs(6))
                .build()
                .expect("не удалось создать HTTP-клиент");
            app.manage(AppState {
                data: Mutex::new(initial_data),
                write_lock: tokio::sync::Mutex::new(()),
                data_path,
                http_client,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_goals,
            get_status_summary,
            add_goal,
            deposit_goal,
            withdraw_goal,
            update_goal_price,
            refresh_goal_price_by_url,
            delete_goal,
            calculate_goal,
            sync_cloud_push,
            sync_cloud_pull
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
