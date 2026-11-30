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
pub type TAmb = std::string::String;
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
pub type TCListServ = std::string::String;
pub type TCOrgaoIBGE = std::string::String;
pub type TCST = std::string::String;
pub type TChDFeRTC = std::string::String;
pub type TChNFe = std::string::String;
pub type TCNPJ = std::string::String;
pub type TCNPJBaseRTC = std::string::String;
pub type TCNPJOpc = std::string::String;
pub type TCNPJRTC = std::string::String;
pub type TCNPJVar = std::string::String;
pub type TCodMunIBGE = std::string::String;
pub type TCodUFIBGE = std::string::String;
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
#[derive(Debug, Clone, Default)]
pub struct TConsReciNFe {
    pub Versao: TVerNFe,
    pub TpAmb: TAmb,
    pub NRec: TRec,
}
impl crate::XmlValue for TConsReciNFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            NRec: crate::XmlValue::read_value(&_value["NRec"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("NRec".to_owned(), crate::XmlValue::write_value(&self.NRec));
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
pub type TDec0104v = std::string::String;
pub type TDec0204v = std::string::String;
pub type TDec0302Max100 = std::string::String;
pub type TDec030204RTC = std::string::String;
pub type TDec0302a04 = std::string::String;
pub type TDec0302a04Max100 = std::string::String;
pub type TDec0302a04Opc = std::string::String;
pub type TDec0304Max100 = std::string::String;
pub type TDec03v00a04Max100Opc = std::string::String;
pub type TDec0803v = std::string::String;
pub type TDec1104 = std::string::String;
pub type TDec1104OpRTC = std::string::String;
pub type TDec1104Opc = std::string::String;
pub type TDec1104v = std::string::String;
pub type TDec1110v = std::string::String;
pub type TDec1203 = std::string::String;
pub type TDec1204 = std::string::String;
pub type TDec1204Opc = std::string::String;
pub type TDec1204temperatura = std::string::String;
pub type TDec1204v = std::string::String;
pub type TDec1302 = std::string::String;
pub type TDec1302Opc = std::string::String;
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
#[derive(Debug, Clone, Default)]
pub struct TEnderEmi {
    pub XLgr: std::string::String,
    pub Nro: std::string::String,
    pub XCpl: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XBairro: std::string::String,
    pub CMun: TCodMunIBGE,
    pub XMun: std::string::String,
    pub UF: TUFEmi,
    pub CEP: std::string::String,
    pub CPais: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XPais: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Fone: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TEnderEmi {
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
    pub UF: TUF,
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
pub type TEnteGov = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TEnviNFe {
    pub Versao: TVerNFe,
    pub IDLote: TIDLote,
    pub IndSinc: std::string::String,
    pub NFe: std::vec::Vec<TNFe>,
}
impl crate::XmlValue for TEnviNFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            IDLote: crate::XmlValue::read_value(&_value["IDLote"])?,
            IndSinc: crate::XmlValue::read_value(&_value["IndSinc"])?,
            NFe: crate::XmlValue::read_value(&_value["NFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("IDLote".to_owned(), crate::XmlValue::write_value(&self.IDLote));
        fields.insert("IndSinc".to_owned(), crate::XmlValue::write_value(&self.IndSinc));
        fields.insert("NFe".to_owned(), crate::XmlValue::write_value(&self.NFe));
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
pub type TFinNFe = std::string::String;
pub type TGuid = std::string::String;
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
pub struct TIBSCBSMonoTotGTribSN {
    pub VIBSSN: TDec1302RTC,
    pub VCBSSN: TDec1302RTC,
}
impl crate::XmlValue for TIBSCBSMonoTotGTribSN {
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
pub struct TIBSCBSMonoTot {
    pub VBCIBSCBS: TDec1302RTC,
    pub GIBS: std::option::Option<std::boxed::Box<TIBSCBSMonoTotGIBS>>,
    pub GCBS: std::option::Option<std::boxed::Box<TIBSCBSMonoTotGCBS>>,
    pub GMono: std::option::Option<std::boxed::Box<TIBSCBSMonoTotGMono>>,
    pub GEstornoCred: std::option::Option<std::boxed::Box<TIBSCBSMonoTotGEstornoCred>>,
    pub GTribSN: std::option::Option<std::boxed::Box<TIBSCBSMonoTotGTribSN>>,
}
impl crate::XmlValue for TIBSCBSMonoTot {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCIBSCBS: crate::XmlValue::read_value(&_value["VBCIBSCBS"])?,
            GIBS: crate::XmlValue::read_value(&_value["GIBS"])?,
            GCBS: crate::XmlValue::read_value(&_value["GCBS"])?,
            GMono: crate::XmlValue::read_value(&_value["GMono"])?,
            GEstornoCred: crate::XmlValue::read_value(&_value["GEstornoCred"])?,
            GTribSN: crate::XmlValue::read_value(&_value["GTribSN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCIBSCBS".to_owned(), crate::XmlValue::write_value(&self.VBCIBSCBS));
        fields.insert("GIBS".to_owned(), crate::XmlValue::write_value(&self.GIBS));
        fields.insert("GCBS".to_owned(), crate::XmlValue::write_value(&self.GCBS));
        fields.insert("GMono".to_owned(), crate::XmlValue::write_value(&self.GMono));
        fields.insert("GEstornoCred".to_owned(), crate::XmlValue::write_value(&self.GEstornoCred));
        fields.insert("GTribSN".to_owned(), crate::XmlValue::write_value(&self.GTribSN));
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
pub type TIeDestNaoIsento = std::string::String;
pub type TIeST = std::string::String;
pub type TIndDoacao = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TInfRespTec {
    pub CNPJ: TCNPJOpc,
    pub XContato: std::string::String,
    pub Email: std::string::String,
    pub Fone: std::string::String,
    pub IDCSRT: std::option::Option<std::boxed::Box<std::string::String>>,
    pub HashCSRT: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TInfRespTec {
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
pub struct TIPIIPITrib {
    pub CST: std::string::String,
    pub VBC: std::option::Option<std::boxed::Box<TDec1302>>,
    pub PIPI: std::option::Option<std::boxed::Box<TDec0302a04>>,
    pub QUnid: std::option::Option<std::boxed::Box<TDec1204v>>,
    pub VUnid: std::option::Option<std::boxed::Box<TDec1104>>,
    pub VIPI: TDec1302,
}
impl crate::XmlValue for TIPIIPITrib {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            PIPI: crate::XmlValue::read_value(&_value["PIPI"])?,
            QUnid: crate::XmlValue::read_value(&_value["QUnid"])?,
            VUnid: crate::XmlValue::read_value(&_value["VUnid"])?,
            VIPI: crate::XmlValue::read_value(&_value["VIPI"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("PIPI".to_owned(), crate::XmlValue::write_value(&self.PIPI));
        fields.insert("QUnid".to_owned(), crate::XmlValue::write_value(&self.QUnid));
        fields.insert("VUnid".to_owned(), crate::XmlValue::write_value(&self.VUnid));
        fields.insert("VIPI".to_owned(), crate::XmlValue::write_value(&self.VIPI));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TIPIIPINT {
    pub CST: std::string::String,
}
impl crate::XmlValue for TIPIIPINT {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TIPI {
    pub CNPJProd: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CSelo: std::option::Option<std::boxed::Box<std::string::String>>,
    pub QSelo: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CEnq: std::string::String,
    pub IPITrib: std::option::Option<std::boxed::Box<TIPIIPITrib>>,
    pub IPINT: std::option::Option<std::boxed::Box<TIPIIPINT>>,
}
impl crate::XmlValue for TIPI {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJProd: crate::XmlValue::read_value(&_value["CNPJProd"])?,
            CSelo: crate::XmlValue::read_value(&_value["CSelo"])?,
            QSelo: crate::XmlValue::read_value(&_value["QSelo"])?,
            CEnq: crate::XmlValue::read_value(&_value["CEnq"])?,
            IPITrib: crate::XmlValue::read_value(&_value["IPITrib"])?,
            IPINT: crate::XmlValue::read_value(&_value["IPINT"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJProd".to_owned(), crate::XmlValue::write_value(&self.CNPJProd));
        fields.insert("CSelo".to_owned(), crate::XmlValue::write_value(&self.CSelo));
        fields.insert("QSelo".to_owned(), crate::XmlValue::write_value(&self.QSelo));
        fields.insert("CEnq".to_owned(), crate::XmlValue::write_value(&self.CEnq));
        fields.insert("IPITrib".to_owned(), crate::XmlValue::write_value(&self.IPITrib));
        fields.insert("IPINT".to_owned(), crate::XmlValue::write_value(&self.IPINT));
        serde_json::Value::Object(fields)
    }
}
pub type TJust = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TLocal {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub XNome: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XLgr: std::string::String,
    pub Nro: std::string::String,
    pub XCpl: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XBairro: std::string::String,
    pub CMun: TCodMunIBGE,
    pub XMun: std::string::String,
    pub UF: TUF,
    pub CEP: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CPais: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XPais: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Fone: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Email: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IE: std::option::Option<std::boxed::Box<TIe>>,
}
impl crate::XmlValue for TLocal {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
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
            IE: crate::XmlValue::read_value(&_value["IE"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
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
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        serde_json::Value::Object(fields)
    }
}
pub type TMed = std::string::String;
pub type TMod = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGIBSMonoAdRemGMonoPadrao {
    pub QBCMono: TDec1104RTC,
    pub AdRemIBS: TDec030204RTC,
    pub VIBSMono: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGIBSMonoAdRemGMonoPadrao {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QBCMono: crate::XmlValue::read_value(&_value["QBCMono"])?,
            AdRemIBS: crate::XmlValue::read_value(&_value["AdRemIBS"])?,
            VIBSMono: crate::XmlValue::read_value(&_value["VIBSMono"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QBCMono".to_owned(), crate::XmlValue::write_value(&self.QBCMono));
        fields.insert("AdRemIBS".to_owned(), crate::XmlValue::write_value(&self.AdRemIBS));
        fields.insert("VIBSMono".to_owned(), crate::XmlValue::write_value(&self.VIBSMono));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGIBSMonoAdRemGMonoReten {
    pub QBCMonoReten: TDec1104RTC,
    pub AdRemIBSReten: TDec030204RTC,
    pub VIBSMonoReten: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGIBSMonoAdRemGMonoReten {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QBCMonoReten: crate::XmlValue::read_value(&_value["QBCMonoReten"])?,
            AdRemIBSReten: crate::XmlValue::read_value(&_value["AdRemIBSReten"])?,
            VIBSMonoReten: crate::XmlValue::read_value(&_value["VIBSMonoReten"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QBCMonoReten".to_owned(), crate::XmlValue::write_value(&self.QBCMonoReten));
        fields.insert("AdRemIBSReten".to_owned(), crate::XmlValue::write_value(&self.AdRemIBSReten));
        fields.insert("VIBSMonoReten".to_owned(), crate::XmlValue::write_value(&self.VIBSMonoReten));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGIBSMonoAdRemGMonoRet {
    pub VIBSMonoRet: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGIBSMonoAdRemGMonoRet {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VIBSMonoRet: crate::XmlValue::read_value(&_value["VIBSMonoRet"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VIBSMonoRet".to_owned(), crate::XmlValue::write_value(&self.VIBSMonoRet));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGIBSMonoAdRemGpBioDiferenca {
    pub QBCBioComb: TDec1104RTC,
    pub VIBSDiferenca: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGIBSMonoAdRemGpBioDiferenca {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QBCBioComb: crate::XmlValue::read_value(&_value["QBCBioComb"])?,
            VIBSDiferenca: crate::XmlValue::read_value(&_value["VIBSDiferenca"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QBCBioComb".to_owned(), crate::XmlValue::write_value(&self.QBCBioComb));
        fields.insert("VIBSDiferenca".to_owned(), crate::XmlValue::write_value(&self.VIBSDiferenca));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGIBSMonoAdRem {
    pub GMonoPadrao: std::option::Option<std::boxed::Box<TMonofasiaGIBSMonoAdRemGMonoPadrao>>,
    pub GMonoReten: std::option::Option<std::boxed::Box<TMonofasiaGIBSMonoAdRemGMonoReten>>,
    pub GMonoRet: std::option::Option<std::boxed::Box<TMonofasiaGIBSMonoAdRemGMonoRet>>,
    pub GpBioDiferenca: std::option::Option<std::boxed::Box<TMonofasiaGIBSMonoAdRemGpBioDiferenca>>,
}
impl crate::XmlValue for TMonofasiaGIBSMonoAdRem {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GMonoPadrao: crate::XmlValue::read_value(&_value["GMonoPadrao"])?,
            GMonoReten: crate::XmlValue::read_value(&_value["GMonoReten"])?,
            GMonoRet: crate::XmlValue::read_value(&_value["GMonoRet"])?,
            GpBioDiferenca: crate::XmlValue::read_value(&_value["GpBioDiferenca"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GMonoPadrao".to_owned(), crate::XmlValue::write_value(&self.GMonoPadrao));
        fields.insert("GMonoReten".to_owned(), crate::XmlValue::write_value(&self.GMonoReten));
        fields.insert("GMonoRet".to_owned(), crate::XmlValue::write_value(&self.GMonoRet));
        fields.insert("GpBioDiferenca".to_owned(), crate::XmlValue::write_value(&self.GpBioDiferenca));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGIBSMonoAdValoremGMonoPadrao {
    pub VBCMono: TDec1302RTC,
    pub PAliqMonoUF: TDec030204RTC,
    pub VIBSMonoUF: TDec1302RTC,
    pub PAliqMonoMun: TDec030204RTC,
    pub VIBSMonoMun: TDec1302RTC,
    pub VIBSMono: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGIBSMonoAdValoremGMonoPadrao {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCMono: crate::XmlValue::read_value(&_value["VBCMono"])?,
            PAliqMonoUF: crate::XmlValue::read_value(&_value["PAliqMonoUF"])?,
            VIBSMonoUF: crate::XmlValue::read_value(&_value["VIBSMonoUF"])?,
            PAliqMonoMun: crate::XmlValue::read_value(&_value["PAliqMonoMun"])?,
            VIBSMonoMun: crate::XmlValue::read_value(&_value["VIBSMonoMun"])?,
            VIBSMono: crate::XmlValue::read_value(&_value["VIBSMono"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCMono".to_owned(), crate::XmlValue::write_value(&self.VBCMono));
        fields.insert("PAliqMonoUF".to_owned(), crate::XmlValue::write_value(&self.PAliqMonoUF));
        fields.insert("VIBSMonoUF".to_owned(), crate::XmlValue::write_value(&self.VIBSMonoUF));
        fields.insert("PAliqMonoMun".to_owned(), crate::XmlValue::write_value(&self.PAliqMonoMun));
        fields.insert("VIBSMonoMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMonoMun));
        fields.insert("VIBSMono".to_owned(), crate::XmlValue::write_value(&self.VIBSMono));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGIBSMonoAdValoremGMonoReten {
    pub VBCMonoReten: TDec1302RTC,
    pub PAliqMonoReten: TDec030204RTC,
    pub VIBSMonoReten: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGIBSMonoAdValoremGMonoReten {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCMonoReten: crate::XmlValue::read_value(&_value["VBCMonoReten"])?,
            PAliqMonoReten: crate::XmlValue::read_value(&_value["PAliqMonoReten"])?,
            VIBSMonoReten: crate::XmlValue::read_value(&_value["VIBSMonoReten"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCMonoReten".to_owned(), crate::XmlValue::write_value(&self.VBCMonoReten));
        fields.insert("PAliqMonoReten".to_owned(), crate::XmlValue::write_value(&self.PAliqMonoReten));
        fields.insert("VIBSMonoReten".to_owned(), crate::XmlValue::write_value(&self.VIBSMonoReten));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGIBSMonoAdValoremGMonoRet {
    pub VIBSMonoRet: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGIBSMonoAdValoremGMonoRet {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VIBSMonoRet: crate::XmlValue::read_value(&_value["VIBSMonoRet"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VIBSMonoRet".to_owned(), crate::XmlValue::write_value(&self.VIBSMonoRet));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGIBSMonoAdValoremGpBioDiferenca {
    pub QBCBioComb: TDec1104RTC,
    pub VIBSDiferenca: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGIBSMonoAdValoremGpBioDiferenca {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QBCBioComb: crate::XmlValue::read_value(&_value["QBCBioComb"])?,
            VIBSDiferenca: crate::XmlValue::read_value(&_value["VIBSDiferenca"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QBCBioComb".to_owned(), crate::XmlValue::write_value(&self.QBCBioComb));
        fields.insert("VIBSDiferenca".to_owned(), crate::XmlValue::write_value(&self.VIBSDiferenca));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGIBSMonoAdValorem {
    pub GMonoPadrao: std::option::Option<std::boxed::Box<TMonofasiaGIBSMonoAdValoremGMonoPadrao>>,
    pub GMonoReten: std::option::Option<std::boxed::Box<TMonofasiaGIBSMonoAdValoremGMonoReten>>,
    pub GMonoRet: std::option::Option<std::boxed::Box<TMonofasiaGIBSMonoAdValoremGMonoRet>>,
    pub GpBioDiferenca: std::option::Option<std::boxed::Box<TMonofasiaGIBSMonoAdValoremGpBioDiferenca>>,
}
impl crate::XmlValue for TMonofasiaGIBSMonoAdValorem {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GMonoPadrao: crate::XmlValue::read_value(&_value["GMonoPadrao"])?,
            GMonoReten: crate::XmlValue::read_value(&_value["GMonoReten"])?,
            GMonoRet: crate::XmlValue::read_value(&_value["GMonoRet"])?,
            GpBioDiferenca: crate::XmlValue::read_value(&_value["GpBioDiferenca"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GMonoPadrao".to_owned(), crate::XmlValue::write_value(&self.GMonoPadrao));
        fields.insert("GMonoReten".to_owned(), crate::XmlValue::write_value(&self.GMonoReten));
        fields.insert("GMonoRet".to_owned(), crate::XmlValue::write_value(&self.GMonoRet));
        fields.insert("GpBioDiferenca".to_owned(), crate::XmlValue::write_value(&self.GpBioDiferenca));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGCBSMonoAdRemGMonoPadrao {
    pub QBCMono: TDec1104RTC,
    pub AdRemCBS: TDec030204RTC,
    pub VCBSMono: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGCBSMonoAdRemGMonoPadrao {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QBCMono: crate::XmlValue::read_value(&_value["QBCMono"])?,
            AdRemCBS: crate::XmlValue::read_value(&_value["AdRemCBS"])?,
            VCBSMono: crate::XmlValue::read_value(&_value["VCBSMono"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QBCMono".to_owned(), crate::XmlValue::write_value(&self.QBCMono));
        fields.insert("AdRemCBS".to_owned(), crate::XmlValue::write_value(&self.AdRemCBS));
        fields.insert("VCBSMono".to_owned(), crate::XmlValue::write_value(&self.VCBSMono));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGCBSMonoAdRemGMonoReten {
    pub QBCMonoReten: TDec1104RTC,
    pub AdRemCBSReten: TDec030204RTC,
    pub VCBSMonoReten: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGCBSMonoAdRemGMonoReten {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QBCMonoReten: crate::XmlValue::read_value(&_value["QBCMonoReten"])?,
            AdRemCBSReten: crate::XmlValue::read_value(&_value["AdRemCBSReten"])?,
            VCBSMonoReten: crate::XmlValue::read_value(&_value["VCBSMonoReten"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QBCMonoReten".to_owned(), crate::XmlValue::write_value(&self.QBCMonoReten));
        fields.insert("AdRemCBSReten".to_owned(), crate::XmlValue::write_value(&self.AdRemCBSReten));
        fields.insert("VCBSMonoReten".to_owned(), crate::XmlValue::write_value(&self.VCBSMonoReten));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGCBSMonoAdRemGMonoRet {
    pub VCBSMonoRet: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGCBSMonoAdRemGMonoRet {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VCBSMonoRet: crate::XmlValue::read_value(&_value["VCBSMonoRet"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VCBSMonoRet".to_owned(), crate::XmlValue::write_value(&self.VCBSMonoRet));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGCBSMonoAdRemGpBioDiferenca {
    pub QBCBioComb: TDec1104RTC,
    pub VCBSDiferenca: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGCBSMonoAdRemGpBioDiferenca {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QBCBioComb: crate::XmlValue::read_value(&_value["QBCBioComb"])?,
            VCBSDiferenca: crate::XmlValue::read_value(&_value["VCBSDiferenca"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QBCBioComb".to_owned(), crate::XmlValue::write_value(&self.QBCBioComb));
        fields.insert("VCBSDiferenca".to_owned(), crate::XmlValue::write_value(&self.VCBSDiferenca));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGCBSMonoAdRem {
    pub GMonoPadrao: std::option::Option<std::boxed::Box<TMonofasiaGCBSMonoAdRemGMonoPadrao>>,
    pub GMonoReten: std::option::Option<std::boxed::Box<TMonofasiaGCBSMonoAdRemGMonoReten>>,
    pub GMonoRet: std::option::Option<std::boxed::Box<TMonofasiaGCBSMonoAdRemGMonoRet>>,
    pub GpBioDiferenca: std::option::Option<std::boxed::Box<TMonofasiaGCBSMonoAdRemGpBioDiferenca>>,
}
impl crate::XmlValue for TMonofasiaGCBSMonoAdRem {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GMonoPadrao: crate::XmlValue::read_value(&_value["GMonoPadrao"])?,
            GMonoReten: crate::XmlValue::read_value(&_value["GMonoReten"])?,
            GMonoRet: crate::XmlValue::read_value(&_value["GMonoRet"])?,
            GpBioDiferenca: crate::XmlValue::read_value(&_value["GpBioDiferenca"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GMonoPadrao".to_owned(), crate::XmlValue::write_value(&self.GMonoPadrao));
        fields.insert("GMonoReten".to_owned(), crate::XmlValue::write_value(&self.GMonoReten));
        fields.insert("GMonoRet".to_owned(), crate::XmlValue::write_value(&self.GMonoRet));
        fields.insert("GpBioDiferenca".to_owned(), crate::XmlValue::write_value(&self.GpBioDiferenca));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGCBSMonoAdValoremGMonoPadrao {
    pub VBCMono: TDec1302RTC,
    pub PAliqMonoCBS: TDec030204RTC,
    pub VCBSMono: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGCBSMonoAdValoremGMonoPadrao {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCMono: crate::XmlValue::read_value(&_value["VBCMono"])?,
            PAliqMonoCBS: crate::XmlValue::read_value(&_value["PAliqMonoCBS"])?,
            VCBSMono: crate::XmlValue::read_value(&_value["VCBSMono"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCMono".to_owned(), crate::XmlValue::write_value(&self.VBCMono));
        fields.insert("PAliqMonoCBS".to_owned(), crate::XmlValue::write_value(&self.PAliqMonoCBS));
        fields.insert("VCBSMono".to_owned(), crate::XmlValue::write_value(&self.VCBSMono));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGCBSMonoAdValoremGMonoReten {
    pub VBCMonoReten: TDec1302RTC,
    pub PAliqMonoReten: TDec030204RTC,
    pub VCBSMonoReten: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGCBSMonoAdValoremGMonoReten {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCMonoReten: crate::XmlValue::read_value(&_value["VBCMonoReten"])?,
            PAliqMonoReten: crate::XmlValue::read_value(&_value["PAliqMonoReten"])?,
            VCBSMonoReten: crate::XmlValue::read_value(&_value["VCBSMonoReten"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCMonoReten".to_owned(), crate::XmlValue::write_value(&self.VBCMonoReten));
        fields.insert("PAliqMonoReten".to_owned(), crate::XmlValue::write_value(&self.PAliqMonoReten));
        fields.insert("VCBSMonoReten".to_owned(), crate::XmlValue::write_value(&self.VCBSMonoReten));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGCBSMonoAdValoremGMonoRet {
    pub VCBSMonoRet: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGCBSMonoAdValoremGMonoRet {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VCBSMonoRet: crate::XmlValue::read_value(&_value["VCBSMonoRet"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VCBSMonoRet".to_owned(), crate::XmlValue::write_value(&self.VCBSMonoRet));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGCBSMonoAdValoremGpBioDiferenca {
    pub QBCBioComb: TDec1104RTC,
    pub VCBSDiferenca: TDec1302RTC,
}
impl crate::XmlValue for TMonofasiaGCBSMonoAdValoremGpBioDiferenca {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QBCBioComb: crate::XmlValue::read_value(&_value["QBCBioComb"])?,
            VCBSDiferenca: crate::XmlValue::read_value(&_value["VCBSDiferenca"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QBCBioComb".to_owned(), crate::XmlValue::write_value(&self.QBCBioComb));
        fields.insert("VCBSDiferenca".to_owned(), crate::XmlValue::write_value(&self.VCBSDiferenca));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasiaGCBSMonoAdValorem {
    pub GMonoPadrao: std::option::Option<std::boxed::Box<TMonofasiaGCBSMonoAdValoremGMonoPadrao>>,
    pub GMonoReten: std::option::Option<std::boxed::Box<TMonofasiaGCBSMonoAdValoremGMonoReten>>,
    pub GMonoRet: std::option::Option<std::boxed::Box<TMonofasiaGCBSMonoAdValoremGMonoRet>>,
    pub GpBioDiferenca: std::option::Option<std::boxed::Box<TMonofasiaGCBSMonoAdValoremGpBioDiferenca>>,
}
impl crate::XmlValue for TMonofasiaGCBSMonoAdValorem {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GMonoPadrao: crate::XmlValue::read_value(&_value["GMonoPadrao"])?,
            GMonoReten: crate::XmlValue::read_value(&_value["GMonoReten"])?,
            GMonoRet: crate::XmlValue::read_value(&_value["GMonoRet"])?,
            GpBioDiferenca: crate::XmlValue::read_value(&_value["GpBioDiferenca"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GMonoPadrao".to_owned(), crate::XmlValue::write_value(&self.GMonoPadrao));
        fields.insert("GMonoReten".to_owned(), crate::XmlValue::write_value(&self.GMonoReten));
        fields.insert("GMonoRet".to_owned(), crate::XmlValue::write_value(&self.GMonoRet));
        fields.insert("GpBioDiferenca".to_owned(), crate::XmlValue::write_value(&self.GpBioDiferenca));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMonofasia {
    pub GIBSMonoAdRem: std::option::Option<std::boxed::Box<TMonofasiaGIBSMonoAdRem>>,
    pub GIBSMonoAdValorem: std::option::Option<std::boxed::Box<TMonofasiaGIBSMonoAdValorem>>,
    pub GCBSMonoAdRem: std::option::Option<std::boxed::Box<TMonofasiaGCBSMonoAdRem>>,
    pub GCBSMonoAdValorem: std::option::Option<std::boxed::Box<TMonofasiaGCBSMonoAdValorem>>,
    pub VTotIBSMonoItem: TDec1302RTC,
    pub VTotCBSMonoItem: TDec1302RTC,
}
impl crate::XmlValue for TMonofasia {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GIBSMonoAdRem: crate::XmlValue::read_value(&_value["GIBSMonoAdRem"])?,
            GIBSMonoAdValorem: crate::XmlValue::read_value(&_value["GIBSMonoAdValorem"])?,
            GCBSMonoAdRem: crate::XmlValue::read_value(&_value["GCBSMonoAdRem"])?,
            GCBSMonoAdValorem: crate::XmlValue::read_value(&_value["GCBSMonoAdValorem"])?,
            VTotIBSMonoItem: crate::XmlValue::read_value(&_value["VTotIBSMonoItem"])?,
            VTotCBSMonoItem: crate::XmlValue::read_value(&_value["VTotCBSMonoItem"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GIBSMonoAdRem".to_owned(), crate::XmlValue::write_value(&self.GIBSMonoAdRem));
        fields.insert("GIBSMonoAdValorem".to_owned(), crate::XmlValue::write_value(&self.GIBSMonoAdValorem));
        fields.insert("GCBSMonoAdRem".to_owned(), crate::XmlValue::write_value(&self.GCBSMonoAdRem));
        fields.insert("GCBSMonoAdValorem".to_owned(), crate::XmlValue::write_value(&self.GCBSMonoAdValorem));
        fields.insert("VTotIBSMonoItem".to_owned(), crate::XmlValue::write_value(&self.VTotIBSMonoItem));
        fields.insert("VTotCBSMonoItem".to_owned(), crate::XmlValue::write_value(&self.VTotCBSMonoItem));
        serde_json::Value::Object(fields)
    }
}
pub type TMotivo = std::string::String;
pub type TNF = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeIdeNFrefRefNF {
    pub CUF: TCodUFIBGE,
    pub AAMM: std::string::String,
    pub CNPJ: TCNPJ,
    pub Mod: std::string::String,
    pub Serie: TSerie,
    pub NNF: TNF,
}
impl crate::XmlValue for TNFeInfNFeIdeNFrefRefNF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            AAMM: crate::XmlValue::read_value(&_value["AAMM"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            Mod: crate::XmlValue::read_value(&_value["Mod"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NNF: crate::XmlValue::read_value(&_value["NNF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CUF".to_owned(), crate::XmlValue::write_value(&self.CUF));
        fields.insert("AAMM".to_owned(), crate::XmlValue::write_value(&self.AAMM));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("Mod".to_owned(), crate::XmlValue::write_value(&self.Mod));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NNF".to_owned(), crate::XmlValue::write_value(&self.NNF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeIdeNFrefRefNFP {
    pub CUF: TCodUFIBGE,
    pub AAMM: std::string::String,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IE: TIeDest,
    pub Mod: std::string::String,
    pub Serie: TSerie,
    pub NNF: TNF,
}
impl crate::XmlValue for TNFeInfNFeIdeNFrefRefNFP {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            AAMM: crate::XmlValue::read_value(&_value["AAMM"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            Mod: crate::XmlValue::read_value(&_value["Mod"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NNF: crate::XmlValue::read_value(&_value["NNF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CUF".to_owned(), crate::XmlValue::write_value(&self.CUF));
        fields.insert("AAMM".to_owned(), crate::XmlValue::write_value(&self.AAMM));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("Mod".to_owned(), crate::XmlValue::write_value(&self.Mod));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NNF".to_owned(), crate::XmlValue::write_value(&self.NNF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeIdeNFrefRefECF {
    pub Mod: std::string::String,
    pub NECF: std::string::String,
    pub NCOO: std::string::String,
}
impl crate::XmlValue for TNFeInfNFeIdeNFrefRefECF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Mod: crate::XmlValue::read_value(&_value["Mod"])?,
            NECF: crate::XmlValue::read_value(&_value["NECF"])?,
            NCOO: crate::XmlValue::read_value(&_value["NCOO"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Mod".to_owned(), crate::XmlValue::write_value(&self.Mod));
        fields.insert("NECF".to_owned(), crate::XmlValue::write_value(&self.NECF));
        fields.insert("NCOO".to_owned(), crate::XmlValue::write_value(&self.NCOO));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeIdeNFref {
    pub RefNFe: std::option::Option<std::boxed::Box<TChNFe>>,
    pub RefNFeSig: std::option::Option<std::boxed::Box<TChNFe>>,
    pub RefNF: std::option::Option<std::boxed::Box<TNFeInfNFeIdeNFrefRefNF>>,
    pub RefNFP: std::option::Option<std::boxed::Box<TNFeInfNFeIdeNFrefRefNFP>>,
    pub RefCTe: std::option::Option<std::boxed::Box<TChNFe>>,
    pub RefECF: std::option::Option<std::boxed::Box<TNFeInfNFeIdeNFrefRefECF>>,
}
impl crate::XmlValue for TNFeInfNFeIdeNFref {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            RefNFe: crate::XmlValue::read_value(&_value["RefNFe"])?,
            RefNFeSig: crate::XmlValue::read_value(&_value["RefNFeSig"])?,
            RefNF: crate::XmlValue::read_value(&_value["RefNF"])?,
            RefNFP: crate::XmlValue::read_value(&_value["RefNFP"])?,
            RefCTe: crate::XmlValue::read_value(&_value["RefCTe"])?,
            RefECF: crate::XmlValue::read_value(&_value["RefECF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("RefNFe".to_owned(), crate::XmlValue::write_value(&self.RefNFe));
        fields.insert("RefNFeSig".to_owned(), crate::XmlValue::write_value(&self.RefNFeSig));
        fields.insert("RefNF".to_owned(), crate::XmlValue::write_value(&self.RefNF));
        fields.insert("RefNFP".to_owned(), crate::XmlValue::write_value(&self.RefNFP));
        fields.insert("RefCTe".to_owned(), crate::XmlValue::write_value(&self.RefCTe));
        fields.insert("RefECF".to_owned(), crate::XmlValue::write_value(&self.RefECF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeIdeGPagAntecipado {
    pub RefNFe: std::vec::Vec<TChNFe>,
}
impl crate::XmlValue for TNFeInfNFeIdeGPagAntecipado {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            RefNFe: crate::XmlValue::read_value(&_value["RefNFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("RefNFe".to_owned(), crate::XmlValue::write_value(&self.RefNFe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeIde {
    pub CUF: TCodUFIBGE,
    pub CNF: std::string::String,
    pub NatOp: std::string::String,
    pub Mod: TMod,
    pub Serie: TSerie,
    pub NNF: TNF,
    pub DhEmi: TDateTimeUTC,
    pub DhSaiEnt: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub DPrevEntrega: std::option::Option<std::boxed::Box<TData>>,
    pub TpNF: std::string::String,
    pub IDDest: std::string::String,
    pub CMunFG: TCodMunIBGE,
    pub CMunFGIBS: std::option::Option<std::boxed::Box<TCodMunIBGE>>,
    pub TpImp: std::string::String,
    pub TpEmis: std::string::String,
    pub CDV: std::string::String,
    pub TpAmb: TAmb,
    pub FinNFe: TFinNFe,
    pub TpNFDebito: std::option::Option<std::boxed::Box<TTpNFDebito>>,
    pub TpNFCredito: std::option::Option<std::boxed::Box<TTpNFCredito>>,
    pub IndFinal: std::string::String,
    pub IndPres: std::string::String,
    pub IndIntermed: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CIndOp: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ProcEmi: TProcEmi,
    pub VerProc: std::string::String,
    pub DhCont: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub XJust: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NFref: std::vec::Vec<TNFeInfNFeIdeNFref>,
    pub GCompraGov: std::option::Option<std::boxed::Box<TCompraGov>>,
    pub GPagAntecipado: std::option::Option<std::boxed::Box<TNFeInfNFeIdeGPagAntecipado>>,
}
impl crate::XmlValue for TNFeInfNFeIde {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            CNF: crate::XmlValue::read_value(&_value["CNF"])?,
            NatOp: crate::XmlValue::read_value(&_value["NatOp"])?,
            Mod: crate::XmlValue::read_value(&_value["Mod"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NNF: crate::XmlValue::read_value(&_value["NNF"])?,
            DhEmi: crate::XmlValue::read_value(&_value["DhEmi"])?,
            DhSaiEnt: crate::XmlValue::read_value(&_value["DhSaiEnt"])?,
            DPrevEntrega: crate::XmlValue::read_value(&_value["DPrevEntrega"])?,
            TpNF: crate::XmlValue::read_value(&_value["TpNF"])?,
            IDDest: crate::XmlValue::read_value(&_value["IDDest"])?,
            CMunFG: crate::XmlValue::read_value(&_value["CMunFG"])?,
            CMunFGIBS: crate::XmlValue::read_value(&_value["CMunFGIBS"])?,
            TpImp: crate::XmlValue::read_value(&_value["TpImp"])?,
            TpEmis: crate::XmlValue::read_value(&_value["TpEmis"])?,
            CDV: crate::XmlValue::read_value(&_value["CDV"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            FinNFe: crate::XmlValue::read_value(&_value["FinNFe"])?,
            TpNFDebito: crate::XmlValue::read_value(&_value["TpNFDebito"])?,
            TpNFCredito: crate::XmlValue::read_value(&_value["TpNFCredito"])?,
            IndFinal: crate::XmlValue::read_value(&_value["IndFinal"])?,
            IndPres: crate::XmlValue::read_value(&_value["IndPres"])?,
            IndIntermed: crate::XmlValue::read_value(&_value["IndIntermed"])?,
            CIndOp: crate::XmlValue::read_value(&_value["CIndOp"])?,
            ProcEmi: crate::XmlValue::read_value(&_value["ProcEmi"])?,
            VerProc: crate::XmlValue::read_value(&_value["VerProc"])?,
            DhCont: crate::XmlValue::read_value(&_value["DhCont"])?,
            XJust: crate::XmlValue::read_value(&_value["XJust"])?,
            NFref: crate::XmlValue::read_value(&_value["NFref"])?,
            GCompraGov: crate::XmlValue::read_value(&_value["GCompraGov"])?,
            GPagAntecipado: crate::XmlValue::read_value(&_value["GPagAntecipado"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CUF".to_owned(), crate::XmlValue::write_value(&self.CUF));
        fields.insert("CNF".to_owned(), crate::XmlValue::write_value(&self.CNF));
        fields.insert("NatOp".to_owned(), crate::XmlValue::write_value(&self.NatOp));
        fields.insert("Mod".to_owned(), crate::XmlValue::write_value(&self.Mod));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NNF".to_owned(), crate::XmlValue::write_value(&self.NNF));
        fields.insert("DhEmi".to_owned(), crate::XmlValue::write_value(&self.DhEmi));
        fields.insert("DhSaiEnt".to_owned(), crate::XmlValue::write_value(&self.DhSaiEnt));
        fields.insert("DPrevEntrega".to_owned(), crate::XmlValue::write_value(&self.DPrevEntrega));
        fields.insert("TpNF".to_owned(), crate::XmlValue::write_value(&self.TpNF));
        fields.insert("IDDest".to_owned(), crate::XmlValue::write_value(&self.IDDest));
        fields.insert("CMunFG".to_owned(), crate::XmlValue::write_value(&self.CMunFG));
        fields.insert("CMunFGIBS".to_owned(), crate::XmlValue::write_value(&self.CMunFGIBS));
        fields.insert("TpImp".to_owned(), crate::XmlValue::write_value(&self.TpImp));
        fields.insert("TpEmis".to_owned(), crate::XmlValue::write_value(&self.TpEmis));
        fields.insert("CDV".to_owned(), crate::XmlValue::write_value(&self.CDV));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("FinNFe".to_owned(), crate::XmlValue::write_value(&self.FinNFe));
        fields.insert("TpNFDebito".to_owned(), crate::XmlValue::write_value(&self.TpNFDebito));
        fields.insert("TpNFCredito".to_owned(), crate::XmlValue::write_value(&self.TpNFCredito));
        fields.insert("IndFinal".to_owned(), crate::XmlValue::write_value(&self.IndFinal));
        fields.insert("IndPres".to_owned(), crate::XmlValue::write_value(&self.IndPres));
        fields.insert("IndIntermed".to_owned(), crate::XmlValue::write_value(&self.IndIntermed));
        fields.insert("CIndOp".to_owned(), crate::XmlValue::write_value(&self.CIndOp));
        fields.insert("ProcEmi".to_owned(), crate::XmlValue::write_value(&self.ProcEmi));
        fields.insert("VerProc".to_owned(), crate::XmlValue::write_value(&self.VerProc));
        fields.insert("DhCont".to_owned(), crate::XmlValue::write_value(&self.DhCont));
        fields.insert("XJust".to_owned(), crate::XmlValue::write_value(&self.XJust));
        fields.insert("NFref".to_owned(), crate::XmlValue::write_value(&self.NFref));
        fields.insert("GCompraGov".to_owned(), crate::XmlValue::write_value(&self.GCompraGov));
        fields.insert("GPagAntecipado".to_owned(), crate::XmlValue::write_value(&self.GPagAntecipado));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeEmit {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub XNome: std::string::String,
    pub XFant: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderEmit: TEnderEmi,
    pub IE: std::option::Option<std::boxed::Box<TIe>>,
    pub IEST: std::option::Option<std::boxed::Box<TIeST>>,
    pub IM: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CNAE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CRT: std::string::String,
    pub TpRegimeIBSCBS: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ISUFEmit: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFeInfNFeEmit {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            XFant: crate::XmlValue::read_value(&_value["XFant"])?,
            EnderEmit: crate::XmlValue::read_value(&_value["EnderEmit"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            IEST: crate::XmlValue::read_value(&_value["IEST"])?,
            IM: crate::XmlValue::read_value(&_value["IM"])?,
            CNAE: crate::XmlValue::read_value(&_value["CNAE"])?,
            CRT: crate::XmlValue::read_value(&_value["CRT"])?,
            TpRegimeIBSCBS: crate::XmlValue::read_value(&_value["TpRegimeIBSCBS"])?,
            ISUFEmit: crate::XmlValue::read_value(&_value["ISUFEmit"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("XFant".to_owned(), crate::XmlValue::write_value(&self.XFant));
        fields.insert("EnderEmit".to_owned(), crate::XmlValue::write_value(&self.EnderEmit));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("IEST".to_owned(), crate::XmlValue::write_value(&self.IEST));
        fields.insert("IM".to_owned(), crate::XmlValue::write_value(&self.IM));
        fields.insert("CNAE".to_owned(), crate::XmlValue::write_value(&self.CNAE));
        fields.insert("CRT".to_owned(), crate::XmlValue::write_value(&self.CRT));
        fields.insert("TpRegimeIBSCBS".to_owned(), crate::XmlValue::write_value(&self.TpRegimeIBSCBS));
        fields.insert("ISUFEmit".to_owned(), crate::XmlValue::write_value(&self.ISUFEmit));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeAvulsa {
    pub CNPJ: TCNPJ,
    pub XOrgao: std::string::String,
    pub Matr: std::string::String,
    pub XAgente: std::string::String,
    pub Fone: std::option::Option<std::boxed::Box<std::string::String>>,
    pub UF: TUFEmi,
    pub NDAR: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DEmi: std::option::Option<std::boxed::Box<TData>>,
    pub VDAR: std::option::Option<std::boxed::Box<TDec1302>>,
    pub RepEmi: std::string::String,
    pub DPag: std::option::Option<std::boxed::Box<TData>>,
}
impl crate::XmlValue for TNFeInfNFeAvulsa {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            XOrgao: crate::XmlValue::read_value(&_value["XOrgao"])?,
            Matr: crate::XmlValue::read_value(&_value["Matr"])?,
            XAgente: crate::XmlValue::read_value(&_value["XAgente"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
            NDAR: crate::XmlValue::read_value(&_value["NDAR"])?,
            DEmi: crate::XmlValue::read_value(&_value["DEmi"])?,
            VDAR: crate::XmlValue::read_value(&_value["VDAR"])?,
            RepEmi: crate::XmlValue::read_value(&_value["RepEmi"])?,
            DPag: crate::XmlValue::read_value(&_value["DPag"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("XOrgao".to_owned(), crate::XmlValue::write_value(&self.XOrgao));
        fields.insert("Matr".to_owned(), crate::XmlValue::write_value(&self.Matr));
        fields.insert("XAgente".to_owned(), crate::XmlValue::write_value(&self.XAgente));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("UF".to_owned(), crate::XmlValue::write_value(&self.UF));
        fields.insert("NDAR".to_owned(), crate::XmlValue::write_value(&self.NDAR));
        fields.insert("DEmi".to_owned(), crate::XmlValue::write_value(&self.DEmi));
        fields.insert("VDAR".to_owned(), crate::XmlValue::write_value(&self.VDAR));
        fields.insert("RepEmi".to_owned(), crate::XmlValue::write_value(&self.RepEmi));
        fields.insert("DPag".to_owned(), crate::XmlValue::write_value(&self.DPag));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDest {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IDEstrangeiro: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderDest: std::option::Option<std::boxed::Box<TEndereco>>,
    pub IndIEDest: std::string::String,
    pub IE: std::option::Option<std::boxed::Box<TIeDestNaoIsento>>,
    pub ISUF: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IM: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Email: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFeInfNFeDest {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IDEstrangeiro: crate::XmlValue::read_value(&_value["IDEstrangeiro"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            EnderDest: crate::XmlValue::read_value(&_value["EnderDest"])?,
            IndIEDest: crate::XmlValue::read_value(&_value["IndIEDest"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            ISUF: crate::XmlValue::read_value(&_value["ISUF"])?,
            IM: crate::XmlValue::read_value(&_value["IM"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IDEstrangeiro".to_owned(), crate::XmlValue::write_value(&self.IDEstrangeiro));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("EnderDest".to_owned(), crate::XmlValue::write_value(&self.EnderDest));
        fields.insert("IndIEDest".to_owned(), crate::XmlValue::write_value(&self.IndIEDest));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("ISUF".to_owned(), crate::XmlValue::write_value(&self.ISUF));
        fields.insert("IM".to_owned(), crate::XmlValue::write_value(&self.IM));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeAutXML {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
}
impl crate::XmlValue for TNFeInfNFeAutXML {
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
pub struct TNFeInfNFeDetProdGCred {
    pub CCredPresumido: std::string::String,
    pub PCredPresumido: TDec0302a04,
    pub VCredPresumido: TDec1302,
}
impl crate::XmlValue for TNFeInfNFeDetProdGCred {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CCredPresumido: crate::XmlValue::read_value(&_value["CCredPresumido"])?,
            PCredPresumido: crate::XmlValue::read_value(&_value["PCredPresumido"])?,
            VCredPresumido: crate::XmlValue::read_value(&_value["VCredPresumido"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CCredPresumido".to_owned(), crate::XmlValue::write_value(&self.CCredPresumido));
        fields.insert("PCredPresumido".to_owned(), crate::XmlValue::write_value(&self.PCredPresumido));
        fields.insert("VCredPresumido".to_owned(), crate::XmlValue::write_value(&self.VCredPresumido));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDetProdDIAdi {
    pub NAdicao: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NSeqAdic: std::string::String,
    pub CFabricante: std::string::String,
    pub VDescDI: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub NDraw: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFeInfNFeDetProdDIAdi {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NAdicao: crate::XmlValue::read_value(&_value["NAdicao"])?,
            NSeqAdic: crate::XmlValue::read_value(&_value["NSeqAdic"])?,
            CFabricante: crate::XmlValue::read_value(&_value["CFabricante"])?,
            VDescDI: crate::XmlValue::read_value(&_value["VDescDI"])?,
            NDraw: crate::XmlValue::read_value(&_value["NDraw"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NAdicao".to_owned(), crate::XmlValue::write_value(&self.NAdicao));
        fields.insert("NSeqAdic".to_owned(), crate::XmlValue::write_value(&self.NSeqAdic));
        fields.insert("CFabricante".to_owned(), crate::XmlValue::write_value(&self.CFabricante));
        fields.insert("VDescDI".to_owned(), crate::XmlValue::write_value(&self.VDescDI));
        fields.insert("NDraw".to_owned(), crate::XmlValue::write_value(&self.NDraw));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDetProdDI {
    pub NDI: std::string::String,
    pub DDI: TData,
    pub XLocDesemb: std::string::String,
    pub UFDesemb: TUFEmi,
    pub DDesemb: TData,
    pub TpViaTransp: std::string::String,
    pub VAFRMM: std::option::Option<std::boxed::Box<TDec1302>>,
    pub TpIntermedio: std::string::String,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub UFTerceiro: std::option::Option<std::boxed::Box<TUFEmi>>,
    pub CExportador: std::string::String,
    pub Adi: std::vec::Vec<TNFeInfNFeDetProdDIAdi>,
}
impl crate::XmlValue for TNFeInfNFeDetProdDI {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NDI: crate::XmlValue::read_value(&_value["NDI"])?,
            DDI: crate::XmlValue::read_value(&_value["DDI"])?,
            XLocDesemb: crate::XmlValue::read_value(&_value["XLocDesemb"])?,
            UFDesemb: crate::XmlValue::read_value(&_value["UFDesemb"])?,
            DDesemb: crate::XmlValue::read_value(&_value["DDesemb"])?,
            TpViaTransp: crate::XmlValue::read_value(&_value["TpViaTransp"])?,
            VAFRMM: crate::XmlValue::read_value(&_value["VAFRMM"])?,
            TpIntermedio: crate::XmlValue::read_value(&_value["TpIntermedio"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            UFTerceiro: crate::XmlValue::read_value(&_value["UFTerceiro"])?,
            CExportador: crate::XmlValue::read_value(&_value["CExportador"])?,
            Adi: crate::XmlValue::read_value(&_value["Adi"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NDI".to_owned(), crate::XmlValue::write_value(&self.NDI));
        fields.insert("DDI".to_owned(), crate::XmlValue::write_value(&self.DDI));
        fields.insert("XLocDesemb".to_owned(), crate::XmlValue::write_value(&self.XLocDesemb));
        fields.insert("UFDesemb".to_owned(), crate::XmlValue::write_value(&self.UFDesemb));
        fields.insert("DDesemb".to_owned(), crate::XmlValue::write_value(&self.DDesemb));
        fields.insert("TpViaTransp".to_owned(), crate::XmlValue::write_value(&self.TpViaTransp));
        fields.insert("VAFRMM".to_owned(), crate::XmlValue::write_value(&self.VAFRMM));
        fields.insert("TpIntermedio".to_owned(), crate::XmlValue::write_value(&self.TpIntermedio));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("UFTerceiro".to_owned(), crate::XmlValue::write_value(&self.UFTerceiro));
        fields.insert("CExportador".to_owned(), crate::XmlValue::write_value(&self.CExportador));
        fields.insert("Adi".to_owned(), crate::XmlValue::write_value(&self.Adi));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDetProdDetExportExportInd {
    pub NRE: std::string::String,
    pub ChNFe: TChNFe,
    pub QExport: TDec1104v,
}
impl crate::XmlValue for TNFeInfNFeDetProdDetExportExportInd {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NRE: crate::XmlValue::read_value(&_value["NRE"])?,
            ChNFe: crate::XmlValue::read_value(&_value["ChNFe"])?,
            QExport: crate::XmlValue::read_value(&_value["QExport"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NRE".to_owned(), crate::XmlValue::write_value(&self.NRE));
        fields.insert("ChNFe".to_owned(), crate::XmlValue::write_value(&self.ChNFe));
        fields.insert("QExport".to_owned(), crate::XmlValue::write_value(&self.QExport));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDetProdDetExport {
    pub NDraw: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ExportInd: std::option::Option<std::boxed::Box<TNFeInfNFeDetProdDetExportExportInd>>,
}
impl crate::XmlValue for TNFeInfNFeDetProdDetExport {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NDraw: crate::XmlValue::read_value(&_value["NDraw"])?,
            ExportInd: crate::XmlValue::read_value(&_value["ExportInd"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NDraw".to_owned(), crate::XmlValue::write_value(&self.NDraw));
        fields.insert("ExportInd".to_owned(), crate::XmlValue::write_value(&self.ExportInd));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDetProdRastro {
    pub NLote: std::string::String,
    pub QLote: TDec0803v,
    pub DFab: TData,
    pub DVal: TData,
    pub CAgreg: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFeInfNFeDetProdRastro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NLote: crate::XmlValue::read_value(&_value["NLote"])?,
            QLote: crate::XmlValue::read_value(&_value["QLote"])?,
            DFab: crate::XmlValue::read_value(&_value["DFab"])?,
            DVal: crate::XmlValue::read_value(&_value["DVal"])?,
            CAgreg: crate::XmlValue::read_value(&_value["CAgreg"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NLote".to_owned(), crate::XmlValue::write_value(&self.NLote));
        fields.insert("QLote".to_owned(), crate::XmlValue::write_value(&self.QLote));
        fields.insert("DFab".to_owned(), crate::XmlValue::write_value(&self.DFab));
        fields.insert("DVal".to_owned(), crate::XmlValue::write_value(&self.DVal));
        fields.insert("CAgreg".to_owned(), crate::XmlValue::write_value(&self.CAgreg));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDetProdInfProdNFF {
    pub CProdFisco: std::string::String,
    pub COperNFF: std::string::String,
}
impl crate::XmlValue for TNFeInfNFeDetProdInfProdNFF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CProdFisco: crate::XmlValue::read_value(&_value["CProdFisco"])?,
            COperNFF: crate::XmlValue::read_value(&_value["COperNFF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CProdFisco".to_owned(), crate::XmlValue::write_value(&self.CProdFisco));
        fields.insert("COperNFF".to_owned(), crate::XmlValue::write_value(&self.COperNFF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDetProdInfProdEmb {
    pub XEmb: std::string::String,
    pub QVolEmb: TDec0803v,
    pub UEmb: std::string::String,
}
impl crate::XmlValue for TNFeInfNFeDetProdInfProdEmb {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XEmb: crate::XmlValue::read_value(&_value["XEmb"])?,
            QVolEmb: crate::XmlValue::read_value(&_value["QVolEmb"])?,
            UEmb: crate::XmlValue::read_value(&_value["UEmb"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XEmb".to_owned(), crate::XmlValue::write_value(&self.XEmb));
        fields.insert("QVolEmb".to_owned(), crate::XmlValue::write_value(&self.QVolEmb));
        fields.insert("UEmb".to_owned(), crate::XmlValue::write_value(&self.UEmb));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDetProdVeicProd {
    pub TpOp: std::string::String,
    pub Chassi: std::string::String,
    pub CCor: std::string::String,
    pub XCor: std::string::String,
    pub Pot: std::string::String,
    pub Cilin: std::string::String,
    pub PesoL: std::string::String,
    pub PesoB: std::string::String,
    pub NSerie: std::string::String,
    pub TpComb: std::string::String,
    pub NMotor: std::string::String,
    pub CMT: std::string::String,
    pub Dist: std::string::String,
    pub AnoMod: std::string::String,
    pub AnoFab: std::string::String,
    pub TpPint: std::string::String,
    pub TpVeic: std::string::String,
    pub EspVeic: std::string::String,
    pub VIN: std::string::String,
    pub CondVeic: std::string::String,
    pub CMod: std::string::String,
    pub CCorDENATRAN: std::string::String,
    pub Lota: std::string::String,
    pub TpRest: std::string::String,
}
impl crate::XmlValue for TNFeInfNFeDetProdVeicProd {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpOp: crate::XmlValue::read_value(&_value["TpOp"])?,
            Chassi: crate::XmlValue::read_value(&_value["Chassi"])?,
            CCor: crate::XmlValue::read_value(&_value["CCor"])?,
            XCor: crate::XmlValue::read_value(&_value["XCor"])?,
            Pot: crate::XmlValue::read_value(&_value["Pot"])?,
            Cilin: crate::XmlValue::read_value(&_value["Cilin"])?,
            PesoL: crate::XmlValue::read_value(&_value["PesoL"])?,
            PesoB: crate::XmlValue::read_value(&_value["PesoB"])?,
            NSerie: crate::XmlValue::read_value(&_value["NSerie"])?,
            TpComb: crate::XmlValue::read_value(&_value["TpComb"])?,
            NMotor: crate::XmlValue::read_value(&_value["NMotor"])?,
            CMT: crate::XmlValue::read_value(&_value["CMT"])?,
            Dist: crate::XmlValue::read_value(&_value["Dist"])?,
            AnoMod: crate::XmlValue::read_value(&_value["AnoMod"])?,
            AnoFab: crate::XmlValue::read_value(&_value["AnoFab"])?,
            TpPint: crate::XmlValue::read_value(&_value["TpPint"])?,
            TpVeic: crate::XmlValue::read_value(&_value["TpVeic"])?,
            EspVeic: crate::XmlValue::read_value(&_value["EspVeic"])?,
            VIN: crate::XmlValue::read_value(&_value["VIN"])?,
            CondVeic: crate::XmlValue::read_value(&_value["CondVeic"])?,
            CMod: crate::XmlValue::read_value(&_value["CMod"])?,
            CCorDENATRAN: crate::XmlValue::read_value(&_value["CCorDENATRAN"])?,
            Lota: crate::XmlValue::read_value(&_value["Lota"])?,
            TpRest: crate::XmlValue::read_value(&_value["TpRest"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpOp".to_owned(), crate::XmlValue::write_value(&self.TpOp));
        fields.insert("Chassi".to_owned(), crate::XmlValue::write_value(&self.Chassi));
        fields.insert("CCor".to_owned(), crate::XmlValue::write_value(&self.CCor));
        fields.insert("XCor".to_owned(), crate::XmlValue::write_value(&self.XCor));
        fields.insert("Pot".to_owned(), crate::XmlValue::write_value(&self.Pot));
        fields.insert("Cilin".to_owned(), crate::XmlValue::write_value(&self.Cilin));
        fields.insert("PesoL".to_owned(), crate::XmlValue::write_value(&self.PesoL));
        fields.insert("PesoB".to_owned(), crate::XmlValue::write_value(&self.PesoB));
        fields.insert("NSerie".to_owned(), crate::XmlValue::write_value(&self.NSerie));
        fields.insert("TpComb".to_owned(), crate::XmlValue::write_value(&self.TpComb));
        fields.insert("NMotor".to_owned(), crate::XmlValue::write_value(&self.NMotor));
        fields.insert("CMT".to_owned(), crate::XmlValue::write_value(&self.CMT));
        fields.insert("Dist".to_owned(), crate::XmlValue::write_value(&self.Dist));
        fields.insert("AnoMod".to_owned(), crate::XmlValue::write_value(&self.AnoMod));
        fields.insert("AnoFab".to_owned(), crate::XmlValue::write_value(&self.AnoFab));
        fields.insert("TpPint".to_owned(), crate::XmlValue::write_value(&self.TpPint));
        fields.insert("TpVeic".to_owned(), crate::XmlValue::write_value(&self.TpVeic));
        fields.insert("EspVeic".to_owned(), crate::XmlValue::write_value(&self.EspVeic));
        fields.insert("VIN".to_owned(), crate::XmlValue::write_value(&self.VIN));
        fields.insert("CondVeic".to_owned(), crate::XmlValue::write_value(&self.CondVeic));
        fields.insert("CMod".to_owned(), crate::XmlValue::write_value(&self.CMod));
        fields.insert("CCorDENATRAN".to_owned(), crate::XmlValue::write_value(&self.CCorDENATRAN));
        fields.insert("Lota".to_owned(), crate::XmlValue::write_value(&self.Lota));
        fields.insert("TpRest".to_owned(), crate::XmlValue::write_value(&self.TpRest));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDetProdMed {
    pub CProdANVISA: std::string::String,
    pub XMotivoIsencao: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VPMC: TDec1302,
}
impl crate::XmlValue for TNFeInfNFeDetProdMed {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CProdANVISA: crate::XmlValue::read_value(&_value["CProdANVISA"])?,
            XMotivoIsencao: crate::XmlValue::read_value(&_value["XMotivoIsencao"])?,
            VPMC: crate::XmlValue::read_value(&_value["VPMC"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CProdANVISA".to_owned(), crate::XmlValue::write_value(&self.CProdANVISA));
        fields.insert("XMotivoIsencao".to_owned(), crate::XmlValue::write_value(&self.XMotivoIsencao));
        fields.insert("VPMC".to_owned(), crate::XmlValue::write_value(&self.VPMC));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDetProdArma {
    pub TpArma: std::string::String,
    pub NSerie: std::string::String,
    pub NCano: std::string::String,
    pub Descr: std::string::String,
}
impl crate::XmlValue for TNFeInfNFeDetProdArma {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpArma: crate::XmlValue::read_value(&_value["TpArma"])?,
            NSerie: crate::XmlValue::read_value(&_value["NSerie"])?,
            NCano: crate::XmlValue::read_value(&_value["NCano"])?,
            Descr: crate::XmlValue::read_value(&_value["Descr"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpArma".to_owned(), crate::XmlValue::write_value(&self.TpArma));
        fields.insert("NSerie".to_owned(), crate::XmlValue::write_value(&self.NSerie));
        fields.insert("NCano".to_owned(), crate::XmlValue::write_value(&self.NCano));
        fields.insert("Descr".to_owned(), crate::XmlValue::write_value(&self.Descr));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDetProdCombCIDE {
    pub QBCProd: TDec1204v,
    pub VAliqProd: TDec1104,
    pub VCIDE: TDec1302,
}
impl crate::XmlValue for TNFeInfNFeDetProdCombCIDE {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QBCProd: crate::XmlValue::read_value(&_value["QBCProd"])?,
            VAliqProd: crate::XmlValue::read_value(&_value["VAliqProd"])?,
            VCIDE: crate::XmlValue::read_value(&_value["VCIDE"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QBCProd".to_owned(), crate::XmlValue::write_value(&self.QBCProd));
        fields.insert("VAliqProd".to_owned(), crate::XmlValue::write_value(&self.VAliqProd));
        fields.insert("VCIDE".to_owned(), crate::XmlValue::write_value(&self.VCIDE));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDetProdCombEncerrante {
    pub NBico: std::string::String,
    pub NBomba: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NTanque: std::string::String,
    pub VEncIni: TDec1203,
    pub VEncFin: TDec1203,
}
impl crate::XmlValue for TNFeInfNFeDetProdCombEncerrante {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NBico: crate::XmlValue::read_value(&_value["NBico"])?,
            NBomba: crate::XmlValue::read_value(&_value["NBomba"])?,
            NTanque: crate::XmlValue::read_value(&_value["NTanque"])?,
            VEncIni: crate::XmlValue::read_value(&_value["VEncIni"])?,
            VEncFin: crate::XmlValue::read_value(&_value["VEncFin"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NBico".to_owned(), crate::XmlValue::write_value(&self.NBico));
        fields.insert("NBomba".to_owned(), crate::XmlValue::write_value(&self.NBomba));
        fields.insert("NTanque".to_owned(), crate::XmlValue::write_value(&self.NTanque));
        fields.insert("VEncIni".to_owned(), crate::XmlValue::write_value(&self.VEncIni));
        fields.insert("VEncFin".to_owned(), crate::XmlValue::write_value(&self.VEncFin));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDetProdCombOrigComb {
    pub IndImport: std::string::String,
    pub CUFOrig: TCodUFIBGE,
    pub POrig: TDec03v00a04Max100Opc,
}
impl crate::XmlValue for TNFeInfNFeDetProdCombOrigComb {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IndImport: crate::XmlValue::read_value(&_value["IndImport"])?,
            CUFOrig: crate::XmlValue::read_value(&_value["CUFOrig"])?,
            POrig: crate::XmlValue::read_value(&_value["POrig"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IndImport".to_owned(), crate::XmlValue::write_value(&self.IndImport));
        fields.insert("CUFOrig".to_owned(), crate::XmlValue::write_value(&self.CUFOrig));
        fields.insert("POrig".to_owned(), crate::XmlValue::write_value(&self.POrig));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDetProdComb {
    pub CProdANP: std::string::String,
    pub DescANP: std::string::String,
    pub PGLP: std::option::Option<std::boxed::Box<TDec0302a04Max100>>,
    pub PGNn: std::option::Option<std::boxed::Box<TDec0302a04Max100>>,
    pub PGNi: std::option::Option<std::boxed::Box<TDec0302a04Max100>>,
    pub VPart: std::option::Option<std::boxed::Box<TDec1302>>,
    pub CODIF: std::option::Option<std::boxed::Box<std::string::String>>,
    pub QTemp: std::option::Option<std::boxed::Box<TDec1204temperatura>>,
    pub UFCons: TUF,
    pub CIDE: std::option::Option<std::boxed::Box<TNFeInfNFeDetProdCombCIDE>>,
    pub Encerrante: std::option::Option<std::boxed::Box<TNFeInfNFeDetProdCombEncerrante>>,
    pub PBio: std::option::Option<std::boxed::Box<TDec03v00a04Max100Opc>>,
    pub OrigComb: std::vec::Vec<TNFeInfNFeDetProdCombOrigComb>,
}
impl crate::XmlValue for TNFeInfNFeDetProdComb {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CProdANP: crate::XmlValue::read_value(&_value["CProdANP"])?,
            DescANP: crate::XmlValue::read_value(&_value["DescANP"])?,
            PGLP: crate::XmlValue::read_value(&_value["PGLP"])?,
            PGNn: crate::XmlValue::read_value(&_value["PGNn"])?,
            PGNi: crate::XmlValue::read_value(&_value["PGNi"])?,
            VPart: crate::XmlValue::read_value(&_value["VPart"])?,
            CODIF: crate::XmlValue::read_value(&_value["CODIF"])?,
            QTemp: crate::XmlValue::read_value(&_value["QTemp"])?,
            UFCons: crate::XmlValue::read_value(&_value["UFCons"])?,
            CIDE: crate::XmlValue::read_value(&_value["CIDE"])?,
            Encerrante: crate::XmlValue::read_value(&_value["Encerrante"])?,
            PBio: crate::XmlValue::read_value(&_value["PBio"])?,
            OrigComb: crate::XmlValue::read_value(&_value["OrigComb"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CProdANP".to_owned(), crate::XmlValue::write_value(&self.CProdANP));
        fields.insert("DescANP".to_owned(), crate::XmlValue::write_value(&self.DescANP));
        fields.insert("PGLP".to_owned(), crate::XmlValue::write_value(&self.PGLP));
        fields.insert("PGNn".to_owned(), crate::XmlValue::write_value(&self.PGNn));
        fields.insert("PGNi".to_owned(), crate::XmlValue::write_value(&self.PGNi));
        fields.insert("VPart".to_owned(), crate::XmlValue::write_value(&self.VPart));
        fields.insert("CODIF".to_owned(), crate::XmlValue::write_value(&self.CODIF));
        fields.insert("QTemp".to_owned(), crate::XmlValue::write_value(&self.QTemp));
        fields.insert("UFCons".to_owned(), crate::XmlValue::write_value(&self.UFCons));
        fields.insert("CIDE".to_owned(), crate::XmlValue::write_value(&self.CIDE));
        fields.insert("Encerrante".to_owned(), crate::XmlValue::write_value(&self.Encerrante));
        fields.insert("PBio".to_owned(), crate::XmlValue::write_value(&self.PBio));
        fields.insert("OrigComb".to_owned(), crate::XmlValue::write_value(&self.OrigComb));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDetProd {
    pub CProd: std::string::String,
    pub CEAN: std::string::String,
    pub CBarra: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XProd: std::string::String,
    pub NCM: std::string::String,
    pub NVE: std::vec::Vec<std::string::String>,
    pub CEST: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IndEscala: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CNPJFab: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CBenef: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GCred: std::vec::Vec<TNFeInfNFeDetProdGCred>,
    pub TpCredPresIBSZFM: std::option::Option<std::boxed::Box<TTpCredPresIBSZFM>>,
    pub EXTIPI: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CFOP: std::string::String,
    pub UCom: std::string::String,
    pub QCom: TDec1104v,
    pub VUnCom: TDec1110v,
    pub VProd: TDec1302,
    pub VUnComLiq: std::option::Option<std::boxed::Box<TDec1110v>>,
    pub VProdLiq: std::option::Option<std::boxed::Box<TDec1302>>,
    pub CEANTrib: std::string::String,
    pub CBarraTrib: std::option::Option<std::boxed::Box<std::string::String>>,
    pub UTrib: std::string::String,
    pub QTrib: TDec1104v,
    pub VUnTrib: TDec1110v,
    pub VFrete: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VSeg: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VDesc: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VOutro: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub IndTot: std::string::String,
    pub IndBemMovelUsado: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CAtivSN: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DI: std::vec::Vec<TNFeInfNFeDetProdDI>,
    pub DetExport: std::vec::Vec<TNFeInfNFeDetProdDetExport>,
    pub XPed: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NItemPed: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NFCI: std::option::Option<std::boxed::Box<TGuid>>,
    pub Rastro: std::vec::Vec<TNFeInfNFeDetProdRastro>,
    pub InfProdNFF: std::option::Option<std::boxed::Box<TNFeInfNFeDetProdInfProdNFF>>,
    pub InfProdEmb: std::option::Option<std::boxed::Box<TNFeInfNFeDetProdInfProdEmb>>,
    pub VeicProd: std::option::Option<std::boxed::Box<TNFeInfNFeDetProdVeicProd>>,
    pub Med: std::option::Option<std::boxed::Box<TNFeInfNFeDetProdMed>>,
    pub Arma: std::vec::Vec<TNFeInfNFeDetProdArma>,
    pub Comb: std::option::Option<std::boxed::Box<TNFeInfNFeDetProdComb>>,
    pub NRECOPI: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFeInfNFeDetProd {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CProd: crate::XmlValue::read_value(&_value["CProd"])?,
            CEAN: crate::XmlValue::read_value(&_value["CEAN"])?,
            CBarra: crate::XmlValue::read_value(&_value["CBarra"])?,
            XProd: crate::XmlValue::read_value(&_value["XProd"])?,
            NCM: crate::XmlValue::read_value(&_value["NCM"])?,
            NVE: crate::XmlValue::read_value(&_value["NVE"])?,
            CEST: crate::XmlValue::read_value(&_value["CEST"])?,
            IndEscala: crate::XmlValue::read_value(&_value["IndEscala"])?,
            CNPJFab: crate::XmlValue::read_value(&_value["CNPJFab"])?,
            CBenef: crate::XmlValue::read_value(&_value["CBenef"])?,
            GCred: crate::XmlValue::read_value(&_value["GCred"])?,
            TpCredPresIBSZFM: crate::XmlValue::read_value(&_value["TpCredPresIBSZFM"])?,
            EXTIPI: crate::XmlValue::read_value(&_value["EXTIPI"])?,
            CFOP: crate::XmlValue::read_value(&_value["CFOP"])?,
            UCom: crate::XmlValue::read_value(&_value["UCom"])?,
            QCom: crate::XmlValue::read_value(&_value["QCom"])?,
            VUnCom: crate::XmlValue::read_value(&_value["VUnCom"])?,
            VProd: crate::XmlValue::read_value(&_value["VProd"])?,
            VUnComLiq: crate::XmlValue::read_value(&_value["VUnComLiq"])?,
            VProdLiq: crate::XmlValue::read_value(&_value["VProdLiq"])?,
            CEANTrib: crate::XmlValue::read_value(&_value["CEANTrib"])?,
            CBarraTrib: crate::XmlValue::read_value(&_value["CBarraTrib"])?,
            UTrib: crate::XmlValue::read_value(&_value["UTrib"])?,
            QTrib: crate::XmlValue::read_value(&_value["QTrib"])?,
            VUnTrib: crate::XmlValue::read_value(&_value["VUnTrib"])?,
            VFrete: crate::XmlValue::read_value(&_value["VFrete"])?,
            VSeg: crate::XmlValue::read_value(&_value["VSeg"])?,
            VDesc: crate::XmlValue::read_value(&_value["VDesc"])?,
            VOutro: crate::XmlValue::read_value(&_value["VOutro"])?,
            IndTot: crate::XmlValue::read_value(&_value["IndTot"])?,
            IndBemMovelUsado: crate::XmlValue::read_value(&_value["IndBemMovelUsado"])?,
            CAtivSN: crate::XmlValue::read_value(&_value["CAtivSN"])?,
            DI: crate::XmlValue::read_value(&_value["DI"])?,
            DetExport: crate::XmlValue::read_value(&_value["DetExport"])?,
            XPed: crate::XmlValue::read_value(&_value["XPed"])?,
            NItemPed: crate::XmlValue::read_value(&_value["NItemPed"])?,
            NFCI: crate::XmlValue::read_value(&_value["NFCI"])?,
            Rastro: crate::XmlValue::read_value(&_value["Rastro"])?,
            InfProdNFF: crate::XmlValue::read_value(&_value["InfProdNFF"])?,
            InfProdEmb: crate::XmlValue::read_value(&_value["InfProdEmb"])?,
            VeicProd: crate::XmlValue::read_value(&_value["VeicProd"])?,
            Med: crate::XmlValue::read_value(&_value["Med"])?,
            Arma: crate::XmlValue::read_value(&_value["Arma"])?,
            Comb: crate::XmlValue::read_value(&_value["Comb"])?,
            NRECOPI: crate::XmlValue::read_value(&_value["NRECOPI"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CProd".to_owned(), crate::XmlValue::write_value(&self.CProd));
        fields.insert("CEAN".to_owned(), crate::XmlValue::write_value(&self.CEAN));
        fields.insert("CBarra".to_owned(), crate::XmlValue::write_value(&self.CBarra));
        fields.insert("XProd".to_owned(), crate::XmlValue::write_value(&self.XProd));
        fields.insert("NCM".to_owned(), crate::XmlValue::write_value(&self.NCM));
        fields.insert("NVE".to_owned(), crate::XmlValue::write_value(&self.NVE));
        fields.insert("CEST".to_owned(), crate::XmlValue::write_value(&self.CEST));
        fields.insert("IndEscala".to_owned(), crate::XmlValue::write_value(&self.IndEscala));
        fields.insert("CNPJFab".to_owned(), crate::XmlValue::write_value(&self.CNPJFab));
        fields.insert("CBenef".to_owned(), crate::XmlValue::write_value(&self.CBenef));
        fields.insert("GCred".to_owned(), crate::XmlValue::write_value(&self.GCred));
        fields.insert("TpCredPresIBSZFM".to_owned(), crate::XmlValue::write_value(&self.TpCredPresIBSZFM));
        fields.insert("EXTIPI".to_owned(), crate::XmlValue::write_value(&self.EXTIPI));
        fields.insert("CFOP".to_owned(), crate::XmlValue::write_value(&self.CFOP));
        fields.insert("UCom".to_owned(), crate::XmlValue::write_value(&self.UCom));
        fields.insert("QCom".to_owned(), crate::XmlValue::write_value(&self.QCom));
        fields.insert("VUnCom".to_owned(), crate::XmlValue::write_value(&self.VUnCom));
        fields.insert("VProd".to_owned(), crate::XmlValue::write_value(&self.VProd));
        fields.insert("VUnComLiq".to_owned(), crate::XmlValue::write_value(&self.VUnComLiq));
        fields.insert("VProdLiq".to_owned(), crate::XmlValue::write_value(&self.VProdLiq));
        fields.insert("CEANTrib".to_owned(), crate::XmlValue::write_value(&self.CEANTrib));
        fields.insert("CBarraTrib".to_owned(), crate::XmlValue::write_value(&self.CBarraTrib));
        fields.insert("UTrib".to_owned(), crate::XmlValue::write_value(&self.UTrib));
        fields.insert("QTrib".to_owned(), crate::XmlValue::write_value(&self.QTrib));
        fields.insert("VUnTrib".to_owned(), crate::XmlValue::write_value(&self.VUnTrib));
        fields.insert("VFrete".to_owned(), crate::XmlValue::write_value(&self.VFrete));
        fields.insert("VSeg".to_owned(), crate::XmlValue::write_value(&self.VSeg));
        fields.insert("VDesc".to_owned(), crate::XmlValue::write_value(&self.VDesc));
        fields.insert("VOutro".to_owned(), crate::XmlValue::write_value(&self.VOutro));
        fields.insert("IndTot".to_owned(), crate::XmlValue::write_value(&self.IndTot));
        fields.insert("IndBemMovelUsado".to_owned(), crate::XmlValue::write_value(&self.IndBemMovelUsado));
        fields.insert("CAtivSN".to_owned(), crate::XmlValue::write_value(&self.CAtivSN));
        fields.insert("DI".to_owned(), crate::XmlValue::write_value(&self.DI));
        fields.insert("DetExport".to_owned(), crate::XmlValue::write_value(&self.DetExport));
        fields.insert("XPed".to_owned(), crate::XmlValue::write_value(&self.XPed));
        fields.insert("NItemPed".to_owned(), crate::XmlValue::write_value(&self.NItemPed));
        fields.insert("NFCI".to_owned(), crate::XmlValue::write_value(&self.NFCI));
        fields.insert("Rastro".to_owned(), crate::XmlValue::write_value(&self.Rastro));
        fields.insert("InfProdNFF".to_owned(), crate::XmlValue::write_value(&self.InfProdNFF));
        fields.insert("InfProdEmb".to_owned(), crate::XmlValue::write_value(&self.InfProdEmb));
        fields.insert("VeicProd".to_owned(), crate::XmlValue::write_value(&self.VeicProd));
        fields.insert("Med".to_owned(), crate::XmlValue::write_value(&self.Med));
        fields.insert("Arma".to_owned(), crate::XmlValue::write_value(&self.Arma));
        fields.insert("Comb".to_owned(), crate::XmlValue::write_value(&self.Comb));
        fields.insert("NRECOPI".to_owned(), crate::XmlValue::write_value(&self.NRECOPI));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDetImposto {
    pub InnerXML: crate::XmlFragment,
}
impl crate::XmlValue for TNFeInfNFeDetImposto {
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
pub struct TNFeInfNFeDetImpostoDevolIPI {
    pub VIPIDevol: TDec1302,
}
impl crate::XmlValue for TNFeInfNFeDetImpostoDevolIPI {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VIPIDevol: crate::XmlValue::read_value(&_value["VIPIDevol"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VIPIDevol".to_owned(), crate::XmlValue::write_value(&self.VIPIDevol));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDetImpostoDevol {
    pub PDevol: TDec0302Max100,
    pub IPI: TNFeInfNFeDetImpostoDevolIPI,
}
impl crate::XmlValue for TNFeInfNFeDetImpostoDevol {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PDevol: crate::XmlValue::read_value(&_value["PDevol"])?,
            IPI: crate::XmlValue::read_value(&_value["IPI"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PDevol".to_owned(), crate::XmlValue::write_value(&self.PDevol));
        fields.insert("IPI".to_owned(), crate::XmlValue::write_value(&self.IPI));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDetObsItemObsCont {
    pub XCampo: std::string::String,
    pub XTexto: std::string::String,
}
impl crate::XmlValue for TNFeInfNFeDetObsItemObsCont {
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
pub struct TNFeInfNFeDetObsItemObsFisco {
    pub XCampo: std::string::String,
    pub XTexto: std::string::String,
}
impl crate::XmlValue for TNFeInfNFeDetObsItemObsFisco {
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
pub struct TNFeInfNFeDetObsItem {
    pub ObsCont: std::option::Option<std::boxed::Box<TNFeInfNFeDetObsItemObsCont>>,
    pub ObsFisco: std::option::Option<std::boxed::Box<TNFeInfNFeDetObsItemObsFisco>>,
}
impl crate::XmlValue for TNFeInfNFeDetObsItem {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ObsCont: crate::XmlValue::read_value(&_value["ObsCont"])?,
            ObsFisco: crate::XmlValue::read_value(&_value["ObsFisco"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ObsCont".to_owned(), crate::XmlValue::write_value(&self.ObsCont));
        fields.insert("ObsFisco".to_owned(), crate::XmlValue::write_value(&self.ObsFisco));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDetDFeReferenciado {
    pub ChaveAcesso: TChNFe,
    pub NItem: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFeInfNFeDetDFeReferenciado {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChaveAcesso: crate::XmlValue::read_value(&_value["ChaveAcesso"])?,
            NItem: crate::XmlValue::read_value(&_value["NItem"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChaveAcesso".to_owned(), crate::XmlValue::write_value(&self.ChaveAcesso));
        fields.insert("NItem".to_owned(), crate::XmlValue::write_value(&self.NItem));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeDet {
    pub NItem: std::string::String,
    pub Prod: TNFeInfNFeDetProd,
    pub Imposto: TNFeInfNFeDetImposto,
    pub ImpostoDevol: std::option::Option<std::boxed::Box<TNFeInfNFeDetImpostoDevol>>,
    pub InfAdProd: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ObsItem: std::option::Option<std::boxed::Box<TNFeInfNFeDetObsItem>>,
    pub VItem: std::option::Option<std::boxed::Box<TDec1302>>,
    pub DFeReferenciado: std::option::Option<std::boxed::Box<TNFeInfNFeDetDFeReferenciado>>,
}
impl crate::XmlValue for TNFeInfNFeDet {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NItem: crate::XmlValue::read_value(&_value["NItem"])?,
            Prod: crate::XmlValue::read_value(&_value["Prod"])?,
            Imposto: crate::XmlValue::read_value(&_value["Imposto"])?,
            ImpostoDevol: crate::XmlValue::read_value(&_value["ImpostoDevol"])?,
            InfAdProd: crate::XmlValue::read_value(&_value["InfAdProd"])?,
            ObsItem: crate::XmlValue::read_value(&_value["ObsItem"])?,
            VItem: crate::XmlValue::read_value(&_value["VItem"])?,
            DFeReferenciado: crate::XmlValue::read_value(&_value["DFeReferenciado"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NItem".to_owned(), crate::XmlValue::write_value(&self.NItem));
        fields.insert("Prod".to_owned(), crate::XmlValue::write_value(&self.Prod));
        fields.insert("Imposto".to_owned(), crate::XmlValue::write_value(&self.Imposto));
        fields.insert("ImpostoDevol".to_owned(), crate::XmlValue::write_value(&self.ImpostoDevol));
        fields.insert("InfAdProd".to_owned(), crate::XmlValue::write_value(&self.InfAdProd));
        fields.insert("ObsItem".to_owned(), crate::XmlValue::write_value(&self.ObsItem));
        fields.insert("VItem".to_owned(), crate::XmlValue::write_value(&self.VItem));
        fields.insert("DFeReferenciado".to_owned(), crate::XmlValue::write_value(&self.DFeReferenciado));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeTotalICMSTot {
    pub VBC: TDec1302,
    pub VICMS: TDec1302,
    pub VICMSDeson: TDec1302,
    pub VFCPUFDest: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VICMSUFDest: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VICMSUFRemet: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VFCP: TDec1302,
    pub VBCST: TDec1302,
    pub VST: TDec1302,
    pub VFCPST: TDec1302,
    pub VFCPSTRet: TDec1302,
    pub QBCMono: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VICMSMono: std::option::Option<std::boxed::Box<TDec1302>>,
    pub QBCMonoReten: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VICMSMonoReten: std::option::Option<std::boxed::Box<TDec1302>>,
    pub QBCMonoRet: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VICMSMonoRet: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VProd: TDec1302,
    pub VFrete: TDec1302,
    pub VSeg: TDec1302,
    pub VDesc: TDec1302,
    pub VII: TDec1302,
    pub VIPI: TDec1302,
    pub VIPIDevol: TDec1302,
    pub VPIS: TDec1302,
    pub VCOFINS: TDec1302,
    pub VOutro: TDec1302,
    pub VNF: TDec1302,
    pub VTotTrib: std::option::Option<std::boxed::Box<TDec1302>>,
}
impl crate::XmlValue for TNFeInfNFeTotalICMSTot {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            VICMS: crate::XmlValue::read_value(&_value["VICMS"])?,
            VICMSDeson: crate::XmlValue::read_value(&_value["VICMSDeson"])?,
            VFCPUFDest: crate::XmlValue::read_value(&_value["VFCPUFDest"])?,
            VICMSUFDest: crate::XmlValue::read_value(&_value["VICMSUFDest"])?,
            VICMSUFRemet: crate::XmlValue::read_value(&_value["VICMSUFRemet"])?,
            VFCP: crate::XmlValue::read_value(&_value["VFCP"])?,
            VBCST: crate::XmlValue::read_value(&_value["VBCST"])?,
            VST: crate::XmlValue::read_value(&_value["VST"])?,
            VFCPST: crate::XmlValue::read_value(&_value["VFCPST"])?,
            VFCPSTRet: crate::XmlValue::read_value(&_value["VFCPSTRet"])?,
            QBCMono: crate::XmlValue::read_value(&_value["QBCMono"])?,
            VICMSMono: crate::XmlValue::read_value(&_value["VICMSMono"])?,
            QBCMonoReten: crate::XmlValue::read_value(&_value["QBCMonoReten"])?,
            VICMSMonoReten: crate::XmlValue::read_value(&_value["VICMSMonoReten"])?,
            QBCMonoRet: crate::XmlValue::read_value(&_value["QBCMonoRet"])?,
            VICMSMonoRet: crate::XmlValue::read_value(&_value["VICMSMonoRet"])?,
            VProd: crate::XmlValue::read_value(&_value["VProd"])?,
            VFrete: crate::XmlValue::read_value(&_value["VFrete"])?,
            VSeg: crate::XmlValue::read_value(&_value["VSeg"])?,
            VDesc: crate::XmlValue::read_value(&_value["VDesc"])?,
            VII: crate::XmlValue::read_value(&_value["VII"])?,
            VIPI: crate::XmlValue::read_value(&_value["VIPI"])?,
            VIPIDevol: crate::XmlValue::read_value(&_value["VIPIDevol"])?,
            VPIS: crate::XmlValue::read_value(&_value["VPIS"])?,
            VCOFINS: crate::XmlValue::read_value(&_value["VCOFINS"])?,
            VOutro: crate::XmlValue::read_value(&_value["VOutro"])?,
            VNF: crate::XmlValue::read_value(&_value["VNF"])?,
            VTotTrib: crate::XmlValue::read_value(&_value["VTotTrib"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("VICMS".to_owned(), crate::XmlValue::write_value(&self.VICMS));
        fields.insert("VICMSDeson".to_owned(), crate::XmlValue::write_value(&self.VICMSDeson));
        fields.insert("VFCPUFDest".to_owned(), crate::XmlValue::write_value(&self.VFCPUFDest));
        fields.insert("VICMSUFDest".to_owned(), crate::XmlValue::write_value(&self.VICMSUFDest));
        fields.insert("VICMSUFRemet".to_owned(), crate::XmlValue::write_value(&self.VICMSUFRemet));
        fields.insert("VFCP".to_owned(), crate::XmlValue::write_value(&self.VFCP));
        fields.insert("VBCST".to_owned(), crate::XmlValue::write_value(&self.VBCST));
        fields.insert("VST".to_owned(), crate::XmlValue::write_value(&self.VST));
        fields.insert("VFCPST".to_owned(), crate::XmlValue::write_value(&self.VFCPST));
        fields.insert("VFCPSTRet".to_owned(), crate::XmlValue::write_value(&self.VFCPSTRet));
        fields.insert("QBCMono".to_owned(), crate::XmlValue::write_value(&self.QBCMono));
        fields.insert("VICMSMono".to_owned(), crate::XmlValue::write_value(&self.VICMSMono));
        fields.insert("QBCMonoReten".to_owned(), crate::XmlValue::write_value(&self.QBCMonoReten));
        fields.insert("VICMSMonoReten".to_owned(), crate::XmlValue::write_value(&self.VICMSMonoReten));
        fields.insert("QBCMonoRet".to_owned(), crate::XmlValue::write_value(&self.QBCMonoRet));
        fields.insert("VICMSMonoRet".to_owned(), crate::XmlValue::write_value(&self.VICMSMonoRet));
        fields.insert("VProd".to_owned(), crate::XmlValue::write_value(&self.VProd));
        fields.insert("VFrete".to_owned(), crate::XmlValue::write_value(&self.VFrete));
        fields.insert("VSeg".to_owned(), crate::XmlValue::write_value(&self.VSeg));
        fields.insert("VDesc".to_owned(), crate::XmlValue::write_value(&self.VDesc));
        fields.insert("VII".to_owned(), crate::XmlValue::write_value(&self.VII));
        fields.insert("VIPI".to_owned(), crate::XmlValue::write_value(&self.VIPI));
        fields.insert("VIPIDevol".to_owned(), crate::XmlValue::write_value(&self.VIPIDevol));
        fields.insert("VPIS".to_owned(), crate::XmlValue::write_value(&self.VPIS));
        fields.insert("VCOFINS".to_owned(), crate::XmlValue::write_value(&self.VCOFINS));
        fields.insert("VOutro".to_owned(), crate::XmlValue::write_value(&self.VOutro));
        fields.insert("VNF".to_owned(), crate::XmlValue::write_value(&self.VNF));
        fields.insert("VTotTrib".to_owned(), crate::XmlValue::write_value(&self.VTotTrib));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeTotalISSQNtot {
    pub VServ: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VBC: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VISS: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VPIS: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VCOFINS: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub DCompet: TData,
    pub VDeducao: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VOutro: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VDescIncond: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VDescCond: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VISSRet: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub CRegTrib: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFeInfNFeTotalISSQNtot {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VServ: crate::XmlValue::read_value(&_value["VServ"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            VISS: crate::XmlValue::read_value(&_value["VISS"])?,
            VPIS: crate::XmlValue::read_value(&_value["VPIS"])?,
            VCOFINS: crate::XmlValue::read_value(&_value["VCOFINS"])?,
            DCompet: crate::XmlValue::read_value(&_value["DCompet"])?,
            VDeducao: crate::XmlValue::read_value(&_value["VDeducao"])?,
            VOutro: crate::XmlValue::read_value(&_value["VOutro"])?,
            VDescIncond: crate::XmlValue::read_value(&_value["VDescIncond"])?,
            VDescCond: crate::XmlValue::read_value(&_value["VDescCond"])?,
            VISSRet: crate::XmlValue::read_value(&_value["VISSRet"])?,
            CRegTrib: crate::XmlValue::read_value(&_value["CRegTrib"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VServ".to_owned(), crate::XmlValue::write_value(&self.VServ));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("VISS".to_owned(), crate::XmlValue::write_value(&self.VISS));
        fields.insert("VPIS".to_owned(), crate::XmlValue::write_value(&self.VPIS));
        fields.insert("VCOFINS".to_owned(), crate::XmlValue::write_value(&self.VCOFINS));
        fields.insert("DCompet".to_owned(), crate::XmlValue::write_value(&self.DCompet));
        fields.insert("VDeducao".to_owned(), crate::XmlValue::write_value(&self.VDeducao));
        fields.insert("VOutro".to_owned(), crate::XmlValue::write_value(&self.VOutro));
        fields.insert("VDescIncond".to_owned(), crate::XmlValue::write_value(&self.VDescIncond));
        fields.insert("VDescCond".to_owned(), crate::XmlValue::write_value(&self.VDescCond));
        fields.insert("VISSRet".to_owned(), crate::XmlValue::write_value(&self.VISSRet));
        fields.insert("CRegTrib".to_owned(), crate::XmlValue::write_value(&self.CRegTrib));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeTotalRetTrib {
    pub VRetPIS: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VRetCOFINS: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VRetCSLL: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VBCIRRF: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VIRRF: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VBCRetPrev: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VRetPrev: std::option::Option<std::boxed::Box<TDec1302Opc>>,
}
impl crate::XmlValue for TNFeInfNFeTotalRetTrib {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VRetPIS: crate::XmlValue::read_value(&_value["VRetPIS"])?,
            VRetCOFINS: crate::XmlValue::read_value(&_value["VRetCOFINS"])?,
            VRetCSLL: crate::XmlValue::read_value(&_value["VRetCSLL"])?,
            VBCIRRF: crate::XmlValue::read_value(&_value["VBCIRRF"])?,
            VIRRF: crate::XmlValue::read_value(&_value["VIRRF"])?,
            VBCRetPrev: crate::XmlValue::read_value(&_value["VBCRetPrev"])?,
            VRetPrev: crate::XmlValue::read_value(&_value["VRetPrev"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VRetPIS".to_owned(), crate::XmlValue::write_value(&self.VRetPIS));
        fields.insert("VRetCOFINS".to_owned(), crate::XmlValue::write_value(&self.VRetCOFINS));
        fields.insert("VRetCSLL".to_owned(), crate::XmlValue::write_value(&self.VRetCSLL));
        fields.insert("VBCIRRF".to_owned(), crate::XmlValue::write_value(&self.VBCIRRF));
        fields.insert("VIRRF".to_owned(), crate::XmlValue::write_value(&self.VIRRF));
        fields.insert("VBCRetPrev".to_owned(), crate::XmlValue::write_value(&self.VBCRetPrev));
        fields.insert("VRetPrev".to_owned(), crate::XmlValue::write_value(&self.VRetPrev));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeTotal {
    pub VProdLiqTot: std::option::Option<std::boxed::Box<TDec1302>>,
    pub ICMSTot: TNFeInfNFeTotalICMSTot,
    pub ISSQNtot: std::option::Option<std::boxed::Box<TNFeInfNFeTotalISSQNtot>>,
    pub RetTrib: std::option::Option<std::boxed::Box<TNFeInfNFeTotalRetTrib>>,
    pub ISTot: std::option::Option<std::boxed::Box<TISTot>>,
    pub IBSCBSTot: std::option::Option<std::boxed::Box<TIBSCBSMonoTot>>,
    pub VNFTot: std::option::Option<std::boxed::Box<TDec1302>>,
}
impl crate::XmlValue for TNFeInfNFeTotal {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VProdLiqTot: crate::XmlValue::read_value(&_value["VProdLiqTot"])?,
            ICMSTot: crate::XmlValue::read_value(&_value["ICMSTot"])?,
            ISSQNtot: crate::XmlValue::read_value(&_value["ISSQNtot"])?,
            RetTrib: crate::XmlValue::read_value(&_value["RetTrib"])?,
            ISTot: crate::XmlValue::read_value(&_value["ISTot"])?,
            IBSCBSTot: crate::XmlValue::read_value(&_value["IBSCBSTot"])?,
            VNFTot: crate::XmlValue::read_value(&_value["VNFTot"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VProdLiqTot".to_owned(), crate::XmlValue::write_value(&self.VProdLiqTot));
        fields.insert("ICMSTot".to_owned(), crate::XmlValue::write_value(&self.ICMSTot));
        fields.insert("ISSQNtot".to_owned(), crate::XmlValue::write_value(&self.ISSQNtot));
        fields.insert("RetTrib".to_owned(), crate::XmlValue::write_value(&self.RetTrib));
        fields.insert("ISTot".to_owned(), crate::XmlValue::write_value(&self.ISTot));
        fields.insert("IBSCBSTot".to_owned(), crate::XmlValue::write_value(&self.IBSCBSTot));
        fields.insert("VNFTot".to_owned(), crate::XmlValue::write_value(&self.VNFTot));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeTranspTransporta {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub XNome: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IE: std::option::Option<std::boxed::Box<TIeDest>>,
    pub XEnder: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XMun: std::option::Option<std::boxed::Box<std::string::String>>,
    pub UF: std::option::Option<std::boxed::Box<TUF>>,
}
impl crate::XmlValue for TNFeInfNFeTranspTransporta {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            XEnder: crate::XmlValue::read_value(&_value["XEnder"])?,
            XMun: crate::XmlValue::read_value(&_value["XMun"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("XEnder".to_owned(), crate::XmlValue::write_value(&self.XEnder));
        fields.insert("XMun".to_owned(), crate::XmlValue::write_value(&self.XMun));
        fields.insert("UF".to_owned(), crate::XmlValue::write_value(&self.UF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeTranspRetTransp {
    pub VServ: TDec1302,
    pub VBCRet: TDec1302,
    pub PICMSRet: TDec0302a04,
    pub VICMSRet: TDec1302,
    pub CFOP: std::string::String,
    pub CMunFG: TCodMunIBGE,
}
impl crate::XmlValue for TNFeInfNFeTranspRetTransp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VServ: crate::XmlValue::read_value(&_value["VServ"])?,
            VBCRet: crate::XmlValue::read_value(&_value["VBCRet"])?,
            PICMSRet: crate::XmlValue::read_value(&_value["PICMSRet"])?,
            VICMSRet: crate::XmlValue::read_value(&_value["VICMSRet"])?,
            CFOP: crate::XmlValue::read_value(&_value["CFOP"])?,
            CMunFG: crate::XmlValue::read_value(&_value["CMunFG"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VServ".to_owned(), crate::XmlValue::write_value(&self.VServ));
        fields.insert("VBCRet".to_owned(), crate::XmlValue::write_value(&self.VBCRet));
        fields.insert("PICMSRet".to_owned(), crate::XmlValue::write_value(&self.PICMSRet));
        fields.insert("VICMSRet".to_owned(), crate::XmlValue::write_value(&self.VICMSRet));
        fields.insert("CFOP".to_owned(), crate::XmlValue::write_value(&self.CFOP));
        fields.insert("CMunFG".to_owned(), crate::XmlValue::write_value(&self.CMunFG));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeTranspVolLacres {
    pub NLacre: std::string::String,
}
impl crate::XmlValue for TNFeInfNFeTranspVolLacres {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NLacre: crate::XmlValue::read_value(&_value["NLacre"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NLacre".to_owned(), crate::XmlValue::write_value(&self.NLacre));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeTranspVol {
    pub QVol: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Esp: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Marca: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NVol: std::option::Option<std::boxed::Box<std::string::String>>,
    pub PesoL: std::option::Option<std::boxed::Box<TDec1203>>,
    pub PesoB: std::option::Option<std::boxed::Box<TDec1203>>,
    pub Lacres: std::vec::Vec<TNFeInfNFeTranspVolLacres>,
}
impl crate::XmlValue for TNFeInfNFeTranspVol {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QVol: crate::XmlValue::read_value(&_value["QVol"])?,
            Esp: crate::XmlValue::read_value(&_value["Esp"])?,
            Marca: crate::XmlValue::read_value(&_value["Marca"])?,
            NVol: crate::XmlValue::read_value(&_value["NVol"])?,
            PesoL: crate::XmlValue::read_value(&_value["PesoL"])?,
            PesoB: crate::XmlValue::read_value(&_value["PesoB"])?,
            Lacres: crate::XmlValue::read_value(&_value["Lacres"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QVol".to_owned(), crate::XmlValue::write_value(&self.QVol));
        fields.insert("Esp".to_owned(), crate::XmlValue::write_value(&self.Esp));
        fields.insert("Marca".to_owned(), crate::XmlValue::write_value(&self.Marca));
        fields.insert("NVol".to_owned(), crate::XmlValue::write_value(&self.NVol));
        fields.insert("PesoL".to_owned(), crate::XmlValue::write_value(&self.PesoL));
        fields.insert("PesoB".to_owned(), crate::XmlValue::write_value(&self.PesoB));
        fields.insert("Lacres".to_owned(), crate::XmlValue::write_value(&self.Lacres));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeTransp {
    pub ModFrete: std::string::String,
    pub Transporta: std::option::Option<std::boxed::Box<TNFeInfNFeTranspTransporta>>,
    pub RetTransp: std::option::Option<std::boxed::Box<TNFeInfNFeTranspRetTransp>>,
    pub VeicTransp: std::option::Option<std::boxed::Box<TVeiculo>>,
    pub Reboque: std::vec::Vec<TVeiculo>,
    pub Vagao: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Balsa: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Vol: std::vec::Vec<TNFeInfNFeTranspVol>,
}
impl crate::XmlValue for TNFeInfNFeTransp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ModFrete: crate::XmlValue::read_value(&_value["ModFrete"])?,
            Transporta: crate::XmlValue::read_value(&_value["Transporta"])?,
            RetTransp: crate::XmlValue::read_value(&_value["RetTransp"])?,
            VeicTransp: crate::XmlValue::read_value(&_value["VeicTransp"])?,
            Reboque: crate::XmlValue::read_value(&_value["Reboque"])?,
            Vagao: crate::XmlValue::read_value(&_value["Vagao"])?,
            Balsa: crate::XmlValue::read_value(&_value["Balsa"])?,
            Vol: crate::XmlValue::read_value(&_value["Vol"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ModFrete".to_owned(), crate::XmlValue::write_value(&self.ModFrete));
        fields.insert("Transporta".to_owned(), crate::XmlValue::write_value(&self.Transporta));
        fields.insert("RetTransp".to_owned(), crate::XmlValue::write_value(&self.RetTransp));
        fields.insert("VeicTransp".to_owned(), crate::XmlValue::write_value(&self.VeicTransp));
        fields.insert("Reboque".to_owned(), crate::XmlValue::write_value(&self.Reboque));
        fields.insert("Vagao".to_owned(), crate::XmlValue::write_value(&self.Vagao));
        fields.insert("Balsa".to_owned(), crate::XmlValue::write_value(&self.Balsa));
        fields.insert("Vol".to_owned(), crate::XmlValue::write_value(&self.Vol));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeCobrFat {
    pub NFat: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VOrig: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VDesc: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VLiq: std::option::Option<std::boxed::Box<TDec1302>>,
}
impl crate::XmlValue for TNFeInfNFeCobrFat {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NFat: crate::XmlValue::read_value(&_value["NFat"])?,
            VOrig: crate::XmlValue::read_value(&_value["VOrig"])?,
            VDesc: crate::XmlValue::read_value(&_value["VDesc"])?,
            VLiq: crate::XmlValue::read_value(&_value["VLiq"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NFat".to_owned(), crate::XmlValue::write_value(&self.NFat));
        fields.insert("VOrig".to_owned(), crate::XmlValue::write_value(&self.VOrig));
        fields.insert("VDesc".to_owned(), crate::XmlValue::write_value(&self.VDesc));
        fields.insert("VLiq".to_owned(), crate::XmlValue::write_value(&self.VLiq));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeCobrDup {
    pub NDup: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DVenc: std::option::Option<std::boxed::Box<TData>>,
    pub VDup: TDec1302Opc,
}
impl crate::XmlValue for TNFeInfNFeCobrDup {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NDup: crate::XmlValue::read_value(&_value["NDup"])?,
            DVenc: crate::XmlValue::read_value(&_value["DVenc"])?,
            VDup: crate::XmlValue::read_value(&_value["VDup"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NDup".to_owned(), crate::XmlValue::write_value(&self.NDup));
        fields.insert("DVenc".to_owned(), crate::XmlValue::write_value(&self.DVenc));
        fields.insert("VDup".to_owned(), crate::XmlValue::write_value(&self.VDup));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeCobr {
    pub Fat: std::option::Option<std::boxed::Box<TNFeInfNFeCobrFat>>,
    pub Dup: std::vec::Vec<TNFeInfNFeCobrDup>,
}
impl crate::XmlValue for TNFeInfNFeCobr {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Fat: crate::XmlValue::read_value(&_value["Fat"])?,
            Dup: crate::XmlValue::read_value(&_value["Dup"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Fat".to_owned(), crate::XmlValue::write_value(&self.Fat));
        fields.insert("Dup".to_owned(), crate::XmlValue::write_value(&self.Dup));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFePagDetPagCard {
    pub TpIntegra: std::string::String,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub TBand: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CAut: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CNPJReceb: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub IDTermPag: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFeInfNFePagDetPagCard {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpIntegra: crate::XmlValue::read_value(&_value["TpIntegra"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            TBand: crate::XmlValue::read_value(&_value["TBand"])?,
            CAut: crate::XmlValue::read_value(&_value["CAut"])?,
            CNPJReceb: crate::XmlValue::read_value(&_value["CNPJReceb"])?,
            IDTermPag: crate::XmlValue::read_value(&_value["IDTermPag"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpIntegra".to_owned(), crate::XmlValue::write_value(&self.TpIntegra));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("TBand".to_owned(), crate::XmlValue::write_value(&self.TBand));
        fields.insert("CAut".to_owned(), crate::XmlValue::write_value(&self.CAut));
        fields.insert("CNPJReceb".to_owned(), crate::XmlValue::write_value(&self.CNPJReceb));
        fields.insert("IDTermPag".to_owned(), crate::XmlValue::write_value(&self.IDTermPag));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFePagDetPag {
    pub IndPag: std::option::Option<std::boxed::Box<std::string::String>>,
    pub TPag: std::string::String,
    pub XPag: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VPag: TDec1302,
    pub DPag: std::option::Option<std::boxed::Box<TData>>,
    pub CNPJPag: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub UFPag: std::option::Option<std::boxed::Box<TUFEmi>>,
    pub Card: std::option::Option<std::boxed::Box<TNFeInfNFePagDetPagCard>>,
}
impl crate::XmlValue for TNFeInfNFePagDetPag {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IndPag: crate::XmlValue::read_value(&_value["IndPag"])?,
            TPag: crate::XmlValue::read_value(&_value["TPag"])?,
            XPag: crate::XmlValue::read_value(&_value["XPag"])?,
            VPag: crate::XmlValue::read_value(&_value["VPag"])?,
            DPag: crate::XmlValue::read_value(&_value["DPag"])?,
            CNPJPag: crate::XmlValue::read_value(&_value["CNPJPag"])?,
            UFPag: crate::XmlValue::read_value(&_value["UFPag"])?,
            Card: crate::XmlValue::read_value(&_value["Card"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IndPag".to_owned(), crate::XmlValue::write_value(&self.IndPag));
        fields.insert("TPag".to_owned(), crate::XmlValue::write_value(&self.TPag));
        fields.insert("XPag".to_owned(), crate::XmlValue::write_value(&self.XPag));
        fields.insert("VPag".to_owned(), crate::XmlValue::write_value(&self.VPag));
        fields.insert("DPag".to_owned(), crate::XmlValue::write_value(&self.DPag));
        fields.insert("CNPJPag".to_owned(), crate::XmlValue::write_value(&self.CNPJPag));
        fields.insert("UFPag".to_owned(), crate::XmlValue::write_value(&self.UFPag));
        fields.insert("Card".to_owned(), crate::XmlValue::write_value(&self.Card));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFePag {
    pub DetPag: std::vec::Vec<TNFeInfNFePagDetPag>,
    pub VTroco: std::option::Option<std::boxed::Box<TDec1302>>,
}
impl crate::XmlValue for TNFeInfNFePag {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            DetPag: crate::XmlValue::read_value(&_value["DetPag"])?,
            VTroco: crate::XmlValue::read_value(&_value["VTroco"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("DetPag".to_owned(), crate::XmlValue::write_value(&self.DetPag));
        fields.insert("VTroco".to_owned(), crate::XmlValue::write_value(&self.VTroco));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeInfIntermed {
    pub CNPJ: TCNPJ,
    pub IDCadIntTran: std::string::String,
}
impl crate::XmlValue for TNFeInfNFeInfIntermed {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            IDCadIntTran: crate::XmlValue::read_value(&_value["IDCadIntTran"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("IDCadIntTran".to_owned(), crate::XmlValue::write_value(&self.IDCadIntTran));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeInfAdicObsCont {
    pub XCampo: std::string::String,
    pub XTexto: std::string::String,
}
impl crate::XmlValue for TNFeInfNFeInfAdicObsCont {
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
pub struct TNFeInfNFeInfAdicObsFisco {
    pub XCampo: std::string::String,
    pub XTexto: std::string::String,
}
impl crate::XmlValue for TNFeInfNFeInfAdicObsFisco {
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
pub struct TNFeInfNFeInfAdicProcRef {
    pub NProc: std::string::String,
    pub IndProc: std::string::String,
    pub TpAto: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFeInfNFeInfAdicProcRef {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NProc: crate::XmlValue::read_value(&_value["NProc"])?,
            IndProc: crate::XmlValue::read_value(&_value["IndProc"])?,
            TpAto: crate::XmlValue::read_value(&_value["TpAto"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NProc".to_owned(), crate::XmlValue::write_value(&self.NProc));
        fields.insert("IndProc".to_owned(), crate::XmlValue::write_value(&self.IndProc));
        fields.insert("TpAto".to_owned(), crate::XmlValue::write_value(&self.TpAto));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeInfAdic {
    pub InfAdFisco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfCpl: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ObsCont: std::vec::Vec<TNFeInfNFeInfAdicObsCont>,
    pub ObsFisco: std::vec::Vec<TNFeInfNFeInfAdicObsFisco>,
    pub ProcRef: std::vec::Vec<TNFeInfNFeInfAdicProcRef>,
}
impl crate::XmlValue for TNFeInfNFeInfAdic {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfAdFisco: crate::XmlValue::read_value(&_value["InfAdFisco"])?,
            InfCpl: crate::XmlValue::read_value(&_value["InfCpl"])?,
            ObsCont: crate::XmlValue::read_value(&_value["ObsCont"])?,
            ObsFisco: crate::XmlValue::read_value(&_value["ObsFisco"])?,
            ProcRef: crate::XmlValue::read_value(&_value["ProcRef"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfAdFisco".to_owned(), crate::XmlValue::write_value(&self.InfAdFisco));
        fields.insert("InfCpl".to_owned(), crate::XmlValue::write_value(&self.InfCpl));
        fields.insert("ObsCont".to_owned(), crate::XmlValue::write_value(&self.ObsCont));
        fields.insert("ObsFisco".to_owned(), crate::XmlValue::write_value(&self.ObsFisco));
        fields.insert("ProcRef".to_owned(), crate::XmlValue::write_value(&self.ProcRef));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeExporta {
    pub UFSaidaPais: TUFEmi,
    pub XLocExporta: std::string::String,
    pub XLocDespacho: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFeInfNFeExporta {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            UFSaidaPais: crate::XmlValue::read_value(&_value["UFSaidaPais"])?,
            XLocExporta: crate::XmlValue::read_value(&_value["XLocExporta"])?,
            XLocDespacho: crate::XmlValue::read_value(&_value["XLocDespacho"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("UFSaidaPais".to_owned(), crate::XmlValue::write_value(&self.UFSaidaPais));
        fields.insert("XLocExporta".to_owned(), crate::XmlValue::write_value(&self.XLocExporta));
        fields.insert("XLocDespacho".to_owned(), crate::XmlValue::write_value(&self.XLocDespacho));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeCompra {
    pub XNEmp: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XPed: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XCont: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNFeInfNFeCompra {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XNEmp: crate::XmlValue::read_value(&_value["XNEmp"])?,
            XPed: crate::XmlValue::read_value(&_value["XPed"])?,
            XCont: crate::XmlValue::read_value(&_value["XCont"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XNEmp".to_owned(), crate::XmlValue::write_value(&self.XNEmp));
        fields.insert("XPed".to_owned(), crate::XmlValue::write_value(&self.XPed));
        fields.insert("XCont".to_owned(), crate::XmlValue::write_value(&self.XCont));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeCanaForDia {
    pub Dia: std::string::String,
    pub Qtde: TDec1110v,
}
impl crate::XmlValue for TNFeInfNFeCanaForDia {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Dia: crate::XmlValue::read_value(&_value["Dia"])?,
            Qtde: crate::XmlValue::read_value(&_value["Qtde"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Dia".to_owned(), crate::XmlValue::write_value(&self.Dia));
        fields.insert("Qtde".to_owned(), crate::XmlValue::write_value(&self.Qtde));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeCanaDeduc {
    pub XDed: std::string::String,
    pub VDed: TDec1302,
}
impl crate::XmlValue for TNFeInfNFeCanaDeduc {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XDed: crate::XmlValue::read_value(&_value["XDed"])?,
            VDed: crate::XmlValue::read_value(&_value["VDed"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XDed".to_owned(), crate::XmlValue::write_value(&self.XDed));
        fields.insert("VDed".to_owned(), crate::XmlValue::write_value(&self.VDed));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeCana {
    pub Safra: std::string::String,
    pub Ref: std::string::String,
    pub ForDia: std::vec::Vec<TNFeInfNFeCanaForDia>,
    pub QTotMes: TDec1110v,
    pub QTotAnt: TDec1110v,
    pub QTotGer: TDec1110v,
    pub Deduc: std::vec::Vec<TNFeInfNFeCanaDeduc>,
    pub VFor: TDec1302,
    pub VTotDed: TDec1302,
    pub VLiqFor: TDec1302,
}
impl crate::XmlValue for TNFeInfNFeCana {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Safra: crate::XmlValue::read_value(&_value["Safra"])?,
            Ref: crate::XmlValue::read_value(&_value["Ref"])?,
            ForDia: crate::XmlValue::read_value(&_value["ForDia"])?,
            QTotMes: crate::XmlValue::read_value(&_value["QTotMes"])?,
            QTotAnt: crate::XmlValue::read_value(&_value["QTotAnt"])?,
            QTotGer: crate::XmlValue::read_value(&_value["QTotGer"])?,
            Deduc: crate::XmlValue::read_value(&_value["Deduc"])?,
            VFor: crate::XmlValue::read_value(&_value["VFor"])?,
            VTotDed: crate::XmlValue::read_value(&_value["VTotDed"])?,
            VLiqFor: crate::XmlValue::read_value(&_value["VLiqFor"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Safra".to_owned(), crate::XmlValue::write_value(&self.Safra));
        fields.insert("Ref".to_owned(), crate::XmlValue::write_value(&self.Ref));
        fields.insert("ForDia".to_owned(), crate::XmlValue::write_value(&self.ForDia));
        fields.insert("QTotMes".to_owned(), crate::XmlValue::write_value(&self.QTotMes));
        fields.insert("QTotAnt".to_owned(), crate::XmlValue::write_value(&self.QTotAnt));
        fields.insert("QTotGer".to_owned(), crate::XmlValue::write_value(&self.QTotGer));
        fields.insert("Deduc".to_owned(), crate::XmlValue::write_value(&self.Deduc));
        fields.insert("VFor".to_owned(), crate::XmlValue::write_value(&self.VFor));
        fields.insert("VTotDed".to_owned(), crate::XmlValue::write_value(&self.VTotDed));
        fields.insert("VLiqFor".to_owned(), crate::XmlValue::write_value(&self.VLiqFor));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeInfSolicNFF {
    pub XSolic: std::string::String,
}
impl crate::XmlValue for TNFeInfNFeInfSolicNFF {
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
pub struct TNFeInfNFeAgropecuarioDefensivo {
    pub NReceituario: std::string::String,
    pub CPFRespTec: TCPF,
}
impl crate::XmlValue for TNFeInfNFeAgropecuarioDefensivo {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NReceituario: crate::XmlValue::read_value(&_value["NReceituario"])?,
            CPFRespTec: crate::XmlValue::read_value(&_value["CPFRespTec"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NReceituario".to_owned(), crate::XmlValue::write_value(&self.NReceituario));
        fields.insert("CPFRespTec".to_owned(), crate::XmlValue::write_value(&self.CPFRespTec));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeAgropecuarioGuiaTransito {
    pub TpGuia: std::string::String,
    pub UFGuia: TUFEmi,
    pub SerieGuia: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NGuia: std::string::String,
}
impl crate::XmlValue for TNFeInfNFeAgropecuarioGuiaTransito {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpGuia: crate::XmlValue::read_value(&_value["TpGuia"])?,
            UFGuia: crate::XmlValue::read_value(&_value["UFGuia"])?,
            SerieGuia: crate::XmlValue::read_value(&_value["SerieGuia"])?,
            NGuia: crate::XmlValue::read_value(&_value["NGuia"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpGuia".to_owned(), crate::XmlValue::write_value(&self.TpGuia));
        fields.insert("UFGuia".to_owned(), crate::XmlValue::write_value(&self.UFGuia));
        fields.insert("SerieGuia".to_owned(), crate::XmlValue::write_value(&self.SerieGuia));
        fields.insert("NGuia".to_owned(), crate::XmlValue::write_value(&self.NGuia));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeAgropecuario {
    pub Defensivo: std::vec::Vec<TNFeInfNFeAgropecuarioDefensivo>,
    pub GuiaTransito: std::option::Option<std::boxed::Box<TNFeInfNFeAgropecuarioGuiaTransito>>,
}
impl crate::XmlValue for TNFeInfNFeAgropecuario {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Defensivo: crate::XmlValue::read_value(&_value["Defensivo"])?,
            GuiaTransito: crate::XmlValue::read_value(&_value["GuiaTransito"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Defensivo".to_owned(), crate::XmlValue::write_value(&self.Defensivo));
        fields.insert("GuiaTransito".to_owned(), crate::XmlValue::write_value(&self.GuiaTransito));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeInfPAAPAASignature {
    pub SignatureValue: Base64Binary,
    pub RSAKeyValue: TRSAKeyValueType,
}
impl crate::XmlValue for TNFeInfNFeInfPAAPAASignature {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            SignatureValue: crate::XmlValue::read_value(&_value["SignatureValue"])?,
            RSAKeyValue: crate::XmlValue::read_value(&_value["RSAKeyValue"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("SignatureValue".to_owned(), crate::XmlValue::write_value(&self.SignatureValue));
        fields.insert("RSAKeyValue".to_owned(), crate::XmlValue::write_value(&self.RSAKeyValue));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeInfPAA {
    pub CNPJPAA: TCNPJ,
    pub PAASignature: TNFeInfNFeInfPAAPAASignature,
}
impl crate::XmlValue for TNFeInfNFeInfPAA {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJPAA: crate::XmlValue::read_value(&_value["CNPJPAA"])?,
            PAASignature: crate::XmlValue::read_value(&_value["PAASignature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJPAA".to_owned(), crate::XmlValue::write_value(&self.CNPJPAA));
        fields.insert("PAASignature".to_owned(), crate::XmlValue::write_value(&self.PAASignature));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFe {
    pub Versao: TVerNFe,
    pub ID: std::string::String,
    pub Ide: TNFeInfNFeIde,
    pub Emit: TNFeInfNFeEmit,
    pub Avulsa: std::option::Option<std::boxed::Box<TNFeInfNFeAvulsa>>,
    pub Dest: std::option::Option<std::boxed::Box<TNFeInfNFeDest>>,
    pub Retirada: std::option::Option<std::boxed::Box<TLocal>>,
    pub Entrega: std::option::Option<std::boxed::Box<TLocal>>,
    pub AutXML: std::vec::Vec<TNFeInfNFeAutXML>,
    pub Det: std::vec::Vec<TNFeInfNFeDet>,
    pub Total: TNFeInfNFeTotal,
    pub Transp: TNFeInfNFeTransp,
    pub Cobr: std::option::Option<std::boxed::Box<TNFeInfNFeCobr>>,
    pub Pag: TNFeInfNFePag,
    pub InfIntermed: std::option::Option<std::boxed::Box<TNFeInfNFeInfIntermed>>,
    pub GPgtoVinc: std::option::Option<std::boxed::Box<TPgtoVinc>>,
    pub InfAdic: std::option::Option<std::boxed::Box<TNFeInfNFeInfAdic>>,
    pub Exporta: std::option::Option<std::boxed::Box<TNFeInfNFeExporta>>,
    pub Compra: std::option::Option<std::boxed::Box<TNFeInfNFeCompra>>,
    pub Cana: std::option::Option<std::boxed::Box<TNFeInfNFeCana>>,
    pub InfRespTec: std::option::Option<std::boxed::Box<TInfRespTec>>,
    pub InfSolicNFF: std::option::Option<std::boxed::Box<TNFeInfNFeInfSolicNFF>>,
    pub Agropecuario: std::option::Option<std::boxed::Box<TNFeInfNFeAgropecuario>>,
    pub InfPAA: std::option::Option<std::boxed::Box<TNFeInfNFeInfPAA>>,
}
impl crate::XmlValue for TNFeInfNFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            Ide: crate::XmlValue::read_value(&_value["Ide"])?,
            Emit: crate::XmlValue::read_value(&_value["Emit"])?,
            Avulsa: crate::XmlValue::read_value(&_value["Avulsa"])?,
            Dest: crate::XmlValue::read_value(&_value["Dest"])?,
            Retirada: crate::XmlValue::read_value(&_value["Retirada"])?,
            Entrega: crate::XmlValue::read_value(&_value["Entrega"])?,
            AutXML: crate::XmlValue::read_value(&_value["AutXML"])?,
            Det: crate::XmlValue::read_value(&_value["Det"])?,
            Total: crate::XmlValue::read_value(&_value["Total"])?,
            Transp: crate::XmlValue::read_value(&_value["Transp"])?,
            Cobr: crate::XmlValue::read_value(&_value["Cobr"])?,
            Pag: crate::XmlValue::read_value(&_value["Pag"])?,
            InfIntermed: crate::XmlValue::read_value(&_value["InfIntermed"])?,
            GPgtoVinc: crate::XmlValue::read_value(&_value["GPgtoVinc"])?,
            InfAdic: crate::XmlValue::read_value(&_value["InfAdic"])?,
            Exporta: crate::XmlValue::read_value(&_value["Exporta"])?,
            Compra: crate::XmlValue::read_value(&_value["Compra"])?,
            Cana: crate::XmlValue::read_value(&_value["Cana"])?,
            InfRespTec: crate::XmlValue::read_value(&_value["InfRespTec"])?,
            InfSolicNFF: crate::XmlValue::read_value(&_value["InfSolicNFF"])?,
            Agropecuario: crate::XmlValue::read_value(&_value["Agropecuario"])?,
            InfPAA: crate::XmlValue::read_value(&_value["InfPAA"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("Ide".to_owned(), crate::XmlValue::write_value(&self.Ide));
        fields.insert("Emit".to_owned(), crate::XmlValue::write_value(&self.Emit));
        fields.insert("Avulsa".to_owned(), crate::XmlValue::write_value(&self.Avulsa));
        fields.insert("Dest".to_owned(), crate::XmlValue::write_value(&self.Dest));
        fields.insert("Retirada".to_owned(), crate::XmlValue::write_value(&self.Retirada));
        fields.insert("Entrega".to_owned(), crate::XmlValue::write_value(&self.Entrega));
        fields.insert("AutXML".to_owned(), crate::XmlValue::write_value(&self.AutXML));
        fields.insert("Det".to_owned(), crate::XmlValue::write_value(&self.Det));
        fields.insert("Total".to_owned(), crate::XmlValue::write_value(&self.Total));
        fields.insert("Transp".to_owned(), crate::XmlValue::write_value(&self.Transp));
        fields.insert("Cobr".to_owned(), crate::XmlValue::write_value(&self.Cobr));
        fields.insert("Pag".to_owned(), crate::XmlValue::write_value(&self.Pag));
        fields.insert("InfIntermed".to_owned(), crate::XmlValue::write_value(&self.InfIntermed));
        fields.insert("GPgtoVinc".to_owned(), crate::XmlValue::write_value(&self.GPgtoVinc));
        fields.insert("InfAdic".to_owned(), crate::XmlValue::write_value(&self.InfAdic));
        fields.insert("Exporta".to_owned(), crate::XmlValue::write_value(&self.Exporta));
        fields.insert("Compra".to_owned(), crate::XmlValue::write_value(&self.Compra));
        fields.insert("Cana".to_owned(), crate::XmlValue::write_value(&self.Cana));
        fields.insert("InfRespTec".to_owned(), crate::XmlValue::write_value(&self.InfRespTec));
        fields.insert("InfSolicNFF".to_owned(), crate::XmlValue::write_value(&self.InfSolicNFF));
        fields.insert("Agropecuario".to_owned(), crate::XmlValue::write_value(&self.Agropecuario));
        fields.insert("InfPAA".to_owned(), crate::XmlValue::write_value(&self.InfPAA));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeInfNFeSupl {
    pub QRCode: std::string::String,
    pub URLChave: std::string::String,
}
impl crate::XmlValue for TNFeInfNFeSupl {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QRCode: crate::XmlValue::read_value(&_value["QRCode"])?,
            URLChave: crate::XmlValue::read_value(&_value["URLChave"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QRCode".to_owned(), crate::XmlValue::write_value(&self.QRCode));
        fields.insert("URLChave".to_owned(), crate::XmlValue::write_value(&self.URLChave));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFe {
    pub InfNFe: TNFeInfNFe,
    pub InfNFeSupl: std::option::Option<std::boxed::Box<TNFeInfNFeSupl>>,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TNFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfNFe: crate::XmlValue::read_value(&_value["InfNFe"])?,
            InfNFeSupl: crate::XmlValue::read_value(&_value["InfNFeSupl"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfNFe".to_owned(), crate::XmlValue::write_value(&self.InfNFe));
        fields.insert("InfNFeSupl".to_owned(), crate::XmlValue::write_value(&self.InfNFeSupl));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeProc {
    pub Versao: TVerNFe,
    pub NFe: TNFe,
    pub ProtNFe: TProtNFe,
}
impl crate::XmlValue for TNFeProc {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            NFe: crate::XmlValue::read_value(&_value["NFe"])?,
            ProtNFe: crate::XmlValue::read_value(&_value["ProtNFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("NFe".to_owned(), crate::XmlValue::write_value(&self.NFe));
        fields.insert("ProtNFe".to_owned(), crate::XmlValue::write_value(&self.ProtNFe));
        serde_json::Value::Object(fields)
    }
}
pub type TOperCompraGov = std::string::String;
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
pub struct TPgtoVincGPgto {
    pub NPag: std::string::String,
    pub IDTransacao: std::string::String,
    pub TpMeioPgto: std::string::String,
    pub CNPJReceb: TCNPJRTC,
    pub CNPJBasePSP: TCNPJBaseRTC,
}
impl crate::XmlValue for TPgtoVincGPgto {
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
#[derive(Debug, Clone, Default)]
pub struct TPgtoVinc {
    pub GPgto: std::vec::Vec<TPgtoVincGPgto>,
}
impl crate::XmlValue for TPgtoVinc {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GPgto: crate::XmlValue::read_value(&_value["GPgto"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GPgto".to_owned(), crate::XmlValue::write_value(&self.GPgto));
        serde_json::Value::Object(fields)
    }
}
pub type TPlaca = std::string::String;
pub type TProcEmi = std::string::String;
pub type TProt = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TProtNFeInfProt {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub InnerXML: crate::XmlFragment,
}
impl crate::XmlValue for TProtNFeInfProt {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            InnerXML: crate::XmlValue::read_value(&_value["InnerXML"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("InnerXML".to_owned(), crate::XmlValue::write_value(&self.InnerXML));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TProtNFe {
    pub Versao: TVerNFe,
    pub InfProt: TProtNFeInfProt,
    pub Signature: std::option::Option<std::boxed::Box<SignatureType>>,
}
impl crate::XmlValue for TProtNFe {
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
pub struct TRetConsReciNFe {
    pub Versao: TVerNFe,
    pub TpAmb: TAmb,
    pub VerAplic: TVerAplic,
    pub NRec: TRec,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub CUF: TCodUFIBGE,
    pub DhRecbto: TDateTimeUTC,
    pub CMsg: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XMsg: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ProtNFe: std::vec::Vec<TProtNFe>,
}
impl crate::XmlValue for TRetConsReciNFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            NRec: crate::XmlValue::read_value(&_value["NRec"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            DhRecbto: crate::XmlValue::read_value(&_value["DhRecbto"])?,
            CMsg: crate::XmlValue::read_value(&_value["CMsg"])?,
            XMsg: crate::XmlValue::read_value(&_value["XMsg"])?,
            ProtNFe: crate::XmlValue::read_value(&_value["ProtNFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("VerAplic".to_owned(), crate::XmlValue::write_value(&self.VerAplic));
        fields.insert("NRec".to_owned(), crate::XmlValue::write_value(&self.NRec));
        fields.insert("CStat".to_owned(), crate::XmlValue::write_value(&self.CStat));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        fields.insert("CUF".to_owned(), crate::XmlValue::write_value(&self.CUF));
        fields.insert("DhRecbto".to_owned(), crate::XmlValue::write_value(&self.DhRecbto));
        fields.insert("CMsg".to_owned(), crate::XmlValue::write_value(&self.CMsg));
        fields.insert("XMsg".to_owned(), crate::XmlValue::write_value(&self.XMsg));
        fields.insert("ProtNFe".to_owned(), crate::XmlValue::write_value(&self.ProtNFe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TRetEnviNFeInfRec {
    pub NRec: TRec,
    pub TMed: TMed,
}
impl crate::XmlValue for TRetEnviNFeInfRec {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NRec: crate::XmlValue::read_value(&_value["NRec"])?,
            TMed: crate::XmlValue::read_value(&_value["TMed"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NRec".to_owned(), crate::XmlValue::write_value(&self.NRec));
        fields.insert("TMed".to_owned(), crate::XmlValue::write_value(&self.TMed));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TRetEnviNFe {
    pub Versao: TVerNFe,
    pub TpAmb: TAmb,
    pub VerAplic: TVerAplic,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub CUF: TCodUFIBGE,
    pub DhRecbto: TDateTimeUTC,
    pub InfRec: std::option::Option<std::boxed::Box<TRetEnviNFeInfRec>>,
    pub ProtNFe: std::option::Option<std::boxed::Box<TProtNFe>>,
}
impl crate::XmlValue for TRetEnviNFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            DhRecbto: crate::XmlValue::read_value(&_value["DhRecbto"])?,
            InfRec: crate::XmlValue::read_value(&_value["InfRec"])?,
            ProtNFe: crate::XmlValue::read_value(&_value["ProtNFe"])?,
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
        fields.insert("InfRec".to_owned(), crate::XmlValue::write_value(&self.InfRec));
        fields.insert("ProtNFe".to_owned(), crate::XmlValue::write_value(&self.ProtNFe));
        serde_json::Value::Object(fields)
    }
}
pub type TSerie = std::string::String;
pub type TServ = std::string::String;
pub type TStat = std::string::String;
pub type TString = std::string::String;
pub type TStringRTC = std::string::String;
pub type TTime = std::string::String;
pub type TTpCredPresIBSZFM = std::string::String;
pub type TTpNFCredito = std::string::String;
pub type TTpNFDebito = std::string::String;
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
    pub GTribSN: std::option::Option<std::boxed::Box<TTribSN>>,
}
impl crate::XmlValue for TTribNFCe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            IndDoacao: crate::XmlValue::read_value(&_value["IndDoacao"])?,
            GIBSCBS: crate::XmlValue::read_value(&_value["GIBSCBS"])?,
            GTribSN: crate::XmlValue::read_value(&_value["GTribSN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("IndDoacao".to_owned(), crate::XmlValue::write_value(&self.IndDoacao));
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        fields.insert("GTribSN".to_owned(), crate::XmlValue::write_value(&self.GTribSN));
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
    pub GTribSN: std::option::Option<std::boxed::Box<TTribSN>>,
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
            GTribSN: crate::XmlValue::read_value(&_value["GTribSN"])?,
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
        fields.insert("GTribSN".to_owned(), crate::XmlValue::write_value(&self.GTribSN));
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
    pub GCBSSN: TTribSNGCBSSN,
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
pub type TUF = std::string::String;
pub type TUFEmi = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TVeiculo {
    pub Placa: std::string::String,
    pub UF: std::option::Option<std::boxed::Box<TUF>>,
    pub RNTC: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TVeiculo {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Placa: crate::XmlValue::read_value(&_value["Placa"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
            RNTC: crate::XmlValue::read_value(&_value["RNTC"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Placa".to_owned(), crate::XmlValue::write_value(&self.Placa));
        fields.insert("UF".to_owned(), crate::XmlValue::write_value(&self.UF));
        fields.insert("RNTC".to_owned(), crate::XmlValue::write_value(&self.RNTC));
        serde_json::Value::Object(fields)
    }
}
pub type TVerAplic = std::string::String;
pub type TVerNFe = std::string::String;
pub type Tano = std::string::String;
pub type TcClassTrib = std::string::String;
pub type TcCredPres = std::string::String;
pub type Torig = std::string::String;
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
pub struct NFe {
    pub XMLName: std::string::String,
    pub Content: TNFe,
}
impl crate::XmlValue for NFe {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"NFe":[["XMLName","http://www.portalfiscal.inf.br/nfe NFe","string",false],["Content","","TNFe",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TALCZFMCBS":[["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfe pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfe vTribRegCBS","TDec1302RTC",false]],"TALCZFMCBSNFe":[["TpALCZFMCBS","http://www.portalfiscal.inf.br/nfe tpALCZFMCBS","string",false],["NProcSuframa","http://www.portalfiscal.inf.br/nfe nProcSuframa,omitempty","string",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfe pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfe vTribRegCBS","TDec1302RTC",false]],"TAjusteCompet":[["CompetApur","http://www.portalfiscal.inf.br/nfe competApur","TCompetApur",false],["VIBS","http://www.portalfiscal.inf.br/nfe vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfe vCBS","TDec1302RTC",false]],"TCIBS":[["VBC","http://www.portalfiscal.inf.br/nfe vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nfe gIBSUF","TCIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfe gIBSMun","TCIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfe vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nfe gCBS","TCIBSGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nfe gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfe gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfe pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfe gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nfe gALCZFMCBS,omitempty","TALCZFMCBS",false],["VCBS","http://www.portalfiscal.inf.br/nfe vCBS","TDec1302RTC",false]],"TCIBSGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfe pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfe gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfe vIBSMun","TDec1302RTC",false]],"TCIBSGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfe pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfe gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfe vIBSUF","TDec1302RTC",false]],"TCIBSNFe":[["VBC","http://www.portalfiscal.inf.br/nfe vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nfe gIBSUF","TCIBSNFeGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfe gIBSMun","TCIBSNFeGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfe vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nfe gCBS","TCIBSNFeGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nfe gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfe gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSNFeGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfe pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfe gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nfe gALCZFMCBS,omitempty","TALCZFMCBSNFe",false],["VCBS","http://www.portalfiscal.inf.br/nfe vCBS","TDec1302RTC",false]],"TCIBSNFeGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfe pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfe gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfe vIBSMun","TDec1302RTC",false]],"TCIBSNFeGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfe pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfe gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfe vIBSUF","TDec1302RTC",false]],"TCompraGov":[["TpEnteGov","http://www.portalfiscal.inf.br/nfe tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nfe pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nfe tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nfe refDFeAnt,omitempty","TChDFeRTC",true]],"TCompraGovReduzido":[["TpEnteGov","http://www.portalfiscal.inf.br/nfe tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nfe pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nfe tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nfe refDFeAnt,omitempty","TChDFeRTC",true]],"TConsReciNFe":[["Versao","versao,attr","TVerNFe",false],["TpAmb","http://www.portalfiscal.inf.br/nfe tpAmb","TAmb",false],["NRec","http://www.portalfiscal.inf.br/nfe nRec","TRec",false]],"TCredPres":[["PCredPres","http://www.portalfiscal.inf.br/nfe pCredPres","TDec030204RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfe vCredPres,omitempty","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfe vCredPresCondSus,omitempty","TDec1302RTC",false]],"TCredPresIBSZFM":[["CompetApur","http://www.portalfiscal.inf.br/nfe competApur","TCompetApur",false],["TpCredPresIBSZFM","http://www.portalfiscal.inf.br/nfe tpCredPresIBSZFM","TTpCredPresIBSZFM",false],["VCredPresIBSZFM","http://www.portalfiscal.inf.br/nfe vCredPresIBSZFM","TDec1302RTC",false]],"TCredPresOper":[["VBCCredPres","http://www.portalfiscal.inf.br/nfe vBCCredPres","TDec1302RTC",false],["CCredPres","http://www.portalfiscal.inf.br/nfe cCredPres","TcCredPres",false],["GIBSCredPres","http://www.portalfiscal.inf.br/nfe gIBSCredPres,omitempty","TCredPres",false],["GCBSCredPres","http://www.portalfiscal.inf.br/nfe gCBSCredPres,omitempty","TCredPres",false]],"TDevTrib":[["PDevTrib","http://www.portalfiscal.inf.br/nfe pDevTrib,omitempty","TDec030204RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfe vDevTrib","TDec1302RTC",false]],"TDif":[["PDif","http://www.portalfiscal.inf.br/nfe pDif","TDec030204RTC",false],["VDif","http://www.portalfiscal.inf.br/nfe vDif","TDec1302RTC",false]],"TEnderEmi":[["XLgr","http://www.portalfiscal.inf.br/nfe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nfe xMun","string",false],["UF","http://www.portalfiscal.inf.br/nfe UF","TUFEmi",false],["CEP","http://www.portalfiscal.inf.br/nfe CEP","string",false],["CPais","http://www.portalfiscal.inf.br/nfe cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/nfe xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/nfe fone,omitempty","string",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/nfe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nfe xMun","string",false],["UF","http://www.portalfiscal.inf.br/nfe UF","TUF",false],["CEP","http://www.portalfiscal.inf.br/nfe CEP,omitempty","string",false],["CPais","http://www.portalfiscal.inf.br/nfe cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/nfe xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/nfe fone,omitempty","string",false]],"TEnviNFe":[["Versao","versao,attr","TVerNFe",false],["IDLote","http://www.portalfiscal.inf.br/nfe idLote","TIDLote",false],["IndSinc","http://www.portalfiscal.inf.br/nfe indSinc","string",false],["NFe","http://www.portalfiscal.inf.br/nfe NFe,omitempty","TNFe",true]],"TEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfe vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfe vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nfe vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nfe gIBS,omitempty","TIBSCBSMonoTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nfe gCBS,omitempty","TIBSCBSMonoTotGCBS",false],["GMono","http://www.portalfiscal.inf.br/nfe gMono,omitempty","TIBSCBSMonoTotGMono",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty","TIBSCBSMonoTotGEstornoCred",false],["GTribSN","http://www.portalfiscal.inf.br/nfe gTribSN,omitempty","TIBSCBSMonoTotGTribSN",false]],"TIBSCBSMonoTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nfe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfe vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfe vCBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfe vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfe vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfe vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfe vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nfe gIBSUF","TIBSCBSMonoTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfe gIBSMun","TIBSCBSMonoTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfe vIBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfe vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfe vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nfe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfe vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfe vIBSMun","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nfe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfe vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfe vIBSUF","TDec1302RTC",false]],"TIBSCBSMonoTotGMono":[["VIBSMono","http://www.portalfiscal.inf.br/nfe vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nfe vCBSMono","TDec1302RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nfe vIBSMonoReten","TDec1302RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nfe vCBSMonoReten","TDec1302RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/nfe vIBSMonoRet","TDec1302RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/nfe vCBSMonoRet","TDec1302RTC",false]],"TIBSCBSMonoTotGTribSN":[["VIBSSN","http://www.portalfiscal.inf.br/nfe vIBSSN","TDec1302RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/nfe vCBSSN","TDec1302RTC",false]],"TIBSCBSTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nfe vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nfe gIBS","TIBSCBSTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nfe gCBS","TIBSCBSTotGCBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty","TIBSCBSTotGEstornoCred",false]],"TIBSCBSTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nfe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfe vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfe vCBS","TDec1302RTC",false]],"TIBSCBSTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfe vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfe vCBSEstCred","TDec1302RTC",false]],"TIBSCBSTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nfe gIBSUF","TIBSCBSTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfe gIBSMun","TIBSCBSTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfe vIBS","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nfe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfe vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfe vIBSMun","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nfe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfe vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfe vIBSUF","TDec1302RTC",false]],"TIPI":[["CNPJProd","http://www.portalfiscal.inf.br/nfe CNPJProd,omitempty","TCNPJ",false],["CSelo","http://www.portalfiscal.inf.br/nfe cSelo,omitempty","string",false],["QSelo","http://www.portalfiscal.inf.br/nfe qSelo,omitempty","string",false],["CEnq","http://www.portalfiscal.inf.br/nfe cEnq","string",false],["IPITrib","http://www.portalfiscal.inf.br/nfe IPITrib,omitempty","TIPIIPITrib",false],["IPINT","http://www.portalfiscal.inf.br/nfe IPINT,omitempty","TIPIIPINT",false]],"TIPIIPINT":[["CST","http://www.portalfiscal.inf.br/nfe CST","string",false]],"TIPIIPITrib":[["CST","http://www.portalfiscal.inf.br/nfe CST","string",false],["VBC","http://www.portalfiscal.inf.br/nfe vBC,omitempty","TDec1302",false],["PIPI","http://www.portalfiscal.inf.br/nfe pIPI,omitempty","TDec0302a04",false],["QUnid","http://www.portalfiscal.inf.br/nfe qUnid,omitempty","TDec1204v",false],["VUnid","http://www.portalfiscal.inf.br/nfe vUnid,omitempty","TDec1104",false],["VIPI","http://www.portalfiscal.inf.br/nfe vIPI","TDec1302",false]],"TIS":[["CSTIS","http://www.portalfiscal.inf.br/nfe CSTIS","TCST",false],["CClassTribIS","http://www.portalfiscal.inf.br/nfe cClassTribIS","TcClassTrib",false],["VBCIS","http://www.portalfiscal.inf.br/nfe vBCIS,omitempty","TDec1302RTC",false],["PIS","http://www.portalfiscal.inf.br/nfe pIS,omitempty","TDec030204RTC",false],["AdRemIS","http://www.portalfiscal.inf.br/nfe adRemIS,omitempty","TDec030204RTC",false],["UTrib","http://www.portalfiscal.inf.br/nfe uTrib,omitempty","string",false],["QTrib","http://www.portalfiscal.inf.br/nfe qTrib,omitempty","TDec1104OpRTC",false],["VIS","http://www.portalfiscal.inf.br/nfe vIS,omitempty","TDec1302RTC",false]],"TISTot":[["VIS","http://www.portalfiscal.inf.br/nfe vIS","TDec1302RTC",false]],"TInfRespTec":[["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ","TCNPJOpc",false],["XContato","http://www.portalfiscal.inf.br/nfe xContato","string",false],["Email","http://www.portalfiscal.inf.br/nfe email","string",false],["Fone","http://www.portalfiscal.inf.br/nfe fone","string",false],["IDCSRT","http://www.portalfiscal.inf.br/nfe idCSRT,omitempty","string",false],["HashCSRT","http://www.portalfiscal.inf.br/nfe hashCSRT,omitempty","string",false]],"TLocal":[["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/nfe CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfe xNome,omitempty","string",false],["XLgr","http://www.portalfiscal.inf.br/nfe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nfe xMun","string",false],["UF","http://www.portalfiscal.inf.br/nfe UF","TUF",false],["CEP","http://www.portalfiscal.inf.br/nfe CEP,omitempty","string",false],["CPais","http://www.portalfiscal.inf.br/nfe cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/nfe xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/nfe fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nfe email,omitempty","string",false],["IE","http://www.portalfiscal.inf.br/nfe IE,omitempty","TIe",false]],"TMonofasia":[["GIBSMonoAdRem","http://www.portalfiscal.inf.br/nfe gIBSMonoAdRem,omitempty","TMonofasiaGIBSMonoAdRem",false],["GIBSMonoAdValorem","http://www.portalfiscal.inf.br/nfe gIBSMonoAdValorem,omitempty","TMonofasiaGIBSMonoAdValorem",false],["GCBSMonoAdRem","http://www.portalfiscal.inf.br/nfe gCBSMonoAdRem,omitempty","TMonofasiaGCBSMonoAdRem",false],["GCBSMonoAdValorem","http://www.portalfiscal.inf.br/nfe gCBSMonoAdValorem,omitempty","TMonofasiaGCBSMonoAdValorem",false],["VTotIBSMonoItem","http://www.portalfiscal.inf.br/nfe vTotIBSMonoItem","TDec1302RTC",false],["VTotCBSMonoItem","http://www.portalfiscal.inf.br/nfe vTotCBSMonoItem","TDec1302RTC",false]],"TMonofasiaGCBSMonoAdRem":[["GMonoPadrao","http://www.portalfiscal.inf.br/nfe gMonoPadrao,omitempty","TMonofasiaGCBSMonoAdRemGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/nfe gMonoReten,omitempty","TMonofasiaGCBSMonoAdRemGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/nfe gMonoRet,omitempty","TMonofasiaGCBSMonoAdRemGMonoRet",false],["GpBioDiferenca","http://www.portalfiscal.inf.br/nfe gpBioDiferenca,omitempty","TMonofasiaGCBSMonoAdRemGpBioDiferenca",false]],"TMonofasiaGCBSMonoAdRemGMonoPadrao":[["QBCMono","http://www.portalfiscal.inf.br/nfe qBCMono","TDec1104RTC",false],["AdRemCBS","http://www.portalfiscal.inf.br/nfe adRemCBS","TDec030204RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nfe vCBSMono","TDec1302RTC",false]],"TMonofasiaGCBSMonoAdRemGMonoRet":[["VCBSMonoRet","http://www.portalfiscal.inf.br/nfe vCBSMonoRet","TDec1302RTC",false]],"TMonofasiaGCBSMonoAdRemGMonoReten":[["QBCMonoReten","http://www.portalfiscal.inf.br/nfe qBCMonoReten","TDec1104RTC",false],["AdRemCBSReten","http://www.portalfiscal.inf.br/nfe adRemCBSReten","TDec030204RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nfe vCBSMonoReten","TDec1302RTC",false]],"TMonofasiaGCBSMonoAdRemGpBioDiferenca":[["QBCBioComb","http://www.portalfiscal.inf.br/nfe qBCBioComb","TDec1104RTC",false],["VCBSDiferenca","http://www.portalfiscal.inf.br/nfe vCBSDiferenca","TDec1302RTC",false]],"TMonofasiaGCBSMonoAdValorem":[["GMonoPadrao","http://www.portalfiscal.inf.br/nfe gMonoPadrao,omitempty","TMonofasiaGCBSMonoAdValoremGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/nfe gMonoReten,omitempty","TMonofasiaGCBSMonoAdValoremGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/nfe gMonoRet,omitempty","TMonofasiaGCBSMonoAdValoremGMonoRet",false],["GpBioDiferenca","http://www.portalfiscal.inf.br/nfe gpBioDiferenca,omitempty","TMonofasiaGCBSMonoAdValoremGpBioDiferenca",false]],"TMonofasiaGCBSMonoAdValoremGMonoPadrao":[["VBCMono","http://www.portalfiscal.inf.br/nfe vBCMono","TDec1302RTC",false],["PAliqMonoCBS","http://www.portalfiscal.inf.br/nfe pAliqMonoCBS","TDec030204RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nfe vCBSMono","TDec1302RTC",false]],"TMonofasiaGCBSMonoAdValoremGMonoRet":[["VCBSMonoRet","http://www.portalfiscal.inf.br/nfe vCBSMonoRet","TDec1302RTC",false]],"TMonofasiaGCBSMonoAdValoremGMonoReten":[["VBCMonoReten","http://www.portalfiscal.inf.br/nfe vBCMonoReten","TDec1302RTC",false],["PAliqMonoReten","http://www.portalfiscal.inf.br/nfe pAliqMonoReten","TDec030204RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nfe vCBSMonoReten","TDec1302RTC",false]],"TMonofasiaGCBSMonoAdValoremGpBioDiferenca":[["QBCBioComb","http://www.portalfiscal.inf.br/nfe qBCBioComb","TDec1104RTC",false],["VCBSDiferenca","http://www.portalfiscal.inf.br/nfe vCBSDiferenca","TDec1302RTC",false]],"TMonofasiaGIBSMonoAdRem":[["GMonoPadrao","http://www.portalfiscal.inf.br/nfe gMonoPadrao,omitempty","TMonofasiaGIBSMonoAdRemGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/nfe gMonoReten,omitempty","TMonofasiaGIBSMonoAdRemGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/nfe gMonoRet,omitempty","TMonofasiaGIBSMonoAdRemGMonoRet",false],["GpBioDiferenca","http://www.portalfiscal.inf.br/nfe gpBioDiferenca,omitempty","TMonofasiaGIBSMonoAdRemGpBioDiferenca",false]],"TMonofasiaGIBSMonoAdRemGMonoPadrao":[["QBCMono","http://www.portalfiscal.inf.br/nfe qBCMono","TDec1104RTC",false],["AdRemIBS","http://www.portalfiscal.inf.br/nfe adRemIBS","TDec030204RTC",false],["VIBSMono","http://www.portalfiscal.inf.br/nfe vIBSMono","TDec1302RTC",false]],"TMonofasiaGIBSMonoAdRemGMonoRet":[["VIBSMonoRet","http://www.portalfiscal.inf.br/nfe vIBSMonoRet","TDec1302RTC",false]],"TMonofasiaGIBSMonoAdRemGMonoReten":[["QBCMonoReten","http://www.portalfiscal.inf.br/nfe qBCMonoReten","TDec1104RTC",false],["AdRemIBSReten","http://www.portalfiscal.inf.br/nfe adRemIBSReten","TDec030204RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nfe vIBSMonoReten","TDec1302RTC",false]],"TMonofasiaGIBSMonoAdRemGpBioDiferenca":[["QBCBioComb","http://www.portalfiscal.inf.br/nfe qBCBioComb","TDec1104RTC",false],["VIBSDiferenca","http://www.portalfiscal.inf.br/nfe vIBSDiferenca","TDec1302RTC",false]],"TMonofasiaGIBSMonoAdValorem":[["GMonoPadrao","http://www.portalfiscal.inf.br/nfe gMonoPadrao,omitempty","TMonofasiaGIBSMonoAdValoremGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/nfe gMonoReten,omitempty","TMonofasiaGIBSMonoAdValoremGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/nfe gMonoRet,omitempty","TMonofasiaGIBSMonoAdValoremGMonoRet",false],["GpBioDiferenca","http://www.portalfiscal.inf.br/nfe gpBioDiferenca,omitempty","TMonofasiaGIBSMonoAdValoremGpBioDiferenca",false]],"TMonofasiaGIBSMonoAdValoremGMonoPadrao":[["VBCMono","http://www.portalfiscal.inf.br/nfe vBCMono","TDec1302RTC",false],["PAliqMonoUF","http://www.portalfiscal.inf.br/nfe pAliqMonoUF","TDec030204RTC",false],["VIBSMonoUF","http://www.portalfiscal.inf.br/nfe vIBSMonoUF","TDec1302RTC",false],["PAliqMonoMun","http://www.portalfiscal.inf.br/nfe pAliqMonoMun","TDec030204RTC",false],["VIBSMonoMun","http://www.portalfiscal.inf.br/nfe vIBSMonoMun","TDec1302RTC",false],["VIBSMono","http://www.portalfiscal.inf.br/nfe vIBSMono","TDec1302RTC",false]],"TMonofasiaGIBSMonoAdValoremGMonoRet":[["VIBSMonoRet","http://www.portalfiscal.inf.br/nfe vIBSMonoRet","TDec1302RTC",false]],"TMonofasiaGIBSMonoAdValoremGMonoReten":[["VBCMonoReten","http://www.portalfiscal.inf.br/nfe vBCMonoReten","TDec1302RTC",false],["PAliqMonoReten","http://www.portalfiscal.inf.br/nfe pAliqMonoReten","TDec030204RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nfe vIBSMonoReten","TDec1302RTC",false]],"TMonofasiaGIBSMonoAdValoremGpBioDiferenca":[["QBCBioComb","http://www.portalfiscal.inf.br/nfe qBCBioComb","TDec1104RTC",false],["VIBSDiferenca","http://www.portalfiscal.inf.br/nfe vIBSDiferenca","TDec1302RTC",false]],"TNFe":[["InfNFe","http://www.portalfiscal.inf.br/nfe infNFe","TNFeInfNFe",false],["InfNFeSupl","http://www.portalfiscal.inf.br/nfe infNFeSupl,omitempty","TNFeInfNFeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TNFeInfNFe":[["Versao","versao,attr","TVerNFe",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/nfe ide","TNFeInfNFeIde",false],["Emit","http://www.portalfiscal.inf.br/nfe emit","TNFeInfNFeEmit",false],["Avulsa","http://www.portalfiscal.inf.br/nfe avulsa,omitempty","TNFeInfNFeAvulsa",false],["Dest","http://www.portalfiscal.inf.br/nfe dest,omitempty","TNFeInfNFeDest",false],["Retirada","http://www.portalfiscal.inf.br/nfe retirada,omitempty","TLocal",false],["Entrega","http://www.portalfiscal.inf.br/nfe entrega,omitempty","TLocal",false],["AutXML","http://www.portalfiscal.inf.br/nfe autXML,omitempty","TNFeInfNFeAutXML",true],["Det","http://www.portalfiscal.inf.br/nfe det,omitempty","TNFeInfNFeDet",true],["Total","http://www.portalfiscal.inf.br/nfe total","TNFeInfNFeTotal",false],["Transp","http://www.portalfiscal.inf.br/nfe transp","TNFeInfNFeTransp",false],["Cobr","http://www.portalfiscal.inf.br/nfe cobr,omitempty","TNFeInfNFeCobr",false],["Pag","http://www.portalfiscal.inf.br/nfe pag","TNFeInfNFePag",false],["InfIntermed","http://www.portalfiscal.inf.br/nfe infIntermed,omitempty","TNFeInfNFeInfIntermed",false],["GPgtoVinc","http://www.portalfiscal.inf.br/nfe gPgtoVinc,omitempty","TPgtoVinc",false],["InfAdic","http://www.portalfiscal.inf.br/nfe infAdic,omitempty","TNFeInfNFeInfAdic",false],["Exporta","http://www.portalfiscal.inf.br/nfe exporta,omitempty","TNFeInfNFeExporta",false],["Compra","http://www.portalfiscal.inf.br/nfe compra,omitempty","TNFeInfNFeCompra",false],["Cana","http://www.portalfiscal.inf.br/nfe cana,omitempty","TNFeInfNFeCana",false],["InfRespTec","http://www.portalfiscal.inf.br/nfe infRespTec,omitempty","TInfRespTec",false],["InfSolicNFF","http://www.portalfiscal.inf.br/nfe infSolicNFF,omitempty","TNFeInfNFeInfSolicNFF",false],["Agropecuario","http://www.portalfiscal.inf.br/nfe agropecuario,omitempty","TNFeInfNFeAgropecuario",false],["InfPAA","http://www.portalfiscal.inf.br/nfe infPAA,omitempty","TNFeInfNFeInfPAA",false]],"TNFeInfNFeAgropecuario":[["Defensivo","http://www.portalfiscal.inf.br/nfe defensivo,omitempty","TNFeInfNFeAgropecuarioDefensivo",true],["GuiaTransito","http://www.portalfiscal.inf.br/nfe guiaTransito,omitempty","TNFeInfNFeAgropecuarioGuiaTransito",false]],"TNFeInfNFeAgropecuarioDefensivo":[["NReceituario","http://www.portalfiscal.inf.br/nfe nReceituario","string",false],["CPFRespTec","http://www.portalfiscal.inf.br/nfe CPFRespTec","TCPF",false]],"TNFeInfNFeAgropecuarioGuiaTransito":[["TpGuia","http://www.portalfiscal.inf.br/nfe tpGuia","string",false],["UFGuia","http://www.portalfiscal.inf.br/nfe UFGuia","TUFEmi",false],["SerieGuia","http://www.portalfiscal.inf.br/nfe serieGuia,omitempty","string",false],["NGuia","http://www.portalfiscal.inf.br/nfe nGuia","string",false]],"TNFeInfNFeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfe CPF,omitempty","TCPF",false]],"TNFeInfNFeAvulsa":[["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ","TCNPJ",false],["XOrgao","http://www.portalfiscal.inf.br/nfe xOrgao","string",false],["Matr","http://www.portalfiscal.inf.br/nfe matr","string",false],["XAgente","http://www.portalfiscal.inf.br/nfe xAgente","string",false],["Fone","http://www.portalfiscal.inf.br/nfe fone,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/nfe UF","TUFEmi",false],["NDAR","http://www.portalfiscal.inf.br/nfe nDAR,omitempty","string",false],["DEmi","http://www.portalfiscal.inf.br/nfe dEmi,omitempty","TData",false],["VDAR","http://www.portalfiscal.inf.br/nfe vDAR,omitempty","TDec1302",false],["RepEmi","http://www.portalfiscal.inf.br/nfe repEmi","string",false],["DPag","http://www.portalfiscal.inf.br/nfe dPag,omitempty","TData",false]],"TNFeInfNFeCana":[["Safra","http://www.portalfiscal.inf.br/nfe safra","string",false],["Ref","http://www.portalfiscal.inf.br/nfe ref","string",false],["ForDia","http://www.portalfiscal.inf.br/nfe forDia,omitempty","TNFeInfNFeCanaForDia",true],["QTotMes","http://www.portalfiscal.inf.br/nfe qTotMes","TDec1110v",false],["QTotAnt","http://www.portalfiscal.inf.br/nfe qTotAnt","TDec1110v",false],["QTotGer","http://www.portalfiscal.inf.br/nfe qTotGer","TDec1110v",false],["Deduc","http://www.portalfiscal.inf.br/nfe deduc,omitempty","TNFeInfNFeCanaDeduc",true],["VFor","http://www.portalfiscal.inf.br/nfe vFor","TDec1302",false],["VTotDed","http://www.portalfiscal.inf.br/nfe vTotDed","TDec1302",false],["VLiqFor","http://www.portalfiscal.inf.br/nfe vLiqFor","TDec1302",false]],"TNFeInfNFeCanaDeduc":[["XDed","http://www.portalfiscal.inf.br/nfe xDed","string",false],["VDed","http://www.portalfiscal.inf.br/nfe vDed","TDec1302",false]],"TNFeInfNFeCanaForDia":[["Dia","dia,attr","string",false],["Qtde","http://www.portalfiscal.inf.br/nfe qtde","TDec1110v",false]],"TNFeInfNFeCobr":[["Fat","http://www.portalfiscal.inf.br/nfe fat,omitempty","TNFeInfNFeCobrFat",false],["Dup","http://www.portalfiscal.inf.br/nfe dup,omitempty","TNFeInfNFeCobrDup",true]],"TNFeInfNFeCobrDup":[["NDup","http://www.portalfiscal.inf.br/nfe nDup,omitempty","string",false],["DVenc","http://www.portalfiscal.inf.br/nfe dVenc,omitempty","TData",false],["VDup","http://www.portalfiscal.inf.br/nfe vDup","TDec1302Opc",false]],"TNFeInfNFeCobrFat":[["NFat","http://www.portalfiscal.inf.br/nfe nFat,omitempty","string",false],["VOrig","http://www.portalfiscal.inf.br/nfe vOrig,omitempty","TDec1302",false],["VDesc","http://www.portalfiscal.inf.br/nfe vDesc,omitempty","TDec1302",false],["VLiq","http://www.portalfiscal.inf.br/nfe vLiq,omitempty","TDec1302",false]],"TNFeInfNFeCompra":[["XNEmp","http://www.portalfiscal.inf.br/nfe xNEmp,omitempty","string",false],["XPed","http://www.portalfiscal.inf.br/nfe xPed,omitempty","string",false],["XCont","http://www.portalfiscal.inf.br/nfe xCont,omitempty","string",false]],"TNFeInfNFeDest":[["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfe CPF,omitempty","TCPF",false],["IDEstrangeiro","http://www.portalfiscal.inf.br/nfe idEstrangeiro,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/nfe xNome,omitempty","string",false],["EnderDest","http://www.portalfiscal.inf.br/nfe enderDest,omitempty","TEndereco",false],["IndIEDest","http://www.portalfiscal.inf.br/nfe indIEDest","string",false],["IE","http://www.portalfiscal.inf.br/nfe IE,omitempty","TIeDestNaoIsento",false],["ISUF","http://www.portalfiscal.inf.br/nfe ISUF,omitempty","string",false],["IM","http://www.portalfiscal.inf.br/nfe IM,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nfe email,omitempty","string",false]],"TNFeInfNFeDet":[["NItem","nItem,attr","string",false],["Prod","http://www.portalfiscal.inf.br/nfe prod","TNFeInfNFeDetProd",false],["Imposto","http://www.portalfiscal.inf.br/nfe imposto","TNFeInfNFeDetImposto",false],["ImpostoDevol","http://www.portalfiscal.inf.br/nfe impostoDevol,omitempty","TNFeInfNFeDetImpostoDevol",false],["InfAdProd","http://www.portalfiscal.inf.br/nfe infAdProd,omitempty","string",false],["ObsItem","http://www.portalfiscal.inf.br/nfe obsItem,omitempty","TNFeInfNFeDetObsItem",false],["VItem","http://www.portalfiscal.inf.br/nfe vItem,omitempty","TDec1302",false],["DFeReferenciado","http://www.portalfiscal.inf.br/nfe DFeReferenciado,omitempty","TNFeInfNFeDetDFeReferenciado",false]],"TNFeInfNFeDetDFeReferenciado":[["ChaveAcesso","http://www.portalfiscal.inf.br/nfe chaveAcesso","TChNFe",false],["NItem","http://www.portalfiscal.inf.br/nfe nItem,omitempty","string",false]],"TNFeInfNFeDetImposto":[["InnerXML",",innerxml","string",false]],"TNFeInfNFeDetImpostoDevol":[["PDevol","http://www.portalfiscal.inf.br/nfe pDevol","TDec0302Max100",false],["IPI","http://www.portalfiscal.inf.br/nfe IPI","TNFeInfNFeDetImpostoDevolIPI",false]],"TNFeInfNFeDetImpostoDevolIPI":[["VIPIDevol","http://www.portalfiscal.inf.br/nfe vIPIDevol","TDec1302",false]],"TNFeInfNFeDetObsItem":[["ObsCont","http://www.portalfiscal.inf.br/nfe obsCont,omitempty","TNFeInfNFeDetObsItemObsCont",false],["ObsFisco","http://www.portalfiscal.inf.br/nfe obsFisco,omitempty","TNFeInfNFeDetObsItemObsFisco",false]],"TNFeInfNFeDetObsItemObsCont":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/nfe xTexto","string",false]],"TNFeInfNFeDetObsItemObsFisco":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/nfe xTexto","string",false]],"TNFeInfNFeDetProd":[["CProd","http://www.portalfiscal.inf.br/nfe cProd","string",false],["CEAN","http://www.portalfiscal.inf.br/nfe cEAN","string",false],["CBarra","http://www.portalfiscal.inf.br/nfe cBarra,omitempty","string",false],["XProd","http://www.portalfiscal.inf.br/nfe xProd","string",false],["NCM","http://www.portalfiscal.inf.br/nfe NCM","string",false],["NVE","http://www.portalfiscal.inf.br/nfe NVE,omitempty","string",true],["CEST","http://www.portalfiscal.inf.br/nfe CEST,omitempty","string",false],["IndEscala","http://www.portalfiscal.inf.br/nfe indEscala,omitempty","string",false],["CNPJFab","http://www.portalfiscal.inf.br/nfe CNPJFab,omitempty","TCNPJ",false],["CBenef","http://www.portalfiscal.inf.br/nfe cBenef,omitempty","string",false],["GCred","http://www.portalfiscal.inf.br/nfe gCred,omitempty","TNFeInfNFeDetProdGCred",true],["TpCredPresIBSZFM","http://www.portalfiscal.inf.br/nfe tpCredPresIBSZFM,omitempty","TTpCredPresIBSZFM",false],["EXTIPI","http://www.portalfiscal.inf.br/nfe EXTIPI,omitempty","string",false],["CFOP","http://www.portalfiscal.inf.br/nfe CFOP","string",false],["UCom","http://www.portalfiscal.inf.br/nfe uCom","string",false],["QCom","http://www.portalfiscal.inf.br/nfe qCom","TDec1104v",false],["VUnCom","http://www.portalfiscal.inf.br/nfe vUnCom","TDec1110v",false],["VProd","http://www.portalfiscal.inf.br/nfe vProd","TDec1302",false],["VUnComLiq","http://www.portalfiscal.inf.br/nfe vUnComLiq,omitempty","TDec1110v",false],["VProdLiq","http://www.portalfiscal.inf.br/nfe vProdLiq,omitempty","TDec1302",false],["CEANTrib","http://www.portalfiscal.inf.br/nfe cEANTrib","string",false],["CBarraTrib","http://www.portalfiscal.inf.br/nfe cBarraTrib,omitempty","string",false],["UTrib","http://www.portalfiscal.inf.br/nfe uTrib","string",false],["QTrib","http://www.portalfiscal.inf.br/nfe qTrib","TDec1104v",false],["VUnTrib","http://www.portalfiscal.inf.br/nfe vUnTrib","TDec1110v",false],["VFrete","http://www.portalfiscal.inf.br/nfe vFrete,omitempty","TDec1302Opc",false],["VSeg","http://www.portalfiscal.inf.br/nfe vSeg,omitempty","TDec1302Opc",false],["VDesc","http://www.portalfiscal.inf.br/nfe vDesc,omitempty","TDec1302Opc",false],["VOutro","http://www.portalfiscal.inf.br/nfe vOutro,omitempty","TDec1302Opc",false],["IndTot","http://www.portalfiscal.inf.br/nfe indTot","string",false],["IndBemMovelUsado","http://www.portalfiscal.inf.br/nfe indBemMovelUsado,omitempty","string",false],["CAtivSN","http://www.portalfiscal.inf.br/nfe cAtivSN,omitempty","string",false],["DI","http://www.portalfiscal.inf.br/nfe DI,omitempty","TNFeInfNFeDetProdDI",true],["DetExport","http://www.portalfiscal.inf.br/nfe detExport,omitempty","TNFeInfNFeDetProdDetExport",true],["XPed","http://www.portalfiscal.inf.br/nfe xPed,omitempty","string",false],["NItemPed","http://www.portalfiscal.inf.br/nfe nItemPed,omitempty","string",false],["NFCI","http://www.portalfiscal.inf.br/nfe nFCI,omitempty","TGuid",false],["Rastro","http://www.portalfiscal.inf.br/nfe rastro,omitempty","TNFeInfNFeDetProdRastro",true],["InfProdNFF","http://www.portalfiscal.inf.br/nfe infProdNFF,omitempty","TNFeInfNFeDetProdInfProdNFF",false],["InfProdEmb","http://www.portalfiscal.inf.br/nfe infProdEmb,omitempty","TNFeInfNFeDetProdInfProdEmb",false],["VeicProd","http://www.portalfiscal.inf.br/nfe veicProd,omitempty","TNFeInfNFeDetProdVeicProd",false],["Med","http://www.portalfiscal.inf.br/nfe med,omitempty","TNFeInfNFeDetProdMed",false],["Arma","http://www.portalfiscal.inf.br/nfe arma,omitempty","TNFeInfNFeDetProdArma",true],["Comb","http://www.portalfiscal.inf.br/nfe comb,omitempty","TNFeInfNFeDetProdComb",false],["NRECOPI","http://www.portalfiscal.inf.br/nfe nRECOPI,omitempty","string",false]],"TNFeInfNFeDetProdArma":[["TpArma","http://www.portalfiscal.inf.br/nfe tpArma","string",false],["NSerie","http://www.portalfiscal.inf.br/nfe nSerie","string",false],["NCano","http://www.portalfiscal.inf.br/nfe nCano","string",false],["Descr","http://www.portalfiscal.inf.br/nfe descr","string",false]],"TNFeInfNFeDetProdComb":[["CProdANP","http://www.portalfiscal.inf.br/nfe cProdANP","string",false],["DescANP","http://www.portalfiscal.inf.br/nfe descANP","string",false],["PGLP","http://www.portalfiscal.inf.br/nfe pGLP,omitempty","TDec0302a04Max100",false],["PGNn","http://www.portalfiscal.inf.br/nfe pGNn,omitempty","TDec0302a04Max100",false],["PGNi","http://www.portalfiscal.inf.br/nfe pGNi,omitempty","TDec0302a04Max100",false],["VPart","http://www.portalfiscal.inf.br/nfe vPart,omitempty","TDec1302",false],["CODIF","http://www.portalfiscal.inf.br/nfe CODIF,omitempty","string",false],["QTemp","http://www.portalfiscal.inf.br/nfe qTemp,omitempty","TDec1204temperatura",false],["UFCons","http://www.portalfiscal.inf.br/nfe UFCons","TUF",false],["CIDE","http://www.portalfiscal.inf.br/nfe CIDE,omitempty","TNFeInfNFeDetProdCombCIDE",false],["Encerrante","http://www.portalfiscal.inf.br/nfe encerrante,omitempty","TNFeInfNFeDetProdCombEncerrante",false],["PBio","http://www.portalfiscal.inf.br/nfe pBio,omitempty","TDec03v00a04Max100Opc",false],["OrigComb","http://www.portalfiscal.inf.br/nfe origComb,omitempty","TNFeInfNFeDetProdCombOrigComb",true]],"TNFeInfNFeDetProdCombCIDE":[["QBCProd","http://www.portalfiscal.inf.br/nfe qBCProd","TDec1204v",false],["VAliqProd","http://www.portalfiscal.inf.br/nfe vAliqProd","TDec1104",false],["VCIDE","http://www.portalfiscal.inf.br/nfe vCIDE","TDec1302",false]],"TNFeInfNFeDetProdCombEncerrante":[["NBico","http://www.portalfiscal.inf.br/nfe nBico","string",false],["NBomba","http://www.portalfiscal.inf.br/nfe nBomba,omitempty","string",false],["NTanque","http://www.portalfiscal.inf.br/nfe nTanque","string",false],["VEncIni","http://www.portalfiscal.inf.br/nfe vEncIni","TDec1203",false],["VEncFin","http://www.portalfiscal.inf.br/nfe vEncFin","TDec1203",false]],"TNFeInfNFeDetProdCombOrigComb":[["IndImport","http://www.portalfiscal.inf.br/nfe indImport","string",false],["CUFOrig","http://www.portalfiscal.inf.br/nfe cUFOrig","TCodUFIBGE",false],["POrig","http://www.portalfiscal.inf.br/nfe pOrig","TDec03v00a04Max100Opc",false]],"TNFeInfNFeDetProdDI":[["NDI","http://www.portalfiscal.inf.br/nfe nDI","string",false],["DDI","http://www.portalfiscal.inf.br/nfe dDI","TData",false],["XLocDesemb","http://www.portalfiscal.inf.br/nfe xLocDesemb","string",false],["UFDesemb","http://www.portalfiscal.inf.br/nfe UFDesemb","TUFEmi",false],["DDesemb","http://www.portalfiscal.inf.br/nfe dDesemb","TData",false],["TpViaTransp","http://www.portalfiscal.inf.br/nfe tpViaTransp","string",false],["VAFRMM","http://www.portalfiscal.inf.br/nfe vAFRMM,omitempty","TDec1302",false],["TpIntermedio","http://www.portalfiscal.inf.br/nfe tpIntermedio","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfe CPF,omitempty","TCPF",false],["UFTerceiro","http://www.portalfiscal.inf.br/nfe UFTerceiro,omitempty","TUFEmi",false],["CExportador","http://www.portalfiscal.inf.br/nfe cExportador","string",false],["Adi","http://www.portalfiscal.inf.br/nfe adi,omitempty","TNFeInfNFeDetProdDIAdi",true]],"TNFeInfNFeDetProdDIAdi":[["NAdicao","http://www.portalfiscal.inf.br/nfe nAdicao,omitempty","string",false],["NSeqAdic","http://www.portalfiscal.inf.br/nfe nSeqAdic","string",false],["CFabricante","http://www.portalfiscal.inf.br/nfe cFabricante","string",false],["VDescDI","http://www.portalfiscal.inf.br/nfe vDescDI,omitempty","TDec1302Opc",false],["NDraw","http://www.portalfiscal.inf.br/nfe nDraw,omitempty","string",false]],"TNFeInfNFeDetProdDetExport":[["NDraw","http://www.portalfiscal.inf.br/nfe nDraw,omitempty","string",false],["ExportInd","http://www.portalfiscal.inf.br/nfe exportInd,omitempty","TNFeInfNFeDetProdDetExportExportInd",false]],"TNFeInfNFeDetProdDetExportExportInd":[["NRE","http://www.portalfiscal.inf.br/nfe nRE","string",false],["ChNFe","http://www.portalfiscal.inf.br/nfe chNFe","TChNFe",false],["QExport","http://www.portalfiscal.inf.br/nfe qExport","TDec1104v",false]],"TNFeInfNFeDetProdGCred":[["CCredPresumido","http://www.portalfiscal.inf.br/nfe cCredPresumido","string",false],["PCredPresumido","http://www.portalfiscal.inf.br/nfe pCredPresumido","TDec0302a04",false],["VCredPresumido","http://www.portalfiscal.inf.br/nfe vCredPresumido","TDec1302",false]],"TNFeInfNFeDetProdInfProdEmb":[["XEmb","http://www.portalfiscal.inf.br/nfe xEmb","string",false],["QVolEmb","http://www.portalfiscal.inf.br/nfe qVolEmb","TDec0803v",false],["UEmb","http://www.portalfiscal.inf.br/nfe uEmb","string",false]],"TNFeInfNFeDetProdInfProdNFF":[["CProdFisco","http://www.portalfiscal.inf.br/nfe cProdFisco","string",false],["COperNFF","http://www.portalfiscal.inf.br/nfe cOperNFF","string",false]],"TNFeInfNFeDetProdMed":[["CProdANVISA","http://www.portalfiscal.inf.br/nfe cProdANVISA","string",false],["XMotivoIsencao","http://www.portalfiscal.inf.br/nfe xMotivoIsencao,omitempty","string",false],["VPMC","http://www.portalfiscal.inf.br/nfe vPMC","TDec1302",false]],"TNFeInfNFeDetProdRastro":[["NLote","http://www.portalfiscal.inf.br/nfe nLote","string",false],["QLote","http://www.portalfiscal.inf.br/nfe qLote","TDec0803v",false],["DFab","http://www.portalfiscal.inf.br/nfe dFab","TData",false],["DVal","http://www.portalfiscal.inf.br/nfe dVal","TData",false],["CAgreg","http://www.portalfiscal.inf.br/nfe cAgreg,omitempty","string",false]],"TNFeInfNFeDetProdVeicProd":[["TpOp","http://www.portalfiscal.inf.br/nfe tpOp","string",false],["Chassi","http://www.portalfiscal.inf.br/nfe chassi","string",false],["CCor","http://www.portalfiscal.inf.br/nfe cCor","string",false],["XCor","http://www.portalfiscal.inf.br/nfe xCor","string",false],["Pot","http://www.portalfiscal.inf.br/nfe pot","string",false],["Cilin","http://www.portalfiscal.inf.br/nfe cilin","string",false],["PesoL","http://www.portalfiscal.inf.br/nfe pesoL","string",false],["PesoB","http://www.portalfiscal.inf.br/nfe pesoB","string",false],["NSerie","http://www.portalfiscal.inf.br/nfe nSerie","string",false],["TpComb","http://www.portalfiscal.inf.br/nfe tpComb","string",false],["NMotor","http://www.portalfiscal.inf.br/nfe nMotor","string",false],["CMT","http://www.portalfiscal.inf.br/nfe CMT","string",false],["Dist","http://www.portalfiscal.inf.br/nfe dist","string",false],["AnoMod","http://www.portalfiscal.inf.br/nfe anoMod","string",false],["AnoFab","http://www.portalfiscal.inf.br/nfe anoFab","string",false],["TpPint","http://www.portalfiscal.inf.br/nfe tpPint","string",false],["TpVeic","http://www.portalfiscal.inf.br/nfe tpVeic","string",false],["EspVeic","http://www.portalfiscal.inf.br/nfe espVeic","string",false],["VIN","http://www.portalfiscal.inf.br/nfe VIN","string",false],["CondVeic","http://www.portalfiscal.inf.br/nfe condVeic","string",false],["CMod","http://www.portalfiscal.inf.br/nfe cMod","string",false],["CCorDENATRAN","http://www.portalfiscal.inf.br/nfe cCorDENATRAN","string",false],["Lota","http://www.portalfiscal.inf.br/nfe lota","string",false],["TpRest","http://www.portalfiscal.inf.br/nfe tpRest","string",false]],"TNFeInfNFeEmit":[["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfe CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfe xNome","string",false],["XFant","http://www.portalfiscal.inf.br/nfe xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/nfe enderEmit","TEnderEmi",false],["IE","http://www.portalfiscal.inf.br/nfe IE,omitempty","TIe",false],["IEST","http://www.portalfiscal.inf.br/nfe IEST,omitempty","TIeST",false],["IM","http://www.portalfiscal.inf.br/nfe IM,omitempty","string",false],["CNAE","http://www.portalfiscal.inf.br/nfe CNAE,omitempty","string",false],["CRT","http://www.portalfiscal.inf.br/nfe CRT","string",false],["TpRegimeIBSCBS","http://www.portalfiscal.inf.br/nfe tpRegimeIBSCBS,omitempty","string",false],["ISUFEmit","http://www.portalfiscal.inf.br/nfe ISUFEmit,omitempty","string",false]],"TNFeInfNFeExporta":[["UFSaidaPais","http://www.portalfiscal.inf.br/nfe UFSaidaPais","TUFEmi",false],["XLocExporta","http://www.portalfiscal.inf.br/nfe xLocExporta","string",false],["XLocDespacho","http://www.portalfiscal.inf.br/nfe xLocDespacho,omitempty","string",false]],"TNFeInfNFeIde":[["CUF","http://www.portalfiscal.inf.br/nfe cUF","TCodUFIBGE",false],["CNF","http://www.portalfiscal.inf.br/nfe cNF","string",false],["NatOp","http://www.portalfiscal.inf.br/nfe natOp","string",false],["Mod","http://www.portalfiscal.inf.br/nfe mod","TMod",false],["Serie","http://www.portalfiscal.inf.br/nfe serie","TSerie",false],["NNF","http://www.portalfiscal.inf.br/nfe nNF","TNF",false],["DhEmi","http://www.portalfiscal.inf.br/nfe dhEmi","TDateTimeUTC",false],["DhSaiEnt","http://www.portalfiscal.inf.br/nfe dhSaiEnt,omitempty","TDateTimeUTC",false],["DPrevEntrega","http://www.portalfiscal.inf.br/nfe dPrevEntrega,omitempty","TData",false],["TpNF","http://www.portalfiscal.inf.br/nfe tpNF","string",false],["IDDest","http://www.portalfiscal.inf.br/nfe idDest","string",false],["CMunFG","http://www.portalfiscal.inf.br/nfe cMunFG","TCodMunIBGE",false],["CMunFGIBS","http://www.portalfiscal.inf.br/nfe cMunFGIBS,omitempty","TCodMunIBGE",false],["TpImp","http://www.portalfiscal.inf.br/nfe tpImp","string",false],["TpEmis","http://www.portalfiscal.inf.br/nfe tpEmis","string",false],["CDV","http://www.portalfiscal.inf.br/nfe cDV","string",false],["TpAmb","http://www.portalfiscal.inf.br/nfe tpAmb","TAmb",false],["FinNFe","http://www.portalfiscal.inf.br/nfe finNFe","TFinNFe",false],["TpNFDebito","http://www.portalfiscal.inf.br/nfe tpNFDebito,omitempty","TTpNFDebito",false],["TpNFCredito","http://www.portalfiscal.inf.br/nfe tpNFCredito,omitempty","TTpNFCredito",false],["IndFinal","http://www.portalfiscal.inf.br/nfe indFinal","string",false],["IndPres","http://www.portalfiscal.inf.br/nfe indPres","string",false],["IndIntermed","http://www.portalfiscal.inf.br/nfe indIntermed,omitempty","string",false],["CIndOp","http://www.portalfiscal.inf.br/nfe cIndOp,omitempty","string",false],["ProcEmi","http://www.portalfiscal.inf.br/nfe procEmi","TProcEmi",false],["VerProc","http://www.portalfiscal.inf.br/nfe verProc","string",false],["DhCont","http://www.portalfiscal.inf.br/nfe dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/nfe xJust,omitempty","string",false],["NFref","http://www.portalfiscal.inf.br/nfe NFref,omitempty","TNFeInfNFeIdeNFref",true],["GCompraGov","http://www.portalfiscal.inf.br/nfe gCompraGov,omitempty","TCompraGov",false],["GPagAntecipado","http://www.portalfiscal.inf.br/nfe gPagAntecipado,omitempty","TNFeInfNFeIdeGPagAntecipado",false]],"TNFeInfNFeIdeGPagAntecipado":[["RefNFe","http://www.portalfiscal.inf.br/nfe refNFe,omitempty","TChNFe",true]],"TNFeInfNFeIdeNFref":[["RefNFe","http://www.portalfiscal.inf.br/nfe refNFe,omitempty","TChNFe",false],["RefNFeSig","http://www.portalfiscal.inf.br/nfe refNFeSig,omitempty","TChNFe",false],["RefNF","http://www.portalfiscal.inf.br/nfe refNF,omitempty","TNFeInfNFeIdeNFrefRefNF",false],["RefNFP","http://www.portalfiscal.inf.br/nfe refNFP,omitempty","TNFeInfNFeIdeNFrefRefNFP",false],["RefCTe","http://www.portalfiscal.inf.br/nfe refCTe,omitempty","TChNFe",false],["RefECF","http://www.portalfiscal.inf.br/nfe refECF,omitempty","TNFeInfNFeIdeNFrefRefECF",false]],"TNFeInfNFeIdeNFrefRefECF":[["Mod","http://www.portalfiscal.inf.br/nfe mod","string",false],["NECF","http://www.portalfiscal.inf.br/nfe nECF","string",false],["NCOO","http://www.portalfiscal.inf.br/nfe nCOO","string",false]],"TNFeInfNFeIdeNFrefRefNF":[["CUF","http://www.portalfiscal.inf.br/nfe cUF","TCodUFIBGE",false],["AAMM","http://www.portalfiscal.inf.br/nfe AAMM","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ","TCNPJ",false],["Mod","http://www.portalfiscal.inf.br/nfe mod","string",false],["Serie","http://www.portalfiscal.inf.br/nfe serie","TSerie",false],["NNF","http://www.portalfiscal.inf.br/nfe nNF","TNF",false]],"TNFeInfNFeIdeNFrefRefNFP":[["CUF","http://www.portalfiscal.inf.br/nfe cUF","TCodUFIBGE",false],["AAMM","http://www.portalfiscal.inf.br/nfe AAMM","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfe CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/nfe IE","TIeDest",false],["Mod","http://www.portalfiscal.inf.br/nfe mod","string",false],["Serie","http://www.portalfiscal.inf.br/nfe serie","TSerie",false],["NNF","http://www.portalfiscal.inf.br/nfe nNF","TNF",false]],"TNFeInfNFeInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/nfe infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/nfe infCpl,omitempty","string",false],["ObsCont","http://www.portalfiscal.inf.br/nfe obsCont,omitempty","TNFeInfNFeInfAdicObsCont",true],["ObsFisco","http://www.portalfiscal.inf.br/nfe obsFisco,omitempty","TNFeInfNFeInfAdicObsFisco",true],["ProcRef","http://www.portalfiscal.inf.br/nfe procRef,omitempty","TNFeInfNFeInfAdicProcRef",true]],"TNFeInfNFeInfAdicObsCont":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/nfe xTexto","string",false]],"TNFeInfNFeInfAdicObsFisco":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/nfe xTexto","string",false]],"TNFeInfNFeInfAdicProcRef":[["NProc","http://www.portalfiscal.inf.br/nfe nProc","string",false],["IndProc","http://www.portalfiscal.inf.br/nfe indProc","string",false],["TpAto","http://www.portalfiscal.inf.br/nfe tpAto,omitempty","string",false]],"TNFeInfNFeInfIntermed":[["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ","TCNPJ",false],["IDCadIntTran","http://www.portalfiscal.inf.br/nfe idCadIntTran","string",false]],"TNFeInfNFeInfPAA":[["CNPJPAA","http://www.portalfiscal.inf.br/nfe CNPJPAA","TCNPJ",false],["PAASignature","http://www.portalfiscal.inf.br/nfe PAASignature","TNFeInfNFeInfPAAPAASignature",false]],"TNFeInfNFeInfPAAPAASignature":[["SignatureValue","http://www.portalfiscal.inf.br/nfe SignatureValue","Base64Binary",false],["RSAKeyValue","http://www.portalfiscal.inf.br/nfe RSAKeyValue","TRSAKeyValueType",false]],"TNFeInfNFeInfSolicNFF":[["XSolic","http://www.portalfiscal.inf.br/nfe xSolic","string",false]],"TNFeInfNFePag":[["DetPag","http://www.portalfiscal.inf.br/nfe detPag,omitempty","TNFeInfNFePagDetPag",true],["VTroco","http://www.portalfiscal.inf.br/nfe vTroco,omitempty","TDec1302",false]],"TNFeInfNFePagDetPag":[["IndPag","http://www.portalfiscal.inf.br/nfe indPag,omitempty","string",false],["TPag","http://www.portalfiscal.inf.br/nfe tPag","string",false],["XPag","http://www.portalfiscal.inf.br/nfe xPag,omitempty","string",false],["VPag","http://www.portalfiscal.inf.br/nfe vPag","TDec1302",false],["DPag","http://www.portalfiscal.inf.br/nfe dPag,omitempty","TData",false],["CNPJPag","http://www.portalfiscal.inf.br/nfe CNPJPag,omitempty","TCNPJ",false],["UFPag","http://www.portalfiscal.inf.br/nfe UFPag,omitempty","TUFEmi",false],["Card","http://www.portalfiscal.inf.br/nfe card,omitempty","TNFeInfNFePagDetPagCard",false]],"TNFeInfNFePagDetPagCard":[["TpIntegra","http://www.portalfiscal.inf.br/nfe tpIntegra","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ,omitempty","TCNPJ",false],["TBand","http://www.portalfiscal.inf.br/nfe tBand,omitempty","string",false],["CAut","http://www.portalfiscal.inf.br/nfe cAut,omitempty","string",false],["CNPJReceb","http://www.portalfiscal.inf.br/nfe CNPJReceb,omitempty","TCNPJ",false],["IDTermPag","http://www.portalfiscal.inf.br/nfe idTermPag,omitempty","string",false]],"TNFeInfNFeSupl":[["QRCode","http://www.portalfiscal.inf.br/nfe qrCode","string",false],["URLChave","http://www.portalfiscal.inf.br/nfe urlChave","string",false]],"TNFeInfNFeTotal":[["VProdLiqTot","http://www.portalfiscal.inf.br/nfe vProdLiqTot,omitempty","TDec1302",false],["ICMSTot","http://www.portalfiscal.inf.br/nfe ICMSTot","TNFeInfNFeTotalICMSTot",false],["ISSQNtot","http://www.portalfiscal.inf.br/nfe ISSQNtot,omitempty","TNFeInfNFeTotalISSQNtot",false],["RetTrib","http://www.portalfiscal.inf.br/nfe retTrib,omitempty","TNFeInfNFeTotalRetTrib",false],["ISTot","http://www.portalfiscal.inf.br/nfe ISTot,omitempty","TISTot",false],["IBSCBSTot","http://www.portalfiscal.inf.br/nfe IBSCBSTot,omitempty","TIBSCBSMonoTot",false],["VNFTot","http://www.portalfiscal.inf.br/nfe vNFTot,omitempty","TDec1302",false]],"TNFeInfNFeTotalICMSTot":[["VBC","http://www.portalfiscal.inf.br/nfe vBC","TDec1302",false],["VICMS","http://www.portalfiscal.inf.br/nfe vICMS","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nfe vICMSDeson","TDec1302",false],["VFCPUFDest","http://www.portalfiscal.inf.br/nfe vFCPUFDest,omitempty","TDec1302",false],["VICMSUFDest","http://www.portalfiscal.inf.br/nfe vICMSUFDest,omitempty","TDec1302",false],["VICMSUFRemet","http://www.portalfiscal.inf.br/nfe vICMSUFRemet,omitempty","TDec1302",false],["VFCP","http://www.portalfiscal.inf.br/nfe vFCP","TDec1302",false],["VBCST","http://www.portalfiscal.inf.br/nfe vBCST","TDec1302",false],["VST","http://www.portalfiscal.inf.br/nfe vST","TDec1302",false],["VFCPST","http://www.portalfiscal.inf.br/nfe vFCPST","TDec1302",false],["VFCPSTRet","http://www.portalfiscal.inf.br/nfe vFCPSTRet","TDec1302",false],["QBCMono","http://www.portalfiscal.inf.br/nfe qBCMono,omitempty","TDec1302",false],["VICMSMono","http://www.portalfiscal.inf.br/nfe vICMSMono,omitempty","TDec1302",false],["QBCMonoReten","http://www.portalfiscal.inf.br/nfe qBCMonoReten,omitempty","TDec1302",false],["VICMSMonoReten","http://www.portalfiscal.inf.br/nfe vICMSMonoReten,omitempty","TDec1302",false],["QBCMonoRet","http://www.portalfiscal.inf.br/nfe qBCMonoRet,omitempty","TDec1302",false],["VICMSMonoRet","http://www.portalfiscal.inf.br/nfe vICMSMonoRet,omitempty","TDec1302",false],["VProd","http://www.portalfiscal.inf.br/nfe vProd","TDec1302",false],["VFrete","http://www.portalfiscal.inf.br/nfe vFrete","TDec1302",false],["VSeg","http://www.portalfiscal.inf.br/nfe vSeg","TDec1302",false],["VDesc","http://www.portalfiscal.inf.br/nfe vDesc","TDec1302",false],["VII","http://www.portalfiscal.inf.br/nfe vII","TDec1302",false],["VIPI","http://www.portalfiscal.inf.br/nfe vIPI","TDec1302",false],["VIPIDevol","http://www.portalfiscal.inf.br/nfe vIPIDevol","TDec1302",false],["VPIS","http://www.portalfiscal.inf.br/nfe vPIS","TDec1302",false],["VCOFINS","http://www.portalfiscal.inf.br/nfe vCOFINS","TDec1302",false],["VOutro","http://www.portalfiscal.inf.br/nfe vOutro","TDec1302",false],["VNF","http://www.portalfiscal.inf.br/nfe vNF","TDec1302",false],["VTotTrib","http://www.portalfiscal.inf.br/nfe vTotTrib,omitempty","TDec1302",false]],"TNFeInfNFeTotalISSQNtot":[["VServ","http://www.portalfiscal.inf.br/nfe vServ,omitempty","TDec1302Opc",false],["VBC","http://www.portalfiscal.inf.br/nfe vBC,omitempty","TDec1302Opc",false],["VISS","http://www.portalfiscal.inf.br/nfe vISS,omitempty","TDec1302Opc",false],["VPIS","http://www.portalfiscal.inf.br/nfe vPIS,omitempty","TDec1302Opc",false],["VCOFINS","http://www.portalfiscal.inf.br/nfe vCOFINS,omitempty","TDec1302Opc",false],["DCompet","http://www.portalfiscal.inf.br/nfe dCompet","TData",false],["VDeducao","http://www.portalfiscal.inf.br/nfe vDeducao,omitempty","TDec1302Opc",false],["VOutro","http://www.portalfiscal.inf.br/nfe vOutro,omitempty","TDec1302Opc",false],["VDescIncond","http://www.portalfiscal.inf.br/nfe vDescIncond,omitempty","TDec1302Opc",false],["VDescCond","http://www.portalfiscal.inf.br/nfe vDescCond,omitempty","TDec1302Opc",false],["VISSRet","http://www.portalfiscal.inf.br/nfe vISSRet,omitempty","TDec1302Opc",false],["CRegTrib","http://www.portalfiscal.inf.br/nfe cRegTrib,omitempty","string",false]],"TNFeInfNFeTotalRetTrib":[["VRetPIS","http://www.portalfiscal.inf.br/nfe vRetPIS,omitempty","TDec1302Opc",false],["VRetCOFINS","http://www.portalfiscal.inf.br/nfe vRetCOFINS,omitempty","TDec1302Opc",false],["VRetCSLL","http://www.portalfiscal.inf.br/nfe vRetCSLL,omitempty","TDec1302Opc",false],["VBCIRRF","http://www.portalfiscal.inf.br/nfe vBCIRRF,omitempty","TDec1302Opc",false],["VIRRF","http://www.portalfiscal.inf.br/nfe vIRRF,omitempty","TDec1302Opc",false],["VBCRetPrev","http://www.portalfiscal.inf.br/nfe vBCRetPrev,omitempty","TDec1302Opc",false],["VRetPrev","http://www.portalfiscal.inf.br/nfe vRetPrev,omitempty","TDec1302Opc",false]],"TNFeInfNFeTransp":[["ModFrete","http://www.portalfiscal.inf.br/nfe modFrete","string",false],["Transporta","http://www.portalfiscal.inf.br/nfe transporta,omitempty","TNFeInfNFeTranspTransporta",false],["RetTransp","http://www.portalfiscal.inf.br/nfe retTransp,omitempty","TNFeInfNFeTranspRetTransp",false],["VeicTransp","http://www.portalfiscal.inf.br/nfe veicTransp,omitempty","TVeiculo",false],["Reboque","http://www.portalfiscal.inf.br/nfe reboque,omitempty","TVeiculo",true],["Vagao","http://www.portalfiscal.inf.br/nfe vagao,omitempty","string",false],["Balsa","http://www.portalfiscal.inf.br/nfe balsa,omitempty","string",false],["Vol","http://www.portalfiscal.inf.br/nfe vol,omitempty","TNFeInfNFeTranspVol",true]],"TNFeInfNFeTranspRetTransp":[["VServ","http://www.portalfiscal.inf.br/nfe vServ","TDec1302",false],["VBCRet","http://www.portalfiscal.inf.br/nfe vBCRet","TDec1302",false],["PICMSRet","http://www.portalfiscal.inf.br/nfe pICMSRet","TDec0302a04",false],["VICMSRet","http://www.portalfiscal.inf.br/nfe vICMSRet","TDec1302",false],["CFOP","http://www.portalfiscal.inf.br/nfe CFOP","string",false],["CMunFG","http://www.portalfiscal.inf.br/nfe cMunFG","TCodMunIBGE",false]],"TNFeInfNFeTranspTransporta":[["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfe CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfe xNome,omitempty","string",false],["IE","http://www.portalfiscal.inf.br/nfe IE,omitempty","TIeDest",false],["XEnder","http://www.portalfiscal.inf.br/nfe xEnder,omitempty","string",false],["XMun","http://www.portalfiscal.inf.br/nfe xMun,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/nfe UF,omitempty","TUF",false]],"TNFeInfNFeTranspVol":[["QVol","http://www.portalfiscal.inf.br/nfe qVol,omitempty","string",false],["Esp","http://www.portalfiscal.inf.br/nfe esp,omitempty","string",false],["Marca","http://www.portalfiscal.inf.br/nfe marca,omitempty","string",false],["NVol","http://www.portalfiscal.inf.br/nfe nVol,omitempty","string",false],["PesoL","http://www.portalfiscal.inf.br/nfe pesoL,omitempty","TDec1203",false],["PesoB","http://www.portalfiscal.inf.br/nfe pesoB,omitempty","TDec1203",false],["Lacres","http://www.portalfiscal.inf.br/nfe lacres,omitempty","TNFeInfNFeTranspVolLacres",true]],"TNFeInfNFeTranspVolLacres":[["NLacre","http://www.portalfiscal.inf.br/nfe nLacre","string",false]],"TNFeProc":[["Versao","versao,attr","TVerNFe",false],["NFe","http://www.portalfiscal.inf.br/nfe NFe","TNFe",false],["ProtNFe","http://www.portalfiscal.inf.br/nfe protNFe","TProtNFe",false]],"TPagRef":[["RefDFe","http://www.portalfiscal.inf.br/nfe refDFe,omitempty","TChDFeRTC",true]],"TPgtoVinc":[["GPgto","http://www.portalfiscal.inf.br/nfe gPgto,omitempty","TPgtoVincGPgto",true]],"TPgtoVincGPgto":[["NPag","nPag,attr","string",false],["IDTransacao","idTransacao,attr","string",false],["TpMeioPgto","http://www.portalfiscal.inf.br/nfe tpMeioPgto","string",false],["CNPJReceb","http://www.portalfiscal.inf.br/nfe CNPJReceb","TCNPJRTC",false],["CNPJBasePSP","http://www.portalfiscal.inf.br/nfe CNPJBasePSP","TCNPJBaseRTC",false]],"TProtNFe":[["Versao","versao,attr","TVerNFe",false],["InfProt","http://www.portalfiscal.inf.br/nfe infProt","TProtNFeInfProt",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtNFeInfProt":[["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/nfe Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/nfe Exponent","Base64Binary",false]],"TRed":[["PRedAliq","http://www.portalfiscal.inf.br/nfe pRedAliq","TDec030204RTC",false],["PAliqEfet","http://www.portalfiscal.inf.br/nfe pAliqEfet","TDec030204RTC",false]],"TRetConsReciNFe":[["Versao","versao,attr","TVerNFe",false],["TpAmb","http://www.portalfiscal.inf.br/nfe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nfe verAplic","TVerAplic",false],["NRec","http://www.portalfiscal.inf.br/nfe nRec","TRec",false],["CStat","http://www.portalfiscal.inf.br/nfe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/nfe xMotivo","TMotivo",false],["CUF","http://www.portalfiscal.inf.br/nfe cUF","TCodUFIBGE",false],["DhRecbto","http://www.portalfiscal.inf.br/nfe dhRecbto","TDateTimeUTC",false],["CMsg","http://www.portalfiscal.inf.br/nfe cMsg,omitempty","string",false],["XMsg","http://www.portalfiscal.inf.br/nfe xMsg,omitempty","string",false],["ProtNFe","http://www.portalfiscal.inf.br/nfe protNFe,omitempty","TProtNFe",true]],"TRetEnviNFe":[["Versao","versao,attr","TVerNFe",false],["TpAmb","http://www.portalfiscal.inf.br/nfe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nfe verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/nfe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/nfe xMotivo","TMotivo",false],["CUF","http://www.portalfiscal.inf.br/nfe cUF","TCodUFIBGE",false],["DhRecbto","http://www.portalfiscal.inf.br/nfe dhRecbto","TDateTimeUTC",false],["InfRec","http://www.portalfiscal.inf.br/nfe infRec,omitempty","TRetEnviNFeInfRec",false],["ProtNFe","http://www.portalfiscal.inf.br/nfe protNFe,omitempty","TProtNFe",false]],"TRetEnviNFeInfRec":[["NRec","http://www.portalfiscal.inf.br/nfe nRec","TRec",false],["TMed","http://www.portalfiscal.inf.br/nfe tMed","TMed",false]],"TTransfCred":[["VIBS","http://www.portalfiscal.inf.br/nfe vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfe vCBS","TDec1302RTC",false]],"TTribBPe":[["CST","http://www.portalfiscal.inf.br/nfe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty","TEstornoCred",false]],"TTribCTe":[["CST","http://www.portalfiscal.inf.br/nfe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty","TEstornoCred",false]],"TTribCompraGov":[["PAliqIBSUF","http://www.portalfiscal.inf.br/nfe pAliqIBSUF","TDec030204RTC",false],["VTribIBSUF","http://www.portalfiscal.inf.br/nfe vTribIBSUF","TDec1302RTC",false],["PAliqIBSMun","http://www.portalfiscal.inf.br/nfe pAliqIBSMun","TDec030204RTC",false],["VTribIBSMun","http://www.portalfiscal.inf.br/nfe vTribIBSMun","TDec1302RTC",false],["PAliqCBS","http://www.portalfiscal.inf.br/nfe pAliqCBS","TDec030204RTC",false],["VTribCBS","http://www.portalfiscal.inf.br/nfe vTribCBS","TDec1302RTC",false]],"TTribNF3e":[["CST","http://www.portalfiscal.inf.br/nfe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFAg":[["CST","http://www.portalfiscal.inf.br/nfe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFCe":[["CST","http://www.portalfiscal.inf.br/nfe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty","TCIBSNFe",false],["GTribSN","http://www.portalfiscal.inf.br/nfe gTribSN,omitempty","TTribSN",false]],"TTribNFCom":[["CST","http://www.portalfiscal.inf.br/nfe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFGas":[["CST","http://www.portalfiscal.inf.br/nfe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFe":[["CST","http://www.portalfiscal.inf.br/nfe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/nfe gIBSCBSMono,omitempty","TMonofasia",false],["GTransfCred","http://www.portalfiscal.inf.br/nfe gTransfCred,omitempty","TTransfCred",false],["GAjusteCompet","http://www.portalfiscal.inf.br/nfe gAjusteCompet,omitempty","TAjusteCompet",false],["GTribSN","http://www.portalfiscal.inf.br/nfe gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty","TEstornoCred",false],["GCredPresOper","http://www.portalfiscal.inf.br/nfe gCredPresOper,omitempty","TCredPresOper",false],["GCredPresIBSZFM","http://www.portalfiscal.inf.br/nfe gCredPresIBSZFM,omitempty","TCredPresIBSZFM",false]],"TTribRegular":[["CSTReg","http://www.portalfiscal.inf.br/nfe CSTReg","TCST",false],["CClassTribReg","http://www.portalfiscal.inf.br/nfe cClassTribReg","TcClassTrib",false],["PAliqEfetRegIBSUF","http://www.portalfiscal.inf.br/nfe pAliqEfetRegIBSUF","TDec030204RTC",false],["VTribRegIBSUF","http://www.portalfiscal.inf.br/nfe vTribRegIBSUF","TDec1302RTC",false],["PAliqEfetRegIBSMun","http://www.portalfiscal.inf.br/nfe pAliqEfetRegIBSMun","TDec030204RTC",false],["VTribRegIBSMun","http://www.portalfiscal.inf.br/nfe vTribRegIBSMun","TDec1302RTC",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfe pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfe vTribRegCBS","TDec1302RTC",false]],"TTribSN":[["GIBSSN","http://www.portalfiscal.inf.br/nfe gIBSSN,omitempty","TTribSNGIBSSN",false],["GCBSSN","http://www.portalfiscal.inf.br/nfe gCBSSN","TTribSNGCBSSN",false]],"TTribSNGCBSSN":[["PCBSSN","http://www.portalfiscal.inf.br/nfe pCBSSN","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/nfe vCBSSN","TDec1302RTC",false]],"TTribSNGIBSSN":[["PIBSSN","http://www.portalfiscal.inf.br/nfe pIBSSN","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/nfe vIBSSN","TDec1302RTC",false]],"TVeiculo":[["Placa","http://www.portalfiscal.inf.br/nfe placa","string",false],["UF","http://www.portalfiscal.inf.br/nfe UF,omitempty","TUF",false],["RNTC","http://www.portalfiscal.inf.br/nfe RNTC,omitempty","string",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]}"##;
