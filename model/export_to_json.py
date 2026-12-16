"""Export trained scikit-learn joblib artifacts to a portable JSON file for Rust inference."""

from __future__ import annotations

import json
from pathlib import Path
import sys

from risk_engine import RiskEngine


def _export_hgb(pipeline) -> dict:
    prep = pipeline.named_steps["prep"]
    ohe = prep.named_transformers_["cat"]
    hgb = pipeline.named_steps["model"]

    categories = [list(map(str, cats)) for cats in ohe.categories_]
    trees = []
    for predictor_group in hgb._predictors:
        assert len(predictor_group) == 1, "Expected 1 predictor per boosting iteration"
        nodes_arr = predictor_group[0].nodes
        nodes = []
        for node in nodes_arr:
            assert int(node["is_categorical"]) == 0, "Unexpected categorical node in HGB"
            nodes.append({
                "value": float(node["value"]),
                "feature_idx": int(node["feature_idx"]),
                "num_threshold": float(node["num_threshold"]),
                "missing_go_to_left": bool(node["missing_go_to_left"]),
                "left": int(node["left"]),
                "right": int(node["right"]),
                "is_leaf": bool(node["is_leaf"]),
            })
        trees.append(nodes)

    return {
        "categories": categories,
        "baseline": float(hgb._baseline_prediction[0][0]),
        "n_features": int(hgb.n_features_in_),
        "trees": trees,
    }


def _export_isolation_forest(iso) -> dict:
    trees = []
    for est, feat_idx in zip(iso.estimators_, iso.estimators_features_):
        t = est.tree_
        trees.append({
            "features_map": [int(f) for f in feat_idx],
            "feature": [int(f) for f in t.feature],
            "threshold": [float(x) for x in t.threshold],
            "children_left": [int(x) for x in t.children_left],
            "children_right": [int(x) for x in t.children_right],
            "n_node_samples": [int(x) for x in t.n_node_samples],
        })

    return {
        "offset": float(iso.offset_),
        "max_samples": int(iso.max_samples_),
        "trees": trees,
    }


def main() -> None:
    model_dir = Path(__file__).resolve().parent
    artifacts_dir = model_dir / "artifacts"
    out_path = artifacts_dir / "model_export.json"

    engine = RiskEngine.load(artifacts_dir)
    pm = engine.price_model
    am = engine.aml_model

    payload = {
        "price_model": {
            "loc_hgb": _export_hgb(pm.model),
            "city_hgb": _export_hgb(pm.city_model),
            "city_stats": pm.city_stats,
            "sub_stats": pm.sub_stats,
            "loc_stats": pm.loc_stats,
            "global_median": float(pm.global_median),
        },
        "aml_model": {
            "forest": _export_isolation_forest(am.model),
            "medians": am.medians,
            "scales": am.scales,
            "reference": am.reference,
        },
    }

    out_path.write_text(json.dumps(payload), encoding="utf-8")
    size_mb = out_path.stat().st_size / (1024 * 1024)
    print(f"Exported {out_path} ({size_mb:.2f} MB)")


if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    main()
