// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod goal;
use goal::Goal;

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
fn find_goal<'a>(goals: &'a [Goal], query: &str) -> Option<&'a Goal> {
    goals.iter().find(|g| g.name.contains(query))
}

#[tauri::command]
fn calculate_goal(monthly: f64) -> Result<String, String> {
    if monthly <= 0.0 {
        return Err(String::from("Ежемесячный взнос должен быть больше нуля"));
    }
    let mut goals: Vec<Goal> = Vec::new();
    goals.push(Goal::new(
        String::from("RX 9070XT"),
        147_000.0,
        0.0,
        0.0,
        0.0,
    ));
    goals.push(Goal::new(
        String::from("Rainy 75 lite"),
        6_000.0,
        0.0,
        0.0,
        0.0,
    ));
    goals.push(Goal::new(
        String::from("G PRO X SUPERLIGHT 2"),
        9_000.0,
        0.0,
        0.0,
        0.0,
    ));
    goals.push(Goal::new(
        String::from("Ковер StRoGo"),
        5_000.0,
        0.0,
        0.0,
        0.0,
    ));
    goals.push(Goal::new(
        String::from("Asus ROG STRIX XG27AQDMES"),
        44_000.0,
        0.0,
        0.0,
        0.0,
    ));
    goals.push(Goal::new(
        String::from("DEEPCOOL LE360 WH V2"),
        6_500.0,
        0.0,
        0.0,
        0.0,
    ));
    let mut total_left = 0.0;
    for goal in &goals {
        total_left += goal.remaining_rub(82.0, 90.0);
    }
    let mut goal_info = String::from("Цель не найдена");
    if let Some(found) = find_goal(&goals, "RX 9070XT") {
        goal_info = format!("Цель: {} (статус: {:?})", found.name, found.status);
    }

    let months = (total_left.max(0.0) / monthly).ceil() as u32;
    Ok(format!(
        "{} | Общий остаток: {:.2} ₽ (срок: {} мес.)",
        goal_info, total_left, months
    ))
}
