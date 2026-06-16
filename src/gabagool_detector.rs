use crate::event::{Event, MarketPrices};

#[derive(Debug, Clone)]
pub struct GabagoolOpportunity {
    pub event: Event,
    pub cheap_side: String,
    pub cheap_price: f64,
    pub total_cost: f64,
    pub net_profit: f64,
    pub roi_percent: f64,
}

pub struct GabagoolDetector {
    min_profit_threshold: f64,
}

impl GabagoolDetector {
    pub fn new(min_profit_threshold: f64) -> Self {
        Self { min_profit_threshold }
    }

    pub fn check_opportunity(
        &self,
        event: &Event,
        prices: &MarketPrices,
        yes_qty: f64,
        no_qty: f64,
        yes_cost: f64,
        no_cost: f64,
    ) -> Option<GabagoolOpportunity> {
        let yes_ask = prices.yes_ask_or_fallback();
        let no_ask = prices.no_ask_or_fallback();
        let total_cost = yes_ask + no_ask;

        if total_cost >= 1.0 {
            return None;
        }

        let net_profit = 1.0 - total_cost;
        let roi_percent = (net_profit / total_cost) * 100.0;

        if net_profit < self.min_profit_threshold {
            return None;
        }

        let _ = (yes_qty, no_qty, yes_cost, no_cost);

        let (cheap_side, cheap_price) = if yes_ask <= no_ask {
            ("YES".to_string(), yes_ask)
        } else {
            ("NO".to_string(), no_ask)
        };

        Some(GabagoolOpportunity {
            event: event.clone(),
            cheap_side,
            cheap_price,
            total_cost,
            net_profit,
            roi_percent,
        })
    }
}
