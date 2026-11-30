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
pub struct TANEELGHistFatGGrandFat {
    pub CompetFat: TCompet,
    pub VFat: TDec13021304,
    pub UMed: TUMed,
    pub QtdDias: std::string::String,
}
impl crate::XmlValue for TANEELGHistFatGGrandFat {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CompetFat: crate::XmlValue::read_value(&_value["CompetFat"])?,
            VFat: crate::XmlValue::read_value(&_value["VFat"])?,
            UMed: crate::XmlValue::read_value(&_value["UMed"])?,
            QtdDias: crate::XmlValue::read_value(&_value["QtdDias"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CompetFat".to_owned(), crate::XmlValue::write_value(&self.CompetFat));
        fields.insert("VFat".to_owned(), crate::XmlValue::write_value(&self.VFat));
        fields.insert("UMed".to_owned(), crate::XmlValue::write_value(&self.UMed));
        fields.insert("QtdDias".to_owned(), crate::XmlValue::write_value(&self.QtdDias));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TANEELGHistFat {
    pub XGrandFat: std::string::String,
    pub GGrandFat: std::vec::Vec<TANEELGHistFatGGrandFat>,
}
impl crate::XmlValue for TANEELGHistFat {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XGrandFat: crate::XmlValue::read_value(&_value["XGrandFat"])?,
            GGrandFat: crate::XmlValue::read_value(&_value["GGrandFat"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XGrandFat".to_owned(), crate::XmlValue::write_value(&self.XGrandFat));
        fields.insert("GGrandFat".to_owned(), crate::XmlValue::write_value(&self.GGrandFat));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TANEEL {
    pub GHistFat: std::vec::Vec<TANEELGHistFat>,
}
impl crate::XmlValue for TANEEL {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GHistFat: crate::XmlValue::read_value(&_value["GHistFat"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GHistFat".to_owned(), crate::XmlValue::write_value(&self.GHistFat));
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
pub type TAjusteNF3eAnt = std::string::String;
pub type TAjusteNF3eAntV2 = std::string::String;
pub type TAmb = std::string::String;
pub type TAtoANEEL = std::string::String;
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
pub type TFase = std::string::String;
pub type TFinNF3e = std::string::String;
pub type TFonteEnergia = std::string::String;
pub type TGrContrat = std::string::String;
pub type TGrMed = std::string::String;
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
pub struct TImpICMS10 {
    pub CST: std::string::String,
    pub VBCST: TDec1302,
    pub PICMSST: TDec0302,
    pub VICMSST: TDec1302,
    pub PFCPST: std::option::Option<std::boxed::Box<TDec0302a04Opc>>,
    pub VFCPST: std::option::Option<std::boxed::Box<TDec1302>>,
}
impl crate::XmlValue for TImpICMS10 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            VBCST: crate::XmlValue::read_value(&_value["VBCST"])?,
            PICMSST: crate::XmlValue::read_value(&_value["PICMSST"])?,
            VICMSST: crate::XmlValue::read_value(&_value["VICMSST"])?,
            PFCPST: crate::XmlValue::read_value(&_value["PFCPST"])?,
            VFCPST: crate::XmlValue::read_value(&_value["VFCPST"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("VBCST".to_owned(), crate::XmlValue::write_value(&self.VBCST));
        fields.insert("PICMSST".to_owned(), crate::XmlValue::write_value(&self.PICMSST));
        fields.insert("VICMSST".to_owned(), crate::XmlValue::write_value(&self.VICMSST));
        fields.insert("PFCPST".to_owned(), crate::XmlValue::write_value(&self.PFCPST));
        fields.insert("VFCPST".to_owned(), crate::XmlValue::write_value(&self.VFCPST));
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
pub struct TImpICMS60 {
    pub CST: std::string::String,
    pub VBCSTRet: std::option::Option<std::boxed::Box<TDec1302>>,
    pub PICMSSTRet: std::option::Option<std::boxed::Box<TDec0302a04Opc>>,
    pub VICMSSubstituto: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VICMSSTRet: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VBCFCPSTRet: std::option::Option<std::boxed::Box<TDec1302>>,
    pub PFCPSTRet: std::option::Option<std::boxed::Box<TDec0302a04Opc>>,
    pub VFCPSTRet: std::option::Option<std::boxed::Box<TDec1302>>,
    pub PRedBCEfet: std::option::Option<std::boxed::Box<TDec0302a04Opc>>,
    pub VBCEfet: std::option::Option<std::boxed::Box<TDec1302>>,
    pub PICMSEfet: std::option::Option<std::boxed::Box<TDec0302a04Opc>>,
    pub VICMSEfet: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VICMSDeson: std::option::Option<std::boxed::Box<TDec1302>>,
    pub CBenef: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TImpICMS60 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            VBCSTRet: crate::XmlValue::read_value(&_value["VBCSTRet"])?,
            PICMSSTRet: crate::XmlValue::read_value(&_value["PICMSSTRet"])?,
            VICMSSubstituto: crate::XmlValue::read_value(&_value["VICMSSubstituto"])?,
            VICMSSTRet: crate::XmlValue::read_value(&_value["VICMSSTRet"])?,
            VBCFCPSTRet: crate::XmlValue::read_value(&_value["VBCFCPSTRet"])?,
            PFCPSTRet: crate::XmlValue::read_value(&_value["PFCPSTRet"])?,
            VFCPSTRet: crate::XmlValue::read_value(&_value["VFCPSTRet"])?,
            PRedBCEfet: crate::XmlValue::read_value(&_value["PRedBCEfet"])?,
            VBCEfet: crate::XmlValue::read_value(&_value["VBCEfet"])?,
            PICMSEfet: crate::XmlValue::read_value(&_value["PICMSEfet"])?,
            VICMSEfet: crate::XmlValue::read_value(&_value["VICMSEfet"])?,
            VICMSDeson: crate::XmlValue::read_value(&_value["VICMSDeson"])?,
            CBenef: crate::XmlValue::read_value(&_value["CBenef"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("VBCSTRet".to_owned(), crate::XmlValue::write_value(&self.VBCSTRet));
        fields.insert("PICMSSTRet".to_owned(), crate::XmlValue::write_value(&self.PICMSSTRet));
        fields.insert("VICMSSubstituto".to_owned(), crate::XmlValue::write_value(&self.VICMSSubstituto));
        fields.insert("VICMSSTRet".to_owned(), crate::XmlValue::write_value(&self.VICMSSTRet));
        fields.insert("VBCFCPSTRet".to_owned(), crate::XmlValue::write_value(&self.VBCFCPSTRet));
        fields.insert("PFCPSTRet".to_owned(), crate::XmlValue::write_value(&self.PFCPSTRet));
        fields.insert("VFCPSTRet".to_owned(), crate::XmlValue::write_value(&self.VFCPSTRet));
        fields.insert("PRedBCEfet".to_owned(), crate::XmlValue::write_value(&self.PRedBCEfet));
        fields.insert("VBCEfet".to_owned(), crate::XmlValue::write_value(&self.VBCEfet));
        fields.insert("PICMSEfet".to_owned(), crate::XmlValue::write_value(&self.PICMSEfet));
        fields.insert("VICMSEfet".to_owned(), crate::XmlValue::write_value(&self.VICMSEfet));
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
pub struct TImpPISEfet {
    pub VBCPISEfet: TDec1302,
    pub PPISEfet: TDec0302a04,
    pub VPISEfet: TDec1302,
}
impl crate::XmlValue for TImpPISEfet {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCPISEfet: crate::XmlValue::read_value(&_value["VBCPISEfet"])?,
            PPISEfet: crate::XmlValue::read_value(&_value["PPISEfet"])?,
            VPISEfet: crate::XmlValue::read_value(&_value["VPISEfet"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCPISEfet".to_owned(), crate::XmlValue::write_value(&self.VBCPISEfet));
        fields.insert("PPISEfet".to_owned(), crate::XmlValue::write_value(&self.PPISEfet));
        fields.insert("VPISEfet".to_owned(), crate::XmlValue::write_value(&self.VPISEfet));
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
pub struct TImpCOFINSEfet {
    pub VBCCOFINSEfet: TDec1302,
    pub PCOFINSEfet: TDec0302a04,
    pub VCOFINSEfet: TDec1302,
}
impl crate::XmlValue for TImpCOFINSEfet {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCCOFINSEfet: crate::XmlValue::read_value(&_value["VBCCOFINSEfet"])?,
            PCOFINSEfet: crate::XmlValue::read_value(&_value["PCOFINSEfet"])?,
            VCOFINSEfet: crate::XmlValue::read_value(&_value["VCOFINSEfet"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCCOFINSEfet".to_owned(), crate::XmlValue::write_value(&self.VBCCOFINSEfet));
        fields.insert("PCOFINSEfet".to_owned(), crate::XmlValue::write_value(&self.PCOFINSEfet));
        fields.insert("VCOFINSEfet".to_owned(), crate::XmlValue::write_value(&self.VCOFINSEfet));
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
    pub ICMS10: std::option::Option<std::boxed::Box<TImpICMS10>>,
    pub ICMS20: std::option::Option<std::boxed::Box<TImpICMS20>>,
    pub ICMS40: std::option::Option<std::boxed::Box<TImpICMS40>>,
    pub ICMS51: std::option::Option<std::boxed::Box<TImpICMS51>>,
    pub ICMS60: std::option::Option<std::boxed::Box<TImpICMS60>>,
    pub ICMS90: std::option::Option<std::boxed::Box<TImpICMS90>>,
    pub GICMSPrevistoPagtoAntecip: std::option::Option<std::boxed::Box<TImpGICMSPrevistoPagtoAntecip>>,
    pub IndSemCST: std::option::Option<std::boxed::Box<std::string::String>>,
    pub PIS: std::option::Option<std::boxed::Box<TImpPIS>>,
    pub PISEfet: std::option::Option<std::boxed::Box<TImpPISEfet>>,
    pub COFINS: std::option::Option<std::boxed::Box<TImpCOFINS>>,
    pub COFINSEfet: std::option::Option<std::boxed::Box<TImpCOFINSEfet>>,
    pub RetTrib: std::option::Option<std::boxed::Box<TImpRetTrib>>,
    pub IBSCBS: std::option::Option<std::boxed::Box<TTribNF3e>>,
}
impl crate::XmlValue for TImp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ICMS00: crate::XmlValue::read_value(&_value["ICMS00"])?,
            ICMS10: crate::XmlValue::read_value(&_value["ICMS10"])?,
            ICMS20: crate::XmlValue::read_value(&_value["ICMS20"])?,
            ICMS40: crate::XmlValue::read_value(&_value["ICMS40"])?,
            ICMS51: crate::XmlValue::read_value(&_value["ICMS51"])?,
            ICMS60: crate::XmlValue::read_value(&_value["ICMS60"])?,
            ICMS90: crate::XmlValue::read_value(&_value["ICMS90"])?,
            GICMSPrevistoPagtoAntecip: crate::XmlValue::read_value(&_value["GICMSPrevistoPagtoAntecip"])?,
            IndSemCST: crate::XmlValue::read_value(&_value["IndSemCST"])?,
            PIS: crate::XmlValue::read_value(&_value["PIS"])?,
            PISEfet: crate::XmlValue::read_value(&_value["PISEfet"])?,
            COFINS: crate::XmlValue::read_value(&_value["COFINS"])?,
            COFINSEfet: crate::XmlValue::read_value(&_value["COFINSEfet"])?,
            RetTrib: crate::XmlValue::read_value(&_value["RetTrib"])?,
            IBSCBS: crate::XmlValue::read_value(&_value["IBSCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ICMS00".to_owned(), crate::XmlValue::write_value(&self.ICMS00));
        fields.insert("ICMS10".to_owned(), crate::XmlValue::write_value(&self.ICMS10));
        fields.insert("ICMS20".to_owned(), crate::XmlValue::write_value(&self.ICMS20));
        fields.insert("ICMS40".to_owned(), crate::XmlValue::write_value(&self.ICMS40));
        fields.insert("ICMS51".to_owned(), crate::XmlValue::write_value(&self.ICMS51));
        fields.insert("ICMS60".to_owned(), crate::XmlValue::write_value(&self.ICMS60));
        fields.insert("ICMS90".to_owned(), crate::XmlValue::write_value(&self.ICMS90));
        fields.insert("GICMSPrevistoPagtoAntecip".to_owned(), crate::XmlValue::write_value(&self.GICMSPrevistoPagtoAntecip));
        fields.insert("IndSemCST".to_owned(), crate::XmlValue::write_value(&self.IndSemCST));
        fields.insert("PIS".to_owned(), crate::XmlValue::write_value(&self.PIS));
        fields.insert("PISEfet".to_owned(), crate::XmlValue::write_value(&self.PISEfet));
        fields.insert("COFINS".to_owned(), crate::XmlValue::write_value(&self.COFINS));
        fields.insert("COFINSEfet".to_owned(), crate::XmlValue::write_value(&self.COFINSEfet));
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
#[derive(Debug, Clone, Default)]
pub struct TMedida {
    pub TpGrMed: TGrMed,
    pub CPosTarif: TPosTarifCompleto,
    pub UMed: TUMed,
    pub VMedAnt: TDec13021304,
    pub VMedAtu: TDec13021304,
    pub VConst: TDec13021306,
    pub VMed: TDec13021304,
    pub PPerdaTran: std::option::Option<std::boxed::Box<TDec0302>>,
    pub VMedPerdaTran: std::option::Option<std::boxed::Box<TDec13021304>>,
    pub VMedPerdaTec: std::option::Option<std::boxed::Box<TDec13021304>>,
}
impl crate::XmlValue for TMedida {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpGrMed: crate::XmlValue::read_value(&_value["TpGrMed"])?,
            CPosTarif: crate::XmlValue::read_value(&_value["CPosTarif"])?,
            UMed: crate::XmlValue::read_value(&_value["UMed"])?,
            VMedAnt: crate::XmlValue::read_value(&_value["VMedAnt"])?,
            VMedAtu: crate::XmlValue::read_value(&_value["VMedAtu"])?,
            VConst: crate::XmlValue::read_value(&_value["VConst"])?,
            VMed: crate::XmlValue::read_value(&_value["VMed"])?,
            PPerdaTran: crate::XmlValue::read_value(&_value["PPerdaTran"])?,
            VMedPerdaTran: crate::XmlValue::read_value(&_value["VMedPerdaTran"])?,
            VMedPerdaTec: crate::XmlValue::read_value(&_value["VMedPerdaTec"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpGrMed".to_owned(), crate::XmlValue::write_value(&self.TpGrMed));
        fields.insert("CPosTarif".to_owned(), crate::XmlValue::write_value(&self.CPosTarif));
        fields.insert("UMed".to_owned(), crate::XmlValue::write_value(&self.UMed));
        fields.insert("VMedAnt".to_owned(), crate::XmlValue::write_value(&self.VMedAnt));
        fields.insert("VMedAtu".to_owned(), crate::XmlValue::write_value(&self.VMedAtu));
        fields.insert("VConst".to_owned(), crate::XmlValue::write_value(&self.VConst));
        fields.insert("VMed".to_owned(), crate::XmlValue::write_value(&self.VMed));
        fields.insert("PPerdaTran".to_owned(), crate::XmlValue::write_value(&self.PPerdaTran));
        fields.insert("VMedPerdaTran".to_owned(), crate::XmlValue::write_value(&self.VMedPerdaTran));
        fields.insert("VMedPerdaTec".to_owned(), crate::XmlValue::write_value(&self.VMedPerdaTec));
        serde_json::Value::Object(fields)
    }
}
pub type TModNF3e = std::string::String;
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
pub type TMotAjuste = std::string::String;
pub type TMotNaoLeitura = std::string::String;
pub type TMotSub = std::string::String;
pub type TMotivo = std::string::String;
pub type TNF = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eIde {
    pub CUF: TCodUFIBGE,
    pub TpAmb: TAmb,
    pub Mod: TModNF3e,
    pub Serie: TSerie,
    pub NNF: TNF,
    pub CNF: std::string::String,
    pub CDV: std::string::String,
    pub DhEmi: TDateTimeUTC,
    pub TpEmis: TtpEmis,
    pub NSiteAutoriz: std::string::String,
    pub CMunFG: TCodMunIBGE,
    pub FinNF3e: TFinNF3e,
    pub VerProc: std::string::String,
    pub DhCont: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub XJust: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GCompraGov: std::option::Option<std::boxed::Box<TCompraGovReduzido>>,
    pub TpPagAnt: std::option::Option<std::boxed::Box<TPagAnt>>,
}
impl crate::XmlValue for TNF3eInfNF3eIde {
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
            FinNF3e: crate::XmlValue::read_value(&_value["FinNF3e"])?,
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
        fields.insert("FinNF3e".to_owned(), crate::XmlValue::write_value(&self.FinNF3e));
        fields.insert("VerProc".to_owned(), crate::XmlValue::write_value(&self.VerProc));
        fields.insert("DhCont".to_owned(), crate::XmlValue::write_value(&self.DhCont));
        fields.insert("XJust".to_owned(), crate::XmlValue::write_value(&self.XJust));
        fields.insert("GCompraGov".to_owned(), crate::XmlValue::write_value(&self.GCompraGov));
        fields.insert("TpPagAnt".to_owned(), crate::XmlValue::write_value(&self.TpPagAnt));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eEmit {
    pub CNPJ: TCNPJ,
    pub IE: TIe,
    pub XNome: std::string::String,
    pub XFant: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderEmit: TEndeEmi,
    pub ISUFEmit: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNF3eInfNF3eEmit {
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
pub struct TNF3eInfNF3eDest {
    pub XNome: std::string::String,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IDOutros: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IndIEDest: TIndIEDest,
    pub IE: std::option::Option<std::boxed::Box<TIeDest>>,
    pub IM: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CNIS: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NB: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNomeAdicional: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderDest: TEndeEmi,
}
impl crate::XmlValue for TNF3eInfNF3eDest {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IDOutros: crate::XmlValue::read_value(&_value["IDOutros"])?,
            IndIEDest: crate::XmlValue::read_value(&_value["IndIEDest"])?,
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
        fields.insert("IndIEDest".to_owned(), crate::XmlValue::write_value(&self.IndIEDest));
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
pub struct TNF3eInfNF3eAcessante {
    pub IDAcesso: std::string::String,
    pub IDCodCliente: std::option::Option<std::boxed::Box<std::string::String>>,
    pub TpAcesso: TAcessante,
    pub XNomeUC: std::option::Option<std::boxed::Box<std::string::String>>,
    pub TpClasse: std::option::Option<std::boxed::Box<TClasse>>,
    pub TpSubClasse: std::option::Option<std::boxed::Box<TSubClasse>>,
    pub TpFase: TFase,
    pub TpGrpTensao: TGrpTensao,
    pub TpModTar: TModTar,
    pub LatGPS: TLatitude,
    pub LongGPS: TLongitude,
    pub CodRoteiroLeitura: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNF3eInfNF3eAcessante {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IDAcesso: crate::XmlValue::read_value(&_value["IDAcesso"])?,
            IDCodCliente: crate::XmlValue::read_value(&_value["IDCodCliente"])?,
            TpAcesso: crate::XmlValue::read_value(&_value["TpAcesso"])?,
            XNomeUC: crate::XmlValue::read_value(&_value["XNomeUC"])?,
            TpClasse: crate::XmlValue::read_value(&_value["TpClasse"])?,
            TpSubClasse: crate::XmlValue::read_value(&_value["TpSubClasse"])?,
            TpFase: crate::XmlValue::read_value(&_value["TpFase"])?,
            TpGrpTensao: crate::XmlValue::read_value(&_value["TpGrpTensao"])?,
            TpModTar: crate::XmlValue::read_value(&_value["TpModTar"])?,
            LatGPS: crate::XmlValue::read_value(&_value["LatGPS"])?,
            LongGPS: crate::XmlValue::read_value(&_value["LongGPS"])?,
            CodRoteiroLeitura: crate::XmlValue::read_value(&_value["CodRoteiroLeitura"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IDAcesso".to_owned(), crate::XmlValue::write_value(&self.IDAcesso));
        fields.insert("IDCodCliente".to_owned(), crate::XmlValue::write_value(&self.IDCodCliente));
        fields.insert("TpAcesso".to_owned(), crate::XmlValue::write_value(&self.TpAcesso));
        fields.insert("XNomeUC".to_owned(), crate::XmlValue::write_value(&self.XNomeUC));
        fields.insert("TpClasse".to_owned(), crate::XmlValue::write_value(&self.TpClasse));
        fields.insert("TpSubClasse".to_owned(), crate::XmlValue::write_value(&self.TpSubClasse));
        fields.insert("TpFase".to_owned(), crate::XmlValue::write_value(&self.TpFase));
        fields.insert("TpGrpTensao".to_owned(), crate::XmlValue::write_value(&self.TpGrpTensao));
        fields.insert("TpModTar".to_owned(), crate::XmlValue::write_value(&self.TpModTar));
        fields.insert("LatGPS".to_owned(), crate::XmlValue::write_value(&self.LatGPS));
        fields.insert("LongGPS".to_owned(), crate::XmlValue::write_value(&self.LongGPS));
        fields.insert("CodRoteiroLeitura".to_owned(), crate::XmlValue::write_value(&self.CodRoteiroLeitura));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eGSubGNF {
    pub CNPJ: TCNPJ,
    pub Serie: std::string::String,
    pub NNF: TNF,
    pub CompetEmis: TCompet,
    pub CompetApur: TCompet,
    pub Hash115: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNF3eInfNF3eGSubGNF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NNF: crate::XmlValue::read_value(&_value["NNF"])?,
            CompetEmis: crate::XmlValue::read_value(&_value["CompetEmis"])?,
            CompetApur: crate::XmlValue::read_value(&_value["CompetApur"])?,
            Hash115: crate::XmlValue::read_value(&_value["Hash115"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NNF".to_owned(), crate::XmlValue::write_value(&self.NNF));
        fields.insert("CompetEmis".to_owned(), crate::XmlValue::write_value(&self.CompetEmis));
        fields.insert("CompetApur".to_owned(), crate::XmlValue::write_value(&self.CompetApur));
        fields.insert("Hash115".to_owned(), crate::XmlValue::write_value(&self.Hash115));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eGSub {
    pub ChNF3e: std::option::Option<std::boxed::Box<TChDFe>>,
    pub GNF: std::option::Option<std::boxed::Box<TNF3eInfNF3eGSubGNF>>,
    pub MotSub: TMotSub,
}
impl crate::XmlValue for TNF3eInfNF3eGSub {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChNF3e: crate::XmlValue::read_value(&_value["ChNF3e"])?,
            GNF: crate::XmlValue::read_value(&_value["GNF"])?,
            MotSub: crate::XmlValue::read_value(&_value["MotSub"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChNF3e".to_owned(), crate::XmlValue::write_value(&self.ChNF3e));
        fields.insert("GNF".to_owned(), crate::XmlValue::write_value(&self.GNF));
        fields.insert("MotSub".to_owned(), crate::XmlValue::write_value(&self.MotSub));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eGJudic {
    pub ChNF3e: TChDFe,
}
impl crate::XmlValue for TNF3eInfNF3eGJudic {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChNF3e: crate::XmlValue::read_value(&_value["ChNF3e"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChNF3e".to_owned(), crate::XmlValue::write_value(&self.ChNF3e));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eGGrContrat {
    pub NContrat: std::string::String,
    pub TpGrContrat: TGrContrat,
    pub TpPosTar: TPosTarSimples,
    pub QUnidContrat: TDec13021306,
}
impl crate::XmlValue for TNF3eInfNF3eGGrContrat {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NContrat: crate::XmlValue::read_value(&_value["NContrat"])?,
            TpGrContrat: crate::XmlValue::read_value(&_value["TpGrContrat"])?,
            TpPosTar: crate::XmlValue::read_value(&_value["TpPosTar"])?,
            QUnidContrat: crate::XmlValue::read_value(&_value["QUnidContrat"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NContrat".to_owned(), crate::XmlValue::write_value(&self.NContrat));
        fields.insert("TpGrContrat".to_owned(), crate::XmlValue::write_value(&self.TpGrContrat));
        fields.insert("TpPosTar".to_owned(), crate::XmlValue::write_value(&self.TpPosTar));
        fields.insert("QUnidContrat".to_owned(), crate::XmlValue::write_value(&self.QUnidContrat));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eGMed {
    pub NMed: std::string::String,
    pub IDMedidor: std::string::String,
    pub DMedAnt: TData,
    pub DMedAtu: TData,
}
impl crate::XmlValue for TNF3eInfNF3eGMed {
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
pub struct TNF3eInfNF3eGSCEEGConsumidor {
    pub InnerXML: crate::XmlFragment,
}
impl crate::XmlValue for TNF3eInfNF3eGSCEEGConsumidor {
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
pub struct TNF3eInfNF3eGSCEEGSaldoCred {
    pub TpPosTar: TPosTarSimples,
    pub VSaldAnt: TDec11001104,
    pub VCredExpirado: TDec11001104,
    pub VSaldAtual: TDec11001104,
    pub VCredExpirar: std::option::Option<std::boxed::Box<TDec11001104>>,
    pub CompetExpirar: std::option::Option<std::boxed::Box<TCompet>>,
}
impl crate::XmlValue for TNF3eInfNF3eGSCEEGSaldoCred {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpPosTar: crate::XmlValue::read_value(&_value["TpPosTar"])?,
            VSaldAnt: crate::XmlValue::read_value(&_value["VSaldAnt"])?,
            VCredExpirado: crate::XmlValue::read_value(&_value["VCredExpirado"])?,
            VSaldAtual: crate::XmlValue::read_value(&_value["VSaldAtual"])?,
            VCredExpirar: crate::XmlValue::read_value(&_value["VCredExpirar"])?,
            CompetExpirar: crate::XmlValue::read_value(&_value["CompetExpirar"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpPosTar".to_owned(), crate::XmlValue::write_value(&self.TpPosTar));
        fields.insert("VSaldAnt".to_owned(), crate::XmlValue::write_value(&self.VSaldAnt));
        fields.insert("VCredExpirado".to_owned(), crate::XmlValue::write_value(&self.VCredExpirado));
        fields.insert("VSaldAtual".to_owned(), crate::XmlValue::write_value(&self.VSaldAtual));
        fields.insert("VCredExpirar".to_owned(), crate::XmlValue::write_value(&self.VCredExpirar));
        fields.insert("CompetExpirar".to_owned(), crate::XmlValue::write_value(&self.CompetExpirar));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eGSCEEGTipoSaldoGSaldoCred {
    pub TpPosTar: TPosTarSimples,
    pub VSaldAnt: TDec11001104,
    pub VCredExpirado: TDec11001104,
    pub VSaldAtual: TDec11001104,
    pub VCredExpirar: std::option::Option<std::boxed::Box<TDec11001104>>,
    pub CompetExpirar: std::option::Option<std::boxed::Box<TCompet>>,
}
impl crate::XmlValue for TNF3eInfNF3eGSCEEGTipoSaldoGSaldoCred {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpPosTar: crate::XmlValue::read_value(&_value["TpPosTar"])?,
            VSaldAnt: crate::XmlValue::read_value(&_value["VSaldAnt"])?,
            VCredExpirado: crate::XmlValue::read_value(&_value["VCredExpirado"])?,
            VSaldAtual: crate::XmlValue::read_value(&_value["VSaldAtual"])?,
            VCredExpirar: crate::XmlValue::read_value(&_value["VCredExpirar"])?,
            CompetExpirar: crate::XmlValue::read_value(&_value["CompetExpirar"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpPosTar".to_owned(), crate::XmlValue::write_value(&self.TpPosTar));
        fields.insert("VSaldAnt".to_owned(), crate::XmlValue::write_value(&self.VSaldAnt));
        fields.insert("VCredExpirado".to_owned(), crate::XmlValue::write_value(&self.VCredExpirado));
        fields.insert("VSaldAtual".to_owned(), crate::XmlValue::write_value(&self.VSaldAtual));
        fields.insert("VCredExpirar".to_owned(), crate::XmlValue::write_value(&self.VCredExpirar));
        fields.insert("CompetExpirar".to_owned(), crate::XmlValue::write_value(&self.CompetExpirar));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eGSCEEGTipoSaldo {
    pub NTipoSaldo: std::string::String,
    pub GSaldoCred: std::vec::Vec<TNF3eInfNF3eGSCEEGTipoSaldoGSaldoCred>,
}
impl crate::XmlValue for TNF3eInfNF3eGSCEEGTipoSaldo {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NTipoSaldo: crate::XmlValue::read_value(&_value["NTipoSaldo"])?,
            GSaldoCred: crate::XmlValue::read_value(&_value["GSaldoCred"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NTipoSaldo".to_owned(), crate::XmlValue::write_value(&self.NTipoSaldo));
        fields.insert("GSaldoCred".to_owned(), crate::XmlValue::write_value(&self.GSaldoCred));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eGSCEE {
    pub TpPartComp: TPartComp,
    pub GConsumidor: std::vec::Vec<TNF3eInfNF3eGSCEEGConsumidor>,
    pub GSaldoCred: std::vec::Vec<TNF3eInfNF3eGSCEEGSaldoCred>,
    pub GTipoSaldo: std::vec::Vec<TNF3eInfNF3eGSCEEGTipoSaldo>,
}
impl crate::XmlValue for TNF3eInfNF3eGSCEE {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpPartComp: crate::XmlValue::read_value(&_value["TpPartComp"])?,
            GConsumidor: crate::XmlValue::read_value(&_value["GConsumidor"])?,
            GSaldoCred: crate::XmlValue::read_value(&_value["GSaldoCred"])?,
            GTipoSaldo: crate::XmlValue::read_value(&_value["GTipoSaldo"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpPartComp".to_owned(), crate::XmlValue::write_value(&self.TpPartComp));
        fields.insert("GConsumidor".to_owned(), crate::XmlValue::write_value(&self.GConsumidor));
        fields.insert("GSaldoCred".to_owned(), crate::XmlValue::write_value(&self.GSaldoCred));
        fields.insert("GTipoSaldo".to_owned(), crate::XmlValue::write_value(&self.GTipoSaldo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eNFdetDetGAjusteNF3eAnt {
    pub TpAjuste: TAjusteNF3eAnt,
    pub MotAjuste: TMotAjuste,
}
impl crate::XmlValue for TNF3eInfNF3eNFdetDetGAjusteNF3eAnt {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpAjuste: crate::XmlValue::read_value(&_value["TpAjuste"])?,
            MotAjuste: crate::XmlValue::read_value(&_value["MotAjuste"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpAjuste".to_owned(), crate::XmlValue::write_value(&self.TpAjuste));
        fields.insert("MotAjuste".to_owned(), crate::XmlValue::write_value(&self.MotAjuste));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eNFdetDetDetItemAntRetTrib {
    pub VRetPIS: TDec13021308,
    pub VRetCOFINS: TDec13021308,
    pub VRetCSLL: TDec13021308,
    pub VBCIRRF: TDec13021308,
    pub VIRRF: TDec13021308,
}
impl crate::XmlValue for TNF3eInfNF3eNFdetDetDetItemAntRetTrib {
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
pub struct TNF3eInfNF3eNFdetDetDetItemAnt {
    pub NItemAnt: std::string::String,
    pub VItem: TDec13021310,
    pub QFaturada: TDec11001104,
    pub VProd: TDec13021310,
    pub CClass: std::string::String,
    pub VBC: std::option::Option<std::boxed::Box<TDec1302>>,
    pub PICMS: std::option::Option<std::boxed::Box<TDec0302>>,
    pub VICMS: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VFCP: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VBCST: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VICMSST: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VFCPST: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VPIS: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VPISEfet: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VCOFINS: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VCOFINSEfet: std::option::Option<std::boxed::Box<TDec1302>>,
    pub RetTrib: std::option::Option<std::boxed::Box<TNF3eInfNF3eNFdetDetDetItemAntRetTrib>>,
    pub IndDevolucao: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNF3eInfNF3eNFdetDetDetItemAnt {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NItemAnt: crate::XmlValue::read_value(&_value["NItemAnt"])?,
            VItem: crate::XmlValue::read_value(&_value["VItem"])?,
            QFaturada: crate::XmlValue::read_value(&_value["QFaturada"])?,
            VProd: crate::XmlValue::read_value(&_value["VProd"])?,
            CClass: crate::XmlValue::read_value(&_value["CClass"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            PICMS: crate::XmlValue::read_value(&_value["PICMS"])?,
            VICMS: crate::XmlValue::read_value(&_value["VICMS"])?,
            VFCP: crate::XmlValue::read_value(&_value["VFCP"])?,
            VBCST: crate::XmlValue::read_value(&_value["VBCST"])?,
            VICMSST: crate::XmlValue::read_value(&_value["VICMSST"])?,
            VFCPST: crate::XmlValue::read_value(&_value["VFCPST"])?,
            VPIS: crate::XmlValue::read_value(&_value["VPIS"])?,
            VPISEfet: crate::XmlValue::read_value(&_value["VPISEfet"])?,
            VCOFINS: crate::XmlValue::read_value(&_value["VCOFINS"])?,
            VCOFINSEfet: crate::XmlValue::read_value(&_value["VCOFINSEfet"])?,
            RetTrib: crate::XmlValue::read_value(&_value["RetTrib"])?,
            IndDevolucao: crate::XmlValue::read_value(&_value["IndDevolucao"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NItemAnt".to_owned(), crate::XmlValue::write_value(&self.NItemAnt));
        fields.insert("VItem".to_owned(), crate::XmlValue::write_value(&self.VItem));
        fields.insert("QFaturada".to_owned(), crate::XmlValue::write_value(&self.QFaturada));
        fields.insert("VProd".to_owned(), crate::XmlValue::write_value(&self.VProd));
        fields.insert("CClass".to_owned(), crate::XmlValue::write_value(&self.CClass));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("PICMS".to_owned(), crate::XmlValue::write_value(&self.PICMS));
        fields.insert("VICMS".to_owned(), crate::XmlValue::write_value(&self.VICMS));
        fields.insert("VFCP".to_owned(), crate::XmlValue::write_value(&self.VFCP));
        fields.insert("VBCST".to_owned(), crate::XmlValue::write_value(&self.VBCST));
        fields.insert("VICMSST".to_owned(), crate::XmlValue::write_value(&self.VICMSST));
        fields.insert("VFCPST".to_owned(), crate::XmlValue::write_value(&self.VFCPST));
        fields.insert("VPIS".to_owned(), crate::XmlValue::write_value(&self.VPIS));
        fields.insert("VPISEfet".to_owned(), crate::XmlValue::write_value(&self.VPISEfet));
        fields.insert("VCOFINS".to_owned(), crate::XmlValue::write_value(&self.VCOFINS));
        fields.insert("VCOFINSEfet".to_owned(), crate::XmlValue::write_value(&self.VCOFINSEfet));
        fields.insert("RetTrib".to_owned(), crate::XmlValue::write_value(&self.RetTrib));
        fields.insert("IndDevolucao".to_owned(), crate::XmlValue::write_value(&self.IndDevolucao));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eNFdetDetDetItemGTarif {
    pub DIniTarif: TData,
    pub DFimTarif: TData,
    pub TpAto: TAtoANEEL,
    pub NAto: std::string::String,
    pub AnoAto: std::string::String,
    pub TpTarif: TTarifa,
    pub CPosTarif: TPosTarifCompleto,
    pub UMed: std::string::String,
    pub VTarifHom: std::string::String,
    pub VTarifAplic: std::option::Option<std::boxed::Box<std::string::String>>,
    pub MotDifTarif: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNF3eInfNF3eNFdetDetDetItemGTarif {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            DIniTarif: crate::XmlValue::read_value(&_value["DIniTarif"])?,
            DFimTarif: crate::XmlValue::read_value(&_value["DFimTarif"])?,
            TpAto: crate::XmlValue::read_value(&_value["TpAto"])?,
            NAto: crate::XmlValue::read_value(&_value["NAto"])?,
            AnoAto: crate::XmlValue::read_value(&_value["AnoAto"])?,
            TpTarif: crate::XmlValue::read_value(&_value["TpTarif"])?,
            CPosTarif: crate::XmlValue::read_value(&_value["CPosTarif"])?,
            UMed: crate::XmlValue::read_value(&_value["UMed"])?,
            VTarifHom: crate::XmlValue::read_value(&_value["VTarifHom"])?,
            VTarifAplic: crate::XmlValue::read_value(&_value["VTarifAplic"])?,
            MotDifTarif: crate::XmlValue::read_value(&_value["MotDifTarif"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("DIniTarif".to_owned(), crate::XmlValue::write_value(&self.DIniTarif));
        fields.insert("DFimTarif".to_owned(), crate::XmlValue::write_value(&self.DFimTarif));
        fields.insert("TpAto".to_owned(), crate::XmlValue::write_value(&self.TpAto));
        fields.insert("NAto".to_owned(), crate::XmlValue::write_value(&self.NAto));
        fields.insert("AnoAto".to_owned(), crate::XmlValue::write_value(&self.AnoAto));
        fields.insert("TpTarif".to_owned(), crate::XmlValue::write_value(&self.TpTarif));
        fields.insert("CPosTarif".to_owned(), crate::XmlValue::write_value(&self.CPosTarif));
        fields.insert("UMed".to_owned(), crate::XmlValue::write_value(&self.UMed));
        fields.insert("VTarifHom".to_owned(), crate::XmlValue::write_value(&self.VTarifHom));
        fields.insert("VTarifAplic".to_owned(), crate::XmlValue::write_value(&self.VTarifAplic));
        fields.insert("MotDifTarif".to_owned(), crate::XmlValue::write_value(&self.MotDifTarif));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eNFdetDetDetItemGAdBand {
    pub DIniAdBand: TData,
    pub DFimAdBand: TData,
    pub TpBand: TBand,
    pub VAdBand: TDec13021310,
    pub VAdBandAplic: std::option::Option<std::boxed::Box<TDec13021310>>,
    pub MotDifBand: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNF3eInfNF3eNFdetDetDetItemGAdBand {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            DIniAdBand: crate::XmlValue::read_value(&_value["DIniAdBand"])?,
            DFimAdBand: crate::XmlValue::read_value(&_value["DFimAdBand"])?,
            TpBand: crate::XmlValue::read_value(&_value["TpBand"])?,
            VAdBand: crate::XmlValue::read_value(&_value["VAdBand"])?,
            VAdBandAplic: crate::XmlValue::read_value(&_value["VAdBandAplic"])?,
            MotDifBand: crate::XmlValue::read_value(&_value["MotDifBand"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("DIniAdBand".to_owned(), crate::XmlValue::write_value(&self.DIniAdBand));
        fields.insert("DFimAdBand".to_owned(), crate::XmlValue::write_value(&self.DFimAdBand));
        fields.insert("TpBand".to_owned(), crate::XmlValue::write_value(&self.TpBand));
        fields.insert("VAdBand".to_owned(), crate::XmlValue::write_value(&self.VAdBand));
        fields.insert("VAdBandAplic".to_owned(), crate::XmlValue::write_value(&self.VAdBandAplic));
        fields.insert("MotDifBand".to_owned(), crate::XmlValue::write_value(&self.MotDifBand));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eNFdetDetDetItemProdGMedicao {
    pub NMed: std::string::String,
    pub NContrat: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GMedida: std::option::Option<std::boxed::Box<TMedida>>,
    pub TpMotNaoLeitura: std::option::Option<std::boxed::Box<TMotNaoLeitura>>,
}
impl crate::XmlValue for TNF3eInfNF3eNFdetDetDetItemProdGMedicao {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NMed: crate::XmlValue::read_value(&_value["NMed"])?,
            NContrat: crate::XmlValue::read_value(&_value["NContrat"])?,
            GMedida: crate::XmlValue::read_value(&_value["GMedida"])?,
            TpMotNaoLeitura: crate::XmlValue::read_value(&_value["TpMotNaoLeitura"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NMed".to_owned(), crate::XmlValue::write_value(&self.NMed));
        fields.insert("NContrat".to_owned(), crate::XmlValue::write_value(&self.NContrat));
        fields.insert("GMedida".to_owned(), crate::XmlValue::write_value(&self.GMedida));
        fields.insert("TpMotNaoLeitura".to_owned(), crate::XmlValue::write_value(&self.TpMotNaoLeitura));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eNFdetDetDetItemProdGPagAntecipado {
    pub ChDFePagAnt: TChDFe,
    pub NItemPagAnt: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNF3eInfNF3eNFdetDetDetItemProdGPagAntecipado {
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
pub struct TNF3eInfNF3eNFdetDetDetItemProd {
    pub IndOrigemQtd: TOrigemQtd,
    pub GMedicao: std::option::Option<std::boxed::Box<TNF3eInfNF3eNFdetDetDetItemProdGMedicao>>,
    pub CProd: std::string::String,
    pub XProd: std::string::String,
    pub CClass: std::string::String,
    pub CFOP: std::option::Option<std::boxed::Box<TCFOP>>,
    pub UMed: TUMedItem,
    pub QFaturada: TDec11001104,
    pub VItem: TDec13021310,
    pub VProd: TDec13021310,
    pub VItemLiq: std::option::Option<std::boxed::Box<TDec13021310>>,
    pub VProdLiq: std::option::Option<std::boxed::Box<TDec13021310>>,
    pub IndDevolucao: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IndPrecoACL: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GPagAntecipado: std::option::Option<std::boxed::Box<TNF3eInfNF3eNFdetDetDetItemProdGPagAntecipado>>,
}
impl crate::XmlValue for TNF3eInfNF3eNFdetDetDetItemProd {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IndOrigemQtd: crate::XmlValue::read_value(&_value["IndOrigemQtd"])?,
            GMedicao: crate::XmlValue::read_value(&_value["GMedicao"])?,
            CProd: crate::XmlValue::read_value(&_value["CProd"])?,
            XProd: crate::XmlValue::read_value(&_value["XProd"])?,
            CClass: crate::XmlValue::read_value(&_value["CClass"])?,
            CFOP: crate::XmlValue::read_value(&_value["CFOP"])?,
            UMed: crate::XmlValue::read_value(&_value["UMed"])?,
            QFaturada: crate::XmlValue::read_value(&_value["QFaturada"])?,
            VItem: crate::XmlValue::read_value(&_value["VItem"])?,
            VProd: crate::XmlValue::read_value(&_value["VProd"])?,
            VItemLiq: crate::XmlValue::read_value(&_value["VItemLiq"])?,
            VProdLiq: crate::XmlValue::read_value(&_value["VProdLiq"])?,
            IndDevolucao: crate::XmlValue::read_value(&_value["IndDevolucao"])?,
            IndPrecoACL: crate::XmlValue::read_value(&_value["IndPrecoACL"])?,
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
        fields.insert("CFOP".to_owned(), crate::XmlValue::write_value(&self.CFOP));
        fields.insert("UMed".to_owned(), crate::XmlValue::write_value(&self.UMed));
        fields.insert("QFaturada".to_owned(), crate::XmlValue::write_value(&self.QFaturada));
        fields.insert("VItem".to_owned(), crate::XmlValue::write_value(&self.VItem));
        fields.insert("VProd".to_owned(), crate::XmlValue::write_value(&self.VProd));
        fields.insert("VItemLiq".to_owned(), crate::XmlValue::write_value(&self.VItemLiq));
        fields.insert("VProdLiq".to_owned(), crate::XmlValue::write_value(&self.VProdLiq));
        fields.insert("IndDevolucao".to_owned(), crate::XmlValue::write_value(&self.IndDevolucao));
        fields.insert("IndPrecoACL".to_owned(), crate::XmlValue::write_value(&self.IndPrecoACL));
        fields.insert("GPagAntecipado".to_owned(), crate::XmlValue::write_value(&self.GPagAntecipado));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eNFdetDetDetItemGProcRefGIBSCBS {
    pub VBC: TDec1302RTC,
    pub VIBSUF: TDec1302RTC,
    pub VIBSMun: TDec1302RTC,
    pub VCBS: TDec1302RTC,
}
impl crate::XmlValue for TNF3eInfNF3eNFdetDetDetItemGProcRefGIBSCBS {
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
pub struct TNF3eInfNF3eNFdetDetDetItemGProcRefGProc {
    pub TpProc: TProcesso,
    pub NProcesso: std::string::String,
}
impl crate::XmlValue for TNF3eInfNF3eNFdetDetDetItemGProcRefGProc {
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
pub struct TNF3eInfNF3eNFdetDetDetItemGProcRef {
    pub VItem: TDec13021310,
    pub QFaturada: TDec11001104,
    pub VProd: TDec13021310,
    pub IndDevolucao: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VBC: std::option::Option<std::boxed::Box<TDec1302>>,
    pub PICMS: std::option::Option<std::boxed::Box<TDec0302>>,
    pub VICMS: std::option::Option<std::boxed::Box<TDec1302>>,
    pub PFCP: std::option::Option<std::boxed::Box<TDec0302a04Opc>>,
    pub VFCP: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VBCST: std::option::Option<std::boxed::Box<TDec1302>>,
    pub PICMSST: std::option::Option<std::boxed::Box<TDec0302>>,
    pub VICMSST: std::option::Option<std::boxed::Box<TDec1302>>,
    pub PFCPST: std::option::Option<std::boxed::Box<TDec0302a04Opc>>,
    pub VFCPST: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VPIS: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VPISEfet: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VCOFINS: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VCOFINSEfet: std::option::Option<std::boxed::Box<TDec1302>>,
    pub GIBSCBS: std::option::Option<std::boxed::Box<TNF3eInfNF3eNFdetDetDetItemGProcRefGIBSCBS>>,
    pub GProc: std::vec::Vec<TNF3eInfNF3eNFdetDetDetItemGProcRefGProc>,
}
impl crate::XmlValue for TNF3eInfNF3eNFdetDetDetItemGProcRef {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VItem: crate::XmlValue::read_value(&_value["VItem"])?,
            QFaturada: crate::XmlValue::read_value(&_value["QFaturada"])?,
            VProd: crate::XmlValue::read_value(&_value["VProd"])?,
            IndDevolucao: crate::XmlValue::read_value(&_value["IndDevolucao"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            PICMS: crate::XmlValue::read_value(&_value["PICMS"])?,
            VICMS: crate::XmlValue::read_value(&_value["VICMS"])?,
            PFCP: crate::XmlValue::read_value(&_value["PFCP"])?,
            VFCP: crate::XmlValue::read_value(&_value["VFCP"])?,
            VBCST: crate::XmlValue::read_value(&_value["VBCST"])?,
            PICMSST: crate::XmlValue::read_value(&_value["PICMSST"])?,
            VICMSST: crate::XmlValue::read_value(&_value["VICMSST"])?,
            PFCPST: crate::XmlValue::read_value(&_value["PFCPST"])?,
            VFCPST: crate::XmlValue::read_value(&_value["VFCPST"])?,
            VPIS: crate::XmlValue::read_value(&_value["VPIS"])?,
            VPISEfet: crate::XmlValue::read_value(&_value["VPISEfet"])?,
            VCOFINS: crate::XmlValue::read_value(&_value["VCOFINS"])?,
            VCOFINSEfet: crate::XmlValue::read_value(&_value["VCOFINSEfet"])?,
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
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("PICMS".to_owned(), crate::XmlValue::write_value(&self.PICMS));
        fields.insert("VICMS".to_owned(), crate::XmlValue::write_value(&self.VICMS));
        fields.insert("PFCP".to_owned(), crate::XmlValue::write_value(&self.PFCP));
        fields.insert("VFCP".to_owned(), crate::XmlValue::write_value(&self.VFCP));
        fields.insert("VBCST".to_owned(), crate::XmlValue::write_value(&self.VBCST));
        fields.insert("PICMSST".to_owned(), crate::XmlValue::write_value(&self.PICMSST));
        fields.insert("VICMSST".to_owned(), crate::XmlValue::write_value(&self.VICMSST));
        fields.insert("PFCPST".to_owned(), crate::XmlValue::write_value(&self.PFCPST));
        fields.insert("VFCPST".to_owned(), crate::XmlValue::write_value(&self.VFCPST));
        fields.insert("VPIS".to_owned(), crate::XmlValue::write_value(&self.VPIS));
        fields.insert("VPISEfet".to_owned(), crate::XmlValue::write_value(&self.VPISEfet));
        fields.insert("VCOFINS".to_owned(), crate::XmlValue::write_value(&self.VCOFINS));
        fields.insert("VCOFINSEfet".to_owned(), crate::XmlValue::write_value(&self.VCOFINSEfet));
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        fields.insert("GProc".to_owned(), crate::XmlValue::write_value(&self.GProc));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eNFdetDetDetItemGContab {
    pub CContab: std::string::String,
    pub XContab: std::string::String,
    pub VContab: TDec1302,
    pub TpLanc: std::string::String,
}
impl crate::XmlValue for TNF3eInfNF3eNFdetDetDetItemGContab {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CContab: crate::XmlValue::read_value(&_value["CContab"])?,
            XContab: crate::XmlValue::read_value(&_value["XContab"])?,
            VContab: crate::XmlValue::read_value(&_value["VContab"])?,
            TpLanc: crate::XmlValue::read_value(&_value["TpLanc"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CContab".to_owned(), crate::XmlValue::write_value(&self.CContab));
        fields.insert("XContab".to_owned(), crate::XmlValue::write_value(&self.XContab));
        fields.insert("VContab".to_owned(), crate::XmlValue::write_value(&self.VContab));
        fields.insert("TpLanc".to_owned(), crate::XmlValue::write_value(&self.TpLanc));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eNFdetDetDetItem {
    pub NItemAnt: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GTarif: std::vec::Vec<TNF3eInfNF3eNFdetDetDetItemGTarif>,
    pub GAdBand: std::vec::Vec<TNF3eInfNF3eNFdetDetDetItemGAdBand>,
    pub Prod: TNF3eInfNF3eNFdetDetDetItemProd,
    pub Imposto: TImp,
    pub GProcRef: std::option::Option<std::boxed::Box<TNF3eInfNF3eNFdetDetDetItemGProcRef>>,
    pub GContab: std::vec::Vec<TNF3eInfNF3eNFdetDetDetItemGContab>,
    pub InfAdProd: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TNF3eInfNF3eNFdetDetDetItem {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NItemAnt: crate::XmlValue::read_value(&_value["NItemAnt"])?,
            GTarif: crate::XmlValue::read_value(&_value["GTarif"])?,
            GAdBand: crate::XmlValue::read_value(&_value["GAdBand"])?,
            Prod: crate::XmlValue::read_value(&_value["Prod"])?,
            Imposto: crate::XmlValue::read_value(&_value["Imposto"])?,
            GProcRef: crate::XmlValue::read_value(&_value["GProcRef"])?,
            GContab: crate::XmlValue::read_value(&_value["GContab"])?,
            InfAdProd: crate::XmlValue::read_value(&_value["InfAdProd"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NItemAnt".to_owned(), crate::XmlValue::write_value(&self.NItemAnt));
        fields.insert("GTarif".to_owned(), crate::XmlValue::write_value(&self.GTarif));
        fields.insert("GAdBand".to_owned(), crate::XmlValue::write_value(&self.GAdBand));
        fields.insert("Prod".to_owned(), crate::XmlValue::write_value(&self.Prod));
        fields.insert("Imposto".to_owned(), crate::XmlValue::write_value(&self.Imposto));
        fields.insert("GProcRef".to_owned(), crate::XmlValue::write_value(&self.GProcRef));
        fields.insert("GContab".to_owned(), crate::XmlValue::write_value(&self.GContab));
        fields.insert("InfAdProd".to_owned(), crate::XmlValue::write_value(&self.InfAdProd));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eNFdetDet {
    pub NItem: std::string::String,
    pub GAjusteNF3eAnt: std::option::Option<std::boxed::Box<TNF3eInfNF3eNFdetDetGAjusteNF3eAnt>>,
    pub DetItemAnt: std::option::Option<std::boxed::Box<TNF3eInfNF3eNFdetDetDetItemAnt>>,
    pub DetItem: std::option::Option<std::boxed::Box<TNF3eInfNF3eNFdetDetDetItem>>,
}
impl crate::XmlValue for TNF3eInfNF3eNFdetDet {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NItem: crate::XmlValue::read_value(&_value["NItem"])?,
            GAjusteNF3eAnt: crate::XmlValue::read_value(&_value["GAjusteNF3eAnt"])?,
            DetItemAnt: crate::XmlValue::read_value(&_value["DetItemAnt"])?,
            DetItem: crate::XmlValue::read_value(&_value["DetItem"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NItem".to_owned(), crate::XmlValue::write_value(&self.NItem));
        fields.insert("GAjusteNF3eAnt".to_owned(), crate::XmlValue::write_value(&self.GAjusteNF3eAnt));
        fields.insert("DetItemAnt".to_owned(), crate::XmlValue::write_value(&self.DetItemAnt));
        fields.insert("DetItem".to_owned(), crate::XmlValue::write_value(&self.DetItem));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eNFdet {
    pub ChNF3eAnt: std::option::Option<std::boxed::Box<TChDFe>>,
    pub Mod6HashAnt: std::option::Option<std::boxed::Box<Base64Binary>>,
    pub Det: std::vec::Vec<TNF3eInfNF3eNFdetDet>,
}
impl crate::XmlValue for TNF3eInfNF3eNFdet {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChNF3eAnt: crate::XmlValue::read_value(&_value["ChNF3eAnt"])?,
            Mod6HashAnt: crate::XmlValue::read_value(&_value["Mod6HashAnt"])?,
            Det: crate::XmlValue::read_value(&_value["Det"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChNF3eAnt".to_owned(), crate::XmlValue::write_value(&self.ChNF3eAnt));
        fields.insert("Mod6HashAnt".to_owned(), crate::XmlValue::write_value(&self.Mod6HashAnt));
        fields.insert("Det".to_owned(), crate::XmlValue::write_value(&self.Det));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eTotalICMSTot {
    pub VBC: TDec1302,
    pub VICMS: TDec1302,
    pub VICMSDeson: TDec1302,
    pub VFCP: TDec1302,
    pub VBCST: TDec1302,
    pub VST: TDec1302,
    pub VFCPST: TDec1302,
}
impl crate::XmlValue for TNF3eInfNF3eTotalICMSTot {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            VICMS: crate::XmlValue::read_value(&_value["VICMS"])?,
            VICMSDeson: crate::XmlValue::read_value(&_value["VICMSDeson"])?,
            VFCP: crate::XmlValue::read_value(&_value["VFCP"])?,
            VBCST: crate::XmlValue::read_value(&_value["VBCST"])?,
            VST: crate::XmlValue::read_value(&_value["VST"])?,
            VFCPST: crate::XmlValue::read_value(&_value["VFCPST"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("VICMS".to_owned(), crate::XmlValue::write_value(&self.VICMS));
        fields.insert("VICMSDeson".to_owned(), crate::XmlValue::write_value(&self.VICMSDeson));
        fields.insert("VFCP".to_owned(), crate::XmlValue::write_value(&self.VFCP));
        fields.insert("VBCST".to_owned(), crate::XmlValue::write_value(&self.VBCST));
        fields.insert("VST".to_owned(), crate::XmlValue::write_value(&self.VST));
        fields.insert("VFCPST".to_owned(), crate::XmlValue::write_value(&self.VFCPST));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eTotalVRetTribTot {
    pub VRetPIS: TDec1302,
    pub VRetCOFINS: TDec1302,
    pub VRetCSLL: TDec1302,
    pub VIRRF: TDec1302,
}
impl crate::XmlValue for TNF3eInfNF3eTotalVRetTribTot {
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
pub struct TNF3eInfNF3eTotal {
    pub VProd: TDec1302,
    pub VProdLiq: std::option::Option<std::boxed::Box<TDec1302>>,
    pub ICMSTot: TNF3eInfNF3eTotalICMSTot,
    pub VRetTribTot: TNF3eInfNF3eTotalVRetTribTot,
    pub VCOFINS: TDec1302,
    pub VCOFINSEfet: TDec1302,
    pub VPIS: TDec1302,
    pub VPISEfet: TDec1302,
    pub VNF: TDec1302,
    pub IBSCBSTot: std::option::Option<std::boxed::Box<TIBSCBSTot>>,
    pub VTotDFe: std::option::Option<std::boxed::Box<TDec1302>>,
}
impl crate::XmlValue for TNF3eInfNF3eTotal {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VProd: crate::XmlValue::read_value(&_value["VProd"])?,
            VProdLiq: crate::XmlValue::read_value(&_value["VProdLiq"])?,
            ICMSTot: crate::XmlValue::read_value(&_value["ICMSTot"])?,
            VRetTribTot: crate::XmlValue::read_value(&_value["VRetTribTot"])?,
            VCOFINS: crate::XmlValue::read_value(&_value["VCOFINS"])?,
            VCOFINSEfet: crate::XmlValue::read_value(&_value["VCOFINSEfet"])?,
            VPIS: crate::XmlValue::read_value(&_value["VPIS"])?,
            VPISEfet: crate::XmlValue::read_value(&_value["VPISEfet"])?,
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
        fields.insert("VRetTribTot".to_owned(), crate::XmlValue::write_value(&self.VRetTribTot));
        fields.insert("VCOFINS".to_owned(), crate::XmlValue::write_value(&self.VCOFINS));
        fields.insert("VCOFINSEfet".to_owned(), crate::XmlValue::write_value(&self.VCOFINSEfet));
        fields.insert("VPIS".to_owned(), crate::XmlValue::write_value(&self.VPIS));
        fields.insert("VPISEfet".to_owned(), crate::XmlValue::write_value(&self.VPISEfet));
        fields.insert("VNF".to_owned(), crate::XmlValue::write_value(&self.VNF));
        fields.insert("IBSCBSTot".to_owned(), crate::XmlValue::write_value(&self.IBSCBSTot));
        fields.insert("VTotDFe".to_owned(), crate::XmlValue::write_value(&self.VTotDFe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3ePgtoVinc {
    pub Pgto: std::vec::Vec<TPagamentoRTC>,
}
impl crate::XmlValue for TNF3eInfNF3ePgtoVinc {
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
pub struct TNF3eInfNF3eGFatGPIX {
    pub URLQRCodePIX: std::string::String,
}
impl crate::XmlValue for TNF3eInfNF3eGFatGPIX {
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
pub struct TNF3eInfNF3eGFat {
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
    pub GPIX: std::option::Option<std::boxed::Box<TNF3eInfNF3eGFatGPIX>>,
}
impl crate::XmlValue for TNF3eInfNF3eGFat {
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
pub struct TNF3eInfNF3eAutXML {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
}
impl crate::XmlValue for TNF3eInfNF3eAutXML {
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
pub struct TNF3eInfNF3eInfAdic {
    pub InfAdFisco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfCpl: std::vec::Vec<std::string::String>,
}
impl crate::XmlValue for TNF3eInfNF3eInfAdic {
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
pub struct TNF3eInfNF3e {
    pub Versao: TVerNF3e,
    pub ID: std::string::String,
    pub Ide: TNF3eInfNF3eIde,
    pub Emit: TNF3eInfNF3eEmit,
    pub Dest: TNF3eInfNF3eDest,
    pub Acessante: TNF3eInfNF3eAcessante,
    pub GSub: std::option::Option<std::boxed::Box<TNF3eInfNF3eGSub>>,
    pub GJudic: std::option::Option<std::boxed::Box<TNF3eInfNF3eGJudic>>,
    pub GGrContrat: std::vec::Vec<TNF3eInfNF3eGGrContrat>,
    pub GMed: std::vec::Vec<TNF3eInfNF3eGMed>,
    pub GSCEE: std::option::Option<std::boxed::Box<TNF3eInfNF3eGSCEE>>,
    pub NFdet: std::vec::Vec<TNF3eInfNF3eNFdet>,
    pub Total: TNF3eInfNF3eTotal,
    pub PgtoVinc: std::option::Option<std::boxed::Box<TNF3eInfNF3ePgtoVinc>>,
    pub GFat: TNF3eInfNF3eGFat,
    pub GANEEL: TANEEL,
    pub AutXML: std::vec::Vec<TNF3eInfNF3eAutXML>,
    pub InfAdic: std::option::Option<std::boxed::Box<TNF3eInfNF3eInfAdic>>,
    pub GRespTec: std::option::Option<std::boxed::Box<TRespTec>>,
}
impl crate::XmlValue for TNF3eInfNF3e {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            Ide: crate::XmlValue::read_value(&_value["Ide"])?,
            Emit: crate::XmlValue::read_value(&_value["Emit"])?,
            Dest: crate::XmlValue::read_value(&_value["Dest"])?,
            Acessante: crate::XmlValue::read_value(&_value["Acessante"])?,
            GSub: crate::XmlValue::read_value(&_value["GSub"])?,
            GJudic: crate::XmlValue::read_value(&_value["GJudic"])?,
            GGrContrat: crate::XmlValue::read_value(&_value["GGrContrat"])?,
            GMed: crate::XmlValue::read_value(&_value["GMed"])?,
            GSCEE: crate::XmlValue::read_value(&_value["GSCEE"])?,
            NFdet: crate::XmlValue::read_value(&_value["NFdet"])?,
            Total: crate::XmlValue::read_value(&_value["Total"])?,
            PgtoVinc: crate::XmlValue::read_value(&_value["PgtoVinc"])?,
            GFat: crate::XmlValue::read_value(&_value["GFat"])?,
            GANEEL: crate::XmlValue::read_value(&_value["GANEEL"])?,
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
        fields.insert("Acessante".to_owned(), crate::XmlValue::write_value(&self.Acessante));
        fields.insert("GSub".to_owned(), crate::XmlValue::write_value(&self.GSub));
        fields.insert("GJudic".to_owned(), crate::XmlValue::write_value(&self.GJudic));
        fields.insert("GGrContrat".to_owned(), crate::XmlValue::write_value(&self.GGrContrat));
        fields.insert("GMed".to_owned(), crate::XmlValue::write_value(&self.GMed));
        fields.insert("GSCEE".to_owned(), crate::XmlValue::write_value(&self.GSCEE));
        fields.insert("NFdet".to_owned(), crate::XmlValue::write_value(&self.NFdet));
        fields.insert("Total".to_owned(), crate::XmlValue::write_value(&self.Total));
        fields.insert("PgtoVinc".to_owned(), crate::XmlValue::write_value(&self.PgtoVinc));
        fields.insert("GFat".to_owned(), crate::XmlValue::write_value(&self.GFat));
        fields.insert("GANEEL".to_owned(), crate::XmlValue::write_value(&self.GANEEL));
        fields.insert("AutXML".to_owned(), crate::XmlValue::write_value(&self.AutXML));
        fields.insert("InfAdic".to_owned(), crate::XmlValue::write_value(&self.InfAdic));
        fields.insert("GRespTec".to_owned(), crate::XmlValue::write_value(&self.GRespTec));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3eInfNF3eSupl {
    pub QRCodNF3e: std::string::String,
}
impl crate::XmlValue for TNF3eInfNF3eSupl {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QRCodNF3e: crate::XmlValue::read_value(&_value["QRCodNF3e"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QRCodNF3e".to_owned(), crate::XmlValue::write_value(&self.QRCodNF3e));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNF3e {
    pub InfNF3e: TNF3eInfNF3e,
    pub InfNF3eSupl: TNF3eInfNF3eSupl,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TNF3e {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfNF3e: crate::XmlValue::read_value(&_value["InfNF3e"])?,
            InfNF3eSupl: crate::XmlValue::read_value(&_value["InfNF3eSupl"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfNF3e".to_owned(), crate::XmlValue::write_value(&self.InfNF3e));
        fields.insert("InfNF3eSupl".to_owned(), crate::XmlValue::write_value(&self.InfNF3eSupl));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
pub type TNSU = std::string::String;
pub type TOperCompraGov = std::string::String;
pub type TOrigemQtd = std::string::String;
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
pub type TPartComp = std::string::String;
pub type TPosTarSimples = std::string::String;
pub type TPosTarifCompleto = std::string::String;
pub type TProcEmi = std::string::String;
pub type TProcesso = std::string::String;
pub type TProt = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TProtNF3eInfProt {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub TpAmb: TAmb,
    pub VerAplic: TVerAplic,
    pub ChNF3e: TChDFe,
    pub DhRecbto: TDateTimeUTC,
    pub NProt: std::option::Option<std::boxed::Box<TProt>>,
    pub DigVal: std::option::Option<std::boxed::Box<DigestValueType>>,
    pub CStat: std::string::String,
    pub XMotivo: TMotivo,
}
impl crate::XmlValue for TProtNF3eInfProt {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            ChNF3e: crate::XmlValue::read_value(&_value["ChNF3e"])?,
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
        fields.insert("ChNF3e".to_owned(), crate::XmlValue::write_value(&self.ChNF3e));
        fields.insert("DhRecbto".to_owned(), crate::XmlValue::write_value(&self.DhRecbto));
        fields.insert("NProt".to_owned(), crate::XmlValue::write_value(&self.NProt));
        fields.insert("DigVal".to_owned(), crate::XmlValue::write_value(&self.DigVal));
        fields.insert("CStat".to_owned(), crate::XmlValue::write_value(&self.CStat));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TProtNF3eInfFisco {
    pub CMsg: std::string::String,
    pub XMsg: TMotivo,
}
impl crate::XmlValue for TProtNF3eInfFisco {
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
pub struct TProtNF3e {
    pub Versao: TVerNF3e,
    pub InfProt: TProtNF3eInfProt,
    pub InfFisco: std::option::Option<std::boxed::Box<TProtNF3eInfFisco>>,
    pub Signature: std::option::Option<std::boxed::Box<SignatureType>>,
}
impl crate::XmlValue for TProtNF3e {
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
pub struct TRetEnviNF3eInfRec {
    pub NRec: TRec,
    pub DhRecbto: TDateTimeUTC,
    pub TMed: std::string::String,
}
impl crate::XmlValue for TRetEnviNF3eInfRec {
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
pub struct TRetEnviNF3e {
    pub Versao: TVerNF3e,
    pub TpAmb: TAmb,
    pub CUF: TCodUFIBGE,
    pub VerAplic: TVerAplic,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub InfRec: std::option::Option<std::boxed::Box<TRetEnviNF3eInfRec>>,
}
impl crate::XmlValue for TRetEnviNF3e {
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
pub struct TRetNF3e {
    pub Versao: TVerNF3e,
    pub TpAmb: TAmb,
    pub CUF: TCodUFIBGE,
    pub VerAplic: TVerAplic,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub ProtNF3e: std::option::Option<std::boxed::Box<TProtNF3e>>,
}
impl crate::XmlValue for TRetNF3e {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            ProtNF3e: crate::XmlValue::read_value(&_value["ProtNF3e"])?,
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
        fields.insert("ProtNF3e".to_owned(), crate::XmlValue::write_value(&self.ProtNF3e));
        serde_json::Value::Object(fields)
    }
}
pub type TSegCodBarra = std::string::String;
pub type TSerie = std::string::String;
pub type TServ = std::string::String;
pub type TStat = std::string::String;
pub type TString = std::string::String;
pub type TStringRTC = std::string::String;
pub type TSubClasse = std::string::String;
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
pub type TUMed = std::string::String;
pub type TUMedItem = std::string::String;
pub type TUF = std::string::String;
pub type TUFSemEX = std::string::String;
pub type TVerAplic = std::string::String;
pub type TVerNF3e = std::string::String;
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
pub struct NF3eProcContent {
    pub Versao: TVerNF3e,
    pub IpTransmissor: std::option::Option<std::boxed::Box<TIPv4>>,
    pub NPortaCon: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DhConexao: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub NF3e: TNF3e,
    pub ProtNF3e: TProtNF3e,
}
impl crate::XmlValue for NF3eProcContent {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            IpTransmissor: crate::XmlValue::read_value(&_value["IpTransmissor"])?,
            NPortaCon: crate::XmlValue::read_value(&_value["NPortaCon"])?,
            DhConexao: crate::XmlValue::read_value(&_value["DhConexao"])?,
            NF3e: crate::XmlValue::read_value(&_value["NF3e"])?,
            ProtNF3e: crate::XmlValue::read_value(&_value["ProtNF3e"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("IpTransmissor".to_owned(), crate::XmlValue::write_value(&self.IpTransmissor));
        fields.insert("NPortaCon".to_owned(), crate::XmlValue::write_value(&self.NPortaCon));
        fields.insert("DhConexao".to_owned(), crate::XmlValue::write_value(&self.DhConexao));
        fields.insert("NF3e".to_owned(), crate::XmlValue::write_value(&self.NF3e));
        fields.insert("ProtNF3e".to_owned(), crate::XmlValue::write_value(&self.ProtNF3e));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct NF3eProc {
    pub XMLName: std::string::String,
    pub Content: NF3eProcContent,
}
impl crate::XmlValue for NF3eProc {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"NF3eProc":[["XMLName","http://www.portalfiscal.inf.br/nf3e nf3eProc","string",false],["Content","","NF3eProcContent",false]],"NF3eProcContent":[["Versao","versao,attr","TVerNF3e",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","TDateTimeUTC",false],["NF3e","http://www.portalfiscal.inf.br/nf3e NF3e","TNF3e",false],["ProtNF3e","http://www.portalfiscal.inf.br/nf3e protNF3e","TProtNF3e",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TALCZFMCBS":[["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nf3e pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nf3e vTribRegCBS","TDec1302RTC",false]],"TALCZFMCBSNFe":[["TpALCZFMCBS","http://www.portalfiscal.inf.br/nf3e tpALCZFMCBS","string",false],["NProcSuframa","http://www.portalfiscal.inf.br/nf3e nProcSuframa,omitempty","string",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nf3e pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nf3e vTribRegCBS","TDec1302RTC",false]],"TANEEL":[["GHistFat","http://www.portalfiscal.inf.br/nf3e gHistFat,omitempty","TANEELGHistFat",true]],"TANEELGHistFat":[["XGrandFat","http://www.portalfiscal.inf.br/nf3e xGrandFat","string",false],["GGrandFat","http://www.portalfiscal.inf.br/nf3e gGrandFat,omitempty","TANEELGHistFatGGrandFat",true]],"TANEELGHistFatGGrandFat":[["CompetFat","http://www.portalfiscal.inf.br/nf3e CompetFat","TCompet",false],["VFat","http://www.portalfiscal.inf.br/nf3e vFat","TDec13021304",false],["UMed","http://www.portalfiscal.inf.br/nf3e uMed","TUMed",false],["QtdDias","http://www.portalfiscal.inf.br/nf3e qtdDias","string",false]],"TAjusteCompet":[["CompetApur","http://www.portalfiscal.inf.br/nf3e competApur","TCompetApur",false],["VIBS","http://www.portalfiscal.inf.br/nf3e vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nf3e vCBS","TDec1302RTC",false]],"TCIBS":[["VBC","http://www.portalfiscal.inf.br/nf3e vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nf3e gIBSUF","TCIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nf3e gIBSMun","TCIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nf3e vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nf3e gCBS","TCIBSGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nf3e gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nf3e gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSGCBS":[["PCBS","http://www.portalfiscal.inf.br/nf3e pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nf3e gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nf3e gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nf3e gALCZFMCBS,omitempty","TALCZFMCBS",false],["VCBS","http://www.portalfiscal.inf.br/nf3e vCBS","TDec1302RTC",false]],"TCIBSGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nf3e pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nf3e gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nf3e gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nf3e vIBSMun","TDec1302RTC",false]],"TCIBSGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nf3e pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nf3e gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nf3e gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nf3e vIBSUF","TDec1302RTC",false]],"TCIBSNFe":[["VBC","http://www.portalfiscal.inf.br/nf3e vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nf3e gIBSUF","TCIBSNFeGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nf3e gIBSMun","TCIBSNFeGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nf3e vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nf3e gCBS","TCIBSNFeGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nf3e gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nf3e gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSNFeGCBS":[["PCBS","http://www.portalfiscal.inf.br/nf3e pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nf3e gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nf3e gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nf3e gALCZFMCBS,omitempty","TALCZFMCBSNFe",false],["VCBS","http://www.portalfiscal.inf.br/nf3e vCBS","TDec1302RTC",false]],"TCIBSNFeGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nf3e pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nf3e gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nf3e gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nf3e vIBSMun","TDec1302RTC",false]],"TCIBSNFeGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nf3e pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nf3e gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nf3e gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nf3e vIBSUF","TDec1302RTC",false]],"TCompraGov":[["TpEnteGov","http://www.portalfiscal.inf.br/nf3e tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nf3e pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nf3e tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nf3e refDFeAnt,omitempty","TChDFeRTC",true]],"TCompraGovReduzido":[["TpEnteGov","http://www.portalfiscal.inf.br/nf3e tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nf3e pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nf3e tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nf3e refDFeAnt,omitempty","TChDFeRTC",true]],"TCredPres":[["PCredPres","http://www.portalfiscal.inf.br/nf3e pCredPres","TDec030204RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nf3e vCredPres,omitempty","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nf3e vCredPresCondSus,omitempty","TDec1302RTC",false]],"TCredPresIBSZFM":[["CompetApur","http://www.portalfiscal.inf.br/nf3e competApur","TCompetApur",false],["TpCredPresIBSZFM","http://www.portalfiscal.inf.br/nf3e tpCredPresIBSZFM","TTpCredPresIBSZFM",false],["VCredPresIBSZFM","http://www.portalfiscal.inf.br/nf3e vCredPresIBSZFM","TDec1302RTC",false]],"TCredPresOper":[["VBCCredPres","http://www.portalfiscal.inf.br/nf3e vBCCredPres","TDec1302RTC",false],["CCredPres","http://www.portalfiscal.inf.br/nf3e cCredPres","TcCredPres",false],["GIBSCredPres","http://www.portalfiscal.inf.br/nf3e gIBSCredPres,omitempty","TCredPres",false],["GCBSCredPres","http://www.portalfiscal.inf.br/nf3e gCBSCredPres,omitempty","TCredPres",false]],"TDevTrib":[["PDevTrib","http://www.portalfiscal.inf.br/nf3e pDevTrib,omitempty","TDec030204RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nf3e vDevTrib","TDec1302RTC",false]],"TDif":[["PDif","http://www.portalfiscal.inf.br/nf3e pDif","TDec030204RTC",false],["VDif","http://www.portalfiscal.inf.br/nf3e vDif","TDec1302RTC",false]],"TEmpresaSoft":[["CNPJ","http://www.portalfiscal.inf.br/nf3e CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nf3e CPF,omitempty","TCPF",false],["XContato","http://www.portalfiscal.inf.br/nf3e xContato","string",false],["Email","http://www.portalfiscal.inf.br/nf3e email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/nf3e fone","string",false]],"TEndeEmi":[["XLgr","http://www.portalfiscal.inf.br/nf3e xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nf3e nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nf3e xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nf3e xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nf3e cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nf3e xMun","string",false],["CEP","http://www.portalfiscal.inf.br/nf3e CEP","string",false],["UF","http://www.portalfiscal.inf.br/nf3e UF","TUFSemEX",false],["Fone","http://www.portalfiscal.inf.br/nf3e fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nf3e email,omitempty","TEmail",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/nf3e xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nf3e nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nf3e xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nf3e xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nf3e cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nf3e xMun","string",false],["CEP","http://www.portalfiscal.inf.br/nf3e CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/nf3e UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/nf3e cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/nf3e xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/nf3e fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nf3e email,omitempty","TEmail",false]],"TEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nf3e vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nf3e vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nf3e vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nf3e gIBS,omitempty","TIBSCBSMonoTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nf3e gCBS,omitempty","TIBSCBSMonoTotGCBS",false],["GMono","http://www.portalfiscal.inf.br/nf3e gMono,omitempty","TIBSCBSMonoTotGMono",false],["GEstornoCred","http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty","TIBSCBSMonoTotGEstornoCred",false]],"TIBSCBSMonoTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nf3e vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nf3e vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nf3e vCBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nf3e vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nf3e vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nf3e vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nf3e vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nf3e gIBSUF","TIBSCBSMonoTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nf3e gIBSMun","TIBSCBSMonoTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nf3e vIBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nf3e vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nf3e vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nf3e vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nf3e vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nf3e vIBSMun","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nf3e vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nf3e vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nf3e vIBSUF","TDec1302RTC",false]],"TIBSCBSMonoTotGMono":[["VIBSMono","http://www.portalfiscal.inf.br/nf3e vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nf3e vCBSMono","TDec1302RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nf3e vIBSMonoReten","TDec1302RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nf3e vCBSMonoReten","TDec1302RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/nf3e vIBSMonoRet","TDec1302RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/nf3e vCBSMonoRet","TDec1302RTC",false]],"TIBSCBSTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nf3e vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nf3e gIBS","TIBSCBSTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nf3e gCBS","TIBSCBSTotGCBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty","TIBSCBSTotGEstornoCred",false]],"TIBSCBSTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nf3e vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nf3e vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nf3e vCBS","TDec1302RTC",false]],"TIBSCBSTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nf3e vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nf3e vCBSEstCred","TDec1302RTC",false]],"TIBSCBSTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nf3e gIBSUF","TIBSCBSTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nf3e gIBSMun","TIBSCBSTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nf3e vIBS","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nf3e vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nf3e vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nf3e vIBSMun","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nf3e vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nf3e vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nf3e vIBSUF","TDec1302RTC",false]],"TIS":[["CSTIS","http://www.portalfiscal.inf.br/nf3e CSTIS","TCST",false],["CClassTribIS","http://www.portalfiscal.inf.br/nf3e cClassTribIS","TcClassTrib",false],["VBCIS","http://www.portalfiscal.inf.br/nf3e vBCIS,omitempty","TDec1302RTC",false],["PIS","http://www.portalfiscal.inf.br/nf3e pIS,omitempty","TDec030204RTC",false],["AdRemIS","http://www.portalfiscal.inf.br/nf3e adRemIS,omitempty","TDec030204RTC",false],["UTrib","http://www.portalfiscal.inf.br/nf3e uTrib,omitempty","string",false],["QTrib","http://www.portalfiscal.inf.br/nf3e qTrib,omitempty","TDec1104OpRTC",false],["VIS","http://www.portalfiscal.inf.br/nf3e vIS,omitempty","TDec1302RTC",false]],"TISTot":[["VIS","http://www.portalfiscal.inf.br/nf3e vIS","TDec1302RTC",false]],"TImp":[["ICMS00","http://www.portalfiscal.inf.br/nf3e ICMS00,omitempty","TImpICMS00",false],["ICMS10","http://www.portalfiscal.inf.br/nf3e ICMS10,omitempty","TImpICMS10",false],["ICMS20","http://www.portalfiscal.inf.br/nf3e ICMS20,omitempty","TImpICMS20",false],["ICMS40","http://www.portalfiscal.inf.br/nf3e ICMS40,omitempty","TImpICMS40",false],["ICMS51","http://www.portalfiscal.inf.br/nf3e ICMS51,omitempty","TImpICMS51",false],["ICMS60","http://www.portalfiscal.inf.br/nf3e ICMS60,omitempty","TImpICMS60",false],["ICMS90","http://www.portalfiscal.inf.br/nf3e ICMS90,omitempty","TImpICMS90",false],["GICMSPrevistoPagtoAntecip","http://www.portalfiscal.inf.br/nf3e gICMSPrevistoPagtoAntecip,omitempty","TImpGICMSPrevistoPagtoAntecip",false],["IndSemCST","http://www.portalfiscal.inf.br/nf3e indSemCST,omitempty","string",false],["PIS","http://www.portalfiscal.inf.br/nf3e PIS,omitempty","TImpPIS",false],["PISEfet","http://www.portalfiscal.inf.br/nf3e PISEfet,omitempty","TImpPISEfet",false],["COFINS","http://www.portalfiscal.inf.br/nf3e COFINS,omitempty","TImpCOFINS",false],["COFINSEfet","http://www.portalfiscal.inf.br/nf3e COFINSEfet,omitempty","TImpCOFINSEfet",false],["RetTrib","http://www.portalfiscal.inf.br/nf3e retTrib,omitempty","TImpRetTrib",false],["IBSCBS","http://www.portalfiscal.inf.br/nf3e IBSCBS,omitempty","TTribNF3e",false]],"TImpCOFINS":[["CST","http://www.portalfiscal.inf.br/nf3e CST","string",false],["VBC","http://www.portalfiscal.inf.br/nf3e vBC","TDec1302",false],["PCOFINS","http://www.portalfiscal.inf.br/nf3e pCOFINS","TDec0302a04",false],["VCOFINS","http://www.portalfiscal.inf.br/nf3e vCOFINS","TDec1302",false]],"TImpCOFINSEfet":[["VBCCOFINSEfet","http://www.portalfiscal.inf.br/nf3e vBCCOFINSEfet","TDec1302",false],["PCOFINSEfet","http://www.portalfiscal.inf.br/nf3e pCOFINSEfet","TDec0302a04",false],["VCOFINSEfet","http://www.portalfiscal.inf.br/nf3e vCOFINSEfet","TDec1302",false]],"TImpGICMSPrevistoPagtoAntecip":[["VICMSPrevisto","http://www.portalfiscal.inf.br/nf3e vICMSPrevisto","TDec1302",false]],"TImpICMS00":[["CST","http://www.portalfiscal.inf.br/nf3e CST","string",false],["VBC","http://www.portalfiscal.inf.br/nf3e vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nf3e pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nf3e vICMS","TDec1302",false],["PFCP","http://www.portalfiscal.inf.br/nf3e pFCP,omitempty","TDec0302a04Opc",false],["VFCP","http://www.portalfiscal.inf.br/nf3e vFCP,omitempty","TDec1302",false]],"TImpICMS10":[["CST","http://www.portalfiscal.inf.br/nf3e CST","string",false],["VBCST","http://www.portalfiscal.inf.br/nf3e vBCST","TDec1302",false],["PICMSST","http://www.portalfiscal.inf.br/nf3e pICMSST","TDec0302",false],["VICMSST","http://www.portalfiscal.inf.br/nf3e vICMSST","TDec1302",false],["PFCPST","http://www.portalfiscal.inf.br/nf3e pFCPST,omitempty","TDec0302a04Opc",false],["VFCPST","http://www.portalfiscal.inf.br/nf3e vFCPST,omitempty","TDec1302",false]],"TImpICMS20":[["CST","http://www.portalfiscal.inf.br/nf3e CST","string",false],["PRedBC","http://www.portalfiscal.inf.br/nf3e pRedBC","TDec0302Opc",false],["VBC","http://www.portalfiscal.inf.br/nf3e vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nf3e pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nf3e vICMS","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nf3e cBenef,omitempty","string",false],["PFCP","http://www.portalfiscal.inf.br/nf3e pFCP,omitempty","TDec0302a04Opc",false],["VFCP","http://www.portalfiscal.inf.br/nf3e vFCP,omitempty","TDec1302",false]],"TImpICMS40":[["CST","http://www.portalfiscal.inf.br/nf3e CST","string",false],["VICMSDeson","http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nf3e cBenef,omitempty","string",false]],"TImpICMS51":[["CST","http://www.portalfiscal.inf.br/nf3e CST","string",false],["VICMSDeson","http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nf3e cBenef,omitempty","string",false]],"TImpICMS60":[["CST","http://www.portalfiscal.inf.br/nf3e CST","string",false],["VBCSTRet","http://www.portalfiscal.inf.br/nf3e vBCSTRet,omitempty","TDec1302",false],["PICMSSTRet","http://www.portalfiscal.inf.br/nf3e pICMSSTRet,omitempty","TDec0302a04Opc",false],["VICMSSubstituto","http://www.portalfiscal.inf.br/nf3e vICMSSubstituto,omitempty","TDec1302",false],["VICMSSTRet","http://www.portalfiscal.inf.br/nf3e vICMSSTRet,omitempty","TDec1302",false],["VBCFCPSTRet","http://www.portalfiscal.inf.br/nf3e vBCFCPSTRet,omitempty","TDec1302",false],["PFCPSTRet","http://www.portalfiscal.inf.br/nf3e pFCPSTRet,omitempty","TDec0302a04Opc",false],["VFCPSTRet","http://www.portalfiscal.inf.br/nf3e vFCPSTRet,omitempty","TDec1302",false],["PRedBCEfet","http://www.portalfiscal.inf.br/nf3e pRedBCEfet,omitempty","TDec0302a04Opc",false],["VBCEfet","http://www.portalfiscal.inf.br/nf3e vBCEfet,omitempty","TDec1302",false],["PICMSEfet","http://www.portalfiscal.inf.br/nf3e pICMSEfet,omitempty","TDec0302a04Opc",false],["VICMSEfet","http://www.portalfiscal.inf.br/nf3e vICMSEfet,omitempty","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nf3e cBenef,omitempty","string",false]],"TImpICMS90":[["CST","http://www.portalfiscal.inf.br/nf3e CST","string",false],["VBC","http://www.portalfiscal.inf.br/nf3e vBC,omitempty","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nf3e pICMS,omitempty","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nf3e vICMS,omitempty","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nf3e cBenef,omitempty","string",false],["PFCP","http://www.portalfiscal.inf.br/nf3e pFCP,omitempty","TDec0302a04Opc",false],["VFCP","http://www.portalfiscal.inf.br/nf3e vFCP,omitempty","TDec1302",false]],"TImpPIS":[["CST","http://www.portalfiscal.inf.br/nf3e CST","string",false],["VBC","http://www.portalfiscal.inf.br/nf3e vBC","TDec1302",false],["PPIS","http://www.portalfiscal.inf.br/nf3e pPIS","TDec0302a04",false],["VPIS","http://www.portalfiscal.inf.br/nf3e vPIS","TDec1302",false]],"TImpPISEfet":[["VBCPISEfet","http://www.portalfiscal.inf.br/nf3e vBCPISEfet","TDec1302",false],["PPISEfet","http://www.portalfiscal.inf.br/nf3e pPISEfet","TDec0302a04",false],["VPISEfet","http://www.portalfiscal.inf.br/nf3e vPISEfet","TDec1302",false]],"TImpRetTrib":[["VRetPIS","http://www.portalfiscal.inf.br/nf3e vRetPIS","TDec13021308",false],["VRetCOFINS","http://www.portalfiscal.inf.br/nf3e vRetCofins","TDec13021308",false],["VRetCSLL","http://www.portalfiscal.inf.br/nf3e vRetCSLL","TDec13021308",false],["VBCIRRF","http://www.portalfiscal.inf.br/nf3e vBCIRRF","TDec13021308",false],["VIRRF","http://www.portalfiscal.inf.br/nf3e vIRRF","TDec13021308",false]],"TMedida":[["TpGrMed","http://www.portalfiscal.inf.br/nf3e tpGrMed","TGrMed",false],["CPosTarif","http://www.portalfiscal.inf.br/nf3e cPosTarif","TPosTarifCompleto",false],["UMed","http://www.portalfiscal.inf.br/nf3e uMed","TUMed",false],["VMedAnt","http://www.portalfiscal.inf.br/nf3e vMedAnt","TDec13021304",false],["VMedAtu","http://www.portalfiscal.inf.br/nf3e vMedAtu","TDec13021304",false],["VConst","http://www.portalfiscal.inf.br/nf3e vConst","TDec13021306",false],["VMed","http://www.portalfiscal.inf.br/nf3e vMed","TDec13021304",false],["PPerdaTran","http://www.portalfiscal.inf.br/nf3e pPerdaTran,omitempty","TDec0302",false],["VMedPerdaTran","http://www.portalfiscal.inf.br/nf3e vMedPerdaTran,omitempty","TDec13021304",false],["VMedPerdaTec","http://www.portalfiscal.inf.br/nf3e vMedPerdaTec,omitempty","TDec13021304",false]],"TMonofasia":[["GMonoPadrao","http://www.portalfiscal.inf.br/nf3e gMonoPadrao,omitempty","TMonofasiaGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/nf3e gMonoReten,omitempty","TMonofasiaGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/nf3e gMonoRet,omitempty","TMonofasiaGMonoRet",false],["GMonoDif","http://www.portalfiscal.inf.br/nf3e gMonoDif,omitempty","TMonofasiaGMonoDif",false],["VTotIBSMonoItem","http://www.portalfiscal.inf.br/nf3e vTotIBSMonoItem","TDec1302RTC",false],["VTotCBSMonoItem","http://www.portalfiscal.inf.br/nf3e vTotCBSMonoItem","TDec1302RTC",false]],"TMonofasiaGMonoDif":[["PDifIBS","http://www.portalfiscal.inf.br/nf3e pDifIBS","TDec030204RTC",false],["VIBSMonoDif","http://www.portalfiscal.inf.br/nf3e vIBSMonoDif","TDec1302RTC",false],["PDifCBS","http://www.portalfiscal.inf.br/nf3e pDifCBS","TDec030204RTC",false],["VCBSMonoDif","http://www.portalfiscal.inf.br/nf3e vCBSMonoDif","TDec1302RTC",false]],"TMonofasiaGMonoPadrao":[["QBCMono","http://www.portalfiscal.inf.br/nf3e qBCMono","TDec1104RTC",false],["AdRemIBS","http://www.portalfiscal.inf.br/nf3e adRemIBS","TDec030204RTC",false],["AdRemCBS","http://www.portalfiscal.inf.br/nf3e adRemCBS","TDec030204RTC",false],["VIBSMono","http://www.portalfiscal.inf.br/nf3e vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nf3e vCBSMono","TDec1302RTC",false]],"TMonofasiaGMonoRet":[["QBCMonoRet","http://www.portalfiscal.inf.br/nf3e qBCMonoRet","TDec1104RTC",false],["AdRemIBSRet","http://www.portalfiscal.inf.br/nf3e adRemIBSRet","TDec030204RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/nf3e vIBSMonoRet","TDec1302RTC",false],["AdRemCBSRet","http://www.portalfiscal.inf.br/nf3e adRemCBSRet","TDec030204RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/nf3e vCBSMonoRet","TDec1302RTC",false]],"TMonofasiaGMonoReten":[["QBCMonoReten","http://www.portalfiscal.inf.br/nf3e qBCMonoReten","TDec1104RTC",false],["AdRemIBSReten","http://www.portalfiscal.inf.br/nf3e adRemIBSReten","TDec030204RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nf3e vIBSMonoReten","TDec1302RTC",false],["AdRemCBSReten","http://www.portalfiscal.inf.br/nf3e adRemCBSReten","TDec030204RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nf3e vCBSMonoReten","TDec1302RTC",false]],"TNF3e":[["InfNF3e","http://www.portalfiscal.inf.br/nf3e infNF3e","TNF3eInfNF3e",false],["InfNF3eSupl","http://www.portalfiscal.inf.br/nf3e infNF3eSupl","TNF3eInfNF3eSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TNF3eInfNF3e":[["Versao","versao,attr","TVerNF3e",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/nf3e ide","TNF3eInfNF3eIde",false],["Emit","http://www.portalfiscal.inf.br/nf3e emit","TNF3eInfNF3eEmit",false],["Dest","http://www.portalfiscal.inf.br/nf3e dest","TNF3eInfNF3eDest",false],["Acessante","http://www.portalfiscal.inf.br/nf3e acessante","TNF3eInfNF3eAcessante",false],["GSub","http://www.portalfiscal.inf.br/nf3e gSub,omitempty","TNF3eInfNF3eGSub",false],["GJudic","http://www.portalfiscal.inf.br/nf3e gJudic,omitempty","TNF3eInfNF3eGJudic",false],["GGrContrat","http://www.portalfiscal.inf.br/nf3e gGrContrat,omitempty","TNF3eInfNF3eGGrContrat",true],["GMed","http://www.portalfiscal.inf.br/nf3e gMed,omitempty","TNF3eInfNF3eGMed",true],["GSCEE","http://www.portalfiscal.inf.br/nf3e gSCEE,omitempty","TNF3eInfNF3eGSCEE",false],["NFdet","http://www.portalfiscal.inf.br/nf3e NFdet,omitempty","TNF3eInfNF3eNFdet",true],["Total","http://www.portalfiscal.inf.br/nf3e total","TNF3eInfNF3eTotal",false],["PgtoVinc","http://www.portalfiscal.inf.br/nf3e pgtoVinc,omitempty","TNF3eInfNF3ePgtoVinc",false],["GFat","http://www.portalfiscal.inf.br/nf3e gFat","TNF3eInfNF3eGFat",false],["GANEEL","http://www.portalfiscal.inf.br/nf3e gANEEL","TANEEL",false],["AutXML","http://www.portalfiscal.inf.br/nf3e autXML,omitempty","TNF3eInfNF3eAutXML",true],["InfAdic","http://www.portalfiscal.inf.br/nf3e infAdic,omitempty","TNF3eInfNF3eInfAdic",false],["GRespTec","http://www.portalfiscal.inf.br/nf3e gRespTec,omitempty","TRespTec",false]],"TNF3eInfNF3eAcessante":[["IDAcesso","http://www.portalfiscal.inf.br/nf3e idAcesso","string",false],["IDCodCliente","http://www.portalfiscal.inf.br/nf3e idCodCliente,omitempty","string",false],["TpAcesso","http://www.portalfiscal.inf.br/nf3e tpAcesso","TAcessante",false],["XNomeUC","http://www.portalfiscal.inf.br/nf3e xNomeUC,omitempty","string",false],["TpClasse","http://www.portalfiscal.inf.br/nf3e tpClasse,omitempty","TClasse",false],["TpSubClasse","http://www.portalfiscal.inf.br/nf3e tpSubClasse,omitempty","TSubClasse",false],["TpFase","http://www.portalfiscal.inf.br/nf3e tpFase","TFase",false],["TpGrpTensao","http://www.portalfiscal.inf.br/nf3e tpGrpTensao","TGrpTensao",false],["TpModTar","http://www.portalfiscal.inf.br/nf3e tpModTar","TModTar",false],["LatGPS","http://www.portalfiscal.inf.br/nf3e latGPS","TLatitude",false],["LongGPS","http://www.portalfiscal.inf.br/nf3e longGPS","TLongitude",false],["CodRoteiroLeitura","http://www.portalfiscal.inf.br/nf3e codRoteiroLeitura,omitempty","string",false]],"TNF3eInfNF3eAutXML":[["CNPJ","http://www.portalfiscal.inf.br/nf3e CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nf3e CPF,omitempty","TCPF",false]],"TNF3eInfNF3eDest":[["XNome","http://www.portalfiscal.inf.br/nf3e xNome","string",false],["CNPJ","http://www.portalfiscal.inf.br/nf3e CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/nf3e CPF,omitempty","TCPF",false],["IDOutros","http://www.portalfiscal.inf.br/nf3e idOutros,omitempty","string",false],["IndIEDest","http://www.portalfiscal.inf.br/nf3e indIEDest","TIndIEDest",false],["IE","http://www.portalfiscal.inf.br/nf3e IE,omitempty","TIeDest",false],["IM","http://www.portalfiscal.inf.br/nf3e IM,omitempty","string",false],["CNIS","http://www.portalfiscal.inf.br/nf3e cNIS,omitempty","string",false],["NB","http://www.portalfiscal.inf.br/nf3e NB,omitempty","string",false],["XNomeAdicional","http://www.portalfiscal.inf.br/nf3e xNomeAdicional,omitempty","string",false],["EnderDest","http://www.portalfiscal.inf.br/nf3e enderDest","TEndeEmi",false]],"TNF3eInfNF3eEmit":[["CNPJ","http://www.portalfiscal.inf.br/nf3e CNPJ","TCNPJ",false],["IE","http://www.portalfiscal.inf.br/nf3e IE","TIe",false],["XNome","http://www.portalfiscal.inf.br/nf3e xNome","string",false],["XFant","http://www.portalfiscal.inf.br/nf3e xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/nf3e enderEmit","TEndeEmi",false],["ISUFEmit","http://www.portalfiscal.inf.br/nf3e ISUFEmit,omitempty","string",false]],"TNF3eInfNF3eGFat":[["CompetFat","http://www.portalfiscal.inf.br/nf3e CompetFat","TCompet",false],["DVencFat","http://www.portalfiscal.inf.br/nf3e dVencFat","TData",false],["DApresFat","http://www.portalfiscal.inf.br/nf3e dApresFat,omitempty","TData",false],["DProxLeitura","http://www.portalfiscal.inf.br/nf3e dProxLeitura","TData",false],["NFat","http://www.portalfiscal.inf.br/nf3e nFat,omitempty","string",false],["CodBarras","http://www.portalfiscal.inf.br/nf3e codBarras","string",false],["CodDebAuto","http://www.portalfiscal.inf.br/nf3e codDebAuto,omitempty","string",false],["CodBanco","http://www.portalfiscal.inf.br/nf3e codBanco,omitempty","string",false],["CodAgencia","http://www.portalfiscal.inf.br/nf3e codAgencia,omitempty","string",false],["EnderCorresp","http://www.portalfiscal.inf.br/nf3e enderCorresp,omitempty","TEndeEmi",false],["GPIX","http://www.portalfiscal.inf.br/nf3e gPIX,omitempty","TNF3eInfNF3eGFatGPIX",false]],"TNF3eInfNF3eGFatGPIX":[["URLQRCodePIX","http://www.portalfiscal.inf.br/nf3e urlQRCodePIX","string",false]],"TNF3eInfNF3eGGrContrat":[["NContrat","nContrat,attr","string",false],["TpGrContrat","http://www.portalfiscal.inf.br/nf3e tpGrContrat","TGrContrat",false],["TpPosTar","http://www.portalfiscal.inf.br/nf3e tpPosTar","TPosTarSimples",false],["QUnidContrat","http://www.portalfiscal.inf.br/nf3e qUnidContrat","TDec13021306",false]],"TNF3eInfNF3eGJudic":[["ChNF3e","http://www.portalfiscal.inf.br/nf3e chNF3e","TChDFe",false]],"TNF3eInfNF3eGMed":[["NMed","nMed,attr","string",false],["IDMedidor","http://www.portalfiscal.inf.br/nf3e idMedidor","string",false],["DMedAnt","http://www.portalfiscal.inf.br/nf3e dMedAnt","TData",false],["DMedAtu","http://www.portalfiscal.inf.br/nf3e dMedAtu","TData",false]],"TNF3eInfNF3eGSCEE":[["TpPartComp","http://www.portalfiscal.inf.br/nf3e tpPartComp","TPartComp",false],["GConsumidor","http://www.portalfiscal.inf.br/nf3e gConsumidor,omitempty","TNF3eInfNF3eGSCEEGConsumidor",true],["GSaldoCred","http://www.portalfiscal.inf.br/nf3e gSaldoCred,omitempty","TNF3eInfNF3eGSCEEGSaldoCred",true],["GTipoSaldo","http://www.portalfiscal.inf.br/nf3e gTipoSaldo,omitempty","TNF3eInfNF3eGSCEEGTipoSaldo",true]],"TNF3eInfNF3eGSCEEGConsumidor":[["InnerXML",",innerxml","string",false]],"TNF3eInfNF3eGSCEEGSaldoCred":[["TpPosTar","http://www.portalfiscal.inf.br/nf3e tpPosTar","TPosTarSimples",false],["VSaldAnt","http://www.portalfiscal.inf.br/nf3e vSaldAnt","TDec11001104",false],["VCredExpirado","http://www.portalfiscal.inf.br/nf3e vCredExpirado","TDec11001104",false],["VSaldAtual","http://www.portalfiscal.inf.br/nf3e vSaldAtual","TDec11001104",false],["VCredExpirar","http://www.portalfiscal.inf.br/nf3e vCredExpirar,omitempty","TDec11001104",false],["CompetExpirar","http://www.portalfiscal.inf.br/nf3e CompetExpirar,omitempty","TCompet",false]],"TNF3eInfNF3eGSCEEGTipoSaldo":[["NTipoSaldo","nTipoSaldo,attr","string",false],["GSaldoCred","http://www.portalfiscal.inf.br/nf3e gSaldoCred,omitempty","TNF3eInfNF3eGSCEEGTipoSaldoGSaldoCred",true]],"TNF3eInfNF3eGSCEEGTipoSaldoGSaldoCred":[["TpPosTar","http://www.portalfiscal.inf.br/nf3e tpPosTar","TPosTarSimples",false],["VSaldAnt","http://www.portalfiscal.inf.br/nf3e vSaldAnt","TDec11001104",false],["VCredExpirado","http://www.portalfiscal.inf.br/nf3e vCredExpirado","TDec11001104",false],["VSaldAtual","http://www.portalfiscal.inf.br/nf3e vSaldAtual","TDec11001104",false],["VCredExpirar","http://www.portalfiscal.inf.br/nf3e vCredExpirar,omitempty","TDec11001104",false],["CompetExpirar","http://www.portalfiscal.inf.br/nf3e CompetExpirar,omitempty","TCompet",false]],"TNF3eInfNF3eGSub":[["ChNF3e","http://www.portalfiscal.inf.br/nf3e chNF3e,omitempty","TChDFe",false],["GNF","http://www.portalfiscal.inf.br/nf3e gNF,omitempty","TNF3eInfNF3eGSubGNF",false],["MotSub","http://www.portalfiscal.inf.br/nf3e motSub","TMotSub",false]],"TNF3eInfNF3eGSubGNF":[["CNPJ","http://www.portalfiscal.inf.br/nf3e CNPJ","TCNPJ",false],["Serie","http://www.portalfiscal.inf.br/nf3e serie","string",false],["NNF","http://www.portalfiscal.inf.br/nf3e nNF","TNF",false],["CompetEmis","http://www.portalfiscal.inf.br/nf3e CompetEmis","TCompet",false],["CompetApur","http://www.portalfiscal.inf.br/nf3e CompetApur","TCompet",false],["Hash115","http://www.portalfiscal.inf.br/nf3e hash115,omitempty","string",false]],"TNF3eInfNF3eIde":[["CUF","http://www.portalfiscal.inf.br/nf3e cUF","TCodUFIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/nf3e tpAmb","TAmb",false],["Mod","http://www.portalfiscal.inf.br/nf3e mod","TModNF3e",false],["Serie","http://www.portalfiscal.inf.br/nf3e serie","TSerie",false],["NNF","http://www.portalfiscal.inf.br/nf3e nNF","TNF",false],["CNF","http://www.portalfiscal.inf.br/nf3e cNF","string",false],["CDV","http://www.portalfiscal.inf.br/nf3e cDV","string",false],["DhEmi","http://www.portalfiscal.inf.br/nf3e dhEmi","TDateTimeUTC",false],["TpEmis","http://www.portalfiscal.inf.br/nf3e tpEmis","TtpEmis",false],["NSiteAutoriz","http://www.portalfiscal.inf.br/nf3e nSiteAutoriz","string",false],["CMunFG","http://www.portalfiscal.inf.br/nf3e cMunFG","TCodMunIBGE",false],["FinNF3e","http://www.portalfiscal.inf.br/nf3e finNF3e","TFinNF3e",false],["VerProc","http://www.portalfiscal.inf.br/nf3e verProc","string",false],["DhCont","http://www.portalfiscal.inf.br/nf3e dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/nf3e xJust,omitempty","string",false],["GCompraGov","http://www.portalfiscal.inf.br/nf3e gCompraGov,omitempty","TCompraGovReduzido",false],["TpPagAnt","http://www.portalfiscal.inf.br/nf3e tpPagAnt,omitempty","TPagAnt",false]],"TNF3eInfNF3eInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/nf3e infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/nf3e infCpl,omitempty","string",true]],"TNF3eInfNF3eNFdet":[["ChNF3eAnt","chNF3eAnt,attr,omitempty","TChDFe",false],["Mod6HashAnt","mod6HashAnt,attr,omitempty","Base64Binary",false],["Det","http://www.portalfiscal.inf.br/nf3e det,omitempty","TNF3eInfNF3eNFdetDet",true]],"TNF3eInfNF3eNFdetDet":[["NItem","nItem,attr","string",false],["GAjusteNF3eAnt","http://www.portalfiscal.inf.br/nf3e gAjusteNF3eAnt,omitempty","TNF3eInfNF3eNFdetDetGAjusteNF3eAnt",false],["DetItemAnt","http://www.portalfiscal.inf.br/nf3e detItemAnt,omitempty","TNF3eInfNF3eNFdetDetDetItemAnt",false],["DetItem","http://www.portalfiscal.inf.br/nf3e detItem,omitempty","TNF3eInfNF3eNFdetDetDetItem",false]],"TNF3eInfNF3eNFdetDetDetItem":[["NItemAnt","nItemAnt,attr,omitempty","string",false],["GTarif","http://www.portalfiscal.inf.br/nf3e gTarif,omitempty","TNF3eInfNF3eNFdetDetDetItemGTarif",true],["GAdBand","http://www.portalfiscal.inf.br/nf3e gAdBand,omitempty","TNF3eInfNF3eNFdetDetDetItemGAdBand",true],["Prod","http://www.portalfiscal.inf.br/nf3e prod","TNF3eInfNF3eNFdetDetDetItemProd",false],["Imposto","http://www.portalfiscal.inf.br/nf3e imposto","TImp",false],["GProcRef","http://www.portalfiscal.inf.br/nf3e gProcRef,omitempty","TNF3eInfNF3eNFdetDetDetItemGProcRef",false],["GContab","http://www.portalfiscal.inf.br/nf3e gContab,omitempty","TNF3eInfNF3eNFdetDetDetItemGContab",true],["InfAdProd","http://www.portalfiscal.inf.br/nf3e infAdProd,omitempty","string",false]],"TNF3eInfNF3eNFdetDetDetItemAnt":[["NItemAnt","nItemAnt,attr","string",false],["VItem","http://www.portalfiscal.inf.br/nf3e vItem","TDec13021310",false],["QFaturada","http://www.portalfiscal.inf.br/nf3e qFaturada","TDec11001104",false],["VProd","http://www.portalfiscal.inf.br/nf3e vProd","TDec13021310",false],["CClass","http://www.portalfiscal.inf.br/nf3e cClass","string",false],["VBC","http://www.portalfiscal.inf.br/nf3e vBC,omitempty","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nf3e pICMS,omitempty","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nf3e vICMS,omitempty","TDec1302",false],["VFCP","http://www.portalfiscal.inf.br/nf3e vFCP,omitempty","TDec1302",false],["VBCST","http://www.portalfiscal.inf.br/nf3e vBCST,omitempty","TDec1302",false],["VICMSST","http://www.portalfiscal.inf.br/nf3e vICMSST,omitempty","TDec1302",false],["VFCPST","http://www.portalfiscal.inf.br/nf3e vFCPST,omitempty","TDec1302",false],["VPIS","http://www.portalfiscal.inf.br/nf3e vPIS,omitempty","TDec1302",false],["VPISEfet","http://www.portalfiscal.inf.br/nf3e vPISEfet,omitempty","TDec1302",false],["VCOFINS","http://www.portalfiscal.inf.br/nf3e vCOFINS,omitempty","TDec1302",false],["VCOFINSEfet","http://www.portalfiscal.inf.br/nf3e vCOFINSEfet,omitempty","TDec1302",false],["RetTrib","http://www.portalfiscal.inf.br/nf3e retTrib,omitempty","TNF3eInfNF3eNFdetDetDetItemAntRetTrib",false],["IndDevolucao","http://www.portalfiscal.inf.br/nf3e indDevolucao,omitempty","string",false]],"TNF3eInfNF3eNFdetDetDetItemAntRetTrib":[["VRetPIS","http://www.portalfiscal.inf.br/nf3e vRetPIS","TDec13021308",false],["VRetCOFINS","http://www.portalfiscal.inf.br/nf3e vRetCofins","TDec13021308",false],["VRetCSLL","http://www.portalfiscal.inf.br/nf3e vRetCSLL","TDec13021308",false],["VBCIRRF","http://www.portalfiscal.inf.br/nf3e vBCIRRF","TDec13021308",false],["VIRRF","http://www.portalfiscal.inf.br/nf3e vIRRF","TDec13021308",false]],"TNF3eInfNF3eNFdetDetDetItemGAdBand":[["DIniAdBand","http://www.portalfiscal.inf.br/nf3e dIniAdBand","TData",false],["DFimAdBand","http://www.portalfiscal.inf.br/nf3e dFimAdBand","TData",false],["TpBand","http://www.portalfiscal.inf.br/nf3e tpBand","TBand",false],["VAdBand","http://www.portalfiscal.inf.br/nf3e vAdBand","TDec13021310",false],["VAdBandAplic","http://www.portalfiscal.inf.br/nf3e vAdBandAplic,omitempty","TDec13021310",false],["MotDifBand","http://www.portalfiscal.inf.br/nf3e motDifBand,omitempty","string",false]],"TNF3eInfNF3eNFdetDetDetItemGContab":[["CContab","http://www.portalfiscal.inf.br/nf3e cContab","string",false],["XContab","http://www.portalfiscal.inf.br/nf3e xContab","string",false],["VContab","http://www.portalfiscal.inf.br/nf3e vContab","TDec1302",false],["TpLanc","http://www.portalfiscal.inf.br/nf3e tpLanc","string",false]],"TNF3eInfNF3eNFdetDetDetItemGProcRef":[["VItem","http://www.portalfiscal.inf.br/nf3e vItem","TDec13021310",false],["QFaturada","http://www.portalfiscal.inf.br/nf3e qFaturada","TDec11001104",false],["VProd","http://www.portalfiscal.inf.br/nf3e vProd","TDec13021310",false],["IndDevolucao","http://www.portalfiscal.inf.br/nf3e indDevolucao,omitempty","string",false],["VBC","http://www.portalfiscal.inf.br/nf3e vBC,omitempty","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nf3e pICMS,omitempty","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nf3e vICMS,omitempty","TDec1302",false],["PFCP","http://www.portalfiscal.inf.br/nf3e pFCP,omitempty","TDec0302a04Opc",false],["VFCP","http://www.portalfiscal.inf.br/nf3e vFCP,omitempty","TDec1302",false],["VBCST","http://www.portalfiscal.inf.br/nf3e vBCST,omitempty","TDec1302",false],["PICMSST","http://www.portalfiscal.inf.br/nf3e pICMSST,omitempty","TDec0302",false],["VICMSST","http://www.portalfiscal.inf.br/nf3e vICMSST,omitempty","TDec1302",false],["PFCPST","http://www.portalfiscal.inf.br/nf3e pFCPST,omitempty","TDec0302a04Opc",false],["VFCPST","http://www.portalfiscal.inf.br/nf3e vFCPST,omitempty","TDec1302",false],["VPIS","http://www.portalfiscal.inf.br/nf3e vPIS,omitempty","TDec1302",false],["VPISEfet","http://www.portalfiscal.inf.br/nf3e vPISEfet,omitempty","TDec1302",false],["VCOFINS","http://www.portalfiscal.inf.br/nf3e vCOFINS,omitempty","TDec1302",false],["VCOFINSEfet","http://www.portalfiscal.inf.br/nf3e vCOFINSEfet,omitempty","TDec1302",false],["GIBSCBS","http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty","TNF3eInfNF3eNFdetDetDetItemGProcRefGIBSCBS",false],["GProc","http://www.portalfiscal.inf.br/nf3e gProc,omitempty","TNF3eInfNF3eNFdetDetDetItemGProcRefGProc",true]],"TNF3eInfNF3eNFdetDetDetItemGProcRefGIBSCBS":[["VBC","http://www.portalfiscal.inf.br/nf3e vBC","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nf3e vIBSUF","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nf3e vIBSMun","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nf3e vCBS","TDec1302RTC",false]],"TNF3eInfNF3eNFdetDetDetItemGProcRefGProc":[["TpProc","http://www.portalfiscal.inf.br/nf3e tpProc","TProcesso",false],["NProcesso","http://www.portalfiscal.inf.br/nf3e nProcesso","string",false]],"TNF3eInfNF3eNFdetDetDetItemGTarif":[["DIniTarif","http://www.portalfiscal.inf.br/nf3e dIniTarif","TData",false],["DFimTarif","http://www.portalfiscal.inf.br/nf3e dFimTarif","TData",false],["TpAto","http://www.portalfiscal.inf.br/nf3e tpAto","TAtoANEEL",false],["NAto","http://www.portalfiscal.inf.br/nf3e nAto","string",false],["AnoAto","http://www.portalfiscal.inf.br/nf3e anoAto","string",false],["TpTarif","http://www.portalfiscal.inf.br/nf3e tpTarif","TTarifa",false],["CPosTarif","http://www.portalfiscal.inf.br/nf3e cPosTarif","TPosTarifCompleto",false],["UMed","http://www.portalfiscal.inf.br/nf3e uMed","string",false],["VTarifHom","http://www.portalfiscal.inf.br/nf3e vTarifHom","string",false],["VTarifAplic","http://www.portalfiscal.inf.br/nf3e vTarifAplic,omitempty","string",false],["MotDifTarif","http://www.portalfiscal.inf.br/nf3e motDifTarif,omitempty","string",false]],"TNF3eInfNF3eNFdetDetDetItemProd":[["IndOrigemQtd","http://www.portalfiscal.inf.br/nf3e indOrigemQtd","TOrigemQtd",false],["GMedicao","http://www.portalfiscal.inf.br/nf3e gMedicao,omitempty","TNF3eInfNF3eNFdetDetDetItemProdGMedicao",false],["CProd","http://www.portalfiscal.inf.br/nf3e cProd","string",false],["XProd","http://www.portalfiscal.inf.br/nf3e xProd","string",false],["CClass","http://www.portalfiscal.inf.br/nf3e cClass","string",false],["CFOP","http://www.portalfiscal.inf.br/nf3e CFOP,omitempty","TCFOP",false],["UMed","http://www.portalfiscal.inf.br/nf3e uMed","TUMedItem",false],["QFaturada","http://www.portalfiscal.inf.br/nf3e qFaturada","TDec11001104",false],["VItem","http://www.portalfiscal.inf.br/nf3e vItem","TDec13021310",false],["VProd","http://www.portalfiscal.inf.br/nf3e vProd","TDec13021310",false],["VItemLiq","http://www.portalfiscal.inf.br/nf3e vItemLiq,omitempty","TDec13021310",false],["VProdLiq","http://www.portalfiscal.inf.br/nf3e vProdLiq,omitempty","TDec13021310",false],["IndDevolucao","http://www.portalfiscal.inf.br/nf3e indDevolucao,omitempty","string",false],["IndPrecoACL","http://www.portalfiscal.inf.br/nf3e indPrecoACL,omitempty","string",false],["GPagAntecipado","http://www.portalfiscal.inf.br/nf3e gPagAntecipado,omitempty","TNF3eInfNF3eNFdetDetDetItemProdGPagAntecipado",false]],"TNF3eInfNF3eNFdetDetDetItemProdGMedicao":[["NMed","http://www.portalfiscal.inf.br/nf3e nMed","string",false],["NContrat","http://www.portalfiscal.inf.br/nf3e nContrat,omitempty","string",false],["GMedida","http://www.portalfiscal.inf.br/nf3e gMedida,omitempty","TMedida",false],["TpMotNaoLeitura","http://www.portalfiscal.inf.br/nf3e tpMotNaoLeitura,omitempty","TMotNaoLeitura",false]],"TNF3eInfNF3eNFdetDetDetItemProdGPagAntecipado":[["ChDFePagAnt","http://www.portalfiscal.inf.br/nf3e chDFePagAnt","TChDFe",false],["NItemPagAnt","http://www.portalfiscal.inf.br/nf3e nItemPagAnt,omitempty","string",false]],"TNF3eInfNF3eNFdetDetGAjusteNF3eAnt":[["TpAjuste","http://www.portalfiscal.inf.br/nf3e tpAjuste","TAjusteNF3eAnt",false],["MotAjuste","http://www.portalfiscal.inf.br/nf3e motAjuste","TMotAjuste",false]],"TNF3eInfNF3ePgtoVinc":[["Pgto","http://www.portalfiscal.inf.br/nf3e pgto,omitempty","TPagamentoRTC",true]],"TNF3eInfNF3eSupl":[["QRCodNF3e","http://www.portalfiscal.inf.br/nf3e qrCodNF3e","string",false]],"TNF3eInfNF3eTotal":[["VProd","http://www.portalfiscal.inf.br/nf3e vProd","TDec1302",false],["VProdLiq","http://www.portalfiscal.inf.br/nf3e vProdLiq,omitempty","TDec1302",false],["ICMSTot","http://www.portalfiscal.inf.br/nf3e ICMSTot","TNF3eInfNF3eTotalICMSTot",false],["VRetTribTot","http://www.portalfiscal.inf.br/nf3e vRetTribTot","TNF3eInfNF3eTotalVRetTribTot",false],["VCOFINS","http://www.portalfiscal.inf.br/nf3e vCOFINS","TDec1302",false],["VCOFINSEfet","http://www.portalfiscal.inf.br/nf3e vCOFINSEfet","TDec1302",false],["VPIS","http://www.portalfiscal.inf.br/nf3e vPIS","TDec1302",false],["VPISEfet","http://www.portalfiscal.inf.br/nf3e vPISEfet","TDec1302",false],["VNF","http://www.portalfiscal.inf.br/nf3e vNF","TDec1302",false],["IBSCBSTot","http://www.portalfiscal.inf.br/nf3e IBSCBSTot,omitempty","TIBSCBSTot",false],["VTotDFe","http://www.portalfiscal.inf.br/nf3e vTotDFe,omitempty","TDec1302",false]],"TNF3eInfNF3eTotalICMSTot":[["VBC","http://www.portalfiscal.inf.br/nf3e vBC","TDec1302",false],["VICMS","http://www.portalfiscal.inf.br/nf3e vICMS","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nf3e vICMSDeson","TDec1302",false],["VFCP","http://www.portalfiscal.inf.br/nf3e vFCP","TDec1302",false],["VBCST","http://www.portalfiscal.inf.br/nf3e vBCST","TDec1302",false],["VST","http://www.portalfiscal.inf.br/nf3e vST","TDec1302",false],["VFCPST","http://www.portalfiscal.inf.br/nf3e vFCPST","TDec1302",false]],"TNF3eInfNF3eTotalVRetTribTot":[["VRetPIS","http://www.portalfiscal.inf.br/nf3e vRetPIS","TDec1302",false],["VRetCOFINS","http://www.portalfiscal.inf.br/nf3e vRetCofins","TDec1302",false],["VRetCSLL","http://www.portalfiscal.inf.br/nf3e vRetCSLL","TDec1302",false],["VIRRF","http://www.portalfiscal.inf.br/nf3e vIRRF","TDec1302",false]],"TPagRef":[["RefDFe","http://www.portalfiscal.inf.br/nf3e refDFe,omitempty","TChDFeRTC",true]],"TPagamentoRTC":[["NPag","nPag,attr","string",false],["IDTransacao","idTransacao,attr","string",false],["TpMeioPgto","http://www.portalfiscal.inf.br/nf3e tpMeioPgto","string",false],["CNPJReceb","http://www.portalfiscal.inf.br/nf3e CNPJReceb","TCNPJRTC",false],["CNPJBasePSP","http://www.portalfiscal.inf.br/nf3e CNPJBasePSP","TCNPJBaseRTC",false]],"TProtNF3e":[["Versao","versao,attr","TVerNF3e",false],["InfProt","http://www.portalfiscal.inf.br/nf3e infProt","TProtNF3eInfProt",false],["InfFisco","http://www.portalfiscal.inf.br/nf3e infFisco,omitempty","TProtNF3eInfFisco",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtNF3eInfFisco":[["CMsg","http://www.portalfiscal.inf.br/nf3e cMsg","string",false],["XMsg","http://www.portalfiscal.inf.br/nf3e xMsg","TMotivo",false]],"TProtNF3eInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/nf3e tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nf3e verAplic","TVerAplic",false],["ChNF3e","http://www.portalfiscal.inf.br/nf3e chNF3e","TChDFe",false],["DhRecbto","http://www.portalfiscal.inf.br/nf3e dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/nf3e nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/nf3e digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/nf3e cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/nf3e xMotivo","TMotivo",false]],"TRed":[["PRedAliq","http://www.portalfiscal.inf.br/nf3e pRedAliq","TDec030204RTC",false],["PAliqEfet","http://www.portalfiscal.inf.br/nf3e pAliqEfet","TDec030204RTC",false]],"TRespTec":[["CNPJ","http://www.portalfiscal.inf.br/nf3e CNPJ","TCNPJ",false],["XContato","http://www.portalfiscal.inf.br/nf3e xContato","string",false],["Email","http://www.portalfiscal.inf.br/nf3e email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/nf3e fone","string",false],["IDCSRT","http://www.portalfiscal.inf.br/nf3e idCSRT,omitempty","string",false],["HashCSRT","http://www.portalfiscal.inf.br/nf3e hashCSRT,omitempty","string",false]],"TRetEnviNF3e":[["Versao","versao,attr","TVerNF3e",false],["TpAmb","http://www.portalfiscal.inf.br/nf3e tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/nf3e cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/nf3e verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/nf3e cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/nf3e xMotivo","TMotivo",false],["InfRec","http://www.portalfiscal.inf.br/nf3e infRec,omitempty","TRetEnviNF3eInfRec",false]],"TRetEnviNF3eInfRec":[["NRec","http://www.portalfiscal.inf.br/nf3e nRec","TRec",false],["DhRecbto","http://www.portalfiscal.inf.br/nf3e dhRecbto","TDateTimeUTC",false],["TMed","http://www.portalfiscal.inf.br/nf3e tMed","string",false]],"TRetNF3e":[["Versao","versao,attr","TVerNF3e",false],["TpAmb","http://www.portalfiscal.inf.br/nf3e tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/nf3e cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/nf3e verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/nf3e cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/nf3e xMotivo","TMotivo",false],["ProtNF3e","http://www.portalfiscal.inf.br/nf3e protNF3e,omitempty","TProtNF3e",false]],"TTotalSN":[["VRBSNTot","http://www.portalfiscal.inf.br/nf3e vRBSNTot","TDec1302RTC",false],["VIBSSNTot","http://www.portalfiscal.inf.br/nf3e vIBSSNTot,omitempty","TDec1302RTC",false],["VIBSSNtotPendSusp","http://www.portalfiscal.inf.br/nf3e vIBSSNtotPendSusp,omitempty","TDec1302RTC",false],["VCBSSNTot","http://www.portalfiscal.inf.br/nf3e vCBSSNTot,omitempty","TDec1302RTC",false],["VCBSSNtotPendSusp","http://www.portalfiscal.inf.br/nf3e vCBSSNtotPendSusp,omitempty","TDec1302RTC",false]],"TTransfCred":[["VIBS","http://www.portalfiscal.inf.br/nf3e vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nf3e vCBS","TDec1302RTC",false]],"TTribBPe":[["CST","http://www.portalfiscal.inf.br/nf3e CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nf3e cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty","TEstornoCred",false]],"TTribCTe":[["CST","http://www.portalfiscal.inf.br/nf3e CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nf3e cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty","TEstornoCred",false]],"TTribCompraGov":[["PAliqIBSUF","http://www.portalfiscal.inf.br/nf3e pAliqIBSUF","TDec030204RTC",false],["VTribIBSUF","http://www.portalfiscal.inf.br/nf3e vTribIBSUF","TDec1302RTC",false],["PAliqIBSMun","http://www.portalfiscal.inf.br/nf3e pAliqIBSMun","TDec030204RTC",false],["VTribIBSMun","http://www.portalfiscal.inf.br/nf3e vTribIBSMun","TDec1302RTC",false],["PAliqCBS","http://www.portalfiscal.inf.br/nf3e pAliqCBS","TDec030204RTC",false],["VTribCBS","http://www.portalfiscal.inf.br/nf3e vTribCBS","TDec1302RTC",false]],"TTribItemSN":[["NItem","nItem,attr","string",false],["VRBSNItem","http://www.portalfiscal.inf.br/nf3e vRBSNItem","TDec1302RTC",false],["TpRBSN","http://www.portalfiscal.inf.br/nf3e tpRBSN","TRBSN",false],["PIBSSN","http://www.portalfiscal.inf.br/nf3e pIBSSN,omitempty","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/nf3e vIBSSN,omitempty","TDec1302RTC",false],["PCBSSN","http://www.portalfiscal.inf.br/nf3e pCBSSN,omitempty","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/nf3e vCBSSN,omitempty","TDec1302RTC",false],["VIBSPendSusp","http://www.portalfiscal.inf.br/nf3e vIBSPendSusp,omitempty","TDec1302RTC",false],["VCBSPendSusp","http://www.portalfiscal.inf.br/nf3e vCBSPendSusp,omitempty","TDec1302RTC",false]],"TTribNF3e":[["CST","http://www.portalfiscal.inf.br/nf3e CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nf3e cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFAg":[["CST","http://www.portalfiscal.inf.br/nf3e CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nf3e cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFCe":[["CST","http://www.portalfiscal.inf.br/nf3e CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nf3e cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/nf3e gIBSCBSMono,omitempty","TMonofasia",false]],"TTribNFCom":[["CST","http://www.portalfiscal.inf.br/nf3e CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nf3e cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFGas":[["CST","http://www.portalfiscal.inf.br/nf3e CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nf3e cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFe":[["CST","http://www.portalfiscal.inf.br/nf3e CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nf3e cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/nf3e gIBSCBSMono,omitempty","TMonofasia",false],["GTransfCred","http://www.portalfiscal.inf.br/nf3e gTransfCred,omitempty","TTransfCred",false],["GAjusteCompet","http://www.portalfiscal.inf.br/nf3e gAjusteCompet,omitempty","TAjusteCompet",false],["GEstornoCred","http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty","TEstornoCred",false],["GCredPresOper","http://www.portalfiscal.inf.br/nf3e gCredPresOper,omitempty","TCredPresOper",false],["GCredPresIBSZFM","http://www.portalfiscal.inf.br/nf3e gCredPresIBSZFM,omitempty","TCredPresIBSZFM",false]],"TTribRegular":[["CSTReg","http://www.portalfiscal.inf.br/nf3e CSTReg","TCST",false],["CClassTribReg","http://www.portalfiscal.inf.br/nf3e cClassTribReg","TcClassTrib",false],["PAliqEfetRegIBSUF","http://www.portalfiscal.inf.br/nf3e pAliqEfetRegIBSUF","TDec030204RTC",false],["VTribRegIBSUF","http://www.portalfiscal.inf.br/nf3e vTribRegIBSUF","TDec1302RTC",false],["PAliqEfetRegIBSMun","http://www.portalfiscal.inf.br/nf3e pAliqEfetRegIBSMun","TDec030204RTC",false],["VTribRegIBSMun","http://www.portalfiscal.inf.br/nf3e vTribRegIBSMun","TDec1302RTC",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nf3e pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nf3e vTribRegCBS","TDec1302RTC",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]}"##;
