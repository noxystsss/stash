#[derive(Debug, PartialEq)]

pub enum GoalStatus {
    Active,
    Completed,
}

pub struct Goal {
    pub name: String,
    price_rub: f64,
    saved_rub: f64,
    saved_eur: f64,
    saved_usd: f64,
    pub status: GoalStatus,
}
impl Goal {
    pub fn new(
        name: String,
        price_rub: f64,
        saved_rub: f64,
        saved_eur: f64,
        saved_usd: f64,
    ) -> Self {
        Self {
            name,
            price_rub,
            saved_rub,
            saved_eur,
            saved_usd,
            status: GoalStatus::Active,
        }
    }
    pub fn update_price(&mut self, new_price_rub: f64) -> Result<(), String> {
        if new_price_rub <= 0.0 {
            Err(String::from("Цена должна быть больше нуля"))
        } else {
            Ok(self.price_rub = new_price_rub)
        }
    }
    pub fn remaining_rub(&self, rate_usd: f64, rate_eur: f64) -> f64 {
        let total_saved: f64 =
            self.saved_rub + (self.saved_eur * rate_eur) + (self.saved_usd * rate_usd);
        (self.price_rub - total_saved).max(0.0) // осталось накопить в рублях
    }
    pub fn add_funds(&mut self, amount_rub: f64, rate_usd: f64, rate_eur: f64) {
        self.saved_rub += amount_rub;
        if self.remaining_rub(rate_usd, rate_eur) == 0.0 {
            self.status = GoalStatus::Completed;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_funds_completes_goal() {
        let mut goal = Goal::new(String::from("Rainy 75 Lite"), 6_000.0, 1_000.0, 0.0, 0.0);
        assert_eq!(goal.status, GoalStatus::Active);

        goal.add_funds(5_000.0, 82.0, 90.0);
        assert_eq!(goal.remaining_rub(82.0, 90.0), 0.0);
        assert_eq!(goal.status, GoalStatus::Completed);
    }
}
