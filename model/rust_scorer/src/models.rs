use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
pub struct ModelExport {
    pub price_model: PriceModelExport,
    pub aml_model: AmlModelExport,
}

#[derive(Debug, Deserialize)]
pub struct PriceModelExport {
    pub loc_hgb: HgbModel,
    pub city_hgb: HgbModel,
    pub city_stats: HashMap<String, LocationStat>,
    pub sub_stats: HashMap<String, LocationStat>,
    pub loc_stats: HashMap<String, LocationStat>,
    pub global_median: f64,
}

#[derive(Debug, Deserialize)]
pub struct LocationStat {
    pub median: f64,
    pub count: f64,
}

#[derive(Debug, Deserialize)]
pub struct HgbModel {
    pub categories: Vec<Vec<String>>,
    pub baseline: f64,
    pub n_features: usize,
    pub trees: Vec<Vec<HgbNode>>,
}

#[derive(Debug, Deserialize)]
pub struct HgbNode {
    pub value: f64,
    pub feature_idx: i64,
    pub num_threshold: f64,
    pub missing_go_to_left: bool,
    pub left: usize,
    pub right: usize,
    pub is_leaf: bool,
}

#[derive(Debug, Deserialize)]
pub struct AmlModelExport {
    pub forest: IsolationForest,
    pub medians: HashMap<String, f64>,
    pub scales: HashMap<String, f64>,
    pub reference: HashMap<String, f64>,
}

#[derive(Debug, Deserialize)]
pub struct IsolationForest {
    pub offset: f64,
    pub max_samples: usize,
    pub trees: Vec<IsoTree>,
}

#[derive(Debug, Deserialize)]
pub struct IsoTree {
    pub features_map: Vec<usize>,
    pub feature: Vec<i64>,
    pub threshold: Vec<f64>,
    pub children_left: Vec<i64>,
    pub children_right: Vec<i64>,
    pub n_node_samples: Vec<i64>,
}

#[derive(Debug, Serialize)]
pub struct ApiResponse {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<RiskResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RiskResult {
    pub overall_score: f64,
    pub risk_level: String,
    pub action: String,
    pub weights: Weights,
    pub price_risk: PriceRiskResult,
    pub aml_risk: AmlRiskResult,
    pub buyer_risk: BuyerRiskResult,
}

#[derive(Debug, Serialize)]
pub struct Weights {
    pub aml: f64,
    pub buyer: f64,
    pub price: f64,
}

#[derive(Debug, Serialize)]
pub struct PriceRiskResult {
    pub score: f64,
    pub fair_price: f64,
    pub price: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deviation: Option<f64>,
    pub reasons: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct AmlRiskResult {
    pub score: f64,
    pub is_anomaly: bool,
    pub decision: f64,
    pub reasons: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct BuyerRiskResult {
    pub score: f64,
    pub reasons: Vec<String>,
    pub income_mismatch_score: f64,
    pub frequency_score: f64,
}

#[derive(Debug, Clone)]
pub struct NormalizedTransaction {
    pub city: String,
    pub locality: String,
    pub sub_urban: String,
    pub address_line: String,
    pub property_type: String,
    pub bhk: String,
    pub size_sqft: f64,
    pub rera: bool,
    pub ready_to_move: bool,
    pub is_apartment: bool,
    pub price: f64,
    pub transaction_value: f64,
    pub buyer_annual_income: f64,
    pub transactions_90d: f64,
    pub avg_transaction_value: f64,
    pub wallet_age_days: f64,
    pub counterparty_count: f64,
}

pub fn round_n(val: f64, decimals: i32) -> f64 {
    let factor = 10_f64.powi(decimals);
    (val * factor).round() / factor
}

pub fn format_commas_0(val: f64) -> String {
    let rounded = val.round() as i64;
    let negative = rounded < 0;
    let digits = rounded.abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + 1);
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if negative {
        out.push('-');
    }
    out.chars().rev().collect()
}
