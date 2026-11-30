use fiscal_tributario_brasil::validate_nfe;
use serde_json::Value;

#[test]
fn native_business_rules_match_the_go_reference() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("fiscal-rule-vectors.json")).unwrap();
    let catalog: Value = serde_json::from_str(include_str!("../src/fiscal-rules.json")).unwrap();
    for case in cases {
        let actual =
            serde_json::to_value(validate_nfe(case["xml"].as_str().unwrap()).unwrap()).unwrap();
        let expected: Vec<_> = case["expected"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|issue| {
                catalog["rules"]
                    .get(issue["rule_id"].as_str().unwrap())
                    .is_some()
            })
            .cloned()
            .collect();
        assert_eq!(actual, Value::Array(expected), "{}", case["name"]);
    }
}
