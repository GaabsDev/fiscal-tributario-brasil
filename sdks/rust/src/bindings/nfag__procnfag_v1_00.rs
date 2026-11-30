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
pub struct TALCZFMCBS {
    pub PAliqEfetRegCBS: TDec030204RTC,
    pub VTribRegCBS: TDec1302RTC,
}
impl crate::XmlValue for TALCZFMCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PAliqEfetRegCBS: crate::XmlValue::read_value(&_value["PAliqEfetRegCBS"])?,
            VTribRegCBS: crate::XmlValue::read_value(&_value["VTribRegCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PAliqEfetRegCBS".to_owned(), crate::XmlValue::write_value(&self.PAliqEfetRegCBS));
        fields.insert("VTribRegCBS".to_owned(), crate::XmlValue::write_value(&self.VTribRegCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TALCZFMCBSNFe {
    pub TpALCZFMCBS: std::string::String,
    pub NProcSuframa: std::option::Option<std::boxed::Box<std::string::String>>,
    pub PAliqEfetRegCBS: TDec030204RTC,
    pub VTribRegCBS: TDec1302RTC,
}
impl crate::XmlValue for TALCZFMCBSNFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpALCZFMCBS: crate::XmlValue::read_value(&_value["TpALCZFMCBS"])?,
            NProcSuframa: crate::XmlValue::read_value(&_value["NProcSuframa"])?,
            PAliqEfetRegCBS: crate::XmlValue::read_value(&_value["PAliqEfetRegCBS"])?,
            VTribRegCBS: crate::XmlValue::read_value(&_value["VTribRegCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpALCZFMCBS".to_owned(), crate::XmlValue::write_value(&self.TpALCZFMCBS));
        fields.insert("NProcSuframa".to_owned(), crate::XmlValue::write_value(&self.NProcSuframa));
        fields.insert("PAliqEfetRegCBS".to_owned(), crate::XmlValue::write_value(&self.PAliqEfetRegCBS));
        fields.insert("VTribRegCBS".to_owned(), crate::XmlValue::write_value(&self.VTribRegCBS));
        serde_json::Value::Object(fields)
    }
}
pub type TAcessante = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TAjusteCompet {
    pub CompetApur: TCompetApur,
    pub VIBS: TDec1302RTC,
    pub VCBS: TDec1302RTC,
}
impl crate::XmlValue for TAjusteCompet {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CompetApur: crate::XmlValue::read_value(&_value["CompetApur"])?,
            VIBS: crate::XmlValue::read_value(&_value["VIBS"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CompetApur".to_owned(), crate::XmlValue::write_value(&self.CompetApur));
        fields.insert("VIBS".to_owned(), crate::XmlValue::write_value(&self.VIBS));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
pub type TAmb = std::string::String;
pub type TBand = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TCIBSGIBSUF {
    pub PIBSUF: TDec030204RTC,
    pub GDif: std::option::Option<std::boxed::Box<TDif>>,
    pub GDevTrib: std::option::Option<std::boxed::Box<TDevTrib>>,
    pub GRed: std::option::Option<std::boxed::Box<TRed>>,
    pub VIBSUF: TDec1302RTC,
}
impl crate::XmlValue for TCIBSGIBSUF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PIBSUF: crate::XmlValue::read_value(&_value["PIBSUF"])?,
            GDif: crate::XmlValue::read_value(&_value["GDif"])?,
            GDevTrib: crate::XmlValue::read_value(&_value["GDevTrib"])?,
            GRed: crate::XmlValue::read_value(&_value["GRed"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PIBSUF".to_owned(), crate::XmlValue::write_value(&self.PIBSUF));
        fields.insert("GDif".to_owned(), crate::XmlValue::write_value(&self.GDif));
        fields.insert("GDevTrib".to_owned(), crate::XmlValue::write_value(&self.GDevTrib));
        fields.insert("GRed".to_owned(), crate::XmlValue::write_value(&self.GRed));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCIBSGIBSMun {
    pub PIBSMun: TDec030204RTC,
    pub GDif: std::option::Option<std::boxed::Box<TDif>>,
    pub GDevTrib: std::option::Option<std::boxed::Box<TDevTrib>>,
    pub GRed: std::option::Option<std::boxed::Box<TRed>>,
    pub VIBSMun: TDec1302RTC,
}
impl crate::XmlValue for TCIBSGIBSMun {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PIBSMun: crate::XmlValue::read_value(&_value["PIBSMun"])?,
            GDif: crate::XmlValue::read_value(&_value["GDif"])?,
            GDevTrib: crate::XmlValue::read_value(&_value["GDevTrib"])?,
            GRed: crate::XmlValue::read_value(&_value["GRed"])?,
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PIBSMun".to_owned(), crate::XmlValue::write_value(&self.PIBSMun));
        fields.insert("GDif".to_owned(), crate::XmlValue::write_value(&self.GDif));
        fields.insert("GDevTrib".to_owned(), crate::XmlValue::write_value(&self.GDevTrib));
        fields.insert("GRed".to_owned(), crate::XmlValue::write_value(&self.GRed));
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCIBSGCBS {
    pub PCBS: TDec030204RTC,
    pub GDif: std::option::Option<std::boxed::Box<TDif>>,
    pub GDevTrib: std::option::Option<std::boxed::Box<TDevTrib>>,
    pub GRed: std::option::Option<std::boxed::Box<TRed>>,
    pub GALCZFMCBS: std::option::Option<std::boxed::Box<TALCZFMCBS>>,
    pub VCBS: TDec1302RTC,
}
impl crate::XmlValue for TCIBSGCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PCBS: crate::XmlValue::read_value(&_value["PCBS"])?,
            GDif: crate::XmlValue::read_value(&_value["GDif"])?,
            GDevTrib: crate::XmlValue::read_value(&_value["GDevTrib"])?,
            GRed: crate::XmlValue::read_value(&_value["GRed"])?,
            GALCZFMCBS: crate::XmlValue::read_value(&_value["GALCZFMCBS"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PCBS".to_owned(), crate::XmlValue::write_value(&self.PCBS));
        fields.insert("GDif".to_owned(), crate::XmlValue::write_value(&self.GDif));
        fields.insert("GDevTrib".to_owned(), crate::XmlValue::write_value(&self.GDevTrib));
        fields.insert("GRed".to_owned(), crate::XmlValue::write_value(&self.GRed));
        fields.insert("GALCZFMCBS".to_owned(), crate::XmlValue::write_value(&self.GALCZFMCBS));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCIBS {
    pub VBC: TDec1302RTC,
    pub GIBSUF: TCIBSGIBSUF,
    pub GIBSMun: TCIBSGIBSMun,
    pub VIBS: TDec1302RTC,
    pub GCBS: TCIBSGCBS,
    pub GTribRegular: std::option::Option<std::boxed::Box<TTribRegular>>,
    pub GTribCompraGov: std::option::Option<std::boxed::Box<TTribCompraGov>>,
}
impl crate::XmlValue for TCIBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            GIBSUF: crate::XmlValue::read_value(&_value["GIBSUF"])?,
            GIBSMun: crate::XmlValue::read_value(&_value["GIBSMun"])?,
            VIBS: crate::XmlValue::read_value(&_value["VIBS"])?,
            GCBS: crate::XmlValue::read_value(&_value["GCBS"])?,
            GTribRegular: crate::XmlValue::read_value(&_value["GTribRegular"])?,
            GTribCompraGov: crate::XmlValue::read_value(&_value["GTribCompraGov"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("GIBSUF".to_owned(), crate::XmlValue::write_value(&self.GIBSUF));
        fields.insert("GIBSMun".to_owned(), crate::XmlValue::write_value(&self.GIBSMun));
        fields.insert("VIBS".to_owned(), crate::XmlValue::write_value(&self.VIBS));
        fields.insert("GCBS".to_owned(), crate::XmlValue::write_value(&self.GCBS));
        fields.insert("GTribRegular".to_owned(), crate::XmlValue::write_value(&self.GTribRegular));
        fields.insert("GTribCompraGov".to_owned(), crate::XmlValue::write_value(&self.GTribCompraGov));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCIBSNFeGIBSUF {
    pub PIBSUF: TDec030204RTC,
    pub GDif: std::option::Option<std::boxed::Box<TDif>>,
    pub GDevTrib: std::option::Option<std::boxed::Box<TDevTrib>>,
    pub GRed: std::option::Option<std::boxed::Box<TRed>>,
    pub VIBSUF: TDec1302RTC,
}
impl crate::XmlValue for TCIBSNFeGIBSUF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PIBSUF: crate::XmlValue::read_value(&_value["PIBSUF"])?,
            GDif: crate::XmlValue::read_value(&_value["GDif"])?,
            GDevTrib: crate::XmlValue::read_value(&_value["GDevTrib"])?,
            GRed: crate::XmlValue::read_value(&_value["GRed"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PIBSUF".to_owned(), crate::XmlValue::write_value(&self.PIBSUF));
        fields.insert("GDif".to_owned(), crate::XmlValue::write_value(&self.GDif));
        fields.insert("GDevTrib".to_owned(), crate::XmlValue::write_value(&self.GDevTrib));
        fields.insert("GRed".to_owned(), crate::XmlValue::write_value(&self.GRed));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCIBSNFeGIBSMun {
    pub PIBSMun: TDec030204RTC,
    pub GDif: std::option::Option<std::boxed::Box<TDif>>,
    pub GDevTrib: std::option::Option<std::boxed::Box<TDevTrib>>,
    pub GRed: std::option::Option<std::boxed::Box<TRed>>,
    pub VIBSMun: TDec1302RTC,
}
impl crate::XmlValue for TCIBSNFeGIBSMun {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PIBSMun: crate::XmlValue::read_value(&_value["PIBSMun"])?,
            GDif: crate::XmlValue::read_value(&_value["GDif"])?,
            GDevTrib: crate::XmlValue::read_value(&_value["GDevTrib"])?,
            GRed: crate::XmlValue::read_value(&_value["GRed"])?,
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PIBSMun".to_owned(), crate::XmlValue::write_value(&self.PIBSMun));
        fields.insert("GDif".to_owned(), crate::XmlValue::write_value(&self.GDif));
        fields.insert("GDevTrib".to_owned(), crate::XmlValue::write_value(&self.GDevTrib));
        fields.insert("GRed".to_owned(), crate::XmlValue::write_value(&self.GRed));
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCIBSNFeGCBS {
    pub PCBS: TDec030204RTC,
    pub GDif: std::option::Option<std::boxed::Box<TDif>>,
    pub GDevTrib: std::option::Option<std::boxed::Box<TDevTrib>>,
    pub GRed: std::option::Option<std::boxed::Box<TRed>>,
    pub GALCZFMCBS: std::option::Option<std::boxed::Box<TALCZFMCBSNFe>>,
    pub VCBS: TDec1302RTC,
}
impl crate::XmlValue for TCIBSNFeGCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PCBS: crate::XmlValue::read_value(&_value["PCBS"])?,
            GDif: crate::XmlValue::read_value(&_value["GDif"])?,
            GDevTrib: crate::XmlValue::read_value(&_value["GDevTrib"])?,
            GRed: crate::XmlValue::read_value(&_value["GRed"])?,
            GALCZFMCBS: crate::XmlValue::read_value(&_value["GALCZFMCBS"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PCBS".to_owned(), crate::XmlValue::write_value(&self.PCBS));
        fields.insert("GDif".to_owned(), crate::XmlValue::write_value(&self.GDif));
        fields.insert("GDevTrib".to_owned(), crate::XmlValue::write_value(&self.GDevTrib));
        fields.insert("GRed".to_owned(), crate::XmlValue::write_value(&self.GRed));
        fields.insert("GALCZFMCBS".to_owned(), crate::XmlValue::write_value(&self.GALCZFMCBS));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCIBSNFe {
    pub VBC: TDec1302RTC,
    pub GIBSUF: TCIBSNFeGIBSUF,
    pub GIBSMun: TCIBSNFeGIBSMun,
    pub VIBS: TDec1302RTC,
    pub GCBS: TCIBSNFeGCBS,
    pub GTribRegular: std::option::Option<std::boxed::Box<TTribRegular>>,
    pub GTribCompraGov: std::option::Option<std::boxed::Box<TTribCompraGov>>,
}
impl crate::XmlValue for TCIBSNFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            GIBSUF: crate::XmlValue::read_value(&_value["GIBSUF"])?,
            GIBSMun: crate::XmlValue::read_value(&_value["GIBSMun"])?,
            VIBS: crate::XmlValue::read_value(&_value["VIBS"])?,
            GCBS: crate::XmlValue::read_value(&_value["GCBS"])?,
            GTribRegular: crate::XmlValue::read_value(&_value["GTribRegular"])?,
            GTribCompraGov: crate::XmlValue::read_value(&_value["GTribCompraGov"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("GIBSUF".to_owned(), crate::XmlValue::write_value(&self.GIBSUF));
        fields.insert("GIBSMun".to_owned(), crate::XmlValue::write_value(&self.GIBSMun));
        fields.insert("VIBS".to_owned(), crate::XmlValue::write_value(&self.VIBS));
        fields.insert("GCBS".to_owned(), crate::XmlValue::write_value(&self.GCBS));
        fields.insert("GTribRegular".to_owned(), crate::XmlValue::write_value(&self.GTribRegular));
        fields.insert("GTribCompraGov".to_owned(), crate::XmlValue::write_value(&self.GTribCompraGov));
        serde_json::Value::Object(fields)
    }
}
pub type TCOrgaoIBGE = std::string::String;
pub type TCST = std::string::String;
pub type TCategAG = std::string::String;
pub type TCFOP = std::string::String;
pub type TChDFe = std::string::String;
pub type TChDFeRTC = std::string::String;
pub type TClasse = std::string::String;
pub type TCNPJ = std::string::String;
pub type TCNPJBaseRTC = std::string::String;
pub type TCNPJOpc = std::string::String;
pub type TCNPJRTC = std::string::String;
pub type TCodMunIBGE = std::string::String;
pub type TCodUFIBGE = std::string::String;
pub type TCodUFIBGEEX = std::string::String;
pub type TCompFat = std::string::String;
pub type TCompet = std::string::String;
pub type TCompetApur = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TCompraGov {
    pub TpEnteGov: TEnteGov,
    pub PRedutor: TDec030204RTC,
    pub TpOperGov: TOperCompraGov,
    pub RefDFeAnt: std::vec::Vec<TChDFeRTC>,
}
impl crate::XmlValue for TCompraGov {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpEnteGov: crate::XmlValue::read_value(&_value["TpEnteGov"])?,
            PRedutor: crate::XmlValue::read_value(&_value["PRedutor"])?,
            TpOperGov: crate::XmlValue::read_value(&_value["TpOperGov"])?,
            RefDFeAnt: crate::XmlValue::read_value(&_value["RefDFeAnt"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpEnteGov".to_owned(), crate::XmlValue::write_value(&self.TpEnteGov));
        fields.insert("PRedutor".to_owned(), crate::XmlValue::write_value(&self.PRedutor));
        fields.insert("TpOperGov".to_owned(), crate::XmlValue::write_value(&self.TpOperGov));
        fields.insert("RefDFeAnt".to_owned(), crate::XmlValue::write_value(&self.RefDFeAnt));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCompraGovReduzido {
    pub TpEnteGov: TEnteGov,
    pub PRedutor: TDec030204RTC,
    pub TpOperGov: TOperCompraGov,
    pub RefDFeAnt: std::vec::Vec<TChDFeRTC>,
}
impl crate::XmlValue for TCompraGovReduzido {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpEnteGov: crate::XmlValue::read_value(&_value["TpEnteGov"])?,
            PRedutor: crate::XmlValue::read_value(&_value["PRedutor"])?,
            TpOperGov: crate::XmlValue::read_value(&_value["TpOperGov"])?,
            RefDFeAnt: crate::XmlValue::read_value(&_value["RefDFeAnt"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpEnteGov".to_owned(), crate::XmlValue::write_value(&self.TpEnteGov));
        fields.insert("PRedutor".to_owned(), crate::XmlValue::write_value(&self.PRedutor));
        fields.insert("TpOperGov".to_owned(), crate::XmlValue::write_value(&self.TpOperGov));
        fields.insert("RefDFeAnt".to_owned(), crate::XmlValue::write_value(&self.RefDFeAnt));
        serde_json::Value::Object(fields)
    }
}
pub type TCPF = std::string::String;
pub type TCPFVar = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TCredPres {
    pub PCredPres: TDec030204RTC,
    pub VCredPres: std::option::Option<std::boxed::Box<TDec1302RTC>>,
    pub VCredPresCondSus: std::option::Option<std::boxed::Box<TDec1302RTC>>,
}
impl crate::XmlValue for TCredPres {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PCredPres: crate::XmlValue::read_value(&_value["PCredPres"])?,
            VCredPres: crate::XmlValue::read_value(&_value["VCredPres"])?,
            VCredPresCondSus: crate::XmlValue::read_value(&_value["VCredPresCondSus"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PCredPres".to_owned(), crate::XmlValue::write_value(&self.PCredPres));
        fields.insert("VCredPres".to_owned(), crate::XmlValue::write_value(&self.VCredPres));
        fields.insert("VCredPresCondSus".to_owned(), crate::XmlValue::write_value(&self.VCredPresCondSus));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCredPresIBSZFM {
    pub CompetApur: TCompetApur,
    pub TpCredPresIBSZFM: TTpCredPresIBSZFM,
    pub VCredPresIBSZFM: TDec1302RTC,
}
impl crate::XmlValue for TCredPresIBSZFM {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CompetApur: crate::XmlValue::read_value(&_value["CompetApur"])?,
            TpCredPresIBSZFM: crate::XmlValue::read_value(&_value["TpCredPresIBSZFM"])?,
            VCredPresIBSZFM: crate::XmlValue::read_value(&_value["VCredPresIBSZFM"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CompetApur".to_owned(), crate::XmlValue::write_value(&self.CompetApur));
        fields.insert("TpCredPresIBSZFM".to_owned(), crate::XmlValue::write_value(&self.TpCredPresIBSZFM));
        fields.insert("VCredPresIBSZFM".to_owned(), crate::XmlValue::write_value(&self.VCredPresIBSZFM));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCredPresOper {
    pub VBCCredPres: TDec1302RTC,
    pub CCredPres: TcCredPres,
    pub GIBSCredPres: std::option::Option<std::boxed::Box<TCredPres>>,
    pub GCBSCredPres: std::option::Option<std::boxed::Box<TCredPres>>,
}
impl crate::XmlValue for TCredPresOper {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCCredPres: crate::XmlValue::read_value(&_value["VBCCredPres"])?,
            CCredPres: crate::XmlValue::read_value(&_value["CCredPres"])?,
            GIBSCredPres: crate::XmlValue::read_value(&_value["GIBSCredPres"])?,
            GCBSCredPres: crate::XmlValue::read_value(&_value["GCBSCredPres"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCCredPres".to_owned(), crate::XmlValue::write_value(&self.VBCCredPres));
        fields.insert("CCredPres".to_owned(), crate::XmlValue::write_value(&self.CCredPres));
        fields.insert("GIBSCredPres".to_owned(), crate::XmlValue::write_value(&self.GIBSCredPres));
        fields.insert("GCBSCredPres".to_owned(), crate::XmlValue::write_value(&self.GCBSCredPres));
        serde_json::Value::Object(fields)
    }
}
pub type TData = std::string::String;
pub type TDateTimeUTC = std::string::String;
pub type TDec1104RTC = std::string::String;
pub type TDec1302RTC = std::string::String;
pub type TDec0302 = std::string::String;
pub type TDec0302Opc = std::string::String;
pub type TDec03020303 = std::string::String;
pub type TDec030204RTC = std::string::String;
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
pub type TDec1104OpRTC = std::string::String;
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
pub type TDec13021310 = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TDevTrib {
    pub PDevTrib: std::option::Option<std::boxed::Box<TDec030204RTC>>,
    pub VDevTrib: TDec1302RTC,
}
impl crate::XmlValue for TDevTrib {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PDevTrib: crate::XmlValue::read_value(&_value["PDevTrib"])?,
            VDevTrib: crate::XmlValue::read_value(&_value["VDevTrib"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PDevTrib".to_owned(), crate::XmlValue::write_value(&self.PDevTrib));
        fields.insert("VDevTrib".to_owned(), crate::XmlValue::write_value(&self.VDevTrib));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDif {
    pub PDif: TDec030204RTC,
    pub VDif: TDec1302RTC,
}
impl crate::XmlValue for TDif {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PDif: crate::XmlValue::read_value(&_value["PDif"])?,
            VDif: crate::XmlValue::read_value(&_value["VDif"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PDif".to_owned(), crate::XmlValue::write_value(&self.PDif));
        fields.insert("VDif".to_owned(), crate::XmlValue::write_value(&self.VDif));
        serde_json::Value::Object(fields)
    }
}
pub type TDoc = std::string::String;
pub type TEmail = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TEmpresaSoft {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub XContato: std::string::String,
    pub Email: TEmail,
    pub Fone: std::string::String,
}
impl crate::XmlValue for TEmpresaSoft {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            XContato: crate::XmlValue::read_value(&_value["XContato"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("XContato".to_owned(), crate::XmlValue::write_value(&self.XContato));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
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
    pub CEP: std::string::String,
    pub UF: TUFSemEX,
    pub Fone: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Email: std::option::Option<std::boxed::Box<TEmail>>,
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
            CEP: crate::XmlValue::read_value(&_value["CEP"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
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
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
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
pub type TEnteGov = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TEstornoCred {
    pub VIBSEstCred: TDec1302RTC,
    pub VCBSEstCred: TDec1302RTC,
}
impl crate::XmlValue for TEstornoCred {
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
pub type TFaixa = std::string::String;
pub type TFase = std::string::String;
pub type TFatNFAg = std::string::String;
pub type TFinNFAg = std::string::String;
pub type TGrContrat = std::string::String;
pub type TGrMed = std::string::String;
pub type TGrMedAG = std::string::String;
pub type TGrpTensao = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TIBSCBSMonoTotGIBSGIBSUF {
    pub VDif: TDec1302RTC,
    pub VDevTrib: TDec1302RTC,
    pub VIBSUF: TDec1302RTC,
}
impl crate::XmlValue for TIBSCBSMonoTotGIBSGIBSUF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VDif: crate::XmlValue::read_value(&_value["VDif"])?,
            VDevTrib: crate::XmlValue::read_value(&_value["VDevTrib"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VDif".to_owned(), crate::XmlValue::write_value(&self.VDif));
        fields.insert("VDevTrib".to_owned(), crate::XmlValue::write_value(&self.VDevTrib));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TIBSCBSMonoTotGIBSGIBSMun {
    pub VDif: TDec1302RTC,
    pub VDevTrib: TDec1302RTC,
    pub VIBSMun: TDec1302RTC,
}
impl crate::XmlValue for TIBSCBSMonoTotGIBSGIBSMun {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VDif: crate::XmlValue::read_value(&_value["VDif"])?,
            VDevTrib: crate::XmlValue::read_value(&_value["VDevTrib"])?,
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VDif".to_owned(), crate::XmlValue::write_value(&self.VDif));
        fields.insert("VDevTrib".to_owned(), crate::XmlValue::write_value(&self.VDevTrib));
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TIBSCBSMonoTotGIBS {
    pub GIBSUF: TIBSCBSMonoTotGIBSGIBSUF,
    pub GIBSMun: TIBSCBSMonoTotGIBSGIBSMun,
    pub VIBS: TDec1302RTC,
    pub VCredPres: TDec1302RTC,
    pub VCredPresCondSus: TDec1302RTC,
}
impl crate::XmlValue for TIBSCBSMonoTotGIBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GIBSUF: crate::XmlValue::read_value(&_value["GIBSUF"])?,
            GIBSMun: crate::XmlValue::read_value(&_value["GIBSMun"])?,
            VIBS: crate::XmlValue::read_value(&_value["VIBS"])?,
            VCredPres: crate::XmlValue::read_value(&_value["VCredPres"])?,
            VCredPresCondSus: crate::XmlValue::read_value(&_value["VCredPresCondSus"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GIBSUF".to_owned(), crate::XmlValue::write_value(&self.GIBSUF));
        fields.insert("GIBSMun".to_owned(), crate::XmlValue::write_value(&self.GIBSMun));
        fields.insert("VIBS".to_owned(), crate::XmlValue::write_value(&self.VIBS));
        fields.insert("VCredPres".to_owned(), crate::XmlValue::write_value(&self.VCredPres));
        fields.insert("VCredPresCondSus".to_owned(), crate::XmlValue::write_value(&self.VCredPresCondSus));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TIBSCBSMonoTotGCBS {
    pub VDif: TDec1302RTC,
    pub VDevTrib: TDec1302RTC,
    pub VCBS: TDec1302RTC,
    pub VCredPres: TDec1302RTC,
    pub VCredPresCondSus: TDec1302RTC,
}
impl crate::XmlValue for TIBSCBSMonoTotGCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VDif: crate::XmlValue::read_value(&_value["VDif"])?,
            VDevTrib: crate::XmlValue::read_value(&_value["VDevTrib"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
            VCredPres: crate::XmlValue::read_value(&_value["VCredPres"])?,
            VCredPresCondSus: crate::XmlValue::read_value(&_value["VCredPresCondSus"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VDif".to_owned(), crate::XmlValue::write_value(&self.VDif));
        fields.insert("VDevTrib".to_owned(), crate::XmlValue::write_value(&self.VDevTrib));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        fields.insert("VCredPres".to_owned(), crate::XmlValue::write_value(&self.VCredPres));
        fields.insert("VCredPresCondSus".to_owned(), crate::XmlValue::write_value(&self.VCredPresCondSus));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TIBSCBSMonoTotGMono {
    pub VIBSMono: TDec1302RTC,
    pub VCBSMono: TDec1302RTC,
    pub VIBSMonoReten: TDec1302RTC,
    pub VCBSMonoReten: TDec1302RTC,
    pub VIBSMonoRet: TDec1302RTC,
    pub VCBSMonoRet: TDec1302RTC,
}
impl crate::XmlValue for TIBSCBSMonoTotGMono {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VIBSMono: crate::XmlValue::read_value(&_value["VIBSMono"])?,
            VCBSMono: crate::XmlValue::read_value(&_value["VCBSMono"])?,
            VIBSMonoReten: crate::XmlValue::read_value(&_value["VIBSMonoReten"])?,
            VCBSMonoReten: crate::XmlValue::read_value(&_value["VCBSMonoReten"])?,
            VIBSMonoRet: crate::XmlValue::read_value(&_value["VIBSMonoRet"])?,
            VCBSMonoRet: crate::XmlValue::read_value(&_value["VCBSMonoRet"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VIBSMono".to_owned(), crate::XmlValue::write_value(&self.VIBSMono));
        fields.insert("VCBSMono".to_owned(), crate::XmlValue::write_value(&self.VCBSMono));
        fields.insert("VIBSMonoReten".to_owned(), crate::XmlValue::write_value(&self.VIBSMonoReten));
        fields.insert("VCBSMonoReten".to_owned(), crate::XmlValue::write_value(&self.VCBSMonoReten));
        fields.insert("VIBSMonoRet".to_owned(), crate::XmlValue::write_value(&self.VIBSMonoRet));
        fields.insert("VCBSMonoRet".to_owned(), crate::XmlValue::write_value(&self.VCBSMonoRet));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TIBSCBSMonoTotGEstornoCred {
    pub VIBSEstCred: TDec1302RTC,
    pub VCBSEstCred: TDec1302RTC,
}
impl crate::XmlValue for TIBSCBSMonoTotGEstornoCred {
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
pub struct TIBSCBSMonoTot {
    pub VBCIBSCBS: TDec1302RTC,
    pub GIBS: std::option::Option<std::boxed::Box<TIBSCBSMonoTotGIBS>>,
    pub GCBS: std::option::Option<std::boxed::Box<TIBSCBSMonoTotGCBS>>,
    pub GMono: std::option::Option<std::boxed::Box<TIBSCBSMonoTotGMono>>,
    pub GEstornoCred: std::option::Option<std::boxed::Box<TIBSCBSMonoTotGEstornoCred>>,
}
impl crate::XmlValue for TIBSCBSMonoTot {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCIBSCBS: crate::XmlValue::read_value(&_value["VBCIBSCBS"])?,
            GIBS: crate::XmlValue::read_value(&_value["GIBS"])?,
            GCBS: crate::XmlValue::read_value(&_value["GCBS"])?,
            GMono: crate::XmlValue::read_value(&_value["GMono"])?,
            GEstornoCred: crate::XmlValue::read_value(&_value["GEstornoCred"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCIBSCBS".to_owned(), crate::XmlValue::write_value(&self.VBCIBSCBS));
        fields.insert("GIBS".to_owned(), crate::XmlValue::write_value(&self.GIBS));
        fields.insert("GCBS".to_owned(), crate::XmlValue::write_value(&self.GCBS));
        fields.insert("GMono".to_owned(), crate::XmlValue::write_value(&self.GMono));
        fields.insert("GEstornoCred".to_owned(), crate::XmlValue::write_value(&self.GEstornoCred));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TIBSCBSTotGIBSGIBSUF {
    pub VDif: TDec1302RTC,
    pub VDevTrib: TDec1302RTC,
    pub VIBSUF: TDec1302RTC,
}
impl crate::XmlValue for TIBSCBSTotGIBSGIBSUF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VDif: crate::XmlValue::read_value(&_value["VDif"])?,
            VDevTrib: crate::XmlValue::read_value(&_value["VDevTrib"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VDif".to_owned(), crate::XmlValue::write_value(&self.VDif));
        fields.insert("VDevTrib".to_owned(), crate::XmlValue::write_value(&self.VDevTrib));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TIBSCBSTotGIBSGIBSMun {
    pub VDif: TDec1302RTC,
    pub VDevTrib: TDec1302RTC,
    pub VIBSMun: TDec1302RTC,
}
impl crate::XmlValue for TIBSCBSTotGIBSGIBSMun {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VDif: crate::XmlValue::read_value(&_value["VDif"])?,
            VDevTrib: crate::XmlValue::read_value(&_value["VDevTrib"])?,
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VDif".to_owned(), crate::XmlValue::write_value(&self.VDif));
        fields.insert("VDevTrib".to_owned(), crate::XmlValue::write_value(&self.VDevTrib));
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TIBSCBSTotGIBS {
    pub GIBSUF: TIBSCBSTotGIBSGIBSUF,
    pub GIBSMun: TIBSCBSTotGIBSGIBSMun,
    pub VIBS: TDec1302RTC,
}
impl crate::XmlValue for TIBSCBSTotGIBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GIBSUF: crate::XmlValue::read_value(&_value["GIBSUF"])?,
            GIBSMun: crate::XmlValue::read_value(&_value["GIBSMun"])?,
            VIBS: crate::XmlValue::read_value(&_value["VIBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GIBSUF".to_owned(), crate::XmlValue::write_value(&self.GIBSUF));
        fields.insert("GIBSMun".to_owned(), crate::XmlValue::write_value(&self.GIBSMun));
        fields.insert("VIBS".to_owned(), crate::XmlValue::write_value(&self.VIBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TIBSCBSTotGCBS {
    pub VDif: TDec1302RTC,
    pub VDevTrib: TDec1302RTC,
    pub VCBS: TDec1302RTC,
}
impl crate::XmlValue for TIBSCBSTotGCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VDif: crate::XmlValue::read_value(&_value["VDif"])?,
            VDevTrib: crate::XmlValue::read_value(&_value["VDevTrib"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VDif".to_owned(), crate::XmlValue::write_value(&self.VDif));
        fields.insert("VDevTrib".to_owned(), crate::XmlValue::write_value(&self.VDevTrib));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TIBSCBSTotGEstornoCred {
    pub VIBSEstCred: TDec1302RTC,
    pub VCBSEstCred: TDec1302RTC,
}
impl crate::XmlValue for TIBSCBSTotGEstornoCred {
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
pub struct TIBSCBSTot {
    pub VBCIBSCBS: TDec1302RTC,
    pub GIBS: TIBSCBSTotGIBS,
    pub GCBS: TIBSCBSTotGCBS,
    pub GEstornoCred: std::option::Option<std::boxed::Box<TIBSCBSTotGEstornoCred>>,
}
impl crate::XmlValue for TIBSCBSTot {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCIBSCBS: crate::XmlValue::read_value(&_value["VBCIBSCBS"])?,
            GIBS: crate::XmlValue::read_value(&_value["GIBS"])?,
            GCBS: crate::XmlValue::read_value(&_value["GCBS"])?,
            GEstornoCred: crate::XmlValue::read_value(&_value["GEstornoCred"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCIBSCBS".to_owned(), crate::XmlValue::write_value(&self.VBCIBSCBS));
        fields.insert("GIBS".to_owned(), crate::XmlValue::write_value(&self.GIBS));
        fields.insert("GCBS".to_owned(), crate::XmlValue::write_value(&self.GCBS));
        fields.insert("GEstornoCred".to_owned(), crate::XmlValue::write_value(&self.GEstornoCred));
        serde_json::Value::Object(fields)
    }
}
pub type TIPv4 = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TIS {
    pub CSTIS: TCST,
    pub CClassTribIS: TcClassTrib,
    pub VBCIS: std::option::Option<std::boxed::Box<TDec1302RTC>>,
    pub PIS: std::option::Option<std::boxed::Box<TDec030204RTC>>,
    pub AdRemIS: std::option::Option<std::boxed::Box<TDec030204RTC>>,
    pub UTrib: std::option::Option<std::boxed::Box<std::string::String>>,
    pub QTrib: std::option::Option<std::boxed::Box<TDec1104OpRTC>>,
    pub VIS: std::option::Option<std::boxed::Box<TDec1302RTC>>,
}
impl crate::XmlValue for TIS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CSTIS: crate::XmlValue::read_value(&_value["CSTIS"])?,
            CClassTribIS: crate::XmlValue::read_value(&_value["CClassTribIS"])?,
            VBCIS: crate::XmlValue::read_value(&_value["VBCIS"])?,
            PIS: crate::XmlValue::read_value(&_value["PIS"])?,
            AdRemIS: crate::XmlValue::read_value(&_value["AdRemIS"])?,
            UTrib: crate::XmlValue::read_value(&_value["UTrib"])?,
            QTrib: crate::XmlValue::read_value(&_value["QTrib"])?,
            VIS: crate::XmlValue::read_value(&_value["VIS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CSTIS".to_owned(), crate::XmlValue::write_value(&self.CSTIS));
        fields.insert("CClassTribIS".to_owned(), crate::XmlValue::write_value(&self.CClassTribIS));
        fields.insert("VBCIS".to_owned(), crate::XmlValue::write_value(&self.VBCIS));
        fields.insert("PIS".to_owned(), crate::XmlValue::write_value(&self.PIS));
        fields.insert("AdRemIS".to_owned(), crate::XmlValue::write_value(&self.AdRemIS));
        fields.insert("UTrib".to_owned(), crate::XmlValue::write_value(&self.UTrib));
        fields.insert("QTrib".to_owned(), crate::XmlValue::write_value(&self.QTrib));
        fields.insert("VIS".to_owned(), crate::XmlValue::write_value(&self.VIS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TISTot {
    pub VIS: TDec1302RTC,
}
impl crate::XmlValue for TISTot {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VIS: crate::XmlValue::read_value(&_value["VIS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VIS".to_owned(), crate::XmlValue::write_value(&self.VIS));
        serde_json::Value::Object(fields)
    }
}
pub type TIe = std::string::String;
pub type TIeDest = std::string::String;
pub type TIndDoacao = std::string::String;
pub type TIndIEDest = std::string::String;
pub type TJust = std::string::String;
pub type TLatitude = std::string::String;
pub type TLigacao = std::string::String;
pub type TLongitude = std::string::String;
pub type TMed = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TMedidaAG {
    pub TpGrMed: std::string::String,
    pub NUnidConsumo: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VUnidConsumo: std::option::Option<std::boxed::Box<TDec13021304>>,
    pub UMed: TUMedItemAG,
    pub VMedAnt: TDec13021304,
    pub VMedAtu: TDec13021304,
    pub VConst: std::option::Option<std::boxed::Box<TDec13021306>>,
    pub VMed: TDec13021304,
}
impl crate::XmlValue for TMedidaAG {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpGrMed: crate::XmlValue::read_value(&_value["TpGrMed"])?,
            NUnidConsumo: crate::XmlValue::read_value(&_value["NUnidConsumo"])?,
            VUnidConsumo: crate::XmlValue::read_value(&_value["VUnidConsumo"])?,
            UMed: crate::XmlValue::read_value(&_value["UMed"])?,
            VMedAnt: crate::XmlValue::read_value(&_value["VMedAnt"])?,
            VMedAtu: crate::XmlValue::read_value(&_value["VMedAtu"])?,
            VConst: crate::XmlValue::read_value(&_value["VConst"])?,
            VMed: crate::XmlValue::read_value(&_value["VMed"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpGrMed".to_owned(), crate::XmlValue::write_value(&self.TpGrMed));
        fields.insert("NUnidConsumo".to_owned(), crate::XmlValue::write_value(&self.NUnidConsumo));
        fields.insert("VUnidConsumo".to_owned(), crate::XmlValue::write_value(&self.VUnidConsumo));
        fields.insert("UMed".to_owned(), crate::XmlValue::write_value(&self.UMed));
        fields.insert("VMedAnt".to_owned(), crate::XmlValue::write_value(&self.VMedAnt));
        fields.insert("VMedAtu".to_owned(), crate::XmlValue::write_value(&self.VMedAtu));
        fields.insert("VConst".to_owned(), crate::XmlValue::write_value(&self.VConst));
        fields.insert("VMed".to_owned(), crate::XmlValue::write_value(&self.VMed));
        serde_json::Value::Object(fields)
    }
}
pub type TModNFAg = std::string::String;
pub type TModTar = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGMonoPadrao {
    pub QBCMono: TDec1104RTC,
    pub AdRemIBS: TDec030204RTC,
    pub AdRemCBS: TDec030204RTC,
    pub VIBSMono: TDec1302RTC,
    pub VCBSMono: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGMonoPadrao {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QBCMono: crate::XmlValue::read_value(&_value["QBCMono"])?,
            AdRemIBS: crate::XmlValue::read_value(&_value["AdRemIBS"])?,
            AdRemCBS: crate::XmlValue::read_value(&_value["AdRemCBS"])?,
            VIBSMono: crate::XmlValue::read_value(&_value["VIBSMono"])?,
            VCBSMono: crate::XmlValue::read_value(&_value["VCBSMono"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QBCMono".to_owned(), crate::XmlValue::write_value(&self.QBCMono));
        fields.insert("AdRemIBS".to_owned(), crate::XmlValue::write_value(&self.AdRemIBS));
        fields.insert("AdRemCBS".to_owned(), crate::XmlValue::write_value(&self.AdRemCBS));
        fields.insert("VIBSMono".to_owned(), crate::XmlValue::write_value(&self.VIBSMono));
        fields.insert("VCBSMono".to_owned(), crate::XmlValue::write_value(&self.VCBSMono));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGMonoReten {
    pub QBCMonoReten: TDec1104RTC,
    pub AdRemIBSReten: TDec030204RTC,
    pub VIBSMonoReten: TDec1302RTC,
    pub AdRemCBSReten: TDec030204RTC,
    pub VCBSMonoReten: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGMonoReten {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QBCMonoReten: crate::XmlValue::read_value(&_value["QBCMonoReten"])?,
            AdRemIBSReten: crate::XmlValue::read_value(&_value["AdRemIBSReten"])?,
            VIBSMonoReten: crate::XmlValue::read_value(&_value["VIBSMonoReten"])?,
            AdRemCBSReten: crate::XmlValue::read_value(&_value["AdRemCBSReten"])?,
            VCBSMonoReten: crate::XmlValue::read_value(&_value["VCBSMonoReten"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QBCMonoReten".to_owned(), crate::XmlValue::write_value(&self.QBCMonoReten));
        fields.insert("AdRemIBSReten".to_owned(), crate::XmlValue::write_value(&self.AdRemIBSReten));
        fields.insert("VIBSMonoReten".to_owned(), crate::XmlValue::write_value(&self.VIBSMonoReten));
        fields.insert("AdRemCBSReten".to_owned(), crate::XmlValue::write_value(&self.AdRemCBSReten));
        fields.insert("VCBSMonoReten".to_owned(), crate::XmlValue::write_value(&self.VCBSMonoReten));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGMonoRet {
    pub QBCMonoRet: TDec1104RTC,
    pub AdRemIBSRet: TDec030204RTC,
    pub VIBSMonoRet: TDec1302RTC,
    pub AdRemCBSRet: TDec030204RTC,
    pub VCBSMonoRet: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGMonoRet {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QBCMonoRet: crate::XmlValue::read_value(&_value["QBCMonoRet"])?,
            AdRemIBSRet: crate::XmlValue::read_value(&_value["AdRemIBSRet"])?,
            VIBSMonoRet: crate::XmlValue::read_value(&_value["VIBSMonoRet"])?,
            AdRemCBSRet: crate::XmlValue::read_value(&_value["AdRemCBSRet"])?,
            VCBSMonoRet: crate::XmlValue::read_value(&_value["VCBSMonoRet"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QBCMonoRet".to_owned(), crate::XmlValue::write_value(&self.QBCMonoRet));
        fields.insert("AdRemIBSRet".to_owned(), crate::XmlValue::write_value(&self.AdRemIBSRet));
        fields.insert("VIBSMonoRet".to_owned(), crate::XmlValue::write_value(&self.VIBSMonoRet));
        fields.insert("AdRemCBSRet".to_owned(), crate::XmlValue::write_value(&self.AdRemCBSRet));
        fields.insert("VCBSMonoRet".to_owned(), crate::XmlValue::write_value(&self.VCBSMonoRet));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGMonoDif {
    pub PDifIBS: TDec030204RTC,
    pub VIBSMonoDif: TDec1302RTC,
    pub PDifCBS: TDec030204RTC,
    pub VCBSMonoDif: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGMonoDif {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PDifIBS: crate::XmlValue::read_value(&_value["PDifIBS"])?,
            VIBSMonoDif: crate::XmlValue::read_value(&_value["VIBSMonoDif"])?,
            PDifCBS: crate::XmlValue::read_value(&_value["PDifCBS"])?,
            VCBSMonoDif: crate::XmlValue::read_value(&_value["VCBSMonoDif"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PDifIBS".to_owned(), crate::XmlValue::write_value(&self.PDifIBS));
        fields.insert("VIBSMonoDif".to_owned(), crate::XmlValue::write_value(&self.VIBSMonoDif));
        fields.insert("PDifCBS".to_owned(), crate::XmlValue::write_value(&self.PDifCBS));
        fields.insert("VCBSMonoDif".to_owned(), crate::XmlValue::write_value(&self.VCBSMonoDif));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasia {
    pub GMonoPadrao: std::option::Option<std::boxed::Box<TMonofasiaGMonoPadrao>>,
    pub GMonoReten: std::option::Option<std::boxed::Box<TMonofasiaGMonoReten>>,
    pub GMonoRet: std::option::Option<std::boxed::Box<TMonofasiaGMonoRet>>,
    pub GMonoDif: std::option::Option<std::boxed::Box<TMonofasiaGMonoDif>>,
    pub VTotIBSMonoItem: TDec1302RTC,
    pub VTotCBSMonoItem: TDec1302RTC,
}
impl crate::XmlValue for TMonofasia {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GMonoPadrao: crate::XmlValue::read_value(&_value["GMonoPadrao"])?,
            GMonoReten: crate::XmlValue::read_value(&_value["GMonoReten"])?,
            GMonoRet: crate::XmlValue::read_value(&_value["GMonoRet"])?,
            GMonoDif: crate::XmlValue::read_value(&_value["GMonoDif"])?,
            VTotIBSMonoItem: crate::XmlValue::read_value(&_value["VTotIBSMonoItem"])?,
            VTotCBSMonoItem: crate::XmlValue::read_value(&_value["VTotCBSMonoItem"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GMonoPadrao".to_owned(), crate::XmlValue::write_value(&self.GMonoPadrao));
        fields.insert("GMonoReten".to_owned(), crate::XmlValue::write_value(&self.GMonoReten));
        fields.insert("GMonoRet".to_owned(), crate::XmlValue::write_value(&self.GMonoRet));
        fields.insert("GMonoDif".to_owned(), crate::XmlValue::write_value(&self.GMonoDif));
        fields.insert("VTotIBSMonoItem".to_owned(), crate::XmlValue::write_value(&self.VTotIBSMonoItem));
        fields.insert("VTotCBSMonoItem".to_owned(), crate::XmlValue::write_value(&self.VTotCBSMonoItem));
        serde_json::Value::Object(fields)
    }
}
pub type TMotNaoLeitura = std::string::String;
pub type TMotSubAG = std::string::String;
pub type TMotivo = std::string::String;
pub type TNF = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgIde {
    pub CUF: TCodUFIBGE,
    pub TpAmb: TAmb,
    pub Mod: TModNFAg,
    pub Serie: TSerie,
    pub NNF: TNF,
    pub CNF: std::string::String,
    pub CDV: std::string::String,
    pub DhEmi: TDateTimeUTC,
    pub TpEmis: TtpEmis,
    pub NSiteAutoriz: std::string::String,
    pub CMunFG: TCodMunIBGE,
    pub FinNFAg: TFinNFAg,
    pub TpFat: TFatNFAg,
    pub VerProc: std::string::String,
    pub DhCont: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub XJust: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GCompraGov: std::option::Option<std::boxed::Box<TCompraGovReduzido>>,
    pub TpPagAnt: std::option::Option<std::boxed::Box<TPagAnt>>,
}
impl crate::XmlValue for TNFAgInfNFAgIde {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            Mod: crate::XmlValue::read_value(&_value["Mod"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NNF: crate::XmlValue::read_value(&_value["NNF"])?,
            CNF: crate::XmlValue::read_value(&_value["CNF"])?,
            CDV: crate::XmlValue::read_value(&_value["CDV"])?,
            DhEmi: crate::XmlValue::read_value(&_value["DhEmi"])?,
            TpEmis: crate::XmlValue::read_value(&_value["TpEmis"])?,
            NSiteAutoriz: crate::XmlValue::read_value(&_value["NSiteAutoriz"])?,
            CMunFG: crate::XmlValue::read_value(&_value["CMunFG"])?,
            FinNFAg: crate::XmlValue::read_value(&_value["FinNFAg"])?,
            TpFat: crate::XmlValue::read_value(&_value["TpFat"])?,
            VerProc: crate::XmlValue::read_value(&_value["VerProc"])?,
            DhCont: crate::XmlValue::read_value(&_value["DhCont"])?,
            XJust: crate::XmlValue::read_value(&_value["XJust"])?,
            GCompraGov: crate::XmlValue::read_value(&_value["GCompraGov"])?,
            TpPagAnt: crate::XmlValue::read_value(&_value["TpPagAnt"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CUF".to_owned(), crate::XmlValue::write_value(&self.CUF));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("Mod".to_owned(), crate::XmlValue::write_value(&self.Mod));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NNF".to_owned(), crate::XmlValue::write_value(&self.NNF));
        fields.insert("CNF".to_owned(), crate::XmlValue::write_value(&self.CNF));
        fields.insert("CDV".to_owned(), crate::XmlValue::write_value(&self.CDV));
        fields.insert("DhEmi".to_owned(), crate::XmlValue::write_value(&self.DhEmi));
        fields.insert("TpEmis".to_owned(), crate::XmlValue::write_value(&self.TpEmis));
        fields.insert("NSiteAutoriz".to_owned(), crate::XmlValue::write_value(&self.NSiteAutoriz));
        fields.insert("CMunFG".to_owned(), crate::XmlValue::write_value(&self.CMunFG));
        fields.insert("FinNFAg".to_owned(), crate::XmlValue::write_value(&self.FinNFAg));
        fields.insert("TpFat".to_owned(), crate::XmlValue::write_value(&self.TpFat));
        fields.insert("VerProc".to_owned(), crate::XmlValue::write_value(&self.VerProc));
        fields.insert("DhCont".to_owned(), crate::XmlValue::write_value(&self.DhCont));
        fields.insert("XJust".to_owned(), crate::XmlValue::write_value(&self.XJust));
        fields.insert("GCompraGov".to_owned(), crate::XmlValue::write_value(&self.GCompraGov));
        fields.insert("TpPagAnt".to_owned(), crate::XmlValue::write_value(&self.TpPagAnt));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgEmit {
    pub CNPJ: TCNPJ,
    pub IE: std::option::Option<std::boxed::Box<TIe>>,
    pub XNome: std::string::String,
    pub XFant: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderEmit: TEndeEmi,
    pub ISUFEmit: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFAgInfNFAgEmit {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            XFant: crate::XmlValue::read_value(&_value["XFant"])?,
            EnderEmit: crate::XmlValue::read_value(&_value["EnderEmit"])?,
            ISUFEmit: crate::XmlValue::read_value(&_value["ISUFEmit"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("XFant".to_owned(), crate::XmlValue::write_value(&self.XFant));
        fields.insert("EnderEmit".to_owned(), crate::XmlValue::write_value(&self.EnderEmit));
        fields.insert("ISUFEmit".to_owned(), crate::XmlValue::write_value(&self.ISUFEmit));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgDest {
    pub XNome: std::string::String,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IDOutros: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IE: std::option::Option<std::boxed::Box<TIeDest>>,
    pub IM: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CNIS: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NB: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNomeAdicional: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderDest: TEndeEmi,
}
impl crate::XmlValue for TNFAgInfNFAgDest {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IDOutros: crate::XmlValue::read_value(&_value["IDOutros"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            IM: crate::XmlValue::read_value(&_value["IM"])?,
            CNIS: crate::XmlValue::read_value(&_value["CNIS"])?,
            NB: crate::XmlValue::read_value(&_value["NB"])?,
            XNomeAdicional: crate::XmlValue::read_value(&_value["XNomeAdicional"])?,
            EnderDest: crate::XmlValue::read_value(&_value["EnderDest"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IDOutros".to_owned(), crate::XmlValue::write_value(&self.IDOutros));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("IM".to_owned(), crate::XmlValue::write_value(&self.IM));
        fields.insert("CNIS".to_owned(), crate::XmlValue::write_value(&self.CNIS));
        fields.insert("NB".to_owned(), crate::XmlValue::write_value(&self.NB));
        fields.insert("XNomeAdicional".to_owned(), crate::XmlValue::write_value(&self.XNomeAdicional));
        fields.insert("EnderDest".to_owned(), crate::XmlValue::write_value(&self.EnderDest));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgLigacao {
    pub IDLigacao: std::string::String,
    pub IDCodCliente: std::option::Option<std::boxed::Box<std::string::String>>,
    pub TpLigacao: TLigacao,
    pub LatGPS: TLatitude,
    pub LongGPS: TLongitude,
    pub CodRoteiroLeitura: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFAgInfNFAgLigacao {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IDLigacao: crate::XmlValue::read_value(&_value["IDLigacao"])?,
            IDCodCliente: crate::XmlValue::read_value(&_value["IDCodCliente"])?,
            TpLigacao: crate::XmlValue::read_value(&_value["TpLigacao"])?,
            LatGPS: crate::XmlValue::read_value(&_value["LatGPS"])?,
            LongGPS: crate::XmlValue::read_value(&_value["LongGPS"])?,
            CodRoteiroLeitura: crate::XmlValue::read_value(&_value["CodRoteiroLeitura"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IDLigacao".to_owned(), crate::XmlValue::write_value(&self.IDLigacao));
        fields.insert("IDCodCliente".to_owned(), crate::XmlValue::write_value(&self.IDCodCliente));
        fields.insert("TpLigacao".to_owned(), crate::XmlValue::write_value(&self.TpLigacao));
        fields.insert("LatGPS".to_owned(), crate::XmlValue::write_value(&self.LatGPS));
        fields.insert("LongGPS".to_owned(), crate::XmlValue::write_value(&self.LongGPS));
        fields.insert("CodRoteiroLeitura".to_owned(), crate::XmlValue::write_value(&self.CodRoteiroLeitura));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgGSub {
    pub ChNFAg: TChDFe,
    pub MotSub: TMotSubAG,
}
impl crate::XmlValue for TNFAgInfNFAgGSub {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChNFAg: crate::XmlValue::read_value(&_value["ChNFAg"])?,
            MotSub: crate::XmlValue::read_value(&_value["MotSub"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChNFAg".to_owned(), crate::XmlValue::write_value(&self.ChNFAg));
        fields.insert("MotSub".to_owned(), crate::XmlValue::write_value(&self.MotSub));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgGMed {
    pub NMed: std::string::String,
    pub IDMedidor: std::string::String,
    pub DMedAnt: TData,
    pub DMedAtu: TData,
}
impl crate::XmlValue for TNFAgInfNFAgGMed {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NMed: crate::XmlValue::read_value(&_value["NMed"])?,
            IDMedidor: crate::XmlValue::read_value(&_value["IDMedidor"])?,
            DMedAnt: crate::XmlValue::read_value(&_value["DMedAnt"])?,
            DMedAtu: crate::XmlValue::read_value(&_value["DMedAtu"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NMed".to_owned(), crate::XmlValue::write_value(&self.NMed));
        fields.insert("IDMedidor".to_owned(), crate::XmlValue::write_value(&self.IDMedidor));
        fields.insert("DMedAnt".to_owned(), crate::XmlValue::write_value(&self.DMedAnt));
        fields.insert("DMedAtu".to_owned(), crate::XmlValue::write_value(&self.DMedAtu));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgGFatConjunto {
    pub ChNFAgFat: TChDFe,
}
impl crate::XmlValue for TNFAgInfNFAgGFatConjunto {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChNFAgFat: crate::XmlValue::read_value(&_value["ChNFAgFat"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChNFAgFat".to_owned(), crate::XmlValue::write_value(&self.ChNFAgFat));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgDetGTarif {
    pub DIniTarif: TData,
    pub DFimTarif: std::option::Option<std::boxed::Box<TData>>,
    pub NAto: std::string::String,
    pub AnoAto: std::string::String,
    pub TpFaixaCons: std::option::Option<std::boxed::Box<TFaixa>>,
}
impl crate::XmlValue for TNFAgInfNFAgDetGTarif {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            DIniTarif: crate::XmlValue::read_value(&_value["DIniTarif"])?,
            DFimTarif: crate::XmlValue::read_value(&_value["DFimTarif"])?,
            NAto: crate::XmlValue::read_value(&_value["NAto"])?,
            AnoAto: crate::XmlValue::read_value(&_value["AnoAto"])?,
            TpFaixaCons: crate::XmlValue::read_value(&_value["TpFaixaCons"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("DIniTarif".to_owned(), crate::XmlValue::write_value(&self.DIniTarif));
        fields.insert("DFimTarif".to_owned(), crate::XmlValue::write_value(&self.DFimTarif));
        fields.insert("NAto".to_owned(), crate::XmlValue::write_value(&self.NAto));
        fields.insert("AnoAto".to_owned(), crate::XmlValue::write_value(&self.AnoAto));
        fields.insert("TpFaixaCons".to_owned(), crate::XmlValue::write_value(&self.TpFaixaCons));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgDetProdGMedicao {
    pub NMed: std::string::String,
    pub GMedida: std::option::Option<std::boxed::Box<TMedidaAG>>,
    pub TpMotNaoLeitura: std::option::Option<std::boxed::Box<TMotNaoLeitura>>,
}
impl crate::XmlValue for TNFAgInfNFAgDetProdGMedicao {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NMed: crate::XmlValue::read_value(&_value["NMed"])?,
            GMedida: crate::XmlValue::read_value(&_value["GMedida"])?,
            TpMotNaoLeitura: crate::XmlValue::read_value(&_value["TpMotNaoLeitura"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NMed".to_owned(), crate::XmlValue::write_value(&self.NMed));
        fields.insert("GMedida".to_owned(), crate::XmlValue::write_value(&self.GMedida));
        fields.insert("TpMotNaoLeitura".to_owned(), crate::XmlValue::write_value(&self.TpMotNaoLeitura));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgDetProdGPagAntecipado {
    pub ChDFePagAnt: TChDFe,
    pub NItemPagAnt: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFAgInfNFAgDetProdGPagAntecipado {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChDFePagAnt: crate::XmlValue::read_value(&_value["ChDFePagAnt"])?,
            NItemPagAnt: crate::XmlValue::read_value(&_value["NItemPagAnt"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChDFePagAnt".to_owned(), crate::XmlValue::write_value(&self.ChDFePagAnt));
        fields.insert("NItemPagAnt".to_owned(), crate::XmlValue::write_value(&self.NItemPagAnt));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgDetProd {
    pub IndOrigemQtd: TOrigemQtdAG,
    pub GMedicao: std::option::Option<std::boxed::Box<TNFAgInfNFAgDetProdGMedicao>>,
    pub CProd: std::string::String,
    pub XProd: std::string::String,
    pub CClass: std::string::String,
    pub TpCategoria: std::option::Option<std::boxed::Box<TCategAG>>,
    pub XCategoria: std::option::Option<std::boxed::Box<std::string::String>>,
    pub QEconomias: std::option::Option<std::boxed::Box<std::string::String>>,
    pub UMed: std::string::String,
    pub QFaturada: TDec11001104,
    pub VItem: TDec13021310,
    pub FatorPoluicao: std::option::Option<std::boxed::Box<TDec11001104>>,
    pub VProd: TDec13021310,
    pub VItemLiq: std::option::Option<std::boxed::Box<TDec13021310>>,
    pub VProdLiq: std::option::Option<std::boxed::Box<TDec13021310>>,
    pub IndDevolucao: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GPagAntecipado: std::option::Option<std::boxed::Box<TNFAgInfNFAgDetProdGPagAntecipado>>,
}
impl crate::XmlValue for TNFAgInfNFAgDetProd {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IndOrigemQtd: crate::XmlValue::read_value(&_value["IndOrigemQtd"])?,
            GMedicao: crate::XmlValue::read_value(&_value["GMedicao"])?,
            CProd: crate::XmlValue::read_value(&_value["CProd"])?,
            XProd: crate::XmlValue::read_value(&_value["XProd"])?,
            CClass: crate::XmlValue::read_value(&_value["CClass"])?,
            TpCategoria: crate::XmlValue::read_value(&_value["TpCategoria"])?,
            XCategoria: crate::XmlValue::read_value(&_value["XCategoria"])?,
            QEconomias: crate::XmlValue::read_value(&_value["QEconomias"])?,
            UMed: crate::XmlValue::read_value(&_value["UMed"])?,
            QFaturada: crate::XmlValue::read_value(&_value["QFaturada"])?,
            VItem: crate::XmlValue::read_value(&_value["VItem"])?,
            FatorPoluicao: crate::XmlValue::read_value(&_value["FatorPoluicao"])?,
            VProd: crate::XmlValue::read_value(&_value["VProd"])?,
            VItemLiq: crate::XmlValue::read_value(&_value["VItemLiq"])?,
            VProdLiq: crate::XmlValue::read_value(&_value["VProdLiq"])?,
            IndDevolucao: crate::XmlValue::read_value(&_value["IndDevolucao"])?,
            GPagAntecipado: crate::XmlValue::read_value(&_value["GPagAntecipado"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IndOrigemQtd".to_owned(), crate::XmlValue::write_value(&self.IndOrigemQtd));
        fields.insert("GMedicao".to_owned(), crate::XmlValue::write_value(&self.GMedicao));
        fields.insert("CProd".to_owned(), crate::XmlValue::write_value(&self.CProd));
        fields.insert("XProd".to_owned(), crate::XmlValue::write_value(&self.XProd));
        fields.insert("CClass".to_owned(), crate::XmlValue::write_value(&self.CClass));
        fields.insert("TpCategoria".to_owned(), crate::XmlValue::write_value(&self.TpCategoria));
        fields.insert("XCategoria".to_owned(), crate::XmlValue::write_value(&self.XCategoria));
        fields.insert("QEconomias".to_owned(), crate::XmlValue::write_value(&self.QEconomias));
        fields.insert("UMed".to_owned(), crate::XmlValue::write_value(&self.UMed));
        fields.insert("QFaturada".to_owned(), crate::XmlValue::write_value(&self.QFaturada));
        fields.insert("VItem".to_owned(), crate::XmlValue::write_value(&self.VItem));
        fields.insert("FatorPoluicao".to_owned(), crate::XmlValue::write_value(&self.FatorPoluicao));
        fields.insert("VProd".to_owned(), crate::XmlValue::write_value(&self.VProd));
        fields.insert("VItemLiq".to_owned(), crate::XmlValue::write_value(&self.VItemLiq));
        fields.insert("VProdLiq".to_owned(), crate::XmlValue::write_value(&self.VProdLiq));
        fields.insert("IndDevolucao".to_owned(), crate::XmlValue::write_value(&self.IndDevolucao));
        fields.insert("GPagAntecipado".to_owned(), crate::XmlValue::write_value(&self.GPagAntecipado));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgDetImpostoPIS {
    pub CST: std::string::String,
    pub VBC: TDec1302,
    pub PPIS: TDec0302a04,
    pub VPIS: TDec1302,
}
impl crate::XmlValue for TNFAgInfNFAgDetImpostoPIS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            PPIS: crate::XmlValue::read_value(&_value["PPIS"])?,
            VPIS: crate::XmlValue::read_value(&_value["VPIS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("PPIS".to_owned(), crate::XmlValue::write_value(&self.PPIS));
        fields.insert("VPIS".to_owned(), crate::XmlValue::write_value(&self.VPIS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgDetImpostoCOFINS {
    pub CST: std::string::String,
    pub VBC: TDec1302,
    pub PCOFINS: TDec0302a04,
    pub VCOFINS: TDec1302,
}
impl crate::XmlValue for TNFAgInfNFAgDetImpostoCOFINS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            PCOFINS: crate::XmlValue::read_value(&_value["PCOFINS"])?,
            VCOFINS: crate::XmlValue::read_value(&_value["VCOFINS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("PCOFINS".to_owned(), crate::XmlValue::write_value(&self.PCOFINS));
        fields.insert("VCOFINS".to_owned(), crate::XmlValue::write_value(&self.VCOFINS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgDetImpostoRetTrib {
    pub VRetPIS: TDec13021308,
    pub VRetCOFINS: TDec13021308,
    pub VRetCSLL: TDec13021308,
    pub VIRRF: TDec13021308,
}
impl crate::XmlValue for TNFAgInfNFAgDetImpostoRetTrib {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VRetPIS: crate::XmlValue::read_value(&_value["VRetPIS"])?,
            VRetCOFINS: crate::XmlValue::read_value(&_value["VRetCOFINS"])?,
            VRetCSLL: crate::XmlValue::read_value(&_value["VRetCSLL"])?,
            VIRRF: crate::XmlValue::read_value(&_value["VIRRF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VRetPIS".to_owned(), crate::XmlValue::write_value(&self.VRetPIS));
        fields.insert("VRetCOFINS".to_owned(), crate::XmlValue::write_value(&self.VRetCOFINS));
        fields.insert("VRetCSLL".to_owned(), crate::XmlValue::write_value(&self.VRetCSLL));
        fields.insert("VIRRF".to_owned(), crate::XmlValue::write_value(&self.VIRRF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgDetImpostoTFS {
    pub VBCTFS: TDec1302,
    pub PTFS: TDec0302a04,
    pub VTFS: TDec1302,
}
impl crate::XmlValue for TNFAgInfNFAgDetImpostoTFS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCTFS: crate::XmlValue::read_value(&_value["VBCTFS"])?,
            PTFS: crate::XmlValue::read_value(&_value["PTFS"])?,
            VTFS: crate::XmlValue::read_value(&_value["VTFS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCTFS".to_owned(), crate::XmlValue::write_value(&self.VBCTFS));
        fields.insert("PTFS".to_owned(), crate::XmlValue::write_value(&self.PTFS));
        fields.insert("VTFS".to_owned(), crate::XmlValue::write_value(&self.VTFS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgDetImpostoTFU {
    pub VBCTFU: TDec1302,
    pub PTFU: TDec0302a04,
    pub VTFU: TDec1302,
}
impl crate::XmlValue for TNFAgInfNFAgDetImpostoTFU {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCTFU: crate::XmlValue::read_value(&_value["VBCTFU"])?,
            PTFU: crate::XmlValue::read_value(&_value["PTFU"])?,
            VTFU: crate::XmlValue::read_value(&_value["VTFU"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCTFU".to_owned(), crate::XmlValue::write_value(&self.VBCTFU));
        fields.insert("PTFU".to_owned(), crate::XmlValue::write_value(&self.PTFU));
        fields.insert("VTFU".to_owned(), crate::XmlValue::write_value(&self.VTFU));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgDetImposto {
    pub IBSCBS: TTribNFAg,
    pub PIS: std::option::Option<std::boxed::Box<TNFAgInfNFAgDetImpostoPIS>>,
    pub COFINS: std::option::Option<std::boxed::Box<TNFAgInfNFAgDetImpostoCOFINS>>,
    pub RetTrib: std::option::Option<std::boxed::Box<TNFAgInfNFAgDetImpostoRetTrib>>,
    pub TFS: std::option::Option<std::boxed::Box<TNFAgInfNFAgDetImpostoTFS>>,
    pub TFU: std::option::Option<std::boxed::Box<TNFAgInfNFAgDetImpostoTFU>>,
}
impl crate::XmlValue for TNFAgInfNFAgDetImposto {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IBSCBS: crate::XmlValue::read_value(&_value["IBSCBS"])?,
            PIS: crate::XmlValue::read_value(&_value["PIS"])?,
            COFINS: crate::XmlValue::read_value(&_value["COFINS"])?,
            RetTrib: crate::XmlValue::read_value(&_value["RetTrib"])?,
            TFS: crate::XmlValue::read_value(&_value["TFS"])?,
            TFU: crate::XmlValue::read_value(&_value["TFU"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IBSCBS".to_owned(), crate::XmlValue::write_value(&self.IBSCBS));
        fields.insert("PIS".to_owned(), crate::XmlValue::write_value(&self.PIS));
        fields.insert("COFINS".to_owned(), crate::XmlValue::write_value(&self.COFINS));
        fields.insert("RetTrib".to_owned(), crate::XmlValue::write_value(&self.RetTrib));
        fields.insert("TFS".to_owned(), crate::XmlValue::write_value(&self.TFS));
        fields.insert("TFU".to_owned(), crate::XmlValue::write_value(&self.TFU));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgDetGProcRefGIBSCBS {
    pub VBC: TDec1302RTC,
    pub VIBSUF: TDec1302RTC,
    pub VIBSMun: TDec1302RTC,
    pub VCBS: TDec1302RTC,
}
impl crate::XmlValue for TNFAgInfNFAgDetGProcRefGIBSCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgDetGProcRefGProc {
    pub TpProc: TProcessoAG,
    pub NProcesso: std::string::String,
}
impl crate::XmlValue for TNFAgInfNFAgDetGProcRefGProc {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpProc: crate::XmlValue::read_value(&_value["TpProc"])?,
            NProcesso: crate::XmlValue::read_value(&_value["NProcesso"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpProc".to_owned(), crate::XmlValue::write_value(&self.TpProc));
        fields.insert("NProcesso".to_owned(), crate::XmlValue::write_value(&self.NProcesso));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgDetGProcRef {
    pub VItem: TDec13021310,
    pub QFaturada: TDec11001104,
    pub VProd: TDec13021310,
    pub IndDevolucao: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GIBSCBS: std::option::Option<std::boxed::Box<TNFAgInfNFAgDetGProcRefGIBSCBS>>,
    pub GProc: std::vec::Vec<TNFAgInfNFAgDetGProcRefGProc>,
}
impl crate::XmlValue for TNFAgInfNFAgDetGProcRef {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VItem: crate::XmlValue::read_value(&_value["VItem"])?,
            QFaturada: crate::XmlValue::read_value(&_value["QFaturada"])?,
            VProd: crate::XmlValue::read_value(&_value["VProd"])?,
            IndDevolucao: crate::XmlValue::read_value(&_value["IndDevolucao"])?,
            GIBSCBS: crate::XmlValue::read_value(&_value["GIBSCBS"])?,
            GProc: crate::XmlValue::read_value(&_value["GProc"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VItem".to_owned(), crate::XmlValue::write_value(&self.VItem));
        fields.insert("QFaturada".to_owned(), crate::XmlValue::write_value(&self.QFaturada));
        fields.insert("VProd".to_owned(), crate::XmlValue::write_value(&self.VProd));
        fields.insert("IndDevolucao".to_owned(), crate::XmlValue::write_value(&self.IndDevolucao));
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        fields.insert("GProc".to_owned(), crate::XmlValue::write_value(&self.GProc));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgDetGAgregadora {
    pub CClass: std::string::String,
    pub VTotDFe: TDec1302,
}
impl crate::XmlValue for TNFAgInfNFAgDetGAgregadora {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CClass: crate::XmlValue::read_value(&_value["CClass"])?,
            VTotDFe: crate::XmlValue::read_value(&_value["VTotDFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CClass".to_owned(), crate::XmlValue::write_value(&self.CClass));
        fields.insert("VTotDFe".to_owned(), crate::XmlValue::write_value(&self.VTotDFe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgDet {
    pub NItem: std::string::String,
    pub ChNFAgAnt: std::option::Option<std::boxed::Box<TChDFe>>,
    pub NItemAnt: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GTarif: std::vec::Vec<TNFAgInfNFAgDetGTarif>,
    pub Prod: std::option::Option<std::boxed::Box<TNFAgInfNFAgDetProd>>,
    pub Imposto: std::option::Option<std::boxed::Box<TNFAgInfNFAgDetImposto>>,
    pub GProcRef: std::option::Option<std::boxed::Box<TNFAgInfNFAgDetGProcRef>>,
    pub InfAdProd: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GAgregadora: std::option::Option<std::boxed::Box<TNFAgInfNFAgDetGAgregadora>>,
}
impl crate::XmlValue for TNFAgInfNFAgDet {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NItem: crate::XmlValue::read_value(&_value["NItem"])?,
            ChNFAgAnt: crate::XmlValue::read_value(&_value["ChNFAgAnt"])?,
            NItemAnt: crate::XmlValue::read_value(&_value["NItemAnt"])?,
            GTarif: crate::XmlValue::read_value(&_value["GTarif"])?,
            Prod: crate::XmlValue::read_value(&_value["Prod"])?,
            Imposto: crate::XmlValue::read_value(&_value["Imposto"])?,
            GProcRef: crate::XmlValue::read_value(&_value["GProcRef"])?,
            InfAdProd: crate::XmlValue::read_value(&_value["InfAdProd"])?,
            GAgregadora: crate::XmlValue::read_value(&_value["GAgregadora"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NItem".to_owned(), crate::XmlValue::write_value(&self.NItem));
        fields.insert("ChNFAgAnt".to_owned(), crate::XmlValue::write_value(&self.ChNFAgAnt));
        fields.insert("NItemAnt".to_owned(), crate::XmlValue::write_value(&self.NItemAnt));
        fields.insert("GTarif".to_owned(), crate::XmlValue::write_value(&self.GTarif));
        fields.insert("Prod".to_owned(), crate::XmlValue::write_value(&self.Prod));
        fields.insert("Imposto".to_owned(), crate::XmlValue::write_value(&self.Imposto));
        fields.insert("GProcRef".to_owned(), crate::XmlValue::write_value(&self.GProcRef));
        fields.insert("InfAdProd".to_owned(), crate::XmlValue::write_value(&self.InfAdProd));
        fields.insert("GAgregadora".to_owned(), crate::XmlValue::write_value(&self.GAgregadora));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgTotalVRetTribTot {
    pub VRetPIS: TDec1302,
    pub VRetCOFINS: TDec1302,
    pub VRetCSLL: TDec1302,
    pub VIRRF: TDec1302,
}
impl crate::XmlValue for TNFAgInfNFAgTotalVRetTribTot {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VRetPIS: crate::XmlValue::read_value(&_value["VRetPIS"])?,
            VRetCOFINS: crate::XmlValue::read_value(&_value["VRetCOFINS"])?,
            VRetCSLL: crate::XmlValue::read_value(&_value["VRetCSLL"])?,
            VIRRF: crate::XmlValue::read_value(&_value["VIRRF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VRetPIS".to_owned(), crate::XmlValue::write_value(&self.VRetPIS));
        fields.insert("VRetCOFINS".to_owned(), crate::XmlValue::write_value(&self.VRetCOFINS));
        fields.insert("VRetCSLL".to_owned(), crate::XmlValue::write_value(&self.VRetCSLL));
        fields.insert("VIRRF".to_owned(), crate::XmlValue::write_value(&self.VIRRF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgTotal {
    pub VProd: TDec1302,
    pub VProdLiq: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VRetTribTot: TNFAgInfNFAgTotalVRetTribTot,
    pub VCOFINS: TDec1302,
    pub VPIS: TDec1302,
    pub VTFS: TDec1302,
    pub VTFU: TDec1302,
    pub VNF: TDec1302,
    pub IBSCBSTot: TIBSCBSTot,
    pub VTotDFe: TDec1302,
}
impl crate::XmlValue for TNFAgInfNFAgTotal {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VProd: crate::XmlValue::read_value(&_value["VProd"])?,
            VProdLiq: crate::XmlValue::read_value(&_value["VProdLiq"])?,
            VRetTribTot: crate::XmlValue::read_value(&_value["VRetTribTot"])?,
            VCOFINS: crate::XmlValue::read_value(&_value["VCOFINS"])?,
            VPIS: crate::XmlValue::read_value(&_value["VPIS"])?,
            VTFS: crate::XmlValue::read_value(&_value["VTFS"])?,
            VTFU: crate::XmlValue::read_value(&_value["VTFU"])?,
            VNF: crate::XmlValue::read_value(&_value["VNF"])?,
            IBSCBSTot: crate::XmlValue::read_value(&_value["IBSCBSTot"])?,
            VTotDFe: crate::XmlValue::read_value(&_value["VTotDFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VProd".to_owned(), crate::XmlValue::write_value(&self.VProd));
        fields.insert("VProdLiq".to_owned(), crate::XmlValue::write_value(&self.VProdLiq));
        fields.insert("VRetTribTot".to_owned(), crate::XmlValue::write_value(&self.VRetTribTot));
        fields.insert("VCOFINS".to_owned(), crate::XmlValue::write_value(&self.VCOFINS));
        fields.insert("VPIS".to_owned(), crate::XmlValue::write_value(&self.VPIS));
        fields.insert("VTFS".to_owned(), crate::XmlValue::write_value(&self.VTFS));
        fields.insert("VTFU".to_owned(), crate::XmlValue::write_value(&self.VTFU));
        fields.insert("VNF".to_owned(), crate::XmlValue::write_value(&self.VNF));
        fields.insert("IBSCBSTot".to_owned(), crate::XmlValue::write_value(&self.IBSCBSTot));
        fields.insert("VTotDFe".to_owned(), crate::XmlValue::write_value(&self.VTotDFe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgPgtoVinc {
    pub Pgto: std::vec::Vec<TPagamentoRTC>,
}
impl crate::XmlValue for TNFAgInfNFAgPgtoVinc {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Pgto: crate::XmlValue::read_value(&_value["Pgto"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Pgto".to_owned(), crate::XmlValue::write_value(&self.Pgto));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgGFatGPIX {
    pub URLQRCodePIX: std::string::String,
}
impl crate::XmlValue for TNFAgInfNFAgGFatGPIX {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            URLQRCodePIX: crate::XmlValue::read_value(&_value["URLQRCodePIX"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("URLQRCodePIX".to_owned(), crate::XmlValue::write_value(&self.URLQRCodePIX));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgGFat {
    pub CompetFat: TCompet,
    pub DVencFat: TData,
    pub DApresFat: std::option::Option<std::boxed::Box<TData>>,
    pub DProxLeitura: TData,
    pub NFat: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CodBarras: std::string::String,
    pub CodDebAuto: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CodBanco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CodAgencia: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderCorresp: std::option::Option<std::boxed::Box<TEndeEmi>>,
    pub GPIX: std::option::Option<std::boxed::Box<TNFAgInfNFAgGFatGPIX>>,
}
impl crate::XmlValue for TNFAgInfNFAgGFat {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CompetFat: crate::XmlValue::read_value(&_value["CompetFat"])?,
            DVencFat: crate::XmlValue::read_value(&_value["DVencFat"])?,
            DApresFat: crate::XmlValue::read_value(&_value["DApresFat"])?,
            DProxLeitura: crate::XmlValue::read_value(&_value["DProxLeitura"])?,
            NFat: crate::XmlValue::read_value(&_value["NFat"])?,
            CodBarras: crate::XmlValue::read_value(&_value["CodBarras"])?,
            CodDebAuto: crate::XmlValue::read_value(&_value["CodDebAuto"])?,
            CodBanco: crate::XmlValue::read_value(&_value["CodBanco"])?,
            CodAgencia: crate::XmlValue::read_value(&_value["CodAgencia"])?,
            EnderCorresp: crate::XmlValue::read_value(&_value["EnderCorresp"])?,
            GPIX: crate::XmlValue::read_value(&_value["GPIX"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CompetFat".to_owned(), crate::XmlValue::write_value(&self.CompetFat));
        fields.insert("DVencFat".to_owned(), crate::XmlValue::write_value(&self.DVencFat));
        fields.insert("DApresFat".to_owned(), crate::XmlValue::write_value(&self.DApresFat));
        fields.insert("DProxLeitura".to_owned(), crate::XmlValue::write_value(&self.DProxLeitura));
        fields.insert("NFat".to_owned(), crate::XmlValue::write_value(&self.NFat));
        fields.insert("CodBarras".to_owned(), crate::XmlValue::write_value(&self.CodBarras));
        fields.insert("CodDebAuto".to_owned(), crate::XmlValue::write_value(&self.CodDebAuto));
        fields.insert("CodBanco".to_owned(), crate::XmlValue::write_value(&self.CodBanco));
        fields.insert("CodAgencia".to_owned(), crate::XmlValue::write_value(&self.CodAgencia));
        fields.insert("EnderCorresp".to_owned(), crate::XmlValue::write_value(&self.EnderCorresp));
        fields.insert("GPIX".to_owned(), crate::XmlValue::write_value(&self.GPIX));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgGAgenciaGHistConsGCons {
    pub CompetFat: TCompet,
    pub UMed: TUMedAG,
    pub QtdDias: std::string::String,
    pub MedDiaria: std::option::Option<std::boxed::Box<TDec13021304>>,
    pub Consumo: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VolFat: TDec1302,
}
impl crate::XmlValue for TNFAgInfNFAgGAgenciaGHistConsGCons {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CompetFat: crate::XmlValue::read_value(&_value["CompetFat"])?,
            UMed: crate::XmlValue::read_value(&_value["UMed"])?,
            QtdDias: crate::XmlValue::read_value(&_value["QtdDias"])?,
            MedDiaria: crate::XmlValue::read_value(&_value["MedDiaria"])?,
            Consumo: crate::XmlValue::read_value(&_value["Consumo"])?,
            VolFat: crate::XmlValue::read_value(&_value["VolFat"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CompetFat".to_owned(), crate::XmlValue::write_value(&self.CompetFat));
        fields.insert("UMed".to_owned(), crate::XmlValue::write_value(&self.UMed));
        fields.insert("QtdDias".to_owned(), crate::XmlValue::write_value(&self.QtdDias));
        fields.insert("MedDiaria".to_owned(), crate::XmlValue::write_value(&self.MedDiaria));
        fields.insert("Consumo".to_owned(), crate::XmlValue::write_value(&self.Consumo));
        fields.insert("VolFat".to_owned(), crate::XmlValue::write_value(&self.VolFat));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgGAgenciaGHistCons {
    pub XHistorico: std::string::String,
    pub GCons: std::vec::Vec<TNFAgInfNFAgGAgenciaGHistConsGCons>,
    pub MedMensal: TDec13021304,
}
impl crate::XmlValue for TNFAgInfNFAgGAgenciaGHistCons {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XHistorico: crate::XmlValue::read_value(&_value["XHistorico"])?,
            GCons: crate::XmlValue::read_value(&_value["GCons"])?,
            MedMensal: crate::XmlValue::read_value(&_value["MedMensal"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XHistorico".to_owned(), crate::XmlValue::write_value(&self.XHistorico));
        fields.insert("GCons".to_owned(), crate::XmlValue::write_value(&self.GCons));
        fields.insert("MedMensal".to_owned(), crate::XmlValue::write_value(&self.MedMensal));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgGAgencia {
    pub Econ: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EconAcumulada: std::option::Option<std::boxed::Box<std::string::String>>,
    pub SPrestador: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DEmissSelo: std::option::Option<std::boxed::Box<TData>>,
    pub SRegulador: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NAgenciaAtend: std::string::String,
    pub EnderAgenciaAtend: std::string::String,
    pub GHistCons: std::vec::Vec<TNFAgInfNFAgGAgenciaGHistCons>,
}
impl crate::XmlValue for TNFAgInfNFAgGAgencia {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Econ: crate::XmlValue::read_value(&_value["Econ"])?,
            EconAcumulada: crate::XmlValue::read_value(&_value["EconAcumulada"])?,
            SPrestador: crate::XmlValue::read_value(&_value["SPrestador"])?,
            DEmissSelo: crate::XmlValue::read_value(&_value["DEmissSelo"])?,
            SRegulador: crate::XmlValue::read_value(&_value["SRegulador"])?,
            NAgenciaAtend: crate::XmlValue::read_value(&_value["NAgenciaAtend"])?,
            EnderAgenciaAtend: crate::XmlValue::read_value(&_value["EnderAgenciaAtend"])?,
            GHistCons: crate::XmlValue::read_value(&_value["GHistCons"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Econ".to_owned(), crate::XmlValue::write_value(&self.Econ));
        fields.insert("EconAcumulada".to_owned(), crate::XmlValue::write_value(&self.EconAcumulada));
        fields.insert("SPrestador".to_owned(), crate::XmlValue::write_value(&self.SPrestador));
        fields.insert("DEmissSelo".to_owned(), crate::XmlValue::write_value(&self.DEmissSelo));
        fields.insert("SRegulador".to_owned(), crate::XmlValue::write_value(&self.SRegulador));
        fields.insert("NAgenciaAtend".to_owned(), crate::XmlValue::write_value(&self.NAgenciaAtend));
        fields.insert("EnderAgenciaAtend".to_owned(), crate::XmlValue::write_value(&self.EnderAgenciaAtend));
        fields.insert("GHistCons".to_owned(), crate::XmlValue::write_value(&self.GHistCons));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgGQualiAguaGAnalise {
    pub XItemAnalisado: std::string::String,
    pub NAmostraMinima: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NAmostraAnalisada: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NAmostraFPadrao: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NAmostraDPadrao: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NMediaMensal: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XValorReferencia: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFAgInfNFAgGQualiAguaGAnalise {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XItemAnalisado: crate::XmlValue::read_value(&_value["XItemAnalisado"])?,
            NAmostraMinima: crate::XmlValue::read_value(&_value["NAmostraMinima"])?,
            NAmostraAnalisada: crate::XmlValue::read_value(&_value["NAmostraAnalisada"])?,
            NAmostraFPadrao: crate::XmlValue::read_value(&_value["NAmostraFPadrao"])?,
            NAmostraDPadrao: crate::XmlValue::read_value(&_value["NAmostraDPadrao"])?,
            NMediaMensal: crate::XmlValue::read_value(&_value["NMediaMensal"])?,
            XValorReferencia: crate::XmlValue::read_value(&_value["XValorReferencia"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XItemAnalisado".to_owned(), crate::XmlValue::write_value(&self.XItemAnalisado));
        fields.insert("NAmostraMinima".to_owned(), crate::XmlValue::write_value(&self.NAmostraMinima));
        fields.insert("NAmostraAnalisada".to_owned(), crate::XmlValue::write_value(&self.NAmostraAnalisada));
        fields.insert("NAmostraFPadrao".to_owned(), crate::XmlValue::write_value(&self.NAmostraFPadrao));
        fields.insert("NAmostraDPadrao".to_owned(), crate::XmlValue::write_value(&self.NAmostraDPadrao));
        fields.insert("NMediaMensal".to_owned(), crate::XmlValue::write_value(&self.NMediaMensal));
        fields.insert("XValorReferencia".to_owned(), crate::XmlValue::write_value(&self.XValorReferencia));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgGQualiAgua {
    pub CompetAnalise: TCompet,
    pub GAnalise: std::vec::Vec<TNFAgInfNFAgGQualiAguaGAnalise>,
    pub Conclusao: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CProcesso: std::option::Option<std::boxed::Box<std::string::String>>,
    pub SistemaAbast: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFAgInfNFAgGQualiAgua {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CompetAnalise: crate::XmlValue::read_value(&_value["CompetAnalise"])?,
            GAnalise: crate::XmlValue::read_value(&_value["GAnalise"])?,
            Conclusao: crate::XmlValue::read_value(&_value["Conclusao"])?,
            CProcesso: crate::XmlValue::read_value(&_value["CProcesso"])?,
            SistemaAbast: crate::XmlValue::read_value(&_value["SistemaAbast"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CompetAnalise".to_owned(), crate::XmlValue::write_value(&self.CompetAnalise));
        fields.insert("GAnalise".to_owned(), crate::XmlValue::write_value(&self.GAnalise));
        fields.insert("Conclusao".to_owned(), crate::XmlValue::write_value(&self.Conclusao));
        fields.insert("CProcesso".to_owned(), crate::XmlValue::write_value(&self.CProcesso));
        fields.insert("SistemaAbast".to_owned(), crate::XmlValue::write_value(&self.SistemaAbast));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgAutXML {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
}
impl crate::XmlValue for TNFAgInfNFAgAutXML {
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
pub struct TNFAgInfNFAgInfAdic {
    pub InfAdFisco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfCpl: std::vec::Vec<std::string::String>,
}
impl crate::XmlValue for TNFAgInfNFAgInfAdic {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfAdFisco: crate::XmlValue::read_value(&_value["InfAdFisco"])?,
            InfCpl: crate::XmlValue::read_value(&_value["InfCpl"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfAdFisco".to_owned(), crate::XmlValue::write_value(&self.InfAdFisco));
        fields.insert("InfCpl".to_owned(), crate::XmlValue::write_value(&self.InfCpl));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgInfPAA {
    pub CNPJPAA: TCNPJ,
}
impl crate::XmlValue for TNFAgInfNFAgInfPAA {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJPAA: crate::XmlValue::read_value(&_value["CNPJPAA"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJPAA".to_owned(), crate::XmlValue::write_value(&self.CNPJPAA));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAg {
    pub Versao: TVerNFAg,
    pub ID: std::string::String,
    pub Ide: TNFAgInfNFAgIde,
    pub Emit: TNFAgInfNFAgEmit,
    pub Dest: TNFAgInfNFAgDest,
    pub Ligacao: std::option::Option<std::boxed::Box<TNFAgInfNFAgLigacao>>,
    pub GSub: std::option::Option<std::boxed::Box<TNFAgInfNFAgGSub>>,
    pub GMed: std::vec::Vec<TNFAgInfNFAgGMed>,
    pub GFatConjunto: std::option::Option<std::boxed::Box<TNFAgInfNFAgGFatConjunto>>,
    pub Det: std::vec::Vec<TNFAgInfNFAgDet>,
    pub Total: TNFAgInfNFAgTotal,
    pub PgtoVinc: std::option::Option<std::boxed::Box<TNFAgInfNFAgPgtoVinc>>,
    pub GFat: std::option::Option<std::boxed::Box<TNFAgInfNFAgGFat>>,
    pub GAgencia: std::option::Option<std::boxed::Box<TNFAgInfNFAgGAgencia>>,
    pub GQualiAgua: std::option::Option<std::boxed::Box<TNFAgInfNFAgGQualiAgua>>,
    pub AutXML: std::vec::Vec<TNFAgInfNFAgAutXML>,
    pub InfAdic: std::option::Option<std::boxed::Box<TNFAgInfNFAgInfAdic>>,
    pub InfPAA: std::option::Option<std::boxed::Box<TNFAgInfNFAgInfPAA>>,
    pub GRespTec: std::option::Option<std::boxed::Box<TRespTec>>,
}
impl crate::XmlValue for TNFAgInfNFAg {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            Ide: crate::XmlValue::read_value(&_value["Ide"])?,
            Emit: crate::XmlValue::read_value(&_value["Emit"])?,
            Dest: crate::XmlValue::read_value(&_value["Dest"])?,
            Ligacao: crate::XmlValue::read_value(&_value["Ligacao"])?,
            GSub: crate::XmlValue::read_value(&_value["GSub"])?,
            GMed: crate::XmlValue::read_value(&_value["GMed"])?,
            GFatConjunto: crate::XmlValue::read_value(&_value["GFatConjunto"])?,
            Det: crate::XmlValue::read_value(&_value["Det"])?,
            Total: crate::XmlValue::read_value(&_value["Total"])?,
            PgtoVinc: crate::XmlValue::read_value(&_value["PgtoVinc"])?,
            GFat: crate::XmlValue::read_value(&_value["GFat"])?,
            GAgencia: crate::XmlValue::read_value(&_value["GAgencia"])?,
            GQualiAgua: crate::XmlValue::read_value(&_value["GQualiAgua"])?,
            AutXML: crate::XmlValue::read_value(&_value["AutXML"])?,
            InfAdic: crate::XmlValue::read_value(&_value["InfAdic"])?,
            InfPAA: crate::XmlValue::read_value(&_value["InfPAA"])?,
            GRespTec: crate::XmlValue::read_value(&_value["GRespTec"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("Ide".to_owned(), crate::XmlValue::write_value(&self.Ide));
        fields.insert("Emit".to_owned(), crate::XmlValue::write_value(&self.Emit));
        fields.insert("Dest".to_owned(), crate::XmlValue::write_value(&self.Dest));
        fields.insert("Ligacao".to_owned(), crate::XmlValue::write_value(&self.Ligacao));
        fields.insert("GSub".to_owned(), crate::XmlValue::write_value(&self.GSub));
        fields.insert("GMed".to_owned(), crate::XmlValue::write_value(&self.GMed));
        fields.insert("GFatConjunto".to_owned(), crate::XmlValue::write_value(&self.GFatConjunto));
        fields.insert("Det".to_owned(), crate::XmlValue::write_value(&self.Det));
        fields.insert("Total".to_owned(), crate::XmlValue::write_value(&self.Total));
        fields.insert("PgtoVinc".to_owned(), crate::XmlValue::write_value(&self.PgtoVinc));
        fields.insert("GFat".to_owned(), crate::XmlValue::write_value(&self.GFat));
        fields.insert("GAgencia".to_owned(), crate::XmlValue::write_value(&self.GAgencia));
        fields.insert("GQualiAgua".to_owned(), crate::XmlValue::write_value(&self.GQualiAgua));
        fields.insert("AutXML".to_owned(), crate::XmlValue::write_value(&self.AutXML));
        fields.insert("InfAdic".to_owned(), crate::XmlValue::write_value(&self.InfAdic));
        fields.insert("InfPAA".to_owned(), crate::XmlValue::write_value(&self.InfPAA));
        fields.insert("GRespTec".to_owned(), crate::XmlValue::write_value(&self.GRespTec));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAgInfNFAgSupl {
    pub QRCodNFAg: std::string::String,
}
impl crate::XmlValue for TNFAgInfNFAgSupl {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QRCodNFAg: crate::XmlValue::read_value(&_value["QRCodNFAg"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QRCodNFAg".to_owned(), crate::XmlValue::write_value(&self.QRCodNFAg));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFAg {
    pub InfNFAg: TNFAgInfNFAg,
    pub InfNFAgSupl: TNFAgInfNFAgSupl,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TNFAg {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfNFAg: crate::XmlValue::read_value(&_value["InfNFAg"])?,
            InfNFAgSupl: crate::XmlValue::read_value(&_value["InfNFAgSupl"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfNFAg".to_owned(), crate::XmlValue::write_value(&self.InfNFAg));
        fields.insert("InfNFAgSupl".to_owned(), crate::XmlValue::write_value(&self.InfNFAgSupl));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
pub type TNSU = std::string::String;
pub type TOperCompraGov = std::string::String;
pub type TOrigemQtdAG = std::string::String;
pub type TPagAnt = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TPagRef {
    pub RefDFe: std::vec::Vec<TChDFeRTC>,
}
impl crate::XmlValue for TPagRef {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            RefDFe: crate::XmlValue::read_value(&_value["RefDFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("RefDFe".to_owned(), crate::XmlValue::write_value(&self.RefDFe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TPagamentoRTC {
    pub NPag: std::string::String,
    pub IDTransacao: std::string::String,
    pub TpMeioPgto: std::string::String,
    pub CNPJReceb: TCNPJRTC,
    pub CNPJBasePSP: TCNPJBaseRTC,
}
impl crate::XmlValue for TPagamentoRTC {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NPag: crate::XmlValue::read_value(&_value["NPag"])?,
            IDTransacao: crate::XmlValue::read_value(&_value["IDTransacao"])?,
            TpMeioPgto: crate::XmlValue::read_value(&_value["TpMeioPgto"])?,
            CNPJReceb: crate::XmlValue::read_value(&_value["CNPJReceb"])?,
            CNPJBasePSP: crate::XmlValue::read_value(&_value["CNPJBasePSP"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NPag".to_owned(), crate::XmlValue::write_value(&self.NPag));
        fields.insert("IDTransacao".to_owned(), crate::XmlValue::write_value(&self.IDTransacao));
        fields.insert("TpMeioPgto".to_owned(), crate::XmlValue::write_value(&self.TpMeioPgto));
        fields.insert("CNPJReceb".to_owned(), crate::XmlValue::write_value(&self.CNPJReceb));
        fields.insert("CNPJBasePSP".to_owned(), crate::XmlValue::write_value(&self.CNPJBasePSP));
        serde_json::Value::Object(fields)
    }
}
pub type TPosTarSimples = std::string::String;
pub type TPosTarifCompleto = std::string::String;
pub type TProcEmi = std::string::String;
pub type TProcessoAG = std::string::String;
pub type TProt = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TProtNFAgInfProt {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub TpAmb: TAmb,
    pub VerAplic: TVerAplic,
    pub ChNFAg: TChDFe,
    pub DhRecbto: TDateTimeUTC,
    pub NProt: std::option::Option<std::boxed::Box<TProt>>,
    pub DigVal: std::option::Option<std::boxed::Box<DigestValueType>>,
    pub CStat: std::string::String,
    pub XMotivo: TMotivo,
}
impl crate::XmlValue for TProtNFAgInfProt {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            ChNFAg: crate::XmlValue::read_value(&_value["ChNFAg"])?,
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
        fields.insert("ChNFAg".to_owned(), crate::XmlValue::write_value(&self.ChNFAg));
        fields.insert("DhRecbto".to_owned(), crate::XmlValue::write_value(&self.DhRecbto));
        fields.insert("NProt".to_owned(), crate::XmlValue::write_value(&self.NProt));
        fields.insert("DigVal".to_owned(), crate::XmlValue::write_value(&self.DigVal));
        fields.insert("CStat".to_owned(), crate::XmlValue::write_value(&self.CStat));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TProtNFAgInfFisco {
    pub CMsg: std::string::String,
    pub XMsg: TMotivo,
}
impl crate::XmlValue for TProtNFAgInfFisco {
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
pub struct TProtNFAg {
    pub Versao: TVerNFAg,
    pub InfProt: TProtNFAgInfProt,
    pub InfFisco: std::option::Option<std::boxed::Box<TProtNFAgInfFisco>>,
    pub Signature: std::option::Option<std::boxed::Box<SignatureType>>,
}
impl crate::XmlValue for TProtNFAg {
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
pub type TRBSN = std::string::String;
pub type TRec = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TRed {
    pub PRedAliq: TDec030204RTC,
    pub PAliqEfet: TDec030204RTC,
}
impl crate::XmlValue for TRed {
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
pub struct TRespTec {
    pub CNPJ: TCNPJ,
    pub XContato: std::string::String,
    pub Email: TEmail,
    pub Fone: std::string::String,
    pub IDCSRT: std::option::Option<std::boxed::Box<std::string::String>>,
    pub HashCSRT: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TRespTec {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            XContato: crate::XmlValue::read_value(&_value["XContato"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            IDCSRT: crate::XmlValue::read_value(&_value["IDCSRT"])?,
            HashCSRT: crate::XmlValue::read_value(&_value["HashCSRT"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("XContato".to_owned(), crate::XmlValue::write_value(&self.XContato));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("IDCSRT".to_owned(), crate::XmlValue::write_value(&self.IDCSRT));
        fields.insert("HashCSRT".to_owned(), crate::XmlValue::write_value(&self.HashCSRT));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TRetNFAg {
    pub Versao: TVerNFAg,
    pub TpAmb: TAmb,
    pub CUF: TCodUFIBGE,
    pub VerAplic: TVerAplic,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub ProtNFAg: std::option::Option<std::boxed::Box<TProtNFAg>>,
}
impl crate::XmlValue for TRetNFAg {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            ProtNFAg: crate::XmlValue::read_value(&_value["ProtNFAg"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("CUF".to_owned(), crate::XmlValue::write_value(&self.CUF));
        fields.insert("VerAplic".to_owned(), crate::XmlValue::write_value(&self.VerAplic));
        fields.insert("CStat".to_owned(), crate::XmlValue::write_value(&self.CStat));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        fields.insert("ProtNFAg".to_owned(), crate::XmlValue::write_value(&self.ProtNFAg));
        serde_json::Value::Object(fields)
    }
}
pub type TSegCodBarra = std::string::String;
pub type TSerie = std::string::String;
pub type TServ = std::string::String;
pub type TStat = std::string::String;
pub type TString = std::string::String;
pub type TStringRTC = std::string::String;
pub type TTarifa = std::string::String;
pub type TTime = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TTotalSN {
    pub VRBSNTot: TDec1302RTC,
    pub VIBSSNTot: std::option::Option<std::boxed::Box<TDec1302RTC>>,
    pub VIBSSNtotPendSusp: std::option::Option<std::boxed::Box<TDec1302RTC>>,
    pub VCBSSNTot: std::option::Option<std::boxed::Box<TDec1302RTC>>,
    pub VCBSSNtotPendSusp: std::option::Option<std::boxed::Box<TDec1302RTC>>,
}
impl crate::XmlValue for TTotalSN {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VRBSNTot: crate::XmlValue::read_value(&_value["VRBSNTot"])?,
            VIBSSNTot: crate::XmlValue::read_value(&_value["VIBSSNTot"])?,
            VIBSSNtotPendSusp: crate::XmlValue::read_value(&_value["VIBSSNtotPendSusp"])?,
            VCBSSNTot: crate::XmlValue::read_value(&_value["VCBSSNTot"])?,
            VCBSSNtotPendSusp: crate::XmlValue::read_value(&_value["VCBSSNtotPendSusp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VRBSNTot".to_owned(), crate::XmlValue::write_value(&self.VRBSNTot));
        fields.insert("VIBSSNTot".to_owned(), crate::XmlValue::write_value(&self.VIBSSNTot));
        fields.insert("VIBSSNtotPendSusp".to_owned(), crate::XmlValue::write_value(&self.VIBSSNtotPendSusp));
        fields.insert("VCBSSNTot".to_owned(), crate::XmlValue::write_value(&self.VCBSSNTot));
        fields.insert("VCBSSNtotPendSusp".to_owned(), crate::XmlValue::write_value(&self.VCBSSNtotPendSusp));
        serde_json::Value::Object(fields)
    }
}
pub type TTpCredPresIBSZFM = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TTransfCred {
    pub VIBS: TDec1302RTC,
    pub VCBS: TDec1302RTC,
}
impl crate::XmlValue for TTransfCred {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VIBS: crate::XmlValue::read_value(&_value["VIBS"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VIBS".to_owned(), crate::XmlValue::write_value(&self.VIBS));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TTribBPe {
    pub CST: TCST,
    pub CClassTrib: TcClassTrib,
    pub IndDoacao: std::option::Option<std::boxed::Box<TIndDoacao>>,
    pub GIBSCBS: std::option::Option<std::boxed::Box<TCIBS>>,
    pub GEstornoCred: std::option::Option<std::boxed::Box<TEstornoCred>>,
}
impl crate::XmlValue for TTribBPe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            IndDoacao: crate::XmlValue::read_value(&_value["IndDoacao"])?,
            GIBSCBS: crate::XmlValue::read_value(&_value["GIBSCBS"])?,
            GEstornoCred: crate::XmlValue::read_value(&_value["GEstornoCred"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("IndDoacao".to_owned(), crate::XmlValue::write_value(&self.IndDoacao));
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        fields.insert("GEstornoCred".to_owned(), crate::XmlValue::write_value(&self.GEstornoCred));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TTribCTe {
    pub CST: TCST,
    pub CClassTrib: TcClassTrib,
    pub IndDoacao: std::option::Option<std::boxed::Box<TIndDoacao>>,
    pub GIBSCBS: std::option::Option<std::boxed::Box<TCIBS>>,
    pub GEstornoCred: std::option::Option<std::boxed::Box<TEstornoCred>>,
}
impl crate::XmlValue for TTribCTe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            IndDoacao: crate::XmlValue::read_value(&_value["IndDoacao"])?,
            GIBSCBS: crate::XmlValue::read_value(&_value["GIBSCBS"])?,
            GEstornoCred: crate::XmlValue::read_value(&_value["GEstornoCred"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("IndDoacao".to_owned(), crate::XmlValue::write_value(&self.IndDoacao));
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        fields.insert("GEstornoCred".to_owned(), crate::XmlValue::write_value(&self.GEstornoCred));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TTribCompraGov {
    pub PAliqIBSUF: TDec030204RTC,
    pub VTribIBSUF: TDec1302RTC,
    pub PAliqIBSMun: TDec030204RTC,
    pub VTribIBSMun: TDec1302RTC,
    pub PAliqCBS: TDec030204RTC,
    pub VTribCBS: TDec1302RTC,
}
impl crate::XmlValue for TTribCompraGov {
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
pub struct TTribItemSN {
    pub NItem: std::string::String,
    pub VRBSNItem: TDec1302RTC,
    pub TpRBSN: TRBSN,
    pub PIBSSN: std::option::Option<std::boxed::Box<TDec030204RTC>>,
    pub VIBSSN: std::option::Option<std::boxed::Box<TDec1302RTC>>,
    pub PCBSSN: std::option::Option<std::boxed::Box<TDec030204RTC>>,
    pub VCBSSN: std::option::Option<std::boxed::Box<TDec1302RTC>>,
    pub VIBSPendSusp: std::option::Option<std::boxed::Box<TDec1302RTC>>,
    pub VCBSPendSusp: std::option::Option<std::boxed::Box<TDec1302RTC>>,
}
impl crate::XmlValue for TTribItemSN {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NItem: crate::XmlValue::read_value(&_value["NItem"])?,
            VRBSNItem: crate::XmlValue::read_value(&_value["VRBSNItem"])?,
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
        fields.insert("VRBSNItem".to_owned(), crate::XmlValue::write_value(&self.VRBSNItem));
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
#[derive(Debug, Clone, Default)]
pub struct TTribNF3e {
    pub CST: TCST,
    pub CClassTrib: TcClassTrib,
    pub IndDoacao: std::option::Option<std::boxed::Box<TIndDoacao>>,
    pub GIBSCBS: std::option::Option<std::boxed::Box<TCIBS>>,
    pub GEstornoCred: std::option::Option<std::boxed::Box<TEstornoCred>>,
}
impl crate::XmlValue for TTribNF3e {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            IndDoacao: crate::XmlValue::read_value(&_value["IndDoacao"])?,
            GIBSCBS: crate::XmlValue::read_value(&_value["GIBSCBS"])?,
            GEstornoCred: crate::XmlValue::read_value(&_value["GEstornoCred"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("IndDoacao".to_owned(), crate::XmlValue::write_value(&self.IndDoacao));
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        fields.insert("GEstornoCred".to_owned(), crate::XmlValue::write_value(&self.GEstornoCred));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TTribNFAg {
    pub CST: TCST,
    pub CClassTrib: TcClassTrib,
    pub IndDoacao: std::option::Option<std::boxed::Box<TIndDoacao>>,
    pub GIBSCBS: std::option::Option<std::boxed::Box<TCIBS>>,
    pub GEstornoCred: std::option::Option<std::boxed::Box<TEstornoCred>>,
}
impl crate::XmlValue for TTribNFAg {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            IndDoacao: crate::XmlValue::read_value(&_value["IndDoacao"])?,
            GIBSCBS: crate::XmlValue::read_value(&_value["GIBSCBS"])?,
            GEstornoCred: crate::XmlValue::read_value(&_value["GEstornoCred"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("IndDoacao".to_owned(), crate::XmlValue::write_value(&self.IndDoacao));
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        fields.insert("GEstornoCred".to_owned(), crate::XmlValue::write_value(&self.GEstornoCred));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TTribNFCe {
    pub CST: TCST,
    pub CClassTrib: TcClassTrib,
    pub IndDoacao: std::option::Option<std::boxed::Box<TIndDoacao>>,
    pub GIBSCBS: std::option::Option<std::boxed::Box<TCIBSNFe>>,
    pub GIBSCBSMono: std::option::Option<std::boxed::Box<TMonofasia>>,
}
impl crate::XmlValue for TTribNFCe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            IndDoacao: crate::XmlValue::read_value(&_value["IndDoacao"])?,
            GIBSCBS: crate::XmlValue::read_value(&_value["GIBSCBS"])?,
            GIBSCBSMono: crate::XmlValue::read_value(&_value["GIBSCBSMono"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("IndDoacao".to_owned(), crate::XmlValue::write_value(&self.IndDoacao));
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        fields.insert("GIBSCBSMono".to_owned(), crate::XmlValue::write_value(&self.GIBSCBSMono));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TTribNFCom {
    pub CST: TCST,
    pub CClassTrib: TcClassTrib,
    pub IndDoacao: std::option::Option<std::boxed::Box<TIndDoacao>>,
    pub GIBSCBS: std::option::Option<std::boxed::Box<TCIBS>>,
    pub GEstornoCred: std::option::Option<std::boxed::Box<TEstornoCred>>,
}
impl crate::XmlValue for TTribNFCom {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            IndDoacao: crate::XmlValue::read_value(&_value["IndDoacao"])?,
            GIBSCBS: crate::XmlValue::read_value(&_value["GIBSCBS"])?,
            GEstornoCred: crate::XmlValue::read_value(&_value["GEstornoCred"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("IndDoacao".to_owned(), crate::XmlValue::write_value(&self.IndDoacao));
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        fields.insert("GEstornoCred".to_owned(), crate::XmlValue::write_value(&self.GEstornoCred));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TTribNFGas {
    pub CST: TCST,
    pub CClassTrib: TcClassTrib,
    pub IndDoacao: std::option::Option<std::boxed::Box<TIndDoacao>>,
    pub GIBSCBS: std::option::Option<std::boxed::Box<TCIBS>>,
    pub GEstornoCred: std::option::Option<std::boxed::Box<TEstornoCred>>,
}
impl crate::XmlValue for TTribNFGas {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            IndDoacao: crate::XmlValue::read_value(&_value["IndDoacao"])?,
            GIBSCBS: crate::XmlValue::read_value(&_value["GIBSCBS"])?,
            GEstornoCred: crate::XmlValue::read_value(&_value["GEstornoCred"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("IndDoacao".to_owned(), crate::XmlValue::write_value(&self.IndDoacao));
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        fields.insert("GEstornoCred".to_owned(), crate::XmlValue::write_value(&self.GEstornoCred));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TTribNFe {
    pub CST: TCST,
    pub CClassTrib: TcClassTrib,
    pub IndDoacao: std::option::Option<std::boxed::Box<TIndDoacao>>,
    pub GIBSCBS: std::option::Option<std::boxed::Box<TCIBSNFe>>,
    pub GIBSCBSMono: std::option::Option<std::boxed::Box<TMonofasia>>,
    pub GTransfCred: std::option::Option<std::boxed::Box<TTransfCred>>,
    pub GAjusteCompet: std::option::Option<std::boxed::Box<TAjusteCompet>>,
    pub GEstornoCred: std::option::Option<std::boxed::Box<TEstornoCred>>,
    pub GCredPresOper: std::option::Option<std::boxed::Box<TCredPresOper>>,
    pub GCredPresIBSZFM: std::option::Option<std::boxed::Box<TCredPresIBSZFM>>,
}
impl crate::XmlValue for TTribNFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            IndDoacao: crate::XmlValue::read_value(&_value["IndDoacao"])?,
            GIBSCBS: crate::XmlValue::read_value(&_value["GIBSCBS"])?,
            GIBSCBSMono: crate::XmlValue::read_value(&_value["GIBSCBSMono"])?,
            GTransfCred: crate::XmlValue::read_value(&_value["GTransfCred"])?,
            GAjusteCompet: crate::XmlValue::read_value(&_value["GAjusteCompet"])?,
            GEstornoCred: crate::XmlValue::read_value(&_value["GEstornoCred"])?,
            GCredPresOper: crate::XmlValue::read_value(&_value["GCredPresOper"])?,
            GCredPresIBSZFM: crate::XmlValue::read_value(&_value["GCredPresIBSZFM"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("IndDoacao".to_owned(), crate::XmlValue::write_value(&self.IndDoacao));
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        fields.insert("GIBSCBSMono".to_owned(), crate::XmlValue::write_value(&self.GIBSCBSMono));
        fields.insert("GTransfCred".to_owned(), crate::XmlValue::write_value(&self.GTransfCred));
        fields.insert("GAjusteCompet".to_owned(), crate::XmlValue::write_value(&self.GAjusteCompet));
        fields.insert("GEstornoCred".to_owned(), crate::XmlValue::write_value(&self.GEstornoCred));
        fields.insert("GCredPresOper".to_owned(), crate::XmlValue::write_value(&self.GCredPresOper));
        fields.insert("GCredPresIBSZFM".to_owned(), crate::XmlValue::write_value(&self.GCredPresIBSZFM));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TTribRegular {
    pub CSTReg: TCST,
    pub CClassTribReg: TcClassTrib,
    pub PAliqEfetRegIBSUF: TDec030204RTC,
    pub VTribRegIBSUF: TDec1302RTC,
    pub PAliqEfetRegIBSMun: TDec030204RTC,
    pub VTribRegIBSMun: TDec1302RTC,
    pub PAliqEfetRegCBS: TDec030204RTC,
    pub VTribRegCBS: TDec1302RTC,
}
impl crate::XmlValue for TTribRegular {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CSTReg: crate::XmlValue::read_value(&_value["CSTReg"])?,
            CClassTribReg: crate::XmlValue::read_value(&_value["CClassTribReg"])?,
            PAliqEfetRegIBSUF: crate::XmlValue::read_value(&_value["PAliqEfetRegIBSUF"])?,
            VTribRegIBSUF: crate::XmlValue::read_value(&_value["VTribRegIBSUF"])?,
            PAliqEfetRegIBSMun: crate::XmlValue::read_value(&_value["PAliqEfetRegIBSMun"])?,
            VTribRegIBSMun: crate::XmlValue::read_value(&_value["VTribRegIBSMun"])?,
            PAliqEfetRegCBS: crate::XmlValue::read_value(&_value["PAliqEfetRegCBS"])?,
            VTribRegCBS: crate::XmlValue::read_value(&_value["VTribRegCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CSTReg".to_owned(), crate::XmlValue::write_value(&self.CSTReg));
        fields.insert("CClassTribReg".to_owned(), crate::XmlValue::write_value(&self.CClassTribReg));
        fields.insert("PAliqEfetRegIBSUF".to_owned(), crate::XmlValue::write_value(&self.PAliqEfetRegIBSUF));
        fields.insert("VTribRegIBSUF".to_owned(), crate::XmlValue::write_value(&self.VTribRegIBSUF));
        fields.insert("PAliqEfetRegIBSMun".to_owned(), crate::XmlValue::write_value(&self.PAliqEfetRegIBSMun));
        fields.insert("VTribRegIBSMun".to_owned(), crate::XmlValue::write_value(&self.VTribRegIBSMun));
        fields.insert("PAliqEfetRegCBS".to_owned(), crate::XmlValue::write_value(&self.PAliqEfetRegCBS));
        fields.insert("VTribRegCBS".to_owned(), crate::XmlValue::write_value(&self.VTribRegCBS));
        serde_json::Value::Object(fields)
    }
}
pub type TUMedAG = std::string::String;
pub type TUMedItemAG = std::string::String;
pub type TUF = std::string::String;
pub type TUFSemEX = std::string::String;
pub type TVerAplic = std::string::String;
pub type TVerNFAg = std::string::String;
pub type Tano = std::string::String;
pub type TcClassTrib = std::string::String;
pub type TcCredPres = std::string::String;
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
pub type GYearMonth = std::string::String;
pub type String = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct NFAgProcContent {
    pub Versao: TVerNFAg,
    pub IpTransmissor: std::option::Option<std::boxed::Box<TIPv4>>,
    pub NPortaCon: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DhConexao: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub NFAg: TNFAg,
    pub ProtNFAg: TProtNFAg,
}
impl crate::XmlValue for NFAgProcContent {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            IpTransmissor: crate::XmlValue::read_value(&_value["IpTransmissor"])?,
            NPortaCon: crate::XmlValue::read_value(&_value["NPortaCon"])?,
            DhConexao: crate::XmlValue::read_value(&_value["DhConexao"])?,
            NFAg: crate::XmlValue::read_value(&_value["NFAg"])?,
            ProtNFAg: crate::XmlValue::read_value(&_value["ProtNFAg"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("IpTransmissor".to_owned(), crate::XmlValue::write_value(&self.IpTransmissor));
        fields.insert("NPortaCon".to_owned(), crate::XmlValue::write_value(&self.NPortaCon));
        fields.insert("DhConexao".to_owned(), crate::XmlValue::write_value(&self.DhConexao));
        fields.insert("NFAg".to_owned(), crate::XmlValue::write_value(&self.NFAg));
        fields.insert("ProtNFAg".to_owned(), crate::XmlValue::write_value(&self.ProtNFAg));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct NFAgProc {
    pub XMLName: std::string::String,
    pub Content: NFAgProcContent,
}
impl crate::XmlValue for NFAgProc {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"NFAgProc":[["XMLName","http://www.portalfiscal.inf.br/nfag nfagProc","string",false],["Content","","NFAgProcContent",false]],"NFAgProcContent":[["Versao","versao,attr","TVerNFAg",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","TDateTimeUTC",false],["NFAg","http://www.portalfiscal.inf.br/nfag NFAg","TNFAg",false],["ProtNFAg","http://www.portalfiscal.inf.br/nfag protNFAg","TProtNFAg",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TALCZFMCBS":[["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfag pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfag vTribRegCBS","TDec1302RTC",false]],"TALCZFMCBSNFe":[["TpALCZFMCBS","http://www.portalfiscal.inf.br/nfag tpALCZFMCBS","string",false],["NProcSuframa","http://www.portalfiscal.inf.br/nfag nProcSuframa,omitempty","string",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfag pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfag vTribRegCBS","TDec1302RTC",false]],"TAjusteCompet":[["CompetApur","http://www.portalfiscal.inf.br/nfag competApur","TCompetApur",false],["VIBS","http://www.portalfiscal.inf.br/nfag vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfag vCBS","TDec1302RTC",false]],"TCIBS":[["VBC","http://www.portalfiscal.inf.br/nfag vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nfag gIBSUF","TCIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfag gIBSMun","TCIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfag vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nfag gCBS","TCIBSGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nfag gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfag gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfag pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfag gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfag gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nfag gALCZFMCBS,omitempty","TALCZFMCBS",false],["VCBS","http://www.portalfiscal.inf.br/nfag vCBS","TDec1302RTC",false]],"TCIBSGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfag pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfag gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfag gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfag vIBSMun","TDec1302RTC",false]],"TCIBSGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfag pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfag gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfag gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfag vIBSUF","TDec1302RTC",false]],"TCIBSNFe":[["VBC","http://www.portalfiscal.inf.br/nfag vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nfag gIBSUF","TCIBSNFeGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfag gIBSMun","TCIBSNFeGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfag vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nfag gCBS","TCIBSNFeGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nfag gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfag gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSNFeGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfag pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfag gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfag gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nfag gALCZFMCBS,omitempty","TALCZFMCBSNFe",false],["VCBS","http://www.portalfiscal.inf.br/nfag vCBS","TDec1302RTC",false]],"TCIBSNFeGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfag pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfag gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfag gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfag vIBSMun","TDec1302RTC",false]],"TCIBSNFeGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfag pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfag gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfag gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfag vIBSUF","TDec1302RTC",false]],"TCompraGov":[["TpEnteGov","http://www.portalfiscal.inf.br/nfag tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nfag pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nfag tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nfag refDFeAnt,omitempty","TChDFeRTC",true]],"TCompraGovReduzido":[["TpEnteGov","http://www.portalfiscal.inf.br/nfag tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nfag pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nfag tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nfag refDFeAnt,omitempty","TChDFeRTC",true]],"TCredPres":[["PCredPres","http://www.portalfiscal.inf.br/nfag pCredPres","TDec030204RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfag vCredPres,omitempty","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfag vCredPresCondSus,omitempty","TDec1302RTC",false]],"TCredPresIBSZFM":[["CompetApur","http://www.portalfiscal.inf.br/nfag competApur","TCompetApur",false],["TpCredPresIBSZFM","http://www.portalfiscal.inf.br/nfag tpCredPresIBSZFM","TTpCredPresIBSZFM",false],["VCredPresIBSZFM","http://www.portalfiscal.inf.br/nfag vCredPresIBSZFM","TDec1302RTC",false]],"TCredPresOper":[["VBCCredPres","http://www.portalfiscal.inf.br/nfag vBCCredPres","TDec1302RTC",false],["CCredPres","http://www.portalfiscal.inf.br/nfag cCredPres","TcCredPres",false],["GIBSCredPres","http://www.portalfiscal.inf.br/nfag gIBSCredPres,omitempty","TCredPres",false],["GCBSCredPres","http://www.portalfiscal.inf.br/nfag gCBSCredPres,omitempty","TCredPres",false]],"TDevTrib":[["PDevTrib","http://www.portalfiscal.inf.br/nfag pDevTrib,omitempty","TDec030204RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfag vDevTrib","TDec1302RTC",false]],"TDif":[["PDif","http://www.portalfiscal.inf.br/nfag pDif","TDec030204RTC",false],["VDif","http://www.portalfiscal.inf.br/nfag vDif","TDec1302RTC",false]],"TEmpresaSoft":[["CNPJ","http://www.portalfiscal.inf.br/nfag CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfag CPF,omitempty","TCPF",false],["XContato","http://www.portalfiscal.inf.br/nfag xContato","string",false],["Email","http://www.portalfiscal.inf.br/nfag email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/nfag fone","string",false]],"TEndeEmi":[["XLgr","http://www.portalfiscal.inf.br/nfag xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfag nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfag xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfag xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nfag cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nfag xMun","string",false],["CEP","http://www.portalfiscal.inf.br/nfag CEP","string",false],["UF","http://www.portalfiscal.inf.br/nfag UF","TUFSemEX",false],["Fone","http://www.portalfiscal.inf.br/nfag fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nfag email,omitempty","TEmail",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/nfag xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfag nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfag xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfag xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nfag cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nfag xMun","string",false],["CEP","http://www.portalfiscal.inf.br/nfag CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/nfag UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/nfag cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/nfag xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/nfag fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nfag email,omitempty","TEmail",false]],"TEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfag vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfag vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nfag vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nfag gIBS,omitempty","TIBSCBSMonoTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nfag gCBS,omitempty","TIBSCBSMonoTotGCBS",false],["GMono","http://www.portalfiscal.inf.br/nfag gMono,omitempty","TIBSCBSMonoTotGMono",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty","TIBSCBSMonoTotGEstornoCred",false]],"TIBSCBSMonoTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nfag vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfag vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfag vCBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfag vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfag vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfag vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfag vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nfag gIBSUF","TIBSCBSMonoTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfag gIBSMun","TIBSCBSMonoTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfag vIBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfag vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfag vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nfag vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfag vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfag vIBSMun","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nfag vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfag vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfag vIBSUF","TDec1302RTC",false]],"TIBSCBSMonoTotGMono":[["VIBSMono","http://www.portalfiscal.inf.br/nfag vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nfag vCBSMono","TDec1302RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nfag vIBSMonoReten","TDec1302RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nfag vCBSMonoReten","TDec1302RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/nfag vIBSMonoRet","TDec1302RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/nfag vCBSMonoRet","TDec1302RTC",false]],"TIBSCBSTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nfag vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nfag gIBS","TIBSCBSTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nfag gCBS","TIBSCBSTotGCBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty","TIBSCBSTotGEstornoCred",false]],"TIBSCBSTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nfag vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfag vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfag vCBS","TDec1302RTC",false]],"TIBSCBSTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfag vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfag vCBSEstCred","TDec1302RTC",false]],"TIBSCBSTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nfag gIBSUF","TIBSCBSTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfag gIBSMun","TIBSCBSTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfag vIBS","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nfag vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfag vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfag vIBSMun","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nfag vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfag vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfag vIBSUF","TDec1302RTC",false]],"TIS":[["CSTIS","http://www.portalfiscal.inf.br/nfag CSTIS","TCST",false],["CClassTribIS","http://www.portalfiscal.inf.br/nfag cClassTribIS","TcClassTrib",false],["VBCIS","http://www.portalfiscal.inf.br/nfag vBCIS,omitempty","TDec1302RTC",false],["PIS","http://www.portalfiscal.inf.br/nfag pIS,omitempty","TDec030204RTC",false],["AdRemIS","http://www.portalfiscal.inf.br/nfag adRemIS,omitempty","TDec030204RTC",false],["UTrib","http://www.portalfiscal.inf.br/nfag uTrib,omitempty","string",false],["QTrib","http://www.portalfiscal.inf.br/nfag qTrib,omitempty","TDec1104OpRTC",false],["VIS","http://www.portalfiscal.inf.br/nfag vIS,omitempty","TDec1302RTC",false]],"TISTot":[["VIS","http://www.portalfiscal.inf.br/nfag vIS","TDec1302RTC",false]],"TMedidaAG":[["TpGrMed","http://www.portalfiscal.inf.br/nfag tpGrMed","string",false],["NUnidConsumo","http://www.portalfiscal.inf.br/nfag nUnidConsumo,omitempty","string",false],["VUnidConsumo","http://www.portalfiscal.inf.br/nfag vUnidConsumo,omitempty","TDec13021304",false],["UMed","http://www.portalfiscal.inf.br/nfag uMed","TUMedItemAG",false],["VMedAnt","http://www.portalfiscal.inf.br/nfag vMedAnt","TDec13021304",false],["VMedAtu","http://www.portalfiscal.inf.br/nfag vMedAtu","TDec13021304",false],["VConst","http://www.portalfiscal.inf.br/nfag vConst,omitempty","TDec13021306",false],["VMed","http://www.portalfiscal.inf.br/nfag vMed","TDec13021304",false]],"TMonofasia":[["GMonoPadrao","http://www.portalfiscal.inf.br/nfag gMonoPadrao,omitempty","TMonofasiaGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/nfag gMonoReten,omitempty","TMonofasiaGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/nfag gMonoRet,omitempty","TMonofasiaGMonoRet",false],["GMonoDif","http://www.portalfiscal.inf.br/nfag gMonoDif,omitempty","TMonofasiaGMonoDif",false],["VTotIBSMonoItem","http://www.portalfiscal.inf.br/nfag vTotIBSMonoItem","TDec1302RTC",false],["VTotCBSMonoItem","http://www.portalfiscal.inf.br/nfag vTotCBSMonoItem","TDec1302RTC",false]],"TMonofasiaGMonoDif":[["PDifIBS","http://www.portalfiscal.inf.br/nfag pDifIBS","TDec030204RTC",false],["VIBSMonoDif","http://www.portalfiscal.inf.br/nfag vIBSMonoDif","TDec1302RTC",false],["PDifCBS","http://www.portalfiscal.inf.br/nfag pDifCBS","TDec030204RTC",false],["VCBSMonoDif","http://www.portalfiscal.inf.br/nfag vCBSMonoDif","TDec1302RTC",false]],"TMonofasiaGMonoPadrao":[["QBCMono","http://www.portalfiscal.inf.br/nfag qBCMono","TDec1104RTC",false],["AdRemIBS","http://www.portalfiscal.inf.br/nfag adRemIBS","TDec030204RTC",false],["AdRemCBS","http://www.portalfiscal.inf.br/nfag adRemCBS","TDec030204RTC",false],["VIBSMono","http://www.portalfiscal.inf.br/nfag vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nfag vCBSMono","TDec1302RTC",false]],"TMonofasiaGMonoRet":[["QBCMonoRet","http://www.portalfiscal.inf.br/nfag qBCMonoRet","TDec1104RTC",false],["AdRemIBSRet","http://www.portalfiscal.inf.br/nfag adRemIBSRet","TDec030204RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/nfag vIBSMonoRet","TDec1302RTC",false],["AdRemCBSRet","http://www.portalfiscal.inf.br/nfag adRemCBSRet","TDec030204RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/nfag vCBSMonoRet","TDec1302RTC",false]],"TMonofasiaGMonoReten":[["QBCMonoReten","http://www.portalfiscal.inf.br/nfag qBCMonoReten","TDec1104RTC",false],["AdRemIBSReten","http://www.portalfiscal.inf.br/nfag adRemIBSReten","TDec030204RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nfag vIBSMonoReten","TDec1302RTC",false],["AdRemCBSReten","http://www.portalfiscal.inf.br/nfag adRemCBSReten","TDec030204RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nfag vCBSMonoReten","TDec1302RTC",false]],"TNFAg":[["InfNFAg","http://www.portalfiscal.inf.br/nfag infNFAg","TNFAgInfNFAg",false],["InfNFAgSupl","http://www.portalfiscal.inf.br/nfag infNFAgSupl","TNFAgInfNFAgSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TNFAgInfNFAg":[["Versao","versao,attr","TVerNFAg",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/nfag ide","TNFAgInfNFAgIde",false],["Emit","http://www.portalfiscal.inf.br/nfag emit","TNFAgInfNFAgEmit",false],["Dest","http://www.portalfiscal.inf.br/nfag dest","TNFAgInfNFAgDest",false],["Ligacao","http://www.portalfiscal.inf.br/nfag ligacao,omitempty","TNFAgInfNFAgLigacao",false],["GSub","http://www.portalfiscal.inf.br/nfag gSub,omitempty","TNFAgInfNFAgGSub",false],["GMed","http://www.portalfiscal.inf.br/nfag gMed,omitempty","TNFAgInfNFAgGMed",true],["GFatConjunto","http://www.portalfiscal.inf.br/nfag gFatConjunto,omitempty","TNFAgInfNFAgGFatConjunto",false],["Det","http://www.portalfiscal.inf.br/nfag det,omitempty","TNFAgInfNFAgDet",true],["Total","http://www.portalfiscal.inf.br/nfag total","TNFAgInfNFAgTotal",false],["PgtoVinc","http://www.portalfiscal.inf.br/nfag pgtoVinc,omitempty","TNFAgInfNFAgPgtoVinc",false],["GFat","http://www.portalfiscal.inf.br/nfag gFat,omitempty","TNFAgInfNFAgGFat",false],["GAgencia","http://www.portalfiscal.inf.br/nfag gAgencia,omitempty","TNFAgInfNFAgGAgencia",false],["GQualiAgua","http://www.portalfiscal.inf.br/nfag gQualiAgua,omitempty","TNFAgInfNFAgGQualiAgua",false],["AutXML","http://www.portalfiscal.inf.br/nfag autXML,omitempty","TNFAgInfNFAgAutXML",true],["InfAdic","http://www.portalfiscal.inf.br/nfag infAdic,omitempty","TNFAgInfNFAgInfAdic",false],["InfPAA","http://www.portalfiscal.inf.br/nfag infPAA,omitempty","TNFAgInfNFAgInfPAA",false],["GRespTec","http://www.portalfiscal.inf.br/nfag gRespTec,omitempty","TRespTec",false]],"TNFAgInfNFAgAutXML":[["CNPJ","http://www.portalfiscal.inf.br/nfag CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfag CPF,omitempty","TCPF",false]],"TNFAgInfNFAgDest":[["XNome","http://www.portalfiscal.inf.br/nfag xNome","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfag CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/nfag CPF,omitempty","TCPF",false],["IDOutros","http://www.portalfiscal.inf.br/nfag idOutros,omitempty","string",false],["IE","http://www.portalfiscal.inf.br/nfag IE,omitempty","TIeDest",false],["IM","http://www.portalfiscal.inf.br/nfag IM,omitempty","string",false],["CNIS","http://www.portalfiscal.inf.br/nfag cNIS,omitempty","string",false],["NB","http://www.portalfiscal.inf.br/nfag NB,omitempty","string",false],["XNomeAdicional","http://www.portalfiscal.inf.br/nfag xNomeAdicional,omitempty","string",false],["EnderDest","http://www.portalfiscal.inf.br/nfag enderDest","TEndeEmi",false]],"TNFAgInfNFAgDet":[["NItem","nItem,attr","string",false],["ChNFAgAnt","chNFAgAnt,attr,omitempty","TChDFe",false],["NItemAnt","nItemAnt,attr,omitempty","string",false],["GTarif","http://www.portalfiscal.inf.br/nfag gTarif,omitempty","TNFAgInfNFAgDetGTarif",true],["Prod","http://www.portalfiscal.inf.br/nfag prod,omitempty","TNFAgInfNFAgDetProd",false],["Imposto","http://www.portalfiscal.inf.br/nfag imposto,omitempty","TNFAgInfNFAgDetImposto",false],["GProcRef","http://www.portalfiscal.inf.br/nfag gProcRef,omitempty","TNFAgInfNFAgDetGProcRef",false],["InfAdProd","http://www.portalfiscal.inf.br/nfag infAdProd,omitempty","string",false],["GAgregadora","http://www.portalfiscal.inf.br/nfag gAgregadora,omitempty","TNFAgInfNFAgDetGAgregadora",false]],"TNFAgInfNFAgDetGAgregadora":[["CClass","http://www.portalfiscal.inf.br/nfag cClass","string",false],["VTotDFe","http://www.portalfiscal.inf.br/nfag vTotDFe","TDec1302",false]],"TNFAgInfNFAgDetGProcRef":[["VItem","http://www.portalfiscal.inf.br/nfag vItem","TDec13021310",false],["QFaturada","http://www.portalfiscal.inf.br/nfag qFaturada","TDec11001104",false],["VProd","http://www.portalfiscal.inf.br/nfag vProd","TDec13021310",false],["IndDevolucao","http://www.portalfiscal.inf.br/nfag indDevolucao,omitempty","string",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty","TNFAgInfNFAgDetGProcRefGIBSCBS",false],["GProc","http://www.portalfiscal.inf.br/nfag gProc,omitempty","TNFAgInfNFAgDetGProcRefGProc",true]],"TNFAgInfNFAgDetGProcRefGIBSCBS":[["VBC","http://www.portalfiscal.inf.br/nfag vBC","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfag vIBSUF","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfag vIBSMun","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfag vCBS","TDec1302RTC",false]],"TNFAgInfNFAgDetGProcRefGProc":[["TpProc","http://www.portalfiscal.inf.br/nfag tpProc","TProcessoAG",false],["NProcesso","http://www.portalfiscal.inf.br/nfag nProcesso","string",false]],"TNFAgInfNFAgDetGTarif":[["DIniTarif","http://www.portalfiscal.inf.br/nfag dIniTarif","TData",false],["DFimTarif","http://www.portalfiscal.inf.br/nfag dFimTarif,omitempty","TData",false],["NAto","http://www.portalfiscal.inf.br/nfag nAto","string",false],["AnoAto","http://www.portalfiscal.inf.br/nfag anoAto","string",false],["TpFaixaCons","http://www.portalfiscal.inf.br/nfag tpFaixaCons,omitempty","TFaixa",false]],"TNFAgInfNFAgDetImposto":[["IBSCBS","http://www.portalfiscal.inf.br/nfag IBSCBS","TTribNFAg",false],["PIS","http://www.portalfiscal.inf.br/nfag PIS,omitempty","TNFAgInfNFAgDetImpostoPIS",false],["COFINS","http://www.portalfiscal.inf.br/nfag COFINS,omitempty","TNFAgInfNFAgDetImpostoCOFINS",false],["RetTrib","http://www.portalfiscal.inf.br/nfag retTrib,omitempty","TNFAgInfNFAgDetImpostoRetTrib",false],["TFS","http://www.portalfiscal.inf.br/nfag TFS,omitempty","TNFAgInfNFAgDetImpostoTFS",false],["TFU","http://www.portalfiscal.inf.br/nfag TFU,omitempty","TNFAgInfNFAgDetImpostoTFU",false]],"TNFAgInfNFAgDetImpostoCOFINS":[["CST","http://www.portalfiscal.inf.br/nfag CST","string",false],["VBC","http://www.portalfiscal.inf.br/nfag vBC","TDec1302",false],["PCOFINS","http://www.portalfiscal.inf.br/nfag pCOFINS","TDec0302a04",false],["VCOFINS","http://www.portalfiscal.inf.br/nfag vCOFINS","TDec1302",false]],"TNFAgInfNFAgDetImpostoPIS":[["CST","http://www.portalfiscal.inf.br/nfag CST","string",false],["VBC","http://www.portalfiscal.inf.br/nfag vBC","TDec1302",false],["PPIS","http://www.portalfiscal.inf.br/nfag pPIS","TDec0302a04",false],["VPIS","http://www.portalfiscal.inf.br/nfag vPIS","TDec1302",false]],"TNFAgInfNFAgDetImpostoRetTrib":[["VRetPIS","http://www.portalfiscal.inf.br/nfag vRetPIS","TDec13021308",false],["VRetCOFINS","http://www.portalfiscal.inf.br/nfag vRetCofins","TDec13021308",false],["VRetCSLL","http://www.portalfiscal.inf.br/nfag vRetCSLL","TDec13021308",false],["VIRRF","http://www.portalfiscal.inf.br/nfag vIRRF","TDec13021308",false]],"TNFAgInfNFAgDetImpostoTFS":[["VBCTFS","http://www.portalfiscal.inf.br/nfag vBCTFS","TDec1302",false],["PTFS","http://www.portalfiscal.inf.br/nfag pTFS","TDec0302a04",false],["VTFS","http://www.portalfiscal.inf.br/nfag vTFS","TDec1302",false]],"TNFAgInfNFAgDetImpostoTFU":[["VBCTFU","http://www.portalfiscal.inf.br/nfag vBCTFU","TDec1302",false],["PTFU","http://www.portalfiscal.inf.br/nfag pTFU","TDec0302a04",false],["VTFU","http://www.portalfiscal.inf.br/nfag vTFU","TDec1302",false]],"TNFAgInfNFAgDetProd":[["IndOrigemQtd","http://www.portalfiscal.inf.br/nfag indOrigemQtd","TOrigemQtdAG",false],["GMedicao","http://www.portalfiscal.inf.br/nfag gMedicao,omitempty","TNFAgInfNFAgDetProdGMedicao",false],["CProd","http://www.portalfiscal.inf.br/nfag cProd","string",false],["XProd","http://www.portalfiscal.inf.br/nfag xProd","string",false],["CClass","http://www.portalfiscal.inf.br/nfag cClass","string",false],["TpCategoria","http://www.portalfiscal.inf.br/nfag tpCategoria,omitempty","TCategAG",false],["XCategoria","http://www.portalfiscal.inf.br/nfag xCategoria,omitempty","string",false],["QEconomias","http://www.portalfiscal.inf.br/nfag qEconomias,omitempty","string",false],["UMed","http://www.portalfiscal.inf.br/nfag uMed","string",false],["QFaturada","http://www.portalfiscal.inf.br/nfag qFaturada","TDec11001104",false],["VItem","http://www.portalfiscal.inf.br/nfag vItem","TDec13021310",false],["FatorPoluicao","http://www.portalfiscal.inf.br/nfag fatorPoluicao,omitempty","TDec11001104",false],["VProd","http://www.portalfiscal.inf.br/nfag vProd","TDec13021310",false],["VItemLiq","http://www.portalfiscal.inf.br/nfag vItemLiq,omitempty","TDec13021310",false],["VProdLiq","http://www.portalfiscal.inf.br/nfag vProdLiq,omitempty","TDec13021310",false],["IndDevolucao","http://www.portalfiscal.inf.br/nfag indDevolucao,omitempty","string",false],["GPagAntecipado","http://www.portalfiscal.inf.br/nfag gPagAntecipado,omitempty","TNFAgInfNFAgDetProdGPagAntecipado",false]],"TNFAgInfNFAgDetProdGMedicao":[["NMed","http://www.portalfiscal.inf.br/nfag nMed","string",false],["GMedida","http://www.portalfiscal.inf.br/nfag gMedida,omitempty","TMedidaAG",false],["TpMotNaoLeitura","http://www.portalfiscal.inf.br/nfag tpMotNaoLeitura,omitempty","TMotNaoLeitura",false]],"TNFAgInfNFAgDetProdGPagAntecipado":[["ChDFePagAnt","http://www.portalfiscal.inf.br/nfag chDFePagAnt","TChDFe",false],["NItemPagAnt","http://www.portalfiscal.inf.br/nfag nItemPagAnt,omitempty","string",false]],"TNFAgInfNFAgEmit":[["CNPJ","http://www.portalfiscal.inf.br/nfag CNPJ","TCNPJ",false],["IE","http://www.portalfiscal.inf.br/nfag IE,omitempty","TIe",false],["XNome","http://www.portalfiscal.inf.br/nfag xNome","string",false],["XFant","http://www.portalfiscal.inf.br/nfag xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/nfag enderEmit","TEndeEmi",false],["ISUFEmit","http://www.portalfiscal.inf.br/nfag ISUFEmit,omitempty","string",false]],"TNFAgInfNFAgGAgencia":[["Econ","http://www.portalfiscal.inf.br/nfag econ,omitempty","string",false],["EconAcumulada","http://www.portalfiscal.inf.br/nfag econAcumulada,omitempty","string",false],["SPrestador","http://www.portalfiscal.inf.br/nfag sPrestador,omitempty","string",false],["DEmissSelo","http://www.portalfiscal.inf.br/nfag dEmissSelo,omitempty","TData",false],["SRegulador","http://www.portalfiscal.inf.br/nfag sRegulador,omitempty","string",false],["NAgenciaAtend","http://www.portalfiscal.inf.br/nfag nAgenciaAtend","string",false],["EnderAgenciaAtend","http://www.portalfiscal.inf.br/nfag enderAgenciaAtend","string",false],["GHistCons","http://www.portalfiscal.inf.br/nfag gHistCons,omitempty","TNFAgInfNFAgGAgenciaGHistCons",true]],"TNFAgInfNFAgGAgenciaGHistCons":[["XHistorico","http://www.portalfiscal.inf.br/nfag xHistorico","string",false],["GCons","http://www.portalfiscal.inf.br/nfag gCons,omitempty","TNFAgInfNFAgGAgenciaGHistConsGCons",true],["MedMensal","http://www.portalfiscal.inf.br/nfag medMensal","TDec13021304",false]],"TNFAgInfNFAgGAgenciaGHistConsGCons":[["CompetFat","http://www.portalfiscal.inf.br/nfag CompetFat","TCompet",false],["UMed","http://www.portalfiscal.inf.br/nfag uMed","TUMedAG",false],["QtdDias","http://www.portalfiscal.inf.br/nfag qtdDias","string",false],["MedDiaria","http://www.portalfiscal.inf.br/nfag medDiaria,omitempty","TDec13021304",false],["Consumo","http://www.portalfiscal.inf.br/nfag consumo,omitempty","TDec1302",false],["VolFat","http://www.portalfiscal.inf.br/nfag volFat","TDec1302",false]],"TNFAgInfNFAgGFat":[["CompetFat","http://www.portalfiscal.inf.br/nfag CompetFat","TCompet",false],["DVencFat","http://www.portalfiscal.inf.br/nfag dVencFat","TData",false],["DApresFat","http://www.portalfiscal.inf.br/nfag dApresFat,omitempty","TData",false],["DProxLeitura","http://www.portalfiscal.inf.br/nfag dProxLeitura","TData",false],["NFat","http://www.portalfiscal.inf.br/nfag nFat,omitempty","string",false],["CodBarras","http://www.portalfiscal.inf.br/nfag codBarras","string",false],["CodDebAuto","http://www.portalfiscal.inf.br/nfag codDebAuto,omitempty","string",false],["CodBanco","http://www.portalfiscal.inf.br/nfag codBanco,omitempty","string",false],["CodAgencia","http://www.portalfiscal.inf.br/nfag codAgencia,omitempty","string",false],["EnderCorresp","http://www.portalfiscal.inf.br/nfag enderCorresp,omitempty","TEndeEmi",false],["GPIX","http://www.portalfiscal.inf.br/nfag gPIX,omitempty","TNFAgInfNFAgGFatGPIX",false]],"TNFAgInfNFAgGFatConjunto":[["ChNFAgFat","http://www.portalfiscal.inf.br/nfag chNFAgFat","TChDFe",false]],"TNFAgInfNFAgGFatGPIX":[["URLQRCodePIX","http://www.portalfiscal.inf.br/nfag urlQRCodePIX","string",false]],"TNFAgInfNFAgGMed":[["NMed","nMed,attr","string",false],["IDMedidor","http://www.portalfiscal.inf.br/nfag idMedidor","string",false],["DMedAnt","http://www.portalfiscal.inf.br/nfag dMedAnt","TData",false],["DMedAtu","http://www.portalfiscal.inf.br/nfag dMedAtu","TData",false]],"TNFAgInfNFAgGQualiAgua":[["CompetAnalise","http://www.portalfiscal.inf.br/nfag CompetAnalise","TCompet",false],["GAnalise","http://www.portalfiscal.inf.br/nfag gAnalise,omitempty","TNFAgInfNFAgGQualiAguaGAnalise",true],["Conclusao","http://www.portalfiscal.inf.br/nfag Conclusao,omitempty","string",false],["CProcesso","http://www.portalfiscal.inf.br/nfag cProcesso,omitempty","string",false],["SistemaAbast","http://www.portalfiscal.inf.br/nfag SistemaAbast,omitempty","string",false]],"TNFAgInfNFAgGQualiAguaGAnalise":[["XItemAnalisado","http://www.portalfiscal.inf.br/nfag xItemAnalisado","string",false],["NAmostraMinima","http://www.portalfiscal.inf.br/nfag nAmostraMinima,omitempty","string",false],["NAmostraAnalisada","http://www.portalfiscal.inf.br/nfag nAmostraAnalisada,omitempty","string",false],["NAmostraFPadrao","http://www.portalfiscal.inf.br/nfag nAmostraFPadrao,omitempty","string",false],["NAmostraDPadrao","http://www.portalfiscal.inf.br/nfag nAmostraDPadrao,omitempty","string",false],["NMediaMensal","http://www.portalfiscal.inf.br/nfag nMediaMensal,omitempty","string",false],["XValorReferencia","http://www.portalfiscal.inf.br/nfag xValorReferencia,omitempty","string",false]],"TNFAgInfNFAgGSub":[["ChNFAg","http://www.portalfiscal.inf.br/nfag chNFAg","TChDFe",false],["MotSub","http://www.portalfiscal.inf.br/nfag motSub","TMotSubAG",false]],"TNFAgInfNFAgIde":[["CUF","http://www.portalfiscal.inf.br/nfag cUF","TCodUFIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/nfag tpAmb","TAmb",false],["Mod","http://www.portalfiscal.inf.br/nfag mod","TModNFAg",false],["Serie","http://www.portalfiscal.inf.br/nfag serie","TSerie",false],["NNF","http://www.portalfiscal.inf.br/nfag nNF","TNF",false],["CNF","http://www.portalfiscal.inf.br/nfag cNF","string",false],["CDV","http://www.portalfiscal.inf.br/nfag cDV","string",false],["DhEmi","http://www.portalfiscal.inf.br/nfag dhEmi","TDateTimeUTC",false],["TpEmis","http://www.portalfiscal.inf.br/nfag tpEmis","TtpEmis",false],["NSiteAutoriz","http://www.portalfiscal.inf.br/nfag nSiteAutoriz","string",false],["CMunFG","http://www.portalfiscal.inf.br/nfag cMunFG","TCodMunIBGE",false],["FinNFAg","http://www.portalfiscal.inf.br/nfag finNFAg","TFinNFAg",false],["TpFat","http://www.portalfiscal.inf.br/nfag tpFat","TFatNFAg",false],["VerProc","http://www.portalfiscal.inf.br/nfag verProc","string",false],["DhCont","http://www.portalfiscal.inf.br/nfag dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/nfag xJust,omitempty","string",false],["GCompraGov","http://www.portalfiscal.inf.br/nfag gCompraGov,omitempty","TCompraGovReduzido",false],["TpPagAnt","http://www.portalfiscal.inf.br/nfag tpPagAnt,omitempty","TPagAnt",false]],"TNFAgInfNFAgInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/nfag infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/nfag infCpl,omitempty","string",true]],"TNFAgInfNFAgInfPAA":[["CNPJPAA","http://www.portalfiscal.inf.br/nfag CNPJPAA","TCNPJ",false]],"TNFAgInfNFAgLigacao":[["IDLigacao","http://www.portalfiscal.inf.br/nfag idLigacao","string",false],["IDCodCliente","http://www.portalfiscal.inf.br/nfag idCodCliente,omitempty","string",false],["TpLigacao","http://www.portalfiscal.inf.br/nfag tpLigacao","TLigacao",false],["LatGPS","http://www.portalfiscal.inf.br/nfag latGPS","TLatitude",false],["LongGPS","http://www.portalfiscal.inf.br/nfag longGPS","TLongitude",false],["CodRoteiroLeitura","http://www.portalfiscal.inf.br/nfag codRoteiroLeitura,omitempty","string",false]],"TNFAgInfNFAgPgtoVinc":[["Pgto","http://www.portalfiscal.inf.br/nfag pgto,omitempty","TPagamentoRTC",true]],"TNFAgInfNFAgSupl":[["QRCodNFAg","http://www.portalfiscal.inf.br/nfag qrCodNFAg","string",false]],"TNFAgInfNFAgTotal":[["VProd","http://www.portalfiscal.inf.br/nfag vProd","TDec1302",false],["VProdLiq","http://www.portalfiscal.inf.br/nfag vProdLiq,omitempty","TDec1302",false],["VRetTribTot","http://www.portalfiscal.inf.br/nfag vRetTribTot","TNFAgInfNFAgTotalVRetTribTot",false],["VCOFINS","http://www.portalfiscal.inf.br/nfag vCOFINS","TDec1302",false],["VPIS","http://www.portalfiscal.inf.br/nfag vPIS","TDec1302",false],["VTFS","http://www.portalfiscal.inf.br/nfag vTFS","TDec1302",false],["VTFU","http://www.portalfiscal.inf.br/nfag vTFU","TDec1302",false],["VNF","http://www.portalfiscal.inf.br/nfag vNF","TDec1302",false],["IBSCBSTot","http://www.portalfiscal.inf.br/nfag IBSCBSTot","TIBSCBSTot",false],["VTotDFe","http://www.portalfiscal.inf.br/nfag vTotDFe","TDec1302",false]],"TNFAgInfNFAgTotalVRetTribTot":[["VRetPIS","http://www.portalfiscal.inf.br/nfag vRetPIS","TDec1302",false],["VRetCOFINS","http://www.portalfiscal.inf.br/nfag vRetCofins","TDec1302",false],["VRetCSLL","http://www.portalfiscal.inf.br/nfag vRetCSLL","TDec1302",false],["VIRRF","http://www.portalfiscal.inf.br/nfag vIRRF","TDec1302",false]],"TPagRef":[["RefDFe","http://www.portalfiscal.inf.br/nfag refDFe,omitempty","TChDFeRTC",true]],"TPagamentoRTC":[["NPag","nPag,attr","string",false],["IDTransacao","idTransacao,attr","string",false],["TpMeioPgto","http://www.portalfiscal.inf.br/nfag tpMeioPgto","string",false],["CNPJReceb","http://www.portalfiscal.inf.br/nfag CNPJReceb","TCNPJRTC",false],["CNPJBasePSP","http://www.portalfiscal.inf.br/nfag CNPJBasePSP","TCNPJBaseRTC",false]],"TProtNFAg":[["Versao","versao,attr","TVerNFAg",false],["InfProt","http://www.portalfiscal.inf.br/nfag infProt","TProtNFAgInfProt",false],["InfFisco","http://www.portalfiscal.inf.br/nfag infFisco,omitempty","TProtNFAgInfFisco",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtNFAgInfFisco":[["CMsg","http://www.portalfiscal.inf.br/nfag cMsg","string",false],["XMsg","http://www.portalfiscal.inf.br/nfag xMsg","TMotivo",false]],"TProtNFAgInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/nfag tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nfag verAplic","TVerAplic",false],["ChNFAg","http://www.portalfiscal.inf.br/nfag chNFAg","TChDFe",false],["DhRecbto","http://www.portalfiscal.inf.br/nfag dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/nfag nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/nfag digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/nfag cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/nfag xMotivo","TMotivo",false]],"TRed":[["PRedAliq","http://www.portalfiscal.inf.br/nfag pRedAliq","TDec030204RTC",false],["PAliqEfet","http://www.portalfiscal.inf.br/nfag pAliqEfet","TDec030204RTC",false]],"TRespTec":[["CNPJ","http://www.portalfiscal.inf.br/nfag CNPJ","TCNPJ",false],["XContato","http://www.portalfiscal.inf.br/nfag xContato","string",false],["Email","http://www.portalfiscal.inf.br/nfag email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/nfag fone","string",false],["IDCSRT","http://www.portalfiscal.inf.br/nfag idCSRT,omitempty","string",false],["HashCSRT","http://www.portalfiscal.inf.br/nfag hashCSRT,omitempty","string",false]],"TRetNFAg":[["Versao","versao,attr","TVerNFAg",false],["TpAmb","http://www.portalfiscal.inf.br/nfag tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/nfag cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/nfag verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/nfag cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/nfag xMotivo","TMotivo",false],["ProtNFAg","http://www.portalfiscal.inf.br/nfag protNFAg,omitempty","TProtNFAg",false]],"TTotalSN":[["VRBSNTot","http://www.portalfiscal.inf.br/nfag vRBSNTot","TDec1302RTC",false],["VIBSSNTot","http://www.portalfiscal.inf.br/nfag vIBSSNTot,omitempty","TDec1302RTC",false],["VIBSSNtotPendSusp","http://www.portalfiscal.inf.br/nfag vIBSSNtotPendSusp,omitempty","TDec1302RTC",false],["VCBSSNTot","http://www.portalfiscal.inf.br/nfag vCBSSNTot,omitempty","TDec1302RTC",false],["VCBSSNtotPendSusp","http://www.portalfiscal.inf.br/nfag vCBSSNtotPendSusp,omitempty","TDec1302RTC",false]],"TTransfCred":[["VIBS","http://www.portalfiscal.inf.br/nfag vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfag vCBS","TDec1302RTC",false]],"TTribBPe":[["CST","http://www.portalfiscal.inf.br/nfag CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfag cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfag indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty","TEstornoCred",false]],"TTribCTe":[["CST","http://www.portalfiscal.inf.br/nfag CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfag cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfag indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty","TEstornoCred",false]],"TTribCompraGov":[["PAliqIBSUF","http://www.portalfiscal.inf.br/nfag pAliqIBSUF","TDec030204RTC",false],["VTribIBSUF","http://www.portalfiscal.inf.br/nfag vTribIBSUF","TDec1302RTC",false],["PAliqIBSMun","http://www.portalfiscal.inf.br/nfag pAliqIBSMun","TDec030204RTC",false],["VTribIBSMun","http://www.portalfiscal.inf.br/nfag vTribIBSMun","TDec1302RTC",false],["PAliqCBS","http://www.portalfiscal.inf.br/nfag pAliqCBS","TDec030204RTC",false],["VTribCBS","http://www.portalfiscal.inf.br/nfag vTribCBS","TDec1302RTC",false]],"TTribItemSN":[["NItem","nItem,attr","string",false],["VRBSNItem","http://www.portalfiscal.inf.br/nfag vRBSNItem","TDec1302RTC",false],["TpRBSN","http://www.portalfiscal.inf.br/nfag tpRBSN","TRBSN",false],["PIBSSN","http://www.portalfiscal.inf.br/nfag pIBSSN,omitempty","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/nfag vIBSSN,omitempty","TDec1302RTC",false],["PCBSSN","http://www.portalfiscal.inf.br/nfag pCBSSN,omitempty","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/nfag vCBSSN,omitempty","TDec1302RTC",false],["VIBSPendSusp","http://www.portalfiscal.inf.br/nfag vIBSPendSusp,omitempty","TDec1302RTC",false],["VCBSPendSusp","http://www.portalfiscal.inf.br/nfag vCBSPendSusp,omitempty","TDec1302RTC",false]],"TTribNF3e":[["CST","http://www.portalfiscal.inf.br/nfag CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfag cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfag indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFAg":[["CST","http://www.portalfiscal.inf.br/nfag CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfag cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfag indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFCe":[["CST","http://www.portalfiscal.inf.br/nfag CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfag cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfag indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/nfag gIBSCBSMono,omitempty","TMonofasia",false]],"TTribNFCom":[["CST","http://www.portalfiscal.inf.br/nfag CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfag cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfag indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFGas":[["CST","http://www.portalfiscal.inf.br/nfag CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfag cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfag indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFe":[["CST","http://www.portalfiscal.inf.br/nfag CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfag cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfag indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/nfag gIBSCBSMono,omitempty","TMonofasia",false],["GTransfCred","http://www.portalfiscal.inf.br/nfag gTransfCred,omitempty","TTransfCred",false],["GAjusteCompet","http://www.portalfiscal.inf.br/nfag gAjusteCompet,omitempty","TAjusteCompet",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty","TEstornoCred",false],["GCredPresOper","http://www.portalfiscal.inf.br/nfag gCredPresOper,omitempty","TCredPresOper",false],["GCredPresIBSZFM","http://www.portalfiscal.inf.br/nfag gCredPresIBSZFM,omitempty","TCredPresIBSZFM",false]],"TTribRegular":[["CSTReg","http://www.portalfiscal.inf.br/nfag CSTReg","TCST",false],["CClassTribReg","http://www.portalfiscal.inf.br/nfag cClassTribReg","TcClassTrib",false],["PAliqEfetRegIBSUF","http://www.portalfiscal.inf.br/nfag pAliqEfetRegIBSUF","TDec030204RTC",false],["VTribRegIBSUF","http://www.portalfiscal.inf.br/nfag vTribRegIBSUF","TDec1302RTC",false],["PAliqEfetRegIBSMun","http://www.portalfiscal.inf.br/nfag pAliqEfetRegIBSMun","TDec030204RTC",false],["VTribRegIBSMun","http://www.portalfiscal.inf.br/nfag vTribRegIBSMun","TDec1302RTC",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfag pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfag vTribRegCBS","TDec1302RTC",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]}"##;
