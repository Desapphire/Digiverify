use crate::models::{format_commas_0, round_n, AmlModelExport, AmlRiskResult, NormalizedTransaction};

const FEATURES: [&str; 7] = [
    "transaction_value",
    "transactions_90d",
    "avg_transaction_value",
    "wallet_age_days",
    "counterparty_count",
    "value_to_average",
    "transactions_per_counterparty",
];

fn c_factor(n: f64) -> f64 {
    if n > 2.0 {
        2.0 * ((n - 1.0).ln() + 0.5772156649) - 2.0 * (n - 1.0) / n
    } else if (n - 2.0).abs() < f64::EPSILON {
        1.0
    } else {
        0.0
    }
}

fn title_case_feature(name: &str) -> String {
    let spaced = name.replace('_', " ");
    let mut out = String::with_capacity(spaced.len());
    let mut prev_alpha = false;
    for ch in spaced.chars() {
        if ch.is_alphabetic() {
            if prev_alpha {
                for lc in ch.to_lowercase() {
                    out.push(lc);
                }
            } else {
                for uc in ch.to_uppercase() {
                    out.push(uc);
                }
            }
            prev_alpha = true;
        } else {
            out.push(ch);
            prev_alpha = false;
        }
    }
    out
}

pub fn score_aml(model: &AmlModelExport, tx: &NormalizedTransaction) -> AmlRiskResult {
    let transaction_value = tx.transaction_value;
    let transactions = tx.transactions_90d;
    let average_value = tx.avg_transaction_value;
    let wallet_age = tx.wallet_age_days;
    let counterparties = tx.counterparty_count;

    let raw = [
        transaction_value,
        transactions,
        average_value,
        wallet_age,
        counterparties,
        transaction_value / average_value.max(1.0),
        transactions / counterparties.max(1.0),
    ];

    let mut normalized = [0.0_f64; 7];
    for (i, feat) in FEATURES.iter().enumerate() {
        let med = model.medians[*feat];
        let scale = model.scales[*feat];
        normalized[i] = (raw[i] - med) / scale;
    }

    let mut total_depth = 0.0_f64;
    for tree in &model.forest.trees {
        let mut node_idx = 0usize;
        let mut depth = 0usize;
        loop {
            let left = tree.children_left[node_idx];
            if left == -1 {
                total_depth += (depth as f64) + c_factor(tree.n_node_samples[node_idx] as f64);
                break;
            }
            let local_feat = tree.feature[node_idx] as usize;
            let mapped_feat = tree.features_map[local_feat];
            if normalized[mapped_feat] <= tree.threshold[node_idx] {
                node_idx = left as usize;
            } else {
                node_idx = tree.children_right[node_idx] as usize;
            }
            depth += 1;
        }
    }

    let mean_depth = total_depth / (model.forest.trees.len() as f64);
    let c_max = c_factor(model.forest.max_samples as f64);
    let score_samples = -(2.0_f64.powf(-mean_depth / c_max));
    let decision = score_samples - model.forest.offset;
    let is_anomaly = decision < 0.0;
    let anomaly = ((0.15 - decision) / 0.30 * 100.0).clamp(0.0, 100.0);

    let mut reasons = Vec::new();
    if wallet_age < 14.0 {
        reasons.push(format!("Brand new wallet address ({} days old)", wallet_age as i64));
    }
    if transactions > 8.0 {
        reasons.push(format!(
            "High transaction frequency ({} transactions in 90 days)",
            transactions as i64
        ));
    }
    let price_p99 = model.reference.get("price_p99").copied().unwrap_or(f64::INFINITY);
    if transaction_value > price_p99 {
        reasons.push(format!(
            "Transaction amount (Rs {}) exceeds 99th percentile of property market values",
            format_commas_0(transaction_value)
        ));
    }
    let ratio = transaction_value / average_value.max(1.0);
    if ratio > 4.0 {
        reasons.push(format!(
            "Transaction amount is {:.1}x higher than historical wallet average",
            ratio
        ));
    }
    if counterparties > 25.0 {
        reasons.push(format!(
            "Unusually high counterparty dispersion ({} counterparties)",
            counterparties as i64
        ));
    }

    for (i, feat) in FEATURES.iter().enumerate() {
        let med = model.medians[*feat];
        let scale = model.scales[*feat];
        if (raw[i] - med).abs() > 4.0 * scale {
            let reason_str = format!("{} is far outside calibrated baseline", title_case_feature(feat));
            if !reasons.contains(&reason_str) {
                reasons.push(reason_str);
            }
        }
    }

    if is_anomaly && reasons.is_empty() {
        reasons.push("Multi-factor transaction anomaly detected by Isolation Forest".to_string());
    } else if reasons.is_empty() {
        reasons.push("Wallet behavior is within the calibrated transaction profile".to_string());
    }

    AmlRiskResult {
        score: round_n(anomaly, 2),
        is_anomaly,
        decision: round_n(decision, 5),
        reasons,
    }
}
