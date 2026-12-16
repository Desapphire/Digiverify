use crate::models::{format_commas_0, round_n, AmlRiskResult, BuyerRiskResult, NormalizedTransaction};

pub fn score_buyer(aml: &AmlRiskResult, tx: &NormalizedTransaction) -> BuyerRiskResult {
    let value = tx.transaction_value;
    let income = tx.buyer_annual_income;
    let frequency = tx.transactions_90d;

    let mismatch = if income > 0.0 && value > 0.0 {
        let ratio = value / income;
        ((ratio - 4.0) * 12.0).clamp(0.0, 70.0)
    } else {
        0.0
    };

    let frequency_risk = ((frequency - 5.0) * 6.0).clamp(0.0, 30.0);
    let score = (0.45 * aml.score + mismatch + frequency_risk).clamp(0.0, 100.0);

    let mut reasons: Vec<String> = aml
        .reasons
        .iter()
        .filter(|r| !r.to_lowercase().contains("within the calibrated"))
        .cloned()
        .collect();

    if mismatch > 0.0 && income > 0.0 {
        reasons.push(format!(
            "Transaction value (Rs {}) is {:.1}x higher than stated annual income (Rs {})",
            format_commas_0(value),
            value / income,
            format_commas_0(income)
        ));
    }
    if frequency_risk > 0.0 {
        reasons.push(format!(
            "Buyer has recorded {} transactions in the last 90 days",
            frequency as i64
        ));
    }

    if reasons.is_empty() {
        reasons.push("Buyer profile and income metrics are consistent with transaction".to_string());
    }

    BuyerRiskResult {
        score: round_n(score, 2),
        reasons,
        income_mismatch_score: round_n(mismatch, 2),
        frequency_score: round_n(frequency_risk, 2),
    }
}
