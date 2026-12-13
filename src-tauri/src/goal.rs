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
    #[serde(default)]
    pub url: Option<String>,
    pub saved_rub: f64,
    pub saved_eur: f64,
    pub saved_usd: f64,
    pub status: GoalStatus,
}

impl Goal {
    pub fn new(
        name: String,
        price_rub: f64,
        url: Option<String>,
        saved_rub: f64,
        saved_eur: f64,
        saved_usd: f64,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            price_rub,
            url,
            saved_rub,
            saved_eur,
            saved_usd,
            status: GoalStatus::Active,
        }
    }

    pub fn sync_status(&mut self, rate_usd: f64, rate_eur: f64) {
        if self.remaining_rub(rate_usd, rate_eur) <= 1e-4 {
            self.status = GoalStatus::Completed;
        } else {
            self.status = GoalStatus::Active;
        }
    }

    pub fn update_price(
        &mut self,
        new_price_rub: f64,
        rate_usd: f64,
        rate_eur: f64,
    ) -> Result<(), String> {
        if !new_price_rub.is_finite() || new_price_rub <= 0.0 {
            return Err(String::from(
                "Цена должна быть корректным числом больше нуля",
            ));
        }
        self.price_rub = new_price_rub;
        self.sync_status(rate_usd, rate_eur);
        Ok(())
    }

    pub fn total_saved_rub(&self, rate_usd: f64, rate_eur: f64) -> f64 {
        self.saved_rub + (self.saved_eur * rate_eur) + (self.saved_usd * rate_usd)
    }

    pub fn remaining_rub(&self, rate_usd: f64, rate_eur: f64) -> f64 {
        (self.price_rub - self.total_saved_rub(rate_usd, rate_eur)).max(0.0)
    }

    pub fn add_funds(
        &mut self,
        amount: f64,
        currency: &str,
        rate_usd: f64,
        rate_eur: f64,
    ) -> Result<(), String> {
        if !amount.is_finite() || amount <= 0.0 {
            return Err(String::from("Сумма пополнения должна быть больше нуля"));
        }

        match currency.to_uppercase().as_str() {
            "RUB" => self.saved_rub += amount,
            "USD" => self.saved_usd += amount,
            "EUR" => self.saved_eur += amount,
            _ => return Err(format!("Неподдерживаемая валюта: {}", currency)),
        }

        self.sync_status(rate_usd, rate_eur);
        Ok(())
    }

    pub fn withdraw_funds(
        &mut self,
        amount: f64,
        currency: &str,
        rate_usd: f64,
        rate_eur: f64,
    ) -> Result<(), String> {
        if !amount.is_finite() || amount <= 0.0 {
            return Err(String::from("Сумма снятия должна быть больше нуля"));
        }

        let total_rub = self.total_saved_rub(rate_usd, rate_eur);
        if total_rub <= 1e-4 {
            return Err(String::from("Баланс цели пуст — нечего снимать"));
        }

        let curr = currency.to_uppercase();
        let amount_in_rub = match curr.as_str() {
            "RUB" => amount,
            "USD" => amount * rate_usd,
            "EUR" => amount * rate_eur,
            _ => return Err(format!("Неподдерживаемая валюта: {}", currency)),
        };

                if amount_in_rub - total_rub > 0.5 {
            return Err(format!(
                "Недостаточно средств на балансе цели (доступно эквивалент {:.0} ₽)",
                total_rub
            ));
        }

        if (amount_in_rub - total_rub).abs() <= 0.5 {
            self.saved_rub = 0.0;
            self.saved_usd = 0.0;
            self.saved_eur = 0.0;
            self.sync_status(rate_usd, rate_eur);
            return Ok(());
        }


        match curr.as_str() {
            "RUB" if self.saved_rub + 1e-4 >= amount => {
                self.saved_rub = (self.saved_rub - amount).max(0.0);
            }
            "USD" if self.saved_usd + 1e-4 >= amount => {
                self.saved_usd = (self.saved_usd - amount).max(0.0);
            }
            "EUR" if self.saved_eur + 1e-4 >= amount => {
                self.saved_eur = (self.saved_eur - amount).max(0.0);
            }
            _ => {
                let mut left_to_deduct_rub = amount_in_rub;

                let take_rub = self.saved_rub.min(left_to_deduct_rub);
                self.saved_rub -= take_rub;
                left_to_deduct_rub -= take_rub;

                if left_to_deduct_rub > 1e-4 && rate_usd > 0.0 {
                    let take_usd = (left_to_deduct_rub / rate_usd).min(self.saved_usd);
                    self.saved_usd -= take_usd;
                    left_to_deduct_rub -= take_usd * rate_usd;
                }

                if left_to_deduct_rub > 1e-4 && rate_eur > 0.0 {
                    let take_eur = (left_to_deduct_rub / rate_eur).min(self.saved_eur);
                    self.saved_eur -= take_eur;
                }
            }
        }

        if self.saved_rub < 1e-4 {
            self.saved_rub = 0.0;
        }
        if self.saved_usd < 1e-4 {
            self.saved_usd = 0.0;
        }
        if self.saved_eur < 1e-4 {
            self.saved_eur = 0.0;
        }

        self.sync_status(rate_usd, rate_eur);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sync_status_and_withdraw_conversion() {
        let mut goal = Goal::new(
            String::from("CS2 Ice Set"),
            20_000.0,
            None,
            10_000.0,
            0.0,
            0.0,
        );
        assert_eq!(goal.status, GoalStatus::Active);

        goal.add_funds(10_000.0, "RUB", 80.0, 90.0).unwrap();
        assert_eq!(goal.status, GoalStatus::Completed);

        goal.update_price(25_000.0, 80.0, 90.0).unwrap();
        assert_eq!(goal.status, GoalStatus::Active);

        goal.withdraw_funds(100.0, "USD", 80.0, 90.0).unwrap();
        assert!((goal.saved_rub - 12_000.0).abs() < 1e-4);
    }
    #[test]
    fn test_empty_withdraw_and_nan_protection() {
        let mut goal = Goal::new(
            "goal".to_string(),
            1000.0,
            Some("url".to_string()),
            0.0,
            0.0,
            0.0,
        );
        assert!(goal.withdraw_funds(100.0, "RUB", 80.0, 90.0).is_err());
        assert!(goal.add_funds(f64::NAN, "RUB", 80.0, 90.0).is_err());
        goal.add_funds(50.0, "USD", 80.0, 90.0).unwrap();
        assert_eq!(goal.total_saved_rub(80.0, 90.0), 4_000.0);
    }
}
