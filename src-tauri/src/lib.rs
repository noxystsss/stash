// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod goal;
use goal::{Goal, GoalStatus};

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, calculate_goal])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
fn calculate_goal(monthly: f64) -> String {
    let price = Goal::new(
        String::from("Полная стоимость сетапа"),
        245_045.0,
        17_000.0,
        200.0,
        300.0,
    );

    let remaining_rub = price.remaining_rub(82.0, 90.0);

    println!("Осталось: {:.2} ₽", remaining_rub);

    // .max(0.0) защищает от отрицательных чисел, .ceil() округляет дробь вверх
    let months = (remaining_rub.max(0.0) / monthly).ceil() as u32;
    format!(
        "Цель: {} (Статус: {:?}) | Осталось накопить: {:.2} ₽ (срок: {} мес.)",
        price.name, price.status, remaining_rub, months
    )
}
