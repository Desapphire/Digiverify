mod aml_risk;
mod buyer_risk;
mod models;
mod price_risk;

use models::{round_n, ApiResponse, ModelExport, NormalizedTransaction, RiskResult, Weights};
use serde_json::Value;
use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::PathBuf;
use std::process;

fn first_present<'a>(obj: &'a serde_json::Map<String, Value>, keys: &[&str]) -> Option<&'a Value> {
    for &k in keys {
        if let Some(v) = obj.get(k) {
            if !v.is_null() {
                return Some(v);
            }
        }
    }
    None
}

fn parse_bool(val: Option<&Value>, default: bool) -> bool {
    match val {
        None => default,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => {
            if let Some(f) = n.as_f64() {
                if f == 0.0 {
                    return false;
                }
                if f == 1.0 {
                    return true;
                }
            }
            default
        }
        Some(Value::String(s)) => match s.trim().to_lowercase().as_str() {
            "true" | "1" | "yes" | "y" => true,
            "false" | "0" | "no" | "n" => false,
            _ => default,
        },
        _ => default,
    }
}

fn parse_number(val: Option<&Value>, field: &str, default: f64) -> Result<f64, String> {
    let v = match val {
        None => return Ok(default),
        Some(v) => v,
    };
    let num = match v {
        Value::Number(n) => n.as_f64().ok_or_else(|| format!("{field} must be a number"))?,
        Value::String(s) => s
            .trim()
            .parse::<f64>()
            .map_err(|_| format!("{field} must be a number"))?,
        _ => return Err(format!("{field} must be a number")),
    };
    if num < 0.0 {
        return Err(format!("{field} cannot be negative"));
    }
    Ok(num)
}

fn parse_string(val: Option<&Value>, default: &str) -> String {
    match val {
        None => default.to_string(),
        Some(Value::String(s)) => s.trim().to_string(),
        Some(v) => v.to_string().trim().to_string(),
    }
}

fn resolve_model_path() -> Result<PathBuf, String> {
    if let Ok(custom) = env::var("DIGIVERIFY_MODEL_PATH") {
        let p = PathBuf::from(custom);
        if p.exists() {
            return Ok(p);
        }
    }

    let mut candidates = Vec::new();
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("model_export.json"));
            candidates.push(dir.join("artifacts/model_export.json"));
            candidates.push(dir.join("../artifacts/model_export.json"));
            candidates.push(dir.join("../../artifacts/model_export.json"));
            candidates.push(dir.join("../../../artifacts/model_export.json"));
        }
    }
    if let Ok(cwd) = env::current_dir() {
        candidates.push(cwd.join("artifacts/model_export.json"));
        candidates.push(cwd.join("model/artifacts/model_export.json"));
        candidates.push(cwd.join("../artifacts/model_export.json"));
    }

    for p in candidates {
        if p.exists() {
            return Ok(p);
        }
    }

    Err("Model artifacts not found. Please export model_export.json first.".to_string())
}

