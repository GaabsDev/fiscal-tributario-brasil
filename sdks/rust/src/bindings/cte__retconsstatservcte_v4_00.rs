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
pub type TChDFe = std::string::String;
pub type TCNPJ = std::string::String;
pub type TCNPJOpc = std::string::String;
pub type TCodMunIBGE = std::string::String;
pub type TCodUFIBGE = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TConsStatServ {
    pub Versao: std::string::String,
    pub TpAmb: TAmb,
    pub CUF: TCodUFIBGE,
    pub XServ: TServ,
}
impl crate::XmlValue for TConsStatServ {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            XServ: crate::XmlValue::read_value(&_value["XServ"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("CUF".to_owned(), crate::XmlValue::write_value(&self.CUF));
        fields.insert("XServ".to_owned(), crate::XmlValue::write_value(&self.XServ));
        serde_json::Value::Object(fields)
    }
}
pub type TCPF = std::string::String;
pub type TCPFVar = std::string::String;
pub type TData = std::string::String;
pub type TDateTimeUTC = std::string::String;
pub type TDec0302 = std::string::String;
pub type TDec0302Opc = std::string::String;
pub type TDec03020303 = std::string::String;
pub type TDec0303 = std::string::String;
pub type TDec0803 = std::string::String;
pub type TDec0803Opc = std::string::String;
pub type TDec0804 = std::string::String;
pub type TDec0804Opc = std::string::String;
pub type TDec0906Opc = std::string::String;
pub type TDec1104 = std::string::String;
pub type TDec1104Opc = std::string::String;
pub type TDec1203 = std::string::String;
pub type TDec1203Opc = std::string::String;
pub type TDec1204 = std::string::String;
pub type TDec1204Opc = std::string::String;
pub type TDec1302 = std::string::String;
pub type TDec1302Opc = std::string::String;
pub type TFone = std::string::String;
pub type TIPv4 = std::string::String;
pub type TIe = std::string::String;
pub type TIeDest = std::string::String;
pub type TJust = std::string::String;
pub type TLatitude = std::string::String;
pub type TLongitude = std::string::String;
pub type TMed = std::string::String;
pub type TModCT = std::string::String;
pub type TModCTOS = std::string::String;
pub type TModCTCargaOS = std::string::String;
pub type TModGTVe = std::string::String;
pub type TModNF = std::string::String;
pub type TMotivo = std::string::String;
pub type TNF = std::string::String;
pub type TPlaca = std::string::String;
pub type TProt = std::string::String;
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
#[derive(Debug, Clone, Default)]
pub struct TRetConsStatServ {
    pub Versao: TVerConsStat,
    pub TpAmb: TAmb,
    pub VerAplic: std::string::String,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub CUF: TCodUFIBGE,
    pub DhRecbto: TDateTimeUTC,
    pub TMed: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DhRetorno: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub XObs: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TRetConsStatServ {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            DhRecbto: crate::XmlValue::read_value(&_value["DhRecbto"])?,
            TMed: crate::XmlValue::read_value(&_value["TMed"])?,
            DhRetorno: crate::XmlValue::read_value(&_value["DhRetorno"])?,
            XObs: crate::XmlValue::read_value(&_value["XObs"])?,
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
        fields.insert("TMed".to_owned(), crate::XmlValue::write_value(&self.TMed));
        fields.insert("DhRetorno".to_owned(), crate::XmlValue::write_value(&self.DhRetorno));
        fields.insert("XObs".to_owned(), crate::XmlValue::write_value(&self.XObs));
        serde_json::Value::Object(fields)
    }
}
pub type TSerie = std::string::String;
pub type TServ = std::string::String;
pub type TStat = std::string::String;
pub type TString = std::string::String;
pub type TUFSemEX = std::string::String;
pub type TUF = std::string::String;
pub type TVerAplic = std::string::String;
pub type TVerConsStat = std::string::String;
pub type Tano = std::string::String;
pub type TtipoUnidCarga = std::string::String;
pub type TtipoUnidTransp = std::string::String;
pub type Base64Binary = std::string::String;
pub type Integer = std::string::String;
pub type String = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct RetConsStatServCTe {
    pub XMLName: std::string::String,
    pub Content: TRetConsStatServ,
}
impl crate::XmlValue for RetConsStatServCTe {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"RetConsStatServCTe":[["XMLName","http://www.portalfiscal.inf.br/cte retConsStatServCTe","string",false],["Content","","TRetConsStatServ",false]],"TConsStatServ":[["Versao","versao,attr","string",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/cte cUF","TCodUFIBGE",false],["XServ","http://www.portalfiscal.inf.br/cte xServ","TServ",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/cte Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/cte Exponent","Base64Binary",false]],"TRetConsStatServ":[["Versao","versao,attr","TVerConsStat",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/cte verAplic","string",false],["CStat","http://www.portalfiscal.inf.br/cte cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/cte xMotivo","TMotivo",false],["CUF","http://www.portalfiscal.inf.br/cte cUF","TCodUFIBGE",false],["DhRecbto","http://www.portalfiscal.inf.br/cte dhRecbto","TDateTimeUTC",false],["TMed","http://www.portalfiscal.inf.br/cte tMed,omitempty","string",false],["DhRetorno","http://www.portalfiscal.inf.br/cte dhRetorno,omitempty","TDateTimeUTC",false],["XObs","http://www.portalfiscal.inf.br/cte xObs,omitempty","string",false]]}"##;
