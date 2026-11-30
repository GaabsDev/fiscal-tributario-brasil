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
pub type TCIOT = std::string::String;
pub type TCListServ = std::string::String;
pub type TCOrgaoIBGE = std::string::String;
pub type TCRT = std::string::String;
pub type TCST = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeIdeToma3 {
    pub Toma: std::string::String,
}
impl crate::XmlValue for TCTeInfCTeIdeToma3 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Toma: crate::XmlValue::read_value(&_value["Toma"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Toma".to_owned(), crate::XmlValue::write_value(&self.Toma));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeIdeToma4 {
    pub Toma: std::string::String,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub XFant: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Fone: std::option::Option<std::boxed::Box<TFone>>,
    pub EnderToma: TEndereco,
    pub Email: std::option::Option<std::boxed::Box<TEmail>>,
}
impl crate::XmlValue for TCTeInfCTeIdeToma4 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Toma: crate::XmlValue::read_value(&_value["Toma"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            XFant: crate::XmlValue::read_value(&_value["XFant"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            EnderToma: crate::XmlValue::read_value(&_value["EnderToma"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Toma".to_owned(), crate::XmlValue::write_value(&self.Toma));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("XFant".to_owned(), crate::XmlValue::write_value(&self.XFant));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("EnderToma".to_owned(), crate::XmlValue::write_value(&self.EnderToma));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeIdeGPagAntecipado {
    pub ChDFePagAnt: std::vec::Vec<TChDFe>,
}
impl crate::XmlValue for TCTeInfCTeIdeGPagAntecipado {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChDFePagAnt: crate::XmlValue::read_value(&_value["ChDFePagAnt"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChDFePagAnt".to_owned(), crate::XmlValue::write_value(&self.ChDFePagAnt));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeIdeGMultaJuros {
    pub ChCTeRef: TChDFe,
}
impl crate::XmlValue for TCTeInfCTeIdeGMultaJuros {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChCTeRef: crate::XmlValue::read_value(&_value["ChCTeRef"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChCTeRef".to_owned(), crate::XmlValue::write_value(&self.ChCTeRef));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeIde {
    pub CUF: TCodUFIBGE,
    pub CCT: std::string::String,
    pub CFOP: TCFOP,
    pub NatOp: std::string::String,
    pub Mod: TModCT,
    pub Serie: std::string::String,
    pub NCT: TNF,
    pub DhEmi: std::string::String,
    pub TpImp: std::string::String,
    pub TpEmis: std::string::String,
    pub CDV: std::string::String,
    pub TpAmb: TAmb,
    pub TpCTe: TFinCTe,
    pub ProcEmi: TProcEmiCTe,
    pub VerProc: std::string::String,
    pub IndGlobalizado: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CMunEnv: TCodMunIBGE,
    pub XMunEnv: std::string::String,
    pub UFEnv: TUF,
    pub Modal: TModTransp,
    pub TpServ: std::string::String,
    pub CMunIni: TCodMunIBGE,
    pub XMunIni: std::string::String,
    pub UFIni: TUF,
    pub CMunFim: TCodMunIBGE,
    pub XMunFim: std::string::String,
    pub UFFim: TUF,
    pub Retira: std::string::String,
    pub XDetRetira: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IndIEToma: std::string::String,
    pub Toma3: std::option::Option<std::boxed::Box<TCTeInfCTeIdeToma3>>,
    pub Toma4: std::option::Option<std::boxed::Box<TCTeInfCTeIdeToma4>>,
    pub DhCont: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub XJust: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GCompraGov: std::option::Option<std::boxed::Box<TCompraGovReduzido>>,
    pub TpPagAnt: std::option::Option<std::boxed::Box<TPagAnt>>,
    pub GPagAntecipado: std::option::Option<std::boxed::Box<TCTeInfCTeIdeGPagAntecipado>>,
    pub GMultaJuros: std::option::Option<std::boxed::Box<TCTeInfCTeIdeGMultaJuros>>,
}
impl crate::XmlValue for TCTeInfCTeIde {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            CCT: crate::XmlValue::read_value(&_value["CCT"])?,
            CFOP: crate::XmlValue::read_value(&_value["CFOP"])?,
            NatOp: crate::XmlValue::read_value(&_value["NatOp"])?,
            Mod: crate::XmlValue::read_value(&_value["Mod"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NCT: crate::XmlValue::read_value(&_value["NCT"])?,
            DhEmi: crate::XmlValue::read_value(&_value["DhEmi"])?,
            TpImp: crate::XmlValue::read_value(&_value["TpImp"])?,
            TpEmis: crate::XmlValue::read_value(&_value["TpEmis"])?,
            CDV: crate::XmlValue::read_value(&_value["CDV"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            TpCTe: crate::XmlValue::read_value(&_value["TpCTe"])?,
            ProcEmi: crate::XmlValue::read_value(&_value["ProcEmi"])?,
            VerProc: crate::XmlValue::read_value(&_value["VerProc"])?,
            IndGlobalizado: crate::XmlValue::read_value(&_value["IndGlobalizado"])?,
            CMunEnv: crate::XmlValue::read_value(&_value["CMunEnv"])?,
            XMunEnv: crate::XmlValue::read_value(&_value["XMunEnv"])?,
            UFEnv: crate::XmlValue::read_value(&_value["UFEnv"])?,
            Modal: crate::XmlValue::read_value(&_value["Modal"])?,
            TpServ: crate::XmlValue::read_value(&_value["TpServ"])?,
            CMunIni: crate::XmlValue::read_value(&_value["CMunIni"])?,
            XMunIni: crate::XmlValue::read_value(&_value["XMunIni"])?,
            UFIni: crate::XmlValue::read_value(&_value["UFIni"])?,
            CMunFim: crate::XmlValue::read_value(&_value["CMunFim"])?,
            XMunFim: crate::XmlValue::read_value(&_value["XMunFim"])?,
            UFFim: crate::XmlValue::read_value(&_value["UFFim"])?,
            Retira: crate::XmlValue::read_value(&_value["Retira"])?,
            XDetRetira: crate::XmlValue::read_value(&_value["XDetRetira"])?,
            IndIEToma: crate::XmlValue::read_value(&_value["IndIEToma"])?,
            Toma3: crate::XmlValue::read_value(&_value["Toma3"])?,
            Toma4: crate::XmlValue::read_value(&_value["Toma4"])?,
            DhCont: crate::XmlValue::read_value(&_value["DhCont"])?,
            XJust: crate::XmlValue::read_value(&_value["XJust"])?,
            GCompraGov: crate::XmlValue::read_value(&_value["GCompraGov"])?,
            TpPagAnt: crate::XmlValue::read_value(&_value["TpPagAnt"])?,
            GPagAntecipado: crate::XmlValue::read_value(&_value["GPagAntecipado"])?,
            GMultaJuros: crate::XmlValue::read_value(&_value["GMultaJuros"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CUF".to_owned(), crate::XmlValue::write_value(&self.CUF));
        fields.insert("CCT".to_owned(), crate::XmlValue::write_value(&self.CCT));
        fields.insert("CFOP".to_owned(), crate::XmlValue::write_value(&self.CFOP));
        fields.insert("NatOp".to_owned(), crate::XmlValue::write_value(&self.NatOp));
        fields.insert("Mod".to_owned(), crate::XmlValue::write_value(&self.Mod));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NCT".to_owned(), crate::XmlValue::write_value(&self.NCT));
        fields.insert("DhEmi".to_owned(), crate::XmlValue::write_value(&self.DhEmi));
        fields.insert("TpImp".to_owned(), crate::XmlValue::write_value(&self.TpImp));
        fields.insert("TpEmis".to_owned(), crate::XmlValue::write_value(&self.TpEmis));
        fields.insert("CDV".to_owned(), crate::XmlValue::write_value(&self.CDV));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("TpCTe".to_owned(), crate::XmlValue::write_value(&self.TpCTe));
        fields.insert("ProcEmi".to_owned(), crate::XmlValue::write_value(&self.ProcEmi));
        fields.insert("VerProc".to_owned(), crate::XmlValue::write_value(&self.VerProc));
        fields.insert("IndGlobalizado".to_owned(), crate::XmlValue::write_value(&self.IndGlobalizado));
        fields.insert("CMunEnv".to_owned(), crate::XmlValue::write_value(&self.CMunEnv));
        fields.insert("XMunEnv".to_owned(), crate::XmlValue::write_value(&self.XMunEnv));
        fields.insert("UFEnv".to_owned(), crate::XmlValue::write_value(&self.UFEnv));
        fields.insert("Modal".to_owned(), crate::XmlValue::write_value(&self.Modal));
        fields.insert("TpServ".to_owned(), crate::XmlValue::write_value(&self.TpServ));
        fields.insert("CMunIni".to_owned(), crate::XmlValue::write_value(&self.CMunIni));
        fields.insert("XMunIni".to_owned(), crate::XmlValue::write_value(&self.XMunIni));
        fields.insert("UFIni".to_owned(), crate::XmlValue::write_value(&self.UFIni));
        fields.insert("CMunFim".to_owned(), crate::XmlValue::write_value(&self.CMunFim));
        fields.insert("XMunFim".to_owned(), crate::XmlValue::write_value(&self.XMunFim));
        fields.insert("UFFim".to_owned(), crate::XmlValue::write_value(&self.UFFim));
        fields.insert("Retira".to_owned(), crate::XmlValue::write_value(&self.Retira));
        fields.insert("XDetRetira".to_owned(), crate::XmlValue::write_value(&self.XDetRetira));
        fields.insert("IndIEToma".to_owned(), crate::XmlValue::write_value(&self.IndIEToma));
        fields.insert("Toma3".to_owned(), crate::XmlValue::write_value(&self.Toma3));
        fields.insert("Toma4".to_owned(), crate::XmlValue::write_value(&self.Toma4));
        fields.insert("DhCont".to_owned(), crate::XmlValue::write_value(&self.DhCont));
        fields.insert("XJust".to_owned(), crate::XmlValue::write_value(&self.XJust));
        fields.insert("GCompraGov".to_owned(), crate::XmlValue::write_value(&self.GCompraGov));
        fields.insert("TpPagAnt".to_owned(), crate::XmlValue::write_value(&self.TpPagAnt));
        fields.insert("GPagAntecipado".to_owned(), crate::XmlValue::write_value(&self.GPagAntecipado));
        fields.insert("GMultaJuros".to_owned(), crate::XmlValue::write_value(&self.GMultaJuros));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeComplFluxoPass {
    pub XPass: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TCTeInfCTeComplFluxoPass {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XPass: crate::XmlValue::read_value(&_value["XPass"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XPass".to_owned(), crate::XmlValue::write_value(&self.XPass));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeComplFluxo {
    pub XOrig: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Pass: std::vec::Vec<TCTeInfCTeComplFluxoPass>,
    pub XDest: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XRota: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TCTeInfCTeComplFluxo {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XOrig: crate::XmlValue::read_value(&_value["XOrig"])?,
            Pass: crate::XmlValue::read_value(&_value["Pass"])?,
            XDest: crate::XmlValue::read_value(&_value["XDest"])?,
            XRota: crate::XmlValue::read_value(&_value["XRota"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XOrig".to_owned(), crate::XmlValue::write_value(&self.XOrig));
        fields.insert("Pass".to_owned(), crate::XmlValue::write_value(&self.Pass));
        fields.insert("XDest".to_owned(), crate::XmlValue::write_value(&self.XDest));
        fields.insert("XRota".to_owned(), crate::XmlValue::write_value(&self.XRota));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeComplEntregaSemData {
    pub TpPer: std::string::String,
}
impl crate::XmlValue for TCTeInfCTeComplEntregaSemData {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpPer: crate::XmlValue::read_value(&_value["TpPer"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpPer".to_owned(), crate::XmlValue::write_value(&self.TpPer));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeComplEntregaComData {
    pub TpPer: std::string::String,
    pub DProg: TData,
}
impl crate::XmlValue for TCTeInfCTeComplEntregaComData {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpPer: crate::XmlValue::read_value(&_value["TpPer"])?,
            DProg: crate::XmlValue::read_value(&_value["DProg"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpPer".to_owned(), crate::XmlValue::write_value(&self.TpPer));
        fields.insert("DProg".to_owned(), crate::XmlValue::write_value(&self.DProg));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeComplEntregaNoPeriodo {
    pub TpPer: std::string::String,
    pub DIni: TData,
    pub DFim: TData,
}
impl crate::XmlValue for TCTeInfCTeComplEntregaNoPeriodo {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpPer: crate::XmlValue::read_value(&_value["TpPer"])?,
            DIni: crate::XmlValue::read_value(&_value["DIni"])?,
            DFim: crate::XmlValue::read_value(&_value["DFim"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpPer".to_owned(), crate::XmlValue::write_value(&self.TpPer));
        fields.insert("DIni".to_owned(), crate::XmlValue::write_value(&self.DIni));
        fields.insert("DFim".to_owned(), crate::XmlValue::write_value(&self.DFim));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeComplEntregaSemHora {
    pub TpHor: std::string::String,
}
impl crate::XmlValue for TCTeInfCTeComplEntregaSemHora {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpHor: crate::XmlValue::read_value(&_value["TpHor"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpHor".to_owned(), crate::XmlValue::write_value(&self.TpHor));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeComplEntregaComHora {
    pub TpHor: std::string::String,
    pub HProg: TTime,
}
impl crate::XmlValue for TCTeInfCTeComplEntregaComHora {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpHor: crate::XmlValue::read_value(&_value["TpHor"])?,
            HProg: crate::XmlValue::read_value(&_value["HProg"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpHor".to_owned(), crate::XmlValue::write_value(&self.TpHor));
        fields.insert("HProg".to_owned(), crate::XmlValue::write_value(&self.HProg));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeComplEntregaNoInter {
    pub TpHor: std::string::String,
    pub HIni: TTime,
    pub HFim: TTime,
}
impl crate::XmlValue for TCTeInfCTeComplEntregaNoInter {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpHor: crate::XmlValue::read_value(&_value["TpHor"])?,
            HIni: crate::XmlValue::read_value(&_value["HIni"])?,
            HFim: crate::XmlValue::read_value(&_value["HFim"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpHor".to_owned(), crate::XmlValue::write_value(&self.TpHor));
        fields.insert("HIni".to_owned(), crate::XmlValue::write_value(&self.HIni));
        fields.insert("HFim".to_owned(), crate::XmlValue::write_value(&self.HFim));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeComplEntrega {
    pub SemData: std::option::Option<std::boxed::Box<TCTeInfCTeComplEntregaSemData>>,
    pub ComData: std::option::Option<std::boxed::Box<TCTeInfCTeComplEntregaComData>>,
    pub NoPeriodo: std::option::Option<std::boxed::Box<TCTeInfCTeComplEntregaNoPeriodo>>,
    pub SemHora: std::option::Option<std::boxed::Box<TCTeInfCTeComplEntregaSemHora>>,
    pub ComHora: std::option::Option<std::boxed::Box<TCTeInfCTeComplEntregaComHora>>,
    pub NoInter: std::option::Option<std::boxed::Box<TCTeInfCTeComplEntregaNoInter>>,
}
impl crate::XmlValue for TCTeInfCTeComplEntrega {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            SemData: crate::XmlValue::read_value(&_value["SemData"])?,
            ComData: crate::XmlValue::read_value(&_value["ComData"])?,
            NoPeriodo: crate::XmlValue::read_value(&_value["NoPeriodo"])?,
            SemHora: crate::XmlValue::read_value(&_value["SemHora"])?,
            ComHora: crate::XmlValue::read_value(&_value["ComHora"])?,
            NoInter: crate::XmlValue::read_value(&_value["NoInter"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("SemData".to_owned(), crate::XmlValue::write_value(&self.SemData));
        fields.insert("ComData".to_owned(), crate::XmlValue::write_value(&self.ComData));
        fields.insert("NoPeriodo".to_owned(), crate::XmlValue::write_value(&self.NoPeriodo));
        fields.insert("SemHora".to_owned(), crate::XmlValue::write_value(&self.SemHora));
        fields.insert("ComHora".to_owned(), crate::XmlValue::write_value(&self.ComHora));
        fields.insert("NoInter".to_owned(), crate::XmlValue::write_value(&self.NoInter));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeComplObsCont {
    pub XCampo: std::string::String,
    pub XTexto: std::string::String,
}
impl crate::XmlValue for TCTeInfCTeComplObsCont {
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
pub struct TCTeInfCTeComplObsFisco {
    pub XCampo: std::string::String,
    pub XTexto: std::string::String,
}
impl crate::XmlValue for TCTeInfCTeComplObsFisco {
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
pub struct TCTeInfCTeCompl {
    pub XCaracAd: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XCaracSer: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XEmi: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Fluxo: std::option::Option<std::boxed::Box<TCTeInfCTeComplFluxo>>,
    pub Entrega: std::option::Option<std::boxed::Box<TCTeInfCTeComplEntrega>>,
    pub OrigCalc: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DestCalc: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XObs: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ObsCont: std::vec::Vec<TCTeInfCTeComplObsCont>,
    pub ObsFisco: std::vec::Vec<TCTeInfCTeComplObsFisco>,
}
impl crate::XmlValue for TCTeInfCTeCompl {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XCaracAd: crate::XmlValue::read_value(&_value["XCaracAd"])?,
            XCaracSer: crate::XmlValue::read_value(&_value["XCaracSer"])?,
            XEmi: crate::XmlValue::read_value(&_value["XEmi"])?,
            Fluxo: crate::XmlValue::read_value(&_value["Fluxo"])?,
            Entrega: crate::XmlValue::read_value(&_value["Entrega"])?,
            OrigCalc: crate::XmlValue::read_value(&_value["OrigCalc"])?,
            DestCalc: crate::XmlValue::read_value(&_value["DestCalc"])?,
            XObs: crate::XmlValue::read_value(&_value["XObs"])?,
            ObsCont: crate::XmlValue::read_value(&_value["ObsCont"])?,
            ObsFisco: crate::XmlValue::read_value(&_value["ObsFisco"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XCaracAd".to_owned(), crate::XmlValue::write_value(&self.XCaracAd));
        fields.insert("XCaracSer".to_owned(), crate::XmlValue::write_value(&self.XCaracSer));
        fields.insert("XEmi".to_owned(), crate::XmlValue::write_value(&self.XEmi));
        fields.insert("Fluxo".to_owned(), crate::XmlValue::write_value(&self.Fluxo));
        fields.insert("Entrega".to_owned(), crate::XmlValue::write_value(&self.Entrega));
        fields.insert("OrigCalc".to_owned(), crate::XmlValue::write_value(&self.OrigCalc));
        fields.insert("DestCalc".to_owned(), crate::XmlValue::write_value(&self.DestCalc));
        fields.insert("XObs".to_owned(), crate::XmlValue::write_value(&self.XObs));
        fields.insert("ObsCont".to_owned(), crate::XmlValue::write_value(&self.ObsCont));
        fields.insert("ObsFisco".to_owned(), crate::XmlValue::write_value(&self.ObsFisco));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeEmit {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IEST: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub XFant: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderEmit: TEndeEmi,
    pub CRT: TCRT,
    pub ISUFEmit: std::option::Option<std::boxed::Box<std::string::String>>,
    pub TpRegimeIBSCBS: std::option::Option<std::boxed::Box<TRegimeIBSCBS>>,
}
impl crate::XmlValue for TCTeInfCTeEmit {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            IEST: crate::XmlValue::read_value(&_value["IEST"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            XFant: crate::XmlValue::read_value(&_value["XFant"])?,
            EnderEmit: crate::XmlValue::read_value(&_value["EnderEmit"])?,
            CRT: crate::XmlValue::read_value(&_value["CRT"])?,
            ISUFEmit: crate::XmlValue::read_value(&_value["ISUFEmit"])?,
            TpRegimeIBSCBS: crate::XmlValue::read_value(&_value["TpRegimeIBSCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("IEST".to_owned(), crate::XmlValue::write_value(&self.IEST));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("XFant".to_owned(), crate::XmlValue::write_value(&self.XFant));
        fields.insert("EnderEmit".to_owned(), crate::XmlValue::write_value(&self.EnderEmit));
        fields.insert("CRT".to_owned(), crate::XmlValue::write_value(&self.CRT));
        fields.insert("ISUFEmit".to_owned(), crate::XmlValue::write_value(&self.ISUFEmit));
        fields.insert("TpRegimeIBSCBS".to_owned(), crate::XmlValue::write_value(&self.TpRegimeIBSCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeRem {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub XFant: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Fone: std::option::Option<std::boxed::Box<TFone>>,
    pub EnderReme: TEndereco,
    pub Email: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TCTeInfCTeRem {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            XFant: crate::XmlValue::read_value(&_value["XFant"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            EnderReme: crate::XmlValue::read_value(&_value["EnderReme"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("XFant".to_owned(), crate::XmlValue::write_value(&self.XFant));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("EnderReme".to_owned(), crate::XmlValue::write_value(&self.EnderReme));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeExped {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub Fone: std::option::Option<std::boxed::Box<TFone>>,
    pub EnderExped: TEndereco,
    pub Email: std::option::Option<std::boxed::Box<TEmail>>,
}
impl crate::XmlValue for TCTeInfCTeExped {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            EnderExped: crate::XmlValue::read_value(&_value["EnderExped"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("EnderExped".to_owned(), crate::XmlValue::write_value(&self.EnderExped));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeReceb {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub Fone: std::option::Option<std::boxed::Box<TFone>>,
    pub EnderReceb: TEndereco,
    pub Email: std::option::Option<std::boxed::Box<TEmail>>,
}
impl crate::XmlValue for TCTeInfCTeReceb {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            EnderReceb: crate::XmlValue::read_value(&_value["EnderReceb"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("EnderReceb".to_owned(), crate::XmlValue::write_value(&self.EnderReceb));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeDest {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub Fone: std::option::Option<std::boxed::Box<TFone>>,
    pub ISUF: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderDest: TEndereco,
    pub Email: std::option::Option<std::boxed::Box<TEmail>>,
}
impl crate::XmlValue for TCTeInfCTeDest {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            ISUF: crate::XmlValue::read_value(&_value["ISUF"])?,
            EnderDest: crate::XmlValue::read_value(&_value["EnderDest"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("ISUF".to_owned(), crate::XmlValue::write_value(&self.ISUF));
        fields.insert("EnderDest".to_owned(), crate::XmlValue::write_value(&self.EnderDest));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeVPrestComp {
    pub XNome: std::string::String,
    pub VComp: TDec1302,
}
impl crate::XmlValue for TCTeInfCTeVPrestComp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            VComp: crate::XmlValue::read_value(&_value["VComp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("VComp".to_owned(), crate::XmlValue::write_value(&self.VComp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeVPrest {
    pub VTPrest: TDec1302,
    pub VTPrestLiq: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VRec: TDec1302,
    pub Comp: std::vec::Vec<TCTeInfCTeVPrestComp>,
}
impl crate::XmlValue for TCTeInfCTeVPrest {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VTPrest: crate::XmlValue::read_value(&_value["VTPrest"])?,
            VTPrestLiq: crate::XmlValue::read_value(&_value["VTPrestLiq"])?,
            VRec: crate::XmlValue::read_value(&_value["VRec"])?,
            Comp: crate::XmlValue::read_value(&_value["Comp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VTPrest".to_owned(), crate::XmlValue::write_value(&self.VTPrest));
        fields.insert("VTPrestLiq".to_owned(), crate::XmlValue::write_value(&self.VTPrestLiq));
        fields.insert("VRec".to_owned(), crate::XmlValue::write_value(&self.VRec));
        fields.insert("Comp".to_owned(), crate::XmlValue::write_value(&self.Comp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeImpICMSUFFim {
    pub VBCUFFim: TDec1302,
    pub PFCPUFFim: TDec0302,
    pub PICMSUFFim: TDec0302,
    pub PICMSInter: TDec0302,
    pub VFCPUFFim: TDec1302,
    pub VICMSUFFim: TDec1302,
    pub VICMSUFIni: TDec1302,
}
impl crate::XmlValue for TCTeInfCTeImpICMSUFFim {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCUFFim: crate::XmlValue::read_value(&_value["VBCUFFim"])?,
            PFCPUFFim: crate::XmlValue::read_value(&_value["PFCPUFFim"])?,
            PICMSUFFim: crate::XmlValue::read_value(&_value["PICMSUFFim"])?,
            PICMSInter: crate::XmlValue::read_value(&_value["PICMSInter"])?,
            VFCPUFFim: crate::XmlValue::read_value(&_value["VFCPUFFim"])?,
            VICMSUFFim: crate::XmlValue::read_value(&_value["VICMSUFFim"])?,
            VICMSUFIni: crate::XmlValue::read_value(&_value["VICMSUFIni"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCUFFim".to_owned(), crate::XmlValue::write_value(&self.VBCUFFim));
        fields.insert("PFCPUFFim".to_owned(), crate::XmlValue::write_value(&self.PFCPUFFim));
        fields.insert("PICMSUFFim".to_owned(), crate::XmlValue::write_value(&self.PICMSUFFim));
        fields.insert("PICMSInter".to_owned(), crate::XmlValue::write_value(&self.PICMSInter));
        fields.insert("VFCPUFFim".to_owned(), crate::XmlValue::write_value(&self.VFCPUFFim));
        fields.insert("VICMSUFFim".to_owned(), crate::XmlValue::write_value(&self.VICMSUFFim));
        fields.insert("VICMSUFIni".to_owned(), crate::XmlValue::write_value(&self.VICMSUFIni));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeImp {
    pub ICMS: TImp,
    pub VTotTrib: std::option::Option<std::boxed::Box<TDec1302>>,
    pub InfAdFisco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ICMSUFFim: std::option::Option<std::boxed::Box<TCTeInfCTeImpICMSUFFim>>,
    pub IBSCBS: std::option::Option<std::boxed::Box<TTribCTe>>,
    pub VTotDFe: std::option::Option<std::boxed::Box<TDec1302>>,
}
impl crate::XmlValue for TCTeInfCTeImp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ICMS: crate::XmlValue::read_value(&_value["ICMS"])?,
            VTotTrib: crate::XmlValue::read_value(&_value["VTotTrib"])?,
            InfAdFisco: crate::XmlValue::read_value(&_value["InfAdFisco"])?,
            ICMSUFFim: crate::XmlValue::read_value(&_value["ICMSUFFim"])?,
            IBSCBS: crate::XmlValue::read_value(&_value["IBSCBS"])?,
            VTotDFe: crate::XmlValue::read_value(&_value["VTotDFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ICMS".to_owned(), crate::XmlValue::write_value(&self.ICMS));
        fields.insert("VTotTrib".to_owned(), crate::XmlValue::write_value(&self.VTotTrib));
        fields.insert("InfAdFisco".to_owned(), crate::XmlValue::write_value(&self.InfAdFisco));
        fields.insert("ICMSUFFim".to_owned(), crate::XmlValue::write_value(&self.ICMSUFFim));
        fields.insert("IBSCBS".to_owned(), crate::XmlValue::write_value(&self.IBSCBS));
        fields.insert("VTotDFe".to_owned(), crate::XmlValue::write_value(&self.VTotDFe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTePgtoVinc {
    pub Pgto: std::vec::Vec<TPagamentoRTC>,
}
impl crate::XmlValue for TCTeInfCTePgtoVinc {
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
pub struct TCTeInfCTeInfCTeNormInfCargaInfQ {
    pub CUnid: std::string::String,
    pub TpMed: std::string::String,
    pub QCarga: TDec1104,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormInfCargaInfQ {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CUnid: crate::XmlValue::read_value(&_value["CUnid"])?,
            TpMed: crate::XmlValue::read_value(&_value["TpMed"])?,
            QCarga: crate::XmlValue::read_value(&_value["QCarga"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CUnid".to_owned(), crate::XmlValue::write_value(&self.CUnid));
        fields.insert("TpMed".to_owned(), crate::XmlValue::write_value(&self.TpMed));
        fields.insert("QCarga".to_owned(), crate::XmlValue::write_value(&self.QCarga));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeInfCTeNormInfCarga {
    pub VCarga: std::option::Option<std::boxed::Box<TDec1302>>,
    pub ProPred: std::string::String,
    pub XOutCat: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfQ: std::vec::Vec<TCTeInfCTeInfCTeNormInfCargaInfQ>,
    pub VCargaAverb: std::option::Option<std::boxed::Box<TDec1302Opc>>,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormInfCarga {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VCarga: crate::XmlValue::read_value(&_value["VCarga"])?,
            ProPred: crate::XmlValue::read_value(&_value["ProPred"])?,
            XOutCat: crate::XmlValue::read_value(&_value["XOutCat"])?,
            InfQ: crate::XmlValue::read_value(&_value["InfQ"])?,
            VCargaAverb: crate::XmlValue::read_value(&_value["VCargaAverb"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VCarga".to_owned(), crate::XmlValue::write_value(&self.VCarga));
        fields.insert("ProPred".to_owned(), crate::XmlValue::write_value(&self.ProPred));
        fields.insert("XOutCat".to_owned(), crate::XmlValue::write_value(&self.XOutCat));
        fields.insert("InfQ".to_owned(), crate::XmlValue::write_value(&self.InfQ));
        fields.insert("VCargaAverb".to_owned(), crate::XmlValue::write_value(&self.VCargaAverb));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeInfCTeNormInfDocInfNF {
    pub NRoma: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NPed: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Mod: TModNF,
    pub Serie: std::string::String,
    pub NDoc: std::string::String,
    pub DEmi: TData,
    pub VBC: TDec1302,
    pub VICMS: TDec1302,
    pub VBCST: TDec1302,
    pub VST: TDec1302,
    pub VProd: TDec1302,
    pub VNF: TDec1302,
    pub NCFOP: TCFOP,
    pub NPeso: std::option::Option<std::boxed::Box<TDec1203Opc>>,
    pub PIN: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DPrev: std::option::Option<std::boxed::Box<TData>>,
    pub InfUnidCarga: std::vec::Vec<TUnidCarga>,
    pub InfUnidTransp: std::vec::Vec<TUnidadeTransp>,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormInfDocInfNF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NRoma: crate::XmlValue::read_value(&_value["NRoma"])?,
            NPed: crate::XmlValue::read_value(&_value["NPed"])?,
            Mod: crate::XmlValue::read_value(&_value["Mod"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NDoc: crate::XmlValue::read_value(&_value["NDoc"])?,
            DEmi: crate::XmlValue::read_value(&_value["DEmi"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            VICMS: crate::XmlValue::read_value(&_value["VICMS"])?,
            VBCST: crate::XmlValue::read_value(&_value["VBCST"])?,
            VST: crate::XmlValue::read_value(&_value["VST"])?,
            VProd: crate::XmlValue::read_value(&_value["VProd"])?,
            VNF: crate::XmlValue::read_value(&_value["VNF"])?,
            NCFOP: crate::XmlValue::read_value(&_value["NCFOP"])?,
            NPeso: crate::XmlValue::read_value(&_value["NPeso"])?,
            PIN: crate::XmlValue::read_value(&_value["PIN"])?,
            DPrev: crate::XmlValue::read_value(&_value["DPrev"])?,
            InfUnidCarga: crate::XmlValue::read_value(&_value["InfUnidCarga"])?,
            InfUnidTransp: crate::XmlValue::read_value(&_value["InfUnidTransp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NRoma".to_owned(), crate::XmlValue::write_value(&self.NRoma));
        fields.insert("NPed".to_owned(), crate::XmlValue::write_value(&self.NPed));
        fields.insert("Mod".to_owned(), crate::XmlValue::write_value(&self.Mod));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NDoc".to_owned(), crate::XmlValue::write_value(&self.NDoc));
        fields.insert("DEmi".to_owned(), crate::XmlValue::write_value(&self.DEmi));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("VICMS".to_owned(), crate::XmlValue::write_value(&self.VICMS));
        fields.insert("VBCST".to_owned(), crate::XmlValue::write_value(&self.VBCST));
        fields.insert("VST".to_owned(), crate::XmlValue::write_value(&self.VST));
        fields.insert("VProd".to_owned(), crate::XmlValue::write_value(&self.VProd));
        fields.insert("VNF".to_owned(), crate::XmlValue::write_value(&self.VNF));
        fields.insert("NCFOP".to_owned(), crate::XmlValue::write_value(&self.NCFOP));
        fields.insert("NPeso".to_owned(), crate::XmlValue::write_value(&self.NPeso));
        fields.insert("PIN".to_owned(), crate::XmlValue::write_value(&self.PIN));
        fields.insert("DPrev".to_owned(), crate::XmlValue::write_value(&self.DPrev));
        fields.insert("InfUnidCarga".to_owned(), crate::XmlValue::write_value(&self.InfUnidCarga));
        fields.insert("InfUnidTransp".to_owned(), crate::XmlValue::write_value(&self.InfUnidTransp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeInfCTeNormInfDocInfNFe {
    pub Chave: TChDFe,
    pub PIN: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DPrev: std::option::Option<std::boxed::Box<TData>>,
    pub InfUnidCarga: std::vec::Vec<TUnidCarga>,
    pub InfUnidTransp: std::vec::Vec<TUnidadeTransp>,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormInfDocInfNFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Chave: crate::XmlValue::read_value(&_value["Chave"])?,
            PIN: crate::XmlValue::read_value(&_value["PIN"])?,
            DPrev: crate::XmlValue::read_value(&_value["DPrev"])?,
            InfUnidCarga: crate::XmlValue::read_value(&_value["InfUnidCarga"])?,
            InfUnidTransp: crate::XmlValue::read_value(&_value["InfUnidTransp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Chave".to_owned(), crate::XmlValue::write_value(&self.Chave));
        fields.insert("PIN".to_owned(), crate::XmlValue::write_value(&self.PIN));
        fields.insert("DPrev".to_owned(), crate::XmlValue::write_value(&self.DPrev));
        fields.insert("InfUnidCarga".to_owned(), crate::XmlValue::write_value(&self.InfUnidCarga));
        fields.insert("InfUnidTransp".to_owned(), crate::XmlValue::write_value(&self.InfUnidTransp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeInfCTeNormInfDocInfOutros {
    pub TpDoc: std::string::String,
    pub DescOutros: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NDoc: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DEmi: std::option::Option<std::boxed::Box<TData>>,
    pub VDocFisc: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub DPrev: std::option::Option<std::boxed::Box<TData>>,
    pub InfUnidCarga: std::vec::Vec<TUnidCarga>,
    pub InfUnidTransp: std::vec::Vec<TUnidadeTransp>,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormInfDocInfOutros {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpDoc: crate::XmlValue::read_value(&_value["TpDoc"])?,
            DescOutros: crate::XmlValue::read_value(&_value["DescOutros"])?,
            NDoc: crate::XmlValue::read_value(&_value["NDoc"])?,
            DEmi: crate::XmlValue::read_value(&_value["DEmi"])?,
            VDocFisc: crate::XmlValue::read_value(&_value["VDocFisc"])?,
            DPrev: crate::XmlValue::read_value(&_value["DPrev"])?,
            InfUnidCarga: crate::XmlValue::read_value(&_value["InfUnidCarga"])?,
            InfUnidTransp: crate::XmlValue::read_value(&_value["InfUnidTransp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpDoc".to_owned(), crate::XmlValue::write_value(&self.TpDoc));
        fields.insert("DescOutros".to_owned(), crate::XmlValue::write_value(&self.DescOutros));
        fields.insert("NDoc".to_owned(), crate::XmlValue::write_value(&self.NDoc));
        fields.insert("DEmi".to_owned(), crate::XmlValue::write_value(&self.DEmi));
        fields.insert("VDocFisc".to_owned(), crate::XmlValue::write_value(&self.VDocFisc));
        fields.insert("DPrev".to_owned(), crate::XmlValue::write_value(&self.DPrev));
        fields.insert("InfUnidCarga".to_owned(), crate::XmlValue::write_value(&self.InfUnidCarga));
        fields.insert("InfUnidTransp".to_owned(), crate::XmlValue::write_value(&self.InfUnidTransp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeInfCTeNormInfDocInfDCe {
    pub Chave: TChDFe,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormInfDocInfDCe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Chave: crate::XmlValue::read_value(&_value["Chave"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Chave".to_owned(), crate::XmlValue::write_value(&self.Chave));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeInfCTeNormInfDoc {
    pub InfNF: std::vec::Vec<TCTeInfCTeInfCTeNormInfDocInfNF>,
    pub InfNFe: std::vec::Vec<TCTeInfCTeInfCTeNormInfDocInfNFe>,
    pub InfOutros: std::vec::Vec<TCTeInfCTeInfCTeNormInfDocInfOutros>,
    pub InfDCe: std::vec::Vec<TCTeInfCTeInfCTeNormInfDocInfDCe>,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormInfDoc {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfNF: crate::XmlValue::read_value(&_value["InfNF"])?,
            InfNFe: crate::XmlValue::read_value(&_value["InfNFe"])?,
            InfOutros: crate::XmlValue::read_value(&_value["InfOutros"])?,
            InfDCe: crate::XmlValue::read_value(&_value["InfDCe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfNF".to_owned(), crate::XmlValue::write_value(&self.InfNF));
        fields.insert("InfNFe".to_owned(), crate::XmlValue::write_value(&self.InfNFe));
        fields.insert("InfOutros".to_owned(), crate::XmlValue::write_value(&self.InfOutros));
        fields.insert("InfDCe".to_owned(), crate::XmlValue::write_value(&self.InfDCe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntPap {
    pub TpDoc: std::string::String,
    pub Serie: std::string::String,
    pub Subser: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NDoc: std::string::String,
    pub DEmi: TData,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntPap {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpDoc: crate::XmlValue::read_value(&_value["TpDoc"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            Subser: crate::XmlValue::read_value(&_value["Subser"])?,
            NDoc: crate::XmlValue::read_value(&_value["NDoc"])?,
            DEmi: crate::XmlValue::read_value(&_value["DEmi"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpDoc".to_owned(), crate::XmlValue::write_value(&self.TpDoc));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("Subser".to_owned(), crate::XmlValue::write_value(&self.Subser));
        fields.insert("NDoc".to_owned(), crate::XmlValue::write_value(&self.NDoc));
        fields.insert("DEmi".to_owned(), crate::XmlValue::write_value(&self.DEmi));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntEle {
    pub ChCTe: TChDFe,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntEle {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChCTe: crate::XmlValue::read_value(&_value["ChCTe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChCTe".to_owned(), crate::XmlValue::write_value(&self.ChCTe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAnt {
    pub IDDocAntPap: std::vec::Vec<TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntPap>,
    pub IDDocAntEle: std::vec::Vec<TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntEle>,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAnt {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IDDocAntPap: crate::XmlValue::read_value(&_value["IDDocAntPap"])?,
            IDDocAntEle: crate::XmlValue::read_value(&_value["IDDocAntEle"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IDDocAntPap".to_owned(), crate::XmlValue::write_value(&self.IDDocAntPap));
        fields.insert("IDDocAntEle".to_owned(), crate::XmlValue::write_value(&self.IDDocAntEle));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeInfCTeNormDocAntEmiDocAnt {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IE: std::option::Option<std::boxed::Box<TIe>>,
    pub UF: std::option::Option<std::boxed::Box<TUF>>,
    pub XNome: std::string::String,
    pub IDDocAnt: std::vec::Vec<TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAnt>,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormDocAntEmiDocAnt {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            IDDocAnt: crate::XmlValue::read_value(&_value["IDDocAnt"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("UF".to_owned(), crate::XmlValue::write_value(&self.UF));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("IDDocAnt".to_owned(), crate::XmlValue::write_value(&self.IDDocAnt));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeInfCTeNormDocAnt {
    pub EmiDocAnt: std::vec::Vec<TCTeInfCTeInfCTeNormDocAntEmiDocAnt>,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormDocAnt {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            EmiDocAnt: crate::XmlValue::read_value(&_value["EmiDocAnt"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("EmiDocAnt".to_owned(), crate::XmlValue::write_value(&self.EmiDocAnt));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeInfCTeNormInfModal {
    pub VersaoModal: std::string::String,
    pub Any: std::vec::Vec<RawElement>,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormInfModal {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VersaoModal: crate::XmlValue::read_value(&_value["VersaoModal"])?,
            Any: crate::XmlValue::read_value(&_value["Any"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VersaoModal".to_owned(), crate::XmlValue::write_value(&self.VersaoModal));
        fields.insert("Any".to_owned(), crate::XmlValue::write_value(&self.Any));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeInfCTeNormVeicNovos {
    pub Chassi: std::string::String,
    pub CCor: std::string::String,
    pub XCor: std::string::String,
    pub CMod: std::string::String,
    pub VUnit: TDec1302,
    pub VFrete: TDec1302,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormVeicNovos {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Chassi: crate::XmlValue::read_value(&_value["Chassi"])?,
            CCor: crate::XmlValue::read_value(&_value["CCor"])?,
            XCor: crate::XmlValue::read_value(&_value["XCor"])?,
            CMod: crate::XmlValue::read_value(&_value["CMod"])?,
            VUnit: crate::XmlValue::read_value(&_value["VUnit"])?,
            VFrete: crate::XmlValue::read_value(&_value["VFrete"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Chassi".to_owned(), crate::XmlValue::write_value(&self.Chassi));
        fields.insert("CCor".to_owned(), crate::XmlValue::write_value(&self.CCor));
        fields.insert("XCor".to_owned(), crate::XmlValue::write_value(&self.XCor));
        fields.insert("CMod".to_owned(), crate::XmlValue::write_value(&self.CMod));
        fields.insert("VUnit".to_owned(), crate::XmlValue::write_value(&self.VUnit));
        fields.insert("VFrete".to_owned(), crate::XmlValue::write_value(&self.VFrete));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeInfCTeNormCobrFat {
    pub NFat: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VOrig: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VDesc: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VLiq: std::option::Option<std::boxed::Box<TDec1302Opc>>,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormCobrFat {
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
pub struct TCTeInfCTeInfCTeNormCobrDup {
    pub NDup: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DVenc: std::option::Option<std::boxed::Box<TData>>,
    pub VDup: std::option::Option<std::boxed::Box<TDec1302Opc>>,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormCobrDup {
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
pub struct TCTeInfCTeInfCTeNormCobr {
    pub Fat: std::option::Option<std::boxed::Box<TCTeInfCTeInfCTeNormCobrFat>>,
    pub Dup: std::vec::Vec<TCTeInfCTeInfCTeNormCobrDup>,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormCobr {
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
pub struct TCTeInfCTeInfCTeNormInfCTeSub {
    pub ChCTe: TChDFe,
    pub IndAlteraToma: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormInfCTeSub {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChCTe: crate::XmlValue::read_value(&_value["ChCTe"])?,
            IndAlteraToma: crate::XmlValue::read_value(&_value["IndAlteraToma"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChCTe".to_owned(), crate::XmlValue::write_value(&self.ChCTe));
        fields.insert("IndAlteraToma".to_owned(), crate::XmlValue::write_value(&self.IndAlteraToma));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeInfCTeNormInfGlobalizado {
    pub XObs: std::string::String,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormInfGlobalizado {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XObs: crate::XmlValue::read_value(&_value["XObs"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XObs".to_owned(), crate::XmlValue::write_value(&self.XObs));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeInfCTeNormInfServVincInfCTeMultimodal {
    pub ChCTeMultimodal: TChDFe,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormInfServVincInfCTeMultimodal {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChCTeMultimodal: crate::XmlValue::read_value(&_value["ChCTeMultimodal"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChCTeMultimodal".to_owned(), crate::XmlValue::write_value(&self.ChCTeMultimodal));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeInfCTeNormInfServVinc {
    pub InfCTeMultimodal: std::vec::Vec<TCTeInfCTeInfCTeNormInfServVincInfCTeMultimodal>,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNormInfServVinc {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfCTeMultimodal: crate::XmlValue::read_value(&_value["InfCTeMultimodal"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfCTeMultimodal".to_owned(), crate::XmlValue::write_value(&self.InfCTeMultimodal));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeInfCTeNorm {
    pub InfCarga: TCTeInfCTeInfCTeNormInfCarga,
    pub InfDoc: std::option::Option<std::boxed::Box<TCTeInfCTeInfCTeNormInfDoc>>,
    pub DocAnt: std::option::Option<std::boxed::Box<TCTeInfCTeInfCTeNormDocAnt>>,
    pub InfModal: TCTeInfCTeInfCTeNormInfModal,
    pub VeicNovos: std::vec::Vec<TCTeInfCTeInfCTeNormVeicNovos>,
    pub Cobr: std::option::Option<std::boxed::Box<TCTeInfCTeInfCTeNormCobr>>,
    pub InfCTeSub: std::option::Option<std::boxed::Box<TCTeInfCTeInfCTeNormInfCTeSub>>,
    pub InfGlobalizado: std::option::Option<std::boxed::Box<TCTeInfCTeInfCTeNormInfGlobalizado>>,
    pub InfServVinc: std::option::Option<std::boxed::Box<TCTeInfCTeInfCTeNormInfServVinc>>,
}
impl crate::XmlValue for TCTeInfCTeInfCTeNorm {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfCarga: crate::XmlValue::read_value(&_value["InfCarga"])?,
            InfDoc: crate::XmlValue::read_value(&_value["InfDoc"])?,
            DocAnt: crate::XmlValue::read_value(&_value["DocAnt"])?,
            InfModal: crate::XmlValue::read_value(&_value["InfModal"])?,
            VeicNovos: crate::XmlValue::read_value(&_value["VeicNovos"])?,
            Cobr: crate::XmlValue::read_value(&_value["Cobr"])?,
            InfCTeSub: crate::XmlValue::read_value(&_value["InfCTeSub"])?,
            InfGlobalizado: crate::XmlValue::read_value(&_value["InfGlobalizado"])?,
            InfServVinc: crate::XmlValue::read_value(&_value["InfServVinc"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfCarga".to_owned(), crate::XmlValue::write_value(&self.InfCarga));
        fields.insert("InfDoc".to_owned(), crate::XmlValue::write_value(&self.InfDoc));
        fields.insert("DocAnt".to_owned(), crate::XmlValue::write_value(&self.DocAnt));
        fields.insert("InfModal".to_owned(), crate::XmlValue::write_value(&self.InfModal));
        fields.insert("VeicNovos".to_owned(), crate::XmlValue::write_value(&self.VeicNovos));
        fields.insert("Cobr".to_owned(), crate::XmlValue::write_value(&self.Cobr));
        fields.insert("InfCTeSub".to_owned(), crate::XmlValue::write_value(&self.InfCTeSub));
        fields.insert("InfGlobalizado".to_owned(), crate::XmlValue::write_value(&self.InfGlobalizado));
        fields.insert("InfServVinc".to_owned(), crate::XmlValue::write_value(&self.InfServVinc));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeInfCTeComp {
    pub ChCTe: TChDFe,
}
impl crate::XmlValue for TCTeInfCTeInfCTeComp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChCTe: crate::XmlValue::read_value(&_value["ChCTe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChCTe".to_owned(), crate::XmlValue::write_value(&self.ChCTe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeAutXML {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
}
impl crate::XmlValue for TCTeInfCTeAutXML {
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
pub struct TCTeInfCTeInfSolicNFF {
    pub XSolic: std::string::String,
}
impl crate::XmlValue for TCTeInfCTeInfSolicNFF {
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
pub struct TCTeInfCTeInfPAAPAASignature {
    pub SignatureValue: Base64Binary,
    pub RSAKeyValue: TRSAKeyValueType,
}
impl crate::XmlValue for TCTeInfCTeInfPAAPAASignature {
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
pub struct TCTeInfCTeInfPAA {
    pub CNPJPAA: TCNPJ,
    pub PAASignature: TCTeInfCTeInfPAAPAASignature,
}
impl crate::XmlValue for TCTeInfCTeInfPAA {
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
pub struct TCTeInfCTe {
    pub Versao: std::string::String,
    pub ID: std::string::String,
    pub Ide: TCTeInfCTeIde,
    pub Compl: std::option::Option<std::boxed::Box<TCTeInfCTeCompl>>,
    pub Emit: TCTeInfCTeEmit,
    pub Rem: std::option::Option<std::boxed::Box<TCTeInfCTeRem>>,
    pub Exped: std::option::Option<std::boxed::Box<TCTeInfCTeExped>>,
    pub Receb: std::option::Option<std::boxed::Box<TCTeInfCTeReceb>>,
    pub Dest: std::option::Option<std::boxed::Box<TCTeInfCTeDest>>,
    pub VPrest: TCTeInfCTeVPrest,
    pub Imp: TCTeInfCTeImp,
    pub PgtoVinc: std::option::Option<std::boxed::Box<TCTeInfCTePgtoVinc>>,
    pub InfCTeNorm: std::option::Option<std::boxed::Box<TCTeInfCTeInfCTeNorm>>,
    pub InfCTeComp: std::vec::Vec<TCTeInfCTeInfCTeComp>,
    pub AutXML: std::vec::Vec<TCTeInfCTeAutXML>,
    pub InfRespTec: std::option::Option<std::boxed::Box<TRespTec>>,
    pub InfSolicNFF: std::option::Option<std::boxed::Box<TCTeInfCTeInfSolicNFF>>,
    pub InfPAA: std::option::Option<std::boxed::Box<TCTeInfCTeInfPAA>>,
}
impl crate::XmlValue for TCTeInfCTe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            Ide: crate::XmlValue::read_value(&_value["Ide"])?,
            Compl: crate::XmlValue::read_value(&_value["Compl"])?,
            Emit: crate::XmlValue::read_value(&_value["Emit"])?,
            Rem: crate::XmlValue::read_value(&_value["Rem"])?,
            Exped: crate::XmlValue::read_value(&_value["Exped"])?,
            Receb: crate::XmlValue::read_value(&_value["Receb"])?,
            Dest: crate::XmlValue::read_value(&_value["Dest"])?,
            VPrest: crate::XmlValue::read_value(&_value["VPrest"])?,
            Imp: crate::XmlValue::read_value(&_value["Imp"])?,
            PgtoVinc: crate::XmlValue::read_value(&_value["PgtoVinc"])?,
            InfCTeNorm: crate::XmlValue::read_value(&_value["InfCTeNorm"])?,
            InfCTeComp: crate::XmlValue::read_value(&_value["InfCTeComp"])?,
            AutXML: crate::XmlValue::read_value(&_value["AutXML"])?,
            InfRespTec: crate::XmlValue::read_value(&_value["InfRespTec"])?,
            InfSolicNFF: crate::XmlValue::read_value(&_value["InfSolicNFF"])?,
            InfPAA: crate::XmlValue::read_value(&_value["InfPAA"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("Ide".to_owned(), crate::XmlValue::write_value(&self.Ide));
        fields.insert("Compl".to_owned(), crate::XmlValue::write_value(&self.Compl));
        fields.insert("Emit".to_owned(), crate::XmlValue::write_value(&self.Emit));
        fields.insert("Rem".to_owned(), crate::XmlValue::write_value(&self.Rem));
        fields.insert("Exped".to_owned(), crate::XmlValue::write_value(&self.Exped));
        fields.insert("Receb".to_owned(), crate::XmlValue::write_value(&self.Receb));
        fields.insert("Dest".to_owned(), crate::XmlValue::write_value(&self.Dest));
        fields.insert("VPrest".to_owned(), crate::XmlValue::write_value(&self.VPrest));
        fields.insert("Imp".to_owned(), crate::XmlValue::write_value(&self.Imp));
        fields.insert("PgtoVinc".to_owned(), crate::XmlValue::write_value(&self.PgtoVinc));
        fields.insert("InfCTeNorm".to_owned(), crate::XmlValue::write_value(&self.InfCTeNorm));
        fields.insert("InfCTeComp".to_owned(), crate::XmlValue::write_value(&self.InfCTeComp));
        fields.insert("AutXML".to_owned(), crate::XmlValue::write_value(&self.AutXML));
        fields.insert("InfRespTec".to_owned(), crate::XmlValue::write_value(&self.InfRespTec));
        fields.insert("InfSolicNFF".to_owned(), crate::XmlValue::write_value(&self.InfSolicNFF));
        fields.insert("InfPAA".to_owned(), crate::XmlValue::write_value(&self.InfPAA));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeInfCTeSupl {
    pub QRCodCTe: std::string::String,
}
impl crate::XmlValue for TCTeInfCTeSupl {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QRCodCTe: crate::XmlValue::read_value(&_value["QRCodCTe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QRCodCTe".to_owned(), crate::XmlValue::write_value(&self.QRCodCTe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTe {
    pub InfCTe: TCTeInfCTe,
    pub InfCTeSupl: std::option::Option<std::boxed::Box<TCTeInfCTeSupl>>,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TCTe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfCTe: crate::XmlValue::read_value(&_value["InfCTe"])?,
            InfCTeSupl: crate::XmlValue::read_value(&_value["InfCTeSupl"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfCTe".to_owned(), crate::XmlValue::write_value(&self.InfCTe));
        fields.insert("InfCTeSupl".to_owned(), crate::XmlValue::write_value(&self.InfCTeSupl));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeIdeInfPercurso {
    pub UFPer: TUF,
}
impl crate::XmlValue for TCTeOSInfCTeIdeInfPercurso {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            UFPer: crate::XmlValue::read_value(&_value["UFPer"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("UFPer".to_owned(), crate::XmlValue::write_value(&self.UFPer));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeIdeGPagAntecipado {
    pub ChDFePagAnt: std::vec::Vec<TChDFe>,
}
impl crate::XmlValue for TCTeOSInfCTeIdeGPagAntecipado {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChDFePagAnt: crate::XmlValue::read_value(&_value["ChDFePagAnt"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChDFePagAnt".to_owned(), crate::XmlValue::write_value(&self.ChDFePagAnt));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeIdeGMultaJuros {
    pub ChCTeRef: TChDFe,
}
impl crate::XmlValue for TCTeOSInfCTeIdeGMultaJuros {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChCTeRef: crate::XmlValue::read_value(&_value["ChCTeRef"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChCTeRef".to_owned(), crate::XmlValue::write_value(&self.ChCTeRef));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeIde {
    pub CUF: TCodUFIBGE,
    pub CCT: std::string::String,
    pub CFOP: TCFOP,
    pub NatOp: std::string::String,
    pub Mod: TModCTOS,
    pub Serie: std::string::String,
    pub NCT: TNF,
    pub DhEmi: std::string::String,
    pub TpImp: std::string::String,
    pub TpEmis: std::string::String,
    pub CDV: std::string::String,
    pub TpAmb: TAmb,
    pub TpCTe: TFinCTe,
    pub ProcEmi: TProcEmi,
    pub VerProc: std::string::String,
    pub CMunEnv: TCodMunIBGE,
    pub XMunEnv: std::string::String,
    pub UFEnv: TUF,
    pub Modal: TModTranspOS,
    pub TpServ: std::string::String,
    pub IndIEToma: std::string::String,
    pub CMunIni: std::option::Option<std::boxed::Box<TCodMunIBGE>>,
    pub XMunIni: std::option::Option<std::boxed::Box<std::string::String>>,
    pub UFIni: std::option::Option<std::boxed::Box<TUF>>,
    pub CMunFim: std::option::Option<std::boxed::Box<TCodMunIBGE>>,
    pub XMunFim: std::option::Option<std::boxed::Box<std::string::String>>,
    pub UFFim: std::option::Option<std::boxed::Box<TUF>>,
    pub InfPercurso: std::vec::Vec<TCTeOSInfCTeIdeInfPercurso>,
    pub DhCont: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub XJust: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GCompraGov: std::option::Option<std::boxed::Box<TCompraGovReduzido>>,
    pub TpPagAnt: std::option::Option<std::boxed::Box<TPagAnt>>,
    pub GPagAntecipado: std::option::Option<std::boxed::Box<TCTeOSInfCTeIdeGPagAntecipado>>,
    pub GMultaJuros: std::option::Option<std::boxed::Box<TCTeOSInfCTeIdeGMultaJuros>>,
}
impl crate::XmlValue for TCTeOSInfCTeIde {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            CCT: crate::XmlValue::read_value(&_value["CCT"])?,
            CFOP: crate::XmlValue::read_value(&_value["CFOP"])?,
            NatOp: crate::XmlValue::read_value(&_value["NatOp"])?,
            Mod: crate::XmlValue::read_value(&_value["Mod"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NCT: crate::XmlValue::read_value(&_value["NCT"])?,
            DhEmi: crate::XmlValue::read_value(&_value["DhEmi"])?,
            TpImp: crate::XmlValue::read_value(&_value["TpImp"])?,
            TpEmis: crate::XmlValue::read_value(&_value["TpEmis"])?,
            CDV: crate::XmlValue::read_value(&_value["CDV"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            TpCTe: crate::XmlValue::read_value(&_value["TpCTe"])?,
            ProcEmi: crate::XmlValue::read_value(&_value["ProcEmi"])?,
            VerProc: crate::XmlValue::read_value(&_value["VerProc"])?,
            CMunEnv: crate::XmlValue::read_value(&_value["CMunEnv"])?,
            XMunEnv: crate::XmlValue::read_value(&_value["XMunEnv"])?,
            UFEnv: crate::XmlValue::read_value(&_value["UFEnv"])?,
            Modal: crate::XmlValue::read_value(&_value["Modal"])?,
            TpServ: crate::XmlValue::read_value(&_value["TpServ"])?,
            IndIEToma: crate::XmlValue::read_value(&_value["IndIEToma"])?,
            CMunIni: crate::XmlValue::read_value(&_value["CMunIni"])?,
            XMunIni: crate::XmlValue::read_value(&_value["XMunIni"])?,
            UFIni: crate::XmlValue::read_value(&_value["UFIni"])?,
            CMunFim: crate::XmlValue::read_value(&_value["CMunFim"])?,
            XMunFim: crate::XmlValue::read_value(&_value["XMunFim"])?,
            UFFim: crate::XmlValue::read_value(&_value["UFFim"])?,
            InfPercurso: crate::XmlValue::read_value(&_value["InfPercurso"])?,
            DhCont: crate::XmlValue::read_value(&_value["DhCont"])?,
            XJust: crate::XmlValue::read_value(&_value["XJust"])?,
            GCompraGov: crate::XmlValue::read_value(&_value["GCompraGov"])?,
            TpPagAnt: crate::XmlValue::read_value(&_value["TpPagAnt"])?,
            GPagAntecipado: crate::XmlValue::read_value(&_value["GPagAntecipado"])?,
            GMultaJuros: crate::XmlValue::read_value(&_value["GMultaJuros"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CUF".to_owned(), crate::XmlValue::write_value(&self.CUF));
        fields.insert("CCT".to_owned(), crate::XmlValue::write_value(&self.CCT));
        fields.insert("CFOP".to_owned(), crate::XmlValue::write_value(&self.CFOP));
        fields.insert("NatOp".to_owned(), crate::XmlValue::write_value(&self.NatOp));
        fields.insert("Mod".to_owned(), crate::XmlValue::write_value(&self.Mod));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NCT".to_owned(), crate::XmlValue::write_value(&self.NCT));
        fields.insert("DhEmi".to_owned(), crate::XmlValue::write_value(&self.DhEmi));
        fields.insert("TpImp".to_owned(), crate::XmlValue::write_value(&self.TpImp));
        fields.insert("TpEmis".to_owned(), crate::XmlValue::write_value(&self.TpEmis));
        fields.insert("CDV".to_owned(), crate::XmlValue::write_value(&self.CDV));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("TpCTe".to_owned(), crate::XmlValue::write_value(&self.TpCTe));
        fields.insert("ProcEmi".to_owned(), crate::XmlValue::write_value(&self.ProcEmi));
        fields.insert("VerProc".to_owned(), crate::XmlValue::write_value(&self.VerProc));
        fields.insert("CMunEnv".to_owned(), crate::XmlValue::write_value(&self.CMunEnv));
        fields.insert("XMunEnv".to_owned(), crate::XmlValue::write_value(&self.XMunEnv));
        fields.insert("UFEnv".to_owned(), crate::XmlValue::write_value(&self.UFEnv));
        fields.insert("Modal".to_owned(), crate::XmlValue::write_value(&self.Modal));
        fields.insert("TpServ".to_owned(), crate::XmlValue::write_value(&self.TpServ));
        fields.insert("IndIEToma".to_owned(), crate::XmlValue::write_value(&self.IndIEToma));
        fields.insert("CMunIni".to_owned(), crate::XmlValue::write_value(&self.CMunIni));
        fields.insert("XMunIni".to_owned(), crate::XmlValue::write_value(&self.XMunIni));
        fields.insert("UFIni".to_owned(), crate::XmlValue::write_value(&self.UFIni));
        fields.insert("CMunFim".to_owned(), crate::XmlValue::write_value(&self.CMunFim));
        fields.insert("XMunFim".to_owned(), crate::XmlValue::write_value(&self.XMunFim));
        fields.insert("UFFim".to_owned(), crate::XmlValue::write_value(&self.UFFim));
        fields.insert("InfPercurso".to_owned(), crate::XmlValue::write_value(&self.InfPercurso));
        fields.insert("DhCont".to_owned(), crate::XmlValue::write_value(&self.DhCont));
        fields.insert("XJust".to_owned(), crate::XmlValue::write_value(&self.XJust));
        fields.insert("GCompraGov".to_owned(), crate::XmlValue::write_value(&self.GCompraGov));
        fields.insert("TpPagAnt".to_owned(), crate::XmlValue::write_value(&self.TpPagAnt));
        fields.insert("GPagAntecipado".to_owned(), crate::XmlValue::write_value(&self.GPagAntecipado));
        fields.insert("GMultaJuros".to_owned(), crate::XmlValue::write_value(&self.GMultaJuros));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeComplObsCont {
    pub XCampo: std::string::String,
    pub XTexto: std::string::String,
}
impl crate::XmlValue for TCTeOSInfCTeComplObsCont {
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
pub struct TCTeOSInfCTeComplObsFisco {
    pub XCampo: std::string::String,
    pub XTexto: std::string::String,
}
impl crate::XmlValue for TCTeOSInfCTeComplObsFisco {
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
pub struct TCTeOSInfCTeCompl {
    pub XCaracAd: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XCaracSer: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XEmi: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XObs: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ObsCont: std::vec::Vec<TCTeOSInfCTeComplObsCont>,
    pub ObsFisco: std::vec::Vec<TCTeOSInfCTeComplObsFisco>,
}
impl crate::XmlValue for TCTeOSInfCTeCompl {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XCaracAd: crate::XmlValue::read_value(&_value["XCaracAd"])?,
            XCaracSer: crate::XmlValue::read_value(&_value["XCaracSer"])?,
            XEmi: crate::XmlValue::read_value(&_value["XEmi"])?,
            XObs: crate::XmlValue::read_value(&_value["XObs"])?,
            ObsCont: crate::XmlValue::read_value(&_value["ObsCont"])?,
            ObsFisco: crate::XmlValue::read_value(&_value["ObsFisco"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XCaracAd".to_owned(), crate::XmlValue::write_value(&self.XCaracAd));
        fields.insert("XCaracSer".to_owned(), crate::XmlValue::write_value(&self.XCaracSer));
        fields.insert("XEmi".to_owned(), crate::XmlValue::write_value(&self.XEmi));
        fields.insert("XObs".to_owned(), crate::XmlValue::write_value(&self.XObs));
        fields.insert("ObsCont".to_owned(), crate::XmlValue::write_value(&self.ObsCont));
        fields.insert("ObsFisco".to_owned(), crate::XmlValue::write_value(&self.ObsFisco));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeEmit {
    pub CNPJ: TCNPJ,
    pub IE: std::string::String,
    pub IEST: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub XFant: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderEmit: TEndeEmi,
    pub CRT: TCRT,
    pub ISUFEmit: std::option::Option<std::boxed::Box<std::string::String>>,
    pub TpRegimeIBSCBS: std::option::Option<std::boxed::Box<TRegimeIBSCBS>>,
}
impl crate::XmlValue for TCTeOSInfCTeEmit {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            IEST: crate::XmlValue::read_value(&_value["IEST"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            XFant: crate::XmlValue::read_value(&_value["XFant"])?,
            EnderEmit: crate::XmlValue::read_value(&_value["EnderEmit"])?,
            CRT: crate::XmlValue::read_value(&_value["CRT"])?,
            ISUFEmit: crate::XmlValue::read_value(&_value["ISUFEmit"])?,
            TpRegimeIBSCBS: crate::XmlValue::read_value(&_value["TpRegimeIBSCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("IEST".to_owned(), crate::XmlValue::write_value(&self.IEST));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("XFant".to_owned(), crate::XmlValue::write_value(&self.XFant));
        fields.insert("EnderEmit".to_owned(), crate::XmlValue::write_value(&self.EnderEmit));
        fields.insert("CRT".to_owned(), crate::XmlValue::write_value(&self.CRT));
        fields.insert("ISUFEmit".to_owned(), crate::XmlValue::write_value(&self.ISUFEmit));
        fields.insert("TpRegimeIBSCBS".to_owned(), crate::XmlValue::write_value(&self.TpRegimeIBSCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeToma {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub XFant: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Fone: std::option::Option<std::boxed::Box<TFone>>,
    pub EnderToma: TEndereco,
    pub Email: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TCTeOSInfCTeToma {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            XFant: crate::XmlValue::read_value(&_value["XFant"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            EnderToma: crate::XmlValue::read_value(&_value["EnderToma"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("XFant".to_owned(), crate::XmlValue::write_value(&self.XFant));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("EnderToma".to_owned(), crate::XmlValue::write_value(&self.EnderToma));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeVPrestComp {
    pub XNome: std::string::String,
    pub VComp: TDec1302,
}
impl crate::XmlValue for TCTeOSInfCTeVPrestComp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            VComp: crate::XmlValue::read_value(&_value["VComp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("VComp".to_owned(), crate::XmlValue::write_value(&self.VComp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeVPrest {
    pub VTPrest: TDec1302,
    pub VTPrestLiq: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VRec: TDec1302,
    pub Comp: std::vec::Vec<TCTeOSInfCTeVPrestComp>,
}
impl crate::XmlValue for TCTeOSInfCTeVPrest {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VTPrest: crate::XmlValue::read_value(&_value["VTPrest"])?,
            VTPrestLiq: crate::XmlValue::read_value(&_value["VTPrestLiq"])?,
            VRec: crate::XmlValue::read_value(&_value["VRec"])?,
            Comp: crate::XmlValue::read_value(&_value["Comp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VTPrest".to_owned(), crate::XmlValue::write_value(&self.VTPrest));
        fields.insert("VTPrestLiq".to_owned(), crate::XmlValue::write_value(&self.VTPrestLiq));
        fields.insert("VRec".to_owned(), crate::XmlValue::write_value(&self.VRec));
        fields.insert("Comp".to_owned(), crate::XmlValue::write_value(&self.Comp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeImpICMSUFFim {
    pub VBCUFFim: TDec1302,
    pub PFCPUFFim: TDec0302,
    pub PICMSUFFim: TDec0302,
    pub PICMSInter: TDec0302,
    pub VFCPUFFim: TDec1302,
    pub VICMSUFFim: TDec1302,
    pub VICMSUFIni: TDec1302,
}
impl crate::XmlValue for TCTeOSInfCTeImpICMSUFFim {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCUFFim: crate::XmlValue::read_value(&_value["VBCUFFim"])?,
            PFCPUFFim: crate::XmlValue::read_value(&_value["PFCPUFFim"])?,
            PICMSUFFim: crate::XmlValue::read_value(&_value["PICMSUFFim"])?,
            PICMSInter: crate::XmlValue::read_value(&_value["PICMSInter"])?,
            VFCPUFFim: crate::XmlValue::read_value(&_value["VFCPUFFim"])?,
            VICMSUFFim: crate::XmlValue::read_value(&_value["VICMSUFFim"])?,
            VICMSUFIni: crate::XmlValue::read_value(&_value["VICMSUFIni"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCUFFim".to_owned(), crate::XmlValue::write_value(&self.VBCUFFim));
        fields.insert("PFCPUFFim".to_owned(), crate::XmlValue::write_value(&self.PFCPUFFim));
        fields.insert("PICMSUFFim".to_owned(), crate::XmlValue::write_value(&self.PICMSUFFim));
        fields.insert("PICMSInter".to_owned(), crate::XmlValue::write_value(&self.PICMSInter));
        fields.insert("VFCPUFFim".to_owned(), crate::XmlValue::write_value(&self.VFCPUFFim));
        fields.insert("VICMSUFFim".to_owned(), crate::XmlValue::write_value(&self.VICMSUFFim));
        fields.insert("VICMSUFIni".to_owned(), crate::XmlValue::write_value(&self.VICMSUFIni));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeImpInfTribFed {
    pub VPIS: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VCOFINS: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VIR: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VINSS: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VCSLL: std::option::Option<std::boxed::Box<TDec1302>>,
}
impl crate::XmlValue for TCTeOSInfCTeImpInfTribFed {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VPIS: crate::XmlValue::read_value(&_value["VPIS"])?,
            VCOFINS: crate::XmlValue::read_value(&_value["VCOFINS"])?,
            VIR: crate::XmlValue::read_value(&_value["VIR"])?,
            VINSS: crate::XmlValue::read_value(&_value["VINSS"])?,
            VCSLL: crate::XmlValue::read_value(&_value["VCSLL"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VPIS".to_owned(), crate::XmlValue::write_value(&self.VPIS));
        fields.insert("VCOFINS".to_owned(), crate::XmlValue::write_value(&self.VCOFINS));
        fields.insert("VIR".to_owned(), crate::XmlValue::write_value(&self.VIR));
        fields.insert("VINSS".to_owned(), crate::XmlValue::write_value(&self.VINSS));
        fields.insert("VCSLL".to_owned(), crate::XmlValue::write_value(&self.VCSLL));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeImp {
    pub ICMS: TImpOS,
    pub VTotTrib: std::option::Option<std::boxed::Box<TDec1302>>,
    pub InfAdFisco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ICMSUFFim: std::option::Option<std::boxed::Box<TCTeOSInfCTeImpICMSUFFim>>,
    pub InfTribFed: std::option::Option<std::boxed::Box<TCTeOSInfCTeImpInfTribFed>>,
    pub IBSCBS: std::option::Option<std::boxed::Box<TTribCTe>>,
    pub VTotDFe: std::option::Option<std::boxed::Box<TDec1302>>,
}
impl crate::XmlValue for TCTeOSInfCTeImp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ICMS: crate::XmlValue::read_value(&_value["ICMS"])?,
            VTotTrib: crate::XmlValue::read_value(&_value["VTotTrib"])?,
            InfAdFisco: crate::XmlValue::read_value(&_value["InfAdFisco"])?,
            ICMSUFFim: crate::XmlValue::read_value(&_value["ICMSUFFim"])?,
            InfTribFed: crate::XmlValue::read_value(&_value["InfTribFed"])?,
            IBSCBS: crate::XmlValue::read_value(&_value["IBSCBS"])?,
            VTotDFe: crate::XmlValue::read_value(&_value["VTotDFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ICMS".to_owned(), crate::XmlValue::write_value(&self.ICMS));
        fields.insert("VTotTrib".to_owned(), crate::XmlValue::write_value(&self.VTotTrib));
        fields.insert("InfAdFisco".to_owned(), crate::XmlValue::write_value(&self.InfAdFisco));
        fields.insert("ICMSUFFim".to_owned(), crate::XmlValue::write_value(&self.ICMSUFFim));
        fields.insert("InfTribFed".to_owned(), crate::XmlValue::write_value(&self.InfTribFed));
        fields.insert("IBSCBS".to_owned(), crate::XmlValue::write_value(&self.IBSCBS));
        fields.insert("VTotDFe".to_owned(), crate::XmlValue::write_value(&self.VTotDFe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTePgtoVinc {
    pub Pgto: std::vec::Vec<TPagamentoRTC>,
}
impl crate::XmlValue for TCTeOSInfCTePgtoVinc {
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
pub struct TCTeOSInfCTeInfCTeNormInfServicoInfQ {
    pub QCarga: TDec1104,
}
impl crate::XmlValue for TCTeOSInfCTeInfCTeNormInfServicoInfQ {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QCarga: crate::XmlValue::read_value(&_value["QCarga"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QCarga".to_owned(), crate::XmlValue::write_value(&self.QCarga));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeInfCTeNormInfServico {
    pub XDescServ: std::string::String,
    pub InfQ: std::option::Option<std::boxed::Box<TCTeOSInfCTeInfCTeNormInfServicoInfQ>>,
}
impl crate::XmlValue for TCTeOSInfCTeInfCTeNormInfServico {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XDescServ: crate::XmlValue::read_value(&_value["XDescServ"])?,
            InfQ: crate::XmlValue::read_value(&_value["InfQ"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XDescServ".to_owned(), crate::XmlValue::write_value(&self.XDescServ));
        fields.insert("InfQ".to_owned(), crate::XmlValue::write_value(&self.InfQ));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeInfCTeNormInfDocRef {
    pub NDoc: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Serie: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Subserie: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DEmi: std::option::Option<std::boxed::Box<TData>>,
    pub VDoc: std::option::Option<std::boxed::Box<TDec1302>>,
    pub ChBPe: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TCTeOSInfCTeInfCTeNormInfDocRef {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NDoc: crate::XmlValue::read_value(&_value["NDoc"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            Subserie: crate::XmlValue::read_value(&_value["Subserie"])?,
            DEmi: crate::XmlValue::read_value(&_value["DEmi"])?,
            VDoc: crate::XmlValue::read_value(&_value["VDoc"])?,
            ChBPe: crate::XmlValue::read_value(&_value["ChBPe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NDoc".to_owned(), crate::XmlValue::write_value(&self.NDoc));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("Subserie".to_owned(), crate::XmlValue::write_value(&self.Subserie));
        fields.insert("DEmi".to_owned(), crate::XmlValue::write_value(&self.DEmi));
        fields.insert("VDoc".to_owned(), crate::XmlValue::write_value(&self.VDoc));
        fields.insert("ChBPe".to_owned(), crate::XmlValue::write_value(&self.ChBPe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeInfCTeNormSeg {
    pub RespSeg: std::string::String,
    pub XSeg: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NApol: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TCTeOSInfCTeInfCTeNormSeg {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            RespSeg: crate::XmlValue::read_value(&_value["RespSeg"])?,
            XSeg: crate::XmlValue::read_value(&_value["XSeg"])?,
            NApol: crate::XmlValue::read_value(&_value["NApol"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("RespSeg".to_owned(), crate::XmlValue::write_value(&self.RespSeg));
        fields.insert("XSeg".to_owned(), crate::XmlValue::write_value(&self.XSeg));
        fields.insert("NApol".to_owned(), crate::XmlValue::write_value(&self.NApol));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeInfCTeNormInfModal {
    pub VersaoModal: std::string::String,
    pub Any: std::vec::Vec<RawElement>,
}
impl crate::XmlValue for TCTeOSInfCTeInfCTeNormInfModal {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VersaoModal: crate::XmlValue::read_value(&_value["VersaoModal"])?,
            Any: crate::XmlValue::read_value(&_value["Any"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VersaoModal".to_owned(), crate::XmlValue::write_value(&self.VersaoModal));
        fields.insert("Any".to_owned(), crate::XmlValue::write_value(&self.Any));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeInfCTeNormInfCTeSub {
    pub ChCTe: TChDFe,
}
impl crate::XmlValue for TCTeOSInfCTeInfCTeNormInfCTeSub {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChCTe: crate::XmlValue::read_value(&_value["ChCTe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChCTe".to_owned(), crate::XmlValue::write_value(&self.ChCTe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeInfCTeNormCobrFat {
    pub NFat: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VOrig: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VDesc: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VLiq: std::option::Option<std::boxed::Box<TDec1302Opc>>,
}
impl crate::XmlValue for TCTeOSInfCTeInfCTeNormCobrFat {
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
pub struct TCTeOSInfCTeInfCTeNormCobrDup {
    pub NDup: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DVenc: std::option::Option<std::boxed::Box<TData>>,
    pub VDup: std::option::Option<std::boxed::Box<TDec1302Opc>>,
}
impl crate::XmlValue for TCTeOSInfCTeInfCTeNormCobrDup {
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
pub struct TCTeOSInfCTeInfCTeNormCobr {
    pub Fat: std::option::Option<std::boxed::Box<TCTeOSInfCTeInfCTeNormCobrFat>>,
    pub Dup: std::vec::Vec<TCTeOSInfCTeInfCTeNormCobrDup>,
}
impl crate::XmlValue for TCTeOSInfCTeInfCTeNormCobr {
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
pub struct TCTeOSInfCTeInfCTeNormInfGTVeComp {
    pub TpComp: std::string::String,
    pub VComp: TDec1302,
    pub XComp: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TCTeOSInfCTeInfCTeNormInfGTVeComp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpComp: crate::XmlValue::read_value(&_value["TpComp"])?,
            VComp: crate::XmlValue::read_value(&_value["VComp"])?,
            XComp: crate::XmlValue::read_value(&_value["XComp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpComp".to_owned(), crate::XmlValue::write_value(&self.TpComp));
        fields.insert("VComp".to_owned(), crate::XmlValue::write_value(&self.VComp));
        fields.insert("XComp".to_owned(), crate::XmlValue::write_value(&self.XComp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeInfCTeNormInfGTVe {
    pub ChCTe: TChDFe,
    pub Comp: std::vec::Vec<TCTeOSInfCTeInfCTeNormInfGTVeComp>,
}
impl crate::XmlValue for TCTeOSInfCTeInfCTeNormInfGTVe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChCTe: crate::XmlValue::read_value(&_value["ChCTe"])?,
            Comp: crate::XmlValue::read_value(&_value["Comp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChCTe".to_owned(), crate::XmlValue::write_value(&self.ChCTe));
        fields.insert("Comp".to_owned(), crate::XmlValue::write_value(&self.Comp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeInfCTeNorm {
    pub InfServico: TCTeOSInfCTeInfCTeNormInfServico,
    pub InfDocRef: std::vec::Vec<TCTeOSInfCTeInfCTeNormInfDocRef>,
    pub Seg: std::vec::Vec<TCTeOSInfCTeInfCTeNormSeg>,
    pub InfModal: std::option::Option<std::boxed::Box<TCTeOSInfCTeInfCTeNormInfModal>>,
    pub InfCTeSub: std::option::Option<std::boxed::Box<TCTeOSInfCTeInfCTeNormInfCTeSub>>,
    pub RefCTeCanc: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Cobr: std::option::Option<std::boxed::Box<TCTeOSInfCTeInfCTeNormCobr>>,
    pub InfGTVe: std::vec::Vec<TCTeOSInfCTeInfCTeNormInfGTVe>,
}
impl crate::XmlValue for TCTeOSInfCTeInfCTeNorm {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfServico: crate::XmlValue::read_value(&_value["InfServico"])?,
            InfDocRef: crate::XmlValue::read_value(&_value["InfDocRef"])?,
            Seg: crate::XmlValue::read_value(&_value["Seg"])?,
            InfModal: crate::XmlValue::read_value(&_value["InfModal"])?,
            InfCTeSub: crate::XmlValue::read_value(&_value["InfCTeSub"])?,
            RefCTeCanc: crate::XmlValue::read_value(&_value["RefCTeCanc"])?,
            Cobr: crate::XmlValue::read_value(&_value["Cobr"])?,
            InfGTVe: crate::XmlValue::read_value(&_value["InfGTVe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfServico".to_owned(), crate::XmlValue::write_value(&self.InfServico));
        fields.insert("InfDocRef".to_owned(), crate::XmlValue::write_value(&self.InfDocRef));
        fields.insert("Seg".to_owned(), crate::XmlValue::write_value(&self.Seg));
        fields.insert("InfModal".to_owned(), crate::XmlValue::write_value(&self.InfModal));
        fields.insert("InfCTeSub".to_owned(), crate::XmlValue::write_value(&self.InfCTeSub));
        fields.insert("RefCTeCanc".to_owned(), crate::XmlValue::write_value(&self.RefCTeCanc));
        fields.insert("Cobr".to_owned(), crate::XmlValue::write_value(&self.Cobr));
        fields.insert("InfGTVe".to_owned(), crate::XmlValue::write_value(&self.InfGTVe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeInfCTeComp {
    pub ChCTe: TChDFe,
}
impl crate::XmlValue for TCTeOSInfCTeInfCTeComp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChCTe: crate::XmlValue::read_value(&_value["ChCTe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChCTe".to_owned(), crate::XmlValue::write_value(&self.ChCTe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeAutXML {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
}
impl crate::XmlValue for TCTeOSInfCTeAutXML {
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
pub struct TCTeOSInfCTe {
    pub Versao: std::string::String,
    pub ID: std::string::String,
    pub Ide: TCTeOSInfCTeIde,
    pub Compl: std::option::Option<std::boxed::Box<TCTeOSInfCTeCompl>>,
    pub Emit: TCTeOSInfCTeEmit,
    pub Toma: std::option::Option<std::boxed::Box<TCTeOSInfCTeToma>>,
    pub VPrest: TCTeOSInfCTeVPrest,
    pub Imp: TCTeOSInfCTeImp,
    pub PgtoVinc: std::option::Option<std::boxed::Box<TCTeOSInfCTePgtoVinc>>,
    pub InfCTeNorm: std::option::Option<std::boxed::Box<TCTeOSInfCTeInfCTeNorm>>,
    pub InfCTeComp: std::vec::Vec<TCTeOSInfCTeInfCTeComp>,
    pub AutXML: std::vec::Vec<TCTeOSInfCTeAutXML>,
    pub InfRespTec: std::option::Option<std::boxed::Box<TRespTec>>,
}
impl crate::XmlValue for TCTeOSInfCTe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            Ide: crate::XmlValue::read_value(&_value["Ide"])?,
            Compl: crate::XmlValue::read_value(&_value["Compl"])?,
            Emit: crate::XmlValue::read_value(&_value["Emit"])?,
            Toma: crate::XmlValue::read_value(&_value["Toma"])?,
            VPrest: crate::XmlValue::read_value(&_value["VPrest"])?,
            Imp: crate::XmlValue::read_value(&_value["Imp"])?,
            PgtoVinc: crate::XmlValue::read_value(&_value["PgtoVinc"])?,
            InfCTeNorm: crate::XmlValue::read_value(&_value["InfCTeNorm"])?,
            InfCTeComp: crate::XmlValue::read_value(&_value["InfCTeComp"])?,
            AutXML: crate::XmlValue::read_value(&_value["AutXML"])?,
            InfRespTec: crate::XmlValue::read_value(&_value["InfRespTec"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("Ide".to_owned(), crate::XmlValue::write_value(&self.Ide));
        fields.insert("Compl".to_owned(), crate::XmlValue::write_value(&self.Compl));
        fields.insert("Emit".to_owned(), crate::XmlValue::write_value(&self.Emit));
        fields.insert("Toma".to_owned(), crate::XmlValue::write_value(&self.Toma));
        fields.insert("VPrest".to_owned(), crate::XmlValue::write_value(&self.VPrest));
        fields.insert("Imp".to_owned(), crate::XmlValue::write_value(&self.Imp));
        fields.insert("PgtoVinc".to_owned(), crate::XmlValue::write_value(&self.PgtoVinc));
        fields.insert("InfCTeNorm".to_owned(), crate::XmlValue::write_value(&self.InfCTeNorm));
        fields.insert("InfCTeComp".to_owned(), crate::XmlValue::write_value(&self.InfCTeComp));
        fields.insert("AutXML".to_owned(), crate::XmlValue::write_value(&self.AutXML));
        fields.insert("InfRespTec".to_owned(), crate::XmlValue::write_value(&self.InfRespTec));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOSInfCTeSupl {
    pub QRCodCTe: std::string::String,
}
impl crate::XmlValue for TCTeOSInfCTeSupl {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QRCodCTe: crate::XmlValue::read_value(&_value["QRCodCTe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QRCodCTe".to_owned(), crate::XmlValue::write_value(&self.QRCodCTe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeOS {
    pub Versao: std::string::String,
    pub InfCTe: TCTeOSInfCTe,
    pub InfCTeSupl: std::option::Option<std::boxed::Box<TCTeOSInfCTeSupl>>,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TCTeOS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            InfCTe: crate::XmlValue::read_value(&_value["InfCTe"])?,
            InfCTeSupl: crate::XmlValue::read_value(&_value["InfCTeSupl"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("InfCTe".to_owned(), crate::XmlValue::write_value(&self.InfCTe));
        fields.insert("InfCTeSupl".to_owned(), crate::XmlValue::write_value(&self.InfCTeSupl));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeIdeGPagAntecipado {
    pub ChDFePagAnt: std::vec::Vec<TChDFe>,
}
impl crate::XmlValue for TCTeSimpInfCTeIdeGPagAntecipado {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChDFePagAnt: crate::XmlValue::read_value(&_value["ChDFePagAnt"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChDFePagAnt".to_owned(), crate::XmlValue::write_value(&self.ChDFePagAnt));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeIdeGMultaJuros {
    pub ChCTeRef: TChDFe,
}
impl crate::XmlValue for TCTeSimpInfCTeIdeGMultaJuros {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChCTeRef: crate::XmlValue::read_value(&_value["ChCTeRef"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChCTeRef".to_owned(), crate::XmlValue::write_value(&self.ChCTeRef));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeIde {
    pub CUF: TCodUFIBGE,
    pub CCT: std::string::String,
    pub CFOP: TCFOP,
    pub NatOp: std::string::String,
    pub Mod: TModCT,
    pub Serie: std::string::String,
    pub NCT: TNF,
    pub DhEmi: std::string::String,
    pub TpImp: std::string::String,
    pub TpEmis: std::string::String,
    pub CDV: std::string::String,
    pub TpAmb: TAmb,
    pub TpCTe: TFinCTeSimp,
    pub ProcEmi: TProcEmiCTe,
    pub VerProc: std::string::String,
    pub CMunEnv: TCodMunIBGE,
    pub XMunEnv: std::string::String,
    pub UFEnv: TUF,
    pub Modal: TModTranspSimp,
    pub TpServ: std::string::String,
    pub UFIni: TUF,
    pub UFFim: TUF,
    pub Retira: std::string::String,
    pub XDetRetira: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DhCont: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub XJust: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GCompraGov: std::option::Option<std::boxed::Box<TCompraGovReduzido>>,
    pub TpPagAnt: std::option::Option<std::boxed::Box<TPagAnt>>,
    pub GPagAntecipado: std::option::Option<std::boxed::Box<TCTeSimpInfCTeIdeGPagAntecipado>>,
    pub GMultaJuros: std::option::Option<std::boxed::Box<TCTeSimpInfCTeIdeGMultaJuros>>,
}
impl crate::XmlValue for TCTeSimpInfCTeIde {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            CCT: crate::XmlValue::read_value(&_value["CCT"])?,
            CFOP: crate::XmlValue::read_value(&_value["CFOP"])?,
            NatOp: crate::XmlValue::read_value(&_value["NatOp"])?,
            Mod: crate::XmlValue::read_value(&_value["Mod"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NCT: crate::XmlValue::read_value(&_value["NCT"])?,
            DhEmi: crate::XmlValue::read_value(&_value["DhEmi"])?,
            TpImp: crate::XmlValue::read_value(&_value["TpImp"])?,
            TpEmis: crate::XmlValue::read_value(&_value["TpEmis"])?,
            CDV: crate::XmlValue::read_value(&_value["CDV"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            TpCTe: crate::XmlValue::read_value(&_value["TpCTe"])?,
            ProcEmi: crate::XmlValue::read_value(&_value["ProcEmi"])?,
            VerProc: crate::XmlValue::read_value(&_value["VerProc"])?,
            CMunEnv: crate::XmlValue::read_value(&_value["CMunEnv"])?,
            XMunEnv: crate::XmlValue::read_value(&_value["XMunEnv"])?,
            UFEnv: crate::XmlValue::read_value(&_value["UFEnv"])?,
            Modal: crate::XmlValue::read_value(&_value["Modal"])?,
            TpServ: crate::XmlValue::read_value(&_value["TpServ"])?,
            UFIni: crate::XmlValue::read_value(&_value["UFIni"])?,
            UFFim: crate::XmlValue::read_value(&_value["UFFim"])?,
            Retira: crate::XmlValue::read_value(&_value["Retira"])?,
            XDetRetira: crate::XmlValue::read_value(&_value["XDetRetira"])?,
            DhCont: crate::XmlValue::read_value(&_value["DhCont"])?,
            XJust: crate::XmlValue::read_value(&_value["XJust"])?,
            GCompraGov: crate::XmlValue::read_value(&_value["GCompraGov"])?,
            TpPagAnt: crate::XmlValue::read_value(&_value["TpPagAnt"])?,
            GPagAntecipado: crate::XmlValue::read_value(&_value["GPagAntecipado"])?,
            GMultaJuros: crate::XmlValue::read_value(&_value["GMultaJuros"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CUF".to_owned(), crate::XmlValue::write_value(&self.CUF));
        fields.insert("CCT".to_owned(), crate::XmlValue::write_value(&self.CCT));
        fields.insert("CFOP".to_owned(), crate::XmlValue::write_value(&self.CFOP));
        fields.insert("NatOp".to_owned(), crate::XmlValue::write_value(&self.NatOp));
        fields.insert("Mod".to_owned(), crate::XmlValue::write_value(&self.Mod));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NCT".to_owned(), crate::XmlValue::write_value(&self.NCT));
        fields.insert("DhEmi".to_owned(), crate::XmlValue::write_value(&self.DhEmi));
        fields.insert("TpImp".to_owned(), crate::XmlValue::write_value(&self.TpImp));
        fields.insert("TpEmis".to_owned(), crate::XmlValue::write_value(&self.TpEmis));
        fields.insert("CDV".to_owned(), crate::XmlValue::write_value(&self.CDV));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("TpCTe".to_owned(), crate::XmlValue::write_value(&self.TpCTe));
        fields.insert("ProcEmi".to_owned(), crate::XmlValue::write_value(&self.ProcEmi));
        fields.insert("VerProc".to_owned(), crate::XmlValue::write_value(&self.VerProc));
        fields.insert("CMunEnv".to_owned(), crate::XmlValue::write_value(&self.CMunEnv));
        fields.insert("XMunEnv".to_owned(), crate::XmlValue::write_value(&self.XMunEnv));
        fields.insert("UFEnv".to_owned(), crate::XmlValue::write_value(&self.UFEnv));
        fields.insert("Modal".to_owned(), crate::XmlValue::write_value(&self.Modal));
        fields.insert("TpServ".to_owned(), crate::XmlValue::write_value(&self.TpServ));
        fields.insert("UFIni".to_owned(), crate::XmlValue::write_value(&self.UFIni));
        fields.insert("UFFim".to_owned(), crate::XmlValue::write_value(&self.UFFim));
        fields.insert("Retira".to_owned(), crate::XmlValue::write_value(&self.Retira));
        fields.insert("XDetRetira".to_owned(), crate::XmlValue::write_value(&self.XDetRetira));
        fields.insert("DhCont".to_owned(), crate::XmlValue::write_value(&self.DhCont));
        fields.insert("XJust".to_owned(), crate::XmlValue::write_value(&self.XJust));
        fields.insert("GCompraGov".to_owned(), crate::XmlValue::write_value(&self.GCompraGov));
        fields.insert("TpPagAnt".to_owned(), crate::XmlValue::write_value(&self.TpPagAnt));
        fields.insert("GPagAntecipado".to_owned(), crate::XmlValue::write_value(&self.GPagAntecipado));
        fields.insert("GMultaJuros".to_owned(), crate::XmlValue::write_value(&self.GMultaJuros));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeComplFluxoPass {
    pub XPass: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TCTeSimpInfCTeComplFluxoPass {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XPass: crate::XmlValue::read_value(&_value["XPass"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XPass".to_owned(), crate::XmlValue::write_value(&self.XPass));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeComplFluxo {
    pub XOrig: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Pass: std::vec::Vec<TCTeSimpInfCTeComplFluxoPass>,
    pub XDest: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XRota: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TCTeSimpInfCTeComplFluxo {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XOrig: crate::XmlValue::read_value(&_value["XOrig"])?,
            Pass: crate::XmlValue::read_value(&_value["Pass"])?,
            XDest: crate::XmlValue::read_value(&_value["XDest"])?,
            XRota: crate::XmlValue::read_value(&_value["XRota"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XOrig".to_owned(), crate::XmlValue::write_value(&self.XOrig));
        fields.insert("Pass".to_owned(), crate::XmlValue::write_value(&self.Pass));
        fields.insert("XDest".to_owned(), crate::XmlValue::write_value(&self.XDest));
        fields.insert("XRota".to_owned(), crate::XmlValue::write_value(&self.XRota));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeComplObsCont {
    pub XCampo: std::string::String,
    pub XTexto: std::string::String,
}
impl crate::XmlValue for TCTeSimpInfCTeComplObsCont {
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
pub struct TCTeSimpInfCTeComplObsFisco {
    pub XCampo: std::string::String,
    pub XTexto: std::string::String,
}
impl crate::XmlValue for TCTeSimpInfCTeComplObsFisco {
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
pub struct TCTeSimpInfCTeCompl {
    pub XCaracAd: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XCaracSer: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Fluxo: std::option::Option<std::boxed::Box<TCTeSimpInfCTeComplFluxo>>,
    pub XObs: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ObsCont: std::vec::Vec<TCTeSimpInfCTeComplObsCont>,
    pub ObsFisco: std::vec::Vec<TCTeSimpInfCTeComplObsFisco>,
}
impl crate::XmlValue for TCTeSimpInfCTeCompl {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XCaracAd: crate::XmlValue::read_value(&_value["XCaracAd"])?,
            XCaracSer: crate::XmlValue::read_value(&_value["XCaracSer"])?,
            Fluxo: crate::XmlValue::read_value(&_value["Fluxo"])?,
            XObs: crate::XmlValue::read_value(&_value["XObs"])?,
            ObsCont: crate::XmlValue::read_value(&_value["ObsCont"])?,
            ObsFisco: crate::XmlValue::read_value(&_value["ObsFisco"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XCaracAd".to_owned(), crate::XmlValue::write_value(&self.XCaracAd));
        fields.insert("XCaracSer".to_owned(), crate::XmlValue::write_value(&self.XCaracSer));
        fields.insert("Fluxo".to_owned(), crate::XmlValue::write_value(&self.Fluxo));
        fields.insert("XObs".to_owned(), crate::XmlValue::write_value(&self.XObs));
        fields.insert("ObsCont".to_owned(), crate::XmlValue::write_value(&self.ObsCont));
        fields.insert("ObsFisco".to_owned(), crate::XmlValue::write_value(&self.ObsFisco));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeEmit {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IEST: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub XFant: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderEmit: TEndeEmi,
    pub CRT: TCRT,
    pub ISUFEmit: std::option::Option<std::boxed::Box<std::string::String>>,
    pub TpRegimeIBSCBS: std::option::Option<std::boxed::Box<TRegimeIBSCBS>>,
}
impl crate::XmlValue for TCTeSimpInfCTeEmit {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            IEST: crate::XmlValue::read_value(&_value["IEST"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            XFant: crate::XmlValue::read_value(&_value["XFant"])?,
            EnderEmit: crate::XmlValue::read_value(&_value["EnderEmit"])?,
            CRT: crate::XmlValue::read_value(&_value["CRT"])?,
            ISUFEmit: crate::XmlValue::read_value(&_value["ISUFEmit"])?,
            TpRegimeIBSCBS: crate::XmlValue::read_value(&_value["TpRegimeIBSCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("IEST".to_owned(), crate::XmlValue::write_value(&self.IEST));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("XFant".to_owned(), crate::XmlValue::write_value(&self.XFant));
        fields.insert("EnderEmit".to_owned(), crate::XmlValue::write_value(&self.EnderEmit));
        fields.insert("CRT".to_owned(), crate::XmlValue::write_value(&self.CRT));
        fields.insert("ISUFEmit".to_owned(), crate::XmlValue::write_value(&self.ISUFEmit));
        fields.insert("TpRegimeIBSCBS".to_owned(), crate::XmlValue::write_value(&self.TpRegimeIBSCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeToma {
    pub Toma: std::string::String,
    pub IndIEToma: std::string::String,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub ISUF: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Fone: std::option::Option<std::boxed::Box<TFone>>,
    pub EnderToma: TEndereco,
    pub Email: std::option::Option<std::boxed::Box<TEmail>>,
}
impl crate::XmlValue for TCTeSimpInfCTeToma {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Toma: crate::XmlValue::read_value(&_value["Toma"])?,
            IndIEToma: crate::XmlValue::read_value(&_value["IndIEToma"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            ISUF: crate::XmlValue::read_value(&_value["ISUF"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            EnderToma: crate::XmlValue::read_value(&_value["EnderToma"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Toma".to_owned(), crate::XmlValue::write_value(&self.Toma));
        fields.insert("IndIEToma".to_owned(), crate::XmlValue::write_value(&self.IndIEToma));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("ISUF".to_owned(), crate::XmlValue::write_value(&self.ISUF));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("EnderToma".to_owned(), crate::XmlValue::write_value(&self.EnderToma));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeInfCargaInfQ {
    pub CUnid: std::string::String,
    pub TpMed: std::string::String,
    pub QCarga: TDec1104,
}
impl crate::XmlValue for TCTeSimpInfCTeInfCargaInfQ {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CUnid: crate::XmlValue::read_value(&_value["CUnid"])?,
            TpMed: crate::XmlValue::read_value(&_value["TpMed"])?,
            QCarga: crate::XmlValue::read_value(&_value["QCarga"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CUnid".to_owned(), crate::XmlValue::write_value(&self.CUnid));
        fields.insert("TpMed".to_owned(), crate::XmlValue::write_value(&self.TpMed));
        fields.insert("QCarga".to_owned(), crate::XmlValue::write_value(&self.QCarga));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeInfCarga {
    pub VCarga: TDec1302,
    pub ProPred: std::string::String,
    pub XOutCat: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfQ: std::vec::Vec<TCTeSimpInfCTeInfCargaInfQ>,
    pub VCargaAverb: std::option::Option<std::boxed::Box<TDec1302Opc>>,
}
impl crate::XmlValue for TCTeSimpInfCTeInfCarga {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VCarga: crate::XmlValue::read_value(&_value["VCarga"])?,
            ProPred: crate::XmlValue::read_value(&_value["ProPred"])?,
            XOutCat: crate::XmlValue::read_value(&_value["XOutCat"])?,
            InfQ: crate::XmlValue::read_value(&_value["InfQ"])?,
            VCargaAverb: crate::XmlValue::read_value(&_value["VCargaAverb"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VCarga".to_owned(), crate::XmlValue::write_value(&self.VCarga));
        fields.insert("ProPred".to_owned(), crate::XmlValue::write_value(&self.ProPred));
        fields.insert("XOutCat".to_owned(), crate::XmlValue::write_value(&self.XOutCat));
        fields.insert("InfQ".to_owned(), crate::XmlValue::write_value(&self.InfQ));
        fields.insert("VCargaAverb".to_owned(), crate::XmlValue::write_value(&self.VCargaAverb));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeDetComp {
    pub XNome: std::string::String,
    pub VComp: TDec1302,
}
impl crate::XmlValue for TCTeSimpInfCTeDetComp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            VComp: crate::XmlValue::read_value(&_value["VComp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("VComp".to_owned(), crate::XmlValue::write_value(&self.VComp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeDetInfNFe {
    pub ChNFe: std::string::String,
    pub PIN: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DPrev: std::option::Option<std::boxed::Box<TData>>,
    pub InfUnidCarga: std::vec::Vec<TUnidCarga>,
    pub InfUnidTransp: std::vec::Vec<TUnidadeTransp>,
}
impl crate::XmlValue for TCTeSimpInfCTeDetInfNFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChNFe: crate::XmlValue::read_value(&_value["ChNFe"])?,
            PIN: crate::XmlValue::read_value(&_value["PIN"])?,
            DPrev: crate::XmlValue::read_value(&_value["DPrev"])?,
            InfUnidCarga: crate::XmlValue::read_value(&_value["InfUnidCarga"])?,
            InfUnidTransp: crate::XmlValue::read_value(&_value["InfUnidTransp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChNFe".to_owned(), crate::XmlValue::write_value(&self.ChNFe));
        fields.insert("PIN".to_owned(), crate::XmlValue::write_value(&self.PIN));
        fields.insert("DPrev".to_owned(), crate::XmlValue::write_value(&self.DPrev));
        fields.insert("InfUnidCarga".to_owned(), crate::XmlValue::write_value(&self.InfUnidCarga));
        fields.insert("InfUnidTransp".to_owned(), crate::XmlValue::write_value(&self.InfUnidTransp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeDetInfDocAntInfNFeTranspParcial {
    pub ChNFe: TChDFe,
}
impl crate::XmlValue for TCTeSimpInfCTeDetInfDocAntInfNFeTranspParcial {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChNFe: crate::XmlValue::read_value(&_value["ChNFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChNFe".to_owned(), crate::XmlValue::write_value(&self.ChNFe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeDetInfDocAnt {
    pub ChCTe: TChDFe,
    pub TpPrest: std::string::String,
    pub InfNFeTranspParcial: std::vec::Vec<TCTeSimpInfCTeDetInfDocAntInfNFeTranspParcial>,
}
impl crate::XmlValue for TCTeSimpInfCTeDetInfDocAnt {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChCTe: crate::XmlValue::read_value(&_value["ChCTe"])?,
            TpPrest: crate::XmlValue::read_value(&_value["TpPrest"])?,
            InfNFeTranspParcial: crate::XmlValue::read_value(&_value["InfNFeTranspParcial"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChCTe".to_owned(), crate::XmlValue::write_value(&self.ChCTe));
        fields.insert("TpPrest".to_owned(), crate::XmlValue::write_value(&self.TpPrest));
        fields.insert("InfNFeTranspParcial".to_owned(), crate::XmlValue::write_value(&self.InfNFeTranspParcial));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeDet {
    pub NItem: std::string::String,
    pub CMunIni: TCodMunIBGE,
    pub XMunIni: std::string::String,
    pub CMunFim: TCodMunIBGE,
    pub XMunFim: std::string::String,
    pub VPrest: TDec1302,
    pub VPrestLiq: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VRec: TDec1302,
    pub Comp: std::vec::Vec<TCTeSimpInfCTeDetComp>,
    pub IBSCBS: std::option::Option<std::boxed::Box<TTribCTe>>,
    pub InfNFe: std::vec::Vec<TCTeSimpInfCTeDetInfNFe>,
    pub InfDocAnt: std::vec::Vec<TCTeSimpInfCTeDetInfDocAnt>,
}
impl crate::XmlValue for TCTeSimpInfCTeDet {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NItem: crate::XmlValue::read_value(&_value["NItem"])?,
            CMunIni: crate::XmlValue::read_value(&_value["CMunIni"])?,
            XMunIni: crate::XmlValue::read_value(&_value["XMunIni"])?,
            CMunFim: crate::XmlValue::read_value(&_value["CMunFim"])?,
            XMunFim: crate::XmlValue::read_value(&_value["XMunFim"])?,
            VPrest: crate::XmlValue::read_value(&_value["VPrest"])?,
            VPrestLiq: crate::XmlValue::read_value(&_value["VPrestLiq"])?,
            VRec: crate::XmlValue::read_value(&_value["VRec"])?,
            Comp: crate::XmlValue::read_value(&_value["Comp"])?,
            IBSCBS: crate::XmlValue::read_value(&_value["IBSCBS"])?,
            InfNFe: crate::XmlValue::read_value(&_value["InfNFe"])?,
            InfDocAnt: crate::XmlValue::read_value(&_value["InfDocAnt"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NItem".to_owned(), crate::XmlValue::write_value(&self.NItem));
        fields.insert("CMunIni".to_owned(), crate::XmlValue::write_value(&self.CMunIni));
        fields.insert("XMunIni".to_owned(), crate::XmlValue::write_value(&self.XMunIni));
        fields.insert("CMunFim".to_owned(), crate::XmlValue::write_value(&self.CMunFim));
        fields.insert("XMunFim".to_owned(), crate::XmlValue::write_value(&self.XMunFim));
        fields.insert("VPrest".to_owned(), crate::XmlValue::write_value(&self.VPrest));
        fields.insert("VPrestLiq".to_owned(), crate::XmlValue::write_value(&self.VPrestLiq));
        fields.insert("VRec".to_owned(), crate::XmlValue::write_value(&self.VRec));
        fields.insert("Comp".to_owned(), crate::XmlValue::write_value(&self.Comp));
        fields.insert("IBSCBS".to_owned(), crate::XmlValue::write_value(&self.IBSCBS));
        fields.insert("InfNFe".to_owned(), crate::XmlValue::write_value(&self.InfNFe));
        fields.insert("InfDocAnt".to_owned(), crate::XmlValue::write_value(&self.InfDocAnt));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeInfModal {
    pub VersaoModal: std::string::String,
    pub Any: std::vec::Vec<RawElement>,
}
impl crate::XmlValue for TCTeSimpInfCTeInfModal {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VersaoModal: crate::XmlValue::read_value(&_value["VersaoModal"])?,
            Any: crate::XmlValue::read_value(&_value["Any"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VersaoModal".to_owned(), crate::XmlValue::write_value(&self.VersaoModal));
        fields.insert("Any".to_owned(), crate::XmlValue::write_value(&self.Any));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeCobrFat {
    pub NFat: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VOrig: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VDesc: std::option::Option<std::boxed::Box<TDec1302Opc>>,
    pub VLiq: std::option::Option<std::boxed::Box<TDec1302Opc>>,
}
impl crate::XmlValue for TCTeSimpInfCTeCobrFat {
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
pub struct TCTeSimpInfCTeCobrDup {
    pub NDup: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DVenc: std::option::Option<std::boxed::Box<TData>>,
    pub VDup: std::option::Option<std::boxed::Box<TDec1302Opc>>,
}
impl crate::XmlValue for TCTeSimpInfCTeCobrDup {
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
pub struct TCTeSimpInfCTeCobr {
    pub Fat: std::option::Option<std::boxed::Box<TCTeSimpInfCTeCobrFat>>,
    pub Dup: std::vec::Vec<TCTeSimpInfCTeCobrDup>,
}
impl crate::XmlValue for TCTeSimpInfCTeCobr {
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
pub struct TCTeSimpInfCTeInfCTeSub {
    pub ChCTe: TChDFe,
    pub IndAlteraToma: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TCTeSimpInfCTeInfCTeSub {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChCTe: crate::XmlValue::read_value(&_value["ChCTe"])?,
            IndAlteraToma: crate::XmlValue::read_value(&_value["IndAlteraToma"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChCTe".to_owned(), crate::XmlValue::write_value(&self.ChCTe));
        fields.insert("IndAlteraToma".to_owned(), crate::XmlValue::write_value(&self.IndAlteraToma));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeImpICMSUFFim {
    pub VBCUFFim: TDec1302,
    pub PFCPUFFim: TDec0302,
    pub PICMSUFFim: TDec0302,
    pub PICMSInter: TDec0302,
    pub VFCPUFFim: TDec1302,
    pub VICMSUFFim: TDec1302,
    pub VICMSUFIni: TDec1302,
}
impl crate::XmlValue for TCTeSimpInfCTeImpICMSUFFim {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCUFFim: crate::XmlValue::read_value(&_value["VBCUFFim"])?,
            PFCPUFFim: crate::XmlValue::read_value(&_value["PFCPUFFim"])?,
            PICMSUFFim: crate::XmlValue::read_value(&_value["PICMSUFFim"])?,
            PICMSInter: crate::XmlValue::read_value(&_value["PICMSInter"])?,
            VFCPUFFim: crate::XmlValue::read_value(&_value["VFCPUFFim"])?,
            VICMSUFFim: crate::XmlValue::read_value(&_value["VICMSUFFim"])?,
            VICMSUFIni: crate::XmlValue::read_value(&_value["VICMSUFIni"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCUFFim".to_owned(), crate::XmlValue::write_value(&self.VBCUFFim));
        fields.insert("PFCPUFFim".to_owned(), crate::XmlValue::write_value(&self.PFCPUFFim));
        fields.insert("PICMSUFFim".to_owned(), crate::XmlValue::write_value(&self.PICMSUFFim));
        fields.insert("PICMSInter".to_owned(), crate::XmlValue::write_value(&self.PICMSInter));
        fields.insert("VFCPUFFim".to_owned(), crate::XmlValue::write_value(&self.VFCPUFFim));
        fields.insert("VICMSUFFim".to_owned(), crate::XmlValue::write_value(&self.VICMSUFFim));
        fields.insert("VICMSUFIni".to_owned(), crate::XmlValue::write_value(&self.VICMSUFIni));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeImp {
    pub ICMS: TImp,
    pub VTotTrib: std::option::Option<std::boxed::Box<TDec1302>>,
    pub InfAdFisco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ICMSUFFim: std::option::Option<std::boxed::Box<TCTeSimpInfCTeImpICMSUFFim>>,
}
impl crate::XmlValue for TCTeSimpInfCTeImp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ICMS: crate::XmlValue::read_value(&_value["ICMS"])?,
            VTotTrib: crate::XmlValue::read_value(&_value["VTotTrib"])?,
            InfAdFisco: crate::XmlValue::read_value(&_value["InfAdFisco"])?,
            ICMSUFFim: crate::XmlValue::read_value(&_value["ICMSUFFim"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ICMS".to_owned(), crate::XmlValue::write_value(&self.ICMS));
        fields.insert("VTotTrib".to_owned(), crate::XmlValue::write_value(&self.VTotTrib));
        fields.insert("InfAdFisco".to_owned(), crate::XmlValue::write_value(&self.InfAdFisco));
        fields.insert("ICMSUFFim".to_owned(), crate::XmlValue::write_value(&self.ICMSUFFim));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTePgtoVinc {
    pub Pgto: std::vec::Vec<TPagamentoRTC>,
}
impl crate::XmlValue for TCTeSimpInfCTePgtoVinc {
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
pub struct TCTeSimpInfCTeTotal {
    pub VTPrest: TDec1302,
    pub VTPrestLiq: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VTRec: TDec1302,
    pub IBSCBSTot: std::option::Option<std::boxed::Box<TIBSCBSTot>>,
    pub VTotDFe: std::option::Option<std::boxed::Box<TDec1302>>,
}
impl crate::XmlValue for TCTeSimpInfCTeTotal {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VTPrest: crate::XmlValue::read_value(&_value["VTPrest"])?,
            VTPrestLiq: crate::XmlValue::read_value(&_value["VTPrestLiq"])?,
            VTRec: crate::XmlValue::read_value(&_value["VTRec"])?,
            IBSCBSTot: crate::XmlValue::read_value(&_value["IBSCBSTot"])?,
            VTotDFe: crate::XmlValue::read_value(&_value["VTotDFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VTPrest".to_owned(), crate::XmlValue::write_value(&self.VTPrest));
        fields.insert("VTPrestLiq".to_owned(), crate::XmlValue::write_value(&self.VTPrestLiq));
        fields.insert("VTRec".to_owned(), crate::XmlValue::write_value(&self.VTRec));
        fields.insert("IBSCBSTot".to_owned(), crate::XmlValue::write_value(&self.IBSCBSTot));
        fields.insert("VTotDFe".to_owned(), crate::XmlValue::write_value(&self.VTotDFe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeAutXML {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
}
impl crate::XmlValue for TCTeSimpInfCTeAutXML {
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
pub struct TCTeSimpInfCTeInfSolicNFF {
    pub XSolic: std::string::String,
}
impl crate::XmlValue for TCTeSimpInfCTeInfSolicNFF {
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
pub struct TCTeSimpInfCTeInfPAAPAASignature {
    pub SignatureValue: Base64Binary,
    pub RSAKeyValue: TRSAKeyValueType,
}
impl crate::XmlValue for TCTeSimpInfCTeInfPAAPAASignature {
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
pub struct TCTeSimpInfCTeInfPAA {
    pub CNPJPAA: TCNPJ,
    pub PAASignature: TCTeSimpInfCTeInfPAAPAASignature,
}
impl crate::XmlValue for TCTeSimpInfCTeInfPAA {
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
pub struct TCTeSimpInfCTe {
    pub Versao: std::string::String,
    pub ID: std::string::String,
    pub Ide: TCTeSimpInfCTeIde,
    pub Compl: std::option::Option<std::boxed::Box<TCTeSimpInfCTeCompl>>,
    pub Emit: TCTeSimpInfCTeEmit,
    pub Toma: TCTeSimpInfCTeToma,
    pub InfCarga: TCTeSimpInfCTeInfCarga,
    pub Det: std::vec::Vec<TCTeSimpInfCTeDet>,
    pub InfModal: TCTeSimpInfCTeInfModal,
    pub Cobr: std::option::Option<std::boxed::Box<TCTeSimpInfCTeCobr>>,
    pub InfCTeSub: std::option::Option<std::boxed::Box<TCTeSimpInfCTeInfCTeSub>>,
    pub Imp: TCTeSimpInfCTeImp,
    pub PgtoVinc: std::option::Option<std::boxed::Box<TCTeSimpInfCTePgtoVinc>>,
    pub Total: TCTeSimpInfCTeTotal,
    pub AutXML: std::vec::Vec<TCTeSimpInfCTeAutXML>,
    pub InfRespTec: std::option::Option<std::boxed::Box<TRespTec>>,
    pub InfSolicNFF: std::option::Option<std::boxed::Box<TCTeSimpInfCTeInfSolicNFF>>,
    pub InfPAA: std::option::Option<std::boxed::Box<TCTeSimpInfCTeInfPAA>>,
}
impl crate::XmlValue for TCTeSimpInfCTe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            Ide: crate::XmlValue::read_value(&_value["Ide"])?,
            Compl: crate::XmlValue::read_value(&_value["Compl"])?,
            Emit: crate::XmlValue::read_value(&_value["Emit"])?,
            Toma: crate::XmlValue::read_value(&_value["Toma"])?,
            InfCarga: crate::XmlValue::read_value(&_value["InfCarga"])?,
            Det: crate::XmlValue::read_value(&_value["Det"])?,
            InfModal: crate::XmlValue::read_value(&_value["InfModal"])?,
            Cobr: crate::XmlValue::read_value(&_value["Cobr"])?,
            InfCTeSub: crate::XmlValue::read_value(&_value["InfCTeSub"])?,
            Imp: crate::XmlValue::read_value(&_value["Imp"])?,
            PgtoVinc: crate::XmlValue::read_value(&_value["PgtoVinc"])?,
            Total: crate::XmlValue::read_value(&_value["Total"])?,
            AutXML: crate::XmlValue::read_value(&_value["AutXML"])?,
            InfRespTec: crate::XmlValue::read_value(&_value["InfRespTec"])?,
            InfSolicNFF: crate::XmlValue::read_value(&_value["InfSolicNFF"])?,
            InfPAA: crate::XmlValue::read_value(&_value["InfPAA"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("Ide".to_owned(), crate::XmlValue::write_value(&self.Ide));
        fields.insert("Compl".to_owned(), crate::XmlValue::write_value(&self.Compl));
        fields.insert("Emit".to_owned(), crate::XmlValue::write_value(&self.Emit));
        fields.insert("Toma".to_owned(), crate::XmlValue::write_value(&self.Toma));
        fields.insert("InfCarga".to_owned(), crate::XmlValue::write_value(&self.InfCarga));
        fields.insert("Det".to_owned(), crate::XmlValue::write_value(&self.Det));
        fields.insert("InfModal".to_owned(), crate::XmlValue::write_value(&self.InfModal));
        fields.insert("Cobr".to_owned(), crate::XmlValue::write_value(&self.Cobr));
        fields.insert("InfCTeSub".to_owned(), crate::XmlValue::write_value(&self.InfCTeSub));
        fields.insert("Imp".to_owned(), crate::XmlValue::write_value(&self.Imp));
        fields.insert("PgtoVinc".to_owned(), crate::XmlValue::write_value(&self.PgtoVinc));
        fields.insert("Total".to_owned(), crate::XmlValue::write_value(&self.Total));
        fields.insert("AutXML".to_owned(), crate::XmlValue::write_value(&self.AutXML));
        fields.insert("InfRespTec".to_owned(), crate::XmlValue::write_value(&self.InfRespTec));
        fields.insert("InfSolicNFF".to_owned(), crate::XmlValue::write_value(&self.InfSolicNFF));
        fields.insert("InfPAA".to_owned(), crate::XmlValue::write_value(&self.InfPAA));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimpInfCTeSupl {
    pub QRCodCTe: std::string::String,
}
impl crate::XmlValue for TCTeSimpInfCTeSupl {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QRCodCTe: crate::XmlValue::read_value(&_value["QRCodCTe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QRCodCTe".to_owned(), crate::XmlValue::write_value(&self.QRCodCTe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTeSimp {
    pub InfCTe: TCTeSimpInfCTe,
    pub InfCTeSupl: std::option::Option<std::boxed::Box<TCTeSimpInfCTeSupl>>,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TCTeSimp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfCTe: crate::XmlValue::read_value(&_value["InfCTe"])?,
            InfCTeSupl: crate::XmlValue::read_value(&_value["InfCTeSupl"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfCTe".to_owned(), crate::XmlValue::write_value(&self.InfCTe));
        fields.insert("InfCTeSupl".to_owned(), crate::XmlValue::write_value(&self.InfCTeSupl));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
pub type TCFOP = std::string::String;
pub type TChDFe = std::string::String;
pub type TChDFeRTC = std::string::String;
pub type TCNPJ = std::string::String;
pub type TCNPJBaseRTC = std::string::String;
pub type TCNPJOpc = std::string::String;
pub type TCNPJRTC = std::string::String;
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
pub type TContainer = std::string::String;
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
pub type TDec0303 = std::string::String;
pub type TDec0803 = std::string::String;
pub type TDec0803Opc = std::string::String;
pub type TDec0804 = std::string::String;
pub type TDec0804Opc = std::string::String;
pub type TDec0906Opc = std::string::String;
pub type TDec1104 = std::string::String;
pub type TDec1104OpRTC = std::string::String;
pub type TDec1104Opc = std::string::String;
pub type TDec1203 = std::string::String;
pub type TDec1203Opc = std::string::String;
pub type TDec1204 = std::string::String;
pub type TDec1204Opc = std::string::String;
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
pub type TDocAssoc = std::string::String;
pub type TEmail = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TEndOrg {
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
    pub Fone: std::option::Option<std::boxed::Box<TFone>>,
}
impl crate::XmlValue for TEndOrg {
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
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TEndReEnt {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub XNome: std::string::String,
    pub XLgr: std::string::String,
    pub Nro: std::string::String,
    pub XCpl: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XBairro: std::string::String,
    pub CMun: TCodMunIBGE,
    pub XMun: std::string::String,
    pub UF: TUF,
}
impl crate::XmlValue for TEndReEnt {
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
    pub CEP: std::option::Option<std::boxed::Box<std::string::String>>,
    pub UF: TUFSemEX,
    pub Fone: std::option::Option<std::boxed::Box<TFone>>,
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
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TEndernac {
    pub XLgr: std::string::String,
    pub Nro: std::string::String,
    pub XCpl: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XBairro: std::string::String,
    pub CMun: TCodMunIBGE,
    pub XMun: std::string::String,
    pub CEP: std::option::Option<std::boxed::Box<std::string::String>>,
    pub UF: TUF,
}
impl crate::XmlValue for TEndernac {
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
pub type TFinCTe = std::string::String;
pub type TFinCTeSimp = std::string::String;
pub type TFinGTVe = std::string::String;
pub type TFone = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TGTVeInfCTeIdeToma {
    pub Toma: std::string::String,
}
impl crate::XmlValue for TGTVeInfCTeIdeToma {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Toma: crate::XmlValue::read_value(&_value["Toma"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Toma".to_owned(), crate::XmlValue::write_value(&self.Toma));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGTVeInfCTeIdeTomaTerceiro {
    pub Toma: std::string::String,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub XFant: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Fone: std::option::Option<std::boxed::Box<TFone>>,
    pub EnderToma: TEndereco,
    pub Email: std::option::Option<std::boxed::Box<TEmail>>,
}
impl crate::XmlValue for TGTVeInfCTeIdeTomaTerceiro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Toma: crate::XmlValue::read_value(&_value["Toma"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            XFant: crate::XmlValue::read_value(&_value["XFant"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            EnderToma: crate::XmlValue::read_value(&_value["EnderToma"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Toma".to_owned(), crate::XmlValue::write_value(&self.Toma));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("XFant".to_owned(), crate::XmlValue::write_value(&self.XFant));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("EnderToma".to_owned(), crate::XmlValue::write_value(&self.EnderToma));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGTVeInfCTeIde {
    pub CUF: TCodUFIBGE,
    pub CCT: std::string::String,
    pub CFOP: TCFOP,
    pub NatOp: std::string::String,
    pub Mod: TModGTVe,
    pub Serie: std::string::String,
    pub NCT: TNF,
    pub DhEmi: std::string::String,
    pub TpImp: std::string::String,
    pub TpEmis: std::string::String,
    pub CDV: std::string::String,
    pub TpAmb: TAmb,
    pub TpCTe: std::string::String,
    pub VerProc: std::string::String,
    pub CMunEnv: TCodMunIBGE,
    pub XMunEnv: std::string::String,
    pub UFEnv: TUF,
    pub Modal: std::string::String,
    pub TpServ: std::string::String,
    pub IndIEToma: std::string::String,
    pub DhSaidaOrig: std::string::String,
    pub DhChegadaDest: std::string::String,
    pub Toma: std::option::Option<std::boxed::Box<TGTVeInfCTeIdeToma>>,
    pub TomaTerceiro: std::option::Option<std::boxed::Box<TGTVeInfCTeIdeTomaTerceiro>>,
    pub DhCont: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub XJust: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TGTVeInfCTeIde {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            CCT: crate::XmlValue::read_value(&_value["CCT"])?,
            CFOP: crate::XmlValue::read_value(&_value["CFOP"])?,
            NatOp: crate::XmlValue::read_value(&_value["NatOp"])?,
            Mod: crate::XmlValue::read_value(&_value["Mod"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NCT: crate::XmlValue::read_value(&_value["NCT"])?,
            DhEmi: crate::XmlValue::read_value(&_value["DhEmi"])?,
            TpImp: crate::XmlValue::read_value(&_value["TpImp"])?,
            TpEmis: crate::XmlValue::read_value(&_value["TpEmis"])?,
            CDV: crate::XmlValue::read_value(&_value["CDV"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            TpCTe: crate::XmlValue::read_value(&_value["TpCTe"])?,
            VerProc: crate::XmlValue::read_value(&_value["VerProc"])?,
            CMunEnv: crate::XmlValue::read_value(&_value["CMunEnv"])?,
            XMunEnv: crate::XmlValue::read_value(&_value["XMunEnv"])?,
            UFEnv: crate::XmlValue::read_value(&_value["UFEnv"])?,
            Modal: crate::XmlValue::read_value(&_value["Modal"])?,
            TpServ: crate::XmlValue::read_value(&_value["TpServ"])?,
            IndIEToma: crate::XmlValue::read_value(&_value["IndIEToma"])?,
            DhSaidaOrig: crate::XmlValue::read_value(&_value["DhSaidaOrig"])?,
            DhChegadaDest: crate::XmlValue::read_value(&_value["DhChegadaDest"])?,
            Toma: crate::XmlValue::read_value(&_value["Toma"])?,
            TomaTerceiro: crate::XmlValue::read_value(&_value["TomaTerceiro"])?,
            DhCont: crate::XmlValue::read_value(&_value["DhCont"])?,
            XJust: crate::XmlValue::read_value(&_value["XJust"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CUF".to_owned(), crate::XmlValue::write_value(&self.CUF));
        fields.insert("CCT".to_owned(), crate::XmlValue::write_value(&self.CCT));
        fields.insert("CFOP".to_owned(), crate::XmlValue::write_value(&self.CFOP));
        fields.insert("NatOp".to_owned(), crate::XmlValue::write_value(&self.NatOp));
        fields.insert("Mod".to_owned(), crate::XmlValue::write_value(&self.Mod));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NCT".to_owned(), crate::XmlValue::write_value(&self.NCT));
        fields.insert("DhEmi".to_owned(), crate::XmlValue::write_value(&self.DhEmi));
        fields.insert("TpImp".to_owned(), crate::XmlValue::write_value(&self.TpImp));
        fields.insert("TpEmis".to_owned(), crate::XmlValue::write_value(&self.TpEmis));
        fields.insert("CDV".to_owned(), crate::XmlValue::write_value(&self.CDV));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("TpCTe".to_owned(), crate::XmlValue::write_value(&self.TpCTe));
        fields.insert("VerProc".to_owned(), crate::XmlValue::write_value(&self.VerProc));
        fields.insert("CMunEnv".to_owned(), crate::XmlValue::write_value(&self.CMunEnv));
        fields.insert("XMunEnv".to_owned(), crate::XmlValue::write_value(&self.XMunEnv));
        fields.insert("UFEnv".to_owned(), crate::XmlValue::write_value(&self.UFEnv));
        fields.insert("Modal".to_owned(), crate::XmlValue::write_value(&self.Modal));
        fields.insert("TpServ".to_owned(), crate::XmlValue::write_value(&self.TpServ));
        fields.insert("IndIEToma".to_owned(), crate::XmlValue::write_value(&self.IndIEToma));
        fields.insert("DhSaidaOrig".to_owned(), crate::XmlValue::write_value(&self.DhSaidaOrig));
        fields.insert("DhChegadaDest".to_owned(), crate::XmlValue::write_value(&self.DhChegadaDest));
        fields.insert("Toma".to_owned(), crate::XmlValue::write_value(&self.Toma));
        fields.insert("TomaTerceiro".to_owned(), crate::XmlValue::write_value(&self.TomaTerceiro));
        fields.insert("DhCont".to_owned(), crate::XmlValue::write_value(&self.DhCont));
        fields.insert("XJust".to_owned(), crate::XmlValue::write_value(&self.XJust));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGTVeInfCTeComplObsCont {
    pub XCampo: std::string::String,
    pub XTexto: std::string::String,
}
impl crate::XmlValue for TGTVeInfCTeComplObsCont {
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
pub struct TGTVeInfCTeComplObsFisco {
    pub XCampo: std::string::String,
    pub XTexto: std::string::String,
}
impl crate::XmlValue for TGTVeInfCTeComplObsFisco {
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
pub struct TGTVeInfCTeCompl {
    pub XCaracAd: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XCaracSer: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XEmi: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XObs: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ObsCont: std::vec::Vec<TGTVeInfCTeComplObsCont>,
    pub ObsFisco: std::vec::Vec<TGTVeInfCTeComplObsFisco>,
}
impl crate::XmlValue for TGTVeInfCTeCompl {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XCaracAd: crate::XmlValue::read_value(&_value["XCaracAd"])?,
            XCaracSer: crate::XmlValue::read_value(&_value["XCaracSer"])?,
            XEmi: crate::XmlValue::read_value(&_value["XEmi"])?,
            XObs: crate::XmlValue::read_value(&_value["XObs"])?,
            ObsCont: crate::XmlValue::read_value(&_value["ObsCont"])?,
            ObsFisco: crate::XmlValue::read_value(&_value["ObsFisco"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XCaracAd".to_owned(), crate::XmlValue::write_value(&self.XCaracAd));
        fields.insert("XCaracSer".to_owned(), crate::XmlValue::write_value(&self.XCaracSer));
        fields.insert("XEmi".to_owned(), crate::XmlValue::write_value(&self.XEmi));
        fields.insert("XObs".to_owned(), crate::XmlValue::write_value(&self.XObs));
        fields.insert("ObsCont".to_owned(), crate::XmlValue::write_value(&self.ObsCont));
        fields.insert("ObsFisco".to_owned(), crate::XmlValue::write_value(&self.ObsFisco));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGTVeInfCTeEmit {
    pub CNPJ: TCNPJ,
    pub IE: std::string::String,
    pub IEST: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub XFant: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderEmit: TEndeEmi,
    pub ISUFEmit: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TGTVeInfCTeEmit {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            IEST: crate::XmlValue::read_value(&_value["IEST"])?,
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
        fields.insert("IEST".to_owned(), crate::XmlValue::write_value(&self.IEST));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("XFant".to_owned(), crate::XmlValue::write_value(&self.XFant));
        fields.insert("EnderEmit".to_owned(), crate::XmlValue::write_value(&self.EnderEmit));
        fields.insert("ISUFEmit".to_owned(), crate::XmlValue::write_value(&self.ISUFEmit));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGTVeInfCTeRem {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub XFant: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Fone: std::option::Option<std::boxed::Box<TFone>>,
    pub EnderReme: TEndereco,
    pub Email: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TGTVeInfCTeRem {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            XFant: crate::XmlValue::read_value(&_value["XFant"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            EnderReme: crate::XmlValue::read_value(&_value["EnderReme"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("XFant".to_owned(), crate::XmlValue::write_value(&self.XFant));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("EnderReme".to_owned(), crate::XmlValue::write_value(&self.EnderReme));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGTVeInfCTeDest {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub Fone: std::option::Option<std::boxed::Box<TFone>>,
    pub ISUF: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderDest: TEndereco,
    pub Email: std::option::Option<std::boxed::Box<TEmail>>,
}
impl crate::XmlValue for TGTVeInfCTeDest {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            ISUF: crate::XmlValue::read_value(&_value["ISUF"])?,
            EnderDest: crate::XmlValue::read_value(&_value["EnderDest"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("ISUF".to_owned(), crate::XmlValue::write_value(&self.ISUF));
        fields.insert("EnderDest".to_owned(), crate::XmlValue::write_value(&self.EnderDest));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGTVeInfCTeDetGTVInfEspecie {
    pub TpEspecie: std::string::String,
    pub VEspecie: TDec1302,
    pub TpNumerario: std::string::String,
    pub XMoedaEstr: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TGTVeInfCTeDetGTVInfEspecie {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpEspecie: crate::XmlValue::read_value(&_value["TpEspecie"])?,
            VEspecie: crate::XmlValue::read_value(&_value["VEspecie"])?,
            TpNumerario: crate::XmlValue::read_value(&_value["TpNumerario"])?,
            XMoedaEstr: crate::XmlValue::read_value(&_value["XMoedaEstr"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpEspecie".to_owned(), crate::XmlValue::write_value(&self.TpEspecie));
        fields.insert("VEspecie".to_owned(), crate::XmlValue::write_value(&self.VEspecie));
        fields.insert("TpNumerario".to_owned(), crate::XmlValue::write_value(&self.TpNumerario));
        fields.insert("XMoedaEstr".to_owned(), crate::XmlValue::write_value(&self.XMoedaEstr));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGTVeInfCTeDetGTVInfVeiculo {
    pub Placa: TPlaca,
    pub UF: std::option::Option<std::boxed::Box<TUF>>,
    pub RNTRC: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TGTVeInfCTeDetGTVInfVeiculo {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Placa: crate::XmlValue::read_value(&_value["Placa"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
            RNTRC: crate::XmlValue::read_value(&_value["RNTRC"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Placa".to_owned(), crate::XmlValue::write_value(&self.Placa));
        fields.insert("UF".to_owned(), crate::XmlValue::write_value(&self.UF));
        fields.insert("RNTRC".to_owned(), crate::XmlValue::write_value(&self.RNTRC));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGTVeInfCTeDetGTV {
    pub InfEspecie: std::vec::Vec<TGTVeInfCTeDetGTVInfEspecie>,
    pub QCarga: TDec1104,
    pub InfVeiculo: std::vec::Vec<TGTVeInfCTeDetGTVInfVeiculo>,
}
impl crate::XmlValue for TGTVeInfCTeDetGTV {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfEspecie: crate::XmlValue::read_value(&_value["InfEspecie"])?,
            QCarga: crate::XmlValue::read_value(&_value["QCarga"])?,
            InfVeiculo: crate::XmlValue::read_value(&_value["InfVeiculo"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfEspecie".to_owned(), crate::XmlValue::write_value(&self.InfEspecie));
        fields.insert("QCarga".to_owned(), crate::XmlValue::write_value(&self.QCarga));
        fields.insert("InfVeiculo".to_owned(), crate::XmlValue::write_value(&self.InfVeiculo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGTVeInfCTeAutXML {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
}
impl crate::XmlValue for TGTVeInfCTeAutXML {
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
pub struct TGTVeInfCTe {
    pub Versao: std::string::String,
    pub ID: std::string::String,
    pub Ide: TGTVeInfCTeIde,
    pub Compl: std::option::Option<std::boxed::Box<TGTVeInfCTeCompl>>,
    pub Emit: TGTVeInfCTeEmit,
    pub Rem: TGTVeInfCTeRem,
    pub Dest: TGTVeInfCTeDest,
    pub Origem: std::option::Option<std::boxed::Box<TEndeEmi>>,
    pub Destino: std::option::Option<std::boxed::Box<TEndeEmi>>,
    pub DetGTV: TGTVeInfCTeDetGTV,
    pub AutXML: std::vec::Vec<TGTVeInfCTeAutXML>,
    pub InfRespTec: std::option::Option<std::boxed::Box<TRespTec>>,
}
impl crate::XmlValue for TGTVeInfCTe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            Ide: crate::XmlValue::read_value(&_value["Ide"])?,
            Compl: crate::XmlValue::read_value(&_value["Compl"])?,
            Emit: crate::XmlValue::read_value(&_value["Emit"])?,
            Rem: crate::XmlValue::read_value(&_value["Rem"])?,
            Dest: crate::XmlValue::read_value(&_value["Dest"])?,
            Origem: crate::XmlValue::read_value(&_value["Origem"])?,
            Destino: crate::XmlValue::read_value(&_value["Destino"])?,
            DetGTV: crate::XmlValue::read_value(&_value["DetGTV"])?,
            AutXML: crate::XmlValue::read_value(&_value["AutXML"])?,
            InfRespTec: crate::XmlValue::read_value(&_value["InfRespTec"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("Ide".to_owned(), crate::XmlValue::write_value(&self.Ide));
        fields.insert("Compl".to_owned(), crate::XmlValue::write_value(&self.Compl));
        fields.insert("Emit".to_owned(), crate::XmlValue::write_value(&self.Emit));
        fields.insert("Rem".to_owned(), crate::XmlValue::write_value(&self.Rem));
        fields.insert("Dest".to_owned(), crate::XmlValue::write_value(&self.Dest));
        fields.insert("Origem".to_owned(), crate::XmlValue::write_value(&self.Origem));
        fields.insert("Destino".to_owned(), crate::XmlValue::write_value(&self.Destino));
        fields.insert("DetGTV".to_owned(), crate::XmlValue::write_value(&self.DetGTV));
        fields.insert("AutXML".to_owned(), crate::XmlValue::write_value(&self.AutXML));
        fields.insert("InfRespTec".to_owned(), crate::XmlValue::write_value(&self.InfRespTec));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGTVeInfCTeSupl {
    pub QRCodCTe: std::string::String,
}
impl crate::XmlValue for TGTVeInfCTeSupl {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QRCodCTe: crate::XmlValue::read_value(&_value["QRCodCTe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QRCodCTe".to_owned(), crate::XmlValue::write_value(&self.QRCodCTe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGTVe {
    pub Versao: std::string::String,
    pub InfCTe: TGTVeInfCTe,
    pub InfCTeSupl: std::option::Option<std::boxed::Box<TGTVeInfCTeSupl>>,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TGTVe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            InfCTe: crate::XmlValue::read_value(&_value["InfCTe"])?,
            InfCTeSupl: crate::XmlValue::read_value(&_value["InfCTeSupl"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("InfCTe".to_owned(), crate::XmlValue::write_value(&self.InfCTe));
        fields.insert("InfCTeSupl".to_owned(), crate::XmlValue::write_value(&self.InfCTeSupl));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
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
}
impl crate::XmlValue for TImpICMS00 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            PICMS: crate::XmlValue::read_value(&_value["PICMS"])?,
            VICMS: crate::XmlValue::read_value(&_value["VICMS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("PICMS".to_owned(), crate::XmlValue::write_value(&self.PICMS));
        fields.insert("VICMS".to_owned(), crate::XmlValue::write_value(&self.VICMS));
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
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TImpICMS45 {
    pub CST: std::string::String,
    pub VICMSDeson: std::option::Option<std::boxed::Box<TDec1302>>,
    pub CBenef: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TImpICMS45 {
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
    pub VBCSTRet: TDec1302,
    pub VICMSSTRet: TDec1302,
    pub PICMSSTRet: TDec0302,
    pub VCred: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VICMSDeson: std::option::Option<std::boxed::Box<TDec1302>>,
    pub CBenef: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TImpICMS60 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            VBCSTRet: crate::XmlValue::read_value(&_value["VBCSTRet"])?,
            VICMSSTRet: crate::XmlValue::read_value(&_value["VICMSSTRet"])?,
            PICMSSTRet: crate::XmlValue::read_value(&_value["PICMSSTRet"])?,
            VCred: crate::XmlValue::read_value(&_value["VCred"])?,
            VICMSDeson: crate::XmlValue::read_value(&_value["VICMSDeson"])?,
            CBenef: crate::XmlValue::read_value(&_value["CBenef"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("VBCSTRet".to_owned(), crate::XmlValue::write_value(&self.VBCSTRet));
        fields.insert("VICMSSTRet".to_owned(), crate::XmlValue::write_value(&self.VICMSSTRet));
        fields.insert("PICMSSTRet".to_owned(), crate::XmlValue::write_value(&self.PICMSSTRet));
        fields.insert("VCred".to_owned(), crate::XmlValue::write_value(&self.VCred));
        fields.insert("VICMSDeson".to_owned(), crate::XmlValue::write_value(&self.VICMSDeson));
        fields.insert("CBenef".to_owned(), crate::XmlValue::write_value(&self.CBenef));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TImpICMS90 {
    pub CST: std::string::String,
    pub PRedBC: std::option::Option<std::boxed::Box<TDec0302Opc>>,
    pub VBC: TDec1302,
    pub PICMS: TDec0302,
    pub VICMS: TDec1302,
    pub VCred: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VICMSDeson: std::option::Option<std::boxed::Box<TDec1302>>,
    pub CBenef: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TImpICMS90 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            PRedBC: crate::XmlValue::read_value(&_value["PRedBC"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            PICMS: crate::XmlValue::read_value(&_value["PICMS"])?,
            VICMS: crate::XmlValue::read_value(&_value["VICMS"])?,
            VCred: crate::XmlValue::read_value(&_value["VCred"])?,
            VICMSDeson: crate::XmlValue::read_value(&_value["VICMSDeson"])?,
            CBenef: crate::XmlValue::read_value(&_value["CBenef"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("PRedBC".to_owned(), crate::XmlValue::write_value(&self.PRedBC));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("PICMS".to_owned(), crate::XmlValue::write_value(&self.PICMS));
        fields.insert("VICMS".to_owned(), crate::XmlValue::write_value(&self.VICMS));
        fields.insert("VCred".to_owned(), crate::XmlValue::write_value(&self.VCred));
        fields.insert("VICMSDeson".to_owned(), crate::XmlValue::write_value(&self.VICMSDeson));
        fields.insert("CBenef".to_owned(), crate::XmlValue::write_value(&self.CBenef));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TImpICMSOutraUF {
    pub CST: std::string::String,
    pub PRedBCOutraUF: std::option::Option<std::boxed::Box<TDec0302Opc>>,
    pub VBCOutraUF: TDec1302,
    pub PICMSOutraUF: TDec0302,
    pub VICMSOutraUF: TDec1302,
    pub VICMSDeson: std::option::Option<std::boxed::Box<TDec1302>>,
    pub CBenef: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TImpICMSOutraUF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            PRedBCOutraUF: crate::XmlValue::read_value(&_value["PRedBCOutraUF"])?,
            VBCOutraUF: crate::XmlValue::read_value(&_value["VBCOutraUF"])?,
            PICMSOutraUF: crate::XmlValue::read_value(&_value["PICMSOutraUF"])?,
            VICMSOutraUF: crate::XmlValue::read_value(&_value["VICMSOutraUF"])?,
            VICMSDeson: crate::XmlValue::read_value(&_value["VICMSDeson"])?,
            CBenef: crate::XmlValue::read_value(&_value["CBenef"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("PRedBCOutraUF".to_owned(), crate::XmlValue::write_value(&self.PRedBCOutraUF));
        fields.insert("VBCOutraUF".to_owned(), crate::XmlValue::write_value(&self.VBCOutraUF));
        fields.insert("PICMSOutraUF".to_owned(), crate::XmlValue::write_value(&self.PICMSOutraUF));
        fields.insert("VICMSOutraUF".to_owned(), crate::XmlValue::write_value(&self.VICMSOutraUF));
        fields.insert("VICMSDeson".to_owned(), crate::XmlValue::write_value(&self.VICMSDeson));
        fields.insert("CBenef".to_owned(), crate::XmlValue::write_value(&self.CBenef));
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
pub struct TImp {
    pub ICMS00: std::option::Option<std::boxed::Box<TImpICMS00>>,
    pub ICMS20: std::option::Option<std::boxed::Box<TImpICMS20>>,
    pub ICMS45: std::option::Option<std::boxed::Box<TImpICMS45>>,
    pub ICMS60: std::option::Option<std::boxed::Box<TImpICMS60>>,
    pub ICMS90: std::option::Option<std::boxed::Box<TImpICMS90>>,
    pub ICMSOutraUF: std::option::Option<std::boxed::Box<TImpICMSOutraUF>>,
    pub ICMSSN: std::option::Option<std::boxed::Box<TImpICMSSN>>,
    pub GICMSPrevistoPagtoAntecip: std::option::Option<std::boxed::Box<TImpGICMSPrevistoPagtoAntecip>>,
}
impl crate::XmlValue for TImp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ICMS00: crate::XmlValue::read_value(&_value["ICMS00"])?,
            ICMS20: crate::XmlValue::read_value(&_value["ICMS20"])?,
            ICMS45: crate::XmlValue::read_value(&_value["ICMS45"])?,
            ICMS60: crate::XmlValue::read_value(&_value["ICMS60"])?,
            ICMS90: crate::XmlValue::read_value(&_value["ICMS90"])?,
            ICMSOutraUF: crate::XmlValue::read_value(&_value["ICMSOutraUF"])?,
            ICMSSN: crate::XmlValue::read_value(&_value["ICMSSN"])?,
            GICMSPrevistoPagtoAntecip: crate::XmlValue::read_value(&_value["GICMSPrevistoPagtoAntecip"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ICMS00".to_owned(), crate::XmlValue::write_value(&self.ICMS00));
        fields.insert("ICMS20".to_owned(), crate::XmlValue::write_value(&self.ICMS20));
        fields.insert("ICMS45".to_owned(), crate::XmlValue::write_value(&self.ICMS45));
        fields.insert("ICMS60".to_owned(), crate::XmlValue::write_value(&self.ICMS60));
        fields.insert("ICMS90".to_owned(), crate::XmlValue::write_value(&self.ICMS90));
        fields.insert("ICMSOutraUF".to_owned(), crate::XmlValue::write_value(&self.ICMSOutraUF));
        fields.insert("ICMSSN".to_owned(), crate::XmlValue::write_value(&self.ICMSSN));
        fields.insert("GICMSPrevistoPagtoAntecip".to_owned(), crate::XmlValue::write_value(&self.GICMSPrevistoPagtoAntecip));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TImpOSICMS00 {
    pub CST: std::string::String,
    pub VBC: TDec1302,
    pub PICMS: TDec0302,
    pub VICMS: TDec1302,
}
impl crate::XmlValue for TImpOSICMS00 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            PICMS: crate::XmlValue::read_value(&_value["PICMS"])?,
            VICMS: crate::XmlValue::read_value(&_value["VICMS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("PICMS".to_owned(), crate::XmlValue::write_value(&self.PICMS));
        fields.insert("VICMS".to_owned(), crate::XmlValue::write_value(&self.VICMS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TImpOSICMS20 {
    pub CST: std::string::String,
    pub PRedBC: TDec0302Opc,
    pub VBC: TDec1302,
    pub PICMS: TDec0302,
    pub VICMS: TDec1302,
    pub VICMSDeson: std::option::Option<std::boxed::Box<TDec1302>>,
    pub CBenef: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TImpOSICMS20 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            PRedBC: crate::XmlValue::read_value(&_value["PRedBC"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            PICMS: crate::XmlValue::read_value(&_value["PICMS"])?,
            VICMS: crate::XmlValue::read_value(&_value["VICMS"])?,
            VICMSDeson: crate::XmlValue::read_value(&_value["VICMSDeson"])?,
            CBenef: crate::XmlValue::read_value(&_value["CBenef"])?,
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
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TImpOSICMS45 {
    pub CST: std::string::String,
    pub VICMSDeson: std::option::Option<std::boxed::Box<TDec1302>>,
    pub CBenef: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TImpOSICMS45 {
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
pub struct TImpOSICMS90 {
    pub CST: std::string::String,
    pub PRedBC: std::option::Option<std::boxed::Box<TDec0302Opc>>,
    pub VBC: TDec1302,
    pub PICMS: TDec0302,
    pub VICMS: TDec1302,
    pub VCred: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VICMSDeson: std::option::Option<std::boxed::Box<TDec1302>>,
    pub CBenef: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TImpOSICMS90 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            PRedBC: crate::XmlValue::read_value(&_value["PRedBC"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            PICMS: crate::XmlValue::read_value(&_value["PICMS"])?,
            VICMS: crate::XmlValue::read_value(&_value["VICMS"])?,
            VCred: crate::XmlValue::read_value(&_value["VCred"])?,
            VICMSDeson: crate::XmlValue::read_value(&_value["VICMSDeson"])?,
            CBenef: crate::XmlValue::read_value(&_value["CBenef"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("PRedBC".to_owned(), crate::XmlValue::write_value(&self.PRedBC));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("PICMS".to_owned(), crate::XmlValue::write_value(&self.PICMS));
        fields.insert("VICMS".to_owned(), crate::XmlValue::write_value(&self.VICMS));
        fields.insert("VCred".to_owned(), crate::XmlValue::write_value(&self.VCred));
        fields.insert("VICMSDeson".to_owned(), crate::XmlValue::write_value(&self.VICMSDeson));
        fields.insert("CBenef".to_owned(), crate::XmlValue::write_value(&self.CBenef));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TImpOSICMSOutraUF {
    pub CST: std::string::String,
    pub PRedBCOutraUF: std::option::Option<std::boxed::Box<TDec0302Opc>>,
    pub VBCOutraUF: TDec1302,
    pub PICMSOutraUF: TDec0302,
    pub VICMSOutraUF: TDec1302,
    pub VICMSDeson: std::option::Option<std::boxed::Box<TDec1302>>,
    pub CBenef: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TImpOSICMSOutraUF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            PRedBCOutraUF: crate::XmlValue::read_value(&_value["PRedBCOutraUF"])?,
            VBCOutraUF: crate::XmlValue::read_value(&_value["VBCOutraUF"])?,
            PICMSOutraUF: crate::XmlValue::read_value(&_value["PICMSOutraUF"])?,
            VICMSOutraUF: crate::XmlValue::read_value(&_value["VICMSOutraUF"])?,
            VICMSDeson: crate::XmlValue::read_value(&_value["VICMSDeson"])?,
            CBenef: crate::XmlValue::read_value(&_value["CBenef"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("PRedBCOutraUF".to_owned(), crate::XmlValue::write_value(&self.PRedBCOutraUF));
        fields.insert("VBCOutraUF".to_owned(), crate::XmlValue::write_value(&self.VBCOutraUF));
        fields.insert("PICMSOutraUF".to_owned(), crate::XmlValue::write_value(&self.PICMSOutraUF));
        fields.insert("VICMSOutraUF".to_owned(), crate::XmlValue::write_value(&self.VICMSOutraUF));
        fields.insert("VICMSDeson".to_owned(), crate::XmlValue::write_value(&self.VICMSDeson));
        fields.insert("CBenef".to_owned(), crate::XmlValue::write_value(&self.CBenef));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TImpOSICMSSN {
    pub CST: std::string::String,
    pub IndSN: std::string::String,
}
impl crate::XmlValue for TImpOSICMSSN {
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
pub struct TImpOSGICMSPrevistoPagtoAntecip {
    pub VICMSPrevisto: TDec1302,
}
impl crate::XmlValue for TImpOSGICMSPrevistoPagtoAntecip {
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
pub struct TImpOS {
    pub ICMS00: std::option::Option<std::boxed::Box<TImpOSICMS00>>,
    pub ICMS20: std::option::Option<std::boxed::Box<TImpOSICMS20>>,
    pub ICMS45: std::option::Option<std::boxed::Box<TImpOSICMS45>>,
    pub ICMS90: std::option::Option<std::boxed::Box<TImpOSICMS90>>,
    pub ICMSOutraUF: std::option::Option<std::boxed::Box<TImpOSICMSOutraUF>>,
    pub ICMSSN: std::option::Option<std::boxed::Box<TImpOSICMSSN>>,
    pub GICMSPrevistoPagtoAntecip: std::option::Option<std::boxed::Box<TImpOSGICMSPrevistoPagtoAntecip>>,
}
impl crate::XmlValue for TImpOS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ICMS00: crate::XmlValue::read_value(&_value["ICMS00"])?,
            ICMS20: crate::XmlValue::read_value(&_value["ICMS20"])?,
            ICMS45: crate::XmlValue::read_value(&_value["ICMS45"])?,
            ICMS90: crate::XmlValue::read_value(&_value["ICMS90"])?,
            ICMSOutraUF: crate::XmlValue::read_value(&_value["ICMSOutraUF"])?,
            ICMSSN: crate::XmlValue::read_value(&_value["ICMSSN"])?,
            GICMSPrevistoPagtoAntecip: crate::XmlValue::read_value(&_value["GICMSPrevistoPagtoAntecip"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ICMS00".to_owned(), crate::XmlValue::write_value(&self.ICMS00));
        fields.insert("ICMS20".to_owned(), crate::XmlValue::write_value(&self.ICMS20));
        fields.insert("ICMS45".to_owned(), crate::XmlValue::write_value(&self.ICMS45));
        fields.insert("ICMS90".to_owned(), crate::XmlValue::write_value(&self.ICMS90));
        fields.insert("ICMSOutraUF".to_owned(), crate::XmlValue::write_value(&self.ICMSOutraUF));
        fields.insert("ICMSSN".to_owned(), crate::XmlValue::write_value(&self.ICMSSN));
        fields.insert("GICMSPrevistoPagtoAntecip".to_owned(), crate::XmlValue::write_value(&self.GICMSPrevistoPagtoAntecip));
        serde_json::Value::Object(fields)
    }
}
pub type TIndDoacao = std::string::String;
pub type TJust = std::string::String;
pub type TLatitude = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TLocal {
    pub CMun: TCodMunIBGE,
    pub XMun: std::string::String,
    pub UF: TUF,
}
impl crate::XmlValue for TLocal {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CMun: crate::XmlValue::read_value(&_value["CMun"])?,
            XMun: crate::XmlValue::read_value(&_value["XMun"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CMun".to_owned(), crate::XmlValue::write_value(&self.CMun));
        fields.insert("XMun".to_owned(), crate::XmlValue::write_value(&self.XMun));
        fields.insert("UF".to_owned(), crate::XmlValue::write_value(&self.UF));
        serde_json::Value::Object(fields)
    }
}
pub type TLongitude = std::string::String;
pub type TMed = std::string::String;
pub type TModCT = std::string::String;
pub type TModCTOS = std::string::String;
pub type TModCTCargaOS = std::string::String;
pub type TModDoc = std::string::String;
pub type TModGTVe = std::string::String;
pub type TModNF = std::string::String;
pub type TModTransp = std::string::String;
pub type TModTranspGTVe = std::string::String;
pub type TModTranspOS = std::string::String;
pub type TModTranspSimp = std::string::String;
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
pub type TMotivo = std::string::String;
pub type TNF = std::string::String;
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
pub type TPlaca = std::string::String;
pub type TProcEmi = std::string::String;
pub type TProcEmiCTe = std::string::String;
pub type TProt = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TProtCTeInfProt {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub TpAmb: TAmb,
    pub VerAplic: TVerAplic,
    pub ChCTe: TChDFe,
    pub DhRecbto: TDateTimeUTC,
    pub NProt: std::option::Option<std::boxed::Box<TProt>>,
    pub DigVal: std::option::Option<std::boxed::Box<DigestValueType>>,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
}
impl crate::XmlValue for TProtCTeInfProt {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            ChCTe: crate::XmlValue::read_value(&_value["ChCTe"])?,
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
        fields.insert("ChCTe".to_owned(), crate::XmlValue::write_value(&self.ChCTe));
        fields.insert("DhRecbto".to_owned(), crate::XmlValue::write_value(&self.DhRecbto));
        fields.insert("NProt".to_owned(), crate::XmlValue::write_value(&self.NProt));
        fields.insert("DigVal".to_owned(), crate::XmlValue::write_value(&self.DigVal));
        fields.insert("CStat".to_owned(), crate::XmlValue::write_value(&self.CStat));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TProtCTeInfFisco {
    pub CMsg: TStat,
    pub XMsg: TMotivo,
}
impl crate::XmlValue for TProtCTeInfFisco {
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
pub struct TProtCTe {
    pub Versao: std::string::String,
    pub InfProt: TProtCTeInfProt,
    pub InfFisco: std::option::Option<std::boxed::Box<TProtCTeInfFisco>>,
    pub Signature: std::option::Option<std::boxed::Box<SignatureType>>,
}
impl crate::XmlValue for TProtCTe {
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
#[derive(Debug, Clone, Default)]
pub struct TProtCTeOSInfProt {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub TpAmb: TAmb,
    pub VerAplic: TVerAplic,
    pub ChCTe: TChDFe,
    pub DhRecbto: TDateTimeUTC,
    pub NProt: std::option::Option<std::boxed::Box<TProt>>,
    pub DigVal: std::option::Option<std::boxed::Box<DigestValueType>>,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
}
impl crate::XmlValue for TProtCTeOSInfProt {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            ChCTe: crate::XmlValue::read_value(&_value["ChCTe"])?,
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
        fields.insert("ChCTe".to_owned(), crate::XmlValue::write_value(&self.ChCTe));
        fields.insert("DhRecbto".to_owned(), crate::XmlValue::write_value(&self.DhRecbto));
        fields.insert("NProt".to_owned(), crate::XmlValue::write_value(&self.NProt));
        fields.insert("DigVal".to_owned(), crate::XmlValue::write_value(&self.DigVal));
        fields.insert("CStat".to_owned(), crate::XmlValue::write_value(&self.CStat));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TProtCTeOSInfFisco {
    pub CMsg: TStat,
    pub XMsg: TMotivo,
}
impl crate::XmlValue for TProtCTeOSInfFisco {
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
pub struct TProtCTeOS {
    pub Versao: std::string::String,
    pub InfProt: TProtCTeOSInfProt,
    pub InfFisco: std::option::Option<std::boxed::Box<TProtCTeOSInfFisco>>,
    pub Signature: std::option::Option<std::boxed::Box<SignatureType>>,
}
impl crate::XmlValue for TProtCTeOS {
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
#[derive(Debug, Clone, Default)]
pub struct TProtGTVeInfProt {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub TpAmb: TAmb,
    pub VerAplic: TVerAplic,
    pub ChCTe: TChDFe,
    pub DhRecbto: TDateTimeUTC,
    pub NProt: std::option::Option<std::boxed::Box<TProt>>,
    pub DigVal: std::option::Option<std::boxed::Box<DigestValueType>>,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
}
impl crate::XmlValue for TProtGTVeInfProt {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            ChCTe: crate::XmlValue::read_value(&_value["ChCTe"])?,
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
        fields.insert("ChCTe".to_owned(), crate::XmlValue::write_value(&self.ChCTe));
        fields.insert("DhRecbto".to_owned(), crate::XmlValue::write_value(&self.DhRecbto));
        fields.insert("NProt".to_owned(), crate::XmlValue::write_value(&self.NProt));
        fields.insert("DigVal".to_owned(), crate::XmlValue::write_value(&self.DigVal));
        fields.insert("CStat".to_owned(), crate::XmlValue::write_value(&self.CStat));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TProtGTVeInfFisco {
    pub CMsg: TStat,
    pub XMsg: TMotivo,
}
impl crate::XmlValue for TProtGTVeInfFisco {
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
pub struct TProtGTVe {
    pub Versao: std::string::String,
    pub InfProt: TProtGTVeInfProt,
    pub InfFisco: std::option::Option<std::boxed::Box<TProtGTVeInfFisco>>,
    pub Signature: std::option::Option<std::boxed::Box<SignatureType>>,
}
impl crate::XmlValue for TProtGTVe {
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
pub type TRNTRC = std::string::String;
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
#[derive(Debug, Clone, Default)]
pub struct TRetCTe {
    pub Versao: TVerCTe,
    pub TpAmb: TAmb,
    pub CUF: TCodUFIBGE,
    pub VerAplic: TVerAplic,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub ProtCTe: std::option::Option<std::boxed::Box<TProtCTe>>,
}
impl crate::XmlValue for TRetCTe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            ProtCTe: crate::XmlValue::read_value(&_value["ProtCTe"])?,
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
        fields.insert("ProtCTe".to_owned(), crate::XmlValue::write_value(&self.ProtCTe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TRetCTeOS {
    pub Versao: TVerCTe,
    pub TpAmb: TAmb,
    pub CUF: TCodUFIBGE,
    pub VerAplic: TVerAplic,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub ProtCTe: std::option::Option<std::boxed::Box<TProtCTeOS>>,
}
impl crate::XmlValue for TRetCTeOS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            ProtCTe: crate::XmlValue::read_value(&_value["ProtCTe"])?,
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
        fields.insert("ProtCTe".to_owned(), crate::XmlValue::write_value(&self.ProtCTe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TRetCTeSimp {
    pub Versao: TVerCTe,
    pub TpAmb: TAmb,
    pub CUF: TCodUFIBGE,
    pub VerAplic: TVerAplic,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub ProtCTe: std::option::Option<std::boxed::Box<TProtCTe>>,
}
impl crate::XmlValue for TRetCTeSimp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            ProtCTe: crate::XmlValue::read_value(&_value["ProtCTe"])?,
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
        fields.insert("ProtCTe".to_owned(), crate::XmlValue::write_value(&self.ProtCTe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TRetGTVe {
    pub Versao: TVerCTe,
    pub TpAmb: TAmb,
    pub CUF: TCodUFIBGE,
    pub VerAplic: TVerAplic,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub ProtCTe: std::option::Option<std::boxed::Box<TProtGTVe>>,
}
impl crate::XmlValue for TRetGTVe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            ProtCTe: crate::XmlValue::read_value(&_value["ProtCTe"])?,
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
        fields.insert("ProtCTe".to_owned(), crate::XmlValue::write_value(&self.ProtCTe));
        serde_json::Value::Object(fields)
    }
}
pub type TSerie = std::string::String;
pub type TServ = std::string::String;
pub type TStat = std::string::String;
pub type TString = std::string::String;
pub type TStringRTC = std::string::String;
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
pub type TUFSemEX = std::string::String;
pub type TUF = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TUnidCargaLacUnidCarga {
    pub NLacre: std::string::String,
}
impl crate::XmlValue for TUnidCargaLacUnidCarga {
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
pub struct TUnidCarga {
    pub TpUnidCarga: TtipoUnidCarga,
    pub IDUnidCarga: TContainer,
    pub LacUnidCarga: std::vec::Vec<TUnidCargaLacUnidCarga>,
    pub QtdRat: std::option::Option<std::boxed::Box<TDec03020303>>,
}
impl crate::XmlValue for TUnidCarga {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpUnidCarga: crate::XmlValue::read_value(&_value["TpUnidCarga"])?,
            IDUnidCarga: crate::XmlValue::read_value(&_value["IDUnidCarga"])?,
            LacUnidCarga: crate::XmlValue::read_value(&_value["LacUnidCarga"])?,
            QtdRat: crate::XmlValue::read_value(&_value["QtdRat"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpUnidCarga".to_owned(), crate::XmlValue::write_value(&self.TpUnidCarga));
        fields.insert("IDUnidCarga".to_owned(), crate::XmlValue::write_value(&self.IDUnidCarga));
        fields.insert("LacUnidCarga".to_owned(), crate::XmlValue::write_value(&self.LacUnidCarga));
        fields.insert("QtdRat".to_owned(), crate::XmlValue::write_value(&self.QtdRat));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TUnidadeTranspLacUnidTransp {
    pub NLacre: std::string::String,
}
impl crate::XmlValue for TUnidadeTranspLacUnidTransp {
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
pub struct TUnidadeTransp {
    pub TpUnidTransp: TtipoUnidTransp,
    pub IDUnidTransp: TContainer,
    pub LacUnidTransp: std::vec::Vec<TUnidadeTranspLacUnidTransp>,
    pub InfUnidCarga: std::vec::Vec<TUnidCarga>,
    pub QtdRat: std::option::Option<std::boxed::Box<TDec03020303>>,
}
impl crate::XmlValue for TUnidadeTransp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpUnidTransp: crate::XmlValue::read_value(&_value["TpUnidTransp"])?,
            IDUnidTransp: crate::XmlValue::read_value(&_value["IDUnidTransp"])?,
            LacUnidTransp: crate::XmlValue::read_value(&_value["LacUnidTransp"])?,
            InfUnidCarga: crate::XmlValue::read_value(&_value["InfUnidCarga"])?,
            QtdRat: crate::XmlValue::read_value(&_value["QtdRat"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpUnidTransp".to_owned(), crate::XmlValue::write_value(&self.TpUnidTransp));
        fields.insert("IDUnidTransp".to_owned(), crate::XmlValue::write_value(&self.IDUnidTransp));
        fields.insert("LacUnidTransp".to_owned(), crate::XmlValue::write_value(&self.LacUnidTransp));
        fields.insert("InfUnidCarga".to_owned(), crate::XmlValue::write_value(&self.InfUnidCarga));
        fields.insert("QtdRat".to_owned(), crate::XmlValue::write_value(&self.QtdRat));
        serde_json::Value::Object(fields)
    }
}
pub type TVerAplic = std::string::String;
pub type TVerCTe = std::string::String;
pub type Tano = std::string::String;
pub type TcClassTrib = std::string::String;
pub type TcCredPres = std::string::String;
pub type TtipoUnidCarga = std::string::String;
pub type TtipoUnidTransp = std::string::String;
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
pub struct AquavContentBalsa {
    pub XBalsa: std::string::String,
}
impl crate::XmlValue for AquavContentBalsa {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XBalsa: crate::XmlValue::read_value(&_value["XBalsa"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XBalsa".to_owned(), crate::XmlValue::write_value(&self.XBalsa));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct AquavContentDetContLacre {
    pub NLacre: std::string::String,
}
impl crate::XmlValue for AquavContentDetContLacre {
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
pub struct AquavContentDetContInfDocInfNF {
    pub Serie: std::string::String,
    pub NDoc: std::string::String,
    pub UnidRat: std::option::Option<std::boxed::Box<TDec03020303>>,
}
impl crate::XmlValue for AquavContentDetContInfDocInfNF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NDoc: crate::XmlValue::read_value(&_value["NDoc"])?,
            UnidRat: crate::XmlValue::read_value(&_value["UnidRat"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NDoc".to_owned(), crate::XmlValue::write_value(&self.NDoc));
        fields.insert("UnidRat".to_owned(), crate::XmlValue::write_value(&self.UnidRat));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct AquavContentDetContInfDocInfNFe {
    pub Chave: TChDFe,
    pub UnidRat: std::option::Option<std::boxed::Box<TDec03020303>>,
}
impl crate::XmlValue for AquavContentDetContInfDocInfNFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Chave: crate::XmlValue::read_value(&_value["Chave"])?,
            UnidRat: crate::XmlValue::read_value(&_value["UnidRat"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Chave".to_owned(), crate::XmlValue::write_value(&self.Chave));
        fields.insert("UnidRat".to_owned(), crate::XmlValue::write_value(&self.UnidRat));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct AquavContentDetContInfDoc {
    pub InfNF: std::vec::Vec<AquavContentDetContInfDocInfNF>,
    pub InfNFe: std::vec::Vec<AquavContentDetContInfDocInfNFe>,
}
impl crate::XmlValue for AquavContentDetContInfDoc {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfNF: crate::XmlValue::read_value(&_value["InfNF"])?,
            InfNFe: crate::XmlValue::read_value(&_value["InfNFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfNF".to_owned(), crate::XmlValue::write_value(&self.InfNF));
        fields.insert("InfNFe".to_owned(), crate::XmlValue::write_value(&self.InfNFe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct AquavContentDetCont {
    pub NCont: TContainer,
    pub Lacre: std::vec::Vec<AquavContentDetContLacre>,
    pub InfDoc: std::option::Option<std::boxed::Box<AquavContentDetContInfDoc>>,
}
impl crate::XmlValue for AquavContentDetCont {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NCont: crate::XmlValue::read_value(&_value["NCont"])?,
            Lacre: crate::XmlValue::read_value(&_value["Lacre"])?,
            InfDoc: crate::XmlValue::read_value(&_value["InfDoc"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NCont".to_owned(), crate::XmlValue::write_value(&self.NCont));
        fields.insert("Lacre".to_owned(), crate::XmlValue::write_value(&self.Lacre));
        fields.insert("InfDoc".to_owned(), crate::XmlValue::write_value(&self.InfDoc));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct AquavContent {
    pub VPrest: TDec1302,
    pub VAFRMM: TDec1302,
    pub XNavio: std::string::String,
    pub Balsa: std::vec::Vec<AquavContentBalsa>,
    pub NViag: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Direc: std::string::String,
    pub Irin: std::string::String,
    pub DetCont: std::vec::Vec<AquavContentDetCont>,
    pub TpNav: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for AquavContent {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VPrest: crate::XmlValue::read_value(&_value["VPrest"])?,
            VAFRMM: crate::XmlValue::read_value(&_value["VAFRMM"])?,
            XNavio: crate::XmlValue::read_value(&_value["XNavio"])?,
            Balsa: crate::XmlValue::read_value(&_value["Balsa"])?,
            NViag: crate::XmlValue::read_value(&_value["NViag"])?,
            Direc: crate::XmlValue::read_value(&_value["Direc"])?,
            Irin: crate::XmlValue::read_value(&_value["Irin"])?,
            DetCont: crate::XmlValue::read_value(&_value["DetCont"])?,
            TpNav: crate::XmlValue::read_value(&_value["TpNav"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VPrest".to_owned(), crate::XmlValue::write_value(&self.VPrest));
        fields.insert("VAFRMM".to_owned(), crate::XmlValue::write_value(&self.VAFRMM));
        fields.insert("XNavio".to_owned(), crate::XmlValue::write_value(&self.XNavio));
        fields.insert("Balsa".to_owned(), crate::XmlValue::write_value(&self.Balsa));
        fields.insert("NViag".to_owned(), crate::XmlValue::write_value(&self.NViag));
        fields.insert("Direc".to_owned(), crate::XmlValue::write_value(&self.Direc));
        fields.insert("Irin".to_owned(), crate::XmlValue::write_value(&self.Irin));
        fields.insert("DetCont".to_owned(), crate::XmlValue::write_value(&self.DetCont));
        fields.insert("TpNav".to_owned(), crate::XmlValue::write_value(&self.TpNav));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct Aquav {
    pub XMLName: std::string::String,
    pub Content: AquavContent,
}
impl crate::XmlValue for Aquav {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"Aquav":[["XMLName","http://www.portalfiscal.inf.br/cte aquav","string",false],["Content","","AquavContent",false]],"AquavContent":[["VPrest","http://www.portalfiscal.inf.br/cte vPrest","TDec1302",false],["VAFRMM","http://www.portalfiscal.inf.br/cte vAFRMM","TDec1302",false],["XNavio","http://www.portalfiscal.inf.br/cte xNavio","string",false],["Balsa","http://www.portalfiscal.inf.br/cte balsa,omitempty","AquavContentBalsa",true],["NViag","http://www.portalfiscal.inf.br/cte nViag,omitempty","string",false],["Direc","http://www.portalfiscal.inf.br/cte direc","string",false],["Irin","http://www.portalfiscal.inf.br/cte irin","string",false],["DetCont","http://www.portalfiscal.inf.br/cte detCont,omitempty","AquavContentDetCont",true],["TpNav","http://www.portalfiscal.inf.br/cte tpNav,omitempty","string",false]],"AquavContentBalsa":[["XBalsa","http://www.portalfiscal.inf.br/cte xBalsa","string",false]],"AquavContentDetCont":[["NCont","http://www.portalfiscal.inf.br/cte nCont","TContainer",false],["Lacre","http://www.portalfiscal.inf.br/cte lacre,omitempty","AquavContentDetContLacre",true],["InfDoc","http://www.portalfiscal.inf.br/cte infDoc,omitempty","AquavContentDetContInfDoc",false]],"AquavContentDetContInfDoc":[["InfNF","http://www.portalfiscal.inf.br/cte infNF,omitempty","AquavContentDetContInfDocInfNF",true],["InfNFe","http://www.portalfiscal.inf.br/cte infNFe,omitempty","AquavContentDetContInfDocInfNFe",true]],"AquavContentDetContInfDocInfNF":[["Serie","http://www.portalfiscal.inf.br/cte serie","string",false],["NDoc","http://www.portalfiscal.inf.br/cte nDoc","string",false],["UnidRat","http://www.portalfiscal.inf.br/cte unidRat,omitempty","TDec03020303",false]],"AquavContentDetContInfDocInfNFe":[["Chave","http://www.portalfiscal.inf.br/cte chave","TChDFe",false],["UnidRat","http://www.portalfiscal.inf.br/cte unidRat,omitempty","TDec03020303",false]],"AquavContentDetContLacre":[["NLacre","http://www.portalfiscal.inf.br/cte nLacre","string",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TALCZFMCBS":[["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/cte pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/cte vTribRegCBS","TDec1302RTC",false]],"TALCZFMCBSNFe":[["TpALCZFMCBS","http://www.portalfiscal.inf.br/cte tpALCZFMCBS","string",false],["NProcSuframa","http://www.portalfiscal.inf.br/cte nProcSuframa,omitempty","string",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/cte pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/cte vTribRegCBS","TDec1302RTC",false]],"TAjusteCompet":[["CompetApur","http://www.portalfiscal.inf.br/cte competApur","TCompetApur",false],["VIBS","http://www.portalfiscal.inf.br/cte vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/cte vCBS","TDec1302RTC",false]],"TCIBS":[["VBC","http://www.portalfiscal.inf.br/cte vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/cte gIBSUF","TCIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/cte gIBSMun","TCIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/cte vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/cte gCBS","TCIBSGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/cte gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/cte gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSGCBS":[["PCBS","http://www.portalfiscal.inf.br/cte pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/cte gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/cte gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/cte gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/cte gALCZFMCBS,omitempty","TALCZFMCBS",false],["VCBS","http://www.portalfiscal.inf.br/cte vCBS","TDec1302RTC",false]],"TCIBSGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/cte pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/cte gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/cte gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/cte gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/cte vIBSMun","TDec1302RTC",false]],"TCIBSGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/cte pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/cte gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/cte gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/cte gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/cte vIBSUF","TDec1302RTC",false]],"TCIBSNFe":[["VBC","http://www.portalfiscal.inf.br/cte vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/cte gIBSUF","TCIBSNFeGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/cte gIBSMun","TCIBSNFeGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/cte vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/cte gCBS","TCIBSNFeGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/cte gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/cte gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSNFeGCBS":[["PCBS","http://www.portalfiscal.inf.br/cte pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/cte gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/cte gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/cte gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/cte gALCZFMCBS,omitempty","TALCZFMCBSNFe",false],["VCBS","http://www.portalfiscal.inf.br/cte vCBS","TDec1302RTC",false]],"TCIBSNFeGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/cte pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/cte gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/cte gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/cte gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/cte vIBSMun","TDec1302RTC",false]],"TCIBSNFeGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/cte pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/cte gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/cte gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/cte gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/cte vIBSUF","TDec1302RTC",false]],"TCTe":[["InfCTe","http://www.portalfiscal.inf.br/cte infCte","TCTeInfCTe",false],["InfCTeSupl","http://www.portalfiscal.inf.br/cte infCTeSupl,omitempty","TCTeInfCTeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TCTeInfCTe":[["Versao","versao,attr","string",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/cte ide","TCTeInfCTeIde",false],["Compl","http://www.portalfiscal.inf.br/cte compl,omitempty","TCTeInfCTeCompl",false],["Emit","http://www.portalfiscal.inf.br/cte emit","TCTeInfCTeEmit",false],["Rem","http://www.portalfiscal.inf.br/cte rem,omitempty","TCTeInfCTeRem",false],["Exped","http://www.portalfiscal.inf.br/cte exped,omitempty","TCTeInfCTeExped",false],["Receb","http://www.portalfiscal.inf.br/cte receb,omitempty","TCTeInfCTeReceb",false],["Dest","http://www.portalfiscal.inf.br/cte dest,omitempty","TCTeInfCTeDest",false],["VPrest","http://www.portalfiscal.inf.br/cte vPrest","TCTeInfCTeVPrest",false],["Imp","http://www.portalfiscal.inf.br/cte imp","TCTeInfCTeImp",false],["PgtoVinc","http://www.portalfiscal.inf.br/cte pgtoVinc,omitempty","TCTeInfCTePgtoVinc",false],["InfCTeNorm","http://www.portalfiscal.inf.br/cte infCTeNorm,omitempty","TCTeInfCTeInfCTeNorm",false],["InfCTeComp","http://www.portalfiscal.inf.br/cte infCteComp,omitempty","TCTeInfCTeInfCTeComp",true],["AutXML","http://www.portalfiscal.inf.br/cte autXML,omitempty","TCTeInfCTeAutXML",true],["InfRespTec","http://www.portalfiscal.inf.br/cte infRespTec,omitempty","TRespTec",false],["InfSolicNFF","http://www.portalfiscal.inf.br/cte infSolicNFF,omitempty","TCTeInfCTeInfSolicNFF",false],["InfPAA","http://www.portalfiscal.inf.br/cte infPAA,omitempty","TCTeInfCTeInfPAA",false]],"TCTeInfCTeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false]],"TCTeInfCTeCompl":[["XCaracAd","http://www.portalfiscal.inf.br/cte xCaracAd,omitempty","string",false],["XCaracSer","http://www.portalfiscal.inf.br/cte xCaracSer,omitempty","string",false],["XEmi","http://www.portalfiscal.inf.br/cte xEmi,omitempty","string",false],["Fluxo","http://www.portalfiscal.inf.br/cte fluxo,omitempty","TCTeInfCTeComplFluxo",false],["Entrega","http://www.portalfiscal.inf.br/cte Entrega,omitempty","TCTeInfCTeComplEntrega",false],["OrigCalc","http://www.portalfiscal.inf.br/cte origCalc,omitempty","string",false],["DestCalc","http://www.portalfiscal.inf.br/cte destCalc,omitempty","string",false],["XObs","http://www.portalfiscal.inf.br/cte xObs,omitempty","string",false],["ObsCont","http://www.portalfiscal.inf.br/cte ObsCont,omitempty","TCTeInfCTeComplObsCont",true],["ObsFisco","http://www.portalfiscal.inf.br/cte ObsFisco,omitempty","TCTeInfCTeComplObsFisco",true]],"TCTeInfCTeComplEntrega":[["SemData","http://www.portalfiscal.inf.br/cte semData,omitempty","TCTeInfCTeComplEntregaSemData",false],["ComData","http://www.portalfiscal.inf.br/cte comData,omitempty","TCTeInfCTeComplEntregaComData",false],["NoPeriodo","http://www.portalfiscal.inf.br/cte noPeriodo,omitempty","TCTeInfCTeComplEntregaNoPeriodo",false],["SemHora","http://www.portalfiscal.inf.br/cte semHora,omitempty","TCTeInfCTeComplEntregaSemHora",false],["ComHora","http://www.portalfiscal.inf.br/cte comHora,omitempty","TCTeInfCTeComplEntregaComHora",false],["NoInter","http://www.portalfiscal.inf.br/cte noInter,omitempty","TCTeInfCTeComplEntregaNoInter",false]],"TCTeInfCTeComplEntregaComData":[["TpPer","http://www.portalfiscal.inf.br/cte tpPer","string",false],["DProg","http://www.portalfiscal.inf.br/cte dProg","TData",false]],"TCTeInfCTeComplEntregaComHora":[["TpHor","http://www.portalfiscal.inf.br/cte tpHor","string",false],["HProg","http://www.portalfiscal.inf.br/cte hProg","TTime",false]],"TCTeInfCTeComplEntregaNoInter":[["TpHor","http://www.portalfiscal.inf.br/cte tpHor","string",false],["HIni","http://www.portalfiscal.inf.br/cte hIni","TTime",false],["HFim","http://www.portalfiscal.inf.br/cte hFim","TTime",false]],"TCTeInfCTeComplEntregaNoPeriodo":[["TpPer","http://www.portalfiscal.inf.br/cte tpPer","string",false],["DIni","http://www.portalfiscal.inf.br/cte dIni","TData",false],["DFim","http://www.portalfiscal.inf.br/cte dFim","TData",false]],"TCTeInfCTeComplEntregaSemData":[["TpPer","http://www.portalfiscal.inf.br/cte tpPer","string",false]],"TCTeInfCTeComplEntregaSemHora":[["TpHor","http://www.portalfiscal.inf.br/cte tpHor","string",false]],"TCTeInfCTeComplFluxo":[["XOrig","http://www.portalfiscal.inf.br/cte xOrig,omitempty","string",false],["Pass","http://www.portalfiscal.inf.br/cte pass,omitempty","TCTeInfCTeComplFluxoPass",true],["XDest","http://www.portalfiscal.inf.br/cte xDest,omitempty","string",false],["XRota","http://www.portalfiscal.inf.br/cte xRota,omitempty","string",false]],"TCTeInfCTeComplFluxoPass":[["XPass","http://www.portalfiscal.inf.br/cte xPass,omitempty","string",false]],"TCTeInfCTeComplObsCont":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/cte xTexto","string",false]],"TCTeInfCTeComplObsFisco":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/cte xTexto","string",false]],"TCTeInfCTeDest":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["ISUF","http://www.portalfiscal.inf.br/cte ISUF,omitempty","string",false],["EnderDest","http://www.portalfiscal.inf.br/cte enderDest","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","TEmail",false]],"TCTeInfCTeEmit":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["IEST","http://www.portalfiscal.inf.br/cte IEST,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XFant","http://www.portalfiscal.inf.br/cte xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/cte enderEmit","TEndeEmi",false],["CRT","http://www.portalfiscal.inf.br/cte CRT","TCRT",false],["ISUFEmit","http://www.portalfiscal.inf.br/cte ISUFEmit,omitempty","string",false],["TpRegimeIBSCBS","http://www.portalfiscal.inf.br/cte tpRegimeIBSCBS,omitempty","TRegimeIBSCBS",false]],"TCTeInfCTeExped":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["EnderExped","http://www.portalfiscal.inf.br/cte enderExped","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","TEmail",false]],"TCTeInfCTeIde":[["CUF","http://www.portalfiscal.inf.br/cte cUF","TCodUFIBGE",false],["CCT","http://www.portalfiscal.inf.br/cte cCT","string",false],["CFOP","http://www.portalfiscal.inf.br/cte CFOP","TCFOP",false],["NatOp","http://www.portalfiscal.inf.br/cte natOp","string",false],["Mod","http://www.portalfiscal.inf.br/cte mod","TModCT",false],["Serie","http://www.portalfiscal.inf.br/cte serie","string",false],["NCT","http://www.portalfiscal.inf.br/cte nCT","TNF",false],["DhEmi","http://www.portalfiscal.inf.br/cte dhEmi","string",false],["TpImp","http://www.portalfiscal.inf.br/cte tpImp","string",false],["TpEmis","http://www.portalfiscal.inf.br/cte tpEmis","string",false],["CDV","http://www.portalfiscal.inf.br/cte cDV","string",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["TpCTe","http://www.portalfiscal.inf.br/cte tpCTe","TFinCTe",false],["ProcEmi","http://www.portalfiscal.inf.br/cte procEmi","TProcEmiCTe",false],["VerProc","http://www.portalfiscal.inf.br/cte verProc","string",false],["IndGlobalizado","http://www.portalfiscal.inf.br/cte indGlobalizado,omitempty","string",false],["CMunEnv","http://www.portalfiscal.inf.br/cte cMunEnv","TCodMunIBGE",false],["XMunEnv","http://www.portalfiscal.inf.br/cte xMunEnv","string",false],["UFEnv","http://www.portalfiscal.inf.br/cte UFEnv","TUF",false],["Modal","http://www.portalfiscal.inf.br/cte modal","TModTransp",false],["TpServ","http://www.portalfiscal.inf.br/cte tpServ","string",false],["CMunIni","http://www.portalfiscal.inf.br/cte cMunIni","TCodMunIBGE",false],["XMunIni","http://www.portalfiscal.inf.br/cte xMunIni","string",false],["UFIni","http://www.portalfiscal.inf.br/cte UFIni","TUF",false],["CMunFim","http://www.portalfiscal.inf.br/cte cMunFim","TCodMunIBGE",false],["XMunFim","http://www.portalfiscal.inf.br/cte xMunFim","string",false],["UFFim","http://www.portalfiscal.inf.br/cte UFFim","TUF",false],["Retira","http://www.portalfiscal.inf.br/cte retira","string",false],["XDetRetira","http://www.portalfiscal.inf.br/cte xDetRetira,omitempty","string",false],["IndIEToma","http://www.portalfiscal.inf.br/cte indIEToma","string",false],["Toma3","http://www.portalfiscal.inf.br/cte toma3,omitempty","TCTeInfCTeIdeToma3",false],["Toma4","http://www.portalfiscal.inf.br/cte toma4,omitempty","TCTeInfCTeIdeToma4",false],["DhCont","http://www.portalfiscal.inf.br/cte dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/cte xJust,omitempty","string",false],["GCompraGov","http://www.portalfiscal.inf.br/cte gCompraGov,omitempty","TCompraGovReduzido",false],["TpPagAnt","http://www.portalfiscal.inf.br/cte tpPagAnt,omitempty","TPagAnt",false],["GPagAntecipado","http://www.portalfiscal.inf.br/cte gPagAntecipado,omitempty","TCTeInfCTeIdeGPagAntecipado",false],["GMultaJuros","http://www.portalfiscal.inf.br/cte gMultaJuros,omitempty","TCTeInfCTeIdeGMultaJuros",false]],"TCTeInfCTeIdeGMultaJuros":[["ChCTeRef","http://www.portalfiscal.inf.br/cte chCTeRef","TChDFe",false]],"TCTeInfCTeIdeGPagAntecipado":[["ChDFePagAnt","http://www.portalfiscal.inf.br/cte chDFePagAnt,omitempty","TChDFe",true]],"TCTeInfCTeIdeToma3":[["Toma","http://www.portalfiscal.inf.br/cte toma","string",false]],"TCTeInfCTeIdeToma4":[["Toma","http://www.portalfiscal.inf.br/cte toma","string",false],["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XFant","http://www.portalfiscal.inf.br/cte xFant,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["EnderToma","http://www.portalfiscal.inf.br/cte enderToma","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","TEmail",false]],"TCTeInfCTeImp":[["ICMS","http://www.portalfiscal.inf.br/cte ICMS","TImp",false],["VTotTrib","http://www.portalfiscal.inf.br/cte vTotTrib,omitempty","TDec1302",false],["InfAdFisco","http://www.portalfiscal.inf.br/cte infAdFisco,omitempty","string",false],["ICMSUFFim","http://www.portalfiscal.inf.br/cte ICMSUFFim,omitempty","TCTeInfCTeImpICMSUFFim",false],["IBSCBS","http://www.portalfiscal.inf.br/cte IBSCBS,omitempty","TTribCTe",false],["VTotDFe","http://www.portalfiscal.inf.br/cte vTotDFe,omitempty","TDec1302",false]],"TCTeInfCTeImpICMSUFFim":[["VBCUFFim","http://www.portalfiscal.inf.br/cte vBCUFFim","TDec1302",false],["PFCPUFFim","http://www.portalfiscal.inf.br/cte pFCPUFFim","TDec0302",false],["PICMSUFFim","http://www.portalfiscal.inf.br/cte pICMSUFFim","TDec0302",false],["PICMSInter","http://www.portalfiscal.inf.br/cte pICMSInter","TDec0302",false],["VFCPUFFim","http://www.portalfiscal.inf.br/cte vFCPUFFim","TDec1302",false],["VICMSUFFim","http://www.portalfiscal.inf.br/cte vICMSUFFim","TDec1302",false],["VICMSUFIni","http://www.portalfiscal.inf.br/cte vICMSUFIni","TDec1302",false]],"TCTeInfCTeInfCTeComp":[["ChCTe","http://www.portalfiscal.inf.br/cte chCTe","TChDFe",false]],"TCTeInfCTeInfCTeNorm":[["InfCarga","http://www.portalfiscal.inf.br/cte infCarga","TCTeInfCTeInfCTeNormInfCarga",false],["InfDoc","http://www.portalfiscal.inf.br/cte infDoc,omitempty","TCTeInfCTeInfCTeNormInfDoc",false],["DocAnt","http://www.portalfiscal.inf.br/cte docAnt,omitempty","TCTeInfCTeInfCTeNormDocAnt",false],["InfModal","http://www.portalfiscal.inf.br/cte infModal","TCTeInfCTeInfCTeNormInfModal",false],["VeicNovos","http://www.portalfiscal.inf.br/cte veicNovos,omitempty","TCTeInfCTeInfCTeNormVeicNovos",true],["Cobr","http://www.portalfiscal.inf.br/cte cobr,omitempty","TCTeInfCTeInfCTeNormCobr",false],["InfCTeSub","http://www.portalfiscal.inf.br/cte infCteSub,omitempty","TCTeInfCTeInfCTeNormInfCTeSub",false],["InfGlobalizado","http://www.portalfiscal.inf.br/cte infGlobalizado,omitempty","TCTeInfCTeInfCTeNormInfGlobalizado",false],["InfServVinc","http://www.portalfiscal.inf.br/cte infServVinc,omitempty","TCTeInfCTeInfCTeNormInfServVinc",false]],"TCTeInfCTeInfCTeNormCobr":[["Fat","http://www.portalfiscal.inf.br/cte fat,omitempty","TCTeInfCTeInfCTeNormCobrFat",false],["Dup","http://www.portalfiscal.inf.br/cte dup,omitempty","TCTeInfCTeInfCTeNormCobrDup",true]],"TCTeInfCTeInfCTeNormCobrDup":[["NDup","http://www.portalfiscal.inf.br/cte nDup,omitempty","string",false],["DVenc","http://www.portalfiscal.inf.br/cte dVenc,omitempty","TData",false],["VDup","http://www.portalfiscal.inf.br/cte vDup,omitempty","TDec1302Opc",false]],"TCTeInfCTeInfCTeNormCobrFat":[["NFat","http://www.portalfiscal.inf.br/cte nFat,omitempty","string",false],["VOrig","http://www.portalfiscal.inf.br/cte vOrig,omitempty","TDec1302Opc",false],["VDesc","http://www.portalfiscal.inf.br/cte vDesc,omitempty","TDec1302Opc",false],["VLiq","http://www.portalfiscal.inf.br/cte vLiq,omitempty","TDec1302Opc",false]],"TCTeInfCTeInfCTeNormDocAnt":[["EmiDocAnt","http://www.portalfiscal.inf.br/cte emiDocAnt,omitempty","TCTeInfCTeInfCTeNormDocAntEmiDocAnt",true]],"TCTeInfCTeInfCTeNormDocAntEmiDocAnt":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","TIe",false],["UF","http://www.portalfiscal.inf.br/cte UF,omitempty","TUF",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["IDDocAnt","http://www.portalfiscal.inf.br/cte idDocAnt,omitempty","TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAnt",true]],"TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAnt":[["IDDocAntPap","http://www.portalfiscal.inf.br/cte idDocAntPap,omitempty","TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntPap",true],["IDDocAntEle","http://www.portalfiscal.inf.br/cte idDocAntEle,omitempty","TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntEle",true]],"TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntEle":[["ChCTe","http://www.portalfiscal.inf.br/cte chCTe","TChDFe",false]],"TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntPap":[["TpDoc","http://www.portalfiscal.inf.br/cte tpDoc","string",false],["Serie","http://www.portalfiscal.inf.br/cte serie","string",false],["Subser","http://www.portalfiscal.inf.br/cte subser,omitempty","string",false],["NDoc","http://www.portalfiscal.inf.br/cte nDoc","string",false],["DEmi","http://www.portalfiscal.inf.br/cte dEmi","TData",false]],"TCTeInfCTeInfCTeNormInfCTeSub":[["ChCTe","http://www.portalfiscal.inf.br/cte chCte","TChDFe",false],["IndAlteraToma","http://www.portalfiscal.inf.br/cte indAlteraToma,omitempty","string",false]],"TCTeInfCTeInfCTeNormInfCarga":[["VCarga","http://www.portalfiscal.inf.br/cte vCarga,omitempty","TDec1302",false],["ProPred","http://www.portalfiscal.inf.br/cte proPred","string",false],["XOutCat","http://www.portalfiscal.inf.br/cte xOutCat,omitempty","string",false],["InfQ","http://www.portalfiscal.inf.br/cte infQ,omitempty","TCTeInfCTeInfCTeNormInfCargaInfQ",true],["VCargaAverb","http://www.portalfiscal.inf.br/cte vCargaAverb,omitempty","TDec1302Opc",false]],"TCTeInfCTeInfCTeNormInfCargaInfQ":[["CUnid","http://www.portalfiscal.inf.br/cte cUnid","string",false],["TpMed","http://www.portalfiscal.inf.br/cte tpMed","string",false],["QCarga","http://www.portalfiscal.inf.br/cte qCarga","TDec1104",false]],"TCTeInfCTeInfCTeNormInfDoc":[["InfNF","http://www.portalfiscal.inf.br/cte infNF,omitempty","TCTeInfCTeInfCTeNormInfDocInfNF",true],["InfNFe","http://www.portalfiscal.inf.br/cte infNFe,omitempty","TCTeInfCTeInfCTeNormInfDocInfNFe",true],["InfOutros","http://www.portalfiscal.inf.br/cte infOutros,omitempty","TCTeInfCTeInfCTeNormInfDocInfOutros",true],["InfDCe","http://www.portalfiscal.inf.br/cte infDCe,omitempty","TCTeInfCTeInfCTeNormInfDocInfDCe",true]],"TCTeInfCTeInfCTeNormInfDocInfDCe":[["Chave","http://www.portalfiscal.inf.br/cte chave","TChDFe",false]],"TCTeInfCTeInfCTeNormInfDocInfNF":[["NRoma","http://www.portalfiscal.inf.br/cte nRoma,omitempty","string",false],["NPed","http://www.portalfiscal.inf.br/cte nPed,omitempty","string",false],["Mod","http://www.portalfiscal.inf.br/cte mod","TModNF",false],["Serie","http://www.portalfiscal.inf.br/cte serie","string",false],["NDoc","http://www.portalfiscal.inf.br/cte nDoc","string",false],["DEmi","http://www.portalfiscal.inf.br/cte dEmi","TData",false],["VBC","http://www.portalfiscal.inf.br/cte vBC","TDec1302",false],["VICMS","http://www.portalfiscal.inf.br/cte vICMS","TDec1302",false],["VBCST","http://www.portalfiscal.inf.br/cte vBCST","TDec1302",false],["VST","http://www.portalfiscal.inf.br/cte vST","TDec1302",false],["VProd","http://www.portalfiscal.inf.br/cte vProd","TDec1302",false],["VNF","http://www.portalfiscal.inf.br/cte vNF","TDec1302",false],["NCFOP","http://www.portalfiscal.inf.br/cte nCFOP","TCFOP",false],["NPeso","http://www.portalfiscal.inf.br/cte nPeso,omitempty","TDec1203Opc",false],["PIN","http://www.portalfiscal.inf.br/cte PIN,omitempty","string",false],["DPrev","http://www.portalfiscal.inf.br/cte dPrev,omitempty","TData",false],["InfUnidCarga","http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty","TUnidCarga",true],["InfUnidTransp","http://www.portalfiscal.inf.br/cte infUnidTransp,omitempty","TUnidadeTransp",true]],"TCTeInfCTeInfCTeNormInfDocInfNFe":[["Chave","http://www.portalfiscal.inf.br/cte chave","TChDFe",false],["PIN","http://www.portalfiscal.inf.br/cte PIN,omitempty","string",false],["DPrev","http://www.portalfiscal.inf.br/cte dPrev,omitempty","TData",false],["InfUnidCarga","http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty","TUnidCarga",true],["InfUnidTransp","http://www.portalfiscal.inf.br/cte infUnidTransp,omitempty","TUnidadeTransp",true]],"TCTeInfCTeInfCTeNormInfDocInfOutros":[["TpDoc","http://www.portalfiscal.inf.br/cte tpDoc","string",false],["DescOutros","http://www.portalfiscal.inf.br/cte descOutros,omitempty","string",false],["NDoc","http://www.portalfiscal.inf.br/cte nDoc,omitempty","string",false],["DEmi","http://www.portalfiscal.inf.br/cte dEmi,omitempty","TData",false],["VDocFisc","http://www.portalfiscal.inf.br/cte vDocFisc,omitempty","TDec1302Opc",false],["DPrev","http://www.portalfiscal.inf.br/cte dPrev,omitempty","TData",false],["InfUnidCarga","http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty","TUnidCarga",true],["InfUnidTransp","http://www.portalfiscal.inf.br/cte infUnidTransp,omitempty","TUnidadeTransp",true]],"TCTeInfCTeInfCTeNormInfGlobalizado":[["XObs","http://www.portalfiscal.inf.br/cte xObs","string",false]],"TCTeInfCTeInfCTeNormInfModal":[["VersaoModal","versaoModal,attr","string",false],["Any",",any","RawElement",true]],"TCTeInfCTeInfCTeNormInfServVinc":[["InfCTeMultimodal","http://www.portalfiscal.inf.br/cte infCTeMultimodal,omitempty","TCTeInfCTeInfCTeNormInfServVincInfCTeMultimodal",true]],"TCTeInfCTeInfCTeNormInfServVincInfCTeMultimodal":[["ChCTeMultimodal","http://www.portalfiscal.inf.br/cte chCTeMultimodal","TChDFe",false]],"TCTeInfCTeInfCTeNormVeicNovos":[["Chassi","http://www.portalfiscal.inf.br/cte chassi","string",false],["CCor","http://www.portalfiscal.inf.br/cte cCor","string",false],["XCor","http://www.portalfiscal.inf.br/cte xCor","string",false],["CMod","http://www.portalfiscal.inf.br/cte cMod","string",false],["VUnit","http://www.portalfiscal.inf.br/cte vUnit","TDec1302",false],["VFrete","http://www.portalfiscal.inf.br/cte vFrete","TDec1302",false]],"TCTeInfCTeInfPAA":[["CNPJPAA","http://www.portalfiscal.inf.br/cte CNPJPAA","TCNPJ",false],["PAASignature","http://www.portalfiscal.inf.br/cte PAASignature","TCTeInfCTeInfPAAPAASignature",false]],"TCTeInfCTeInfPAAPAASignature":[["SignatureValue","http://www.portalfiscal.inf.br/cte SignatureValue","Base64Binary",false],["RSAKeyValue","http://www.portalfiscal.inf.br/cte RSAKeyValue","TRSAKeyValueType",false]],"TCTeInfCTeInfSolicNFF":[["XSolic","http://www.portalfiscal.inf.br/cte xSolic","string",false]],"TCTeInfCTePgtoVinc":[["Pgto","http://www.portalfiscal.inf.br/cte pgto,omitempty","TPagamentoRTC",true]],"TCTeInfCTeReceb":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["EnderReceb","http://www.portalfiscal.inf.br/cte enderReceb","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","TEmail",false]],"TCTeInfCTeRem":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XFant","http://www.portalfiscal.inf.br/cte xFant,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["EnderReme","http://www.portalfiscal.inf.br/cte enderReme","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","string",false]],"TCTeInfCTeSupl":[["QRCodCTe","http://www.portalfiscal.inf.br/cte qrCodCTe","string",false]],"TCTeInfCTeVPrest":[["VTPrest","http://www.portalfiscal.inf.br/cte vTPrest","TDec1302",false],["VTPrestLiq","http://www.portalfiscal.inf.br/cte vTPrestLiq,omitempty","TDec1302",false],["VRec","http://www.portalfiscal.inf.br/cte vRec","TDec1302",false],["Comp","http://www.portalfiscal.inf.br/cte Comp,omitempty","TCTeInfCTeVPrestComp",true]],"TCTeInfCTeVPrestComp":[["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["VComp","http://www.portalfiscal.inf.br/cte vComp","TDec1302",false]],"TCTeOS":[["Versao","versao,attr","string",false],["InfCTe","http://www.portalfiscal.inf.br/cte infCte","TCTeOSInfCTe",false],["InfCTeSupl","http://www.portalfiscal.inf.br/cte infCTeSupl,omitempty","TCTeOSInfCTeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TCTeOSInfCTe":[["Versao","versao,attr","string",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/cte ide","TCTeOSInfCTeIde",false],["Compl","http://www.portalfiscal.inf.br/cte compl,omitempty","TCTeOSInfCTeCompl",false],["Emit","http://www.portalfiscal.inf.br/cte emit","TCTeOSInfCTeEmit",false],["Toma","http://www.portalfiscal.inf.br/cte toma,omitempty","TCTeOSInfCTeToma",false],["VPrest","http://www.portalfiscal.inf.br/cte vPrest","TCTeOSInfCTeVPrest",false],["Imp","http://www.portalfiscal.inf.br/cte imp","TCTeOSInfCTeImp",false],["PgtoVinc","http://www.portalfiscal.inf.br/cte pgtoVinc,omitempty","TCTeOSInfCTePgtoVinc",false],["InfCTeNorm","http://www.portalfiscal.inf.br/cte infCTeNorm,omitempty","TCTeOSInfCTeInfCTeNorm",false],["InfCTeComp","http://www.portalfiscal.inf.br/cte infCteComp,omitempty","TCTeOSInfCTeInfCTeComp",true],["AutXML","http://www.portalfiscal.inf.br/cte autXML,omitempty","TCTeOSInfCTeAutXML",true],["InfRespTec","http://www.portalfiscal.inf.br/cte infRespTec,omitempty","TRespTec",false]],"TCTeOSInfCTeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false]],"TCTeOSInfCTeCompl":[["XCaracAd","http://www.portalfiscal.inf.br/cte xCaracAd,omitempty","string",false],["XCaracSer","http://www.portalfiscal.inf.br/cte xCaracSer,omitempty","string",false],["XEmi","http://www.portalfiscal.inf.br/cte xEmi,omitempty","string",false],["XObs","http://www.portalfiscal.inf.br/cte xObs,omitempty","string",false],["ObsCont","http://www.portalfiscal.inf.br/cte ObsCont,omitempty","TCTeOSInfCTeComplObsCont",true],["ObsFisco","http://www.portalfiscal.inf.br/cte ObsFisco,omitempty","TCTeOSInfCTeComplObsFisco",true]],"TCTeOSInfCTeComplObsCont":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/cte xTexto","string",false]],"TCTeOSInfCTeComplObsFisco":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/cte xTexto","string",false]],"TCTeOSInfCTeEmit":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ","TCNPJ",false],["IE","http://www.portalfiscal.inf.br/cte IE","string",false],["IEST","http://www.portalfiscal.inf.br/cte IEST,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XFant","http://www.portalfiscal.inf.br/cte xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/cte enderEmit","TEndeEmi",false],["CRT","http://www.portalfiscal.inf.br/cte CRT","TCRT",false],["ISUFEmit","http://www.portalfiscal.inf.br/cte ISUFEmit,omitempty","string",false],["TpRegimeIBSCBS","http://www.portalfiscal.inf.br/cte tpRegimeIBSCBS,omitempty","TRegimeIBSCBS",false]],"TCTeOSInfCTeIde":[["CUF","http://www.portalfiscal.inf.br/cte cUF","TCodUFIBGE",false],["CCT","http://www.portalfiscal.inf.br/cte cCT","string",false],["CFOP","http://www.portalfiscal.inf.br/cte CFOP","TCFOP",false],["NatOp","http://www.portalfiscal.inf.br/cte natOp","string",false],["Mod","http://www.portalfiscal.inf.br/cte mod","TModCTOS",false],["Serie","http://www.portalfiscal.inf.br/cte serie","string",false],["NCT","http://www.portalfiscal.inf.br/cte nCT","TNF",false],["DhEmi","http://www.portalfiscal.inf.br/cte dhEmi","string",false],["TpImp","http://www.portalfiscal.inf.br/cte tpImp","string",false],["TpEmis","http://www.portalfiscal.inf.br/cte tpEmis","string",false],["CDV","http://www.portalfiscal.inf.br/cte cDV","string",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["TpCTe","http://www.portalfiscal.inf.br/cte tpCTe","TFinCTe",false],["ProcEmi","http://www.portalfiscal.inf.br/cte procEmi","TProcEmi",false],["VerProc","http://www.portalfiscal.inf.br/cte verProc","string",false],["CMunEnv","http://www.portalfiscal.inf.br/cte cMunEnv","TCodMunIBGE",false],["XMunEnv","http://www.portalfiscal.inf.br/cte xMunEnv","string",false],["UFEnv","http://www.portalfiscal.inf.br/cte UFEnv","TUF",false],["Modal","http://www.portalfiscal.inf.br/cte modal","TModTranspOS",false],["TpServ","http://www.portalfiscal.inf.br/cte tpServ","string",false],["IndIEToma","http://www.portalfiscal.inf.br/cte indIEToma","string",false],["CMunIni","http://www.portalfiscal.inf.br/cte cMunIni,omitempty","TCodMunIBGE",false],["XMunIni","http://www.portalfiscal.inf.br/cte xMunIni,omitempty","string",false],["UFIni","http://www.portalfiscal.inf.br/cte UFIni,omitempty","TUF",false],["CMunFim","http://www.portalfiscal.inf.br/cte cMunFim,omitempty","TCodMunIBGE",false],["XMunFim","http://www.portalfiscal.inf.br/cte xMunFim,omitempty","string",false],["UFFim","http://www.portalfiscal.inf.br/cte UFFim,omitempty","TUF",false],["InfPercurso","http://www.portalfiscal.inf.br/cte infPercurso,omitempty","TCTeOSInfCTeIdeInfPercurso",true],["DhCont","http://www.portalfiscal.inf.br/cte dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/cte xJust,omitempty","string",false],["GCompraGov","http://www.portalfiscal.inf.br/cte gCompraGov,omitempty","TCompraGovReduzido",false],["TpPagAnt","http://www.portalfiscal.inf.br/cte tpPagAnt,omitempty","TPagAnt",false],["GPagAntecipado","http://www.portalfiscal.inf.br/cte gPagAntecipado,omitempty","TCTeOSInfCTeIdeGPagAntecipado",false],["GMultaJuros","http://www.portalfiscal.inf.br/cte gMultaJuros,omitempty","TCTeOSInfCTeIdeGMultaJuros",false]],"TCTeOSInfCTeIdeGMultaJuros":[["ChCTeRef","http://www.portalfiscal.inf.br/cte chCTeRef","TChDFe",false]],"TCTeOSInfCTeIdeGPagAntecipado":[["ChDFePagAnt","http://www.portalfiscal.inf.br/cte chDFePagAnt,omitempty","TChDFe",true]],"TCTeOSInfCTeIdeInfPercurso":[["UFPer","http://www.portalfiscal.inf.br/cte UFPer","TUF",false]],"TCTeOSInfCTeImp":[["ICMS","http://www.portalfiscal.inf.br/cte ICMS","TImpOS",false],["VTotTrib","http://www.portalfiscal.inf.br/cte vTotTrib,omitempty","TDec1302",false],["InfAdFisco","http://www.portalfiscal.inf.br/cte infAdFisco,omitempty","string",false],["ICMSUFFim","http://www.portalfiscal.inf.br/cte ICMSUFFim,omitempty","TCTeOSInfCTeImpICMSUFFim",false],["InfTribFed","http://www.portalfiscal.inf.br/cte infTribFed,omitempty","TCTeOSInfCTeImpInfTribFed",false],["IBSCBS","http://www.portalfiscal.inf.br/cte IBSCBS,omitempty","TTribCTe",false],["VTotDFe","http://www.portalfiscal.inf.br/cte vTotDFe,omitempty","TDec1302",false]],"TCTeOSInfCTeImpICMSUFFim":[["VBCUFFim","http://www.portalfiscal.inf.br/cte vBCUFFim","TDec1302",false],["PFCPUFFim","http://www.portalfiscal.inf.br/cte pFCPUFFim","TDec0302",false],["PICMSUFFim","http://www.portalfiscal.inf.br/cte pICMSUFFim","TDec0302",false],["PICMSInter","http://www.portalfiscal.inf.br/cte pICMSInter","TDec0302",false],["VFCPUFFim","http://www.portalfiscal.inf.br/cte vFCPUFFim","TDec1302",false],["VICMSUFFim","http://www.portalfiscal.inf.br/cte vICMSUFFim","TDec1302",false],["VICMSUFIni","http://www.portalfiscal.inf.br/cte vICMSUFIni","TDec1302",false]],"TCTeOSInfCTeImpInfTribFed":[["VPIS","http://www.portalfiscal.inf.br/cte vPIS,omitempty","TDec1302",false],["VCOFINS","http://www.portalfiscal.inf.br/cte vCOFINS,omitempty","TDec1302",false],["VIR","http://www.portalfiscal.inf.br/cte vIR,omitempty","TDec1302",false],["VINSS","http://www.portalfiscal.inf.br/cte vINSS,omitempty","TDec1302",false],["VCSLL","http://www.portalfiscal.inf.br/cte vCSLL,omitempty","TDec1302",false]],"TCTeOSInfCTeInfCTeComp":[["ChCTe","http://www.portalfiscal.inf.br/cte chCTe","TChDFe",false]],"TCTeOSInfCTeInfCTeNorm":[["InfServico","http://www.portalfiscal.inf.br/cte infServico","TCTeOSInfCTeInfCTeNormInfServico",false],["InfDocRef","http://www.portalfiscal.inf.br/cte infDocRef,omitempty","TCTeOSInfCTeInfCTeNormInfDocRef",true],["Seg","http://www.portalfiscal.inf.br/cte seg,omitempty","TCTeOSInfCTeInfCTeNormSeg",true],["InfModal","http://www.portalfiscal.inf.br/cte infModal,omitempty","TCTeOSInfCTeInfCTeNormInfModal",false],["InfCTeSub","http://www.portalfiscal.inf.br/cte infCteSub,omitempty","TCTeOSInfCTeInfCTeNormInfCTeSub",false],["RefCTeCanc","http://www.portalfiscal.inf.br/cte refCTeCanc,omitempty","string",false],["Cobr","http://www.portalfiscal.inf.br/cte cobr,omitempty","TCTeOSInfCTeInfCTeNormCobr",false],["InfGTVe","http://www.portalfiscal.inf.br/cte infGTVe,omitempty","TCTeOSInfCTeInfCTeNormInfGTVe",true]],"TCTeOSInfCTeInfCTeNormCobr":[["Fat","http://www.portalfiscal.inf.br/cte fat,omitempty","TCTeOSInfCTeInfCTeNormCobrFat",false],["Dup","http://www.portalfiscal.inf.br/cte dup,omitempty","TCTeOSInfCTeInfCTeNormCobrDup",true]],"TCTeOSInfCTeInfCTeNormCobrDup":[["NDup","http://www.portalfiscal.inf.br/cte nDup,omitempty","string",false],["DVenc","http://www.portalfiscal.inf.br/cte dVenc,omitempty","TData",false],["VDup","http://www.portalfiscal.inf.br/cte vDup,omitempty","TDec1302Opc",false]],"TCTeOSInfCTeInfCTeNormCobrFat":[["NFat","http://www.portalfiscal.inf.br/cte nFat,omitempty","string",false],["VOrig","http://www.portalfiscal.inf.br/cte vOrig,omitempty","TDec1302Opc",false],["VDesc","http://www.portalfiscal.inf.br/cte vDesc,omitempty","TDec1302Opc",false],["VLiq","http://www.portalfiscal.inf.br/cte vLiq,omitempty","TDec1302Opc",false]],"TCTeOSInfCTeInfCTeNormInfCTeSub":[["ChCTe","http://www.portalfiscal.inf.br/cte chCte","TChDFe",false]],"TCTeOSInfCTeInfCTeNormInfDocRef":[["NDoc","http://www.portalfiscal.inf.br/cte nDoc,omitempty","string",false],["Serie","http://www.portalfiscal.inf.br/cte serie,omitempty","string",false],["Subserie","http://www.portalfiscal.inf.br/cte subserie,omitempty","string",false],["DEmi","http://www.portalfiscal.inf.br/cte dEmi,omitempty","TData",false],["VDoc","http://www.portalfiscal.inf.br/cte vDoc,omitempty","TDec1302",false],["ChBPe","http://www.portalfiscal.inf.br/cte chBPe,omitempty","string",false]],"TCTeOSInfCTeInfCTeNormInfGTVe":[["ChCTe","http://www.portalfiscal.inf.br/cte chCTe","TChDFe",false],["Comp","http://www.portalfiscal.inf.br/cte Comp,omitempty","TCTeOSInfCTeInfCTeNormInfGTVeComp",true]],"TCTeOSInfCTeInfCTeNormInfGTVeComp":[["TpComp","http://www.portalfiscal.inf.br/cte tpComp","string",false],["VComp","http://www.portalfiscal.inf.br/cte vComp","TDec1302",false],["XComp","http://www.portalfiscal.inf.br/cte xComp,omitempty","string",false]],"TCTeOSInfCTeInfCTeNormInfModal":[["VersaoModal","versaoModal,attr","string",false],["Any",",any","RawElement",true]],"TCTeOSInfCTeInfCTeNormInfServico":[["XDescServ","http://www.portalfiscal.inf.br/cte xDescServ","string",false],["InfQ","http://www.portalfiscal.inf.br/cte infQ,omitempty","TCTeOSInfCTeInfCTeNormInfServicoInfQ",false]],"TCTeOSInfCTeInfCTeNormInfServicoInfQ":[["QCarga","http://www.portalfiscal.inf.br/cte qCarga","TDec1104",false]],"TCTeOSInfCTeInfCTeNormSeg":[["RespSeg","http://www.portalfiscal.inf.br/cte respSeg","string",false],["XSeg","http://www.portalfiscal.inf.br/cte xSeg,omitempty","string",false],["NApol","http://www.portalfiscal.inf.br/cte nApol,omitempty","string",false]],"TCTeOSInfCTePgtoVinc":[["Pgto","http://www.portalfiscal.inf.br/cte pgto,omitempty","TPagamentoRTC",true]],"TCTeOSInfCTeSupl":[["QRCodCTe","http://www.portalfiscal.inf.br/cte qrCodCTe","string",false]],"TCTeOSInfCTeToma":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XFant","http://www.portalfiscal.inf.br/cte xFant,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["EnderToma","http://www.portalfiscal.inf.br/cte enderToma","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","string",false]],"TCTeOSInfCTeVPrest":[["VTPrest","http://www.portalfiscal.inf.br/cte vTPrest","TDec1302",false],["VTPrestLiq","http://www.portalfiscal.inf.br/cte vTPrestLiq,omitempty","TDec1302",false],["VRec","http://www.portalfiscal.inf.br/cte vRec","TDec1302",false],["Comp","http://www.portalfiscal.inf.br/cte Comp,omitempty","TCTeOSInfCTeVPrestComp",true]],"TCTeOSInfCTeVPrestComp":[["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["VComp","http://www.portalfiscal.inf.br/cte vComp","TDec1302",false]],"TCTeSimp":[["InfCTe","http://www.portalfiscal.inf.br/cte infCte","TCTeSimpInfCTe",false],["InfCTeSupl","http://www.portalfiscal.inf.br/cte infCTeSupl,omitempty","TCTeSimpInfCTeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TCTeSimpInfCTe":[["Versao","versao,attr","string",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/cte ide","TCTeSimpInfCTeIde",false],["Compl","http://www.portalfiscal.inf.br/cte compl,omitempty","TCTeSimpInfCTeCompl",false],["Emit","http://www.portalfiscal.inf.br/cte emit","TCTeSimpInfCTeEmit",false],["Toma","http://www.portalfiscal.inf.br/cte toma","TCTeSimpInfCTeToma",false],["InfCarga","http://www.portalfiscal.inf.br/cte infCarga","TCTeSimpInfCTeInfCarga",false],["Det","http://www.portalfiscal.inf.br/cte det,omitempty","TCTeSimpInfCTeDet",true],["InfModal","http://www.portalfiscal.inf.br/cte infModal","TCTeSimpInfCTeInfModal",false],["Cobr","http://www.portalfiscal.inf.br/cte cobr,omitempty","TCTeSimpInfCTeCobr",false],["InfCTeSub","http://www.portalfiscal.inf.br/cte infCteSub,omitempty","TCTeSimpInfCTeInfCTeSub",false],["Imp","http://www.portalfiscal.inf.br/cte imp","TCTeSimpInfCTeImp",false],["PgtoVinc","http://www.portalfiscal.inf.br/cte pgtoVinc,omitempty","TCTeSimpInfCTePgtoVinc",false],["Total","http://www.portalfiscal.inf.br/cte total","TCTeSimpInfCTeTotal",false],["AutXML","http://www.portalfiscal.inf.br/cte autXML,omitempty","TCTeSimpInfCTeAutXML",true],["InfRespTec","http://www.portalfiscal.inf.br/cte infRespTec,omitempty","TRespTec",false],["InfSolicNFF","http://www.portalfiscal.inf.br/cte infSolicNFF,omitempty","TCTeSimpInfCTeInfSolicNFF",false],["InfPAA","http://www.portalfiscal.inf.br/cte infPAA,omitempty","TCTeSimpInfCTeInfPAA",false]],"TCTeSimpInfCTeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false]],"TCTeSimpInfCTeCobr":[["Fat","http://www.portalfiscal.inf.br/cte fat,omitempty","TCTeSimpInfCTeCobrFat",false],["Dup","http://www.portalfiscal.inf.br/cte dup,omitempty","TCTeSimpInfCTeCobrDup",true]],"TCTeSimpInfCTeCobrDup":[["NDup","http://www.portalfiscal.inf.br/cte nDup,omitempty","string",false],["DVenc","http://www.portalfiscal.inf.br/cte dVenc,omitempty","TData",false],["VDup","http://www.portalfiscal.inf.br/cte vDup,omitempty","TDec1302Opc",false]],"TCTeSimpInfCTeCobrFat":[["NFat","http://www.portalfiscal.inf.br/cte nFat,omitempty","string",false],["VOrig","http://www.portalfiscal.inf.br/cte vOrig,omitempty","TDec1302Opc",false],["VDesc","http://www.portalfiscal.inf.br/cte vDesc,omitempty","TDec1302Opc",false],["VLiq","http://www.portalfiscal.inf.br/cte vLiq,omitempty","TDec1302Opc",false]],"TCTeSimpInfCTeCompl":[["XCaracAd","http://www.portalfiscal.inf.br/cte xCaracAd,omitempty","string",false],["XCaracSer","http://www.portalfiscal.inf.br/cte xCaracSer,omitempty","string",false],["Fluxo","http://www.portalfiscal.inf.br/cte fluxo,omitempty","TCTeSimpInfCTeComplFluxo",false],["XObs","http://www.portalfiscal.inf.br/cte xObs,omitempty","string",false],["ObsCont","http://www.portalfiscal.inf.br/cte ObsCont,omitempty","TCTeSimpInfCTeComplObsCont",true],["ObsFisco","http://www.portalfiscal.inf.br/cte ObsFisco,omitempty","TCTeSimpInfCTeComplObsFisco",true]],"TCTeSimpInfCTeComplFluxo":[["XOrig","http://www.portalfiscal.inf.br/cte xOrig,omitempty","string",false],["Pass","http://www.portalfiscal.inf.br/cte pass,omitempty","TCTeSimpInfCTeComplFluxoPass",true],["XDest","http://www.portalfiscal.inf.br/cte xDest,omitempty","string",false],["XRota","http://www.portalfiscal.inf.br/cte xRota,omitempty","string",false]],"TCTeSimpInfCTeComplFluxoPass":[["XPass","http://www.portalfiscal.inf.br/cte xPass,omitempty","string",false]],"TCTeSimpInfCTeComplObsCont":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/cte xTexto","string",false]],"TCTeSimpInfCTeComplObsFisco":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/cte xTexto","string",false]],"TCTeSimpInfCTeDet":[["NItem","nItem,attr","string",false],["CMunIni","http://www.portalfiscal.inf.br/cte cMunIni","TCodMunIBGE",false],["XMunIni","http://www.portalfiscal.inf.br/cte xMunIni","string",false],["CMunFim","http://www.portalfiscal.inf.br/cte cMunFim","TCodMunIBGE",false],["XMunFim","http://www.portalfiscal.inf.br/cte xMunFim","string",false],["VPrest","http://www.portalfiscal.inf.br/cte vPrest","TDec1302",false],["VPrestLiq","http://www.portalfiscal.inf.br/cte vPrestLiq,omitempty","TDec1302",false],["VRec","http://www.portalfiscal.inf.br/cte vRec","TDec1302",false],["Comp","http://www.portalfiscal.inf.br/cte Comp,omitempty","TCTeSimpInfCTeDetComp",true],["IBSCBS","http://www.portalfiscal.inf.br/cte IBSCBS,omitempty","TTribCTe",false],["InfNFe","http://www.portalfiscal.inf.br/cte infNFe,omitempty","TCTeSimpInfCTeDetInfNFe",true],["InfDocAnt","http://www.portalfiscal.inf.br/cte infDocAnt,omitempty","TCTeSimpInfCTeDetInfDocAnt",true]],"TCTeSimpInfCTeDetComp":[["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["VComp","http://www.portalfiscal.inf.br/cte vComp","TDec1302",false]],"TCTeSimpInfCTeDetInfDocAnt":[["ChCTe","http://www.portalfiscal.inf.br/cte chCTe","TChDFe",false],["TpPrest","http://www.portalfiscal.inf.br/cte tpPrest","string",false],["InfNFeTranspParcial","http://www.portalfiscal.inf.br/cte infNFeTranspParcial,omitempty","TCTeSimpInfCTeDetInfDocAntInfNFeTranspParcial",true]],"TCTeSimpInfCTeDetInfDocAntInfNFeTranspParcial":[["ChNFe","http://www.portalfiscal.inf.br/cte chNFe","TChDFe",false]],"TCTeSimpInfCTeDetInfNFe":[["ChNFe","http://www.portalfiscal.inf.br/cte chNFe","string",false],["PIN","http://www.portalfiscal.inf.br/cte PIN,omitempty","string",false],["DPrev","http://www.portalfiscal.inf.br/cte dPrev,omitempty","TData",false],["InfUnidCarga","http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty","TUnidCarga",true],["InfUnidTransp","http://www.portalfiscal.inf.br/cte infUnidTransp,omitempty","TUnidadeTransp",true]],"TCTeSimpInfCTeEmit":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["IEST","http://www.portalfiscal.inf.br/cte IEST,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XFant","http://www.portalfiscal.inf.br/cte xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/cte enderEmit","TEndeEmi",false],["CRT","http://www.portalfiscal.inf.br/cte CRT","TCRT",false],["ISUFEmit","http://www.portalfiscal.inf.br/cte ISUFEmit,omitempty","string",false],["TpRegimeIBSCBS","http://www.portalfiscal.inf.br/cte tpRegimeIBSCBS,omitempty","TRegimeIBSCBS",false]],"TCTeSimpInfCTeIde":[["CUF","http://www.portalfiscal.inf.br/cte cUF","TCodUFIBGE",false],["CCT","http://www.portalfiscal.inf.br/cte cCT","string",false],["CFOP","http://www.portalfiscal.inf.br/cte CFOP","TCFOP",false],["NatOp","http://www.portalfiscal.inf.br/cte natOp","string",false],["Mod","http://www.portalfiscal.inf.br/cte mod","TModCT",false],["Serie","http://www.portalfiscal.inf.br/cte serie","string",false],["NCT","http://www.portalfiscal.inf.br/cte nCT","TNF",false],["DhEmi","http://www.portalfiscal.inf.br/cte dhEmi","string",false],["TpImp","http://www.portalfiscal.inf.br/cte tpImp","string",false],["TpEmis","http://www.portalfiscal.inf.br/cte tpEmis","string",false],["CDV","http://www.portalfiscal.inf.br/cte cDV","string",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["TpCTe","http://www.portalfiscal.inf.br/cte tpCTe","TFinCTeSimp",false],["ProcEmi","http://www.portalfiscal.inf.br/cte procEmi","TProcEmiCTe",false],["VerProc","http://www.portalfiscal.inf.br/cte verProc","string",false],["CMunEnv","http://www.portalfiscal.inf.br/cte cMunEnv","TCodMunIBGE",false],["XMunEnv","http://www.portalfiscal.inf.br/cte xMunEnv","string",false],["UFEnv","http://www.portalfiscal.inf.br/cte UFEnv","TUF",false],["Modal","http://www.portalfiscal.inf.br/cte modal","TModTranspSimp",false],["TpServ","http://www.portalfiscal.inf.br/cte tpServ","string",false],["UFIni","http://www.portalfiscal.inf.br/cte UFIni","TUF",false],["UFFim","http://www.portalfiscal.inf.br/cte UFFim","TUF",false],["Retira","http://www.portalfiscal.inf.br/cte retira","string",false],["XDetRetira","http://www.portalfiscal.inf.br/cte xDetRetira,omitempty","string",false],["DhCont","http://www.portalfiscal.inf.br/cte dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/cte xJust,omitempty","string",false],["GCompraGov","http://www.portalfiscal.inf.br/cte gCompraGov,omitempty","TCompraGovReduzido",false],["TpPagAnt","http://www.portalfiscal.inf.br/cte tpPagAnt,omitempty","TPagAnt",false],["GPagAntecipado","http://www.portalfiscal.inf.br/cte gPagAntecipado,omitempty","TCTeSimpInfCTeIdeGPagAntecipado",false],["GMultaJuros","http://www.portalfiscal.inf.br/cte gMultaJuros,omitempty","TCTeSimpInfCTeIdeGMultaJuros",false]],"TCTeSimpInfCTeIdeGMultaJuros":[["ChCTeRef","http://www.portalfiscal.inf.br/cte chCTeRef","TChDFe",false]],"TCTeSimpInfCTeIdeGPagAntecipado":[["ChDFePagAnt","http://www.portalfiscal.inf.br/cte chDFePagAnt,omitempty","TChDFe",true]],"TCTeSimpInfCTeImp":[["ICMS","http://www.portalfiscal.inf.br/cte ICMS","TImp",false],["VTotTrib","http://www.portalfiscal.inf.br/cte vTotTrib,omitempty","TDec1302",false],["InfAdFisco","http://www.portalfiscal.inf.br/cte infAdFisco,omitempty","string",false],["ICMSUFFim","http://www.portalfiscal.inf.br/cte ICMSUFFim,omitempty","TCTeSimpInfCTeImpICMSUFFim",false]],"TCTeSimpInfCTeImpICMSUFFim":[["VBCUFFim","http://www.portalfiscal.inf.br/cte vBCUFFim","TDec1302",false],["PFCPUFFim","http://www.portalfiscal.inf.br/cte pFCPUFFim","TDec0302",false],["PICMSUFFim","http://www.portalfiscal.inf.br/cte pICMSUFFim","TDec0302",false],["PICMSInter","http://www.portalfiscal.inf.br/cte pICMSInter","TDec0302",false],["VFCPUFFim","http://www.portalfiscal.inf.br/cte vFCPUFFim","TDec1302",false],["VICMSUFFim","http://www.portalfiscal.inf.br/cte vICMSUFFim","TDec1302",false],["VICMSUFIni","http://www.portalfiscal.inf.br/cte vICMSUFIni","TDec1302",false]],"TCTeSimpInfCTeInfCTeSub":[["ChCTe","http://www.portalfiscal.inf.br/cte chCte","TChDFe",false],["IndAlteraToma","http://www.portalfiscal.inf.br/cte indAlteraToma,omitempty","string",false]],"TCTeSimpInfCTeInfCarga":[["VCarga","http://www.portalfiscal.inf.br/cte vCarga","TDec1302",false],["ProPred","http://www.portalfiscal.inf.br/cte proPred","string",false],["XOutCat","http://www.portalfiscal.inf.br/cte xOutCat,omitempty","string",false],["InfQ","http://www.portalfiscal.inf.br/cte infQ,omitempty","TCTeSimpInfCTeInfCargaInfQ",true],["VCargaAverb","http://www.portalfiscal.inf.br/cte vCargaAverb,omitempty","TDec1302Opc",false]],"TCTeSimpInfCTeInfCargaInfQ":[["CUnid","http://www.portalfiscal.inf.br/cte cUnid","string",false],["TpMed","http://www.portalfiscal.inf.br/cte tpMed","string",false],["QCarga","http://www.portalfiscal.inf.br/cte qCarga","TDec1104",false]],"TCTeSimpInfCTeInfModal":[["VersaoModal","versaoModal,attr","string",false],["Any",",any","RawElement",true]],"TCTeSimpInfCTeInfPAA":[["CNPJPAA","http://www.portalfiscal.inf.br/cte CNPJPAA","TCNPJ",false],["PAASignature","http://www.portalfiscal.inf.br/cte PAASignature","TCTeSimpInfCTeInfPAAPAASignature",false]],"TCTeSimpInfCTeInfPAAPAASignature":[["SignatureValue","http://www.portalfiscal.inf.br/cte SignatureValue","Base64Binary",false],["RSAKeyValue","http://www.portalfiscal.inf.br/cte RSAKeyValue","TRSAKeyValueType",false]],"TCTeSimpInfCTeInfSolicNFF":[["XSolic","http://www.portalfiscal.inf.br/cte xSolic","string",false]],"TCTeSimpInfCTePgtoVinc":[["Pgto","http://www.portalfiscal.inf.br/cte pgto,omitempty","TPagamentoRTC",true]],"TCTeSimpInfCTeSupl":[["QRCodCTe","http://www.portalfiscal.inf.br/cte qrCodCTe","string",false]],"TCTeSimpInfCTeToma":[["Toma","http://www.portalfiscal.inf.br/cte toma","string",false],["IndIEToma","http://www.portalfiscal.inf.br/cte indIEToma","string",false],["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["ISUF","http://www.portalfiscal.inf.br/cte ISUF,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["EnderToma","http://www.portalfiscal.inf.br/cte enderToma","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","TEmail",false]],"TCTeSimpInfCTeTotal":[["VTPrest","http://www.portalfiscal.inf.br/cte vTPrest","TDec1302",false],["VTPrestLiq","http://www.portalfiscal.inf.br/cte vTPrestLiq,omitempty","TDec1302",false],["VTRec","http://www.portalfiscal.inf.br/cte vTRec","TDec1302",false],["IBSCBSTot","http://www.portalfiscal.inf.br/cte IBSCBSTot,omitempty","TIBSCBSTot",false],["VTotDFe","http://www.portalfiscal.inf.br/cte vTotDFe,omitempty","TDec1302",false]],"TCompraGov":[["TpEnteGov","http://www.portalfiscal.inf.br/cte tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/cte pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/cte tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/cte refDFeAnt,omitempty","TChDFeRTC",true]],"TCompraGovReduzido":[["TpEnteGov","http://www.portalfiscal.inf.br/cte tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/cte pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/cte tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/cte refDFeAnt,omitempty","TChDFeRTC",true]],"TCredPres":[["PCredPres","http://www.portalfiscal.inf.br/cte pCredPres","TDec030204RTC",false],["VCredPres","http://www.portalfiscal.inf.br/cte vCredPres,omitempty","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/cte vCredPresCondSus,omitempty","TDec1302RTC",false]],"TCredPresIBSZFM":[["CompetApur","http://www.portalfiscal.inf.br/cte competApur","TCompetApur",false],["TpCredPresIBSZFM","http://www.portalfiscal.inf.br/cte tpCredPresIBSZFM","TTpCredPresIBSZFM",false],["VCredPresIBSZFM","http://www.portalfiscal.inf.br/cte vCredPresIBSZFM","TDec1302RTC",false]],"TCredPresOper":[["VBCCredPres","http://www.portalfiscal.inf.br/cte vBCCredPres","TDec1302RTC",false],["CCredPres","http://www.portalfiscal.inf.br/cte cCredPres","TcCredPres",false],["GIBSCredPres","http://www.portalfiscal.inf.br/cte gIBSCredPres,omitempty","TCredPres",false],["GCBSCredPres","http://www.portalfiscal.inf.br/cte gCBSCredPres,omitempty","TCredPres",false]],"TDevTrib":[["PDevTrib","http://www.portalfiscal.inf.br/cte pDevTrib,omitempty","TDec030204RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/cte vDevTrib","TDec1302RTC",false]],"TDif":[["PDif","http://www.portalfiscal.inf.br/cte pDif","TDec030204RTC",false],["VDif","http://www.portalfiscal.inf.br/cte vDif","TDec1302RTC",false]],"TEndOrg":[["XLgr","http://www.portalfiscal.inf.br/cte xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/cte nro","string",false],["XCpl","http://www.portalfiscal.inf.br/cte xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/cte xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/cte cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/cte xMun","string",false],["CEP","http://www.portalfiscal.inf.br/cte CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/cte UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/cte cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/cte xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false]],"TEndReEnt":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XLgr","http://www.portalfiscal.inf.br/cte xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/cte nro","string",false],["XCpl","http://www.portalfiscal.inf.br/cte xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/cte xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/cte cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/cte xMun","string",false],["UF","http://www.portalfiscal.inf.br/cte UF","TUF",false]],"TEndeEmi":[["XLgr","http://www.portalfiscal.inf.br/cte xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/cte nro","string",false],["XCpl","http://www.portalfiscal.inf.br/cte xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/cte xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/cte cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/cte xMun","string",false],["CEP","http://www.portalfiscal.inf.br/cte CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/cte UF","TUFSemEX",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/cte xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/cte nro","string",false],["XCpl","http://www.portalfiscal.inf.br/cte xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/cte xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/cte cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/cte xMun","string",false],["CEP","http://www.portalfiscal.inf.br/cte CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/cte UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/cte cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/cte xPais,omitempty","string",false]],"TEndernac":[["XLgr","http://www.portalfiscal.inf.br/cte xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/cte nro","string",false],["XCpl","http://www.portalfiscal.inf.br/cte xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/cte xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/cte cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/cte xMun","string",false],["CEP","http://www.portalfiscal.inf.br/cte CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/cte UF","TUF",false]],"TEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/cte vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/cte vCBSEstCred","TDec1302RTC",false]],"TGTVe":[["Versao","versao,attr","string",false],["InfCTe","http://www.portalfiscal.inf.br/cte infCte","TGTVeInfCTe",false],["InfCTeSupl","http://www.portalfiscal.inf.br/cte infCTeSupl,omitempty","TGTVeInfCTeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TGTVeInfCTe":[["Versao","versao,attr","string",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/cte ide","TGTVeInfCTeIde",false],["Compl","http://www.portalfiscal.inf.br/cte compl,omitempty","TGTVeInfCTeCompl",false],["Emit","http://www.portalfiscal.inf.br/cte emit","TGTVeInfCTeEmit",false],["Rem","http://www.portalfiscal.inf.br/cte rem","TGTVeInfCTeRem",false],["Dest","http://www.portalfiscal.inf.br/cte dest","TGTVeInfCTeDest",false],["Origem","http://www.portalfiscal.inf.br/cte origem,omitempty","TEndeEmi",false],["Destino","http://www.portalfiscal.inf.br/cte destino,omitempty","TEndeEmi",false],["DetGTV","http://www.portalfiscal.inf.br/cte detGTV","TGTVeInfCTeDetGTV",false],["AutXML","http://www.portalfiscal.inf.br/cte autXML,omitempty","TGTVeInfCTeAutXML",true],["InfRespTec","http://www.portalfiscal.inf.br/cte infRespTec,omitempty","TRespTec",false]],"TGTVeInfCTeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false]],"TGTVeInfCTeCompl":[["XCaracAd","http://www.portalfiscal.inf.br/cte xCaracAd,omitempty","string",false],["XCaracSer","http://www.portalfiscal.inf.br/cte xCaracSer,omitempty","string",false],["XEmi","http://www.portalfiscal.inf.br/cte xEmi,omitempty","string",false],["XObs","http://www.portalfiscal.inf.br/cte xObs,omitempty","string",false],["ObsCont","http://www.portalfiscal.inf.br/cte ObsCont,omitempty","TGTVeInfCTeComplObsCont",true],["ObsFisco","http://www.portalfiscal.inf.br/cte ObsFisco,omitempty","TGTVeInfCTeComplObsFisco",true]],"TGTVeInfCTeComplObsCont":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/cte xTexto","string",false]],"TGTVeInfCTeComplObsFisco":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/cte xTexto","string",false]],"TGTVeInfCTeDest":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["ISUF","http://www.portalfiscal.inf.br/cte ISUF,omitempty","string",false],["EnderDest","http://www.portalfiscal.inf.br/cte enderDest","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","TEmail",false]],"TGTVeInfCTeDetGTV":[["InfEspecie","http://www.portalfiscal.inf.br/cte infEspecie,omitempty","TGTVeInfCTeDetGTVInfEspecie",true],["QCarga","http://www.portalfiscal.inf.br/cte qCarga","TDec1104",false],["InfVeiculo","http://www.portalfiscal.inf.br/cte infVeiculo,omitempty","TGTVeInfCTeDetGTVInfVeiculo",true]],"TGTVeInfCTeDetGTVInfEspecie":[["TpEspecie","http://www.portalfiscal.inf.br/cte tpEspecie","string",false],["VEspecie","http://www.portalfiscal.inf.br/cte vEspecie","TDec1302",false],["TpNumerario","http://www.portalfiscal.inf.br/cte tpNumerario","string",false],["XMoedaEstr","http://www.portalfiscal.inf.br/cte xMoedaEstr,omitempty","string",false]],"TGTVeInfCTeDetGTVInfVeiculo":[["Placa","http://www.portalfiscal.inf.br/cte placa","TPlaca",false],["UF","http://www.portalfiscal.inf.br/cte UF,omitempty","TUF",false],["RNTRC","http://www.portalfiscal.inf.br/cte RNTRC,omitempty","string",false]],"TGTVeInfCTeEmit":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ","TCNPJ",false],["IE","http://www.portalfiscal.inf.br/cte IE","string",false],["IEST","http://www.portalfiscal.inf.br/cte IEST,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XFant","http://www.portalfiscal.inf.br/cte xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/cte enderEmit","TEndeEmi",false],["ISUFEmit","http://www.portalfiscal.inf.br/cte ISUFEmit,omitempty","string",false]],"TGTVeInfCTeIde":[["CUF","http://www.portalfiscal.inf.br/cte cUF","TCodUFIBGE",false],["CCT","http://www.portalfiscal.inf.br/cte cCT","string",false],["CFOP","http://www.portalfiscal.inf.br/cte CFOP","TCFOP",false],["NatOp","http://www.portalfiscal.inf.br/cte natOp","string",false],["Mod","http://www.portalfiscal.inf.br/cte mod","TModGTVe",false],["Serie","http://www.portalfiscal.inf.br/cte serie","string",false],["NCT","http://www.portalfiscal.inf.br/cte nCT","TNF",false],["DhEmi","http://www.portalfiscal.inf.br/cte dhEmi","string",false],["TpImp","http://www.portalfiscal.inf.br/cte tpImp","string",false],["TpEmis","http://www.portalfiscal.inf.br/cte tpEmis","string",false],["CDV","http://www.portalfiscal.inf.br/cte cDV","string",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["TpCTe","http://www.portalfiscal.inf.br/cte tpCTe","string",false],["VerProc","http://www.portalfiscal.inf.br/cte verProc","string",false],["CMunEnv","http://www.portalfiscal.inf.br/cte cMunEnv","TCodMunIBGE",false],["XMunEnv","http://www.portalfiscal.inf.br/cte xMunEnv","string",false],["UFEnv","http://www.portalfiscal.inf.br/cte UFEnv","TUF",false],["Modal","http://www.portalfiscal.inf.br/cte modal","string",false],["TpServ","http://www.portalfiscal.inf.br/cte tpServ","string",false],["IndIEToma","http://www.portalfiscal.inf.br/cte indIEToma","string",false],["DhSaidaOrig","http://www.portalfiscal.inf.br/cte dhSaidaOrig","string",false],["DhChegadaDest","http://www.portalfiscal.inf.br/cte dhChegadaDest","string",false],["Toma","http://www.portalfiscal.inf.br/cte toma,omitempty","TGTVeInfCTeIdeToma",false],["TomaTerceiro","http://www.portalfiscal.inf.br/cte tomaTerceiro,omitempty","TGTVeInfCTeIdeTomaTerceiro",false],["DhCont","http://www.portalfiscal.inf.br/cte dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/cte xJust,omitempty","string",false]],"TGTVeInfCTeIdeToma":[["Toma","http://www.portalfiscal.inf.br/cte toma","string",false]],"TGTVeInfCTeIdeTomaTerceiro":[["Toma","http://www.portalfiscal.inf.br/cte toma","string",false],["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XFant","http://www.portalfiscal.inf.br/cte xFant,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["EnderToma","http://www.portalfiscal.inf.br/cte enderToma","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","TEmail",false]],"TGTVeInfCTeRem":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XFant","http://www.portalfiscal.inf.br/cte xFant,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["EnderReme","http://www.portalfiscal.inf.br/cte enderReme","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","string",false]],"TGTVeInfCTeSupl":[["QRCodCTe","http://www.portalfiscal.inf.br/cte qrCodCTe","string",false]],"TIBSCBSMonoTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/cte vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/cte gIBS,omitempty","TIBSCBSMonoTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/cte gCBS,omitempty","TIBSCBSMonoTotGCBS",false],["GMono","http://www.portalfiscal.inf.br/cte gMono,omitempty","TIBSCBSMonoTotGMono",false],["GEstornoCred","http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty","TIBSCBSMonoTotGEstornoCred",false]],"TIBSCBSMonoTotGCBS":[["VDif","http://www.portalfiscal.inf.br/cte vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/cte vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/cte vCBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/cte vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/cte vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/cte vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/cte vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/cte gIBSUF","TIBSCBSMonoTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/cte gIBSMun","TIBSCBSMonoTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/cte vIBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/cte vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/cte vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/cte vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/cte vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/cte vIBSMun","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/cte vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/cte vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/cte vIBSUF","TDec1302RTC",false]],"TIBSCBSMonoTotGMono":[["VIBSMono","http://www.portalfiscal.inf.br/cte vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/cte vCBSMono","TDec1302RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/cte vIBSMonoReten","TDec1302RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/cte vCBSMonoReten","TDec1302RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/cte vIBSMonoRet","TDec1302RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/cte vCBSMonoRet","TDec1302RTC",false]],"TIBSCBSTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/cte vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/cte gIBS","TIBSCBSTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/cte gCBS","TIBSCBSTotGCBS",false],["GTribSN","http://www.portalfiscal.inf.br/cte gTribSN,omitempty","TIBSCBSTotGTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty","TIBSCBSTotGEstornoCred",false]],"TIBSCBSTotGCBS":[["VDif","http://www.portalfiscal.inf.br/cte vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/cte vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/cte vCBS","TDec1302RTC",false]],"TIBSCBSTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/cte vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/cte vCBSEstCred","TDec1302RTC",false]],"TIBSCBSTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/cte gIBSUF","TIBSCBSTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/cte gIBSMun","TIBSCBSTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/cte vIBS","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/cte vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/cte vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/cte vIBSMun","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/cte vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/cte vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/cte vIBSUF","TDec1302RTC",false]],"TIBSCBSTotGTribSN":[["VIBSSN","http://www.portalfiscal.inf.br/cte vIBSSN","TDec1302RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/cte vCBSSN","TDec1302RTC",false]],"TIS":[["CSTIS","http://www.portalfiscal.inf.br/cte CSTIS","TCST",false],["CClassTribIS","http://www.portalfiscal.inf.br/cte cClassTribIS","TcClassTrib",false],["VBCIS","http://www.portalfiscal.inf.br/cte vBCIS,omitempty","TDec1302RTC",false],["PIS","http://www.portalfiscal.inf.br/cte pIS,omitempty","TDec030204RTC",false],["AdRemIS","http://www.portalfiscal.inf.br/cte adRemIS,omitempty","TDec030204RTC",false],["UTrib","http://www.portalfiscal.inf.br/cte uTrib,omitempty","string",false],["QTrib","http://www.portalfiscal.inf.br/cte qTrib,omitempty","TDec1104OpRTC",false],["VIS","http://www.portalfiscal.inf.br/cte vIS,omitempty","TDec1302RTC",false]],"TISTot":[["VIS","http://www.portalfiscal.inf.br/cte vIS","TDec1302RTC",false]],"TImp":[["ICMS00","http://www.portalfiscal.inf.br/cte ICMS00,omitempty","TImpICMS00",false],["ICMS20","http://www.portalfiscal.inf.br/cte ICMS20,omitempty","TImpICMS20",false],["ICMS45","http://www.portalfiscal.inf.br/cte ICMS45,omitempty","TImpICMS45",false],["ICMS60","http://www.portalfiscal.inf.br/cte ICMS60,omitempty","TImpICMS60",false],["ICMS90","http://www.portalfiscal.inf.br/cte ICMS90,omitempty","TImpICMS90",false],["ICMSOutraUF","http://www.portalfiscal.inf.br/cte ICMSOutraUF,omitempty","TImpICMSOutraUF",false],["ICMSSN","http://www.portalfiscal.inf.br/cte ICMSSN,omitempty","TImpICMSSN",false],["GICMSPrevistoPagtoAntecip","http://www.portalfiscal.inf.br/cte gICMSPrevistoPagtoAntecip,omitempty","TImpGICMSPrevistoPagtoAntecip",false]],"TImpGICMSPrevistoPagtoAntecip":[["VICMSPrevisto","http://www.portalfiscal.inf.br/cte vICMSPrevisto","TDec1302",false]],"TImpICMS00":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["VBC","http://www.portalfiscal.inf.br/cte vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/cte pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/cte vICMS","TDec1302",false]],"TImpICMS20":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["PRedBC","http://www.portalfiscal.inf.br/cte pRedBC","TDec0302Opc",false],["VBC","http://www.portalfiscal.inf.br/cte vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/cte pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/cte vICMS","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/cte cBenef,omitempty","string",false]],"TImpICMS45":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["VICMSDeson","http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/cte cBenef,omitempty","string",false]],"TImpICMS60":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["VBCSTRet","http://www.portalfiscal.inf.br/cte vBCSTRet","TDec1302",false],["VICMSSTRet","http://www.portalfiscal.inf.br/cte vICMSSTRet","TDec1302",false],["PICMSSTRet","http://www.portalfiscal.inf.br/cte pICMSSTRet","TDec0302",false],["VCred","http://www.portalfiscal.inf.br/cte vCred,omitempty","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/cte cBenef,omitempty","string",false]],"TImpICMS90":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["PRedBC","http://www.portalfiscal.inf.br/cte pRedBC,omitempty","TDec0302Opc",false],["VBC","http://www.portalfiscal.inf.br/cte vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/cte pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/cte vICMS","TDec1302",false],["VCred","http://www.portalfiscal.inf.br/cte vCred,omitempty","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/cte cBenef,omitempty","string",false]],"TImpICMSOutraUF":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["PRedBCOutraUF","http://www.portalfiscal.inf.br/cte pRedBCOutraUF,omitempty","TDec0302Opc",false],["VBCOutraUF","http://www.portalfiscal.inf.br/cte vBCOutraUF","TDec1302",false],["PICMSOutraUF","http://www.portalfiscal.inf.br/cte pICMSOutraUF","TDec0302",false],["VICMSOutraUF","http://www.portalfiscal.inf.br/cte vICMSOutraUF","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/cte cBenef,omitempty","string",false]],"TImpICMSSN":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["IndSN","http://www.portalfiscal.inf.br/cte indSN","string",false]],"TImpOS":[["ICMS00","http://www.portalfiscal.inf.br/cte ICMS00,omitempty","TImpOSICMS00",false],["ICMS20","http://www.portalfiscal.inf.br/cte ICMS20,omitempty","TImpOSICMS20",false],["ICMS45","http://www.portalfiscal.inf.br/cte ICMS45,omitempty","TImpOSICMS45",false],["ICMS90","http://www.portalfiscal.inf.br/cte ICMS90,omitempty","TImpOSICMS90",false],["ICMSOutraUF","http://www.portalfiscal.inf.br/cte ICMSOutraUF,omitempty","TImpOSICMSOutraUF",false],["ICMSSN","http://www.portalfiscal.inf.br/cte ICMSSN,omitempty","TImpOSICMSSN",false],["GICMSPrevistoPagtoAntecip","http://www.portalfiscal.inf.br/cte gICMSPrevistoPagtoAntecip,omitempty","TImpOSGICMSPrevistoPagtoAntecip",false]],"TImpOSGICMSPrevistoPagtoAntecip":[["VICMSPrevisto","http://www.portalfiscal.inf.br/cte vICMSPrevisto","TDec1302",false]],"TImpOSICMS00":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["VBC","http://www.portalfiscal.inf.br/cte vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/cte pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/cte vICMS","TDec1302",false]],"TImpOSICMS20":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["PRedBC","http://www.portalfiscal.inf.br/cte pRedBC","TDec0302Opc",false],["VBC","http://www.portalfiscal.inf.br/cte vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/cte pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/cte vICMS","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/cte cBenef,omitempty","string",false]],"TImpOSICMS45":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["VICMSDeson","http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/cte cBenef,omitempty","string",false]],"TImpOSICMS90":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["PRedBC","http://www.portalfiscal.inf.br/cte pRedBC,omitempty","TDec0302Opc",false],["VBC","http://www.portalfiscal.inf.br/cte vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/cte pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/cte vICMS","TDec1302",false],["VCred","http://www.portalfiscal.inf.br/cte vCred,omitempty","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/cte cBenef,omitempty","string",false]],"TImpOSICMSOutraUF":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["PRedBCOutraUF","http://www.portalfiscal.inf.br/cte pRedBCOutraUF,omitempty","TDec0302Opc",false],["VBCOutraUF","http://www.portalfiscal.inf.br/cte vBCOutraUF","TDec1302",false],["PICMSOutraUF","http://www.portalfiscal.inf.br/cte pICMSOutraUF","TDec0302",false],["VICMSOutraUF","http://www.portalfiscal.inf.br/cte vICMSOutraUF","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/cte cBenef,omitempty","string",false]],"TImpOSICMSSN":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["IndSN","http://www.portalfiscal.inf.br/cte indSN","string",false]],"TLocal":[["CMun","http://www.portalfiscal.inf.br/cte cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/cte xMun","string",false],["UF","http://www.portalfiscal.inf.br/cte UF","TUF",false]],"TMonofasia":[["GMonoPadrao","http://www.portalfiscal.inf.br/cte gMonoPadrao,omitempty","TMonofasiaGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/cte gMonoReten,omitempty","TMonofasiaGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/cte gMonoRet,omitempty","TMonofasiaGMonoRet",false],["GMonoDif","http://www.portalfiscal.inf.br/cte gMonoDif,omitempty","TMonofasiaGMonoDif",false],["VTotIBSMonoItem","http://www.portalfiscal.inf.br/cte vTotIBSMonoItem","TDec1302RTC",false],["VTotCBSMonoItem","http://www.portalfiscal.inf.br/cte vTotCBSMonoItem","TDec1302RTC",false]],"TMonofasiaGMonoDif":[["PDifIBS","http://www.portalfiscal.inf.br/cte pDifIBS","TDec030204RTC",false],["VIBSMonoDif","http://www.portalfiscal.inf.br/cte vIBSMonoDif","TDec1302RTC",false],["PDifCBS","http://www.portalfiscal.inf.br/cte pDifCBS","TDec030204RTC",false],["VCBSMonoDif","http://www.portalfiscal.inf.br/cte vCBSMonoDif","TDec1302RTC",false]],"TMonofasiaGMonoPadrao":[["QBCMono","http://www.portalfiscal.inf.br/cte qBCMono","TDec1104RTC",false],["AdRemIBS","http://www.portalfiscal.inf.br/cte adRemIBS","TDec030204RTC",false],["AdRemCBS","http://www.portalfiscal.inf.br/cte adRemCBS","TDec030204RTC",false],["VIBSMono","http://www.portalfiscal.inf.br/cte vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/cte vCBSMono","TDec1302RTC",false]],"TMonofasiaGMonoRet":[["QBCMonoRet","http://www.portalfiscal.inf.br/cte qBCMonoRet","TDec1104RTC",false],["AdRemIBSRet","http://www.portalfiscal.inf.br/cte adRemIBSRet","TDec030204RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/cte vIBSMonoRet","TDec1302RTC",false],["AdRemCBSRet","http://www.portalfiscal.inf.br/cte adRemCBSRet","TDec030204RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/cte vCBSMonoRet","TDec1302RTC",false]],"TMonofasiaGMonoReten":[["QBCMonoReten","http://www.portalfiscal.inf.br/cte qBCMonoReten","TDec1104RTC",false],["AdRemIBSReten","http://www.portalfiscal.inf.br/cte adRemIBSReten","TDec030204RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/cte vIBSMonoReten","TDec1302RTC",false],["AdRemCBSReten","http://www.portalfiscal.inf.br/cte adRemCBSReten","TDec030204RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/cte vCBSMonoReten","TDec1302RTC",false]],"TPagRef":[["RefDFe","http://www.portalfiscal.inf.br/cte refDFe,omitempty","TChDFeRTC",true]],"TPagamentoRTC":[["NPag","nPag,attr","string",false],["IDTransacao","idTransacao,attr","string",false],["TpMeioPgto","http://www.portalfiscal.inf.br/cte tpMeioPgto","string",false],["CNPJReceb","http://www.portalfiscal.inf.br/cte CNPJReceb","TCNPJRTC",false],["CNPJBasePSP","http://www.portalfiscal.inf.br/cte CNPJBasePSP","TCNPJBaseRTC",false]],"TProtCTe":[["Versao","versao,attr","string",false],["InfProt","http://www.portalfiscal.inf.br/cte infProt","TProtCTeInfProt",false],["InfFisco","http://www.portalfiscal.inf.br/cte infFisco,omitempty","TProtCTeInfFisco",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtCTeInfFisco":[["CMsg","http://www.portalfiscal.inf.br/cte cMsg","TStat",false],["XMsg","http://www.portalfiscal.inf.br/cte xMsg","TMotivo",false]],"TProtCTeInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/cte verAplic","TVerAplic",false],["ChCTe","http://www.portalfiscal.inf.br/cte chCTe","TChDFe",false],["DhRecbto","http://www.portalfiscal.inf.br/cte dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/cte nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/cte digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/cte cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/cte xMotivo","TMotivo",false]],"TProtCTeOS":[["Versao","versao,attr","string",false],["InfProt","http://www.portalfiscal.inf.br/cte infProt","TProtCTeOSInfProt",false],["InfFisco","http://www.portalfiscal.inf.br/cte infFisco,omitempty","TProtCTeOSInfFisco",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtCTeOSInfFisco":[["CMsg","http://www.portalfiscal.inf.br/cte cMsg","TStat",false],["XMsg","http://www.portalfiscal.inf.br/cte xMsg","TMotivo",false]],"TProtCTeOSInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/cte verAplic","TVerAplic",false],["ChCTe","http://www.portalfiscal.inf.br/cte chCTe","TChDFe",false],["DhRecbto","http://www.portalfiscal.inf.br/cte dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/cte nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/cte digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/cte cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/cte xMotivo","TMotivo",false]],"TProtGTVe":[["Versao","versao,attr","string",false],["InfProt","http://www.portalfiscal.inf.br/cte infProt","TProtGTVeInfProt",false],["InfFisco","http://www.portalfiscal.inf.br/cte infFisco,omitempty","TProtGTVeInfFisco",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtGTVeInfFisco":[["CMsg","http://www.portalfiscal.inf.br/cte cMsg","TStat",false],["XMsg","http://www.portalfiscal.inf.br/cte xMsg","TMotivo",false]],"TProtGTVeInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/cte verAplic","TVerAplic",false],["ChCTe","http://www.portalfiscal.inf.br/cte chCTe","TChDFe",false],["DhRecbto","http://www.portalfiscal.inf.br/cte dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/cte nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/cte digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/cte cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/cte xMotivo","TMotivo",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/cte Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/cte Exponent","Base64Binary",false]],"TRed":[["PRedAliq","http://www.portalfiscal.inf.br/cte pRedAliq","TDec030204RTC",false],["PAliqEfet","http://www.portalfiscal.inf.br/cte pAliqEfet","TDec030204RTC",false]],"TRespTec":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ","TCNPJ",false],["XContato","http://www.portalfiscal.inf.br/cte xContato","string",false],["Email","http://www.portalfiscal.inf.br/cte email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/cte fone","string",false],["IDCSRT","http://www.portalfiscal.inf.br/cte idCSRT,omitempty","string",false],["HashCSRT","http://www.portalfiscal.inf.br/cte hashCSRT,omitempty","string",false]],"TRetCTe":[["Versao","versao,attr","TVerCTe",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/cte cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/cte verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/cte cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/cte xMotivo","TMotivo",false],["ProtCTe","http://www.portalfiscal.inf.br/cte protCTe,omitempty","TProtCTe",false]],"TRetCTeOS":[["Versao","versao,attr","TVerCTe",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/cte cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/cte verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/cte cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/cte xMotivo","TMotivo",false],["ProtCTe","http://www.portalfiscal.inf.br/cte protCTe,omitempty","TProtCTeOS",false]],"TRetCTeSimp":[["Versao","versao,attr","TVerCTe",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/cte cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/cte verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/cte cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/cte xMotivo","TMotivo",false],["ProtCTe","http://www.portalfiscal.inf.br/cte protCTe,omitempty","TProtCTe",false]],"TRetGTVe":[["Versao","versao,attr","TVerCTe",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/cte cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/cte verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/cte cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/cte xMotivo","TMotivo",false],["ProtCTe","http://www.portalfiscal.inf.br/cte protCTe,omitempty","TProtGTVe",false]],"TTotalSN":[["VRBSNTot","http://www.portalfiscal.inf.br/cte vRBSNTot","TDec1302RTC",false],["VIBSSNTot","http://www.portalfiscal.inf.br/cte vIBSSNTot,omitempty","TDec1302RTC",false],["VIBSSNtotPendSusp","http://www.portalfiscal.inf.br/cte vIBSSNtotPendSusp,omitempty","TDec1302RTC",false],["VCBSSNTot","http://www.portalfiscal.inf.br/cte vCBSSNTot,omitempty","TDec1302RTC",false],["VCBSSNtotPendSusp","http://www.portalfiscal.inf.br/cte vCBSSNtotPendSusp,omitempty","TDec1302RTC",false]],"TTransfCred":[["VIBS","http://www.portalfiscal.inf.br/cte vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/cte vCBS","TDec1302RTC",false]],"TTribBPe":[["CST","http://www.portalfiscal.inf.br/cte CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/cte cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/cte indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/cte gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty","TEstornoCred",false]],"TTribCTe":[["CST","http://www.portalfiscal.inf.br/cte CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/cte cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/cte indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/cte gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty","TEstornoCred",false]],"TTribCompraGov":[["PAliqIBSUF","http://www.portalfiscal.inf.br/cte pAliqIBSUF","TDec030204RTC",false],["VTribIBSUF","http://www.portalfiscal.inf.br/cte vTribIBSUF","TDec1302RTC",false],["PAliqIBSMun","http://www.portalfiscal.inf.br/cte pAliqIBSMun","TDec030204RTC",false],["VTribIBSMun","http://www.portalfiscal.inf.br/cte vTribIBSMun","TDec1302RTC",false],["PAliqCBS","http://www.portalfiscal.inf.br/cte pAliqCBS","TDec030204RTC",false],["VTribCBS","http://www.portalfiscal.inf.br/cte vTribCBS","TDec1302RTC",false]],"TTribItemSN":[["NItem","nItem,attr","string",false],["VRBSNItem","http://www.portalfiscal.inf.br/cte vRBSNItem","TDec1302RTC",false],["TpRBSN","http://www.portalfiscal.inf.br/cte tpRBSN","TRBSN",false],["PIBSSN","http://www.portalfiscal.inf.br/cte pIBSSN,omitempty","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/cte vIBSSN,omitempty","TDec1302RTC",false],["PCBSSN","http://www.portalfiscal.inf.br/cte pCBSSN,omitempty","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/cte vCBSSN,omitempty","TDec1302RTC",false],["VIBSPendSusp","http://www.portalfiscal.inf.br/cte vIBSPendSusp,omitempty","TDec1302RTC",false],["VCBSPendSusp","http://www.portalfiscal.inf.br/cte vCBSPendSusp,omitempty","TDec1302RTC",false]],"TTribNF3e":[["CST","http://www.portalfiscal.inf.br/cte CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/cte cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/cte indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFAg":[["CST","http://www.portalfiscal.inf.br/cte CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/cte cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/cte indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/cte gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFCe":[["CST","http://www.portalfiscal.inf.br/cte CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/cte cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/cte indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/cte gIBSCBSMono,omitempty","TMonofasia",false]],"TTribNFCom":[["CST","http://www.portalfiscal.inf.br/cte CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/cte cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/cte indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/cte gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFGas":[["CST","http://www.portalfiscal.inf.br/cte CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/cte cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/cte indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFe":[["CST","http://www.portalfiscal.inf.br/cte CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/cte cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/cte indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/cte gIBSCBSMono,omitempty","TMonofasia",false],["GTransfCred","http://www.portalfiscal.inf.br/cte gTransfCred,omitempty","TTransfCred",false],["GAjusteCompet","http://www.portalfiscal.inf.br/cte gAjusteCompet,omitempty","TAjusteCompet",false],["GEstornoCred","http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty","TEstornoCred",false],["GCredPresOper","http://www.portalfiscal.inf.br/cte gCredPresOper,omitempty","TCredPresOper",false],["GCredPresIBSZFM","http://www.portalfiscal.inf.br/cte gCredPresIBSZFM,omitempty","TCredPresIBSZFM",false]],"TTribRegular":[["CSTReg","http://www.portalfiscal.inf.br/cte CSTReg","TCST",false],["CClassTribReg","http://www.portalfiscal.inf.br/cte cClassTribReg","TcClassTrib",false],["PAliqEfetRegIBSUF","http://www.portalfiscal.inf.br/cte pAliqEfetRegIBSUF","TDec030204RTC",false],["VTribRegIBSUF","http://www.portalfiscal.inf.br/cte vTribRegIBSUF","TDec1302RTC",false],["PAliqEfetRegIBSMun","http://www.portalfiscal.inf.br/cte pAliqEfetRegIBSMun","TDec030204RTC",false],["VTribRegIBSMun","http://www.portalfiscal.inf.br/cte vTribRegIBSMun","TDec1302RTC",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/cte pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/cte vTribRegCBS","TDec1302RTC",false]],"TTribSN":[["GIBSSN","http://www.portalfiscal.inf.br/cte gIBSSN,omitempty","TTribSNGIBSSN",false],["GCBSSN","http://www.portalfiscal.inf.br/cte gCBSSN,omitempty","TTribSNGCBSSN",false]],"TTribSNGCBSSN":[["PCBSSN","http://www.portalfiscal.inf.br/cte pCBSSN","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/cte vCBSSN","TDec1302RTC",false]],"TTribSNGIBSSN":[["PIBSSN","http://www.portalfiscal.inf.br/cte pIBSSN","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/cte vIBSSN","TDec1302RTC",false]],"TUnidCarga":[["TpUnidCarga","http://www.portalfiscal.inf.br/cte tpUnidCarga","TtipoUnidCarga",false],["IDUnidCarga","http://www.portalfiscal.inf.br/cte idUnidCarga","TContainer",false],["LacUnidCarga","http://www.portalfiscal.inf.br/cte lacUnidCarga,omitempty","TUnidCargaLacUnidCarga",true],["QtdRat","http://www.portalfiscal.inf.br/cte qtdRat,omitempty","TDec03020303",false]],"TUnidCargaLacUnidCarga":[["NLacre","http://www.portalfiscal.inf.br/cte nLacre","string",false]],"TUnidadeTransp":[["TpUnidTransp","http://www.portalfiscal.inf.br/cte tpUnidTransp","TtipoUnidTransp",false],["IDUnidTransp","http://www.portalfiscal.inf.br/cte idUnidTransp","TContainer",false],["LacUnidTransp","http://www.portalfiscal.inf.br/cte lacUnidTransp,omitempty","TUnidadeTranspLacUnidTransp",true],["InfUnidCarga","http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty","TUnidCarga",true],["QtdRat","http://www.portalfiscal.inf.br/cte qtdRat,omitempty","TDec03020303",false]],"TUnidadeTranspLacUnidTransp":[["NLacre","http://www.portalfiscal.inf.br/cte nLacre","string",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]}"##;
