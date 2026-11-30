#![allow(non_snake_case, non_camel_case_types, clippy::box_collection)]
#[derive(Debug, Clone, Default)]
pub struct RawElement { pub XmlName: std::string::String, pub Attrs: std::vec::Vec<(std::string::String, std::string::String)>, pub InnerXML: std::string::String, pub Namespaces: std::vec::Vec<(std::string::String, std::string::String)> }
impl crate::XmlValue for RawElement {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XmlName: crate::XmlValue::read_value(&_value["XmlName"])?,
            Attrs: crate::XmlValue::read_value(&_value["Attrs"])?,
            InnerXML: crate::XmlValue::read_value(&_value["InnerXML"])?,
            Namespaces: crate::XmlValue::read_value(&_value["Namespaces"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XmlName".to_owned(), crate::XmlValue::write_value(&self.XmlName));
        fields.insert("Attrs".to_owned(), crate::XmlValue::write_value(&self.Attrs));
        fields.insert("InnerXML".to_owned(), crate::XmlValue::write_value(&self.InnerXML));
        fields.insert("Namespaces".to_owned(), crate::XmlValue::write_value(&self.Namespaces));
        serde_json::Value::Object(fields)
    }
}
pub type TAmb = std::string::String;
pub type TCOrgaoIBGE = std::string::String;
pub type TCRT = std::string::String;
pub type TChDFe = std::string::String;
pub type TCNPJ = std::string::String;
pub type TCNPJOpc = std::string::String;
pub type TCNPJVar = std::string::String;
pub type TCodMunIBGE = std::string::String;
pub type TCodUFIBGE = std::string::String;
pub type TCodUFIBGEEX = std::string::String;
pub type TCompet = std::string::String;
pub type TCPF = std::string::String;
pub type TCPFVar = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCeIde {
    pub CUF: TCodUFIBGE,
    pub CDC: std::string::String,
    pub Mod: TModDCe,
    pub Serie: TSerie,
    pub NDC: TNF,
    pub DhEmi: TDateTimeUTC,
    pub TpEmis: TtpEmis,
    pub TpEmit: std::string::String,
    pub NSiteAutoriz: std::string::String,
    pub CDV: std::string::String,
    pub TpAmb: TAmb,
    pub VerProc: std::string::String,
}
impl crate::XmlValue for TDCeInfDCeIde {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            CDC: crate::XmlValue::read_value(&_value["CDC"])?,
            Mod: crate::XmlValue::read_value(&_value["Mod"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NDC: crate::XmlValue::read_value(&_value["NDC"])?,
            DhEmi: crate::XmlValue::read_value(&_value["DhEmi"])?,
            TpEmis: crate::XmlValue::read_value(&_value["TpEmis"])?,
            TpEmit: crate::XmlValue::read_value(&_value["TpEmit"])?,
            NSiteAutoriz: crate::XmlValue::read_value(&_value["NSiteAutoriz"])?,
            CDV: crate::XmlValue::read_value(&_value["CDV"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerProc: crate::XmlValue::read_value(&_value["VerProc"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CUF".to_owned(), crate::XmlValue::write_value(&self.CUF));
        fields.insert("CDC".to_owned(), crate::XmlValue::write_value(&self.CDC));
        fields.insert("Mod".to_owned(), crate::XmlValue::write_value(&self.Mod));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NDC".to_owned(), crate::XmlValue::write_value(&self.NDC));
        fields.insert("DhEmi".to_owned(), crate::XmlValue::write_value(&self.DhEmi));
        fields.insert("TpEmis".to_owned(), crate::XmlValue::write_value(&self.TpEmis));
        fields.insert("TpEmit".to_owned(), crate::XmlValue::write_value(&self.TpEmit));
        fields.insert("NSiteAutoriz".to_owned(), crate::XmlValue::write_value(&self.NSiteAutoriz));
        fields.insert("CDV".to_owned(), crate::XmlValue::write_value(&self.CDV));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("VerProc".to_owned(), crate::XmlValue::write_value(&self.VerProc));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCeEmit {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IDOutros: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub EnderEmit: TEndeEmi,
}
impl crate::XmlValue for TDCeInfDCeEmit {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IDOutros: crate::XmlValue::read_value(&_value["IDOutros"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            EnderEmit: crate::XmlValue::read_value(&_value["EnderEmit"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IDOutros".to_owned(), crate::XmlValue::write_value(&self.IDOutros));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("EnderEmit".to_owned(), crate::XmlValue::write_value(&self.EnderEmit));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCeFisco {
    pub CNPJ: TCNPJOpc,
    pub XOrgao: std::string::String,
    pub UF: TUF,
}
impl crate::XmlValue for TDCeInfDCeFisco {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            XOrgao: crate::XmlValue::read_value(&_value["XOrgao"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("XOrgao".to_owned(), crate::XmlValue::write_value(&self.XOrgao));
        fields.insert("UF".to_owned(), crate::XmlValue::write_value(&self.UF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCeMarketplace {
    pub CNPJ: TCNPJOpc,
    pub XNome: std::string::String,
    pub Site: std::string::String,
}
impl crate::XmlValue for TDCeInfDCeMarketplace {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            Site: crate::XmlValue::read_value(&_value["Site"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("Site".to_owned(), crate::XmlValue::write_value(&self.Site));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCeTransportadora {
    pub CNPJ: TCNPJOpc,
    pub XNome: std::string::String,
}
impl crate::XmlValue for TDCeInfDCeTransportadora {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCeECT {
    pub CNPJ: TCNPJOpc,
    pub XNome: std::string::String,
}
impl crate::XmlValue for TDCeInfDCeECT {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCeDest {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IDOutros: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub EnderDest: TEndeDest,
}
impl crate::XmlValue for TDCeInfDCeDest {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IDOutros: crate::XmlValue::read_value(&_value["IDOutros"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            EnderDest: crate::XmlValue::read_value(&_value["EnderDest"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IDOutros".to_owned(), crate::XmlValue::write_value(&self.IDOutros));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("EnderDest".to_owned(), crate::XmlValue::write_value(&self.EnderDest));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCeAutXML {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
}
impl crate::XmlValue for TDCeInfDCeAutXML {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCeDetProd {
    pub XProd: std::string::String,
    pub NCM: std::string::String,
    pub QCom: TDec1104Opc,
    pub VUnCom: std::string::String,
    pub VProd: std::string::String,
}
impl crate::XmlValue for TDCeInfDCeDetProd {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XProd: crate::XmlValue::read_value(&_value["XProd"])?,
            NCM: crate::XmlValue::read_value(&_value["NCM"])?,
            QCom: crate::XmlValue::read_value(&_value["QCom"])?,
            VUnCom: crate::XmlValue::read_value(&_value["VUnCom"])?,
            VProd: crate::XmlValue::read_value(&_value["VProd"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XProd".to_owned(), crate::XmlValue::write_value(&self.XProd));
        fields.insert("NCM".to_owned(), crate::XmlValue::write_value(&self.NCM));
        fields.insert("QCom".to_owned(), crate::XmlValue::write_value(&self.QCom));
        fields.insert("VUnCom".to_owned(), crate::XmlValue::write_value(&self.VUnCom));
        fields.insert("VProd".to_owned(), crate::XmlValue::write_value(&self.VProd));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCeDet {
    pub NItem: std::string::String,
    pub Prod: TDCeInfDCeDetProd,
    pub InfAdProd: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TDCeInfDCeDet {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NItem: crate::XmlValue::read_value(&_value["NItem"])?,
            Prod: crate::XmlValue::read_value(&_value["Prod"])?,
            InfAdProd: crate::XmlValue::read_value(&_value["InfAdProd"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NItem".to_owned(), crate::XmlValue::write_value(&self.NItem));
        fields.insert("Prod".to_owned(), crate::XmlValue::write_value(&self.Prod));
        fields.insert("InfAdProd".to_owned(), crate::XmlValue::write_value(&self.InfAdProd));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCeTotal {
    pub VDC: TDec1302,
}
impl crate::XmlValue for TDCeInfDCeTotal {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VDC: crate::XmlValue::read_value(&_value["VDC"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VDC".to_owned(), crate::XmlValue::write_value(&self.VDC));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCeTransp {
    pub ModTrans: std::string::String,
    pub CNPJTransp: TCNPJOpc,
}
impl crate::XmlValue for TDCeInfDCeTransp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ModTrans: crate::XmlValue::read_value(&_value["ModTrans"])?,
            CNPJTransp: crate::XmlValue::read_value(&_value["CNPJTransp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ModTrans".to_owned(), crate::XmlValue::write_value(&self.ModTrans));
        fields.insert("CNPJTransp".to_owned(), crate::XmlValue::write_value(&self.CNPJTransp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCeInfAdicObsEmit {
    pub XCampo: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XTexto: std::string::String,
}
impl crate::XmlValue for TDCeInfDCeInfAdicObsEmit {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XCampo: crate::XmlValue::read_value(&_value["XCampo"])?,
            XTexto: crate::XmlValue::read_value(&_value["XTexto"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XCampo".to_owned(), crate::XmlValue::write_value(&self.XCampo));
        fields.insert("XTexto".to_owned(), crate::XmlValue::write_value(&self.XTexto));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCeInfAdicObsFisco {
    pub XCampo: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XTexto: std::string::String,
}
impl crate::XmlValue for TDCeInfDCeInfAdicObsFisco {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XCampo: crate::XmlValue::read_value(&_value["XCampo"])?,
            XTexto: crate::XmlValue::read_value(&_value["XTexto"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XCampo".to_owned(), crate::XmlValue::write_value(&self.XCampo));
        fields.insert("XTexto".to_owned(), crate::XmlValue::write_value(&self.XTexto));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCeInfAdicObsMarketplace {
    pub XCampo: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XTexto: std::string::String,
}
impl crate::XmlValue for TDCeInfDCeInfAdicObsMarketplace {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XCampo: crate::XmlValue::read_value(&_value["XCampo"])?,
            XTexto: crate::XmlValue::read_value(&_value["XTexto"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XCampo".to_owned(), crate::XmlValue::write_value(&self.XCampo));
        fields.insert("XTexto".to_owned(), crate::XmlValue::write_value(&self.XTexto));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCeInfAdicObsECT {
    pub XCampo: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XTexto: std::string::String,
}
impl crate::XmlValue for TDCeInfDCeInfAdicObsECT {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XCampo: crate::XmlValue::read_value(&_value["XCampo"])?,
            XTexto: crate::XmlValue::read_value(&_value["XTexto"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XCampo".to_owned(), crate::XmlValue::write_value(&self.XCampo));
        fields.insert("XTexto".to_owned(), crate::XmlValue::write_value(&self.XTexto));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCeInfAdic {
    pub InfAdFisco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfCpl: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfAdMarketplace: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfAdECT: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ObsEmit: std::vec::Vec<TDCeInfDCeInfAdicObsEmit>,
    pub ObsFisco: std::vec::Vec<TDCeInfDCeInfAdicObsFisco>,
    pub ObsMarketplace: std::vec::Vec<TDCeInfDCeInfAdicObsMarketplace>,
    pub ObsECT: std::vec::Vec<TDCeInfDCeInfAdicObsECT>,
}
impl crate::XmlValue for TDCeInfDCeInfAdic {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfAdFisco: crate::XmlValue::read_value(&_value["InfAdFisco"])?,
            InfCpl: crate::XmlValue::read_value(&_value["InfCpl"])?,
            InfAdMarketplace: crate::XmlValue::read_value(&_value["InfAdMarketplace"])?,
            InfAdECT: crate::XmlValue::read_value(&_value["InfAdECT"])?,
            ObsEmit: crate::XmlValue::read_value(&_value["ObsEmit"])?,
            ObsFisco: crate::XmlValue::read_value(&_value["ObsFisco"])?,
            ObsMarketplace: crate::XmlValue::read_value(&_value["ObsMarketplace"])?,
            ObsECT: crate::XmlValue::read_value(&_value["ObsECT"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfAdFisco".to_owned(), crate::XmlValue::write_value(&self.InfAdFisco));
        fields.insert("InfCpl".to_owned(), crate::XmlValue::write_value(&self.InfCpl));
        fields.insert("InfAdMarketplace".to_owned(), crate::XmlValue::write_value(&self.InfAdMarketplace));
        fields.insert("InfAdECT".to_owned(), crate::XmlValue::write_value(&self.InfAdECT));
        fields.insert("ObsEmit".to_owned(), crate::XmlValue::write_value(&self.ObsEmit));
        fields.insert("ObsFisco".to_owned(), crate::XmlValue::write_value(&self.ObsFisco));
        fields.insert("ObsMarketplace".to_owned(), crate::XmlValue::write_value(&self.ObsMarketplace));
        fields.insert("ObsECT".to_owned(), crate::XmlValue::write_value(&self.ObsECT));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCeInfDec {
    pub XObs1: std::string::String,
    pub XObs2: std::string::String,
}
impl crate::XmlValue for TDCeInfDCeInfDec {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XObs1: crate::XmlValue::read_value(&_value["XObs1"])?,
            XObs2: crate::XmlValue::read_value(&_value["XObs2"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XObs1".to_owned(), crate::XmlValue::write_value(&self.XObs1));
        fields.insert("XObs2".to_owned(), crate::XmlValue::write_value(&self.XObs2));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCe {
    pub Versao: TVerDCe,
    pub ID: std::string::String,
    pub Ide: TDCeInfDCeIde,
    pub Emit: TDCeInfDCeEmit,
    pub Fisco: std::option::Option<std::boxed::Box<TDCeInfDCeFisco>>,
    pub Marketplace: std::option::Option<std::boxed::Box<TDCeInfDCeMarketplace>>,
    pub Transportadora: std::option::Option<std::boxed::Box<TDCeInfDCeTransportadora>>,
    pub ECT: std::option::Option<std::boxed::Box<TDCeInfDCeECT>>,
    pub Dest: TDCeInfDCeDest,
    pub AutXML: std::vec::Vec<TDCeInfDCeAutXML>,
    pub Det: std::vec::Vec<TDCeInfDCeDet>,
    pub Total: TDCeInfDCeTotal,
    pub Transp: TDCeInfDCeTransp,
    pub InfAdic: std::option::Option<std::boxed::Box<TDCeInfDCeInfAdic>>,
    pub InfDec: TDCeInfDCeInfDec,
}
impl crate::XmlValue for TDCeInfDCe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            Ide: crate::XmlValue::read_value(&_value["Ide"])?,
            Emit: crate::XmlValue::read_value(&_value["Emit"])?,
            Fisco: crate::XmlValue::read_value(&_value["Fisco"])?,
            Marketplace: crate::XmlValue::read_value(&_value["Marketplace"])?,
            Transportadora: crate::XmlValue::read_value(&_value["Transportadora"])?,
            ECT: crate::XmlValue::read_value(&_value["ECT"])?,
            Dest: crate::XmlValue::read_value(&_value["Dest"])?,
            AutXML: crate::XmlValue::read_value(&_value["AutXML"])?,
            Det: crate::XmlValue::read_value(&_value["Det"])?,
            Total: crate::XmlValue::read_value(&_value["Total"])?,
            Transp: crate::XmlValue::read_value(&_value["Transp"])?,
            InfAdic: crate::XmlValue::read_value(&_value["InfAdic"])?,
            InfDec: crate::XmlValue::read_value(&_value["InfDec"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("Ide".to_owned(), crate::XmlValue::write_value(&self.Ide));
        fields.insert("Emit".to_owned(), crate::XmlValue::write_value(&self.Emit));
        fields.insert("Fisco".to_owned(), crate::XmlValue::write_value(&self.Fisco));
        fields.insert("Marketplace".to_owned(), crate::XmlValue::write_value(&self.Marketplace));
        fields.insert("Transportadora".to_owned(), crate::XmlValue::write_value(&self.Transportadora));
        fields.insert("ECT".to_owned(), crate::XmlValue::write_value(&self.ECT));
        fields.insert("Dest".to_owned(), crate::XmlValue::write_value(&self.Dest));
        fields.insert("AutXML".to_owned(), crate::XmlValue::write_value(&self.AutXML));
        fields.insert("Det".to_owned(), crate::XmlValue::write_value(&self.Det));
        fields.insert("Total".to_owned(), crate::XmlValue::write_value(&self.Total));
        fields.insert("Transp".to_owned(), crate::XmlValue::write_value(&self.Transp));
        fields.insert("InfAdic".to_owned(), crate::XmlValue::write_value(&self.InfAdic));
        fields.insert("InfDec".to_owned(), crate::XmlValue::write_value(&self.InfDec));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfSolicDCe {
    pub XSolic: std::string::String,
}
impl crate::XmlValue for TDCeInfSolicDCe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XSolic: crate::XmlValue::read_value(&_value["XSolic"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XSolic".to_owned(), crate::XmlValue::write_value(&self.XSolic));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCeInfDCeSupl {
    pub QRCodDCe: std::string::String,
    pub URLChave: std::string::String,
}
impl crate::XmlValue for TDCeInfDCeSupl {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QRCodDCe: crate::XmlValue::read_value(&_value["QRCodDCe"])?,
            URLChave: crate::XmlValue::read_value(&_value["URLChave"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QRCodDCe".to_owned(), crate::XmlValue::write_value(&self.QRCodDCe));
        fields.insert("URLChave".to_owned(), crate::XmlValue::write_value(&self.URLChave));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDCe {
    pub InfDCe: TDCeInfDCe,
    pub InfSolicDCe: TDCeInfSolicDCe,
    pub InfDCeSupl: TDCeInfDCeSupl,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TDCe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfDCe: crate::XmlValue::read_value(&_value["InfDCe"])?,
            InfSolicDCe: crate::XmlValue::read_value(&_value["InfSolicDCe"])?,
            InfDCeSupl: crate::XmlValue::read_value(&_value["InfDCeSupl"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfDCe".to_owned(), crate::XmlValue::write_value(&self.InfDCe));
        fields.insert("InfSolicDCe".to_owned(), crate::XmlValue::write_value(&self.InfSolicDCe));
        fields.insert("InfDCeSupl".to_owned(), crate::XmlValue::write_value(&self.InfDCeSupl));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
pub type TData = std::string::String;
pub type TDateTimeUTC = std::string::String;
pub type TDec0302 = std::string::String;
pub type TDec0302Opc = std::string::String;
pub type TDec03020303 = std::string::String;
pub type TDec0302a04 = std::string::String;
pub type TDec0302a04Max100 = std::string::String;
pub type TDec0302a04Opc = std::string::String;
pub type TDec0303 = std::string::String;
pub type TDec0303Opc = std::string::String;
pub type TDec04020408 = std::string::String;
pub type TDec0503 = std::string::String;
pub type TDec0803 = std::string::String;
pub type TDec0803Opc = std::string::String;
pub type TDec0804 = std::string::String;
pub type TDec0804Opc = std::string::String;
pub type TDec0906 = std::string::String;
pub type TDec0906Opc = std::string::String;
pub type TDec0908 = std::string::String;
pub type TDec0908Opc = std::string::String;
pub type TDec11001104 = std::string::String;
pub type TDec1104 = std::string::String;
pub type TDec1104Opc = std::string::String;
pub type TDec1203 = std::string::String;
pub type TDec1203Opc = std::string::String;
pub type TDec1204 = std::string::String;
pub type TDec1204Opc = std::string::String;
pub type TDec1302 = std::string::String;
pub type TDec1302Opc = std::string::String;
pub type TDec13021304 = std::string::String;
pub type TDec13021306 = std::string::String;
pub type TDec13021308 = std::string::String;
pub type TDoc = std::string::String;
pub type TEmail = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TEndeDest {
    pub XLgr: std::string::String,
    pub Nro: std::string::String,
    pub XCpl: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XBairro: std::string::String,
    pub CMun: TCodMunIBGE,
    pub XMun: std::string::String,
    pub UF: TUF,
    pub CEP: std::string::String,
    pub CPais: std::string::String,
    pub XPais: std::string::String,
    pub Fone: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Email: std::option::Option<std::boxed::Box<TEmail>>,
}
impl crate::XmlValue for TEndeDest {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XLgr: crate::XmlValue::read_value(&_value["XLgr"])?,
            Nro: crate::XmlValue::read_value(&_value["Nro"])?,
            XCpl: crate::XmlValue::read_value(&_value["XCpl"])?,
            XBairro: crate::XmlValue::read_value(&_value["XBairro"])?,
            CMun: crate::XmlValue::read_value(&_value["CMun"])?,
            XMun: crate::XmlValue::read_value(&_value["XMun"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
            CEP: crate::XmlValue::read_value(&_value["CEP"])?,
            CPais: crate::XmlValue::read_value(&_value["CPais"])?,
            XPais: crate::XmlValue::read_value(&_value["XPais"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XLgr".to_owned(), crate::XmlValue::write_value(&self.XLgr));
        fields.insert("Nro".to_owned(), crate::XmlValue::write_value(&self.Nro));
        fields.insert("XCpl".to_owned(), crate::XmlValue::write_value(&self.XCpl));
        fields.insert("XBairro".to_owned(), crate::XmlValue::write_value(&self.XBairro));
        fields.insert("CMun".to_owned(), crate::XmlValue::write_value(&self.CMun));
        fields.insert("XMun".to_owned(), crate::XmlValue::write_value(&self.XMun));
        fields.insert("UF".to_owned(), crate::XmlValue::write_value(&self.UF));
        fields.insert("CEP".to_owned(), crate::XmlValue::write_value(&self.CEP));
        fields.insert("CPais".to_owned(), crate::XmlValue::write_value(&self.CPais));
        fields.insert("XPais".to_owned(), crate::XmlValue::write_value(&self.XPais));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TEndeEmi {
    pub XLgr: std::string::String,
    pub Nro: std::string::String,
    pub XCpl: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XBairro: std::string::String,
    pub CMun: TCodMunIBGE,
    pub XMun: std::string::String,
    pub UF: TUF,
    pub CEP: std::string::String,
    pub CPais: std::string::String,
    pub XPais: std::string::String,
    pub Fone: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TEndeEmi {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XLgr: crate::XmlValue::read_value(&_value["XLgr"])?,
            Nro: crate::XmlValue::read_value(&_value["Nro"])?,
            XCpl: crate::XmlValue::read_value(&_value["XCpl"])?,
            XBairro: crate::XmlValue::read_value(&_value["XBairro"])?,
            CMun: crate::XmlValue::read_value(&_value["CMun"])?,
            XMun: crate::XmlValue::read_value(&_value["XMun"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
            CEP: crate::XmlValue::read_value(&_value["CEP"])?,
            CPais: crate::XmlValue::read_value(&_value["CPais"])?,
            XPais: crate::XmlValue::read_value(&_value["XPais"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XLgr".to_owned(), crate::XmlValue::write_value(&self.XLgr));
        fields.insert("Nro".to_owned(), crate::XmlValue::write_value(&self.Nro));
        fields.insert("XCpl".to_owned(), crate::XmlValue::write_value(&self.XCpl));
        fields.insert("XBairro".to_owned(), crate::XmlValue::write_value(&self.XBairro));
        fields.insert("CMun".to_owned(), crate::XmlValue::write_value(&self.CMun));
        fields.insert("XMun".to_owned(), crate::XmlValue::write_value(&self.XMun));
        fields.insert("UF".to_owned(), crate::XmlValue::write_value(&self.UF));
        fields.insert("CEP".to_owned(), crate::XmlValue::write_value(&self.CEP));
        fields.insert("CPais".to_owned(), crate::XmlValue::write_value(&self.CPais));
        fields.insert("XPais".to_owned(), crate::XmlValue::write_value(&self.XPais));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TEndereco {
    pub XLgr: std::string::String,
    pub Nro: std::string::String,
    pub XCpl: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XBairro: std::string::String,
    pub CMun: TCodMunIBGE,
    pub XMun: std::string::String,
    pub CEP: std::option::Option<std::boxed::Box<std::string::String>>,
    pub UF: TUF,
    pub CPais: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XPais: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Fone: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Email: std::option::Option<std::boxed::Box<TEmail>>,
}
impl crate::XmlValue for TEndereco {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XLgr: crate::XmlValue::read_value(&_value["XLgr"])?,
            Nro: crate::XmlValue::read_value(&_value["Nro"])?,
            XCpl: crate::XmlValue::read_value(&_value["XCpl"])?,
            XBairro: crate::XmlValue::read_value(&_value["XBairro"])?,
            CMun: crate::XmlValue::read_value(&_value["CMun"])?,
            XMun: crate::XmlValue::read_value(&_value["XMun"])?,
            CEP: crate::XmlValue::read_value(&_value["CEP"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
            CPais: crate::XmlValue::read_value(&_value["CPais"])?,
            XPais: crate::XmlValue::read_value(&_value["XPais"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XLgr".to_owned(), crate::XmlValue::write_value(&self.XLgr));
        fields.insert("Nro".to_owned(), crate::XmlValue::write_value(&self.Nro));
        fields.insert("XCpl".to_owned(), crate::XmlValue::write_value(&self.XCpl));
        fields.insert("XBairro".to_owned(), crate::XmlValue::write_value(&self.XBairro));
        fields.insert("CMun".to_owned(), crate::XmlValue::write_value(&self.CMun));
        fields.insert("XMun".to_owned(), crate::XmlValue::write_value(&self.XMun));
        fields.insert("CEP".to_owned(), crate::XmlValue::write_value(&self.CEP));
        fields.insert("UF".to_owned(), crate::XmlValue::write_value(&self.UF));
        fields.insert("CPais".to_owned(), crate::XmlValue::write_value(&self.CPais));
        fields.insert("XPais".to_owned(), crate::XmlValue::write_value(&self.XPais));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
pub type TFinDCe = std::string::String;
pub type TIPv4 = std::string::String;
pub type TIe = std::string::String;
pub type TIeDest = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TImp {
}
impl crate::XmlValue for TImp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let fields = serde_json::Map::new();
        serde_json::Value::Object(fields)
    }
}
pub type TJust = std::string::String;
pub type TLatitude = std::string::String;
pub type TLongitude = std::string::String;
pub type TMed = std::string::String;
pub type TModDCe = std::string::String;
pub type TMotivo = std::string::String;
pub type TNF = std::string::String;
pub type TNSU = std::string::String;
pub type TProcEmi = std::string::String;
pub type TProt = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TProtDCeInfProt {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub TpAmb: TAmb,
    pub VerAplic: TVerAplic,
    pub ChDCe: TChDFe,
    pub DhRecbto: TDateTimeUTC,
    pub NProt: std::option::Option<std::boxed::Box<TProt>>,
    pub DigVal: std::option::Option<std::boxed::Box<DigestValueType>>,
    pub CStat: std::string::String,
    pub XMotivo: TMotivo,
}
impl crate::XmlValue for TProtDCeInfProt {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            ChDCe: crate::XmlValue::read_value(&_value["ChDCe"])?,
            DhRecbto: crate::XmlValue::read_value(&_value["DhRecbto"])?,
            NProt: crate::XmlValue::read_value(&_value["NProt"])?,
            DigVal: crate::XmlValue::read_value(&_value["DigVal"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("VerAplic".to_owned(), crate::XmlValue::write_value(&self.VerAplic));
        fields.insert("ChDCe".to_owned(), crate::XmlValue::write_value(&self.ChDCe));
        fields.insert("DhRecbto".to_owned(), crate::XmlValue::write_value(&self.DhRecbto));
        fields.insert("NProt".to_owned(), crate::XmlValue::write_value(&self.NProt));
        fields.insert("DigVal".to_owned(), crate::XmlValue::write_value(&self.DigVal));
        fields.insert("CStat".to_owned(), crate::XmlValue::write_value(&self.CStat));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TProtDCeInfFisco {
    pub CMsg: std::string::String,
    pub XMsg: TMotivo,
}
impl crate::XmlValue for TProtDCeInfFisco {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CMsg: crate::XmlValue::read_value(&_value["CMsg"])?,
            XMsg: crate::XmlValue::read_value(&_value["XMsg"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CMsg".to_owned(), crate::XmlValue::write_value(&self.CMsg));
        fields.insert("XMsg".to_owned(), crate::XmlValue::write_value(&self.XMsg));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TProtDCe {
    pub Versao: TVerDCe,
    pub InfProt: TProtDCeInfProt,
    pub InfFisco: std::option::Option<std::boxed::Box<TProtDCeInfFisco>>,
    pub Signature: std::option::Option<std::boxed::Box<SignatureType>>,
}
impl crate::XmlValue for TProtDCe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            InfProt: crate::XmlValue::read_value(&_value["InfProt"])?,
            InfFisco: crate::XmlValue::read_value(&_value["InfFisco"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("InfProt".to_owned(), crate::XmlValue::write_value(&self.InfProt));
        fields.insert("InfFisco".to_owned(), crate::XmlValue::write_value(&self.InfFisco));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
pub type TRec = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TRetDCe {
    pub Versao: TVerDCe,
    pub TpAmb: TAmb,
    pub VerAplic: TVerAplic,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub CUF: TCodUFIBGE,
    pub DhRecbto: TDateTimeUTC,
    pub ProtDCe: std::option::Option<std::boxed::Box<TProtDCe>>,
}
impl crate::XmlValue for TRetDCe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            DhRecbto: crate::XmlValue::read_value(&_value["DhRecbto"])?,
            ProtDCe: crate::XmlValue::read_value(&_value["ProtDCe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("VerAplic".to_owned(), crate::XmlValue::write_value(&self.VerAplic));
        fields.insert("CStat".to_owned(), crate::XmlValue::write_value(&self.CStat));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        fields.insert("CUF".to_owned(), crate::XmlValue::write_value(&self.CUF));
        fields.insert("DhRecbto".to_owned(), crate::XmlValue::write_value(&self.DhRecbto));
        fields.insert("ProtDCe".to_owned(), crate::XmlValue::write_value(&self.ProtDCe));
        serde_json::Value::Object(fields)
    }
}
pub type TSerie = std::string::String;
pub type TServ = std::string::String;
pub type TStat = std::string::String;
pub type TString = std::string::String;
pub type TTime = std::string::String;
pub type TUF = std::string::String;
pub type TUFSemEX = std::string::String;
pub type TUtilizacao = std::string::String;
pub type TVerAplic = std::string::String;
pub type TVerDCe = std::string::String;
pub type Tano = std::string::String;
pub type TtpEmis = std::string::String;
pub type DigestValueType = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct KeyInfoType {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub X509Data: X509DataType,
}
impl crate::XmlValue for KeyInfoType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            X509Data: crate::XmlValue::read_value(&_value["X509Data"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("X509Data".to_owned(), crate::XmlValue::write_value(&self.X509Data));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct ReferenceTypeDigestMethod {
    pub Algorithm: AnyURI,
}
impl crate::XmlValue for ReferenceTypeDigestMethod {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Algorithm: crate::XmlValue::read_value(&_value["Algorithm"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Algorithm".to_owned(), crate::XmlValue::write_value(&self.Algorithm));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct ReferenceType {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub URI: std::string::String,
    pub TypeField: std::option::Option<std::boxed::Box<AnyURI>>,
    pub Transforms: TransformsType,
    pub DigestMethod: ReferenceTypeDigestMethod,
    pub DigestValue: DigestValueType,
}
impl crate::XmlValue for ReferenceType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            URI: crate::XmlValue::read_value(&_value["URI"])?,
            TypeField: crate::XmlValue::read_value(&_value["TypeField"])?,
            Transforms: crate::XmlValue::read_value(&_value["Transforms"])?,
            DigestMethod: crate::XmlValue::read_value(&_value["DigestMethod"])?,
            DigestValue: crate::XmlValue::read_value(&_value["DigestValue"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("URI".to_owned(), crate::XmlValue::write_value(&self.URI));
        fields.insert("TypeField".to_owned(), crate::XmlValue::write_value(&self.TypeField));
        fields.insert("Transforms".to_owned(), crate::XmlValue::write_value(&self.Transforms));
        fields.insert("DigestMethod".to_owned(), crate::XmlValue::write_value(&self.DigestMethod));
        fields.insert("DigestValue".to_owned(), crate::XmlValue::write_value(&self.DigestValue));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct SignatureType {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub SignedInfo: SignedInfoType,
    pub SignatureValue: SignatureValueType,
    pub KeyInfo: KeyInfoType,
}
impl crate::XmlValue for SignatureType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            SignedInfo: crate::XmlValue::read_value(&_value["SignedInfo"])?,
            SignatureValue: crate::XmlValue::read_value(&_value["SignatureValue"])?,
            KeyInfo: crate::XmlValue::read_value(&_value["KeyInfo"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("SignedInfo".to_owned(), crate::XmlValue::write_value(&self.SignedInfo));
        fields.insert("SignatureValue".to_owned(), crate::XmlValue::write_value(&self.SignatureValue));
        fields.insert("KeyInfo".to_owned(), crate::XmlValue::write_value(&self.KeyInfo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct SignatureValueType {
    pub Value: Base64Binary,
    pub ID: std::option::Option<std::boxed::Box<ID>>,
}
impl crate::XmlValue for SignatureValueType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Value: crate::XmlValue::read_value(&_value["Value"])?,
            ID: crate::XmlValue::read_value(&_value["ID"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Value".to_owned(), crate::XmlValue::write_value(&self.Value));
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct SignedInfoTypeCanonicalizationMethod {
    pub Algorithm: AnyURI,
}
impl crate::XmlValue for SignedInfoTypeCanonicalizationMethod {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Algorithm: crate::XmlValue::read_value(&_value["Algorithm"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Algorithm".to_owned(), crate::XmlValue::write_value(&self.Algorithm));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct SignedInfoTypeSignatureMethod {
    pub Algorithm: AnyURI,
}
impl crate::XmlValue for SignedInfoTypeSignatureMethod {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Algorithm: crate::XmlValue::read_value(&_value["Algorithm"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Algorithm".to_owned(), crate::XmlValue::write_value(&self.Algorithm));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct SignedInfoType {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub CanonicalizationMethod: SignedInfoTypeCanonicalizationMethod,
    pub SignatureMethod: SignedInfoTypeSignatureMethod,
    pub Reference: ReferenceType,
}
impl crate::XmlValue for SignedInfoType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            CanonicalizationMethod: crate::XmlValue::read_value(&_value["CanonicalizationMethod"])?,
            SignatureMethod: crate::XmlValue::read_value(&_value["SignatureMethod"])?,
            Reference: crate::XmlValue::read_value(&_value["Reference"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("CanonicalizationMethod".to_owned(), crate::XmlValue::write_value(&self.CanonicalizationMethod));
        fields.insert("SignatureMethod".to_owned(), crate::XmlValue::write_value(&self.SignatureMethod));
        fields.insert("Reference".to_owned(), crate::XmlValue::write_value(&self.Reference));
        serde_json::Value::Object(fields)
    }
}
pub type TTransformURI = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TransformType {
    pub Algorithm: TTransformURI,
    pub XPath: std::vec::Vec<String>,
}
impl crate::XmlValue for TransformType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Algorithm: crate::XmlValue::read_value(&_value["Algorithm"])?,
            XPath: crate::XmlValue::read_value(&_value["XPath"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Algorithm".to_owned(), crate::XmlValue::write_value(&self.Algorithm));
        fields.insert("XPath".to_owned(), crate::XmlValue::write_value(&self.XPath));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TransformsType {
    pub Transform: std::vec::Vec<TransformType>,
}
impl crate::XmlValue for TransformsType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Transform: crate::XmlValue::read_value(&_value["Transform"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Transform".to_owned(), crate::XmlValue::write_value(&self.Transform));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct X509DataType {
    pub X509Certificate: Base64Binary,
}
impl crate::XmlValue for X509DataType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            X509Certificate: crate::XmlValue::read_value(&_value["X509Certificate"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("X509Certificate".to_owned(), crate::XmlValue::write_value(&self.X509Certificate));
        serde_json::Value::Object(fields)
    }
}
pub type ID = std::string::String;
pub type AnyURI = std::string::String;
pub type Base64Binary = std::string::String;
pub type String = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct DCeProcContent {
    pub Versao: TVerDCe,
    pub IpTransmissor: std::option::Option<std::boxed::Box<TIPv4>>,
    pub NPortaCon: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DhConexao: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub DCe: TDCe,
    pub ProtDCe: TProtDCe,
}
impl crate::XmlValue for DCeProcContent {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            IpTransmissor: crate::XmlValue::read_value(&_value["IpTransmissor"])?,
            NPortaCon: crate::XmlValue::read_value(&_value["NPortaCon"])?,
            DhConexao: crate::XmlValue::read_value(&_value["DhConexao"])?,
            DCe: crate::XmlValue::read_value(&_value["DCe"])?,
            ProtDCe: crate::XmlValue::read_value(&_value["ProtDCe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("IpTransmissor".to_owned(), crate::XmlValue::write_value(&self.IpTransmissor));
        fields.insert("NPortaCon".to_owned(), crate::XmlValue::write_value(&self.NPortaCon));
        fields.insert("DhConexao".to_owned(), crate::XmlValue::write_value(&self.DhConexao));
        fields.insert("DCe".to_owned(), crate::XmlValue::write_value(&self.DCe));
        fields.insert("ProtDCe".to_owned(), crate::XmlValue::write_value(&self.ProtDCe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DCeProc {
    pub XMLName: std::string::String,
    pub Content: DCeProcContent,
}
impl crate::XmlValue for DCeProc {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XMLName: crate::XmlValue::read_value(&_value["XMLName"])?,
            Content: crate::XmlValue::read_value(&_value["Content"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XMLName".to_owned(), crate::XmlValue::write_value(&self.XMLName));
        fields.insert("Content".to_owned(), crate::XmlValue::write_value(&self.Content));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct Signature {
    pub XMLName: std::string::String,
    pub Content: SignatureType,
}
impl crate::XmlValue for Signature {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XMLName: crate::XmlValue::read_value(&_value["XMLName"])?,
            Content: crate::XmlValue::read_value(&_value["Content"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XMLName".to_owned(), crate::XmlValue::write_value(&self.XMLName));
        fields.insert("Content".to_owned(), crate::XmlValue::write_value(&self.Content));
        serde_json::Value::Object(fields)
    }
}
pub const XML_LAYOUTS_JSON: &str = r##"{"DCeProc":[["XMLName","http://www.portalfiscal.inf.br/dce dceProc","string",false],["Content","","DCeProcContent",false]],"DCeProcContent":[["Versao","versao,attr","TVerDCe",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","TDateTimeUTC",false],["DCe","http://www.portalfiscal.inf.br/dce DCe","TDCe",false],["ProtDCe","http://www.portalfiscal.inf.br/dce protDCe","TProtDCe",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TDCe":[["InfDCe","http://www.portalfiscal.inf.br/dce infDCe","TDCeInfDCe",false],["InfSolicDCe","http://www.portalfiscal.inf.br/dce infSolicDCe","TDCeInfSolicDCe",false],["InfDCeSupl","http://www.portalfiscal.inf.br/dce infDCeSupl","TDCeInfDCeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TDCeInfDCe":[["Versao","versao,attr","TVerDCe",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/dce ide","TDCeInfDCeIde",false],["Emit","http://www.portalfiscal.inf.br/dce emit","TDCeInfDCeEmit",false],["Fisco","http://www.portalfiscal.inf.br/dce Fisco,omitempty","TDCeInfDCeFisco",false],["Marketplace","http://www.portalfiscal.inf.br/dce Marketplace,omitempty","TDCeInfDCeMarketplace",false],["Transportadora","http://www.portalfiscal.inf.br/dce Transportadora,omitempty","TDCeInfDCeTransportadora",false],["ECT","http://www.portalfiscal.inf.br/dce ECT,omitempty","TDCeInfDCeECT",false],["Dest","http://www.portalfiscal.inf.br/dce dest","TDCeInfDCeDest",false],["AutXML","http://www.portalfiscal.inf.br/dce autXML,omitempty","TDCeInfDCeAutXML",true],["Det","http://www.portalfiscal.inf.br/dce det,omitempty","TDCeInfDCeDet",true],["Total","http://www.portalfiscal.inf.br/dce total","TDCeInfDCeTotal",false],["Transp","http://www.portalfiscal.inf.br/dce transp","TDCeInfDCeTransp",false],["InfAdic","http://www.portalfiscal.inf.br/dce infAdic,omitempty","TDCeInfDCeInfAdic",false],["InfDec","http://www.portalfiscal.inf.br/dce infDec","TDCeInfDCeInfDec",false]],"TDCeInfDCeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/dce CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/dce CPF,omitempty","TCPF",false]],"TDCeInfDCeDest":[["CNPJ","http://www.portalfiscal.inf.br/dce CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/dce CPF,omitempty","TCPF",false],["IDOutros","http://www.portalfiscal.inf.br/dce idOutros,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/dce xNome","string",false],["EnderDest","http://www.portalfiscal.inf.br/dce enderDest","TEndeDest",false]],"TDCeInfDCeDet":[["NItem","nItem,attr","string",false],["Prod","http://www.portalfiscal.inf.br/dce prod","TDCeInfDCeDetProd",false],["InfAdProd","http://www.portalfiscal.inf.br/dce infAdProd,omitempty","string",false]],"TDCeInfDCeDetProd":[["XProd","http://www.portalfiscal.inf.br/dce xProd","string",false],["NCM","http://www.portalfiscal.inf.br/dce NCM","string",false],["QCom","http://www.portalfiscal.inf.br/dce qCom","TDec1104Opc",false],["VUnCom","http://www.portalfiscal.inf.br/dce vUnCom","string",false],["VProd","http://www.portalfiscal.inf.br/dce vProd","string",false]],"TDCeInfDCeECT":[["CNPJ","http://www.portalfiscal.inf.br/dce CNPJ","TCNPJOpc",false],["XNome","http://www.portalfiscal.inf.br/dce xNome","string",false]],"TDCeInfDCeEmit":[["CNPJ","http://www.portalfiscal.inf.br/dce CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/dce CPF,omitempty","TCPF",false],["IDOutros","http://www.portalfiscal.inf.br/dce idOutros,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/dce xNome","string",false],["EnderEmit","http://www.portalfiscal.inf.br/dce enderEmit","TEndeEmi",false]],"TDCeInfDCeFisco":[["CNPJ","http://www.portalfiscal.inf.br/dce CNPJ","TCNPJOpc",false],["XOrgao","http://www.portalfiscal.inf.br/dce xOrgao","string",false],["UF","http://www.portalfiscal.inf.br/dce UF","TUF",false]],"TDCeInfDCeIde":[["CUF","http://www.portalfiscal.inf.br/dce cUF","TCodUFIBGE",false],["CDC","http://www.portalfiscal.inf.br/dce cDC","string",false],["Mod","http://www.portalfiscal.inf.br/dce mod","TModDCe",false],["Serie","http://www.portalfiscal.inf.br/dce serie","TSerie",false],["NDC","http://www.portalfiscal.inf.br/dce nDC","TNF",false],["DhEmi","http://www.portalfiscal.inf.br/dce dhEmi","TDateTimeUTC",false],["TpEmis","http://www.portalfiscal.inf.br/dce tpEmis","TtpEmis",false],["TpEmit","http://www.portalfiscal.inf.br/dce tpEmit","string",false],["NSiteAutoriz","http://www.portalfiscal.inf.br/dce nSiteAutoriz","string",false],["CDV","http://www.portalfiscal.inf.br/dce cDV","string",false],["TpAmb","http://www.portalfiscal.inf.br/dce tpAmb","TAmb",false],["VerProc","http://www.portalfiscal.inf.br/dce verProc","string",false]],"TDCeInfDCeInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/dce infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/dce infCpl,omitempty","string",false],["InfAdMarketplace","http://www.portalfiscal.inf.br/dce infAdMarketplace,omitempty","string",false],["InfAdECT","http://www.portalfiscal.inf.br/dce infAdECT,omitempty","string",false],["ObsEmit","http://www.portalfiscal.inf.br/dce obsEmit,omitempty","TDCeInfDCeInfAdicObsEmit",true],["ObsFisco","http://www.portalfiscal.inf.br/dce obsFisco,omitempty","TDCeInfDCeInfAdicObsFisco",true],["ObsMarketplace","http://www.portalfiscal.inf.br/dce obsMarketplace,omitempty","TDCeInfDCeInfAdicObsMarketplace",true],["ObsECT","http://www.portalfiscal.inf.br/dce obsECT,omitempty","TDCeInfDCeInfAdicObsECT",true]],"TDCeInfDCeInfAdicObsECT":[["XCampo","xCampo,attr,omitempty","string",false],["XTexto","http://www.portalfiscal.inf.br/dce xTexto","string",false]],"TDCeInfDCeInfAdicObsEmit":[["XCampo","xCampo,attr,omitempty","string",false],["XTexto","http://www.portalfiscal.inf.br/dce xTexto","string",false]],"TDCeInfDCeInfAdicObsFisco":[["XCampo","xCampo,attr,omitempty","string",false],["XTexto","http://www.portalfiscal.inf.br/dce xTexto","string",false]],"TDCeInfDCeInfAdicObsMarketplace":[["XCampo","xCampo,attr,omitempty","string",false],["XTexto","http://www.portalfiscal.inf.br/dce xTexto","string",false]],"TDCeInfDCeInfDec":[["XObs1","http://www.portalfiscal.inf.br/dce xObs1","string",false],["XObs2","http://www.portalfiscal.inf.br/dce xObs2","string",false]],"TDCeInfDCeMarketplace":[["CNPJ","http://www.portalfiscal.inf.br/dce CNPJ","TCNPJOpc",false],["XNome","http://www.portalfiscal.inf.br/dce xNome","string",false],["Site","http://www.portalfiscal.inf.br/dce Site","string",false]],"TDCeInfDCeSupl":[["QRCodDCe","http://www.portalfiscal.inf.br/dce qrCodDCe","string",false],["URLChave","http://www.portalfiscal.inf.br/dce urlChave","string",false]],"TDCeInfDCeTotal":[["VDC","http://www.portalfiscal.inf.br/dce vDC","TDec1302",false]],"TDCeInfDCeTransp":[["ModTrans","http://www.portalfiscal.inf.br/dce modTrans","string",false],["CNPJTransp","http://www.portalfiscal.inf.br/dce CNPJTransp","TCNPJOpc",false]],"TDCeInfDCeTransportadora":[["CNPJ","http://www.portalfiscal.inf.br/dce CNPJ","TCNPJOpc",false],["XNome","http://www.portalfiscal.inf.br/dce xNome","string",false]],"TDCeInfSolicDCe":[["XSolic","http://www.portalfiscal.inf.br/dce xSolic","string",false]],"TEndeDest":[["XLgr","http://www.portalfiscal.inf.br/dce xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/dce nro","string",false],["XCpl","http://www.portalfiscal.inf.br/dce xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/dce xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/dce cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/dce xMun","string",false],["UF","http://www.portalfiscal.inf.br/dce UF","TUF",false],["CEP","http://www.portalfiscal.inf.br/dce CEP","string",false],["CPais","http://www.portalfiscal.inf.br/dce cPais","string",false],["XPais","http://www.portalfiscal.inf.br/dce xPais","string",false],["Fone","http://www.portalfiscal.inf.br/dce fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/dce email,omitempty","TEmail",false]],"TEndeEmi":[["XLgr","http://www.portalfiscal.inf.br/dce xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/dce nro","string",false],["XCpl","http://www.portalfiscal.inf.br/dce xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/dce xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/dce cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/dce xMun","string",false],["UF","http://www.portalfiscal.inf.br/dce UF","TUF",false],["CEP","http://www.portalfiscal.inf.br/dce CEP","string",false],["CPais","http://www.portalfiscal.inf.br/dce cPais","string",false],["XPais","http://www.portalfiscal.inf.br/dce xPais","string",false],["Fone","http://www.portalfiscal.inf.br/dce fone,omitempty","string",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/dce xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/dce nro","string",false],["XCpl","http://www.portalfiscal.inf.br/dce xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/dce xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/dce cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/dce xMun","string",false],["CEP","http://www.portalfiscal.inf.br/dce CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/dce UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/dce cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/dce xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/dce fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/dce email,omitempty","TEmail",false]],"TImp":[],"TProtDCe":[["Versao","versao,attr","TVerDCe",false],["InfProt","http://www.portalfiscal.inf.br/dce infProt","TProtDCeInfProt",false],["InfFisco","http://www.portalfiscal.inf.br/dce infFisco,omitempty","TProtDCeInfFisco",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtDCeInfFisco":[["CMsg","http://www.portalfiscal.inf.br/dce cMsg","string",false],["XMsg","http://www.portalfiscal.inf.br/dce xMsg","TMotivo",false]],"TProtDCeInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/dce tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/dce verAplic","TVerAplic",false],["ChDCe","http://www.portalfiscal.inf.br/dce chDCe","TChDFe",false],["DhRecbto","http://www.portalfiscal.inf.br/dce dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/dce nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/dce digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/dce cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/dce xMotivo","TMotivo",false]],"TRetDCe":[["Versao","versao,attr","TVerDCe",false],["TpAmb","http://www.portalfiscal.inf.br/dce tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/dce verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/dce cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/dce xMotivo","TMotivo",false],["CUF","http://www.portalfiscal.inf.br/dce cUF","TCodUFIBGE",false],["DhRecbto","http://www.portalfiscal.inf.br/dce dhRecbto","TDateTimeUTC",false],["ProtDCe","http://www.portalfiscal.inf.br/dce protDCe,omitempty","TProtDCe",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]}"##;
