mod goal;
mod parser;

use goal::Goal;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{Manager, State};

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

#[derive(Serialize, Deserialize)]
struct PersistedData {
    goals: Vec<Goal>,
    last_rates: (f64, f64),
    #[serde(default)]
    cashflow_log: Vec<CashflowEntry>,
}

impl Default for PersistedData {
    fn default() -> Self {
        Self {
            goals: Vec::new(),
            last_rates: (82.0, 90.0),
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

async fn save_to_disk_async(
    path: PathBuf,
    goals: Vec<Goal>,
    last_rates: (f64, f64),
    cashflow_log: Vec<CashflowEntry>,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let data = PersistedData {
            goals,
            last_rates,
            cashflow_log,
        };
        let json = serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

async fn fetch_rates(client: &Client) -> Result<(f64, f64), String> {
    let url = "https://www.cbr-xml-daily.ru/daily_json.js";
    let response = client.get(url).send().await.map_err(|e| e.to_string())?;
    let data: CbrResponse = response.json().await.map_err(|e| e.to_string())?;

    Ok((data.valute.usd.value, data.valute.eur.value))
}

struct AppState {
    goals: Mutex<Vec<Goal>>,
    last_rates: Mutex<(f64, f64)>,
    cashflow_log: Mutex<Vec<CashflowEntry>>,
    data_path: PathBuf,
    http_client: Client,
}

#[tauri::command]
fn get_goals(state: State<'_, AppState>) -> Result<Vec<Goal>, String> {
    let goals = state.goals.lock().map_err(|e| e.to_string())?;
    Ok(goals.clone())
}

#[tauri::command]
fn get_status_summary(state: State<'_, AppState>) -> Result<StatusBarSummary, String> {
    let goals = state.goals.lock().map_err(|e| e.to_string())?;
    let rates = state.last_rates.lock().map_err(|e| e.to_string())?;

    let total_goals = goals.len();
    let active_goals = goals
        .iter()
        .filter(|g| g.status == goal::GoalStatus::Active)
        .count();

    let mut total_target_rub = 0.0;
    let mut total_saved_rub = 0.0;

    for g in goals.iter() {
        total_target_rub += g.price_rub;
        let left = g.remaining_rub(rates.0, rates.1);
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
        usd_rate: rates.0,
        eur_rate: rates.1,
    })
}

#[tauri::command]
async fn add_goal(
    state: State<'_, AppState>,
    name: String,
    price_rub: f64,
) -> Result<String, String> {
    if price_rub <= 0.0 {
        return Err(String::from("Цена должна быть больше нуля"));
    }

    let (goals_snapshot, rates_snapshot, log_snapshot, count) = {
        let mut goals = state.goals.lock().map_err(|e| e.to_string())?;
        let rates = state.last_rates.lock().map_err(|e| e.to_string())?;
        let log = state.cashflow_log.lock().map_err(|e| e.to_string())?;

        goals.push(Goal::new(name.clone(), price_rub, 0.0, 0.0, 0.0));
        (goals.clone(), *rates, log.clone(), goals.len())
    };

    save_to_disk_async(
        state.data_path.clone(),
        goals_snapshot,
        rates_snapshot,
        log_snapshot,
    )
    .await?;

    Ok(format!(
        "Цель '{}' ({:.0} ₽) добавлена! Всего целей: {}",
        name, price_rub, count
    ))
}

#[tauri::command]
async fn deposit_goal(
    state: State<'_, AppState>,
    id: String,
    amount: f64,
    currency: String,
) -> Result<String, String> {
    if amount <= 0.0 {
        return Err(String::from("Сумма пополнения должна быть больше нуля"));
    }

    let (goals_snapshot, rates_snapshot, log_snapshot, status_msg) = {
        let mut goals = state.goals.lock().map_err(|e| e.to_string())?;
        let rates = state.last_rates.lock().map_err(|e| e.to_string())?;
        let mut log = state.cashflow_log.lock().map_err(|e| e.to_string())?;

        let goal = goals
            .iter_mut()
            .find(|g| g.id == id)
            .ok_or_else(|| String::from("Цель не найдена"))?;

        goal.add_funds(amount, &currency, rates.0, rates.1)?;
        log.push(CashflowEntry {
            amount_rub: to_rub(amount, &currency, *rates),
            timestamp_secs: now_secs(),
        });

        let msg = format!(
            "Пополнено на {:.2} {}! Статус цели '{}': {:?}",
            amount,
            currency.to_uppercase(),
            goal.name,
            goal.status
        );
        (goals.clone(), *rates, log.clone(), msg)
    };

    save_to_disk_async(
        state.data_path.clone(),
        goals_snapshot,
        rates_snapshot,
        log_snapshot,
    )
    .await?;
    Ok(status_msg)
}

#[tauri::command]
async fn withdraw_goal(
    state: State<'_, AppState>,
    id: String,
    amount: f64,
    currency: String,
) -> Result<String, String> {
    if amount <= 0.0 {
        return Err(String::from("Сумма снятия должна быть больше нуля"));
    }

    let (goals_snapshot, rates_snapshot, log_snapshot, status_msg) = {
        let mut goals = state.goals.lock().map_err(|e| e.to_string())?;
        let rates = state.last_rates.lock().map_err(|e| e.to_string())?;
        let mut log = state.cashflow_log.lock().map_err(|e| e.to_string())?;

        let goal = goals
            .iter_mut()
            .find(|g| g.id == id)
            .ok_or_else(|| String::from("Цель не найдена"))?;

        goal.withdraw_funds(amount, &currency, rates.0, rates.1)?;
        log.push(CashflowEntry {
            amount_rub: -to_rub(amount, &currency, *rates),
            timestamp_secs: now_secs(),
        });

        let msg = format!(
            "Снято {:.2} {} с цели '{}'",
            amount,
            currency.to_uppercase(),
            goal.name
        );
        (goals.clone(), *rates, log.clone(), msg)
    };

    save_to_disk_async(
        state.data_path.clone(),
        goals_snapshot,
        rates_snapshot,
        log_snapshot,
    )
    .await?;
    Ok(status_msg)
}

#[tauri::command]
async fn update_goal_price(
    state: State<'_, AppState>,
    id: String,
    new_price_rub: f64,
) -> Result<String, String> {
    let (goals_snapshot, rates_snapshot, log_snapshot, goal_name) = {
        let mut goals = state.goals.lock().map_err(|e| e.to_string())?;
        let rates = state.last_rates.lock().map_err(|e| e.to_string())?;
        let log = state.cashflow_log.lock().map_err(|e| e.to_string())?;

        let goal = goals
            .iter_mut()
            .find(|g| g.id == id)
            .ok_or_else(|| String::from("Цель не найдена"))?;

        goal.update_price(new_price_rub)?;
        let goal_name = goal.name.clone();
        (goals.clone(), *rates, log.clone(), goal_name)
    };

    save_to_disk_async(
        state.data_path.clone(),
        goals_snapshot,
        rates_snapshot,
        log_snapshot,
    )
    .await?;
    Ok(format!(
        "Цена цели '{}' обновлена: {:.0} ₽",
        goal_name, new_price_rub
    ))
}

#[tauri::command]
async fn refresh_goal_price_by_url(
    state: State<'_, AppState>,
    id: String,
    url: String,
) -> Result<String, String> {
    let parsed_price = parser::fetch_price_from_url(&state.http_client, &url).await?;

    let (goals_snapshot, rates_snapshot, log_snapshot, goal_name) = {
        let mut goals = state.goals.lock().map_err(|e| e.to_string())?;
        let rates = state.last_rates.lock().map_err(|e| e.to_string())?;
        let log = state.cashflow_log.lock().map_err(|e| e.to_string())?;
        let goal = goals
            .iter_mut()
            .find(|g| g.id == id)
            .ok_or_else(|| String::from("Цель не найдена"))?;
        goal.update_price(parsed_price)?;
        let goal_name = goal.name.clone();
        (goals.clone(), *rates, log.clone(), goal_name)
    };
    save_to_disk_async(
        state.data_path.clone(),
        goals_snapshot,
        rates_snapshot,
        log_snapshot,
    )
    .await?;
    Ok(format!(
        "Цена '{}' обновлена с сайта: {:.0} ₽",
        goal_name, parsed_price
    ))
}
#[tauri::command]
async fn delete_goal(state: State<'_, AppState>, id: String) -> Result<String, String> {
    let (goals_snapshot, rates_snapshot, log_snapshot) = {
        let mut goals = state.goals.lock().map_err(|e| e.to_string())?;
        let rates = state.last_rates.lock().map_err(|e| e.to_string())?;
        let log = state.cashflow_log.lock().map_err(|e| e.to_string())?;
        let prev_len = goals.len();
        goals.retain(|g| g.id != id);
        if goals.len() == prev_len {
            return Err(String::from("Цель не найдена"));
        }
        (goals.clone(), *rates, log.clone())
    };
    save_to_disk_async(
        state.data_path.clone(),
        goals_snapshot,
        rates_snapshot,
        log_snapshot,
    )
    .await?;
    Ok(String::from("Цель удалена"))
}
#[tauri::command]
async fn calculate_goal(
    state: State<'_, AppState>,
    monthly: Option<f64>,
) -> Result<CalculationResult, String> {
    let fetched = fetch_rates(&state.http_client).await;
    let (usd_rate, eur_rate, is_cached, goals_snapshot, log_snapshot, should_save) = {
        let goals = state.goals.lock().map_err(|e| e.to_string())?;
        let mut cached_rates = state.last_rates.lock().map_err(|e| e.to_string())?;
        let log = state.cashflow_log.lock().map_err(|e| e.to_string())?;
        let (usd, eur, cached_flag, save_flag) = match fetched {
            Ok((u, e)) => {
                *cached_rates = (u, e);
                (u, e, false, true)
            }
            Err(_) => (cached_rates.0, cached_rates.1, true, false),
        };
        (usd, eur, cached_flag, goals.clone(), log.clone(), save_flag)
    };
    if should_save {
        let _ = save_to_disk_async(
            state.data_path.clone(),
            goals_snapshot.clone(),
            (usd_rate, eur_rate),
            log_snapshot.clone(),
        )
        .await;
    }
    let mut total_left = 0.0;
    let mut total_saved = 0.0;
    for goal in goals_snapshot.iter() {
        let left = goal.remaining_rub(usd_rate, eur_rate);
        total_left += left;
        total_saved += (goal.price_rub - left).max(0.0);
    }
    let (effective_monthly, is_auto_pace) = match monthly {
        Some(m) if m > 0.0 => (m, false),
        _ => (calc_avg_monthly_pace(&log_snapshot, total_saved), true),
    };
    let months = if effective_monthly > 0.0 {
        (total_left.max(0.0) / effective_monthly).ceil() as u32
    } else {
        0
    };
    Ok(CalculationResult {
        total_goals: goals_snapshot.len(),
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
                goals: Mutex::new(initial_data.goals),
                last_rates: Mutex::new(initial_data.last_rates),
                cashflow_log: Mutex::new(initial_data.cashflow_log),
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
            calculate_goal
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
