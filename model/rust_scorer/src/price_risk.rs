use crate::models::{format_commas_0, round_n, HgbModel, NormalizedTransaction, PriceModelExport, PriceRiskResult};

const CITY_ALIASES: &[(&str, &str)] = &[
    ("amdavad", "Ahmedabad"),
    ("ahmedabad", "Ahmedabad"),
    ("bengaluru", "Bangalore"),
    ("bangalore", "Bangalore"),
    ("chennai", "Chennai"),
    ("madras", "Chennai"),
    ("delhi", "Delhi"),
    ("new delhi", "Delhi"),
    ("noida", "Delhi"),
    ("greater noida", "Delhi"),
    ("gurgaon", "Delhi"),
    ("gurugram", "Delhi"),
    ("faridabad", "Delhi"),
    ("ghaziabad", "Delhi"),
    ("delhi ncr", "Delhi"),
    ("hyderabad", "Hyderabad"),
    ("secunderabad", "Hyderabad"),
    ("kolkata", "Kolkata"),
    ("calcutta", "Kolkata"),
    ("lucknow", "Lucknow"),
    ("mumbai", "Mumbai"),
    ("bombay", "Mumbai"),
    ("thane", "Mumbai"),
    ("navi mumbai", "Mumbai"),
    ("pune", "Bangalore"),
    ("nashik", "Ahmedabad"),
];

fn title_case(s: &str) -> String {
    s.split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn normalize_city(value: &str) -> String {
    let cleaned = value.trim();
    if cleaned.is_empty() {
        return "Unknown".to_string();
    }
    let lower = cleaned.to_lowercase();
    for &(alias, target) in CITY_ALIASES {
        if lower == alias {
            return target.to_string();
        }
    }
    for &(alias, target) in CITY_ALIASES {
        if lower.contains(alias) {
            return target.to_string();
        }
    }
    title_case(cleaned)
}

fn parse_first_number(s: &str) -> Option<f64> {
    let bytes = s.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    while i < len {
        let is_sign_digit = (bytes[i] == b'-' || bytes[i] == b'+')
            && i + 1 < len
            && bytes[i + 1].is_ascii_digit();
        if bytes[i].is_ascii_digit() || is_sign_digit {
            let start = i;
            if bytes[i] == b'-' || bytes[i] == b'+' {
                i += 1;
            }
            while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b',') {
                i += 1;
            }
            if i < len && bytes[i] == b'.' && i + 1 < len && bytes[i + 1].is_ascii_digit() {
                i += 1;
                while i < len && bytes[i].is_ascii_digit() {
                    i += 1;
                }
            }
            let raw = s[start..i].replace(',', "");
            return raw.parse::<f64>().ok();
        }
        i += 1;
    }
    None
}

fn parse_bhk(s: &str) -> Option<f64> {
    let lower = s.to_lowercase();
    for tag in ["bhk", "rk"] {
        if let Some(pos) = lower.find(tag) {
            let prefix = lower[..pos].trim_end();
            let digits_rev: String = prefix
                .chars()
                .rev()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            if !digits_rev.is_empty() {
                let digits: String = digits_rev.chars().rev().collect();
                if let Ok(v) = digits.parse::<f64>() {
                    return Some(v);
                }
            }
        }
    }
    parse_first_number(s)
}

fn extract_text(s: &str) -> String {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        "Unknown".to_string()
    } else {
        trimmed.to_string()
    }
}

fn predict_hgb(hgb: &HgbModel, cat_values: [&str; 2], num_values: &[f64]) -> f64 {
    let mut features = Vec::with_capacity(hgb.n_features);
    for (cat_idx, cats) in hgb.categories.iter().enumerate() {
        let val = cat_values[cat_idx];
        for c in cats {
            features.push(if c == val { 1.0 } else { 0.0 });
        }
    }
    features.extend_from_slice(num_values);

    let mut sum = hgb.baseline;
    for tree in &hgb.trees {
        let mut idx = 0usize;
        loop {
            let node = &tree[idx];
            if node.is_leaf {
                sum += node.value;
                break;
            }
            let f_val = features[node.feature_idx as usize];
            if f_val.is_nan() {
                idx = if node.missing_go_to_left { node.left } else { node.right };
            } else if f_val <= node.num_threshold {
                idx = node.left;
            } else {
                idx = node.right;
            }
        }
    }
    sum
}

