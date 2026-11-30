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
pub type TAjusteNFComAnt = std::string::String;
pub type TAjusteNFComAntV2 = std::string::String;
pub type TAmb = std::string::String;
pub type TAssinante = std::string::String;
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
pub type TCRT = std::string::String;
pub type TCST = std::string::String;
pub type TCFOP = std::string::String;
pub type TChDFe = std::string::String;
pub type TChDFeRTC = std::string::String;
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
pub struct TEndeDest {
    pub XLgr: std::string::String,
    pub Nro: std::string::String,
    pub XCpl: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XBairro: std::string::String,
    pub CMun: TCodMunIBGE,
    pub XMun: std::string::String,
    pub CEP: std::string::String,
    pub UF: TUF,
    pub CPais: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XPais: std::option::Option<std::boxed::Box<std::string::String>>,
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
#[derive(Debug, Clone, Default)]
pub struct TEndeEmi {
    pub XLgr: std::string::String,
    pub Nro: std::string::String,
    pub XCpl: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XBairro: std::string::String,
    pub CMun: TCodMunIBGE,
    pub XMun: std::string::String,
    pub CEP: std::string::String,
    pub UF: TUF,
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
pub struct TEnviNFCom {
    pub Versao: TVerNFCom,
    pub IDLote: TIDLote,
    pub NFCom: std::vec::Vec<TNFCom>,
}
impl crate::XmlValue for TEnviNFCom {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            IDLote: crate::XmlValue::read_value(&_value["IDLote"])?,
            NFCom: crate::XmlValue::read_value(&_value["NFCom"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("IDLote".to_owned(), crate::XmlValue::write_value(&self.IDLote));
        fields.insert("NFCom".to_owned(), crate::XmlValue::write_value(&self.NFCom));
        serde_json::Value::Object(fields)
    }
}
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
pub type TFatNFCom = std::string::String;
pub type TFinNFCom = std::string::String;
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
pub struct TIBSCBSTotGTribSN {
    pub VIBSSN: TDec1302RTC,
    pub VCBSSN: TDec1302RTC,
}
impl crate::XmlValue for TIBSCBSTotGTribSN {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VIBSSN: crate::XmlValue::read_value(&_value["VIBSSN"])?,
            VCBSSN: crate::XmlValue::read_value(&_value["VCBSSN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VIBSSN".to_owned(), crate::XmlValue::write_value(&self.VIBSSN));
        fields.insert("VCBSSN".to_owned(), crate::XmlValue::write_value(&self.VCBSSN));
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
    pub GTribSN: std::option::Option<std::boxed::Box<TIBSCBSTotGTribSN>>,
    pub GEstornoCred: std::option::Option<std::boxed::Box<TIBSCBSTotGEstornoCred>>,
}
impl crate::XmlValue for TIBSCBSTot {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCIBSCBS: crate::XmlValue::read_value(&_value["VBCIBSCBS"])?,
            GIBS: crate::XmlValue::read_value(&_value["GIBS"])?,
            GCBS: crate::XmlValue::read_value(&_value["GCBS"])?,
            GTribSN: crate::XmlValue::read_value(&_value["GTribSN"])?,
            GEstornoCred: crate::XmlValue::read_value(&_value["GEstornoCred"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCIBSCBS".to_owned(), crate::XmlValue::write_value(&self.VBCIBSCBS));
        fields.insert("GIBS".to_owned(), crate::XmlValue::write_value(&self.GIBS));
        fields.insert("GCBS".to_owned(), crate::XmlValue::write_value(&self.GCBS));
        fields.insert("GTribSN".to_owned(), crate::XmlValue::write_value(&self.GTribSN));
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
pub type TIDLote = std::string::String;
pub type TIe = std::string::String;
pub type TIeDest = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TImpICMS00 {
    pub CST: std::string::String,
    pub VBC: TDec1302,
    pub PICMS: TDec0302,
    pub VICMS: TDec1302,
    pub PFCP: std::option::Option<std::boxed::Box<TDec0302a04Opc>>,
    pub VFCP: std::option::Option<std::boxed::Box<TDec1302>>,
}
impl crate::XmlValue for TImpICMS00 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            PICMS: crate::XmlValue::read_value(&_value["PICMS"])?,
            VICMS: crate::XmlValue::read_value(&_value["VICMS"])?,
            PFCP: crate::XmlValue::read_value(&_value["PFCP"])?,
            VFCP: crate::XmlValue::read_value(&_value["VFCP"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("PICMS".to_owned(), crate::XmlValue::write_value(&self.PICMS));
        fields.insert("VICMS".to_owned(), crate::XmlValue::write_value(&self.VICMS));
        fields.insert("PFCP".to_owned(), crate::XmlValue::write_value(&self.PFCP));
        fields.insert("VFCP".to_owned(), crate::XmlValue::write_value(&self.VFCP));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TImpICMS20 {
    pub CST: std::string::String,
    pub PRedBC: TDec0302Opc,
    pub VBC: TDec1302,
    pub PICMS: TDec0302,
    pub VICMS: TDec1302,
    pub VICMSDeson: std::option::Option<std::boxed::Box<TDec1302>>,
    pub CBenef: std::option::Option<std::boxed::Box<std::string::String>>,
    pub PFCP: std::option::Option<std::boxed::Box<TDec0302a04Opc>>,
    pub VFCP: std::option::Option<std::boxed::Box<TDec1302>>,
}
impl crate::XmlValue for TImpICMS20 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            PRedBC: crate::XmlValue::read_value(&_value["PRedBC"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            PICMS: crate::XmlValue::read_value(&_value["PICMS"])?,
            VICMS: crate::XmlValue::read_value(&_value["VICMS"])?,
            VICMSDeson: crate::XmlValue::read_value(&_value["VICMSDeson"])?,
            CBenef: crate::XmlValue::read_value(&_value["CBenef"])?,
            PFCP: crate::XmlValue::read_value(&_value["PFCP"])?,
            VFCP: crate::XmlValue::read_value(&_value["VFCP"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("PRedBC".to_owned(), crate::XmlValue::write_value(&self.PRedBC));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("PICMS".to_owned(), crate::XmlValue::write_value(&self.PICMS));
        fields.insert("VICMS".to_owned(), crate::XmlValue::write_value(&self.VICMS));
        fields.insert("VICMSDeson".to_owned(), crate::XmlValue::write_value(&self.VICMSDeson));
        fields.insert("CBenef".to_owned(), crate::XmlValue::write_value(&self.CBenef));
        fields.insert("PFCP".to_owned(), crate::XmlValue::write_value(&self.PFCP));
        fields.insert("VFCP".to_owned(), crate::XmlValue::write_value(&self.VFCP));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TImpICMS40 {
    pub CST: std::string::String,
    pub VICMSDeson: std::option::Option<std::boxed::Box<TDec1302>>,
    pub CBenef: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TImpICMS40 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            VICMSDeson: crate::XmlValue::read_value(&_value["VICMSDeson"])?,
            CBenef: crate::XmlValue::read_value(&_value["CBenef"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("VICMSDeson".to_owned(), crate::XmlValue::write_value(&self.VICMSDeson));
        fields.insert("CBenef".to_owned(), crate::XmlValue::write_value(&self.CBenef));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TImpICMS51 {
    pub CST: std::string::String,
    pub VICMSDeson: std::option::Option<std::boxed::Box<TDec1302>>,
    pub CBenef: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TImpICMS51 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            VICMSDeson: crate::XmlValue::read_value(&_value["VICMSDeson"])?,
            CBenef: crate::XmlValue::read_value(&_value["CBenef"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("VICMSDeson".to_owned(), crate::XmlValue::write_value(&self.VICMSDeson));
        fields.insert("CBenef".to_owned(), crate::XmlValue::write_value(&self.CBenef));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TImpICMS90 {
    pub CST: std::string::String,
    pub VBC: std::option::Option<std::boxed::Box<TDec1302>>,
    pub PICMS: std::option::Option<std::boxed::Box<TDec0302>>,
    pub VICMS: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VICMSDeson: std::option::Option<std::boxed::Box<TDec1302>>,
    pub CBenef: std::option::Option<std::boxed::Box<std::string::String>>,
    pub PFCP: std::option::Option<std::boxed::Box<TDec0302a04Opc>>,
    pub VFCP: std::option::Option<std::boxed::Box<TDec1302>>,
}
impl crate::XmlValue for TImpICMS90 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            PICMS: crate::XmlValue::read_value(&_value["PICMS"])?,
            VICMS: crate::XmlValue::read_value(&_value["VICMS"])?,
            VICMSDeson: crate::XmlValue::read_value(&_value["VICMSDeson"])?,
            CBenef: crate::XmlValue::read_value(&_value["CBenef"])?,
            PFCP: crate::XmlValue::read_value(&_value["PFCP"])?,
            VFCP: crate::XmlValue::read_value(&_value["VFCP"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("PICMS".to_owned(), crate::XmlValue::write_value(&self.PICMS));
        fields.insert("VICMS".to_owned(), crate::XmlValue::write_value(&self.VICMS));
        fields.insert("VICMSDeson".to_owned(), crate::XmlValue::write_value(&self.VICMSDeson));
        fields.insert("CBenef".to_owned(), crate::XmlValue::write_value(&self.CBenef));
        fields.insert("PFCP".to_owned(), crate::XmlValue::write_value(&self.PFCP));
        fields.insert("VFCP".to_owned(), crate::XmlValue::write_value(&self.VFCP));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TImpICMSSN {
    pub CST: std::string::String,
    pub IndSN: std::string::String,
}
impl crate::XmlValue for TImpICMSSN {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            IndSN: crate::XmlValue::read_value(&_value["IndSN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("IndSN".to_owned(), crate::XmlValue::write_value(&self.IndSN));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TImpGICMSPrevistoPagtoAntecip {
    pub VICMSPrevisto: TDec1302,
}
impl crate::XmlValue for TImpGICMSPrevistoPagtoAntecip {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VICMSPrevisto: crate::XmlValue::read_value(&_value["VICMSPrevisto"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VICMSPrevisto".to_owned(), crate::XmlValue::write_value(&self.VICMSPrevisto));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TImpICMSUFDest {
    pub CUFDest: TCodUFIBGE,
    pub VBCUFDest: TDec1302,
    pub PFCPUFDest: TDec0302,
    pub PICMSUFDest: TDec0302,
    pub VFCPUFDest: TDec1302,
    pub VICMSUFDest: TDec1302,
    pub VICMSUFEmi: TDec1302,
    pub CBenefUFDest: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TImpICMSUFDest {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CUFDest: crate::XmlValue::read_value(&_value["CUFDest"])?,
            VBCUFDest: crate::XmlValue::read_value(&_value["VBCUFDest"])?,
            PFCPUFDest: crate::XmlValue::read_value(&_value["PFCPUFDest"])?,
            PICMSUFDest: crate::XmlValue::read_value(&_value["PICMSUFDest"])?,
            VFCPUFDest: crate::XmlValue::read_value(&_value["VFCPUFDest"])?,
            VICMSUFDest: crate::XmlValue::read_value(&_value["VICMSUFDest"])?,
            VICMSUFEmi: crate::XmlValue::read_value(&_value["VICMSUFEmi"])?,
            CBenefUFDest: crate::XmlValue::read_value(&_value["CBenefUFDest"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CUFDest".to_owned(), crate::XmlValue::write_value(&self.CUFDest));
        fields.insert("VBCUFDest".to_owned(), crate::XmlValue::write_value(&self.VBCUFDest));
        fields.insert("PFCPUFDest".to_owned(), crate::XmlValue::write_value(&self.PFCPUFDest));
        fields.insert("PICMSUFDest".to_owned(), crate::XmlValue::write_value(&self.PICMSUFDest));
        fields.insert("VFCPUFDest".to_owned(), crate::XmlValue::write_value(&self.VFCPUFDest));
        fields.insert("VICMSUFDest".to_owned(), crate::XmlValue::write_value(&self.VICMSUFDest));
        fields.insert("VICMSUFEmi".to_owned(), crate::XmlValue::write_value(&self.VICMSUFEmi));
        fields.insert("CBenefUFDest".to_owned(), crate::XmlValue::write_value(&self.CBenefUFDest));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TImpPIS {
    pub CST: std::string::String,
    pub VBC: TDec1302,
    pub PPIS: TDec0302a04,
    pub VPIS: TDec1302,
}
impl crate::XmlValue for TImpPIS {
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
pub struct TImpCOFINS {
    pub CST: std::string::String,
    pub VBC: TDec1302,
    pub PCOFINS: TDec0302a04,
    pub VCOFINS: TDec1302,
}
impl crate::XmlValue for TImpCOFINS {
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
pub struct TImpFUST {
    pub VBC: TDec1302,
    pub PFUST: TDec0302a04,
    pub VFUST: TDec1302,
}
impl crate::XmlValue for TImpFUST {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            PFUST: crate::XmlValue::read_value(&_value["PFUST"])?,
            VFUST: crate::XmlValue::read_value(&_value["VFUST"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("PFUST".to_owned(), crate::XmlValue::write_value(&self.PFUST));
        fields.insert("VFUST".to_owned(), crate::XmlValue::write_value(&self.VFUST));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TImpFUNTTEL {
    pub VBC: TDec1302,
    pub PFUNTTEL: TDec0302a04,
    pub VFUNTTEL: TDec1302,
}
impl crate::XmlValue for TImpFUNTTEL {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            PFUNTTEL: crate::XmlValue::read_value(&_value["PFUNTTEL"])?,
            VFUNTTEL: crate::XmlValue::read_value(&_value["VFUNTTEL"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("PFUNTTEL".to_owned(), crate::XmlValue::write_value(&self.PFUNTTEL));
        fields.insert("VFUNTTEL".to_owned(), crate::XmlValue::write_value(&self.VFUNTTEL));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TImpRetTrib {
    pub VRetPIS: TDec13021308,
    pub VRetCOFINS: TDec13021308,
    pub VRetCSLL: TDec13021308,
    pub VBCIRRF: TDec13021308,
    pub VIRRF: TDec13021308,
}
impl crate::XmlValue for TImpRetTrib {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VRetPIS: crate::XmlValue::read_value(&_value["VRetPIS"])?,
            VRetCOFINS: crate::XmlValue::read_value(&_value["VRetCOFINS"])?,
            VRetCSLL: crate::XmlValue::read_value(&_value["VRetCSLL"])?,
            VBCIRRF: crate::XmlValue::read_value(&_value["VBCIRRF"])?,
            VIRRF: crate::XmlValue::read_value(&_value["VIRRF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VRetPIS".to_owned(), crate::XmlValue::write_value(&self.VRetPIS));
        fields.insert("VRetCOFINS".to_owned(), crate::XmlValue::write_value(&self.VRetCOFINS));
        fields.insert("VRetCSLL".to_owned(), crate::XmlValue::write_value(&self.VRetCSLL));
        fields.insert("VBCIRRF".to_owned(), crate::XmlValue::write_value(&self.VBCIRRF));
        fields.insert("VIRRF".to_owned(), crate::XmlValue::write_value(&self.VIRRF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TImp {
    pub ICMS00: std::option::Option<std::boxed::Box<TImpICMS00>>,
    pub ICMS20: std::option::Option<std::boxed::Box<TImpICMS20>>,
    pub ICMS40: std::option::Option<std::boxed::Box<TImpICMS40>>,
    pub ICMS51: std::option::Option<std::boxed::Box<TImpICMS51>>,
    pub ICMS90: std::option::Option<std::boxed::Box<TImpICMS90>>,
    pub ICMSSN: std::option::Option<std::boxed::Box<TImpICMSSN>>,
    pub GICMSPrevistoPagtoAntecip: std::option::Option<std::boxed::Box<TImpGICMSPrevistoPagtoAntecip>>,
    pub ICMSUFDest: std::vec::Vec<TImpICMSUFDest>,
    pub IndSemCST: std::option::Option<std::boxed::Box<std::string::String>>,
    pub PIS: std::option::Option<std::boxed::Box<TImpPIS>>,
    pub COFINS: std::option::Option<std::boxed::Box<TImpCOFINS>>,
    pub FUST: std::option::Option<std::boxed::Box<TImpFUST>>,
    pub FUNTTEL: std::option::Option<std::boxed::Box<TImpFUNTTEL>>,
    pub RetTrib: std::option::Option<std::boxed::Box<TImpRetTrib>>,
    pub IBSCBS: std::option::Option<std::boxed::Box<TTribNFCom>>,
}
impl crate::XmlValue for TImp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ICMS00: crate::XmlValue::read_value(&_value["ICMS00"])?,
            ICMS20: crate::XmlValue::read_value(&_value["ICMS20"])?,
            ICMS40: crate::XmlValue::read_value(&_value["ICMS40"])?,
            ICMS51: crate::XmlValue::read_value(&_value["ICMS51"])?,
            ICMS90: crate::XmlValue::read_value(&_value["ICMS90"])?,
            ICMSSN: crate::XmlValue::read_value(&_value["ICMSSN"])?,
            GICMSPrevistoPagtoAntecip: crate::XmlValue::read_value(&_value["GICMSPrevistoPagtoAntecip"])?,
            ICMSUFDest: crate::XmlValue::read_value(&_value["ICMSUFDest"])?,
            IndSemCST: crate::XmlValue::read_value(&_value["IndSemCST"])?,
            PIS: crate::XmlValue::read_value(&_value["PIS"])?,
            COFINS: crate::XmlValue::read_value(&_value["COFINS"])?,
            FUST: crate::XmlValue::read_value(&_value["FUST"])?,
            FUNTTEL: crate::XmlValue::read_value(&_value["FUNTTEL"])?,
            RetTrib: crate::XmlValue::read_value(&_value["RetTrib"])?,
            IBSCBS: crate::XmlValue::read_value(&_value["IBSCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ICMS00".to_owned(), crate::XmlValue::write_value(&self.ICMS00));
        fields.insert("ICMS20".to_owned(), crate::XmlValue::write_value(&self.ICMS20));
        fields.insert("ICMS40".to_owned(), crate::XmlValue::write_value(&self.ICMS40));
        fields.insert("ICMS51".to_owned(), crate::XmlValue::write_value(&self.ICMS51));
        fields.insert("ICMS90".to_owned(), crate::XmlValue::write_value(&self.ICMS90));
        fields.insert("ICMSSN".to_owned(), crate::XmlValue::write_value(&self.ICMSSN));
        fields.insert("GICMSPrevistoPagtoAntecip".to_owned(), crate::XmlValue::write_value(&self.GICMSPrevistoPagtoAntecip));
        fields.insert("ICMSUFDest".to_owned(), crate::XmlValue::write_value(&self.ICMSUFDest));
        fields.insert("IndSemCST".to_owned(), crate::XmlValue::write_value(&self.IndSemCST));
        fields.insert("PIS".to_owned(), crate::XmlValue::write_value(&self.PIS));
        fields.insert("COFINS".to_owned(), crate::XmlValue::write_value(&self.COFINS));
        fields.insert("FUST".to_owned(), crate::XmlValue::write_value(&self.FUST));
        fields.insert("FUNTTEL".to_owned(), crate::XmlValue::write_value(&self.FUNTTEL));
        fields.insert("RetTrib".to_owned(), crate::XmlValue::write_value(&self.RetTrib));
        fields.insert("IBSCBS".to_owned(), crate::XmlValue::write_value(&self.IBSCBS));
        serde_json::Value::Object(fields)
    }
}
pub type TIndDoacao = std::string::String;
pub type TIndIEDest = std::string::String;
pub type TJust = std::string::String;
pub type TLatitude = std::string::String;
pub type TLongitude = std::string::String;
pub type TMed = std::string::String;
pub type TModNFCom = std::string::String;
pub type TModNFPapel = std::string::String;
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
pub type TMotAjuste = std::string::String;
pub type TMotSub = std::string::String;
pub type TMotivo = std::string::String;
pub type TNF = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TNFComInfNFComIde {
    pub CUF: TCodUFIBGE,
    pub TpAmb: TAmb,
    pub Mod: TModNFCom,
    pub Serie: TSerie,
    pub NNF: TNF,
    pub CNF: std::string::String,
    pub CDV: std::string::String,
    pub DhEmi: TDateTimeUTC,
    pub TpEmis: TtpEmis,
    pub NSiteAutoriz: std::string::String,
    pub CMunFG: TCodMunIBGE,
    pub FinNFCom: TFinNFCom,
    pub TpFat: TFatNFCom,
    pub VerProc: std::string::String,
    pub IndPrePago: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IndCessaoMeiosRede: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IndNotaEntrada: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DhCont: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub XJust: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GCompraGov: std::option::Option<std::boxed::Box<TCompraGovReduzido>>,
    pub TpPagAnt: std::option::Option<std::boxed::Box<TPagAnt>>,
}
impl crate::XmlValue for TNFComInfNFComIde {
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
            FinNFCom: crate::XmlValue::read_value(&_value["FinNFCom"])?,
            TpFat: crate::XmlValue::read_value(&_value["TpFat"])?,
            VerProc: crate::XmlValue::read_value(&_value["VerProc"])?,
            IndPrePago: crate::XmlValue::read_value(&_value["IndPrePago"])?,
            IndCessaoMeiosRede: crate::XmlValue::read_value(&_value["IndCessaoMeiosRede"])?,
            IndNotaEntrada: crate::XmlValue::read_value(&_value["IndNotaEntrada"])?,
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
        fields.insert("FinNFCom".to_owned(), crate::XmlValue::write_value(&self.FinNFCom));
        fields.insert("TpFat".to_owned(), crate::XmlValue::write_value(&self.TpFat));
        fields.insert("VerProc".to_owned(), crate::XmlValue::write_value(&self.VerProc));
        fields.insert("IndPrePago".to_owned(), crate::XmlValue::write_value(&self.IndPrePago));
        fields.insert("IndCessaoMeiosRede".to_owned(), crate::XmlValue::write_value(&self.IndCessaoMeiosRede));
        fields.insert("IndNotaEntrada".to_owned(), crate::XmlValue::write_value(&self.IndNotaEntrada));
        fields.insert("DhCont".to_owned(), crate::XmlValue::write_value(&self.DhCont));
        fields.insert("XJust".to_owned(), crate::XmlValue::write_value(&self.XJust));
        fields.insert("GCompraGov".to_owned(), crate::XmlValue::write_value(&self.GCompraGov));
        fields.insert("TpPagAnt".to_owned(), crate::XmlValue::write_value(&self.TpPagAnt));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFComInfNFComEmit {
    pub CNPJ: TCNPJ,
    pub IE: TIe,
    pub IEUFDest: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CRT: TCRT,
    pub XNome: std::string::String,
    pub XFant: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderEmit: TEndeEmi,
    pub ISUFEmit: std::option::Option<std::boxed::Box<std::string::String>>,
    pub TpRegimeIBSCBS: std::option::Option<std::boxed::Box<TRegimeIBSCBS>>,
}
impl crate::XmlValue for TNFComInfNFComEmit {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            IEUFDest: crate::XmlValue::read_value(&_value["IEUFDest"])?,
            CRT: crate::XmlValue::read_value(&_value["CRT"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            XFant: crate::XmlValue::read_value(&_value["XFant"])?,
            EnderEmit: crate::XmlValue::read_value(&_value["EnderEmit"])?,
            ISUFEmit: crate::XmlValue::read_value(&_value["ISUFEmit"])?,
            TpRegimeIBSCBS: crate::XmlValue::read_value(&_value["TpRegimeIBSCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("IEUFDest".to_owned(), crate::XmlValue::write_value(&self.IEUFDest));
        fields.insert("CRT".to_owned(), crate::XmlValue::write_value(&self.CRT));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("XFant".to_owned(), crate::XmlValue::write_value(&self.XFant));
        fields.insert("EnderEmit".to_owned(), crate::XmlValue::write_value(&self.EnderEmit));
        fields.insert("ISUFEmit".to_owned(), crate::XmlValue::write_value(&self.ISUFEmit));
        fields.insert("TpRegimeIBSCBS".to_owned(), crate::XmlValue::write_value(&self.TpRegimeIBSCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFComInfNFComDest {
    pub XNome: std::string::String,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IDOutros: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IndIEDest: TIndIEDest,
    pub IE: std::option::Option<std::boxed::Box<TIeDest>>,
    pub IM: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderDest: TEndeDest,
}
impl crate::XmlValue for TNFComInfNFComDest {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IDOutros: crate::XmlValue::read_value(&_value["IDOutros"])?,
            IndIEDest: crate::XmlValue::read_value(&_value["IndIEDest"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            IM: crate::XmlValue::read_value(&_value["IM"])?,
            EnderDest: crate::XmlValue::read_value(&_value["EnderDest"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IDOutros".to_owned(), crate::XmlValue::write_value(&self.IDOutros));
        fields.insert("IndIEDest".to_owned(), crate::XmlValue::write_value(&self.IndIEDest));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("IM".to_owned(), crate::XmlValue::write_value(&self.IM));
        fields.insert("EnderDest".to_owned(), crate::XmlValue::write_value(&self.EnderDest));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFComInfNFComAssinante {
    pub InnerXML: crate::XmlFragment,
}
impl crate::XmlValue for TNFComInfNFComAssinante {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InnerXML: crate::XmlValue::read_value(&_value["InnerXML"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InnerXML".to_owned(), crate::XmlValue::write_value(&self.InnerXML));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFComInfNFComGSubGNF {
    pub CNPJ: TCNPJ,
    pub Mod: TModNFPapel,
    pub Serie: std::string::String,
    pub NNF: TNF,
    pub CompetEmis: TCompet,
    pub Hash115: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFComInfNFComGSubGNF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            Mod: crate::XmlValue::read_value(&_value["Mod"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NNF: crate::XmlValue::read_value(&_value["NNF"])?,
            CompetEmis: crate::XmlValue::read_value(&_value["CompetEmis"])?,
            Hash115: crate::XmlValue::read_value(&_value["Hash115"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("Mod".to_owned(), crate::XmlValue::write_value(&self.Mod));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NNF".to_owned(), crate::XmlValue::write_value(&self.NNF));
        fields.insert("CompetEmis".to_owned(), crate::XmlValue::write_value(&self.CompetEmis));
        fields.insert("Hash115".to_owned(), crate::XmlValue::write_value(&self.Hash115));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFComInfNFComGSub {
    pub ChNFCom: std::option::Option<std::boxed::Box<TChDFe>>,
    pub GNF: std::option::Option<std::boxed::Box<TNFComInfNFComGSubGNF>>,
    pub MotSub: TMotSub,
}
impl crate::XmlValue for TNFComInfNFComGSub {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChNFCom: crate::XmlValue::read_value(&_value["ChNFCom"])?,
            GNF: crate::XmlValue::read_value(&_value["GNF"])?,
            MotSub: crate::XmlValue::read_value(&_value["MotSub"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChNFCom".to_owned(), crate::XmlValue::write_value(&self.ChNFCom));
        fields.insert("GNF".to_owned(), crate::XmlValue::write_value(&self.GNF));
        fields.insert("MotSub".to_owned(), crate::XmlValue::write_value(&self.MotSub));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFComInfNFComGCofatGNF {
    pub CNPJ: TCNPJ,
    pub Mod: TModNFPapel,
    pub Serie: std::string::String,
    pub NNF: TNF,
    pub CompetEmis: TCompet,
    pub Hash115: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFComInfNFComGCofatGNF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            Mod: crate::XmlValue::read_value(&_value["Mod"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NNF: crate::XmlValue::read_value(&_value["NNF"])?,
            CompetEmis: crate::XmlValue::read_value(&_value["CompetEmis"])?,
            Hash115: crate::XmlValue::read_value(&_value["Hash115"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("Mod".to_owned(), crate::XmlValue::write_value(&self.Mod));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NNF".to_owned(), crate::XmlValue::write_value(&self.NNF));
        fields.insert("CompetEmis".to_owned(), crate::XmlValue::write_value(&self.CompetEmis));
        fields.insert("Hash115".to_owned(), crate::XmlValue::write_value(&self.Hash115));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFComInfNFComGCofat {
    pub ChNFComLocal: std::option::Option<std::boxed::Box<TChDFe>>,
    pub GNF: std::option::Option<std::boxed::Box<TNFComInfNFComGCofatGNF>>,
}
impl crate::XmlValue for TNFComInfNFComGCofat {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChNFComLocal: crate::XmlValue::read_value(&_value["ChNFComLocal"])?,
            GNF: crate::XmlValue::read_value(&_value["GNF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChNFComLocal".to_owned(), crate::XmlValue::write_value(&self.ChNFComLocal));
        fields.insert("GNF".to_owned(), crate::XmlValue::write_value(&self.GNF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFComInfNFComDetProdGPagAntecipado {
    pub ChDFePagAnt: TChDFe,
    pub NItemPagAnt: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFComInfNFComDetProdGPagAntecipado {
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
pub struct TNFComInfNFComDetProd {
    pub CProd: std::string::String,
    pub XProd: std::string::String,
    pub CClass: std::string::String,
    pub CFOP: std::option::Option<std::boxed::Box<TCFOP>>,
    pub CNPJLD: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub UMed: TUMedItem,
    pub QFaturada: TDec11001104,
    pub VItem: std::string::String,
    pub VDesc: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VOutro: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VProd: std::string::String,
    pub VItemLiq: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VProdLiq: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DExpiracao: std::option::Option<std::boxed::Box<TData>>,
    pub IndDevolucao: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CNPJCobrTerc: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub GPagAntecipado: std::option::Option<std::boxed::Box<TNFComInfNFComDetProdGPagAntecipado>>,
}
impl crate::XmlValue for TNFComInfNFComDetProd {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CProd: crate::XmlValue::read_value(&_value["CProd"])?,
            XProd: crate::XmlValue::read_value(&_value["XProd"])?,
            CClass: crate::XmlValue::read_value(&_value["CClass"])?,
            CFOP: crate::XmlValue::read_value(&_value["CFOP"])?,
            CNPJLD: crate::XmlValue::read_value(&_value["CNPJLD"])?,
            UMed: crate::XmlValue::read_value(&_value["UMed"])?,
            QFaturada: crate::XmlValue::read_value(&_value["QFaturada"])?,
            VItem: crate::XmlValue::read_value(&_value["VItem"])?,
            VDesc: crate::XmlValue::read_value(&_value["VDesc"])?,
            VOutro: crate::XmlValue::read_value(&_value["VOutro"])?,
            VProd: crate::XmlValue::read_value(&_value["VProd"])?,
            VItemLiq: crate::XmlValue::read_value(&_value["VItemLiq"])?,
            VProdLiq: crate::XmlValue::read_value(&_value["VProdLiq"])?,
            DExpiracao: crate::XmlValue::read_value(&_value["DExpiracao"])?,
            IndDevolucao: crate::XmlValue::read_value(&_value["IndDevolucao"])?,
            CNPJCobrTerc: crate::XmlValue::read_value(&_value["CNPJCobrTerc"])?,
            GPagAntecipado: crate::XmlValue::read_value(&_value["GPagAntecipado"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CProd".to_owned(), crate::XmlValue::write_value(&self.CProd));
        fields.insert("XProd".to_owned(), crate::XmlValue::write_value(&self.XProd));
        fields.insert("CClass".to_owned(), crate::XmlValue::write_value(&self.CClass));
        fields.insert("CFOP".to_owned(), crate::XmlValue::write_value(&self.CFOP));
        fields.insert("CNPJLD".to_owned(), crate::XmlValue::write_value(&self.CNPJLD));
        fields.insert("UMed".to_owned(), crate::XmlValue::write_value(&self.UMed));
        fields.insert("QFaturada".to_owned(), crate::XmlValue::write_value(&self.QFaturada));
        fields.insert("VItem".to_owned(), crate::XmlValue::write_value(&self.VItem));
        fields.insert("VDesc".to_owned(), crate::XmlValue::write_value(&self.VDesc));
        fields.insert("VOutro".to_owned(), crate::XmlValue::write_value(&self.VOutro));
        fields.insert("VProd".to_owned(), crate::XmlValue::write_value(&self.VProd));
        fields.insert("VItemLiq".to_owned(), crate::XmlValue::write_value(&self.VItemLiq));
        fields.insert("VProdLiq".to_owned(), crate::XmlValue::write_value(&self.VProdLiq));
        fields.insert("DExpiracao".to_owned(), crate::XmlValue::write_value(&self.DExpiracao));
        fields.insert("IndDevolucao".to_owned(), crate::XmlValue::write_value(&self.IndDevolucao));
        fields.insert("CNPJCobrTerc".to_owned(), crate::XmlValue::write_value(&self.CNPJCobrTerc));
        fields.insert("GPagAntecipado".to_owned(), crate::XmlValue::write_value(&self.GPagAntecipado));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFComInfNFComDetGProcRefGIBSCBS {
    pub VBC: TDec1302RTC,
    pub VIBSUF: TDec1302RTC,
    pub VIBSMun: TDec1302RTC,
    pub VCBS: TDec1302RTC,
}
impl crate::XmlValue for TNFComInfNFComDetGProcRefGIBSCBS {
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
pub struct TNFComInfNFComDetGProcRefGProc {
    pub TpProc: TProcesso,
    pub NProcesso: std::string::String,
}
impl crate::XmlValue for TNFComInfNFComDetGProcRefGProc {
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
pub struct TNFComInfNFComDetGProcRef {
    pub VItem: std::string::String,
    pub QFaturada: TDec11001104,
    pub VProd: std::string::String,
    pub VDesc: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VOutro: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub IndDevolucao: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VBC: std::option::Option<std::boxed::Box<TDec1302>>,
    pub PICMS: std::option::Option<std::boxed::Box<TDec0302>>,
    pub VICMS: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VPIS: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VCOFINS: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VFCP: std::option::Option<std::boxed::Box<TDec1302>>,
    pub GIBSCBS: std::option::Option<std::boxed::Box<TNFComInfNFComDetGProcRefGIBSCBS>>,
    pub GProc: std::vec::Vec<TNFComInfNFComDetGProcRefGProc>,
}
impl crate::XmlValue for TNFComInfNFComDetGProcRef {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VItem: crate::XmlValue::read_value(&_value["VItem"])?,
            QFaturada: crate::XmlValue::read_value(&_value["QFaturada"])?,
            VProd: crate::XmlValue::read_value(&_value["VProd"])?,
            VDesc: crate::XmlValue::read_value(&_value["VDesc"])?,
            VOutro: crate::XmlValue::read_value(&_value["VOutro"])?,
            IndDevolucao: crate::XmlValue::read_value(&_value["IndDevolucao"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            PICMS: crate::XmlValue::read_value(&_value["PICMS"])?,
            VICMS: crate::XmlValue::read_value(&_value["VICMS"])?,
            VPIS: crate::XmlValue::read_value(&_value["VPIS"])?,
            VCOFINS: crate::XmlValue::read_value(&_value["VCOFINS"])?,
            VFCP: crate::XmlValue::read_value(&_value["VFCP"])?,
            GIBSCBS: crate::XmlValue::read_value(&_value["GIBSCBS"])?,
            GProc: crate::XmlValue::read_value(&_value["GProc"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VItem".to_owned(), crate::XmlValue::write_value(&self.VItem));
        fields.insert("QFaturada".to_owned(), crate::XmlValue::write_value(&self.QFaturada));
        fields.insert("VProd".to_owned(), crate::XmlValue::write_value(&self.VProd));
        fields.insert("VDesc".to_owned(), crate::XmlValue::write_value(&self.VDesc));
        fields.insert("VOutro".to_owned(), crate::XmlValue::write_value(&self.VOutro));
        fields.insert("IndDevolucao".to_owned(), crate::XmlValue::write_value(&self.IndDevolucao));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("PICMS".to_owned(), crate::XmlValue::write_value(&self.PICMS));
        fields.insert("VICMS".to_owned(), crate::XmlValue::write_value(&self.VICMS));
        fields.insert("VPIS".to_owned(), crate::XmlValue::write_value(&self.VPIS));
        fields.insert("VCOFINS".to_owned(), crate::XmlValue::write_value(&self.VCOFINS));
        fields.insert("VFCP".to_owned(), crate::XmlValue::write_value(&self.VFCP));
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        fields.insert("GProc".to_owned(), crate::XmlValue::write_value(&self.GProc));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFComInfNFComDetGRessarc {
    pub TpRessarc: TRessarcimento,
    pub DRef: TData,
    pub NProcesso: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NProtReclama: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XObs: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFComInfNFComDetGRessarc {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpRessarc: crate::XmlValue::read_value(&_value["TpRessarc"])?,
            DRef: crate::XmlValue::read_value(&_value["DRef"])?,
            NProcesso: crate::XmlValue::read_value(&_value["NProcesso"])?,
            NProtReclama: crate::XmlValue::read_value(&_value["NProtReclama"])?,
            XObs: crate::XmlValue::read_value(&_value["XObs"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpRessarc".to_owned(), crate::XmlValue::write_value(&self.TpRessarc));
        fields.insert("DRef".to_owned(), crate::XmlValue::write_value(&self.DRef));
        fields.insert("NProcesso".to_owned(), crate::XmlValue::write_value(&self.NProcesso));
        fields.insert("NProtReclama".to_owned(), crate::XmlValue::write_value(&self.NProtReclama));
        fields.insert("XObs".to_owned(), crate::XmlValue::write_value(&self.XObs));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFComInfNFComDet {
    pub NItem: std::string::String,
    pub ChNFComAnt: std::option::Option<std::boxed::Box<TChDFe>>,
    pub NItemAnt: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IndNFComAntPapelFatCentral: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Prod: TNFComInfNFComDetProd,
    pub Imposto: TImp,
    pub GProcRef: std::option::Option<std::boxed::Box<TNFComInfNFComDetGProcRef>>,
    pub GRessarc: std::option::Option<std::boxed::Box<TNFComInfNFComDetGRessarc>>,
    pub InfAdProd: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFComInfNFComDet {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NItem: crate::XmlValue::read_value(&_value["NItem"])?,
            ChNFComAnt: crate::XmlValue::read_value(&_value["ChNFComAnt"])?,
            NItemAnt: crate::XmlValue::read_value(&_value["NItemAnt"])?,
            IndNFComAntPapelFatCentral: crate::XmlValue::read_value(&_value["IndNFComAntPapelFatCentral"])?,
            Prod: crate::XmlValue::read_value(&_value["Prod"])?,
            Imposto: crate::XmlValue::read_value(&_value["Imposto"])?,
            GProcRef: crate::XmlValue::read_value(&_value["GProcRef"])?,
            GRessarc: crate::XmlValue::read_value(&_value["GRessarc"])?,
            InfAdProd: crate::XmlValue::read_value(&_value["InfAdProd"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NItem".to_owned(), crate::XmlValue::write_value(&self.NItem));
        fields.insert("ChNFComAnt".to_owned(), crate::XmlValue::write_value(&self.ChNFComAnt));
        fields.insert("NItemAnt".to_owned(), crate::XmlValue::write_value(&self.NItemAnt));
        fields.insert("IndNFComAntPapelFatCentral".to_owned(), crate::XmlValue::write_value(&self.IndNFComAntPapelFatCentral));
        fields.insert("Prod".to_owned(), crate::XmlValue::write_value(&self.Prod));
        fields.insert("Imposto".to_owned(), crate::XmlValue::write_value(&self.Imposto));
        fields.insert("GProcRef".to_owned(), crate::XmlValue::write_value(&self.GProcRef));
        fields.insert("GRessarc".to_owned(), crate::XmlValue::write_value(&self.GRessarc));
        fields.insert("InfAdProd".to_owned(), crate::XmlValue::write_value(&self.InfAdProd));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFComInfNFComPgtoVinc {
    pub Pgto: std::vec::Vec<TPagamentoRTC>,
}
impl crate::XmlValue for TNFComInfNFComPgtoVinc {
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
pub struct TNFComInfNFComTotalICMSTot {
    pub VBC: TDec1302,
    pub VICMS: TDec1302,
    pub VICMSDeson: TDec1302,
    pub VFCP: TDec1302,
}
impl crate::XmlValue for TNFComInfNFComTotalICMSTot {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            VICMS: crate::XmlValue::read_value(&_value["VICMS"])?,
            VICMSDeson: crate::XmlValue::read_value(&_value["VICMSDeson"])?,
            VFCP: crate::XmlValue::read_value(&_value["VFCP"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("VICMS".to_owned(), crate::XmlValue::write_value(&self.VICMS));
        fields.insert("VICMSDeson".to_owned(), crate::XmlValue::write_value(&self.VICMSDeson));
        fields.insert("VFCP".to_owned(), crate::XmlValue::write_value(&self.VFCP));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFComInfNFComTotalVRetTribTot {
    pub VRetPIS: TDec1302,
    pub VRetCOFINS: TDec1302,
    pub VRetCSLL: TDec1302,
    pub VIRRF: TDec1302,
}
impl crate::XmlValue for TNFComInfNFComTotalVRetTribTot {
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
pub struct TNFComInfNFComTotal {
    pub VProd: TDec1302,
    pub VProdLiq: std::option::Option<std::boxed::Box<TDec1302>>,
    pub ICMSTot: TNFComInfNFComTotalICMSTot,
    pub VCOFINS: TDec1302,
    pub VPIS: TDec1302,
    pub VFUNTTEL: TDec1302,
    pub VFUST: TDec1302,
    pub VRetTribTot: TNFComInfNFComTotalVRetTribTot,
    pub VDesc: TDec1302,
    pub VOutro: TDec1302,
    pub VNF: TDec1302,
    pub IBSCBSTot: std::option::Option<std::boxed::Box<TIBSCBSTot>>,
    pub VTotDFe: std::option::Option<std::boxed::Box<TDec1302>>,
}
impl crate::XmlValue for TNFComInfNFComTotal {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VProd: crate::XmlValue::read_value(&_value["VProd"])?,
            VProdLiq: crate::XmlValue::read_value(&_value["VProdLiq"])?,
            ICMSTot: crate::XmlValue::read_value(&_value["ICMSTot"])?,
            VCOFINS: crate::XmlValue::read_value(&_value["VCOFINS"])?,
            VPIS: crate::XmlValue::read_value(&_value["VPIS"])?,
            VFUNTTEL: crate::XmlValue::read_value(&_value["VFUNTTEL"])?,
            VFUST: crate::XmlValue::read_value(&_value["VFUST"])?,
            VRetTribTot: crate::XmlValue::read_value(&_value["VRetTribTot"])?,
            VDesc: crate::XmlValue::read_value(&_value["VDesc"])?,
            VOutro: crate::XmlValue::read_value(&_value["VOutro"])?,
            VNF: crate::XmlValue::read_value(&_value["VNF"])?,
            IBSCBSTot: crate::XmlValue::read_value(&_value["IBSCBSTot"])?,
            VTotDFe: crate::XmlValue::read_value(&_value["VTotDFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VProd".to_owned(), crate::XmlValue::write_value(&self.VProd));
        fields.insert("VProdLiq".to_owned(), crate::XmlValue::write_value(&self.VProdLiq));
        fields.insert("ICMSTot".to_owned(), crate::XmlValue::write_value(&self.ICMSTot));
        fields.insert("VCOFINS".to_owned(), crate::XmlValue::write_value(&self.VCOFINS));
        fields.insert("VPIS".to_owned(), crate::XmlValue::write_value(&self.VPIS));
        fields.insert("VFUNTTEL".to_owned(), crate::XmlValue::write_value(&self.VFUNTTEL));
        fields.insert("VFUST".to_owned(), crate::XmlValue::write_value(&self.VFUST));
        fields.insert("VRetTribTot".to_owned(), crate::XmlValue::write_value(&self.VRetTribTot));
        fields.insert("VDesc".to_owned(), crate::XmlValue::write_value(&self.VDesc));
        fields.insert("VOutro".to_owned(), crate::XmlValue::write_value(&self.VOutro));
        fields.insert("VNF".to_owned(), crate::XmlValue::write_value(&self.VNF));
        fields.insert("IBSCBSTot".to_owned(), crate::XmlValue::write_value(&self.IBSCBSTot));
        fields.insert("VTotDFe".to_owned(), crate::XmlValue::write_value(&self.VTotDFe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFComInfNFComGFidelidade {
    pub QtdSaldoPts: std::string::String,
    pub DRefSaldoPts: TData,
    pub QtdPtsResg: std::string::String,
    pub DRefResgPts: TData,
}
impl crate::XmlValue for TNFComInfNFComGFidelidade {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QtdSaldoPts: crate::XmlValue::read_value(&_value["QtdSaldoPts"])?,
            DRefSaldoPts: crate::XmlValue::read_value(&_value["DRefSaldoPts"])?,
            QtdPtsResg: crate::XmlValue::read_value(&_value["QtdPtsResg"])?,
            DRefResgPts: crate::XmlValue::read_value(&_value["DRefResgPts"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QtdSaldoPts".to_owned(), crate::XmlValue::write_value(&self.QtdSaldoPts));
        fields.insert("DRefSaldoPts".to_owned(), crate::XmlValue::write_value(&self.DRefSaldoPts));
        fields.insert("QtdPtsResg".to_owned(), crate::XmlValue::write_value(&self.QtdPtsResg));
        fields.insert("DRefResgPts".to_owned(), crate::XmlValue::write_value(&self.DRefResgPts));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFComInfNFComGFatGPIX {
    pub URLQRCodePIX: std::string::String,
}
impl crate::XmlValue for TNFComInfNFComGFatGPIX {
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
pub struct TNFComInfNFComGFat {
    pub CompetFat: TCompet,
    pub DVencFat: TData,
    pub DPerUsoIni: std::option::Option<std::boxed::Box<TData>>,
    pub DPerUsoFim: std::option::Option<std::boxed::Box<TData>>,
    pub CodBarras: std::string::String,
    pub CodDebAuto: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CodBanco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CodAgencia: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderCorresp: std::option::Option<std::boxed::Box<TEndeEmi>>,
    pub GPIX: std::option::Option<std::boxed::Box<TNFComInfNFComGFatGPIX>>,
}
impl crate::XmlValue for TNFComInfNFComGFat {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CompetFat: crate::XmlValue::read_value(&_value["CompetFat"])?,
            DVencFat: crate::XmlValue::read_value(&_value["DVencFat"])?,
            DPerUsoIni: crate::XmlValue::read_value(&_value["DPerUsoIni"])?,
            DPerUsoFim: crate::XmlValue::read_value(&_value["DPerUsoFim"])?,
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
        fields.insert("DPerUsoIni".to_owned(), crate::XmlValue::write_value(&self.DPerUsoIni));
        fields.insert("DPerUsoFim".to_owned(), crate::XmlValue::write_value(&self.DPerUsoFim));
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
pub struct TNFComInfNFComGFatCentral {
    pub CNPJ: TCNPJ,
    pub CUF: TCodUFIBGE,
}
impl crate::XmlValue for TNFComInfNFComGFatCentral {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CUF".to_owned(), crate::XmlValue::write_value(&self.CUF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFComInfNFComAutXML {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
}
impl crate::XmlValue for TNFComInfNFComAutXML {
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
pub struct TNFComInfNFComInfAdic {
    pub InfAdFisco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfCpl: std::vec::Vec<std::string::String>,
}
impl crate::XmlValue for TNFComInfNFComInfAdic {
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
pub struct TNFComInfNFCom {
    pub Versao: TVerNFCom,
    pub ID: std::string::String,
    pub Ide: TNFComInfNFComIde,
    pub Emit: TNFComInfNFComEmit,
    pub Dest: TNFComInfNFComDest,
    pub Assinante: TNFComInfNFComAssinante,
    pub GSub: std::option::Option<std::boxed::Box<TNFComInfNFComGSub>>,
    pub GCofat: std::option::Option<std::boxed::Box<TNFComInfNFComGCofat>>,
    pub Det: std::vec::Vec<TNFComInfNFComDet>,
    pub PgtoVinc: std::option::Option<std::boxed::Box<TNFComInfNFComPgtoVinc>>,
    pub Total: TNFComInfNFComTotal,
    pub GFidelidade: std::option::Option<std::boxed::Box<TNFComInfNFComGFidelidade>>,
    pub GFat: std::option::Option<std::boxed::Box<TNFComInfNFComGFat>>,
    pub GFatCentral: std::option::Option<std::boxed::Box<TNFComInfNFComGFatCentral>>,
    pub AutXML: std::vec::Vec<TNFComInfNFComAutXML>,
    pub InfAdic: std::option::Option<std::boxed::Box<TNFComInfNFComInfAdic>>,
    pub GRespTec: std::option::Option<std::boxed::Box<TRespTec>>,
}
impl crate::XmlValue for TNFComInfNFCom {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            Ide: crate::XmlValue::read_value(&_value["Ide"])?,
            Emit: crate::XmlValue::read_value(&_value["Emit"])?,
            Dest: crate::XmlValue::read_value(&_value["Dest"])?,
            Assinante: crate::XmlValue::read_value(&_value["Assinante"])?,
            GSub: crate::XmlValue::read_value(&_value["GSub"])?,
            GCofat: crate::XmlValue::read_value(&_value["GCofat"])?,
            Det: crate::XmlValue::read_value(&_value["Det"])?,
            PgtoVinc: crate::XmlValue::read_value(&_value["PgtoVinc"])?,
            Total: crate::XmlValue::read_value(&_value["Total"])?,
            GFidelidade: crate::XmlValue::read_value(&_value["GFidelidade"])?,
            GFat: crate::XmlValue::read_value(&_value["GFat"])?,
            GFatCentral: crate::XmlValue::read_value(&_value["GFatCentral"])?,
            AutXML: crate::XmlValue::read_value(&_value["AutXML"])?,
            InfAdic: crate::XmlValue::read_value(&_value["InfAdic"])?,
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
        fields.insert("Assinante".to_owned(), crate::XmlValue::write_value(&self.Assinante));
        fields.insert("GSub".to_owned(), crate::XmlValue::write_value(&self.GSub));
        fields.insert("GCofat".to_owned(), crate::XmlValue::write_value(&self.GCofat));
        fields.insert("Det".to_owned(), crate::XmlValue::write_value(&self.Det));
        fields.insert("PgtoVinc".to_owned(), crate::XmlValue::write_value(&self.PgtoVinc));
        fields.insert("Total".to_owned(), crate::XmlValue::write_value(&self.Total));
        fields.insert("GFidelidade".to_owned(), crate::XmlValue::write_value(&self.GFidelidade));
        fields.insert("GFat".to_owned(), crate::XmlValue::write_value(&self.GFat));
        fields.insert("GFatCentral".to_owned(), crate::XmlValue::write_value(&self.GFatCentral));
        fields.insert("AutXML".to_owned(), crate::XmlValue::write_value(&self.AutXML));
        fields.insert("InfAdic".to_owned(), crate::XmlValue::write_value(&self.InfAdic));
        fields.insert("GRespTec".to_owned(), crate::XmlValue::write_value(&self.GRespTec));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFComInfNFComSupl {
    pub QRCodNFCom: std::string::String,
}
impl crate::XmlValue for TNFComInfNFComSupl {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QRCodNFCom: crate::XmlValue::read_value(&_value["QRCodNFCom"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QRCodNFCom".to_owned(), crate::XmlValue::write_value(&self.QRCodNFCom));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFCom {
    pub InfNFCom: TNFComInfNFCom,
    pub InfNFComSupl: TNFComInfNFComSupl,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TNFCom {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfNFCom: crate::XmlValue::read_value(&_value["InfNFCom"])?,
            InfNFComSupl: crate::XmlValue::read_value(&_value["InfNFComSupl"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfNFCom".to_owned(), crate::XmlValue::write_value(&self.InfNFCom));
        fields.insert("InfNFComSupl".to_owned(), crate::XmlValue::write_value(&self.InfNFComSupl));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
pub type TNSU = std::string::String;
pub type TOperCompraGov = std::string::String;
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
pub type TProcEmi = std::string::String;
pub type TProcesso = std::string::String;
pub type TProt = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TProtNFComInfProt {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub TpAmb: TAmb,
    pub VerAplic: TVerAplic,
    pub ChNFCom: TChDFe,
    pub DhRecbto: TDateTimeUTC,
    pub NProt: std::option::Option<std::boxed::Box<TProt>>,
    pub DigVal: std::option::Option<std::boxed::Box<DigestValueType>>,
    pub CStat: std::string::String,
    pub XMotivo: TMotivo,
}
impl crate::XmlValue for TProtNFComInfProt {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            ChNFCom: crate::XmlValue::read_value(&_value["ChNFCom"])?,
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
        fields.insert("ChNFCom".to_owned(), crate::XmlValue::write_value(&self.ChNFCom));
        fields.insert("DhRecbto".to_owned(), crate::XmlValue::write_value(&self.DhRecbto));
        fields.insert("NProt".to_owned(), crate::XmlValue::write_value(&self.NProt));
        fields.insert("DigVal".to_owned(), crate::XmlValue::write_value(&self.DigVal));
        fields.insert("CStat".to_owned(), crate::XmlValue::write_value(&self.CStat));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TProtNFComInfFisco {
    pub CMsg: std::string::String,
    pub XMsg: TMotivo,
}
impl crate::XmlValue for TProtNFComInfFisco {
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
pub struct TProtNFCom {
    pub Versao: TVerNFCom,
    pub InfProt: TProtNFComInfProt,
    pub InfFisco: std::option::Option<std::boxed::Box<TProtNFComInfFisco>>,
    pub Signature: std::option::Option<std::boxed::Box<SignatureType>>,
}
impl crate::XmlValue for TProtNFCom {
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
pub type TRegimeIBSCBS = std::string::String;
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
pub type TRessarcimento = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TRetEnviNFComInfRec {
    pub NRec: TRec,
    pub DhRecbto: TDateTimeUTC,
    pub TMed: std::string::String,
}
impl crate::XmlValue for TRetEnviNFComInfRec {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NRec: crate::XmlValue::read_value(&_value["NRec"])?,
            DhRecbto: crate::XmlValue::read_value(&_value["DhRecbto"])?,
            TMed: crate::XmlValue::read_value(&_value["TMed"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NRec".to_owned(), crate::XmlValue::write_value(&self.NRec));
        fields.insert("DhRecbto".to_owned(), crate::XmlValue::write_value(&self.DhRecbto));
        fields.insert("TMed".to_owned(), crate::XmlValue::write_value(&self.TMed));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TRetEnviNFCom {
    pub Versao: TVerNFCom,
    pub TpAmb: TAmb,
    pub CUF: TCodUFIBGE,
    pub VerAplic: TVerAplic,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub InfRec: std::option::Option<std::boxed::Box<TRetEnviNFComInfRec>>,
}
impl crate::XmlValue for TRetEnviNFCom {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            InfRec: crate::XmlValue::read_value(&_value["InfRec"])?,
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
        fields.insert("InfRec".to_owned(), crate::XmlValue::write_value(&self.InfRec));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TRetNFCom {
    pub Versao: TVerNFCom,
    pub TpAmb: TAmb,
    pub CUF: TCodUFIBGE,
    pub VerAplic: TVerAplic,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub ProtNFCom: std::option::Option<std::boxed::Box<TProtNFCom>>,
}
impl crate::XmlValue for TRetNFCom {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            ProtNFCom: crate::XmlValue::read_value(&_value["ProtNFCom"])?,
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
        fields.insert("ProtNFCom".to_owned(), crate::XmlValue::write_value(&self.ProtNFCom));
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
    pub GTribSN: std::option::Option<std::boxed::Box<TTribSN>>,
    pub GEstornoCred: std::option::Option<std::boxed::Box<TEstornoCred>>,
}
impl crate::XmlValue for TTribBPe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            IndDoacao: crate::XmlValue::read_value(&_value["IndDoacao"])?,
            GIBSCBS: crate::XmlValue::read_value(&_value["GIBSCBS"])?,
            GTribSN: crate::XmlValue::read_value(&_value["GTribSN"])?,
            GEstornoCred: crate::XmlValue::read_value(&_value["GEstornoCred"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("IndDoacao".to_owned(), crate::XmlValue::write_value(&self.IndDoacao));
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        fields.insert("GTribSN".to_owned(), crate::XmlValue::write_value(&self.GTribSN));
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
    pub GTribSN: std::option::Option<std::boxed::Box<TTribSN>>,
    pub GEstornoCred: std::option::Option<std::boxed::Box<TEstornoCred>>,
}
impl crate::XmlValue for TTribCTe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            IndDoacao: crate::XmlValue::read_value(&_value["IndDoacao"])?,
            GIBSCBS: crate::XmlValue::read_value(&_value["GIBSCBS"])?,
            GTribSN: crate::XmlValue::read_value(&_value["GTribSN"])?,
            GEstornoCred: crate::XmlValue::read_value(&_value["GEstornoCred"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("IndDoacao".to_owned(), crate::XmlValue::write_value(&self.IndDoacao));
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        fields.insert("GTribSN".to_owned(), crate::XmlValue::write_value(&self.GTribSN));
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
    pub GTribSN: std::option::Option<std::boxed::Box<TTribSN>>,
    pub GEstornoCred: std::option::Option<std::boxed::Box<TEstornoCred>>,
}
impl crate::XmlValue for TTribNFAg {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            IndDoacao: crate::XmlValue::read_value(&_value["IndDoacao"])?,
            GIBSCBS: crate::XmlValue::read_value(&_value["GIBSCBS"])?,
            GTribSN: crate::XmlValue::read_value(&_value["GTribSN"])?,
            GEstornoCred: crate::XmlValue::read_value(&_value["GEstornoCred"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("IndDoacao".to_owned(), crate::XmlValue::write_value(&self.IndDoacao));
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        fields.insert("GTribSN".to_owned(), crate::XmlValue::write_value(&self.GTribSN));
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
    pub GTribSN: std::option::Option<std::boxed::Box<TTribSN>>,
    pub GEstornoCred: std::option::Option<std::boxed::Box<TEstornoCred>>,
}
impl crate::XmlValue for TTribNFCom {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            IndDoacao: crate::XmlValue::read_value(&_value["IndDoacao"])?,
            GIBSCBS: crate::XmlValue::read_value(&_value["GIBSCBS"])?,
            GTribSN: crate::XmlValue::read_value(&_value["GTribSN"])?,
            GEstornoCred: crate::XmlValue::read_value(&_value["GEstornoCred"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("IndDoacao".to_owned(), crate::XmlValue::write_value(&self.IndDoacao));
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        fields.insert("GTribSN".to_owned(), crate::XmlValue::write_value(&self.GTribSN));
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
#[derive(Debug, Clone, Default)]
pub struct TTribSNGIBSSN {
    pub PIBSSN: TDec030204RTC,
    pub VIBSSN: TDec1302RTC,
}
impl crate::XmlValue for TTribSNGIBSSN {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PIBSSN: crate::XmlValue::read_value(&_value["PIBSSN"])?,
            VIBSSN: crate::XmlValue::read_value(&_value["VIBSSN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PIBSSN".to_owned(), crate::XmlValue::write_value(&self.PIBSSN));
        fields.insert("VIBSSN".to_owned(), crate::XmlValue::write_value(&self.VIBSSN));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TTribSNGCBSSN {
    pub PCBSSN: TDec030204RTC,
    pub VCBSSN: TDec1302RTC,
}
impl crate::XmlValue for TTribSNGCBSSN {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PCBSSN: crate::XmlValue::read_value(&_value["PCBSSN"])?,
            VCBSSN: crate::XmlValue::read_value(&_value["VCBSSN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PCBSSN".to_owned(), crate::XmlValue::write_value(&self.PCBSSN));
        fields.insert("VCBSSN".to_owned(), crate::XmlValue::write_value(&self.VCBSSN));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TTribSN {
    pub GIBSSN: std::option::Option<std::boxed::Box<TTribSNGIBSSN>>,
    pub GCBSSN: std::option::Option<std::boxed::Box<TTribSNGCBSSN>>,
}
impl crate::XmlValue for TTribSN {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GIBSSN: crate::XmlValue::read_value(&_value["GIBSSN"])?,
            GCBSSN: crate::XmlValue::read_value(&_value["GCBSSN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GIBSSN".to_owned(), crate::XmlValue::write_value(&self.GIBSSN));
        fields.insert("GCBSSN".to_owned(), crate::XmlValue::write_value(&self.GCBSSN));
        serde_json::Value::Object(fields)
    }
}
pub type TUMedItem = std::string::String;
pub type TUF = std::string::String;
pub type TUFSemEX = std::string::String;
pub type TUtilizacao = std::string::String;
pub type TVerAplic = std::string::String;
pub type TVerNFCom = std::string::String;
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
pub type Integer = std::string::String;
pub type String = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct NFComProcContent {
    pub Versao: TVerNFCom,
    pub IpTransmissor: std::option::Option<std::boxed::Box<TIPv4>>,
    pub NPortaCon: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DhConexao: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub NFCom: TNFCom,
    pub ProtNFCom: TProtNFCom,
}
impl crate::XmlValue for NFComProcContent {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            IpTransmissor: crate::XmlValue::read_value(&_value["IpTransmissor"])?,
            NPortaCon: crate::XmlValue::read_value(&_value["NPortaCon"])?,
            DhConexao: crate::XmlValue::read_value(&_value["DhConexao"])?,
            NFCom: crate::XmlValue::read_value(&_value["NFCom"])?,
            ProtNFCom: crate::XmlValue::read_value(&_value["ProtNFCom"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("IpTransmissor".to_owned(), crate::XmlValue::write_value(&self.IpTransmissor));
        fields.insert("NPortaCon".to_owned(), crate::XmlValue::write_value(&self.NPortaCon));
        fields.insert("DhConexao".to_owned(), crate::XmlValue::write_value(&self.DhConexao));
        fields.insert("NFCom".to_owned(), crate::XmlValue::write_value(&self.NFCom));
        fields.insert("ProtNFCom".to_owned(), crate::XmlValue::write_value(&self.ProtNFCom));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct NFComProc {
    pub XMLName: std::string::String,
    pub Content: NFComProcContent,
}
impl crate::XmlValue for NFComProc {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"NFComProc":[["XMLName","http://www.portalfiscal.inf.br/nfcom nfcomProc","string",false],["Content","","NFComProcContent",false]],"NFComProcContent":[["Versao","versao,attr","TVerNFCom",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","TDateTimeUTC",false],["NFCom","http://www.portalfiscal.inf.br/nfcom NFCom","TNFCom",false],["ProtNFCom","http://www.portalfiscal.inf.br/nfcom protNFCom","TProtNFCom",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TALCZFMCBS":[["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfcom pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfcom vTribRegCBS","TDec1302RTC",false]],"TALCZFMCBSNFe":[["TpALCZFMCBS","http://www.portalfiscal.inf.br/nfcom tpALCZFMCBS","string",false],["NProcSuframa","http://www.portalfiscal.inf.br/nfcom nProcSuframa,omitempty","string",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfcom pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfcom vTribRegCBS","TDec1302RTC",false]],"TAjusteCompet":[["CompetApur","http://www.portalfiscal.inf.br/nfcom competApur","TCompetApur",false],["VIBS","http://www.portalfiscal.inf.br/nfcom vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false]],"TCIBS":[["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nfcom gIBSUF","TCIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfcom gIBSMun","TCIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfcom vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nfcom gCBS","TCIBSGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nfcom gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfcom gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfcom pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfcom gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfcom gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nfcom gALCZFMCBS,omitempty","TALCZFMCBS",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false]],"TCIBSGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfcom pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfcom gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfcom gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfcom vIBSMun","TDec1302RTC",false]],"TCIBSGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfcom pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfcom gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfcom gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfcom vIBSUF","TDec1302RTC",false]],"TCIBSNFe":[["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nfcom gIBSUF","TCIBSNFeGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfcom gIBSMun","TCIBSNFeGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfcom vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nfcom gCBS","TCIBSNFeGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nfcom gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfcom gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSNFeGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfcom pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfcom gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfcom gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nfcom gALCZFMCBS,omitempty","TALCZFMCBSNFe",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false]],"TCIBSNFeGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfcom pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfcom gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfcom gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfcom vIBSMun","TDec1302RTC",false]],"TCIBSNFeGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfcom pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfcom gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfcom gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfcom vIBSUF","TDec1302RTC",false]],"TCompraGov":[["TpEnteGov","http://www.portalfiscal.inf.br/nfcom tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nfcom pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nfcom tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nfcom refDFeAnt,omitempty","TChDFeRTC",true]],"TCompraGovReduzido":[["TpEnteGov","http://www.portalfiscal.inf.br/nfcom tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nfcom pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nfcom tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nfcom refDFeAnt,omitempty","TChDFeRTC",true]],"TCredPres":[["PCredPres","http://www.portalfiscal.inf.br/nfcom pCredPres","TDec030204RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfcom vCredPres,omitempty","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfcom vCredPresCondSus,omitempty","TDec1302RTC",false]],"TCredPresIBSZFM":[["CompetApur","http://www.portalfiscal.inf.br/nfcom competApur","TCompetApur",false],["TpCredPresIBSZFM","http://www.portalfiscal.inf.br/nfcom tpCredPresIBSZFM","TTpCredPresIBSZFM",false],["VCredPresIBSZFM","http://www.portalfiscal.inf.br/nfcom vCredPresIBSZFM","TDec1302RTC",false]],"TCredPresOper":[["VBCCredPres","http://www.portalfiscal.inf.br/nfcom vBCCredPres","TDec1302RTC",false],["CCredPres","http://www.portalfiscal.inf.br/nfcom cCredPres","TcCredPres",false],["GIBSCredPres","http://www.portalfiscal.inf.br/nfcom gIBSCredPres,omitempty","TCredPres",false],["GCBSCredPres","http://www.portalfiscal.inf.br/nfcom gCBSCredPres,omitempty","TCredPres",false]],"TDevTrib":[["PDevTrib","http://www.portalfiscal.inf.br/nfcom pDevTrib,omitempty","TDec030204RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false]],"TDif":[["PDif","http://www.portalfiscal.inf.br/nfcom pDif","TDec030204RTC",false],["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false]],"TEmpresaSoft":[["CNPJ","http://www.portalfiscal.inf.br/nfcom CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfcom CPF,omitempty","TCPF",false],["XContato","http://www.portalfiscal.inf.br/nfcom xContato","string",false],["Email","http://www.portalfiscal.inf.br/nfcom email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/nfcom fone","string",false]],"TEndeDest":[["XLgr","http://www.portalfiscal.inf.br/nfcom xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfcom nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfcom xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfcom xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nfcom cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nfcom xMun","string",false],["CEP","http://www.portalfiscal.inf.br/nfcom CEP","string",false],["UF","http://www.portalfiscal.inf.br/nfcom UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/nfcom cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/nfcom xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/nfcom fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nfcom email,omitempty","TEmail",false]],"TEndeEmi":[["XLgr","http://www.portalfiscal.inf.br/nfcom xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfcom nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfcom xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfcom xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nfcom cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nfcom xMun","string",false],["CEP","http://www.portalfiscal.inf.br/nfcom CEP","string",false],["UF","http://www.portalfiscal.inf.br/nfcom UF","TUF",false],["Fone","http://www.portalfiscal.inf.br/nfcom fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nfcom email,omitempty","TEmail",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/nfcom xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfcom nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfcom xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfcom xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nfcom cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nfcom xMun","string",false],["CEP","http://www.portalfiscal.inf.br/nfcom CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/nfcom UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/nfcom cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/nfcom xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/nfcom fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nfcom email,omitempty","TEmail",false]],"TEnviNFCom":[["Versao","versao,attr","TVerNFCom",false],["IDLote","http://www.portalfiscal.inf.br/nfcom idLote","TIDLote",false],["NFCom","http://www.portalfiscal.inf.br/nfcom NFCom,omitempty","TNFCom",true]],"TEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfcom vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfcom vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nfcom vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nfcom gIBS,omitempty","TIBSCBSMonoTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nfcom gCBS,omitempty","TIBSCBSMonoTotGCBS",false],["GMono","http://www.portalfiscal.inf.br/nfcom gMono,omitempty","TIBSCBSMonoTotGMono",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TIBSCBSMonoTotGEstornoCred",false]],"TIBSCBSMonoTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfcom vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfcom vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfcom vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfcom vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nfcom gIBSUF","TIBSCBSMonoTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfcom gIBSMun","TIBSCBSMonoTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfcom vIBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfcom vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfcom vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfcom vIBSMun","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfcom vIBSUF","TDec1302RTC",false]],"TIBSCBSMonoTotGMono":[["VIBSMono","http://www.portalfiscal.inf.br/nfcom vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nfcom vCBSMono","TDec1302RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nfcom vIBSMonoReten","TDec1302RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nfcom vCBSMonoReten","TDec1302RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/nfcom vIBSMonoRet","TDec1302RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/nfcom vCBSMonoRet","TDec1302RTC",false]],"TIBSCBSTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nfcom vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nfcom gIBS","TIBSCBSTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nfcom gCBS","TIBSCBSTotGCBS",false],["GTribSN","http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty","TIBSCBSTotGTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TIBSCBSTotGEstornoCred",false]],"TIBSCBSTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false]],"TIBSCBSTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfcom vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfcom vCBSEstCred","TDec1302RTC",false]],"TIBSCBSTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nfcom gIBSUF","TIBSCBSTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfcom gIBSMun","TIBSCBSTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfcom vIBS","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfcom vIBSMun","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfcom vIBSUF","TDec1302RTC",false]],"TIBSCBSTotGTribSN":[["VIBSSN","http://www.portalfiscal.inf.br/nfcom vIBSSN","TDec1302RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/nfcom vCBSSN","TDec1302RTC",false]],"TIS":[["CSTIS","http://www.portalfiscal.inf.br/nfcom CSTIS","TCST",false],["CClassTribIS","http://www.portalfiscal.inf.br/nfcom cClassTribIS","TcClassTrib",false],["VBCIS","http://www.portalfiscal.inf.br/nfcom vBCIS,omitempty","TDec1302RTC",false],["PIS","http://www.portalfiscal.inf.br/nfcom pIS,omitempty","TDec030204RTC",false],["AdRemIS","http://www.portalfiscal.inf.br/nfcom adRemIS,omitempty","TDec030204RTC",false],["UTrib","http://www.portalfiscal.inf.br/nfcom uTrib,omitempty","string",false],["QTrib","http://www.portalfiscal.inf.br/nfcom qTrib,omitempty","TDec1104OpRTC",false],["VIS","http://www.portalfiscal.inf.br/nfcom vIS,omitempty","TDec1302RTC",false]],"TISTot":[["VIS","http://www.portalfiscal.inf.br/nfcom vIS","TDec1302RTC",false]],"TImp":[["ICMS00","http://www.portalfiscal.inf.br/nfcom ICMS00,omitempty","TImpICMS00",false],["ICMS20","http://www.portalfiscal.inf.br/nfcom ICMS20,omitempty","TImpICMS20",false],["ICMS40","http://www.portalfiscal.inf.br/nfcom ICMS40,omitempty","TImpICMS40",false],["ICMS51","http://www.portalfiscal.inf.br/nfcom ICMS51,omitempty","TImpICMS51",false],["ICMS90","http://www.portalfiscal.inf.br/nfcom ICMS90,omitempty","TImpICMS90",false],["ICMSSN","http://www.portalfiscal.inf.br/nfcom ICMSSN,omitempty","TImpICMSSN",false],["GICMSPrevistoPagtoAntecip","http://www.portalfiscal.inf.br/nfcom gICMSPrevistoPagtoAntecip,omitempty","TImpGICMSPrevistoPagtoAntecip",false],["ICMSUFDest","http://www.portalfiscal.inf.br/nfcom ICMSUFDest,omitempty","TImpICMSUFDest",true],["IndSemCST","http://www.portalfiscal.inf.br/nfcom indSemCST,omitempty","string",false],["PIS","http://www.portalfiscal.inf.br/nfcom PIS,omitempty","TImpPIS",false],["COFINS","http://www.portalfiscal.inf.br/nfcom COFINS,omitempty","TImpCOFINS",false],["FUST","http://www.portalfiscal.inf.br/nfcom FUST,omitempty","TImpFUST",false],["FUNTTEL","http://www.portalfiscal.inf.br/nfcom FUNTTEL,omitempty","TImpFUNTTEL",false],["RetTrib","http://www.portalfiscal.inf.br/nfcom retTrib,omitempty","TImpRetTrib",false],["IBSCBS","http://www.portalfiscal.inf.br/nfcom IBSCBS,omitempty","TTribNFCom",false]],"TImpCOFINS":[["CST","http://www.portalfiscal.inf.br/nfcom CST","string",false],["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302",false],["PCOFINS","http://www.portalfiscal.inf.br/nfcom pCOFINS","TDec0302a04",false],["VCOFINS","http://www.portalfiscal.inf.br/nfcom vCOFINS","TDec1302",false]],"TImpFUNTTEL":[["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302",false],["PFUNTTEL","http://www.portalfiscal.inf.br/nfcom pFUNTTEL","TDec0302a04",false],["VFUNTTEL","http://www.portalfiscal.inf.br/nfcom vFUNTTEL","TDec1302",false]],"TImpFUST":[["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302",false],["PFUST","http://www.portalfiscal.inf.br/nfcom pFUST","TDec0302a04",false],["VFUST","http://www.portalfiscal.inf.br/nfcom vFUST","TDec1302",false]],"TImpGICMSPrevistoPagtoAntecip":[["VICMSPrevisto","http://www.portalfiscal.inf.br/nfcom vICMSPrevisto","TDec1302",false]],"TImpICMS00":[["CST","http://www.portalfiscal.inf.br/nfcom CST","string",false],["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nfcom pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nfcom vICMS","TDec1302",false],["PFCP","http://www.portalfiscal.inf.br/nfcom pFCP,omitempty","TDec0302a04Opc",false],["VFCP","http://www.portalfiscal.inf.br/nfcom vFCP,omitempty","TDec1302",false]],"TImpICMS20":[["CST","http://www.portalfiscal.inf.br/nfcom CST","string",false],["PRedBC","http://www.portalfiscal.inf.br/nfcom pRedBC","TDec0302Opc",false],["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nfcom pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nfcom vICMS","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nfcom vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nfcom cBenef,omitempty","string",false],["PFCP","http://www.portalfiscal.inf.br/nfcom pFCP,omitempty","TDec0302a04Opc",false],["VFCP","http://www.portalfiscal.inf.br/nfcom vFCP,omitempty","TDec1302",false]],"TImpICMS40":[["CST","http://www.portalfiscal.inf.br/nfcom CST","string",false],["VICMSDeson","http://www.portalfiscal.inf.br/nfcom vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nfcom cBenef,omitempty","string",false]],"TImpICMS51":[["CST","http://www.portalfiscal.inf.br/nfcom CST","string",false],["VICMSDeson","http://www.portalfiscal.inf.br/nfcom vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nfcom cBenef,omitempty","string",false]],"TImpICMS90":[["CST","http://www.portalfiscal.inf.br/nfcom CST","string",false],["VBC","http://www.portalfiscal.inf.br/nfcom vBC,omitempty","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nfcom pICMS,omitempty","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nfcom vICMS,omitempty","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nfcom vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nfcom cBenef,omitempty","string",false],["PFCP","http://www.portalfiscal.inf.br/nfcom pFCP,omitempty","TDec0302a04Opc",false],["VFCP","http://www.portalfiscal.inf.br/nfcom vFCP,omitempty","TDec1302",false]],"TImpICMSSN":[["CST","http://www.portalfiscal.inf.br/nfcom CST","string",false],["IndSN","http://www.portalfiscal.inf.br/nfcom indSN","string",false]],"TImpICMSUFDest":[["CUFDest","cUFDest,attr","TCodUFIBGE",false],["VBCUFDest","http://www.portalfiscal.inf.br/nfcom vBCUFDest","TDec1302",false],["PFCPUFDest","http://www.portalfiscal.inf.br/nfcom pFCPUFDest","TDec0302",false],["PICMSUFDest","http://www.portalfiscal.inf.br/nfcom pICMSUFDest","TDec0302",false],["VFCPUFDest","http://www.portalfiscal.inf.br/nfcom vFCPUFDest","TDec1302",false],["VICMSUFDest","http://www.portalfiscal.inf.br/nfcom vICMSUFDest","TDec1302",false],["VICMSUFEmi","http://www.portalfiscal.inf.br/nfcom vICMSUFEmi","TDec1302",false],["CBenefUFDest","http://www.portalfiscal.inf.br/nfcom cBenefUFDest,omitempty","string",false]],"TImpPIS":[["CST","http://www.portalfiscal.inf.br/nfcom CST","string",false],["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302",false],["PPIS","http://www.portalfiscal.inf.br/nfcom pPIS","TDec0302a04",false],["VPIS","http://www.portalfiscal.inf.br/nfcom vPIS","TDec1302",false]],"TImpRetTrib":[["VRetPIS","http://www.portalfiscal.inf.br/nfcom vRetPIS","TDec13021308",false],["VRetCOFINS","http://www.portalfiscal.inf.br/nfcom vRetCofins","TDec13021308",false],["VRetCSLL","http://www.portalfiscal.inf.br/nfcom vRetCSLL","TDec13021308",false],["VBCIRRF","http://www.portalfiscal.inf.br/nfcom vBCIRRF","TDec13021308",false],["VIRRF","http://www.portalfiscal.inf.br/nfcom vIRRF","TDec13021308",false]],"TMonofasia":[["GMonoPadrao","http://www.portalfiscal.inf.br/nfcom gMonoPadrao,omitempty","TMonofasiaGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/nfcom gMonoReten,omitempty","TMonofasiaGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/nfcom gMonoRet,omitempty","TMonofasiaGMonoRet",false],["GMonoDif","http://www.portalfiscal.inf.br/nfcom gMonoDif,omitempty","TMonofasiaGMonoDif",false],["VTotIBSMonoItem","http://www.portalfiscal.inf.br/nfcom vTotIBSMonoItem","TDec1302RTC",false],["VTotCBSMonoItem","http://www.portalfiscal.inf.br/nfcom vTotCBSMonoItem","TDec1302RTC",false]],"TMonofasiaGMonoDif":[["PDifIBS","http://www.portalfiscal.inf.br/nfcom pDifIBS","TDec030204RTC",false],["VIBSMonoDif","http://www.portalfiscal.inf.br/nfcom vIBSMonoDif","TDec1302RTC",false],["PDifCBS","http://www.portalfiscal.inf.br/nfcom pDifCBS","TDec030204RTC",false],["VCBSMonoDif","http://www.portalfiscal.inf.br/nfcom vCBSMonoDif","TDec1302RTC",false]],"TMonofasiaGMonoPadrao":[["QBCMono","http://www.portalfiscal.inf.br/nfcom qBCMono","TDec1104RTC",false],["AdRemIBS","http://www.portalfiscal.inf.br/nfcom adRemIBS","TDec030204RTC",false],["AdRemCBS","http://www.portalfiscal.inf.br/nfcom adRemCBS","TDec030204RTC",false],["VIBSMono","http://www.portalfiscal.inf.br/nfcom vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nfcom vCBSMono","TDec1302RTC",false]],"TMonofasiaGMonoRet":[["QBCMonoRet","http://www.portalfiscal.inf.br/nfcom qBCMonoRet","TDec1104RTC",false],["AdRemIBSRet","http://www.portalfiscal.inf.br/nfcom adRemIBSRet","TDec030204RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/nfcom vIBSMonoRet","TDec1302RTC",false],["AdRemCBSRet","http://www.portalfiscal.inf.br/nfcom adRemCBSRet","TDec030204RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/nfcom vCBSMonoRet","TDec1302RTC",false]],"TMonofasiaGMonoReten":[["QBCMonoReten","http://www.portalfiscal.inf.br/nfcom qBCMonoReten","TDec1104RTC",false],["AdRemIBSReten","http://www.portalfiscal.inf.br/nfcom adRemIBSReten","TDec030204RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nfcom vIBSMonoReten","TDec1302RTC",false],["AdRemCBSReten","http://www.portalfiscal.inf.br/nfcom adRemCBSReten","TDec030204RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nfcom vCBSMonoReten","TDec1302RTC",false]],"TNFCom":[["InfNFCom","http://www.portalfiscal.inf.br/nfcom infNFCom","TNFComInfNFCom",false],["InfNFComSupl","http://www.portalfiscal.inf.br/nfcom infNFComSupl","TNFComInfNFComSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TNFComInfNFCom":[["Versao","versao,attr","TVerNFCom",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/nfcom ide","TNFComInfNFComIde",false],["Emit","http://www.portalfiscal.inf.br/nfcom emit","TNFComInfNFComEmit",false],["Dest","http://www.portalfiscal.inf.br/nfcom dest","TNFComInfNFComDest",false],["Assinante","http://www.portalfiscal.inf.br/nfcom assinante","TNFComInfNFComAssinante",false],["GSub","http://www.portalfiscal.inf.br/nfcom gSub,omitempty","TNFComInfNFComGSub",false],["GCofat","http://www.portalfiscal.inf.br/nfcom gCofat,omitempty","TNFComInfNFComGCofat",false],["Det","http://www.portalfiscal.inf.br/nfcom det,omitempty","TNFComInfNFComDet",true],["PgtoVinc","http://www.portalfiscal.inf.br/nfcom pgtoVinc,omitempty","TNFComInfNFComPgtoVinc",false],["Total","http://www.portalfiscal.inf.br/nfcom total","TNFComInfNFComTotal",false],["GFidelidade","http://www.portalfiscal.inf.br/nfcom gFidelidade,omitempty","TNFComInfNFComGFidelidade",false],["GFat","http://www.portalfiscal.inf.br/nfcom gFat,omitempty","TNFComInfNFComGFat",false],["GFatCentral","http://www.portalfiscal.inf.br/nfcom gFatCentral,omitempty","TNFComInfNFComGFatCentral",false],["AutXML","http://www.portalfiscal.inf.br/nfcom autXML,omitempty","TNFComInfNFComAutXML",true],["InfAdic","http://www.portalfiscal.inf.br/nfcom infAdic,omitempty","TNFComInfNFComInfAdic",false],["GRespTec","http://www.portalfiscal.inf.br/nfcom gRespTec,omitempty","TRespTec",false]],"TNFComInfNFComAssinante":[["InnerXML",",innerxml","string",false]],"TNFComInfNFComAutXML":[["CNPJ","http://www.portalfiscal.inf.br/nfcom CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfcom CPF,omitempty","TCPF",false]],"TNFComInfNFComDest":[["XNome","http://www.portalfiscal.inf.br/nfcom xNome","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfcom CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/nfcom CPF,omitempty","TCPF",false],["IDOutros","http://www.portalfiscal.inf.br/nfcom idOutros,omitempty","string",false],["IndIEDest","http://www.portalfiscal.inf.br/nfcom indIEDest","TIndIEDest",false],["IE","http://www.portalfiscal.inf.br/nfcom IE,omitempty","TIeDest",false],["IM","http://www.portalfiscal.inf.br/nfcom IM,omitempty","string",false],["EnderDest","http://www.portalfiscal.inf.br/nfcom enderDest","TEndeDest",false]],"TNFComInfNFComDet":[["NItem","nItem,attr","string",false],["ChNFComAnt","chNFComAnt,attr,omitempty","TChDFe",false],["NItemAnt","nItemAnt,attr,omitempty","string",false],["IndNFComAntPapelFatCentral","indNFComAntPapelFatCentral,attr,omitempty","string",false],["Prod","http://www.portalfiscal.inf.br/nfcom prod","TNFComInfNFComDetProd",false],["Imposto","http://www.portalfiscal.inf.br/nfcom imposto","TImp",false],["GProcRef","http://www.portalfiscal.inf.br/nfcom gProcRef,omitempty","TNFComInfNFComDetGProcRef",false],["GRessarc","http://www.portalfiscal.inf.br/nfcom gRessarc,omitempty","TNFComInfNFComDetGRessarc",false],["InfAdProd","http://www.portalfiscal.inf.br/nfcom infAdProd,omitempty","string",false]],"TNFComInfNFComDetGProcRef":[["VItem","http://www.portalfiscal.inf.br/nfcom vItem","string",false],["QFaturada","http://www.portalfiscal.inf.br/nfcom qFaturada","TDec11001104",false],["VProd","http://www.portalfiscal.inf.br/nfcom vProd","string",false],["VDesc","http://www.portalfiscal.inf.br/nfcom vDesc,omitempty","TDec1302Opc",false],["VOutro","http://www.portalfiscal.inf.br/nfcom vOutro,omitempty","TDec1302Opc",false],["IndDevolucao","http://www.portalfiscal.inf.br/nfcom indDevolucao,omitempty","string",false],["VBC","http://www.portalfiscal.inf.br/nfcom vBC,omitempty","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nfcom pICMS,omitempty","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nfcom vICMS,omitempty","TDec1302",false],["VPIS","http://www.portalfiscal.inf.br/nfcom vPIS,omitempty","TDec1302",false],["VCOFINS","http://www.portalfiscal.inf.br/nfcom vCOFINS,omitempty","TDec1302",false],["VFCP","http://www.portalfiscal.inf.br/nfcom vFCP,omitempty","TDec1302",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TNFComInfNFComDetGProcRefGIBSCBS",false],["GProc","http://www.portalfiscal.inf.br/nfcom gProc,omitempty","TNFComInfNFComDetGProcRefGProc",true]],"TNFComInfNFComDetGProcRefGIBSCBS":[["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfcom vIBSUF","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfcom vIBSMun","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false]],"TNFComInfNFComDetGProcRefGProc":[["TpProc","http://www.portalfiscal.inf.br/nfcom tpProc","TProcesso",false],["NProcesso","http://www.portalfiscal.inf.br/nfcom nProcesso","string",false]],"TNFComInfNFComDetGRessarc":[["TpRessarc","http://www.portalfiscal.inf.br/nfcom tpRessarc","TRessarcimento",false],["DRef","http://www.portalfiscal.inf.br/nfcom dRef","TData",false],["NProcesso","http://www.portalfiscal.inf.br/nfcom nProcesso,omitempty","string",false],["NProtReclama","http://www.portalfiscal.inf.br/nfcom nProtReclama,omitempty","string",false],["XObs","http://www.portalfiscal.inf.br/nfcom xObs,omitempty","string",false]],"TNFComInfNFComDetProd":[["CProd","http://www.portalfiscal.inf.br/nfcom cProd","string",false],["XProd","http://www.portalfiscal.inf.br/nfcom xProd","string",false],["CClass","http://www.portalfiscal.inf.br/nfcom cClass","string",false],["CFOP","http://www.portalfiscal.inf.br/nfcom CFOP,omitempty","TCFOP",false],["CNPJLD","http://www.portalfiscal.inf.br/nfcom CNPJLD,omitempty","TCNPJ",false],["UMed","http://www.portalfiscal.inf.br/nfcom uMed","TUMedItem",false],["QFaturada","http://www.portalfiscal.inf.br/nfcom qFaturada","TDec11001104",false],["VItem","http://www.portalfiscal.inf.br/nfcom vItem","string",false],["VDesc","http://www.portalfiscal.inf.br/nfcom vDesc,omitempty","TDec1302Opc",false],["VOutro","http://www.portalfiscal.inf.br/nfcom vOutro,omitempty","TDec1302Opc",false],["VProd","http://www.portalfiscal.inf.br/nfcom vProd","string",false],["VItemLiq","http://www.portalfiscal.inf.br/nfcom vItemLiq,omitempty","string",false],["VProdLiq","http://www.portalfiscal.inf.br/nfcom vProdLiq,omitempty","string",false],["DExpiracao","http://www.portalfiscal.inf.br/nfcom dExpiracao,omitempty","TData",false],["IndDevolucao","http://www.portalfiscal.inf.br/nfcom indDevolucao,omitempty","string",false],["CNPJCobrTerc","http://www.portalfiscal.inf.br/nfcom CNPJCobrTerc,omitempty","TCNPJ",false],["GPagAntecipado","http://www.portalfiscal.inf.br/nfcom gPagAntecipado,omitempty","TNFComInfNFComDetProdGPagAntecipado",false]],"TNFComInfNFComDetProdGPagAntecipado":[["ChDFePagAnt","http://www.portalfiscal.inf.br/nfcom chDFePagAnt","TChDFe",false],["NItemPagAnt","http://www.portalfiscal.inf.br/nfcom nItemPagAnt,omitempty","string",false]],"TNFComInfNFComEmit":[["CNPJ","http://www.portalfiscal.inf.br/nfcom CNPJ","TCNPJ",false],["IE","http://www.portalfiscal.inf.br/nfcom IE","TIe",false],["IEUFDest","http://www.portalfiscal.inf.br/nfcom IEUFDest,omitempty","string",false],["CRT","http://www.portalfiscal.inf.br/nfcom CRT","TCRT",false],["XNome","http://www.portalfiscal.inf.br/nfcom xNome","string",false],["XFant","http://www.portalfiscal.inf.br/nfcom xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/nfcom enderEmit","TEndeEmi",false],["ISUFEmit","http://www.portalfiscal.inf.br/nfcom ISUFEmit,omitempty","string",false],["TpRegimeIBSCBS","http://www.portalfiscal.inf.br/nfcom tpRegimeIBSCBS,omitempty","TRegimeIBSCBS",false]],"TNFComInfNFComGCofat":[["ChNFComLocal","http://www.portalfiscal.inf.br/nfcom chNFComLocal,omitempty","TChDFe",false],["GNF","http://www.portalfiscal.inf.br/nfcom gNF,omitempty","TNFComInfNFComGCofatGNF",false]],"TNFComInfNFComGCofatGNF":[["CNPJ","http://www.portalfiscal.inf.br/nfcom CNPJ","TCNPJ",false],["Mod","http://www.portalfiscal.inf.br/nfcom mod","TModNFPapel",false],["Serie","http://www.portalfiscal.inf.br/nfcom serie","string",false],["NNF","http://www.portalfiscal.inf.br/nfcom nNF","TNF",false],["CompetEmis","http://www.portalfiscal.inf.br/nfcom CompetEmis","TCompet",false],["Hash115","http://www.portalfiscal.inf.br/nfcom hash115,omitempty","string",false]],"TNFComInfNFComGFat":[["CompetFat","http://www.portalfiscal.inf.br/nfcom CompetFat","TCompet",false],["DVencFat","http://www.portalfiscal.inf.br/nfcom dVencFat","TData",false],["DPerUsoIni","http://www.portalfiscal.inf.br/nfcom dPerUsoIni,omitempty","TData",false],["DPerUsoFim","http://www.portalfiscal.inf.br/nfcom dPerUsoFim,omitempty","TData",false],["CodBarras","http://www.portalfiscal.inf.br/nfcom codBarras","string",false],["CodDebAuto","http://www.portalfiscal.inf.br/nfcom codDebAuto,omitempty","string",false],["CodBanco","http://www.portalfiscal.inf.br/nfcom codBanco,omitempty","string",false],["CodAgencia","http://www.portalfiscal.inf.br/nfcom codAgencia,omitempty","string",false],["EnderCorresp","http://www.portalfiscal.inf.br/nfcom enderCorresp,omitempty","TEndeEmi",false],["GPIX","http://www.portalfiscal.inf.br/nfcom gPIX,omitempty","TNFComInfNFComGFatGPIX",false]],"TNFComInfNFComGFatCentral":[["CNPJ","http://www.portalfiscal.inf.br/nfcom CNPJ","TCNPJ",false],["CUF","http://www.portalfiscal.inf.br/nfcom cUF","TCodUFIBGE",false]],"TNFComInfNFComGFatGPIX":[["URLQRCodePIX","http://www.portalfiscal.inf.br/nfcom urlQRCodePIX","string",false]],"TNFComInfNFComGFidelidade":[["QtdSaldoPts","http://www.portalfiscal.inf.br/nfcom qtdSaldoPts","string",false],["DRefSaldoPts","http://www.portalfiscal.inf.br/nfcom dRefSaldoPts","TData",false],["QtdPtsResg","http://www.portalfiscal.inf.br/nfcom qtdPtsResg","string",false],["DRefResgPts","http://www.portalfiscal.inf.br/nfcom dRefResgPts","TData",false]],"TNFComInfNFComGSub":[["ChNFCom","http://www.portalfiscal.inf.br/nfcom chNFCom,omitempty","TChDFe",false],["GNF","http://www.portalfiscal.inf.br/nfcom gNF,omitempty","TNFComInfNFComGSubGNF",false],["MotSub","http://www.portalfiscal.inf.br/nfcom motSub","TMotSub",false]],"TNFComInfNFComGSubGNF":[["CNPJ","http://www.portalfiscal.inf.br/nfcom CNPJ","TCNPJ",false],["Mod","http://www.portalfiscal.inf.br/nfcom mod","TModNFPapel",false],["Serie","http://www.portalfiscal.inf.br/nfcom serie","string",false],["NNF","http://www.portalfiscal.inf.br/nfcom nNF","TNF",false],["CompetEmis","http://www.portalfiscal.inf.br/nfcom CompetEmis","TCompet",false],["Hash115","http://www.portalfiscal.inf.br/nfcom hash115,omitempty","string",false]],"TNFComInfNFComIde":[["CUF","http://www.portalfiscal.inf.br/nfcom cUF","TCodUFIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/nfcom tpAmb","TAmb",false],["Mod","http://www.portalfiscal.inf.br/nfcom mod","TModNFCom",false],["Serie","http://www.portalfiscal.inf.br/nfcom serie","TSerie",false],["NNF","http://www.portalfiscal.inf.br/nfcom nNF","TNF",false],["CNF","http://www.portalfiscal.inf.br/nfcom cNF","string",false],["CDV","http://www.portalfiscal.inf.br/nfcom cDV","string",false],["DhEmi","http://www.portalfiscal.inf.br/nfcom dhEmi","TDateTimeUTC",false],["TpEmis","http://www.portalfiscal.inf.br/nfcom tpEmis","TtpEmis",false],["NSiteAutoriz","http://www.portalfiscal.inf.br/nfcom nSiteAutoriz","string",false],["CMunFG","http://www.portalfiscal.inf.br/nfcom cMunFG","TCodMunIBGE",false],["FinNFCom","http://www.portalfiscal.inf.br/nfcom finNFCom","TFinNFCom",false],["TpFat","http://www.portalfiscal.inf.br/nfcom tpFat","TFatNFCom",false],["VerProc","http://www.portalfiscal.inf.br/nfcom verProc","string",false],["IndPrePago","http://www.portalfiscal.inf.br/nfcom indPrePago,omitempty","string",false],["IndCessaoMeiosRede","http://www.portalfiscal.inf.br/nfcom indCessaoMeiosRede,omitempty","string",false],["IndNotaEntrada","http://www.portalfiscal.inf.br/nfcom indNotaEntrada,omitempty","string",false],["DhCont","http://www.portalfiscal.inf.br/nfcom dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/nfcom xJust,omitempty","string",false],["GCompraGov","http://www.portalfiscal.inf.br/nfcom gCompraGov,omitempty","TCompraGovReduzido",false],["TpPagAnt","http://www.portalfiscal.inf.br/nfcom tpPagAnt,omitempty","TPagAnt",false]],"TNFComInfNFComInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/nfcom infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/nfcom infCpl,omitempty","string",true]],"TNFComInfNFComPgtoVinc":[["Pgto","http://www.portalfiscal.inf.br/nfcom pgto,omitempty","TPagamentoRTC",true]],"TNFComInfNFComSupl":[["QRCodNFCom","http://www.portalfiscal.inf.br/nfcom qrCodNFCom","string",false]],"TNFComInfNFComTotal":[["VProd","http://www.portalfiscal.inf.br/nfcom vProd","TDec1302",false],["VProdLiq","http://www.portalfiscal.inf.br/nfcom vProdLiq,omitempty","TDec1302",false],["ICMSTot","http://www.portalfiscal.inf.br/nfcom ICMSTot","TNFComInfNFComTotalICMSTot",false],["VCOFINS","http://www.portalfiscal.inf.br/nfcom vCOFINS","TDec1302",false],["VPIS","http://www.portalfiscal.inf.br/nfcom vPIS","TDec1302",false],["VFUNTTEL","http://www.portalfiscal.inf.br/nfcom vFUNTTEL","TDec1302",false],["VFUST","http://www.portalfiscal.inf.br/nfcom vFUST","TDec1302",false],["VRetTribTot","http://www.portalfiscal.inf.br/nfcom vRetTribTot","TNFComInfNFComTotalVRetTribTot",false],["VDesc","http://www.portalfiscal.inf.br/nfcom vDesc","TDec1302",false],["VOutro","http://www.portalfiscal.inf.br/nfcom vOutro","TDec1302",false],["VNF","http://www.portalfiscal.inf.br/nfcom vNF","TDec1302",false],["IBSCBSTot","http://www.portalfiscal.inf.br/nfcom IBSCBSTot,omitempty","TIBSCBSTot",false],["VTotDFe","http://www.portalfiscal.inf.br/nfcom vTotDFe,omitempty","TDec1302",false]],"TNFComInfNFComTotalICMSTot":[["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302",false],["VICMS","http://www.portalfiscal.inf.br/nfcom vICMS","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nfcom vICMSDeson","TDec1302",false],["VFCP","http://www.portalfiscal.inf.br/nfcom vFCP","TDec1302",false]],"TNFComInfNFComTotalVRetTribTot":[["VRetPIS","http://www.portalfiscal.inf.br/nfcom vRetPIS","TDec1302",false],["VRetCOFINS","http://www.portalfiscal.inf.br/nfcom vRetCofins","TDec1302",false],["VRetCSLL","http://www.portalfiscal.inf.br/nfcom vRetCSLL","TDec1302",false],["VIRRF","http://www.portalfiscal.inf.br/nfcom vIRRF","TDec1302",false]],"TPagRef":[["RefDFe","http://www.portalfiscal.inf.br/nfcom refDFe,omitempty","TChDFeRTC",true]],"TPagamentoRTC":[["NPag","nPag,attr","string",false],["IDTransacao","idTransacao,attr","string",false],["TpMeioPgto","http://www.portalfiscal.inf.br/nfcom tpMeioPgto","string",false],["CNPJReceb","http://www.portalfiscal.inf.br/nfcom CNPJReceb","TCNPJRTC",false],["CNPJBasePSP","http://www.portalfiscal.inf.br/nfcom CNPJBasePSP","TCNPJBaseRTC",false]],"TProtNFCom":[["Versao","versao,attr","TVerNFCom",false],["InfProt","http://www.portalfiscal.inf.br/nfcom infProt","TProtNFComInfProt",false],["InfFisco","http://www.portalfiscal.inf.br/nfcom infFisco,omitempty","TProtNFComInfFisco",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtNFComInfFisco":[["CMsg","http://www.portalfiscal.inf.br/nfcom cMsg","string",false],["XMsg","http://www.portalfiscal.inf.br/nfcom xMsg","TMotivo",false]],"TProtNFComInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/nfcom tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nfcom verAplic","TVerAplic",false],["ChNFCom","http://www.portalfiscal.inf.br/nfcom chNFCom","TChDFe",false],["DhRecbto","http://www.portalfiscal.inf.br/nfcom dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/nfcom nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/nfcom digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/nfcom cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/nfcom xMotivo","TMotivo",false]],"TRed":[["PRedAliq","http://www.portalfiscal.inf.br/nfcom pRedAliq","TDec030204RTC",false],["PAliqEfet","http://www.portalfiscal.inf.br/nfcom pAliqEfet","TDec030204RTC",false]],"TRespTec":[["CNPJ","http://www.portalfiscal.inf.br/nfcom CNPJ","TCNPJ",false],["XContato","http://www.portalfiscal.inf.br/nfcom xContato","string",false],["Email","http://www.portalfiscal.inf.br/nfcom email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/nfcom fone","string",false],["IDCSRT","http://www.portalfiscal.inf.br/nfcom idCSRT,omitempty","string",false],["HashCSRT","http://www.portalfiscal.inf.br/nfcom hashCSRT,omitempty","string",false]],"TRetEnviNFCom":[["Versao","versao,attr","TVerNFCom",false],["TpAmb","http://www.portalfiscal.inf.br/nfcom tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/nfcom cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/nfcom verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/nfcom cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/nfcom xMotivo","TMotivo",false],["InfRec","http://www.portalfiscal.inf.br/nfcom infRec,omitempty","TRetEnviNFComInfRec",false]],"TRetEnviNFComInfRec":[["NRec","http://www.portalfiscal.inf.br/nfcom nRec","TRec",false],["DhRecbto","http://www.portalfiscal.inf.br/nfcom dhRecbto","TDateTimeUTC",false],["TMed","http://www.portalfiscal.inf.br/nfcom tMed","string",false]],"TRetNFCom":[["Versao","versao,attr","TVerNFCom",false],["TpAmb","http://www.portalfiscal.inf.br/nfcom tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/nfcom cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/nfcom verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/nfcom cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/nfcom xMotivo","TMotivo",false],["ProtNFCom","http://www.portalfiscal.inf.br/nfcom protNFCom,omitempty","TProtNFCom",false]],"TTotalSN":[["VRBSNTot","http://www.portalfiscal.inf.br/nfcom vRBSNTot","TDec1302RTC",false],["VIBSSNTot","http://www.portalfiscal.inf.br/nfcom vIBSSNTot,omitempty","TDec1302RTC",false],["VIBSSNtotPendSusp","http://www.portalfiscal.inf.br/nfcom vIBSSNtotPendSusp,omitempty","TDec1302RTC",false],["VCBSSNTot","http://www.portalfiscal.inf.br/nfcom vCBSSNTot,omitempty","TDec1302RTC",false],["VCBSSNtotPendSusp","http://www.portalfiscal.inf.br/nfcom vCBSSNtotPendSusp,omitempty","TDec1302RTC",false]],"TTransfCred":[["VIBS","http://www.portalfiscal.inf.br/nfcom vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false]],"TTribBPe":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false]],"TTribCTe":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false]],"TTribCompraGov":[["PAliqIBSUF","http://www.portalfiscal.inf.br/nfcom pAliqIBSUF","TDec030204RTC",false],["VTribIBSUF","http://www.portalfiscal.inf.br/nfcom vTribIBSUF","TDec1302RTC",false],["PAliqIBSMun","http://www.portalfiscal.inf.br/nfcom pAliqIBSMun","TDec030204RTC",false],["VTribIBSMun","http://www.portalfiscal.inf.br/nfcom vTribIBSMun","TDec1302RTC",false],["PAliqCBS","http://www.portalfiscal.inf.br/nfcom pAliqCBS","TDec030204RTC",false],["VTribCBS","http://www.portalfiscal.inf.br/nfcom vTribCBS","TDec1302RTC",false]],"TTribItemSN":[["NItem","nItem,attr","string",false],["VRBSNItem","http://www.portalfiscal.inf.br/nfcom vRBSNItem","TDec1302RTC",false],["TpRBSN","http://www.portalfiscal.inf.br/nfcom tpRBSN","TRBSN",false],["PIBSSN","http://www.portalfiscal.inf.br/nfcom pIBSSN,omitempty","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/nfcom vIBSSN,omitempty","TDec1302RTC",false],["PCBSSN","http://www.portalfiscal.inf.br/nfcom pCBSSN,omitempty","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/nfcom vCBSSN,omitempty","TDec1302RTC",false],["VIBSPendSusp","http://www.portalfiscal.inf.br/nfcom vIBSPendSusp,omitempty","TDec1302RTC",false],["VCBSPendSusp","http://www.portalfiscal.inf.br/nfcom vCBSPendSusp,omitempty","TDec1302RTC",false]],"TTribNF3e":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFAg":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFCe":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/nfcom gIBSCBSMono,omitempty","TMonofasia",false]],"TTribNFCom":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFGas":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFe":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/nfcom gIBSCBSMono,omitempty","TMonofasia",false],["GTransfCred","http://www.portalfiscal.inf.br/nfcom gTransfCred,omitempty","TTransfCred",false],["GAjusteCompet","http://www.portalfiscal.inf.br/nfcom gAjusteCompet,omitempty","TAjusteCompet",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false],["GCredPresOper","http://www.portalfiscal.inf.br/nfcom gCredPresOper,omitempty","TCredPresOper",false],["GCredPresIBSZFM","http://www.portalfiscal.inf.br/nfcom gCredPresIBSZFM,omitempty","TCredPresIBSZFM",false]],"TTribRegular":[["CSTReg","http://www.portalfiscal.inf.br/nfcom CSTReg","TCST",false],["CClassTribReg","http://www.portalfiscal.inf.br/nfcom cClassTribReg","TcClassTrib",false],["PAliqEfetRegIBSUF","http://www.portalfiscal.inf.br/nfcom pAliqEfetRegIBSUF","TDec030204RTC",false],["VTribRegIBSUF","http://www.portalfiscal.inf.br/nfcom vTribRegIBSUF","TDec1302RTC",false],["PAliqEfetRegIBSMun","http://www.portalfiscal.inf.br/nfcom pAliqEfetRegIBSMun","TDec030204RTC",false],["VTribRegIBSMun","http://www.portalfiscal.inf.br/nfcom vTribRegIBSMun","TDec1302RTC",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfcom pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfcom vTribRegCBS","TDec1302RTC",false]],"TTribSN":[["GIBSSN","http://www.portalfiscal.inf.br/nfcom gIBSSN,omitempty","TTribSNGIBSSN",false],["GCBSSN","http://www.portalfiscal.inf.br/nfcom gCBSSN,omitempty","TTribSNGCBSSN",false]],"TTribSNGCBSSN":[["PCBSSN","http://www.portalfiscal.inf.br/nfcom pCBSSN","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/nfcom vCBSSN","TDec1302RTC",false]],"TTribSNGIBSSN":[["PIBSSN","http://www.portalfiscal.inf.br/nfcom pIBSSN","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/nfcom vIBSSN","TDec1302RTC",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]}"##;
