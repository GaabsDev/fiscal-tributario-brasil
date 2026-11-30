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
pub type TSerie = std::string::String;
pub type TServ = std::string::String;
pub type TStat = std::string::String;
pub type TString = std::string::String;
pub type TUFSemEX = std::string::String;
pub type TUF = std::string::String;
pub type TVerAplic = std::string::String;
pub type Tano = std::string::String;
pub type TtipoUnidCarga = std::string::String;
pub type TtipoUnidTransp = std::string::String;
pub type Base64Binary = std::string::String;
pub type String = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct AereoContentNatCarga {
    pub XDime: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CInfManu: std::vec::Vec<std::string::String>,
}
impl crate::XmlValue for AereoContentNatCarga {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XDime: crate::XmlValue::read_value(&_value["XDime"])?,
            CInfManu: crate::XmlValue::read_value(&_value["CInfManu"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XDime".to_owned(), crate::XmlValue::write_value(&self.XDime));
        fields.insert("CInfManu".to_owned(), crate::XmlValue::write_value(&self.CInfManu));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct AereoContentTarifa {
    pub CL: std::string::String,
    pub CTar: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VTar: TDec1302,
}
impl crate::XmlValue for AereoContentTarifa {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CL: crate::XmlValue::read_value(&_value["CL"])?,
            CTar: crate::XmlValue::read_value(&_value["CTar"])?,
            VTar: crate::XmlValue::read_value(&_value["VTar"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CL".to_owned(), crate::XmlValue::write_value(&self.CL));
        fields.insert("CTar".to_owned(), crate::XmlValue::write_value(&self.CTar));
        fields.insert("VTar".to_owned(), crate::XmlValue::write_value(&self.VTar));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct AereoContentPeriInfTotAP {
    pub QTotProd: TDec1104,
    pub UniAP: std::string::String,
}
impl crate::XmlValue for AereoContentPeriInfTotAP {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QTotProd: crate::XmlValue::read_value(&_value["QTotProd"])?,
            UniAP: crate::XmlValue::read_value(&_value["UniAP"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QTotProd".to_owned(), crate::XmlValue::write_value(&self.QTotProd));
        fields.insert("UniAP".to_owned(), crate::XmlValue::write_value(&self.UniAP));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct AereoContentPeri {
    pub NONU: std::string::String,
    pub QTotEmb: std::string::String,
    pub InfTotAP: AereoContentPeriInfTotAP,
}
impl crate::XmlValue for AereoContentPeri {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NONU: crate::XmlValue::read_value(&_value["NONU"])?,
            QTotEmb: crate::XmlValue::read_value(&_value["QTotEmb"])?,
            InfTotAP: crate::XmlValue::read_value(&_value["InfTotAP"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NONU".to_owned(), crate::XmlValue::write_value(&self.NONU));
        fields.insert("QTotEmb".to_owned(), crate::XmlValue::write_value(&self.QTotEmb));
        fields.insert("InfTotAP".to_owned(), crate::XmlValue::write_value(&self.InfTotAP));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct AereoContent {
    pub NMinu: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NOCA: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DPrevAereo: TData,
    pub NatCarga: AereoContentNatCarga,
    pub Tarifa: AereoContentTarifa,
    pub Peri: std::vec::Vec<AereoContentPeri>,
}
impl crate::XmlValue for AereoContent {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NMinu: crate::XmlValue::read_value(&_value["NMinu"])?,
            NOCA: crate::XmlValue::read_value(&_value["NOCA"])?,
            DPrevAereo: crate::XmlValue::read_value(&_value["DPrevAereo"])?,
            NatCarga: crate::XmlValue::read_value(&_value["NatCarga"])?,
            Tarifa: crate::XmlValue::read_value(&_value["Tarifa"])?,
            Peri: crate::XmlValue::read_value(&_value["Peri"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NMinu".to_owned(), crate::XmlValue::write_value(&self.NMinu));
        fields.insert("NOCA".to_owned(), crate::XmlValue::write_value(&self.NOCA));
        fields.insert("DPrevAereo".to_owned(), crate::XmlValue::write_value(&self.DPrevAereo));
        fields.insert("NatCarga".to_owned(), crate::XmlValue::write_value(&self.NatCarga));
        fields.insert("Tarifa".to_owned(), crate::XmlValue::write_value(&self.Tarifa));
        fields.insert("Peri".to_owned(), crate::XmlValue::write_value(&self.Peri));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct Aereo {
    pub XMLName: std::string::String,
    pub Content: AereoContent,
}
impl crate::XmlValue for Aereo {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"Aereo":[["XMLName","http://www.portalfiscal.inf.br/cte aereo","string",false],["Content","","AereoContent",false]],"AereoContent":[["NMinu","http://www.portalfiscal.inf.br/cte nMinu,omitempty","string",false],["NOCA","http://www.portalfiscal.inf.br/cte nOCA,omitempty","string",false],["DPrevAereo","http://www.portalfiscal.inf.br/cte dPrevAereo","TData",false],["NatCarga","http://www.portalfiscal.inf.br/cte natCarga","AereoContentNatCarga",false],["Tarifa","http://www.portalfiscal.inf.br/cte tarifa","AereoContentTarifa",false],["Peri","http://www.portalfiscal.inf.br/cte peri,omitempty","AereoContentPeri",true]],"AereoContentNatCarga":[["XDime","http://www.portalfiscal.inf.br/cte xDime,omitempty","string",false],["CInfManu","http://www.portalfiscal.inf.br/cte cInfManu,omitempty","string",true]],"AereoContentPeri":[["NONU","http://www.portalfiscal.inf.br/cte nONU","string",false],["QTotEmb","http://www.portalfiscal.inf.br/cte qTotEmb","string",false],["InfTotAP","http://www.portalfiscal.inf.br/cte infTotAP","AereoContentPeriInfTotAP",false]],"AereoContentPeriInfTotAP":[["QTotProd","http://www.portalfiscal.inf.br/cte qTotProd","TDec1104",false],["UniAP","http://www.portalfiscal.inf.br/cte uniAP","string",false]],"AereoContentTarifa":[["CL","http://www.portalfiscal.inf.br/cte CL","string",false],["CTar","http://www.portalfiscal.inf.br/cte cTar,omitempty","string",false],["VTar","http://www.portalfiscal.inf.br/cte vTar","TDec1302",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/cte Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/cte Exponent","Base64Binary",false]]}"##;