pub fn predict_fair_price(model: &PriceModelExport, tx: &NormalizedTransaction) -> f64 {
    let city = normalize_city(&tx.city);
    let size = if tx.size_sqft.is_nan() || tx.size_sqft <= 0.0 {
        1500.0
    } else {
        tx.size_sqft
    };

    let bhk = match parse_bhk(&tx.bhk) {
        Some(v) if !v.is_nan() && v >= 0.0 => v,
        _ => {
            if size >= 1200.0 {
                3.0
            } else if size >= 700.0 {
                2.0
            } else {
                1.0
            }
        }
    };

    let ptype = {
        let trimmed = tx.property_type.trim();
        if trimmed.is_empty() {
            if bhk > 0.0 {
                "Apartment".to_string()
            } else {
                "Residential Plot".to_string()
            }
        } else {
            trimmed.to_string()
        }
    };

    let rera = if tx.rera { 1.0 } else { 0.0 };
    let ready = if tx.ready_to_move { 1.0 } else { 0.0 };
    let apartment = if tx.is_apartment { 1.0 } else { 0.0 };

    let mut locality = extract_text(&tx.locality);
    let sub_urban = extract_text(&tx.sub_urban);

    if locality == "Unknown" {
        let address_lower = tx.address_line.to_lowercase();
        for key in model.loc_stats.keys() {
            if let Some((c, l)) = key.split_once("|||") {
                if c == city && l.len() > 3 && address_lower.contains(&l.to_lowercase()) {
                    locality = l.to_string();
                    break;
                }
            }
        }
    }

    let log_size = (1.0 + size).ln();
    let size_per_bhk = size / bhk.max(1.0);

    let l_key = format!("{}|||{}", city, locality);
    let s_key = format!("{}|||{}", city, sub_urban);
    let has_local_info = (locality != "Unknown" && model.loc_stats.contains_key(&l_key))
        || (sub_urban != "Unknown" && model.sub_stats.contains_key(&s_key));

    let mut pred_rate = if has_local_info {
        let c_med = model
            .city_stats
            .get(&city)
            .map(|s| s.median)
            .unwrap_or(model.global_median);

        let s_med = if let Some(s_data) = model.sub_stats.get(&s_key) {
            (s_data.count * s_data.median + 10.0 * c_med) / (s_data.count + 10.0)
        } else {
            c_med
        };

        let l_med = if let Some(l_data) = model.loc_stats.get(&l_key) {
            (l_data.count * l_data.median + 5.0 * s_med) / (l_data.count + 5.0)
        } else {
            s_med
        };

        let num = [
            bhk,
            size,
            log_size,
            size_per_bhk,
            l_med.ln(),
            rera,
            ready,
            apartment,
        ];
        predict_hgb(&model.loc_hgb, [&city, &ptype], &num).exp()
    } else {
        let num = [bhk, size, log_size, size_per_bhk, rera, ready, apartment];
        predict_hgb(&model.city_hgb, [&city, &ptype], &num).exp()
    };

    pred_rate = pred_rate.max(400.0);
    if size > 4000.0 {
        let bulk_factor = (4000.0 / size).powf(1.12);
        pred_rate = (pred_rate * bulk_factor).max(400.0);
    }

    let fair_price = (pred_rate * size).max(100_000.0);
    round_n(fair_price, 2)
}

pub fn score_price(model: &PriceModelExport, tx: &NormalizedTransaction) -> PriceRiskResult {
    let actual = tx.price;
    let fair = predict_fair_price(model, tx);

    if actual <= 0.0 || fair <= 0.0 {
        return PriceRiskResult {
            score: 50.0,
            fair_price: fair,
            price: actual,
            deviation: None,
            reasons: vec!["Missing or invalid property price".to_string()],
        };
    }

    let deviation = (actual - fair) / fair;
    let score = (deviation.abs() * 100.0).clamp(0.0, 100.0);
    let mut reasons = Vec::new();

    if deviation > 0.25 {
        let pct = (deviation * 100.0).round() as i64;
        reasons.push(format!(
            "Listing price (Rs {}) is {}% above model-estimated fair market price (Rs {})",
            format_commas_0(actual),
            pct,
            format_commas_0(fair)
        ));
    } else if deviation < -0.25 {
        let pct = (deviation.abs() * 100.0).round() as i64;
        reasons.push(format!(
            "Listing price (Rs {}) is {}% below model-estimated fair market price (Rs {}) \u{2014} potential undervaluation for tax avoidance",
            format_commas_0(actual),
            pct,
            format_commas_0(fair)
        ));
    } else {
        let pct = (deviation.abs() * 100.0).round() as i64;
        reasons.push(format!(
            "Listing price is broadly consistent with comparable properties (within {}% of fair value Rs {})",
            pct,
            format_commas_0(fair)
        ));
    }

    PriceRiskResult {
        score: round_n(score, 2),
        fair_price: round_n(fair, 2),
        price: actual,
        deviation: Some(round_n(deviation, 4)),
        reasons,
    }
}
