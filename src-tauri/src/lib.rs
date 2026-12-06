// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod goal;
use goal::Goal;
use std::sync::Mutex;
use tauri::State;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}
#[tauri::command]
fn add_goal(state: State<'_, AppState>, name: String, price_rub: f64) -> Result<String, String> {
    if price_rub <= 0.0 {
        return Err(String::from("Цена должна быть больше нуля"));
    }
    // блокируем mutex, чтобы безопасно получить изменяемый доступ к списку целей
    let mut goals = state.goals.lock().map_err(|e| e.to_string())?;
    goals.push(Goal::new(name.clone(), price_rub, 0.0, 0.0, 0.0));
    Ok(format!(
        "Цель '{}' ({:.0} ₽ добавлена! Всего целей: {}",
        name,
        price_rub,
        goals.len()
    ))
}
//общее состояние приложения, живущее в памяти все время работы проги
struct AppState {
    goals: Mutex<Vec<Goal>>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            goals: Mutex::new(Vec::new()),
        })
        .invoke_handler(tauri::generate_handler![greet, calculate_goal, add_goal])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
fn calculate_goal(state: State<'_, AppState>, monthly: f64) -> Result<String, String> {
    if monthly <= 0.0 {
        return Err(String::from("Ежемесячный взнос должен быть больше нуля"));
    }
    let goals = state.goals.lock().map_err(|e| e.to_string())?;
    if goals.is_empty() {
        return Ok(String::from(
            "Список целей пока пуст. Добавьте первую цель!",
        ));
    }

    // суммируем оставшуюся сумму по всем целям в рублях с учетом курсов валют
    let mut total_left = 0.0;
    for goal in goals.iter() {
        total_left += goal.remaining_rub(82.0, 90.0);
    }

    let goal_info = format!("Всего целей: {}", goals.len());
    let months = (total_left.max(0.0) / monthly).ceil() as u32;

    Ok(format!(
        "{} | Общий остаток: {:.2} ₽ (срок: {} мес.)",
        goal_info, total_left, months
    ))
}