fn score_payload(payload: &Value) -> Result<RiskResult, String> {
    let model_path = resolve_model_path()?;
    let json_bytes = fs::read(&model_path)
        .map_err(|e| format!("Failed to read model export {}: {}", model_path.display(), e))?;
    let export: ModelExport = serde_json::from_slice(&json_bytes)
        .map_err(|e| format!("Failed to parse model export: {}", e))?;

    let empty_map = serde_json::Map::new();
    let obj = payload.as_object().unwrap_or(&empty_map);

    let sale_price = parse_number(
        first_present(obj, &["price", "sale_price", "salePrice"]),
        "price",
        5_000_000.0,
    )?;
    let tx_val = parse_number(
        first_present(
            obj,
            &["transaction_value", "transactionValue", "sale_price", "salePrice"],
        ),
        "transaction_value",
        sale_price,
    )?;

    let tx = NormalizedTransaction {
        city: parse_string(first_present(obj, &["city", "district", "state"]), "Ahmedabad"),
        locality: parse_string(
            first_present(obj, &["locality", "Locality_Name", "locality_name", "neighborhood"]),
            "",
        ),
        sub_urban: parse_string(
            first_present(obj, &["sub_urban", "Sub_urban_name", "sub_urban_name"]),
            "",
        ),
        address_line: parse_string(
            first_present(obj, &["address_line", "addressLine", "address", "survey_details"]),
            "",
        ),
        property_type: parse_string(
            first_present(obj, &["property_type", "Property_type", "propertyType"]),
            "",
        ),
        bhk: parse_string(first_present(obj, &["bhk", "survey_details"]), "3 BHK"),
        size_sqft: parse_number(
            first_present(obj, &["size_sqft", "area_sqft", "areaSqft"]),
            "size_sqft",
            1500.0,
        )?,
        rera: parse_bool(first_present(obj, &["rera", "is_RERA_registered"]), true),
        ready_to_move: parse_bool(first_present(obj, &["ready_to_move", "is_ready_to_move"]), true),
        is_apartment: parse_bool(first_present(obj, &["is_apartment", "is_Apartment"]), true),
        price: sale_price,
        transaction_value: tx_val,
        buyer_annual_income: parse_number(
            first_present(obj, &["buyer_annual_income", "annual_income", "annualIncome"]),
            "buyer_annual_income",
            tx_val * 0.4,
        )?,
        transactions_90d: parse_number(
            first_present(obj, &["transactions_90d", "transactions90d"]),
            "transactions_90d",
            1.0,
        )?,
        avg_transaction_value: parse_number(
            first_present(obj, &["avg_transaction_value", "avgTransactionValue"]),
            "avg_transaction_value",
            tx_val,
        )?,
        wallet_age_days: parse_number(
            first_present(obj, &["wallet_age_days", "walletAgeDays"]),
            "wallet_age_days",
            365.0,
        )?,
        counterparty_count: parse_number(
            first_present(
                obj,
                &["counterparty_count", "counterparties", "counterpartyCount"],
            ),
            "counterparty_count",
            5.0,
        )?,
    };

    let price_res = price_risk::score_price(&export.price_model, &tx);
    let aml_res = aml_risk::score_aml(&export.aml_model, &tx);
    let buyer_res = buyer_risk::score_buyer(&aml_res, &tx);

    let overall = round_n(
        0.35 * aml_res.score + 0.35 * buyer_res.score + 0.30 * price_res.score,
        2,
    );
    let (level, action) = if overall >= 80.0 {
        ("Critical", "Hold transaction and perform enhanced due diligence")
    } else if overall >= 60.0 {
        ("High", "Review manually before approval")
    } else if overall >= 35.0 {
        ("Medium", "Request supporting documents and monitor")
    } else {
        ("Low", "Allow with standard monitoring")
    };

    Ok(RiskResult {
        overall_score: overall,
        risk_level: level.to_string(),
        action: action.to_string(),
        weights: Weights {
            aml: 0.35,
            buyer: 0.35,
            price: 0.30,
        },
        price_risk: price_res,
        aml_risk: aml_res,
        buyer_risk: buyer_res,
    })
}

fn main() {
    let raw_input = if let Some(arg) = env::args().nth(1) {
        arg
    } else {
        let mut buf = String::new();
        if let Err(e) = io::stdin().read_to_string(&mut buf) {
            let err = ApiResponse {
                success: false,
                data: None,
                error: Some(format!("Failed to read stdin: {}", e)),
            };
            println!("{}", serde_json::to_string(&err).unwrap());
            process::exit(1);
        }
        buf.trim().to_string()
    };

    let payload: Value = if raw_input.is_empty() {
        Value::Object(serde_json::Map::new())
    } else {
        match serde_json::from_str(&raw_input) {
            Ok(v) => v,
            Err(e) => {
                let err = ApiResponse {
                    success: false,
                    data: None,
                    error: Some(format!("Invalid JSON input: {}", e)),
                };
                println!("{}", serde_json::to_string(&err).unwrap());
                process::exit(1);
            }
        }
    };

    let resp = match score_payload(&payload) {
        Ok(data) => ApiResponse {
            success: true,
            data: Some(data),
            error: None,
        },
        Err(err_msg) => ApiResponse {
            success: false,
            data: None,
            error: Some(err_msg),
        },
    };
    println!("{}", serde_json::to_string(&resp).unwrap());
}
