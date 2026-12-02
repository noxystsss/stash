// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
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
#[derive(Debug, PartialEq)]
enum GoalStatus {
    Active,
    Completed,
}
#[derive(Debug)]
struct Goal {
    name: String,
    price_rub: f64,
    saved_rub: f64,
    saved_eur: f64,
    saved_usd: f64,
    status: GoalStatus,
}

impl Goal {
    fn new(name: String, price_rub: f64, saved_rub: f64, saved_eur: f64, saved_usd: f64) -> Self {
        Self {
            name,
            price_rub,
            saved_rub,
            saved_eur,
            saved_usd,
            status: GoalStatus::Active,
        }
    }
    fn remaining_rub(&self, rate_usd: f64, rate_eur: f64) -> f64 {
        let total_saved: f64 =
            self.saved_rub + (self.saved_eur * rate_eur) + (self.saved_usd * rate_usd);
        (self.price_rub - total_saved).max(0.0) // осталось накопить в рублях
    }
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
        "Осталось накопить: {:.2} ₽ (срок: {} мес.)",
        remaining_rub, months
    )
}
