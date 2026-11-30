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
pub type TChNFe = std::string::String;
pub type TCNPJ = std::string::String;
pub type TCNPJBase = std::string::String;
pub type TCNPJOpc = std::string::String;
pub type TCNPJVar = std::string::String;
pub type TCodMunIBGE = std::string::String;
pub type TCodUFIBGE = std::string::String;
pub type TCPF = std::string::String;
pub type TCPFVar = std::string::String;
pub type TData = std::string::String;
pub type TDateTimeUTC = std::string::String;
pub type TDec1302 = std::string::String;
pub type TDec0302 = std::string::String;
pub type TDec0302Opc = std::string::String;
pub type TDec030204 = std::string::String;
pub type TDec0803 = std::string::String;
pub type TDec0803Opc = std::string::String;
pub type TDec0804 = std::string::String;
pub type TDec0804Opc = std::string::String;
pub type TDec1104 = std::string::String;
pub type TDec1104Neg = std::string::String;
pub type TDec1104Opc = std::string::String;
pub type TDec1104v = std::string::String;
pub type TDec1110 = std::string::String;
pub type TDec1203 = std::string::String;
pub type TDec1203Opc = std::string::String;
pub type TDec1204 = std::string::String;
pub type TDec1204Opc = std::string::String;
pub type TDec13022 = std::string::String;
pub type TDec1302Opc = std::string::String;
pub type TIe = std::string::String;
pub type TIeDest = std::string::String;
pub type TIeST = std::string::String;
pub type TJust = std::string::String;
pub type TLatitude = std::string::String;
pub type TLongitude = std::string::String;
pub type TMed = std::string::String;
pub type TMod = std::string::String;
pub type TMotivo = std::string::String;
pub type TNF = std::string::String;
pub type TPlaca = std::string::String;
pub type TProt = std::string::String;
pub type TRBSN = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TRSAKeyValueType {
    pub Modulus: Base64Binary,
    pub Exponent: Base64Binary,
}
impl crate::XmlValue for TRSAKeyValueType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Modulus: crate::XmlValue::read_value(&_value["Modulus"])?,
            Exponent: crate::XmlValue::read_value(&_value["Exponent"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Modulus".to_owned(), crate::XmlValue::write_value(&self.Modulus));
        fields.insert("Exponent".to_owned(), crate::XmlValue::write_value(&self.Exponent));
        serde_json::Value::Object(fields)
    }
}
pub type TRec = std::string::String;
pub type TSerie = std::string::String;
pub type TServ = std::string::String;
pub type TStat = std::string::String;
pub type TString = std::string::String;
pub type TTime = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TTotalSN {
    pub VRBSNtot: TDec1302,
    pub VIBSSNtot: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VIBSSNtotPendSusp: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VCBSSNtot: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VCBSSNtotPendSusp: std::option::Option<std::boxed::Box<TDec1302>>,
}
impl crate::XmlValue for TTotalSN {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VRBSNtot: crate::XmlValue::read_value(&_value["VRBSNtot"])?,
            VIBSSNtot: crate::XmlValue::read_value(&_value["VIBSSNtot"])?,
            VIBSSNtotPendSusp: crate::XmlValue::read_value(&_value["VIBSSNtotPendSusp"])?,
            VCBSSNtot: crate::XmlValue::read_value(&_value["VCBSSNtot"])?,
            VCBSSNtotPendSusp: crate::XmlValue::read_value(&_value["VCBSSNtotPendSusp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VRBSNtot".to_owned(), crate::XmlValue::write_value(&self.VRBSNtot));
        fields.insert("VIBSSNtot".to_owned(), crate::XmlValue::write_value(&self.VIBSSNtot));
        fields.insert("VIBSSNtotPendSusp".to_owned(), crate::XmlValue::write_value(&self.VIBSSNtotPendSusp));
        fields.insert("VCBSSNtot".to_owned(), crate::XmlValue::write_value(&self.VCBSSNtot));
        fields.insert("VCBSSNtotPendSusp".to_owned(), crate::XmlValue::write_value(&self.VCBSSNtotPendSusp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TTribItemSN {
    pub NItem: std::string::String,
    pub VRBSNitem: TDec1302,
    pub TpRBSN: TRBSN,
    pub PIBSSN: std::option::Option<std::boxed::Box<TDec030204>>,
    pub VIBSSN: std::option::Option<std::boxed::Box<TDec1302>>,
    pub PCBSSN: std::option::Option<std::boxed::Box<TDec030204>>,
    pub VCBSSN: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VIBSPendSusp: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VCBSPendSusp: std::option::Option<std::boxed::Box<TDec1302>>,
}
impl crate::XmlValue for TTribItemSN {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NItem: crate::XmlValue::read_value(&_value["NItem"])?,
            VRBSNitem: crate::XmlValue::read_value(&_value["VRBSNitem"])?,
            TpRBSN: crate::XmlValue::read_value(&_value["TpRBSN"])?,
            PIBSSN: crate::XmlValue::read_value(&_value["PIBSSN"])?,
            VIBSSN: crate::XmlValue::read_value(&_value["VIBSSN"])?,
            PCBSSN: crate::XmlValue::read_value(&_value["PCBSSN"])?,
            VCBSSN: crate::XmlValue::read_value(&_value["VCBSSN"])?,
            VIBSPendSusp: crate::XmlValue::read_value(&_value["VIBSPendSusp"])?,
            VCBSPendSusp: crate::XmlValue::read_value(&_value["VCBSPendSusp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NItem".to_owned(), crate::XmlValue::write_value(&self.NItem));
        fields.insert("VRBSNitem".to_owned(), crate::XmlValue::write_value(&self.VRBSNitem));
        fields.insert("TpRBSN".to_owned(), crate::XmlValue::write_value(&self.TpRBSN));
        fields.insert("PIBSSN".to_owned(), crate::XmlValue::write_value(&self.PIBSSN));
        fields.insert("VIBSSN".to_owned(), crate::XmlValue::write_value(&self.VIBSSN));
        fields.insert("PCBSSN".to_owned(), crate::XmlValue::write_value(&self.PCBSSN));
        fields.insert("VCBSSN".to_owned(), crate::XmlValue::write_value(&self.VCBSSN));
        fields.insert("VIBSPendSusp".to_owned(), crate::XmlValue::write_value(&self.VIBSPendSusp));
        fields.insert("VCBSPendSusp".to_owned(), crate::XmlValue::write_value(&self.VCBSPendSusp));
        serde_json::Value::Object(fields)
    }
}
pub type TUF = std::string::String;
pub type TUFEmi = std::string::String;
pub type TVerAplic = std::string::String;
pub type Tano = std::string::String;
pub type TnItem = std::string::String;
pub type Tpais = std::string::String;
pub type Base64Binary = std::string::String;
pub type String = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct DetEventoContent {
    pub Versao: std::string::String,
    pub DescEvento: std::string::String,
    pub COrgaoAutor: TCodUFIBGE,
    pub TpAutor: std::string::String,
    pub VerAplic: TVerAplic,
    pub GTribItemSN: std::vec::Vec<TTribItemSN>,
    pub GTotalSN: TTotalSN,
}
impl crate::XmlValue for DetEventoContent {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            DescEvento: crate::XmlValue::read_value(&_value["DescEvento"])?,
            COrgaoAutor: crate::XmlValue::read_value(&_value["COrgaoAutor"])?,
            TpAutor: crate::XmlValue::read_value(&_value["TpAutor"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            GTribItemSN: crate::XmlValue::read_value(&_value["GTribItemSN"])?,
            GTotalSN: crate::XmlValue::read_value(&_value["GTotalSN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("DescEvento".to_owned(), crate::XmlValue::write_value(&self.DescEvento));
        fields.insert("COrgaoAutor".to_owned(), crate::XmlValue::write_value(&self.COrgaoAutor));
        fields.insert("TpAutor".to_owned(), crate::XmlValue::write_value(&self.TpAutor));
        fields.insert("VerAplic".to_owned(), crate::XmlValue::write_value(&self.VerAplic));
        fields.insert("GTribItemSN".to_owned(), crate::XmlValue::write_value(&self.GTribItemSN));
        fields.insert("GTotalSN".to_owned(), crate::XmlValue::write_value(&self.GTotalSN));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DetEvento {
    pub XMLName: std::string::String,
    pub Content: DetEventoContent,
}
impl crate::XmlValue for DetEvento {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"DetEvento":[["XMLName","http://www.portalfiscal.inf.br/nfe detEvento","string",false],["Content","","DetEventoContent",false]],"DetEventoContent":[["Versao","versao,attr","string",false],["DescEvento","http://www.portalfiscal.inf.br/nfe descEvento","string",false],["COrgaoAutor","http://www.portalfiscal.inf.br/nfe cOrgaoAutor","TCodUFIBGE",false],["TpAutor","http://www.portalfiscal.inf.br/nfe tpAutor","string",false],["VerAplic","http://www.portalfiscal.inf.br/nfe verAplic","TVerAplic",false],["GTribItemSN","http://www.portalfiscal.inf.br/nfe gTribItemSN,omitempty","TTribItemSN",true],["GTotalSN","http://www.portalfiscal.inf.br/nfe gTotalSN","TTotalSN",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/nfe Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/nfe Exponent","Base64Binary",false]],"TTotalSN":[["VRBSNtot","http://www.portalfiscal.inf.br/nfe vRBSNtot","TDec1302",false],["VIBSSNtot","http://www.portalfiscal.inf.br/nfe vIBSSNtot,omitempty","TDec1302",false],["VIBSSNtotPendSusp","http://www.portalfiscal.inf.br/nfe vIBSSNtotPendSusp,omitempty","TDec1302",false],["VCBSSNtot","http://www.portalfiscal.inf.br/nfe vCBSSNtot,omitempty","TDec1302",false],["VCBSSNtotPendSusp","http://www.portalfiscal.inf.br/nfe vCBSSNtotPendSusp,omitempty","TDec1302",false]],"TTribItemSN":[["NItem","nItem,attr","string",false],["VRBSNitem","http://www.portalfiscal.inf.br/nfe vRBSNitem","TDec1302",false],["TpRBSN","http://www.portalfiscal.inf.br/nfe tpRBSN","TRBSN",false],["PIBSSN","http://www.portalfiscal.inf.br/nfe pIBSSN,omitempty","TDec030204",false],["VIBSSN","http://www.portalfiscal.inf.br/nfe vIBSSN,omitempty","TDec1302",false],["PCBSSN","http://www.portalfiscal.inf.br/nfe pCBSSN,omitempty","TDec030204",false],["VCBSSN","http://www.portalfiscal.inf.br/nfe vCBSSN,omitempty","TDec1302",false],["VIBSPendSusp","http://www.portalfiscal.inf.br/nfe vIBSPendSusp,omitempty","TDec1302",false],["VCBSPendSusp","http://www.portalfiscal.inf.br/nfe vCBSPendSusp,omitempty","TDec1302",false]]}"##;
