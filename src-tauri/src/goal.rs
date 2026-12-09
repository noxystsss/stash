use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum GoalStatus {
    Active,
    Completed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Goal {
    pub id: String,
    pub name: String,
    pub price_rub: f64,
    pub saved_rub: f64,
    pub saved_eur: f64,
    pub saved_usd: f64,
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
            id: Uuid::new_v4().to_string(),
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
        (self.price_rub - total_saved).max(0.0)
    }

    pub fn add_funds(
        &mut self,
        amount: f64,
        currency: &str,
        rate_usd: f64,
        rate_eur: f64,
    ) -> Result<(), String> {
        match currency.to_uppercase().as_str() {
            "RUB" => self.saved_rub += amount,
            "USD" => self.saved_usd += amount,
            "EUR" => self.saved_eur += amount,
            _ => return Err(format!("Неподдерживаемая валюта: {}", currency)),
        }

        if self.remaining_rub(rate_usd, rate_eur) == 0.0 {
            self.status = GoalStatus::Completed;
        }
        Ok(())
    }

    pub fn withdraw_funds(
        &mut self,
        amount: f64,
        currency: &str,
        rate_usd: f64,
        rate_eur: f64,
    ) -> Result<(), String> {
        if amount <= 0.0 {
            return Err(String::from("Сумма снятия должна быть больше нуля"));
        }

        match currency.to_uppercase().as_str() {
            "RUB" => {
                if self.saved_rub < amount {
                    return Err(String::from("Недостаточно RUB на балансе цели"));
                }
                self.saved_rub -= amount;
            }
            "USD" => {
                if self.saved_usd < amount {
                    return Err(String::from("Недостаточно USD на балансе цели"));
                }
                self.saved_usd -= amount;
            }
            "EUR" => {
                if self.saved_eur < amount {
                    return Err(String::from("Недостаточно EUR на балансе цели"));
                }
                self.saved_eur -= amount;
            }
            _ => return Err(format!("Неподдерживаемая валюта: {}", currency)),
        }

        if self.remaining_rub(rate_usd, rate_eur) > 0.0 {
            self.status = GoalStatus::Active;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_withdraw_funds() {
        let mut goal = Goal::new(String::from("Rainy 75 Lite"), 6_000.0, 1_000.0, 0.0, 0.0);
        assert_eq!(goal.status, GoalStatus::Active);

        goal.add_funds(5_000.0, "RUB", 82.0, 90.0).unwrap();
        assert_eq!(goal.remaining_rub(82.0, 90.0), 0.0);
        assert_eq!(goal.status, GoalStatus::Completed);

        goal.withdraw_funds(1_500.0, "RUB", 82.0, 90.0).unwrap();
        assert_eq!(goal.remaining_rub(82.0, 90.0), 1_500.0);
        assert_eq!(goal.status, GoalStatus::Active);
    }
}
