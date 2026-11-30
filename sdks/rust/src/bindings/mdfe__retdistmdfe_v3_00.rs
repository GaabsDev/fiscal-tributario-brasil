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
pub type TChCTe = std::string::String;
pub type TChMDFe = std::string::String;
pub type TChNFe = std::string::String;
pub type TCNPJ = std::string::String;
pub type TCNPJOpc = std::string::String;
pub type TCodMunIBGE = std::string::String;
pub type TCodUFIBGE = std::string::String;
pub type TCodUFIBGEEX = std::string::String;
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
#[derive(Debug, Clone, Default)]
pub struct TDistDFe {
    pub Versao: TVerDFe,
    pub TpAmb: TAmb,
    pub VerAplic: TVerAplic,
    pub IndDFe: std::string::String,
    pub IndCompRet: std::string::String,
    pub UltNSU: TNSU,
}
impl crate::XmlValue for TDistDFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            IndDFe: crate::XmlValue::read_value(&_value["IndDFe"])?,
            IndCompRet: crate::XmlValue::read_value(&_value["IndCompRet"])?,
            UltNSU: crate::XmlValue::read_value(&_value["UltNSU"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("VerAplic".to_owned(), crate::XmlValue::write_value(&self.VerAplic));
        fields.insert("IndDFe".to_owned(), crate::XmlValue::write_value(&self.IndDFe));
        fields.insert("IndCompRet".to_owned(), crate::XmlValue::write_value(&self.IndCompRet));
        fields.insert("UltNSU".to_owned(), crate::XmlValue::write_value(&self.UltNSU));
        serde_json::Value::Object(fields)
    }
}
pub type TEmit = std::string::String;
pub type TIPv4 = std::string::String;
pub type TIe = std::string::String;
pub type TIeDest = std::string::String;
pub type TJust = std::string::String;
pub type TLatitude = std::string::String;
pub type TLongitude = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TLoteDistDFeProc {
    pub Schema: String,
    pub NSU: TNSU,
    pub IpTransmissor: std::option::Option<std::boxed::Box<TIPv4>>,
    pub Any: std::vec::Vec<RawElement>,
}
impl crate::XmlValue for TLoteDistDFeProc {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Schema: crate::XmlValue::read_value(&_value["Schema"])?,
            NSU: crate::XmlValue::read_value(&_value["NSU"])?,
            IpTransmissor: crate::XmlValue::read_value(&_value["IpTransmissor"])?,
            Any: crate::XmlValue::read_value(&_value["Any"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Schema".to_owned(), crate::XmlValue::write_value(&self.Schema));
        fields.insert("NSU".to_owned(), crate::XmlValue::write_value(&self.NSU));
        fields.insert("IpTransmissor".to_owned(), crate::XmlValue::write_value(&self.IpTransmissor));
        fields.insert("Any".to_owned(), crate::XmlValue::write_value(&self.Any));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TLoteDistDFe {
    pub Versao: TVerDFe,
    pub Proc: std::vec::Vec<TLoteDistDFeProc>,
}
impl crate::XmlValue for TLoteDistDFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            Proc: crate::XmlValue::read_value(&_value["Proc"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("Proc".to_owned(), crate::XmlValue::write_value(&self.Proc));
        serde_json::Value::Object(fields)
    }
}
pub type TMed = std::string::String;
pub type TModMD = std::string::String;
pub type TMotivo = std::string::String;
pub type TNF = std::string::String;
pub type TNSU = std::string::String;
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
pub struct TRetDistDFe {
    pub Versao: TVerDFe,
    pub TpAmb: TAmb,
    pub VerAplic: TVerAplic,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub UltNSU: std::option::Option<std::boxed::Box<TNSU>>,
    pub LoteDistMDFeComp: std::option::Option<std::boxed::Box<Base64Binary>>,
    pub LoteDistMDFe: std::option::Option<std::boxed::Box<TLoteDistDFe>>,
}
impl crate::XmlValue for TRetDistDFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            UltNSU: crate::XmlValue::read_value(&_value["UltNSU"])?,
            LoteDistMDFeComp: crate::XmlValue::read_value(&_value["LoteDistMDFeComp"])?,
            LoteDistMDFe: crate::XmlValue::read_value(&_value["LoteDistMDFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("VerAplic".to_owned(), crate::XmlValue::write_value(&self.VerAplic));
        fields.insert("CStat".to_owned(), crate::XmlValue::write_value(&self.CStat));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        fields.insert("UltNSU".to_owned(), crate::XmlValue::write_value(&self.UltNSU));
        fields.insert("LoteDistMDFeComp".to_owned(), crate::XmlValue::write_value(&self.LoteDistMDFeComp));
        fields.insert("LoteDistMDFe".to_owned(), crate::XmlValue::write_value(&self.LoteDistMDFe));
        serde_json::Value::Object(fields)
    }
}
pub type TSegCodBarra = std::string::String;
pub type TSerie = std::string::String;
pub type TServ = std::string::String;
pub type TStat = std::string::String;
pub type TString = std::string::String;
pub type TTransp = std::string::String;
pub type TUF = std::string::String;
pub type TVerAplic = std::string::String;
pub type TVerDFe = std::string::String;
pub type Tano = std::string::String;
pub type TtipoUnidCarga = std::string::String;
pub type TtipoUnidTransp = std::string::String;
pub type Base64Binary = std::string::String;
pub type String = std::string::String;
pub type UnsignedInt = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct RetDistMDFe {
    pub XMLName: std::string::String,
    pub Content: TRetDistDFe,
}
impl crate::XmlValue for RetDistMDFe {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"RetDistMDFe":[["XMLName","http://www.portalfiscal.inf.br/mdfe retDistMDFe","string",false],["Content","","TRetDistDFe",false]],"TDistDFe":[["Versao","versao,attr","TVerDFe",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/mdfe verAplic","TVerAplic",false],["IndDFe","http://www.portalfiscal.inf.br/mdfe indDFe","string",false],["IndCompRet","http://www.portalfiscal.inf.br/mdfe indCompRet","string",false],["UltNSU","http://www.portalfiscal.inf.br/mdfe ultNSU","TNSU",false]],"TLoteDistDFe":[["Versao","versao,attr","TVerDFe",false],["Proc","http://www.portalfiscal.inf.br/mdfe proc,omitempty","TLoteDistDFeProc",true]],"TLoteDistDFeProc":[["Schema","schema,attr","String",false],["NSU","NSU,attr","TNSU",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["Any",",any","RawElement",true]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/mdfe Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/mdfe Exponent","Base64Binary",false]],"TRetDistDFe":[["Versao","versao,attr","TVerDFe",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/mdfe verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/mdfe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/mdfe xMotivo","TMotivo",false],["UltNSU","http://www.portalfiscal.inf.br/mdfe ultNSU,omitempty","TNSU",false],["LoteDistMDFeComp","http://www.portalfiscal.inf.br/mdfe loteDistMDFeComp,omitempty","Base64Binary",false],["LoteDistMDFe","http://www.portalfiscal.inf.br/mdfe loteDistMDFe,omitempty","TLoteDistDFe",false]]}"##;
