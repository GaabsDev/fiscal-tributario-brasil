//! Models generated from audited Fiscal IR.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FiscalDocument {
    /// Informações da Nota Fiscal eletrônica
    pub inf_n_fe: String,
    /// Campo definido pelo leiaute fiscal oficial.
    pub signature: std::collections::BTreeMap<String, String>,
    /// Informações suplementares Nota Fiscal
    pub inf_n_fe_supl: Option<String>,
}

impl FiscalDocument {
    pub fn validate(&self) -> Vec<&'static str> {
        let mut errors = Vec::new();
        if self.inf_n_fe.is_empty() { errors.push("infNFe is required"); }
        errors
    }
}
