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
pub type TEmit = std::string::String;
pub type TIPv4 = std::string::String;
pub type TIe = std::string::String;
pub type TIeDest = std::string::String;
pub type TJust = std::string::String;
pub type TLatitude = std::string::String;
pub type TLongitude = std::string::String;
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
pub type TSegCodBarra = std::string::String;
pub type TSerie = std::string::String;
pub type TServ = std::string::String;
pub type TStat = std::string::String;
pub type TString = std::string::String;
pub type TTransp = std::string::String;
pub type TUF = std::string::String;
pub type TVerAplic = std::string::String;
pub type Tano = std::string::String;
pub type TtipoUnidCarga = std::string::String;
pub type TtipoUnidTransp = std::string::String;
pub type Base64Binary = std::string::String;
pub type String = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct FerrovContentTrem {
    pub XPref: std::string::String,
    pub DhTrem: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub XOri: std::string::String,
    pub XDest: std::string::String,
    pub QVag: std::string::String,
}
impl crate::XmlValue for FerrovContentTrem {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XPref: crate::XmlValue::read_value(&_value["XPref"])?,
            DhTrem: crate::XmlValue::read_value(&_value["DhTrem"])?,
            XOri: crate::XmlValue::read_value(&_value["XOri"])?,
            XDest: crate::XmlValue::read_value(&_value["XDest"])?,
            QVag: crate::XmlValue::read_value(&_value["QVag"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XPref".to_owned(), crate::XmlValue::write_value(&self.XPref));
        fields.insert("DhTrem".to_owned(), crate::XmlValue::write_value(&self.DhTrem));
        fields.insert("XOri".to_owned(), crate::XmlValue::write_value(&self.XOri));
        fields.insert("XDest".to_owned(), crate::XmlValue::write_value(&self.XDest));
        fields.insert("QVag".to_owned(), crate::XmlValue::write_value(&self.QVag));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct FerrovContentVag {
    pub PesoBC: TDec0303,
    pub PesoR: TDec0303,
    pub TpVag: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Serie: std::string::String,
    pub NVag: std::string::String,
    pub NSeq: std::option::Option<std::boxed::Box<std::string::String>>,
    pub TU: std::string::String,
}
impl crate::XmlValue for FerrovContentVag {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PesoBC: crate::XmlValue::read_value(&_value["PesoBC"])?,
            PesoR: crate::XmlValue::read_value(&_value["PesoR"])?,
            TpVag: crate::XmlValue::read_value(&_value["TpVag"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NVag: crate::XmlValue::read_value(&_value["NVag"])?,
            NSeq: crate::XmlValue::read_value(&_value["NSeq"])?,
            TU: crate::XmlValue::read_value(&_value["TU"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PesoBC".to_owned(), crate::XmlValue::write_value(&self.PesoBC));
        fields.insert("PesoR".to_owned(), crate::XmlValue::write_value(&self.PesoR));
        fields.insert("TpVag".to_owned(), crate::XmlValue::write_value(&self.TpVag));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NVag".to_owned(), crate::XmlValue::write_value(&self.NVag));
        fields.insert("NSeq".to_owned(), crate::XmlValue::write_value(&self.NSeq));
        fields.insert("TU".to_owned(), crate::XmlValue::write_value(&self.TU));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct FerrovContent {
    pub Trem: FerrovContentTrem,
    pub Vag: std::vec::Vec<FerrovContentVag>,
}
impl crate::XmlValue for FerrovContent {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Trem: crate::XmlValue::read_value(&_value["Trem"])?,
            Vag: crate::XmlValue::read_value(&_value["Vag"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Trem".to_owned(), crate::XmlValue::write_value(&self.Trem));
        fields.insert("Vag".to_owned(), crate::XmlValue::write_value(&self.Vag));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct Ferrov {
    pub XMLName: std::string::String,
    pub Content: FerrovContent,
}
impl crate::XmlValue for Ferrov {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"Ferrov":[["XMLName","http://www.portalfiscal.inf.br/mdfe ferrov","string",false],["Content","","FerrovContent",false]],"FerrovContent":[["Trem","http://www.portalfiscal.inf.br/mdfe trem","FerrovContentTrem",false],["Vag","http://www.portalfiscal.inf.br/mdfe vag,omitempty","FerrovContentVag",true]],"FerrovContentTrem":[["XPref","http://www.portalfiscal.inf.br/mdfe xPref","string",false],["DhTrem","http://www.portalfiscal.inf.br/mdfe dhTrem,omitempty","TDateTimeUTC",false],["XOri","http://www.portalfiscal.inf.br/mdfe xOri","string",false],["XDest","http://www.portalfiscal.inf.br/mdfe xDest","string",false],["QVag","http://www.portalfiscal.inf.br/mdfe qVag","string",false]],"FerrovContentVag":[["PesoBC","http://www.portalfiscal.inf.br/mdfe pesoBC","TDec0303",false],["PesoR","http://www.portalfiscal.inf.br/mdfe pesoR","TDec0303",false],["TpVag","http://www.portalfiscal.inf.br/mdfe tpVag,omitempty","string",false],["Serie","http://www.portalfiscal.inf.br/mdfe serie","string",false],["NVag","http://www.portalfiscal.inf.br/mdfe nVag","string",false],["NSeq","http://www.portalfiscal.inf.br/mdfe nSeq,omitempty","string",false],["TU","http://www.portalfiscal.inf.br/mdfe TU","string",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/mdfe Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/mdfe Exponent","Base64Binary",false]]}"##;
