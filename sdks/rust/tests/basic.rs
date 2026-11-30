use fiscal_tributario_brasil::FiscalDocument;

#[test]
fn validation_is_deterministic() {
    let document = FiscalDocument::default();
    assert_eq!(document.validate(), document.validate());
}
