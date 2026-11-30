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

#[allow(non_snake_case)]
#[path = "bindings/nfe__e110001_v1_00.rs"]
pub mod nfe__e110001_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfe__e110300_v1_00.rs"]
pub mod nfe__e110300_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfe__e412140_v1_00.rs"]
pub mod nfe__e412140_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfe__nfe_v4_00.rs"]
pub mod nfe__nfe_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/nfce__e110001_v1_00.rs"]
pub mod nfce__e110001_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfce__e110300_v1_00.rs"]
pub mod nfce__e110300_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfce__e412140_v1_00.rs"]
pub mod nfce__e412140_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfce__nfe_v4_00.rs"]
pub mod nfce__nfe_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__gtve_v4_00.rs"]
pub mod cte__gtve_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__conssitcte_v4_00.rs"]
pub mod cte__conssitcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__consstatservcte_v4_00.rs"]
pub mod cte__consstatservcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__ctemodalaereo_v4_00.rs"]
pub mod cte__ctemodalaereo_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__ctemodalaquaviario_v4_00.rs"]
pub mod cte__ctemodalaquaviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__ctemodaldutoviario_v4_00.rs"]
pub mod cte__ctemodaldutoviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__ctemodalferroviario_v4_00.rs"]
pub mod cte__ctemodalferroviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__ctemodalrodoviarioos_v4_00.rs"]
pub mod cte__ctemodalrodoviarioos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__ctemodalrodoviario_v4_00.rs"]
pub mod cte__ctemodalrodoviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__ctemultimodal_v4_00.rs"]
pub mod cte__ctemultimodal_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__cteos_v4_00.rs"]
pub mod cte__cteos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__ctesimp_v4_00.rs"]
pub mod cte__ctesimp_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__cte_v4_00.rs"]
pub mod cte__cte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__evapropriacredpres_v4_00.rs"]
pub mod cte__evapropriacredpres_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__evccecte_v4_00.rs"]
pub mod cte__evccecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__evcecte_v4_00.rs"]
pub mod cte__evcecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__evcanccecte_v4_00.rs"]
pub mod cte__evcanccecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__evcanccte_v4_00.rs"]
pub mod cte__evcanccte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__evcanciecte_v4_00.rs"]
pub mod cte__evcanciecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__evcancprestdesacordo_v4_00.rs"]
pub mod cte__evcancprestdesacordo_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__evcancvincpgto_v4_00.rs"]
pub mod cte__evcancvincpgto_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__evepeccte_v4_00.rs"]
pub mod cte__evepeccte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__evgtv_v4_00.rs"]
pub mod cte__evgtv_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__eviecte_v4_00.rs"]
pub mod cte__eviecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__evprestdesacordo_v4_00.rs"]
pub mod cte__evprestdesacordo_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__evregmultimodal_v4_00.rs"]
pub mod cte__evregmultimodal_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__evvincpgto_v4_00.rs"]
pub mod cte__evvincpgto_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__eventocte_v4_00.rs"]
pub mod cte__eventocte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__proccteos_v4_00.rs"]
pub mod cte__proccteos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__procctesimp_v4_00.rs"]
pub mod cte__procctesimp_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__proccte_v4_00.rs"]
pub mod cte__proccte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__proceventocte_v4_00.rs"]
pub mod cte__proceventocte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__procgtve_v4_00.rs"]
pub mod cte__procgtve_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__retcteos_v4_00.rs"]
pub mod cte__retcteos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__retctesimp_v4_00.rs"]
pub mod cte__retctesimp_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__retcte_v4_00.rs"]
pub mod cte__retcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__retconssitcte_v4_00.rs"]
pub mod cte__retconssitcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__retconsstatservcte_v4_00.rs"]
pub mod cte__retconsstatservcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__reteventocte_v4_00.rs"]
pub mod cte__reteventocte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte__retgtve_v4_00.rs"]
pub mod cte__retgtve_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__gtve_v4_00.rs"]
pub mod cte_simples_nacional__gtve_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__conssitcte_v4_00.rs"]
pub mod cte_simples_nacional__conssitcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__consstatservcte_v4_00.rs"]
pub mod cte_simples_nacional__consstatservcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__ctemodalaereo_v4_00.rs"]
pub mod cte_simples_nacional__ctemodalaereo_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__ctemodalaquaviario_v4_00.rs"]
pub mod cte_simples_nacional__ctemodalaquaviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__ctemodaldutoviario_v4_00.rs"]
pub mod cte_simples_nacional__ctemodaldutoviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__ctemodalferroviario_v4_00.rs"]
pub mod cte_simples_nacional__ctemodalferroviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__ctemodalrodoviarioos_v4_00.rs"]
pub mod cte_simples_nacional__ctemodalrodoviarioos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__ctemodalrodoviario_v4_00.rs"]
pub mod cte_simples_nacional__ctemodalrodoviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__ctemultimodal_v4_00.rs"]
pub mod cte_simples_nacional__ctemultimodal_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__cteos_v4_00.rs"]
pub mod cte_simples_nacional__cteos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__ctesimp_v4_00.rs"]
pub mod cte_simples_nacional__ctesimp_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__cte_v4_00.rs"]
pub mod cte_simples_nacional__cte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__evapropriacredpres_v4_00.rs"]
pub mod cte_simples_nacional__evapropriacredpres_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__evccecte_v4_00.rs"]
pub mod cte_simples_nacional__evccecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__evcecte_v4_00.rs"]
pub mod cte_simples_nacional__evcecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__evcanccecte_v4_00.rs"]
pub mod cte_simples_nacional__evcanccecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__evcanccte_v4_00.rs"]
pub mod cte_simples_nacional__evcanccte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__evcanciecte_v4_00.rs"]
pub mod cte_simples_nacional__evcanciecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__evcancprestdesacordo_v4_00.rs"]
pub mod cte_simples_nacional__evcancprestdesacordo_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__evcanctributacaosn_v1_00.rs"]
pub mod cte_simples_nacional__evcanctributacaosn_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__evcancvincpgto_v4_00.rs"]
pub mod cte_simples_nacional__evcancvincpgto_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__evepeccte_v4_00.rs"]
pub mod cte_simples_nacional__evepeccte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__evgtv_v4_00.rs"]
pub mod cte_simples_nacional__evgtv_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__eviecte_v4_00.rs"]
pub mod cte_simples_nacional__eviecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__evprestdesacordo_v4_00.rs"]
pub mod cte_simples_nacional__evprestdesacordo_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__evregmultimodal_v4_00.rs"]
pub mod cte_simples_nacional__evregmultimodal_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__evtributacaosn_v1_00.rs"]
pub mod cte_simples_nacional__evtributacaosn_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__evvincpgto_v4_00.rs"]
pub mod cte_simples_nacional__evvincpgto_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__eventocte_v4_00.rs"]
pub mod cte_simples_nacional__eventocte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__proccteos_v4_00.rs"]
pub mod cte_simples_nacional__proccteos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__procctesimp_v4_00.rs"]
pub mod cte_simples_nacional__procctesimp_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__proccte_v4_00.rs"]
pub mod cte_simples_nacional__proccte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__proceventocte_v4_00.rs"]
pub mod cte_simples_nacional__proceventocte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__procgtve_v4_00.rs"]
pub mod cte_simples_nacional__procgtve_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__retcteos_v4_00.rs"]
pub mod cte_simples_nacional__retcteos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__retctesimp_v4_00.rs"]
pub mod cte_simples_nacional__retctesimp_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__retcte_v4_00.rs"]
pub mod cte_simples_nacional__retcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__retconssitcte_v4_00.rs"]
pub mod cte_simples_nacional__retconssitcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__retconsstatservcte_v4_00.rs"]
pub mod cte_simples_nacional__retconsstatservcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__reteventocte_v4_00.rs"]
pub mod cte_simples_nacional__reteventocte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cte_simples_nacional__retgtve_v4_00.rs"]
pub mod cte_simples_nacional__retgtve_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__gtve_v4_00.rs"]
pub mod cteos__gtve_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__conssitcte_v4_00.rs"]
pub mod cteos__conssitcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__consstatservcte_v4_00.rs"]
pub mod cteos__consstatservcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__ctemodalaereo_v4_00.rs"]
pub mod cteos__ctemodalaereo_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__ctemodalaquaviario_v4_00.rs"]
pub mod cteos__ctemodalaquaviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__ctemodaldutoviario_v4_00.rs"]
pub mod cteos__ctemodaldutoviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__ctemodalferroviario_v4_00.rs"]
pub mod cteos__ctemodalferroviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__ctemodalrodoviarioos_v4_00.rs"]
pub mod cteos__ctemodalrodoviarioos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__ctemodalrodoviario_v4_00.rs"]
pub mod cteos__ctemodalrodoviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__ctemultimodal_v4_00.rs"]
pub mod cteos__ctemultimodal_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__cteos_v4_00.rs"]
pub mod cteos__cteos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__ctesimp_v4_00.rs"]
pub mod cteos__ctesimp_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__cte_v4_00.rs"]
pub mod cteos__cte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__evapropriacredpres_v4_00.rs"]
pub mod cteos__evapropriacredpres_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__evccecte_v4_00.rs"]
pub mod cteos__evccecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__evcecte_v4_00.rs"]
pub mod cteos__evcecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__evcanccecte_v4_00.rs"]
pub mod cteos__evcanccecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__evcanccte_v4_00.rs"]
pub mod cteos__evcanccte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__evcanciecte_v4_00.rs"]
pub mod cteos__evcanciecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__evcancprestdesacordo_v4_00.rs"]
pub mod cteos__evcancprestdesacordo_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__evcancvincpgto_v4_00.rs"]
pub mod cteos__evcancvincpgto_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__evepeccte_v4_00.rs"]
pub mod cteos__evepeccte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__evgtv_v4_00.rs"]
pub mod cteos__evgtv_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__eviecte_v4_00.rs"]
pub mod cteos__eviecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__evprestdesacordo_v4_00.rs"]
pub mod cteos__evprestdesacordo_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__evregmultimodal_v4_00.rs"]
pub mod cteos__evregmultimodal_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__evvincpgto_v4_00.rs"]
pub mod cteos__evvincpgto_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__eventocte_v4_00.rs"]
pub mod cteos__eventocte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__proccteos_v4_00.rs"]
pub mod cteos__proccteos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__procctesimp_v4_00.rs"]
pub mod cteos__procctesimp_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__proccte_v4_00.rs"]
pub mod cteos__proccte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__proceventocte_v4_00.rs"]
pub mod cteos__proceventocte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__procgtve_v4_00.rs"]
pub mod cteos__procgtve_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__retcteos_v4_00.rs"]
pub mod cteos__retcteos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__retctesimp_v4_00.rs"]
pub mod cteos__retctesimp_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__retcte_v4_00.rs"]
pub mod cteos__retcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__retconssitcte_v4_00.rs"]
pub mod cteos__retconssitcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__retconsstatservcte_v4_00.rs"]
pub mod cteos__retconsstatservcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__reteventocte_v4_00.rs"]
pub mod cteos__reteventocte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos__retgtve_v4_00.rs"]
pub mod cteos__retgtve_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__gtve_v4_00.rs"]
pub mod cteos_simples_nacional__gtve_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__conssitcte_v4_00.rs"]
pub mod cteos_simples_nacional__conssitcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__consstatservcte_v4_00.rs"]
pub mod cteos_simples_nacional__consstatservcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__ctemodalaereo_v4_00.rs"]
pub mod cteos_simples_nacional__ctemodalaereo_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__ctemodalaquaviario_v4_00.rs"]
pub mod cteos_simples_nacional__ctemodalaquaviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__ctemodaldutoviario_v4_00.rs"]
pub mod cteos_simples_nacional__ctemodaldutoviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__ctemodalferroviario_v4_00.rs"]
pub mod cteos_simples_nacional__ctemodalferroviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__ctemodalrodoviarioos_v4_00.rs"]
pub mod cteos_simples_nacional__ctemodalrodoviarioos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__ctemodalrodoviario_v4_00.rs"]
pub mod cteos_simples_nacional__ctemodalrodoviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__ctemultimodal_v4_00.rs"]
pub mod cteos_simples_nacional__ctemultimodal_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__cteos_v4_00.rs"]
pub mod cteos_simples_nacional__cteos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__ctesimp_v4_00.rs"]
pub mod cteos_simples_nacional__ctesimp_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__cte_v4_00.rs"]
pub mod cteos_simples_nacional__cte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__evapropriacredpres_v4_00.rs"]
pub mod cteos_simples_nacional__evapropriacredpres_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__evccecte_v4_00.rs"]
pub mod cteos_simples_nacional__evccecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__evcecte_v4_00.rs"]
pub mod cteos_simples_nacional__evcecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__evcanccecte_v4_00.rs"]
pub mod cteos_simples_nacional__evcanccecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__evcanccte_v4_00.rs"]
pub mod cteos_simples_nacional__evcanccte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__evcanciecte_v4_00.rs"]
pub mod cteos_simples_nacional__evcanciecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__evcancprestdesacordo_v4_00.rs"]
pub mod cteos_simples_nacional__evcancprestdesacordo_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__evcanctributacaosn_v1_00.rs"]
pub mod cteos_simples_nacional__evcanctributacaosn_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__evcancvincpgto_v4_00.rs"]
pub mod cteos_simples_nacional__evcancvincpgto_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__evepeccte_v4_00.rs"]
pub mod cteos_simples_nacional__evepeccte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__evgtv_v4_00.rs"]
pub mod cteos_simples_nacional__evgtv_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__eviecte_v4_00.rs"]
pub mod cteos_simples_nacional__eviecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__evprestdesacordo_v4_00.rs"]
pub mod cteos_simples_nacional__evprestdesacordo_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__evregmultimodal_v4_00.rs"]
pub mod cteos_simples_nacional__evregmultimodal_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__evtributacaosn_v1_00.rs"]
pub mod cteos_simples_nacional__evtributacaosn_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__evvincpgto_v4_00.rs"]
pub mod cteos_simples_nacional__evvincpgto_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__eventocte_v4_00.rs"]
pub mod cteos_simples_nacional__eventocte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__proccteos_v4_00.rs"]
pub mod cteos_simples_nacional__proccteos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__procctesimp_v4_00.rs"]
pub mod cteos_simples_nacional__procctesimp_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__proccte_v4_00.rs"]
pub mod cteos_simples_nacional__proccte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__proceventocte_v4_00.rs"]
pub mod cteos_simples_nacional__proceventocte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__procgtve_v4_00.rs"]
pub mod cteos_simples_nacional__procgtve_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__retcteos_v4_00.rs"]
pub mod cteos_simples_nacional__retcteos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__retctesimp_v4_00.rs"]
pub mod cteos_simples_nacional__retctesimp_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__retcte_v4_00.rs"]
pub mod cteos_simples_nacional__retcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__retconssitcte_v4_00.rs"]
pub mod cteos_simples_nacional__retconssitcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__retconsstatservcte_v4_00.rs"]
pub mod cteos_simples_nacional__retconsstatservcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__reteventocte_v4_00.rs"]
pub mod cteos_simples_nacional__reteventocte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/cteos_simples_nacional__retgtve_v4_00.rs"]
pub mod cteos_simples_nacional__retgtve_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__gtve_v4_00.rs"]
pub mod gtve__gtve_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__conssitcte_v4_00.rs"]
pub mod gtve__conssitcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__consstatservcte_v4_00.rs"]
pub mod gtve__consstatservcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__ctemodalaereo_v4_00.rs"]
pub mod gtve__ctemodalaereo_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__ctemodalaquaviario_v4_00.rs"]
pub mod gtve__ctemodalaquaviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__ctemodaldutoviario_v4_00.rs"]
pub mod gtve__ctemodaldutoviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__ctemodalferroviario_v4_00.rs"]
pub mod gtve__ctemodalferroviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__ctemodalrodoviarioos_v4_00.rs"]
pub mod gtve__ctemodalrodoviarioos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__ctemodalrodoviario_v4_00.rs"]
pub mod gtve__ctemodalrodoviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__ctemultimodal_v4_00.rs"]
pub mod gtve__ctemultimodal_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__cteos_v4_00.rs"]
pub mod gtve__cteos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__ctesimp_v4_00.rs"]
pub mod gtve__ctesimp_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__cte_v4_00.rs"]
pub mod gtve__cte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__evapropriacredpres_v4_00.rs"]
pub mod gtve__evapropriacredpres_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__evccecte_v4_00.rs"]
pub mod gtve__evccecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__evcecte_v4_00.rs"]
pub mod gtve__evcecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__evcanccecte_v4_00.rs"]
pub mod gtve__evcanccecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__evcanccte_v4_00.rs"]
pub mod gtve__evcanccte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__evcanciecte_v4_00.rs"]
pub mod gtve__evcanciecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__evcancprestdesacordo_v4_00.rs"]
pub mod gtve__evcancprestdesacordo_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__evcancvincpgto_v4_00.rs"]
pub mod gtve__evcancvincpgto_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__evepeccte_v4_00.rs"]
pub mod gtve__evepeccte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__evgtv_v4_00.rs"]
pub mod gtve__evgtv_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__eviecte_v4_00.rs"]
pub mod gtve__eviecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__evprestdesacordo_v4_00.rs"]
pub mod gtve__evprestdesacordo_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__evregmultimodal_v4_00.rs"]
pub mod gtve__evregmultimodal_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__evvincpgto_v4_00.rs"]
pub mod gtve__evvincpgto_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__eventocte_v4_00.rs"]
pub mod gtve__eventocte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__proccteos_v4_00.rs"]
pub mod gtve__proccteos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__procctesimp_v4_00.rs"]
pub mod gtve__procctesimp_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__proccte_v4_00.rs"]
pub mod gtve__proccte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__proceventocte_v4_00.rs"]
pub mod gtve__proceventocte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__procgtve_v4_00.rs"]
pub mod gtve__procgtve_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__retcteos_v4_00.rs"]
pub mod gtve__retcteos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__retctesimp_v4_00.rs"]
pub mod gtve__retctesimp_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__retcte_v4_00.rs"]
pub mod gtve__retcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__retconssitcte_v4_00.rs"]
pub mod gtve__retconssitcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__retconsstatservcte_v4_00.rs"]
pub mod gtve__retconsstatservcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__reteventocte_v4_00.rs"]
pub mod gtve__reteventocte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve__retgtve_v4_00.rs"]
pub mod gtve__retgtve_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__gtve_v4_00.rs"]
pub mod gtve_simples_nacional__gtve_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__conssitcte_v4_00.rs"]
pub mod gtve_simples_nacional__conssitcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__consstatservcte_v4_00.rs"]
pub mod gtve_simples_nacional__consstatservcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__ctemodalaereo_v4_00.rs"]
pub mod gtve_simples_nacional__ctemodalaereo_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__ctemodalaquaviario_v4_00.rs"]
pub mod gtve_simples_nacional__ctemodalaquaviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__ctemodaldutoviario_v4_00.rs"]
pub mod gtve_simples_nacional__ctemodaldutoviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__ctemodalferroviario_v4_00.rs"]
pub mod gtve_simples_nacional__ctemodalferroviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__ctemodalrodoviarioos_v4_00.rs"]
pub mod gtve_simples_nacional__ctemodalrodoviarioos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__ctemodalrodoviario_v4_00.rs"]
pub mod gtve_simples_nacional__ctemodalrodoviario_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__ctemultimodal_v4_00.rs"]
pub mod gtve_simples_nacional__ctemultimodal_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__cteos_v4_00.rs"]
pub mod gtve_simples_nacional__cteos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__ctesimp_v4_00.rs"]
pub mod gtve_simples_nacional__ctesimp_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__cte_v4_00.rs"]
pub mod gtve_simples_nacional__cte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__evapropriacredpres_v4_00.rs"]
pub mod gtve_simples_nacional__evapropriacredpres_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__evccecte_v4_00.rs"]
pub mod gtve_simples_nacional__evccecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__evcecte_v4_00.rs"]
pub mod gtve_simples_nacional__evcecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__evcanccecte_v4_00.rs"]
pub mod gtve_simples_nacional__evcanccecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__evcanccte_v4_00.rs"]
pub mod gtve_simples_nacional__evcanccte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__evcanciecte_v4_00.rs"]
pub mod gtve_simples_nacional__evcanciecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__evcancprestdesacordo_v4_00.rs"]
pub mod gtve_simples_nacional__evcancprestdesacordo_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__evcanctributacaosn_v1_00.rs"]
pub mod gtve_simples_nacional__evcanctributacaosn_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__evcancvincpgto_v4_00.rs"]
pub mod gtve_simples_nacional__evcancvincpgto_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__evepeccte_v4_00.rs"]
pub mod gtve_simples_nacional__evepeccte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__evgtv_v4_00.rs"]
pub mod gtve_simples_nacional__evgtv_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__eviecte_v4_00.rs"]
pub mod gtve_simples_nacional__eviecte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__evprestdesacordo_v4_00.rs"]
pub mod gtve_simples_nacional__evprestdesacordo_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__evregmultimodal_v4_00.rs"]
pub mod gtve_simples_nacional__evregmultimodal_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__evtributacaosn_v1_00.rs"]
pub mod gtve_simples_nacional__evtributacaosn_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__evvincpgto_v4_00.rs"]
pub mod gtve_simples_nacional__evvincpgto_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__eventocte_v4_00.rs"]
pub mod gtve_simples_nacional__eventocte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__proccteos_v4_00.rs"]
pub mod gtve_simples_nacional__proccteos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__procctesimp_v4_00.rs"]
pub mod gtve_simples_nacional__procctesimp_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__proccte_v4_00.rs"]
pub mod gtve_simples_nacional__proccte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__proceventocte_v4_00.rs"]
pub mod gtve_simples_nacional__proceventocte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__procgtve_v4_00.rs"]
pub mod gtve_simples_nacional__procgtve_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__retcteos_v4_00.rs"]
pub mod gtve_simples_nacional__retcteos_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__retctesimp_v4_00.rs"]
pub mod gtve_simples_nacional__retctesimp_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__retcte_v4_00.rs"]
pub mod gtve_simples_nacional__retcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__retconssitcte_v4_00.rs"]
pub mod gtve_simples_nacional__retconssitcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__retconsstatservcte_v4_00.rs"]
pub mod gtve_simples_nacional__retconsstatservcte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__reteventocte_v4_00.rs"]
pub mod gtve_simples_nacional__reteventocte_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/gtve_simples_nacional__retgtve_v4_00.rs"]
pub mod gtve_simples_nacional__retgtve_v4_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__consmdfenaoenc_v3_00.rs"]
pub mod mdfe__consmdfenaoenc_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__consrecimdfe_v3_00.rs"]
pub mod mdfe__consrecimdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__conssitmdfe_v3_00.rs"]
pub mod mdfe__conssitmdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__consstatservmdfe_v3_00.rs"]
pub mod mdfe__consstatservmdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__distmdfe_v3_00.rs"]
pub mod mdfe__distmdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__envimdfe_v3_00.rs"]
pub mod mdfe__envimdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__evalteracaopagtoservmdfe_v3_00.rs"]
pub mod mdfe__evalteracaopagtoservmdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__evcancmdfe_v3_00.rs"]
pub mod mdfe__evcancmdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__evconfirmaservmdfe_v3_00.rs"]
pub mod mdfe__evconfirmaservmdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__evencmdfe_v3_00.rs"]
pub mod mdfe__evencmdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__evinccondutormdfe_v3_00.rs"]
pub mod mdfe__evinccondutormdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__evinclusaodfemdfe_v3_00.rs"]
pub mod mdfe__evinclusaodfemdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__evpagtoopermdfe_v3_00.rs"]
pub mod mdfe__evpagtoopermdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__eventomdfe_v3_00.rs"]
pub mod mdfe__eventomdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__mdfeconsultadfe_v3_00.rs"]
pub mod mdfe__mdfeconsultadfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__mdfemodalaereo_v3_00.rs"]
pub mod mdfe__mdfemodalaereo_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__mdfemodalaquaviario_v3_00.rs"]
pub mod mdfe__mdfemodalaquaviario_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__mdfemodalferroviario_v3_00.rs"]
pub mod mdfe__mdfemodalferroviario_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__mdfemodalrodoviario_v3_00.rs"]
pub mod mdfe__mdfemodalrodoviario_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__mdfe_v3_00.rs"]
pub mod mdfe__mdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__proceventomdfe_v3_00.rs"]
pub mod mdfe__proceventomdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__procmdfe_v3_00.rs"]
pub mod mdfe__procmdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__retconsmdfenaoenc_v3_00.rs"]
pub mod mdfe__retconsmdfenaoenc_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__retconsrecimdfe_v3_00.rs"]
pub mod mdfe__retconsrecimdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__retconssitmdfe_v3_00.rs"]
pub mod mdfe__retconssitmdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__retconsstatservmdfe_v3_00.rs"]
pub mod mdfe__retconsstatservmdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__retdistmdfe_v3_00.rs"]
pub mod mdfe__retdistmdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__retenvimdfe_v3_00.rs"]
pub mod mdfe__retenvimdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__reteventomdfe_v3_00.rs"]
pub mod mdfe__reteventomdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__retmdfeconsultadfe_v3_00.rs"]
pub mod mdfe__retmdfeconsultadfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/mdfe__retmdfe_v3_00.rs"]
pub mod mdfe__retmdfe_v3_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe__bpeta_v1_00.rs"]
pub mod bpe__bpeta_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe__bpetm_v1_00.rs"]
pub mod bpe__bpetm_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe__bpe_v1_00.rs"]
pub mod bpe__bpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe__conssitbpe_v1_00.rs"]
pub mod bpe__conssitbpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe__consstatservbpe_v1_00.rs"]
pub mod bpe__consstatservbpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe__evalteracaopoltrona_v1_00.rs"]
pub mod bpe__evalteracaopoltrona_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe__evcancbpe_v1_00.rs"]
pub mod bpe__evcancbpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe__evcancvincpgto_v1_00.rs"]
pub mod bpe__evcancvincpgto_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe__evexcessobagagem_v1_00.rs"]
pub mod bpe__evexcessobagagem_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe__evnaoembbpe_v1_00.rs"]
pub mod bpe__evnaoembbpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe__evvincpgto_v1_00.rs"]
pub mod bpe__evvincpgto_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe__eventobpe_v1_00.rs"]
pub mod bpe__eventobpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe__procbpetm_v1_00.rs"]
pub mod bpe__procbpetm_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe__procbpe_v1_00.rs"]
pub mod bpe__procbpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe__proceventobpe_v1_00.rs"]
pub mod bpe__proceventobpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe__retbpe_v1_00.rs"]
pub mod bpe__retbpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe__retconssitbpe_v1_00.rs"]
pub mod bpe__retconssitbpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe__retconsstatservbpe_v1_00.rs"]
pub mod bpe__retconsstatservbpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe__reteventobpe_v1_00.rs"]
pub mod bpe__reteventobpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__bpeta_v1_00.rs"]
pub mod bpe_simples_nacional__bpeta_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__bpetm_v1_00.rs"]
pub mod bpe_simples_nacional__bpetm_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__bpe_v1_00.rs"]
pub mod bpe_simples_nacional__bpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__conssitbpe_v1_00.rs"]
pub mod bpe_simples_nacional__conssitbpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__consstatservbpe_v1_00.rs"]
pub mod bpe_simples_nacional__consstatservbpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__evalteracaopoltrona_v1_00.rs"]
pub mod bpe_simples_nacional__evalteracaopoltrona_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__evcancbpe_v1_00.rs"]
pub mod bpe_simples_nacional__evcancbpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__evcanctributacaosn_v1_00.rs"]
pub mod bpe_simples_nacional__evcanctributacaosn_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__evcancvincpgto_v1_00.rs"]
pub mod bpe_simples_nacional__evcancvincpgto_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__evexcessobagagem_v1_00.rs"]
pub mod bpe_simples_nacional__evexcessobagagem_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__evnaoembbpe_v1_00.rs"]
pub mod bpe_simples_nacional__evnaoembbpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__evtributacaosn_v1_00.rs"]
pub mod bpe_simples_nacional__evtributacaosn_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__evvincpgto_v1_00.rs"]
pub mod bpe_simples_nacional__evvincpgto_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__eventobpe_v1_00.rs"]
pub mod bpe_simples_nacional__eventobpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__procbpetm_v1_00.rs"]
pub mod bpe_simples_nacional__procbpetm_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__procbpe_v1_00.rs"]
pub mod bpe_simples_nacional__procbpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__proceventobpe_v1_00.rs"]
pub mod bpe_simples_nacional__proceventobpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__retbpe_v1_00.rs"]
pub mod bpe_simples_nacional__retbpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__retconssitbpe_v1_00.rs"]
pub mod bpe_simples_nacional__retconssitbpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__retconsstatservbpe_v1_00.rs"]
pub mod bpe_simples_nacional__retconsstatservbpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/bpe_simples_nacional__reteventobpe_v1_00.rs"]
pub mod bpe_simples_nacional__reteventobpe_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom__conssitnfcom_v1_00.rs"]
pub mod nfcom__conssitnfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom__consstatservnfcom_v1_00.rs"]
pub mod nfcom__consstatservnfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom__evcancnfcom_v1_00.rs"]
pub mod nfcom__evcancnfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom__evcancvincpgto_v1_00.rs"]
pub mod nfcom__evcancvincpgto_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom__evvincpgto_v1_00.rs"]
pub mod nfcom__evvincpgto_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom__eventonfcom_v1_00.rs"]
pub mod nfcom__eventonfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom__nfcom_v1_00.rs"]
pub mod nfcom__nfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom__proceventonfcom_v1_00.rs"]
pub mod nfcom__proceventonfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom__procnfcom_v1_00.rs"]
pub mod nfcom__procnfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom__retconssitnfcom_v1_00.rs"]
pub mod nfcom__retconssitnfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom__retconsstatservnfcom_v1_00.rs"]
pub mod nfcom__retconsstatservnfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom__reteventonfcom_v1_00.rs"]
pub mod nfcom__reteventonfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom__retnfcom_v1_00.rs"]
pub mod nfcom__retnfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom_simples_nacional__conssitnfcom_v1_00.rs"]
pub mod nfcom_simples_nacional__conssitnfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom_simples_nacional__consstatservnfcom_v1_00.rs"]
pub mod nfcom_simples_nacional__consstatservnfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom_simples_nacional__evcancnfcom_v1_00.rs"]
pub mod nfcom_simples_nacional__evcancnfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom_simples_nacional__evcanctributacaosn_v1_00.rs"]
pub mod nfcom_simples_nacional__evcanctributacaosn_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom_simples_nacional__evcancvincpgto_v1_00.rs"]
pub mod nfcom_simples_nacional__evcancvincpgto_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom_simples_nacional__evtributacaosn_v1_00.rs"]
pub mod nfcom_simples_nacional__evtributacaosn_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom_simples_nacional__evvincpgto_v1_00.rs"]
pub mod nfcom_simples_nacional__evvincpgto_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom_simples_nacional__eventonfcom_v1_00.rs"]
pub mod nfcom_simples_nacional__eventonfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom_simples_nacional__nfcom_v1_00.rs"]
pub mod nfcom_simples_nacional__nfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom_simples_nacional__proceventonfcom_v1_00.rs"]
pub mod nfcom_simples_nacional__proceventonfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom_simples_nacional__procnfcom_v1_00.rs"]
pub mod nfcom_simples_nacional__procnfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom_simples_nacional__retconssitnfcom_v1_00.rs"]
pub mod nfcom_simples_nacional__retconssitnfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom_simples_nacional__retconsstatservnfcom_v1_00.rs"]
pub mod nfcom_simples_nacional__retconsstatservnfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom_simples_nacional__reteventonfcom_v1_00.rs"]
pub mod nfcom_simples_nacional__reteventonfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfcom_simples_nacional__retnfcom_v1_00.rs"]
pub mod nfcom_simples_nacional__retnfcom_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nf3e__consrecinf3e_v1_00.rs"]
pub mod nf3e__consrecinf3e_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nf3e__conssitnf3e_v1_00.rs"]
pub mod nf3e__conssitnf3e_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nf3e__consstatservnf3e_v1_00.rs"]
pub mod nf3e__consstatservnf3e_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nf3e__evcancnf3e_v1_00.rs"]
pub mod nf3e__evcancnf3e_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nf3e__evcancvincpgto_v1_00.rs"]
pub mod nf3e__evcancvincpgto_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nf3e__evvincpgto_v1_00.rs"]
pub mod nf3e__evvincpgto_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nf3e__eventonf3e_v1_00.rs"]
pub mod nf3e__eventonf3e_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nf3e__nf3e_v1_00.rs"]
pub mod nf3e__nf3e_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nf3e__proceventonf3e_v1_00.rs"]
pub mod nf3e__proceventonf3e_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nf3e__procnf3e_v1_00.rs"]
pub mod nf3e__procnf3e_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nf3e__retconsrecinf3e_v1_00.rs"]
pub mod nf3e__retconsrecinf3e_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nf3e__retconssitnf3e_v1_00.rs"]
pub mod nf3e__retconssitnf3e_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nf3e__retconsstatservnf3e_v1_00.rs"]
pub mod nf3e__retconsstatservnf3e_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nf3e__reteventonf3e_v1_00.rs"]
pub mod nf3e__reteventonf3e_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nf3e__retnf3e_v1_00.rs"]
pub mod nf3e__retnf3e_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfse__schemas_1_00_cnc_v1_00.rs"]
pub mod nfse__schemas_1_00_cnc_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfse__dps_v1_00.rs"]
pub mod nfse__dps_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfse__nfse_v1_00.rs"]
pub mod nfse__nfse_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfse__evento_v1_00.rs"]
pub mod nfse__evento_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfse__pedregevento_v1_00.rs"]
pub mod nfse__pedregevento_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfse__schemas_1_01_cnc_v1_00.rs"]
pub mod nfse__schemas_1_01_cnc_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfse__dps_v1_01.rs"]
pub mod nfse__dps_v1_01;
#[allow(non_snake_case)]
#[path = "bindings/nfse__nfse_v1_01.rs"]
pub mod nfse__nfse_v1_01;
#[allow(non_snake_case)]
#[path = "bindings/nfse__evento_v1_01.rs"]
pub mod nfse__evento_v1_01;
#[allow(non_snake_case)]
#[path = "bindings/nfse__pedregevento_v1_01.rs"]
pub mod nfse__pedregevento_v1_01;
#[allow(non_snake_case)]
#[path = "bindings/dce__conssitdce_v1_00.rs"]
pub mod dce__conssitdce_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/dce__consstatservdce_v1_00.rs"]
pub mod dce__consstatservdce_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/dce__retconssitdce_v1_00.rs"]
pub mod dce__retconssitdce_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/dce__retconsstatservdce_v1_00.rs"]
pub mod dce__retconsstatservdce_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/dce__dce_v1_00.rs"]
pub mod dce__dce_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/dce__procdce_v1_00.rs"]
pub mod dce__procdce_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/dce__retdce_v1_00.rs"]
pub mod dce__retdce_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/dce__evcancdce_v1_00.rs"]
pub mod dce__evcancdce_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/dce__eventodce_v1_00.rs"]
pub mod dce__eventodce_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/dce__proceventodce_v1_00.rs"]
pub mod dce__proceventodce_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/dce__reteventodce_v1_00.rs"]
pub mod dce__reteventodce_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfag__conssitnfag_v1_00.rs"]
pub mod nfag__conssitnfag_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfag__consstatservnfag_v1_00.rs"]
pub mod nfag__consstatservnfag_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfag__evcancnfag_v1_00.rs"]
pub mod nfag__evcancnfag_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfag__evcancvincpgto_v1_00.rs"]
pub mod nfag__evcancvincpgto_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfag__evvincpgto_v1_00.rs"]
pub mod nfag__evvincpgto_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfag__eventonfag_v1_00.rs"]
pub mod nfag__eventonfag_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfag__nfag_v1_00.rs"]
pub mod nfag__nfag_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfag__proceventonfag_v1_00.rs"]
pub mod nfag__proceventonfag_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfag__procnfag_v1_00.rs"]
pub mod nfag__procnfag_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfag__retconssitnfag_v1_00.rs"]
pub mod nfag__retconssitnfag_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfag__retconsstatservnfag_v1_00.rs"]
pub mod nfag__retconsstatservnfag_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfag__reteventonfag_v1_00.rs"]
pub mod nfag__reteventonfag_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfag__retnfag_v1_00.rs"]
pub mod nfag__retnfag_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfgas__conssitnfgas_v1_00.rs"]
pub mod nfgas__conssitnfgas_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfgas__consstatservnfgas_v1_00.rs"]
pub mod nfgas__consstatservnfgas_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfgas__evcancnfgas_v1_00.rs"]
pub mod nfgas__evcancnfgas_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfgas__evcancvincpgto_v1_00.rs"]
pub mod nfgas__evcancvincpgto_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfgas__evvincpgto_v1_00.rs"]
pub mod nfgas__evvincpgto_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfgas__eventonfgas_v1_00.rs"]
pub mod nfgas__eventonfgas_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfgas__nfgas_v1_00.rs"]
pub mod nfgas__nfgas_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfgas__proceventonfgas_v1_00.rs"]
pub mod nfgas__proceventonfgas_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfgas__procnfgas_v1_00.rs"]
pub mod nfgas__procnfgas_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfgas__retconssitnfgas_v1_00.rs"]
pub mod nfgas__retconssitnfgas_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfgas__retconsstatservnfgas_v1_00.rs"]
pub mod nfgas__retconsstatservnfgas_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfgas__reteventonfgas_v1_00.rs"]
pub mod nfgas__reteventonfgas_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfgas__retnfgas_v1_00.rs"]
pub mod nfgas__retnfgas_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfeabi__nfeabi_v1_00.rs"]
pub mod nfeabi__nfeabi_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfeabi__conssitnfeabi_v1_00.rs"]
pub mod nfeabi__conssitnfeabi_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfeabi__consstatservnfeabi_v1_00.rs"]
pub mod nfeabi__consstatservnfeabi_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfeabi__evapropcredindnfeabi_v1_00.rs"]
pub mod nfeabi__evapropcredindnfeabi_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfeabi__evcancnfeabi_v1_00.rs"]
pub mod nfeabi__evcancnfeabi_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfeabi__evdesfazimalienacnfeabi_v1_00.rs"]
pub mod nfeabi__evdesfazimalienacnfeabi_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfeabi__evpagparcelanfeabi_v1_00.rs"]
pub mod nfeabi__evpagparcelanfeabi_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfeabi__eventonfeabi_v1_00.rs"]
pub mod nfeabi__eventonfeabi_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfeabi__proceventonfeabi_v1_00.rs"]
pub mod nfeabi__proceventonfeabi_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfeabi__procnfeabi_v1_00.rs"]
pub mod nfeabi__procnfeabi_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfeabi__retconssitnfeabi_v1_00.rs"]
pub mod nfeabi__retconssitnfeabi_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfeabi__retconsstatservnfeabi_v1_00.rs"]
pub mod nfeabi__retconsstatservnfeabi_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfeabi__reteventonfeabi_v1_00.rs"]
pub mod nfeabi__reteventonfeabi_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfeabi__retnfeabi_v1_00.rs"]
pub mod nfeabi__retnfeabi_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfsevia__eventovia_v1_01.rs"]
pub mod nfsevia__eventovia_v1_01;
#[allow(non_snake_case)]
#[path = "bindings/nfsevia__nfsevia_v1_01.rs"]
pub mod nfsevia__nfsevia_v1_01;
#[allow(non_snake_case)]
#[path = "bindings/nfsevia__proceventovia_v1_01.rs"]
pub mod nfsevia__proceventovia_v1_01;
#[allow(non_snake_case)]
#[path = "bindings/nfsevia__procnfsevia_v1_01.rs"]
pub mod nfsevia__procnfsevia_v1_01;
#[allow(non_snake_case)]
#[path = "bindings/nfeouro__dao_v1_00.rs"]
pub mod nfeouro__dao_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/nfeouro__nfeouro_v1_00.rs"]
pub mod nfeouro__nfeouro_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/dao__dao_v1_00.rs"]
pub mod dao__dao_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/dao__nfeouro_v1_00.rs"]
pub mod dao__nfeouro_v1_00;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__enviolotedere_v1_0_1.rs"]
pub mod dere_previa__enviolotedere_v1_0_1;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtantecreceb_v0_0_2.rs"]
pub mod dere_previa__evtantecreceb_v0_0_2;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtaplicrestec_v1_0_0.rs"]
pub mod dere_previa__evtaplicrestec_v1_0_0;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtarranjocreddest_v0_0_2.rs"]
pub mod dere_previa__evtarranjocreddest_v0_0_2;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtarranjopartic_v0_0_2.rs"]
pub mod dere_previa__evtarranjopartic_v0_0_2;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtarrendmerc_v0_0_2.rs"]
pub mod dere_previa__evtarrendmerc_v0_0_2;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtbalancete_v1_0_1.rs"]
pub mod dere_previa__evtbalancete_v1_0_1;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtdebopofpublic_v0_0_3.rs"]
pub mod dere_previa__evtdebopofpublic_v0_0_3;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtfechmensal_v0_0_2.rs"]
pub mod dere_previa__evtfechmensal_v0_0_2;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtidapostprem_v0_0_2.rs"]
pub mod dere_previa__evtidapostprem_v0_0_2;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtinfocontrib_v1_0_1.rs"]
pub mod dere_previa__evtinfocontrib_v1_0_1;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtinfocotistas_v0_0_1.rs"]
pub mod dere_previa__evtinfocotistas_v0_0_1;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtoperfinanc_v0_0_2.rs"]
pub mod dere_previa__evtoperfinanc_v0_0_2;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtpgcc_v1_0_4.rs"]
pub mod dere_previa__evtpgcc_v1_0_4;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtplassistsaude_v0_0_2.rs"]
pub mod dere_previa__evtplassistsaude_v0_0_2;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtreabertmensal_v0_0_1.rs"]
pub mod dere_previa__evtreabertmensal_v0_0_1;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtreldeducoes_v0_0_2.rs"]
pub mod dere_previa__evtreldeducoes_v0_0_2;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtretornoaplicfin_v1_0_0.rs"]
pub mod dere_previa__evtretornoaplicfin_v1_0_0;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtretornobalan_v1_0_0.rs"]
pub mod dere_previa__evtretornobalan_v1_0_0;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtretornomensal_v0_0_2.rs"]
pub mod dere_previa__evtretornomensal_v0_0_2;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtretornopmensal_v0_0_1.rs"]
pub mod dere_previa__evtretornopmensal_v0_0_1;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtretornorded_v0_0_1.rs"]
pub mod dere_previa__evtretornorded_v0_0_1;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtretornoreabert_v0_0_1.rs"]
pub mod dere_previa__evtretornoreabert_v0_0_1;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtretornotabela_v1_0_1.rs"]
pub mod dere_previa__evtretornotabela_v1_0_1;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtretornotitpub_v0_0_2.rs"]
pub mod dere_previa__evtretornotitpub_v0_0_2;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtretornotransac_v0_0_2.rs"]
pub mod dere_previa__evtretornotransac_v0_0_2;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtsegelemscob_v0_0_1.rs"]
pub mod dere_previa__evtsegelemscob_v0_0_1;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtsegprevcap_v0_0_2.rs"]
pub mod dere_previa__evtsegprevcap_v0_0_2;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtservrempreco_v0_0_2.rs"]
pub mod dere_previa__evtservrempreco_v0_0_2;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__evtservremtarifa_v0_0_2.rs"]
pub mod dere_previa__evtservremtarifa_v0_0_2;
#[allow(non_snake_case)]
#[path = "bindings/dere_previa__retornolotedere_v1_0_1.rs"]
pub mod dere_previa__retornolotedere_v1_0_1;
#[allow(non_snake_case)]
#[path = "bindings/dere_producao__enviolotedere_v1_0_1.rs"]
pub mod dere_producao__enviolotedere_v1_0_1;
#[allow(non_snake_case)]
#[path = "bindings/dere_producao__evtinfocontrib_v1_0_1.rs"]
pub mod dere_producao__evtinfocontrib_v1_0_1;
#[allow(non_snake_case)]
#[path = "bindings/dere_producao__evtpgcc_v1_0_4.rs"]
pub mod dere_producao__evtpgcc_v1_0_4;
#[allow(non_snake_case)]
#[path = "bindings/dere_producao__evtretornotabela_v1_0_1.rs"]
pub mod dere_producao__evtretornotabela_v1_0_1;
#[allow(non_snake_case)]
#[path = "bindings/dere_producao__retornolotedere_v1_0_1.rs"]
pub mod dere_producao__retornolotedere_v1_0_1;
mod schema_validation;
pub use schema_validation::validate_xml;
mod native_xml;
pub use native_xml::{marshal_xml, parse_xml, XmlFragment, XmlValue};
mod fiscal_rules;
pub use fiscal_rules::{validate_nfe, FiscalIssue};
