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
#[derive(Debug, Clone, Default)]
pub struct TAdquirApropCredInd {
    pub NAdquir: TSeq1a99,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub XNome: TNome,
    pub PParticip: TDec0304,
}
impl crate::XmlValue for TAdquirApropCredInd {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NAdquir: crate::XmlValue::read_value(&_value["NAdquir"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            PParticip: crate::XmlValue::read_value(&_value["PParticip"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NAdquir".to_owned(), crate::XmlValue::write_value(&self.NAdquir));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("PParticip".to_owned(), crate::XmlValue::write_value(&self.PParticip));
        serde_json::Value::Object(fields)
    }
}
pub type TAmb = std::string::String;
pub type TCOrgaoIBGE = std::string::String;
pub type TCSTIBSCBS = std::string::String;
pub type TChDFe = std::string::String;
pub type TChNFeABI = std::string::String;
pub type TCNPJ = std::string::String;
pub type TCNPJOpc = std::string::String;
pub type TCNPJVar = std::string::String;
pub type TCodMunIBGE = std::string::String;
pub type TCodUFIBGE = std::string::String;
pub type TCodUFIBGEEX = std::string::String;
pub type TCPF = std::string::String;
pub type TCPFVar = std::string::String;
pub type TData = std::string::String;
pub type TDate = std::string::String;
pub type TDateTimeUTC = std::string::String;
pub type TDec0302 = std::string::String;
pub type TDec0302Opc = std::string::String;
pub type TDec03020303 = std::string::String;
pub type TDec030204 = std::string::String;
pub type TDec0302a04 = std::string::String;
pub type TDec0302a04Max100 = std::string::String;
pub type TDec0302a04Opc = std::string::String;
pub type TDec0303 = std::string::String;
pub type TDec0303Opc = std::string::String;
pub type TDec0304 = std::string::String;
pub type TDec04020408 = std::string::String;
pub type TDec0503 = std::string::String;
pub type TDec0702 = std::string::String;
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
pub type TEmail = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TEndereco {
    pub XLgr: std::string::String,
    pub Nro: std::string::String,
    pub XCpl: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XBairro: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CMun: std::string::String,
    pub XMun: std::string::String,
    pub UF: std::string::String,
    pub CEP: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CPais: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XPais: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Fone: std::option::Option<std::boxed::Box<std::string::String>>,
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
pub struct TEventoInfEventoDetEvento {
    pub VersaoEvento: TVerEvento,
    pub Any: std::vec::Vec<RawElement>,
}
impl crate::XmlValue for TEventoInfEventoDetEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VersaoEvento: crate::XmlValue::read_value(&_value["VersaoEvento"])?,
            Any: crate::XmlValue::read_value(&_value["Any"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VersaoEvento".to_owned(), crate::XmlValue::write_value(&self.VersaoEvento));
        fields.insert("Any".to_owned(), crate::XmlValue::write_value(&self.Any));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TEventoInfEvento {
    pub ID: std::string::String,
    pub COrgao: std::string::String,
    pub TpAmb: std::string::String,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub ChNFeABI: std::string::String,
    pub DhEvento: std::string::String,
    pub TpEvento: std::string::String,
    pub NSeqEvento: std::string::String,
    pub VerEvento: TVerEvento,
    pub DetEvento: TEventoInfEventoDetEvento,
}
impl crate::XmlValue for TEventoInfEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            COrgao: crate::XmlValue::read_value(&_value["COrgao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            ChNFeABI: crate::XmlValue::read_value(&_value["ChNFeABI"])?,
            DhEvento: crate::XmlValue::read_value(&_value["DhEvento"])?,
            TpEvento: crate::XmlValue::read_value(&_value["TpEvento"])?,
            NSeqEvento: crate::XmlValue::read_value(&_value["NSeqEvento"])?,
            VerEvento: crate::XmlValue::read_value(&_value["VerEvento"])?,
            DetEvento: crate::XmlValue::read_value(&_value["DetEvento"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("COrgao".to_owned(), crate::XmlValue::write_value(&self.COrgao));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("ChNFeABI".to_owned(), crate::XmlValue::write_value(&self.ChNFeABI));
        fields.insert("DhEvento".to_owned(), crate::XmlValue::write_value(&self.DhEvento));
        fields.insert("TpEvento".to_owned(), crate::XmlValue::write_value(&self.TpEvento));
        fields.insert("NSeqEvento".to_owned(), crate::XmlValue::write_value(&self.NSeqEvento));
        fields.insert("VerEvento".to_owned(), crate::XmlValue::write_value(&self.VerEvento));
        fields.insert("DetEvento".to_owned(), crate::XmlValue::write_value(&self.DetEvento));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TEvento {
    pub Versao: TVerEvento,
    pub InfEvento: TEventoInfEvento,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            InfEvento: crate::XmlValue::read_value(&_value["InfEvento"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("InfEvento".to_owned(), crate::XmlValue::write_value(&self.InfEvento));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGCBS {
    pub PCBS: TDec0304,
    pub GRed: TGRed,
    pub VCBS: TDec1302,
}
impl crate::XmlValue for TGCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PCBS: crate::XmlValue::read_value(&_value["PCBS"])?,
            GRed: crate::XmlValue::read_value(&_value["GRed"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PCBS".to_owned(), crate::XmlValue::write_value(&self.PCBS));
        fields.insert("GRed".to_owned(), crate::XmlValue::write_value(&self.GRed));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGCBSTransic {
    pub PCBS: TDec0304,
    pub VCBS: TDec1302,
}
impl crate::XmlValue for TGCBSTransic {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PCBS: crate::XmlValue::read_value(&_value["PCBS"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PCBS".to_owned(), crate::XmlValue::write_value(&self.PCBS));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGCompraGov {
    pub TpEnteGov: std::string::String,
    pub PRedutor: TDec030204,
    pub TpOperGov: std::string::String,
}
impl crate::XmlValue for TGCompraGov {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpEnteGov: crate::XmlValue::read_value(&_value["TpEnteGov"])?,
            PRedutor: crate::XmlValue::read_value(&_value["PRedutor"])?,
            TpOperGov: crate::XmlValue::read_value(&_value["TpOperGov"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpEnteGov".to_owned(), crate::XmlValue::write_value(&self.TpEnteGov));
        fields.insert("PRedutor".to_owned(), crate::XmlValue::write_value(&self.PRedutor));
        fields.insert("TpOperGov".to_owned(), crate::XmlValue::write_value(&self.TpOperGov));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGEstornoCred {
    pub VIBSEstCred: TDec1302,
    pub VCBSEstCred: TDec1302,
}
impl crate::XmlValue for TGEstornoCred {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VIBSEstCred: crate::XmlValue::read_value(&_value["VIBSEstCred"])?,
            VCBSEstCred: crate::XmlValue::read_value(&_value["VCBSEstCred"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VIBSEstCred".to_owned(), crate::XmlValue::write_value(&self.VIBSEstCred));
        fields.insert("VCBSEstCred".to_owned(), crate::XmlValue::write_value(&self.VCBSEstCred));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGExigSusp {
    pub TpSusp: std::string::String,
    pub NProcesso: std::string::String,
}
impl crate::XmlValue for TGExigSusp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpSusp: crate::XmlValue::read_value(&_value["TpSusp"])?,
            NProcesso: crate::XmlValue::read_value(&_value["NProcesso"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpSusp".to_owned(), crate::XmlValue::write_value(&self.TpSusp));
        fields.insert("NProcesso".to_owned(), crate::XmlValue::write_value(&self.NProcesso));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGIBSCBS {
    pub GInfPagAntecip: std::option::Option<std::boxed::Box<TGInfPagAntecip>>,
    pub VOperacIndiv: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VTornaIndiv: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VRedAjusteIndiv: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VRedSocialIndiv: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VBC: TDec1302,
    pub GIBSUF: TGIBSUF,
    pub GIBSMun: TGIBSMun,
    pub GCBS: TGCBS,
    pub GTribCompraGov: std::option::Option<std::boxed::Box<TGTribCompraGov>>,
}
impl crate::XmlValue for TGIBSCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GInfPagAntecip: crate::XmlValue::read_value(&_value["GInfPagAntecip"])?,
            VOperacIndiv: crate::XmlValue::read_value(&_value["VOperacIndiv"])?,
            VTornaIndiv: crate::XmlValue::read_value(&_value["VTornaIndiv"])?,
            VRedAjusteIndiv: crate::XmlValue::read_value(&_value["VRedAjusteIndiv"])?,
            VRedSocialIndiv: crate::XmlValue::read_value(&_value["VRedSocialIndiv"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            GIBSUF: crate::XmlValue::read_value(&_value["GIBSUF"])?,
            GIBSMun: crate::XmlValue::read_value(&_value["GIBSMun"])?,
            GCBS: crate::XmlValue::read_value(&_value["GCBS"])?,
            GTribCompraGov: crate::XmlValue::read_value(&_value["GTribCompraGov"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GInfPagAntecip".to_owned(), crate::XmlValue::write_value(&self.GInfPagAntecip));
        fields.insert("VOperacIndiv".to_owned(), crate::XmlValue::write_value(&self.VOperacIndiv));
        fields.insert("VTornaIndiv".to_owned(), crate::XmlValue::write_value(&self.VTornaIndiv));
        fields.insert("VRedAjusteIndiv".to_owned(), crate::XmlValue::write_value(&self.VRedAjusteIndiv));
        fields.insert("VRedSocialIndiv".to_owned(), crate::XmlValue::write_value(&self.VRedSocialIndiv));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("GIBSUF".to_owned(), crate::XmlValue::write_value(&self.GIBSUF));
        fields.insert("GIBSMun".to_owned(), crate::XmlValue::write_value(&self.GIBSMun));
        fields.insert("GCBS".to_owned(), crate::XmlValue::write_value(&self.GCBS));
        fields.insert("GTribCompraGov".to_owned(), crate::XmlValue::write_value(&self.GTribCompraGov));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGIBSCBSEventoPagParcela {
    pub VOperacIndiv: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VRedAjusteIndiv: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VRedSocialIndiv: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VBC: TDec1302,
    pub GIBSUF: TGIBSUF,
    pub GIBSMun: TGIBSMun,
    pub GCBS: TGCBS,
    pub GTribCompraGov: std::option::Option<std::boxed::Box<TGTribCompraGov>>,
}
impl crate::XmlValue for TGIBSCBSEventoPagParcela {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VOperacIndiv: crate::XmlValue::read_value(&_value["VOperacIndiv"])?,
            VRedAjusteIndiv: crate::XmlValue::read_value(&_value["VRedAjusteIndiv"])?,
            VRedSocialIndiv: crate::XmlValue::read_value(&_value["VRedSocialIndiv"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            GIBSUF: crate::XmlValue::read_value(&_value["GIBSUF"])?,
            GIBSMun: crate::XmlValue::read_value(&_value["GIBSMun"])?,
            GCBS: crate::XmlValue::read_value(&_value["GCBS"])?,
            GTribCompraGov: crate::XmlValue::read_value(&_value["GTribCompraGov"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VOperacIndiv".to_owned(), crate::XmlValue::write_value(&self.VOperacIndiv));
        fields.insert("VRedAjusteIndiv".to_owned(), crate::XmlValue::write_value(&self.VRedAjusteIndiv));
        fields.insert("VRedSocialIndiv".to_owned(), crate::XmlValue::write_value(&self.VRedSocialIndiv));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("GIBSUF".to_owned(), crate::XmlValue::write_value(&self.GIBSUF));
        fields.insert("GIBSMun".to_owned(), crate::XmlValue::write_value(&self.GIBSMun));
        fields.insert("GCBS".to_owned(), crate::XmlValue::write_value(&self.GCBS));
        fields.insert("GTribCompraGov".to_owned(), crate::XmlValue::write_value(&self.GTribCompraGov));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGIBSCBSTransic {
    pub CNPJIncImob: TCNPJ,
    pub DtRecUni: std::option::Option<std::boxed::Box<TDate>>,
    pub VRecRecebRET: TDec1302,
    pub VRecFinRET: TDec1302,
    pub VRecTotal: TDec1302,
    pub VBC: TDec1302,
    pub GIBSUF: TGIBSUFTransic,
    pub GIBSMun: TGIBSMunTransic,
    pub GCBS: TGCBSTransic,
}
impl crate::XmlValue for TGIBSCBSTransic {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJIncImob: crate::XmlValue::read_value(&_value["CNPJIncImob"])?,
            DtRecUni: crate::XmlValue::read_value(&_value["DtRecUni"])?,
            VRecRecebRET: crate::XmlValue::read_value(&_value["VRecRecebRET"])?,
            VRecFinRET: crate::XmlValue::read_value(&_value["VRecFinRET"])?,
            VRecTotal: crate::XmlValue::read_value(&_value["VRecTotal"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            GIBSUF: crate::XmlValue::read_value(&_value["GIBSUF"])?,
            GIBSMun: crate::XmlValue::read_value(&_value["GIBSMun"])?,
            GCBS: crate::XmlValue::read_value(&_value["GCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJIncImob".to_owned(), crate::XmlValue::write_value(&self.CNPJIncImob));
        fields.insert("DtRecUni".to_owned(), crate::XmlValue::write_value(&self.DtRecUni));
        fields.insert("VRecRecebRET".to_owned(), crate::XmlValue::write_value(&self.VRecRecebRET));
        fields.insert("VRecFinRET".to_owned(), crate::XmlValue::write_value(&self.VRecFinRET));
        fields.insert("VRecTotal".to_owned(), crate::XmlValue::write_value(&self.VRecTotal));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("GIBSUF".to_owned(), crate::XmlValue::write_value(&self.GIBSUF));
        fields.insert("GIBSMun".to_owned(), crate::XmlValue::write_value(&self.GIBSMun));
        fields.insert("GCBS".to_owned(), crate::XmlValue::write_value(&self.GCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGIBSMun {
    pub PIBSMun: TDec0304,
    pub GRed: TGRed,
    pub VIBSMun: TDec1302,
}
impl crate::XmlValue for TGIBSMun {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PIBSMun: crate::XmlValue::read_value(&_value["PIBSMun"])?,
            GRed: crate::XmlValue::read_value(&_value["GRed"])?,
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PIBSMun".to_owned(), crate::XmlValue::write_value(&self.PIBSMun));
        fields.insert("GRed".to_owned(), crate::XmlValue::write_value(&self.GRed));
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGIBSMunTransic {
    pub PIBSMun: TDec0304,
    pub VIBSMun: TDec1302,
}
impl crate::XmlValue for TGIBSMunTransic {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PIBSMun: crate::XmlValue::read_value(&_value["PIBSMun"])?,
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PIBSMun".to_owned(), crate::XmlValue::write_value(&self.PIBSMun));
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGIBSUF {
    pub PIBSUF: TDec0304,
    pub GRed: TGRed,
    pub VIBSUF: TDec1302,
}
impl crate::XmlValue for TGIBSUF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PIBSUF: crate::XmlValue::read_value(&_value["PIBSUF"])?,
            GRed: crate::XmlValue::read_value(&_value["GRed"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PIBSUF".to_owned(), crate::XmlValue::write_value(&self.PIBSUF));
        fields.insert("GRed".to_owned(), crate::XmlValue::write_value(&self.GRed));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGIBSUFTransic {
    pub PIBSUF: TDec0304,
    pub VIBSUF: TDec1302,
}
impl crate::XmlValue for TGIBSUFTransic {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PIBSUF: crate::XmlValue::read_value(&_value["PIBSUF"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PIBSUF".to_owned(), crate::XmlValue::write_value(&self.PIBSUF));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGInfPagAntecip {
    pub VPagAntecip: TDec1302,
    pub DtPagAntecip: TDate,
    pub IndCNPJempImob: std::string::String,
    pub CNPJempImob: std::option::Option<std::boxed::Box<TCNPJ>>,
}
impl crate::XmlValue for TGInfPagAntecip {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VPagAntecip: crate::XmlValue::read_value(&_value["VPagAntecip"])?,
            DtPagAntecip: crate::XmlValue::read_value(&_value["DtPagAntecip"])?,
            IndCNPJempImob: crate::XmlValue::read_value(&_value["IndCNPJempImob"])?,
            CNPJempImob: crate::XmlValue::read_value(&_value["CNPJempImob"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VPagAntecip".to_owned(), crate::XmlValue::write_value(&self.VPagAntecip));
        fields.insert("DtPagAntecip".to_owned(), crate::XmlValue::write_value(&self.DtPagAntecip));
        fields.insert("IndCNPJempImob".to_owned(), crate::XmlValue::write_value(&self.IndCNPJempImob));
        fields.insert("CNPJempImob".to_owned(), crate::XmlValue::write_value(&self.CNPJempImob));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGIntermedCorret {
    pub NCorretagem: std::string::String,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub XNome: std::string::String,
    pub VCorretagem: TDec1302,
}
impl crate::XmlValue for TGIntermedCorret {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NCorretagem: crate::XmlValue::read_value(&_value["NCorretagem"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            VCorretagem: crate::XmlValue::read_value(&_value["VCorretagem"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NCorretagem".to_owned(), crate::XmlValue::write_value(&self.NCorretagem));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("VCorretagem".to_owned(), crate::XmlValue::write_value(&self.VCorretagem));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGRed {
    pub PRedAliq: TDec0304,
    pub PAliqEfet: TDec0304,
}
impl crate::XmlValue for TGRed {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PRedAliq: crate::XmlValue::read_value(&_value["PRedAliq"])?,
            PAliqEfet: crate::XmlValue::read_value(&_value["PAliqEfet"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PRedAliq".to_owned(), crate::XmlValue::write_value(&self.PRedAliq));
        fields.insert("PAliqEfet".to_owned(), crate::XmlValue::write_value(&self.PAliqEfet));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGTribCompraGov {
    pub PAliqIBSUF: TDec0304,
    pub VTribIBSUF: TDec1302,
    pub PAliqIBSMun: TDec0304,
    pub VTribIBSMun: TDec1302,
    pub PAliqCBS: TDec0304,
    pub VTribCBS: TDec1302,
}
impl crate::XmlValue for TGTribCompraGov {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PAliqIBSUF: crate::XmlValue::read_value(&_value["PAliqIBSUF"])?,
            VTribIBSUF: crate::XmlValue::read_value(&_value["VTribIBSUF"])?,
            PAliqIBSMun: crate::XmlValue::read_value(&_value["PAliqIBSMun"])?,
            VTribIBSMun: crate::XmlValue::read_value(&_value["VTribIBSMun"])?,
            PAliqCBS: crate::XmlValue::read_value(&_value["PAliqCBS"])?,
            VTribCBS: crate::XmlValue::read_value(&_value["VTribCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PAliqIBSUF".to_owned(), crate::XmlValue::write_value(&self.PAliqIBSUF));
        fields.insert("VTribIBSUF".to_owned(), crate::XmlValue::write_value(&self.VTribIBSUF));
        fields.insert("PAliqIBSMun".to_owned(), crate::XmlValue::write_value(&self.PAliqIBSMun));
        fields.insert("VTribIBSMun".to_owned(), crate::XmlValue::write_value(&self.VTribIBSMun));
        fields.insert("PAliqCBS".to_owned(), crate::XmlValue::write_value(&self.PAliqCBS));
        fields.insert("VTribCBS".to_owned(), crate::XmlValue::write_value(&self.VTribCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TIBSCBS {
    pub CST: std::string::String,
    pub CClassTrib: std::string::String,
    pub GIBSCBS: std::option::Option<std::boxed::Box<TGIBSCBS>>,
    pub GEstornoCred: std::option::Option<std::boxed::Box<TGEstornoCred>>,
}
impl crate::XmlValue for TIBSCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            GIBSCBS: crate::XmlValue::read_value(&_value["GIBSCBS"])?,
            GEstornoCred: crate::XmlValue::read_value(&_value["GEstornoCred"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        fields.insert("GEstornoCred".to_owned(), crate::XmlValue::write_value(&self.GEstornoCred));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TIBSCBSTransic {
    pub CST: std::string::String,
    pub CClassTrib: std::string::String,
    pub GExigSusp: std::option::Option<std::boxed::Box<TGExigSusp>>,
    pub GIBSCBSTransic: TGIBSCBSTransic,
}
impl crate::XmlValue for TIBSCBSTransic {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            GExigSusp: crate::XmlValue::read_value(&_value["GExigSusp"])?,
            GIBSCBSTransic: crate::XmlValue::read_value(&_value["GIBSCBSTransic"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("GExigSusp".to_owned(), crate::XmlValue::write_value(&self.GExigSusp));
        fields.insert("GIBSCBSTransic".to_owned(), crate::XmlValue::write_value(&self.GIBSCBSTransic));
        serde_json::Value::Object(fields)
    }
}
pub type TIPv4 = std::string::String;
pub type TIe = std::string::String;
pub type TIeDest = std::string::String;
pub type TJust = std::string::String;
pub type TLatitude = std::string::String;
pub type TLongitude = std::string::String;
pub type TMed = std::string::String;
pub type TModNFeABI = std::string::String;
pub type TMotivo = std::string::String;
pub type TNF = std::string::String;
pub type TNSU = std::string::String;
pub type TNome = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TProcEvento {
    pub Versao: TVerEvento,
    pub IpTransmissor: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NPortaCon: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DhConexao: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EventoNFeABI: TEvento,
    pub RetEventoNFeABI: TRetEvento,
}
impl crate::XmlValue for TProcEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            IpTransmissor: crate::XmlValue::read_value(&_value["IpTransmissor"])?,
            NPortaCon: crate::XmlValue::read_value(&_value["NPortaCon"])?,
            DhConexao: crate::XmlValue::read_value(&_value["DhConexao"])?,
            EventoNFeABI: crate::XmlValue::read_value(&_value["EventoNFeABI"])?,
            RetEventoNFeABI: crate::XmlValue::read_value(&_value["RetEventoNFeABI"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("IpTransmissor".to_owned(), crate::XmlValue::write_value(&self.IpTransmissor));
        fields.insert("NPortaCon".to_owned(), crate::XmlValue::write_value(&self.NPortaCon));
        fields.insert("DhConexao".to_owned(), crate::XmlValue::write_value(&self.DhConexao));
        fields.insert("EventoNFeABI".to_owned(), crate::XmlValue::write_value(&self.EventoNFeABI));
        fields.insert("RetEventoNFeABI".to_owned(), crate::XmlValue::write_value(&self.RetEventoNFeABI));
        serde_json::Value::Object(fields)
    }
}
pub type TProt = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TProtNFeABIInfProt {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub TpAmb: TAmb,
    pub VerAplic: std::string::String,
    pub ChNFeABI: TChNFeABI,
    pub DhRecbto: TDateTimeUTC,
    pub NProt: std::option::Option<std::boxed::Box<TProt>>,
    pub DigVal: std::option::Option<std::boxed::Box<DigestValueType>>,
    pub CStat: std::string::String,
    pub XMotivo: std::string::String,
}
impl crate::XmlValue for TProtNFeABIInfProt {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            ChNFeABI: crate::XmlValue::read_value(&_value["ChNFeABI"])?,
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
        fields.insert("ChNFeABI".to_owned(), crate::XmlValue::write_value(&self.ChNFeABI));
        fields.insert("DhRecbto".to_owned(), crate::XmlValue::write_value(&self.DhRecbto));
        fields.insert("NProt".to_owned(), crate::XmlValue::write_value(&self.NProt));
        fields.insert("DigVal".to_owned(), crate::XmlValue::write_value(&self.DigVal));
        fields.insert("CStat".to_owned(), crate::XmlValue::write_value(&self.CStat));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TProtNFeABI {
    pub Versao: TVerNFeABI,
    pub InfProt: TProtNFeABIInfProt,
    pub Signature: std::option::Option<std::boxed::Box<SignatureType>>,
}
impl crate::XmlValue for TProtNFeABI {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            InfProt: crate::XmlValue::read_value(&_value["InfProt"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("InfProt".to_owned(), crate::XmlValue::write_value(&self.InfProt));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
pub type TRec = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TRetEventoInfEvento {
    pub ID: std::option::Option<std::boxed::Box<std::string::String>>,
    pub TpAmb: std::string::String,
    pub VerAplic: std::string::String,
    pub COrgao: std::string::String,
    pub CStat: std::string::String,
    pub XMotivo: std::string::String,
    pub ChNFeABI: std::option::Option<std::boxed::Box<std::string::String>>,
    pub TpEvento: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XEvento: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NSeqEvento: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DhRegEvento: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NProt: std::option::Option<std::boxed::Box<TProt>>,
}
impl crate::XmlValue for TRetEventoInfEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            COrgao: crate::XmlValue::read_value(&_value["COrgao"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            ChNFeABI: crate::XmlValue::read_value(&_value["ChNFeABI"])?,
            TpEvento: crate::XmlValue::read_value(&_value["TpEvento"])?,
            XEvento: crate::XmlValue::read_value(&_value["XEvento"])?,
            NSeqEvento: crate::XmlValue::read_value(&_value["NSeqEvento"])?,
            DhRegEvento: crate::XmlValue::read_value(&_value["DhRegEvento"])?,
            NProt: crate::XmlValue::read_value(&_value["NProt"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("VerAplic".to_owned(), crate::XmlValue::write_value(&self.VerAplic));
        fields.insert("COrgao".to_owned(), crate::XmlValue::write_value(&self.COrgao));
        fields.insert("CStat".to_owned(), crate::XmlValue::write_value(&self.CStat));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        fields.insert("ChNFeABI".to_owned(), crate::XmlValue::write_value(&self.ChNFeABI));
        fields.insert("TpEvento".to_owned(), crate::XmlValue::write_value(&self.TpEvento));
        fields.insert("XEvento".to_owned(), crate::XmlValue::write_value(&self.XEvento));
        fields.insert("NSeqEvento".to_owned(), crate::XmlValue::write_value(&self.NSeqEvento));
        fields.insert("DhRegEvento".to_owned(), crate::XmlValue::write_value(&self.DhRegEvento));
        fields.insert("NProt".to_owned(), crate::XmlValue::write_value(&self.NProt));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TRetEvento {
    pub Versao: TVerEvento,
    pub InfEvento: TRetEventoInfEvento,
    pub Signature: std::option::Option<std::boxed::Box<SignatureType>>,
}
impl crate::XmlValue for TRetEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            InfEvento: crate::XmlValue::read_value(&_value["InfEvento"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("InfEvento".to_owned(), crate::XmlValue::write_value(&self.InfEvento));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TRetNFeABI {
    pub Versao: TVerNFeABI,
    pub TpAmb: TAmb,
    pub VerAplic: std::string::String,
    pub CStat: std::string::String,
    pub XMotivo: std::string::String,
    pub CUF: TCodUFIBGE,
    pub DhRecbto: TDateTimeUTC,
    pub ProtNFeABI: std::option::Option<std::boxed::Box<TProtNFeABI>>,
}
impl crate::XmlValue for TRetNFeABI {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            DhRecbto: crate::XmlValue::read_value(&_value["DhRecbto"])?,
            ProtNFeABI: crate::XmlValue::read_value(&_value["ProtNFeABI"])?,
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
        fields.insert("ProtNFeABI".to_owned(), crate::XmlValue::write_value(&self.ProtNFeABI));
        serde_json::Value::Object(fields)
    }
}
pub type TSeq1a99 = std::string::String;
pub type TSerie = std::string::String;
pub type TServ = std::string::String;
pub type TStat = std::string::String;
pub type TString = std::string::String;
pub type TUF = std::string::String;
pub type TUFSemEX = std::string::String;
pub type TVerAplic = std::string::String;
pub type TVerEvento = std::string::String;
pub type TVerNFeABI = std::string::String;
pub type Tano = std::string::String;
pub type TcClassTribIBSCBS = std::string::String;
pub type TtpEventoPagParcela = std::string::String;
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
pub struct EvPagParcelaNFeABIContent {
    pub Versao: TVerEvento,
    pub DescEvento: std::string::String,
    pub CdEventoPag: std::string::String,
    pub VParcela: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VAcrescimos: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VTotalParcela: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VOrigParcela: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VAcrescParcela: std::option::Option<std::boxed::Box<TDec1302>>,
    pub DataPag: TData,
    pub CST: TCSTIBSCBS,
    pub CClassTrib: TcClassTribIBSCBS,
    pub GIBSCBS: TGIBSCBSEventoPagParcela,
}
impl crate::XmlValue for EvPagParcelaNFeABIContent {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            DescEvento: crate::XmlValue::read_value(&_value["DescEvento"])?,
            CdEventoPag: crate::XmlValue::read_value(&_value["CdEventoPag"])?,
            VParcela: crate::XmlValue::read_value(&_value["VParcela"])?,
            VAcrescimos: crate::XmlValue::read_value(&_value["VAcrescimos"])?,
            VTotalParcela: crate::XmlValue::read_value(&_value["VTotalParcela"])?,
            VOrigParcela: crate::XmlValue::read_value(&_value["VOrigParcela"])?,
            VAcrescParcela: crate::XmlValue::read_value(&_value["VAcrescParcela"])?,
            DataPag: crate::XmlValue::read_value(&_value["DataPag"])?,
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            GIBSCBS: crate::XmlValue::read_value(&_value["GIBSCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("DescEvento".to_owned(), crate::XmlValue::write_value(&self.DescEvento));
        fields.insert("CdEventoPag".to_owned(), crate::XmlValue::write_value(&self.CdEventoPag));
        fields.insert("VParcela".to_owned(), crate::XmlValue::write_value(&self.VParcela));
        fields.insert("VAcrescimos".to_owned(), crate::XmlValue::write_value(&self.VAcrescimos));
        fields.insert("VTotalParcela".to_owned(), crate::XmlValue::write_value(&self.VTotalParcela));
        fields.insert("VOrigParcela".to_owned(), crate::XmlValue::write_value(&self.VOrigParcela));
        fields.insert("VAcrescParcela".to_owned(), crate::XmlValue::write_value(&self.VAcrescParcela));
        fields.insert("DataPag".to_owned(), crate::XmlValue::write_value(&self.DataPag));
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct EvPagParcelaNFeABI {
    pub XMLName: std::string::String,
    pub Content: EvPagParcelaNFeABIContent,
}
impl crate::XmlValue for EvPagParcelaNFeABI {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"EvPagParcelaNFeABI":[["XMLName","http://www.portalfiscal.inf.br/nfeabi evPagParcelaNFeABI","string",false],["Content","","EvPagParcelaNFeABIContent",false]],"EvPagParcelaNFeABIContent":[["Versao","versao,attr","TVerEvento",false],["DescEvento","http://www.portalfiscal.inf.br/nfeabi descEvento","string",false],["CdEventoPag","http://www.portalfiscal.inf.br/nfeabi cdEventoPag","string",false],["VParcela","http://www.portalfiscal.inf.br/nfeabi vParcela,omitempty","TDec1302",false],["VAcrescimos","http://www.portalfiscal.inf.br/nfeabi vAcrescimos,omitempty","TDec1302",false],["VTotalParcela","http://www.portalfiscal.inf.br/nfeabi vTotalParcela,omitempty","TDec1302",false],["VOrigParcela","http://www.portalfiscal.inf.br/nfeabi vOrigParcela,omitempty","TDec1302",false],["VAcrescParcela","http://www.portalfiscal.inf.br/nfeabi vAcrescParcela,omitempty","TDec1302",false],["DataPag","http://www.portalfiscal.inf.br/nfeabi dataPag","TData",false],["CST","http://www.portalfiscal.inf.br/nfeabi CST","TCSTIBSCBS",false],["CClassTrib","http://www.portalfiscal.inf.br/nfeabi cClassTrib","TcClassTribIBSCBS",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfeabi gIBSCBS","TGIBSCBSEventoPagParcela",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TAdquirApropCredInd":[["NAdquir","nAdquir,attr","TSeq1a99",false],["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfeabi CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfeabi xNome","TNome",false],["PParticip","http://www.portalfiscal.inf.br/nfeabi pParticip","TDec0304",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/nfeabi xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfeabi nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfeabi xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfeabi xBairro,omitempty","string",false],["CMun","http://www.portalfiscal.inf.br/nfeabi cMun","string",false],["XMun","http://www.portalfiscal.inf.br/nfeabi xMun","string",false],["UF","http://www.portalfiscal.inf.br/nfeabi UF","string",false],["CEP","http://www.portalfiscal.inf.br/nfeabi CEP,omitempty","string",false],["CPais","http://www.portalfiscal.inf.br/nfeabi cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/nfeabi xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/nfeabi fone,omitempty","string",false]],"TEvento":[["Versao","versao,attr","TVerEvento",false],["InfEvento","http://www.portalfiscal.inf.br/nfeabi infEvento","TEventoInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TEventoInfEvento":[["ID","Id,attr","string",false],["COrgao","http://www.portalfiscal.inf.br/nfeabi cOrgao","string",false],["TpAmb","http://www.portalfiscal.inf.br/nfeabi tpAmb","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfeabi CPF,omitempty","TCPF",false],["ChNFeABI","http://www.portalfiscal.inf.br/nfeabi chNFeABI","string",false],["DhEvento","http://www.portalfiscal.inf.br/nfeabi dhEvento","string",false],["TpEvento","http://www.portalfiscal.inf.br/nfeabi tpEvento","string",false],["NSeqEvento","http://www.portalfiscal.inf.br/nfeabi nSeqEvento","string",false],["VerEvento","http://www.portalfiscal.inf.br/nfeabi verEvento","TVerEvento",false],["DetEvento","http://www.portalfiscal.inf.br/nfeabi detEvento","TEventoInfEventoDetEvento",false]],"TEventoInfEventoDetEvento":[["VersaoEvento","versaoEvento,attr","TVerEvento",false],["Any",",any","RawElement",true]],"TGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfeabi pCBS","TDec0304",false],["GRed","http://www.portalfiscal.inf.br/nfeabi gRed","TGRed",false],["VCBS","http://www.portalfiscal.inf.br/nfeabi vCBS","TDec1302",false]],"TGCBSTransic":[["PCBS","http://www.portalfiscal.inf.br/nfeabi pCBS","TDec0304",false],["VCBS","http://www.portalfiscal.inf.br/nfeabi vCBS","TDec1302",false]],"TGCompraGov":[["TpEnteGov","http://www.portalfiscal.inf.br/nfeabi tpEnteGov","string",false],["PRedutor","http://www.portalfiscal.inf.br/nfeabi pRedutor","TDec030204",false],["TpOperGov","http://www.portalfiscal.inf.br/nfeabi tpOperGov","string",false]],"TGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfeabi vIBSEstCred","TDec1302",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfeabi vCBSEstCred","TDec1302",false]],"TGExigSusp":[["TpSusp","http://www.portalfiscal.inf.br/nfeabi tpSusp","string",false],["NProcesso","http://www.portalfiscal.inf.br/nfeabi nProcesso","string",false]],"TGIBSCBS":[["GInfPagAntecip","http://www.portalfiscal.inf.br/nfeabi gInfPagAntecip,omitempty","TGInfPagAntecip",false],["VOperacIndiv","http://www.portalfiscal.inf.br/nfeabi vOperacIndiv,omitempty","TDec1302",false],["VTornaIndiv","http://www.portalfiscal.inf.br/nfeabi vTornaIndiv,omitempty","TDec1302",false],["VRedAjusteIndiv","http://www.portalfiscal.inf.br/nfeabi vRedAjusteIndiv,omitempty","TDec1302",false],["VRedSocialIndiv","http://www.portalfiscal.inf.br/nfeabi vRedSocialIndiv,omitempty","TDec1302",false],["VBC","http://www.portalfiscal.inf.br/nfeabi vBC","TDec1302",false],["GIBSUF","http://www.portalfiscal.inf.br/nfeabi gIBSUF","TGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfeabi gIBSMun","TGIBSMun",false],["GCBS","http://www.portalfiscal.inf.br/nfeabi gCBS","TGCBS",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfeabi gTribCompraGov,omitempty","TGTribCompraGov",false]],"TGIBSCBSEventoPagParcela":[["VOperacIndiv","http://www.portalfiscal.inf.br/nfeabi vOperacIndiv,omitempty","TDec1302",false],["VRedAjusteIndiv","http://www.portalfiscal.inf.br/nfeabi vRedAjusteIndiv,omitempty","TDec1302",false],["VRedSocialIndiv","http://www.portalfiscal.inf.br/nfeabi vRedSocialIndiv,omitempty","TDec1302",false],["VBC","http://www.portalfiscal.inf.br/nfeabi vBC","TDec1302",false],["GIBSUF","http://www.portalfiscal.inf.br/nfeabi gIBSUF","TGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfeabi gIBSMun","TGIBSMun",false],["GCBS","http://www.portalfiscal.inf.br/nfeabi gCBS","TGCBS",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfeabi gTribCompraGov,omitempty","TGTribCompraGov",false]],"TGIBSCBSTransic":[["CNPJIncImob","http://www.portalfiscal.inf.br/nfeabi CNPJIncImob","TCNPJ",false],["DtRecUni","http://www.portalfiscal.inf.br/nfeabi dtRecUni,omitempty","TDate",false],["VRecRecebRET","http://www.portalfiscal.inf.br/nfeabi vRecRecebRET","TDec1302",false],["VRecFinRET","http://www.portalfiscal.inf.br/nfeabi vRecFinRET","TDec1302",false],["VRecTotal","http://www.portalfiscal.inf.br/nfeabi vRecTotal","TDec1302",false],["VBC","http://www.portalfiscal.inf.br/nfeabi vBC","TDec1302",false],["GIBSUF","http://www.portalfiscal.inf.br/nfeabi gIBSUF","TGIBSUFTransic",false],["GIBSMun","http://www.portalfiscal.inf.br/nfeabi gIBSMun","TGIBSMunTransic",false],["GCBS","http://www.portalfiscal.inf.br/nfeabi gCBS","TGCBSTransic",false]],"TGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfeabi pIBSMun","TDec0304",false],["GRed","http://www.portalfiscal.inf.br/nfeabi gRed","TGRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfeabi vIBSMun","TDec1302",false]],"TGIBSMunTransic":[["PIBSMun","http://www.portalfiscal.inf.br/nfeabi pIBSMun","TDec0304",false],["VIBSMun","http://www.portalfiscal.inf.br/nfeabi vIBSMun","TDec1302",false]],"TGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfeabi pIBSUF","TDec0304",false],["GRed","http://www.portalfiscal.inf.br/nfeabi gRed","TGRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfeabi vIBSUF","TDec1302",false]],"TGIBSUFTransic":[["PIBSUF","http://www.portalfiscal.inf.br/nfeabi pIBSUF","TDec0304",false],["VIBSUF","http://www.portalfiscal.inf.br/nfeabi vIBSUF","TDec1302",false]],"TGInfPagAntecip":[["VPagAntecip","http://www.portalfiscal.inf.br/nfeabi vPagAntecip","TDec1302",false],["DtPagAntecip","http://www.portalfiscal.inf.br/nfeabi dtPagAntecip","TDate",false],["IndCNPJempImob","http://www.portalfiscal.inf.br/nfeabi indCNPJempImob","string",false],["CNPJempImob","http://www.portalfiscal.inf.br/nfeabi CNPJempImob,omitempty","TCNPJ",false]],"TGIntermedCorret":[["NCorretagem","nCorretagem,attr","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfeabi CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfeabi xNome","string",false],["VCorretagem","http://www.portalfiscal.inf.br/nfeabi vCorretagem","TDec1302",false]],"TGRed":[["PRedAliq","http://www.portalfiscal.inf.br/nfeabi pRedAliq","TDec0304",false],["PAliqEfet","http://www.portalfiscal.inf.br/nfeabi pAliqEfet","TDec0304",false]],"TGTribCompraGov":[["PAliqIBSUF","http://www.portalfiscal.inf.br/nfeabi pAliqIBSUF","TDec0304",false],["VTribIBSUF","http://www.portalfiscal.inf.br/nfeabi vTribIBSUF","TDec1302",false],["PAliqIBSMun","http://www.portalfiscal.inf.br/nfeabi pAliqIBSMun","TDec0304",false],["VTribIBSMun","http://www.portalfiscal.inf.br/nfeabi vTribIBSMun","TDec1302",false],["PAliqCBS","http://www.portalfiscal.inf.br/nfeabi pAliqCBS","TDec0304",false],["VTribCBS","http://www.portalfiscal.inf.br/nfeabi vTribCBS","TDec1302",false]],"TIBSCBS":[["CST","http://www.portalfiscal.inf.br/nfeabi CST","string",false],["CClassTrib","http://www.portalfiscal.inf.br/nfeabi cClassTrib","string",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfeabi gIBSCBS,omitempty","TGIBSCBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfeabi gEstornoCred,omitempty","TGEstornoCred",false]],"TIBSCBSTransic":[["CST","http://www.portalfiscal.inf.br/nfeabi CST","string",false],["CClassTrib","http://www.portalfiscal.inf.br/nfeabi cClassTrib","string",false],["GExigSusp","http://www.portalfiscal.inf.br/nfeabi gExigSusp,omitempty","TGExigSusp",false],["GIBSCBSTransic","http://www.portalfiscal.inf.br/nfeabi gIBSCBSTransic","TGIBSCBSTransic",false]],"TProcEvento":[["Versao","versao,attr","TVerEvento",false],["IpTransmissor","ipTransmissor,attr,omitempty","string",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","string",false],["EventoNFeABI","http://www.portalfiscal.inf.br/nfeabi eventoNFeABI","TEvento",false],["RetEventoNFeABI","http://www.portalfiscal.inf.br/nfeabi retEventoNFeABI","TRetEvento",false]],"TProtNFeABI":[["Versao","versao,attr","TVerNFeABI",false],["InfProt","http://www.portalfiscal.inf.br/nfeabi infProt","TProtNFeABIInfProt",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtNFeABIInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/nfeabi tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nfeabi verAplic","string",false],["ChNFeABI","http://www.portalfiscal.inf.br/nfeabi chNFeABI","TChNFeABI",false],["DhRecbto","http://www.portalfiscal.inf.br/nfeabi dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/nfeabi nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/nfeabi digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/nfeabi cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/nfeabi xMotivo","string",false]],"TRetEvento":[["Versao","versao,attr","TVerEvento",false],["InfEvento","http://www.portalfiscal.inf.br/nfeabi infEvento","TRetEventoInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TRetEventoInfEvento":[["ID","http://www.portalfiscal.inf.br/nfeabi Id,omitempty","string",false],["TpAmb","http://www.portalfiscal.inf.br/nfeabi tpAmb","string",false],["VerAplic","http://www.portalfiscal.inf.br/nfeabi verAplic","string",false],["COrgao","http://www.portalfiscal.inf.br/nfeabi cOrgao","string",false],["CStat","http://www.portalfiscal.inf.br/nfeabi cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/nfeabi xMotivo","string",false],["ChNFeABI","http://www.portalfiscal.inf.br/nfeabi chNFeABI,omitempty","string",false],["TpEvento","http://www.portalfiscal.inf.br/nfeabi tpEvento,omitempty","string",false],["XEvento","http://www.portalfiscal.inf.br/nfeabi xEvento,omitempty","string",false],["NSeqEvento","http://www.portalfiscal.inf.br/nfeabi nSeqEvento,omitempty","string",false],["DhRegEvento","http://www.portalfiscal.inf.br/nfeabi dhRegEvento,omitempty","string",false],["NProt","http://www.portalfiscal.inf.br/nfeabi nProt,omitempty","TProt",false]],"TRetNFeABI":[["Versao","versao,attr","TVerNFeABI",false],["TpAmb","http://www.portalfiscal.inf.br/nfeabi tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nfeabi verAplic","string",false],["CStat","http://www.portalfiscal.inf.br/nfeabi cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/nfeabi xMotivo","string",false],["CUF","http://www.portalfiscal.inf.br/nfeabi cUF","TCodUFIBGE",false],["DhRecbto","http://www.portalfiscal.inf.br/nfeabi dhRecbto","TDateTimeUTC",false],["ProtNFeABI","http://www.portalfiscal.inf.br/nfeabi protNFeABI,omitempty","TProtNFeABI",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]}"##;
