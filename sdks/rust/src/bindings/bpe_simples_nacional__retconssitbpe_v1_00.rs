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
pub struct TBPeInfBPeIdeGMultaJuros {
    pub ChBPeRef: TChDFe,
}
impl crate::XmlValue for TBPeInfBPeIdeGMultaJuros {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChBPeRef: crate::XmlValue::read_value(&_value["ChBPeRef"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChBPeRef".to_owned(), crate::XmlValue::write_value(&self.ChBPeRef));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeInfBPeIde {
    pub CUF: TCodUFIBGE,
    pub TpAmb: TAmb,
    pub Mod: TModBPe,
    pub Serie: std::string::String,
    pub NBP: TNF,
    pub CBP: std::string::String,
    pub CDV: std::string::String,
    pub Modal: std::string::String,
    pub DhEmi: TDateTimeUTC,
    pub TpEmis: std::string::String,
    pub VerProc: std::string::String,
    pub TpBPe: std::string::String,
    pub IndPres: TIndPres,
    pub UFIni: TUFSemEX,
    pub CMunIni: TCodMunIBGE,
    pub UFFim: TUF,
    pub CMunFim: TCodMunIBGE,
    pub DhCont: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub XJust: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GCompraGov: std::option::Option<std::boxed::Box<TCompraGovReduzido>>,
    pub GMultaJuros: std::option::Option<std::boxed::Box<TBPeInfBPeIdeGMultaJuros>>,
}
impl crate::XmlValue for TBPeInfBPeIde {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            Mod: crate::XmlValue::read_value(&_value["Mod"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NBP: crate::XmlValue::read_value(&_value["NBP"])?,
            CBP: crate::XmlValue::read_value(&_value["CBP"])?,
            CDV: crate::XmlValue::read_value(&_value["CDV"])?,
            Modal: crate::XmlValue::read_value(&_value["Modal"])?,
            DhEmi: crate::XmlValue::read_value(&_value["DhEmi"])?,
            TpEmis: crate::XmlValue::read_value(&_value["TpEmis"])?,
            VerProc: crate::XmlValue::read_value(&_value["VerProc"])?,
            TpBPe: crate::XmlValue::read_value(&_value["TpBPe"])?,
            IndPres: crate::XmlValue::read_value(&_value["IndPres"])?,
            UFIni: crate::XmlValue::read_value(&_value["UFIni"])?,
            CMunIni: crate::XmlValue::read_value(&_value["CMunIni"])?,
            UFFim: crate::XmlValue::read_value(&_value["UFFim"])?,
            CMunFim: crate::XmlValue::read_value(&_value["CMunFim"])?,
            DhCont: crate::XmlValue::read_value(&_value["DhCont"])?,
            XJust: crate::XmlValue::read_value(&_value["XJust"])?,
            GCompraGov: crate::XmlValue::read_value(&_value["GCompraGov"])?,
            GMultaJuros: crate::XmlValue::read_value(&_value["GMultaJuros"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CUF".to_owned(), crate::XmlValue::write_value(&self.CUF));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("Mod".to_owned(), crate::XmlValue::write_value(&self.Mod));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NBP".to_owned(), crate::XmlValue::write_value(&self.NBP));
        fields.insert("CBP".to_owned(), crate::XmlValue::write_value(&self.CBP));
        fields.insert("CDV".to_owned(), crate::XmlValue::write_value(&self.CDV));
        fields.insert("Modal".to_owned(), crate::XmlValue::write_value(&self.Modal));
        fields.insert("DhEmi".to_owned(), crate::XmlValue::write_value(&self.DhEmi));
        fields.insert("TpEmis".to_owned(), crate::XmlValue::write_value(&self.TpEmis));
        fields.insert("VerProc".to_owned(), crate::XmlValue::write_value(&self.VerProc));
        fields.insert("TpBPe".to_owned(), crate::XmlValue::write_value(&self.TpBPe));
        fields.insert("IndPres".to_owned(), crate::XmlValue::write_value(&self.IndPres));
        fields.insert("UFIni".to_owned(), crate::XmlValue::write_value(&self.UFIni));
        fields.insert("CMunIni".to_owned(), crate::XmlValue::write_value(&self.CMunIni));
        fields.insert("UFFim".to_owned(), crate::XmlValue::write_value(&self.UFFim));
        fields.insert("CMunFim".to_owned(), crate::XmlValue::write_value(&self.CMunFim));
        fields.insert("DhCont".to_owned(), crate::XmlValue::write_value(&self.DhCont));
        fields.insert("XJust".to_owned(), crate::XmlValue::write_value(&self.XJust));
        fields.insert("GCompraGov".to_owned(), crate::XmlValue::write_value(&self.GCompraGov));
        fields.insert("GMultaJuros".to_owned(), crate::XmlValue::write_value(&self.GMultaJuros));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeInfBPeEmit {
    pub CNPJ: TCNPJ,
    pub IE: std::string::String,
    pub IEST: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub XFant: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IM: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CNAE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CRT: std::string::String,
    pub EnderEmit: TEndeEmi,
    pub TAR: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ISUFEmit: std::option::Option<std::boxed::Box<std::string::String>>,
    pub TpRegimeIBSCBS: std::option::Option<std::boxed::Box<TRegimeIBSCBS>>,
}
impl crate::XmlValue for TBPeInfBPeEmit {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            IEST: crate::XmlValue::read_value(&_value["IEST"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            XFant: crate::XmlValue::read_value(&_value["XFant"])?,
            IM: crate::XmlValue::read_value(&_value["IM"])?,
            CNAE: crate::XmlValue::read_value(&_value["CNAE"])?,
            CRT: crate::XmlValue::read_value(&_value["CRT"])?,
            EnderEmit: crate::XmlValue::read_value(&_value["EnderEmit"])?,
            TAR: crate::XmlValue::read_value(&_value["TAR"])?,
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
        fields.insert("IM".to_owned(), crate::XmlValue::write_value(&self.IM));
        fields.insert("CNAE".to_owned(), crate::XmlValue::write_value(&self.CNAE));
        fields.insert("CRT".to_owned(), crate::XmlValue::write_value(&self.CRT));
        fields.insert("EnderEmit".to_owned(), crate::XmlValue::write_value(&self.EnderEmit));
        fields.insert("TAR".to_owned(), crate::XmlValue::write_value(&self.TAR));
        fields.insert("ISUFEmit".to_owned(), crate::XmlValue::write_value(&self.ISUFEmit));
        fields.insert("TpRegimeIBSCBS".to_owned(), crate::XmlValue::write_value(&self.TpRegimeIBSCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeInfBPeComp {
    pub XNome: std::string::String,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IDEstrangeiro: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderComp: TEndereco,
}
impl crate::XmlValue for TBPeInfBPeComp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IDEstrangeiro: crate::XmlValue::read_value(&_value["IDEstrangeiro"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            EnderComp: crate::XmlValue::read_value(&_value["EnderComp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IDEstrangeiro".to_owned(), crate::XmlValue::write_value(&self.IDEstrangeiro));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("EnderComp".to_owned(), crate::XmlValue::write_value(&self.EnderComp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeInfBPeAgencia {
    pub XNome: std::string::String,
    pub CNPJ: TCNPJOpc,
    pub EnderAgencia: TEndereco,
}
impl crate::XmlValue for TBPeInfBPeAgencia {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            EnderAgencia: crate::XmlValue::read_value(&_value["EnderAgencia"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("EnderAgencia".to_owned(), crate::XmlValue::write_value(&self.EnderAgencia));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeInfBPeInfBPeSub {
    pub ChBPe: TChDFe,
    pub TpSub: TTipoSubstituicao,
}
impl crate::XmlValue for TBPeInfBPeInfBPeSub {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChBPe: crate::XmlValue::read_value(&_value["ChBPe"])?,
            TpSub: crate::XmlValue::read_value(&_value["TpSub"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChBPe".to_owned(), crate::XmlValue::write_value(&self.ChBPe));
        fields.insert("TpSub".to_owned(), crate::XmlValue::write_value(&self.TpSub));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeInfBPeInfPassagemInfPassageiro {
    pub XNome: std::string::String,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub TpDoc: TDoc,
    pub NDoc: std::string::String,
    pub XDoc: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DNasc: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Fone: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Email: std::option::Option<std::boxed::Box<TEmail>>,
}
impl crate::XmlValue for TBPeInfBPeInfPassagemInfPassageiro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            TpDoc: crate::XmlValue::read_value(&_value["TpDoc"])?,
            NDoc: crate::XmlValue::read_value(&_value["NDoc"])?,
            XDoc: crate::XmlValue::read_value(&_value["XDoc"])?,
            DNasc: crate::XmlValue::read_value(&_value["DNasc"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("TpDoc".to_owned(), crate::XmlValue::write_value(&self.TpDoc));
        fields.insert("NDoc".to_owned(), crate::XmlValue::write_value(&self.NDoc));
        fields.insert("XDoc".to_owned(), crate::XmlValue::write_value(&self.XDoc));
        fields.insert("DNasc".to_owned(), crate::XmlValue::write_value(&self.DNasc));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeInfBPeInfPassagem {
    pub CLocOrig: std::string::String,
    pub XLocOrig: std::string::String,
    pub CLocDest: std::string::String,
    pub XLocDest: std::string::String,
    pub DhEmb: TDateTimeUTC,
    pub DhValidade: TDateTimeUTC,
    pub InfPassageiro: std::option::Option<std::boxed::Box<TBPeInfBPeInfPassagemInfPassageiro>>,
}
impl crate::XmlValue for TBPeInfBPeInfPassagem {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CLocOrig: crate::XmlValue::read_value(&_value["CLocOrig"])?,
            XLocOrig: crate::XmlValue::read_value(&_value["XLocOrig"])?,
            CLocDest: crate::XmlValue::read_value(&_value["CLocDest"])?,
            XLocDest: crate::XmlValue::read_value(&_value["XLocDest"])?,
            DhEmb: crate::XmlValue::read_value(&_value["DhEmb"])?,
            DhValidade: crate::XmlValue::read_value(&_value["DhValidade"])?,
            InfPassageiro: crate::XmlValue::read_value(&_value["InfPassageiro"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CLocOrig".to_owned(), crate::XmlValue::write_value(&self.CLocOrig));
        fields.insert("XLocOrig".to_owned(), crate::XmlValue::write_value(&self.XLocOrig));
        fields.insert("CLocDest".to_owned(), crate::XmlValue::write_value(&self.CLocDest));
        fields.insert("XLocDest".to_owned(), crate::XmlValue::write_value(&self.XLocDest));
        fields.insert("DhEmb".to_owned(), crate::XmlValue::write_value(&self.DhEmb));
        fields.insert("DhValidade".to_owned(), crate::XmlValue::write_value(&self.DhValidade));
        fields.insert("InfPassageiro".to_owned(), crate::XmlValue::write_value(&self.InfPassageiro));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeInfBPeInfViagemInfTravessia {
    pub TpVeiculo: std::string::String,
    pub SitVeiculo: std::string::String,
}
impl crate::XmlValue for TBPeInfBPeInfViagemInfTravessia {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpVeiculo: crate::XmlValue::read_value(&_value["TpVeiculo"])?,
            SitVeiculo: crate::XmlValue::read_value(&_value["SitVeiculo"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpVeiculo".to_owned(), crate::XmlValue::write_value(&self.TpVeiculo));
        fields.insert("SitVeiculo".to_owned(), crate::XmlValue::write_value(&self.SitVeiculo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeInfBPeInfViagem {
    pub CPercurso: std::string::String,
    pub XPercurso: std::string::String,
    pub TpViagem: std::string::String,
    pub TpServ: std::string::String,
    pub TpAcomodacao: std::string::String,
    pub TpTrecho: std::string::String,
    pub DhViagem: TDateTimeUTC,
    pub DhConexao: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub Prefixo: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Poltrona: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Plataforma: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfTravessia: std::option::Option<std::boxed::Box<TBPeInfBPeInfViagemInfTravessia>>,
}
impl crate::XmlValue for TBPeInfBPeInfViagem {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CPercurso: crate::XmlValue::read_value(&_value["CPercurso"])?,
            XPercurso: crate::XmlValue::read_value(&_value["XPercurso"])?,
            TpViagem: crate::XmlValue::read_value(&_value["TpViagem"])?,
            TpServ: crate::XmlValue::read_value(&_value["TpServ"])?,
            TpAcomodacao: crate::XmlValue::read_value(&_value["TpAcomodacao"])?,
            TpTrecho: crate::XmlValue::read_value(&_value["TpTrecho"])?,
            DhViagem: crate::XmlValue::read_value(&_value["DhViagem"])?,
            DhConexao: crate::XmlValue::read_value(&_value["DhConexao"])?,
            Prefixo: crate::XmlValue::read_value(&_value["Prefixo"])?,
            Poltrona: crate::XmlValue::read_value(&_value["Poltrona"])?,
            Plataforma: crate::XmlValue::read_value(&_value["Plataforma"])?,
            InfTravessia: crate::XmlValue::read_value(&_value["InfTravessia"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CPercurso".to_owned(), crate::XmlValue::write_value(&self.CPercurso));
        fields.insert("XPercurso".to_owned(), crate::XmlValue::write_value(&self.XPercurso));
        fields.insert("TpViagem".to_owned(), crate::XmlValue::write_value(&self.TpViagem));
        fields.insert("TpServ".to_owned(), crate::XmlValue::write_value(&self.TpServ));
        fields.insert("TpAcomodacao".to_owned(), crate::XmlValue::write_value(&self.TpAcomodacao));
        fields.insert("TpTrecho".to_owned(), crate::XmlValue::write_value(&self.TpTrecho));
        fields.insert("DhViagem".to_owned(), crate::XmlValue::write_value(&self.DhViagem));
        fields.insert("DhConexao".to_owned(), crate::XmlValue::write_value(&self.DhConexao));
        fields.insert("Prefixo".to_owned(), crate::XmlValue::write_value(&self.Prefixo));
        fields.insert("Poltrona".to_owned(), crate::XmlValue::write_value(&self.Poltrona));
        fields.insert("Plataforma".to_owned(), crate::XmlValue::write_value(&self.Plataforma));
        fields.insert("InfTravessia".to_owned(), crate::XmlValue::write_value(&self.InfTravessia));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeInfBPeInfValorBPeComp {
    pub TpComp: std::string::String,
    pub VComp: TDec1302,
}
impl crate::XmlValue for TBPeInfBPeInfValorBPeComp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpComp: crate::XmlValue::read_value(&_value["TpComp"])?,
            VComp: crate::XmlValue::read_value(&_value["VComp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpComp".to_owned(), crate::XmlValue::write_value(&self.TpComp));
        fields.insert("VComp".to_owned(), crate::XmlValue::write_value(&self.VComp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeInfBPeInfValorBPe {
    pub VBP: TDec1302,
    pub VBPLiq: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VDesconto: TDec1302,
    pub VPgto: TDec1302,
    pub VTroco: TDec1302,
    pub TpDesconto: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XDesconto: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CDesconto: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Comp: std::vec::Vec<TBPeInfBPeInfValorBPeComp>,
}
impl crate::XmlValue for TBPeInfBPeInfValorBPe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBP: crate::XmlValue::read_value(&_value["VBP"])?,
            VBPLiq: crate::XmlValue::read_value(&_value["VBPLiq"])?,
            VDesconto: crate::XmlValue::read_value(&_value["VDesconto"])?,
            VPgto: crate::XmlValue::read_value(&_value["VPgto"])?,
            VTroco: crate::XmlValue::read_value(&_value["VTroco"])?,
            TpDesconto: crate::XmlValue::read_value(&_value["TpDesconto"])?,
            XDesconto: crate::XmlValue::read_value(&_value["XDesconto"])?,
            CDesconto: crate::XmlValue::read_value(&_value["CDesconto"])?,
            Comp: crate::XmlValue::read_value(&_value["Comp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBP".to_owned(), crate::XmlValue::write_value(&self.VBP));
        fields.insert("VBPLiq".to_owned(), crate::XmlValue::write_value(&self.VBPLiq));
        fields.insert("VDesconto".to_owned(), crate::XmlValue::write_value(&self.VDesconto));
        fields.insert("VPgto".to_owned(), crate::XmlValue::write_value(&self.VPgto));
        fields.insert("VTroco".to_owned(), crate::XmlValue::write_value(&self.VTroco));
        fields.insert("TpDesconto".to_owned(), crate::XmlValue::write_value(&self.TpDesconto));
        fields.insert("XDesconto".to_owned(), crate::XmlValue::write_value(&self.XDesconto));
        fields.insert("CDesconto".to_owned(), crate::XmlValue::write_value(&self.CDesconto));
        fields.insert("Comp".to_owned(), crate::XmlValue::write_value(&self.Comp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeInfBPeImpICMSUFFim {
    pub VBCUFFim: TDec1302,
    pub PFCPUFFim: TDec0302,
    pub PICMSUFFim: TDec0302,
    pub PICMSInter: TDec0302,
    pub VFCPUFFim: TDec1302,
    pub VICMSUFFim: TDec1302,
    pub VICMSUFIni: TDec1302,
}
impl crate::XmlValue for TBPeInfBPeImpICMSUFFim {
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
pub struct TBPeInfBPeImp {
    pub ICMS: TImp,
    pub VTotTrib: std::option::Option<std::boxed::Box<TDec1302>>,
    pub InfAdFisco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ICMSUFFim: std::option::Option<std::boxed::Box<TBPeInfBPeImpICMSUFFim>>,
    pub IBSCBS: std::option::Option<std::boxed::Box<TTribBPe>>,
    pub VTotDFe: std::option::Option<std::boxed::Box<TDec1302>>,
}
impl crate::XmlValue for TBPeInfBPeImp {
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
pub struct TBPeInfBPePagCard {
    pub TpIntegra: std::string::String,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub TBand: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XBand: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CAut: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NsuTrans: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NsuHost: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NParcelas: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfAdCard: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TBPeInfBPePagCard {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpIntegra: crate::XmlValue::read_value(&_value["TpIntegra"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            TBand: crate::XmlValue::read_value(&_value["TBand"])?,
            XBand: crate::XmlValue::read_value(&_value["XBand"])?,
            CAut: crate::XmlValue::read_value(&_value["CAut"])?,
            NsuTrans: crate::XmlValue::read_value(&_value["NsuTrans"])?,
            NsuHost: crate::XmlValue::read_value(&_value["NsuHost"])?,
            NParcelas: crate::XmlValue::read_value(&_value["NParcelas"])?,
            InfAdCard: crate::XmlValue::read_value(&_value["InfAdCard"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpIntegra".to_owned(), crate::XmlValue::write_value(&self.TpIntegra));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("TBand".to_owned(), crate::XmlValue::write_value(&self.TBand));
        fields.insert("XBand".to_owned(), crate::XmlValue::write_value(&self.XBand));
        fields.insert("CAut".to_owned(), crate::XmlValue::write_value(&self.CAut));
        fields.insert("NsuTrans".to_owned(), crate::XmlValue::write_value(&self.NsuTrans));
        fields.insert("NsuHost".to_owned(), crate::XmlValue::write_value(&self.NsuHost));
        fields.insert("NParcelas".to_owned(), crate::XmlValue::write_value(&self.NParcelas));
        fields.insert("InfAdCard".to_owned(), crate::XmlValue::write_value(&self.InfAdCard));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeInfBPePag {
    pub TPag: std::string::String,
    pub XPag: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NDocPag: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VPag: TDec1302,
    pub Card: std::option::Option<std::boxed::Box<TBPeInfBPePagCard>>,
}
impl crate::XmlValue for TBPeInfBPePag {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TPag: crate::XmlValue::read_value(&_value["TPag"])?,
            XPag: crate::XmlValue::read_value(&_value["XPag"])?,
            NDocPag: crate::XmlValue::read_value(&_value["NDocPag"])?,
            VPag: crate::XmlValue::read_value(&_value["VPag"])?,
            Card: crate::XmlValue::read_value(&_value["Card"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TPag".to_owned(), crate::XmlValue::write_value(&self.TPag));
        fields.insert("XPag".to_owned(), crate::XmlValue::write_value(&self.XPag));
        fields.insert("NDocPag".to_owned(), crate::XmlValue::write_value(&self.NDocPag));
        fields.insert("VPag".to_owned(), crate::XmlValue::write_value(&self.VPag));
        fields.insert("Card".to_owned(), crate::XmlValue::write_value(&self.Card));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeInfBPePgtoVinc {
    pub Pgto: std::vec::Vec<TPagamentoRTC>,
}
impl crate::XmlValue for TBPeInfBPePgtoVinc {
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
pub struct TBPeInfBPeAutXML {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
}
impl crate::XmlValue for TBPeInfBPeAutXML {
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
pub struct TBPeInfBPeInfAdic {
    pub InfAdFisco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfCpl: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TBPeInfBPeInfAdic {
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
pub struct TBPeInfBPe {
    pub Versao: TVerBPe,
    pub ID: std::string::String,
    pub Ide: TBPeInfBPeIde,
    pub Emit: TBPeInfBPeEmit,
    pub Comp: std::option::Option<std::boxed::Box<TBPeInfBPeComp>>,
    pub Agencia: std::option::Option<std::boxed::Box<TBPeInfBPeAgencia>>,
    pub InfBPeSub: std::option::Option<std::boxed::Box<TBPeInfBPeInfBPeSub>>,
    pub InfPassagem: TBPeInfBPeInfPassagem,
    pub InfViagem: std::vec::Vec<TBPeInfBPeInfViagem>,
    pub InfValorBPe: TBPeInfBPeInfValorBPe,
    pub Imp: TBPeInfBPeImp,
    pub Pag: std::vec::Vec<TBPeInfBPePag>,
    pub PgtoVinc: std::option::Option<std::boxed::Box<TBPeInfBPePgtoVinc>>,
    pub AutXML: std::vec::Vec<TBPeInfBPeAutXML>,
    pub InfAdic: std::option::Option<std::boxed::Box<TBPeInfBPeInfAdic>>,
    pub InfRespTec: std::option::Option<std::boxed::Box<TRespTec>>,
}
impl crate::XmlValue for TBPeInfBPe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            Ide: crate::XmlValue::read_value(&_value["Ide"])?,
            Emit: crate::XmlValue::read_value(&_value["Emit"])?,
            Comp: crate::XmlValue::read_value(&_value["Comp"])?,
            Agencia: crate::XmlValue::read_value(&_value["Agencia"])?,
            InfBPeSub: crate::XmlValue::read_value(&_value["InfBPeSub"])?,
            InfPassagem: crate::XmlValue::read_value(&_value["InfPassagem"])?,
            InfViagem: crate::XmlValue::read_value(&_value["InfViagem"])?,
            InfValorBPe: crate::XmlValue::read_value(&_value["InfValorBPe"])?,
            Imp: crate::XmlValue::read_value(&_value["Imp"])?,
            Pag: crate::XmlValue::read_value(&_value["Pag"])?,
            PgtoVinc: crate::XmlValue::read_value(&_value["PgtoVinc"])?,
            AutXML: crate::XmlValue::read_value(&_value["AutXML"])?,
            InfAdic: crate::XmlValue::read_value(&_value["InfAdic"])?,
            InfRespTec: crate::XmlValue::read_value(&_value["InfRespTec"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("Ide".to_owned(), crate::XmlValue::write_value(&self.Ide));
        fields.insert("Emit".to_owned(), crate::XmlValue::write_value(&self.Emit));
        fields.insert("Comp".to_owned(), crate::XmlValue::write_value(&self.Comp));
        fields.insert("Agencia".to_owned(), crate::XmlValue::write_value(&self.Agencia));
        fields.insert("InfBPeSub".to_owned(), crate::XmlValue::write_value(&self.InfBPeSub));
        fields.insert("InfPassagem".to_owned(), crate::XmlValue::write_value(&self.InfPassagem));
        fields.insert("InfViagem".to_owned(), crate::XmlValue::write_value(&self.InfViagem));
        fields.insert("InfValorBPe".to_owned(), crate::XmlValue::write_value(&self.InfValorBPe));
        fields.insert("Imp".to_owned(), crate::XmlValue::write_value(&self.Imp));
        fields.insert("Pag".to_owned(), crate::XmlValue::write_value(&self.Pag));
        fields.insert("PgtoVinc".to_owned(), crate::XmlValue::write_value(&self.PgtoVinc));
        fields.insert("AutXML".to_owned(), crate::XmlValue::write_value(&self.AutXML));
        fields.insert("InfAdic".to_owned(), crate::XmlValue::write_value(&self.InfAdic));
        fields.insert("InfRespTec".to_owned(), crate::XmlValue::write_value(&self.InfRespTec));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeInfBPeSupl {
    pub QRCodBPe: std::string::String,
    pub BoardPassBPe: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TBPeInfBPeSupl {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QRCodBPe: crate::XmlValue::read_value(&_value["QRCodBPe"])?,
            BoardPassBPe: crate::XmlValue::read_value(&_value["BoardPassBPe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QRCodBPe".to_owned(), crate::XmlValue::write_value(&self.QRCodBPe));
        fields.insert("BoardPassBPe".to_owned(), crate::XmlValue::write_value(&self.BoardPassBPe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPe {
    pub InfBPe: TBPeInfBPe,
    pub InfBPeSupl: TBPeInfBPeSupl,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TBPe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfBPe: crate::XmlValue::read_value(&_value["InfBPe"])?,
            InfBPeSupl: crate::XmlValue::read_value(&_value["InfBPeSupl"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfBPe".to_owned(), crate::XmlValue::write_value(&self.InfBPe));
        fields.insert("InfBPeSupl".to_owned(), crate::XmlValue::write_value(&self.InfBPeSupl));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTAInfBPeIdeGMultaJuros {
    pub ChBPeRef: TChDFe,
}
impl crate::XmlValue for TBPeTAInfBPeIdeGMultaJuros {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChBPeRef: crate::XmlValue::read_value(&_value["ChBPeRef"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChBPeRef".to_owned(), crate::XmlValue::write_value(&self.ChBPeRef));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTAInfBPeIde {
    pub CUF: TCodUFIBGE,
    pub TpAmb: TAmb,
    pub Mod: TModBPe,
    pub Serie: std::string::String,
    pub NBP: TNF,
    pub CBP: std::string::String,
    pub CDV: std::string::String,
    pub Modal: std::string::String,
    pub DhEmi: TDateTimeUTC,
    pub TpEmis: std::string::String,
    pub VerProc: std::string::String,
    pub TpBPe: std::string::String,
    pub TpCompra: std::string::String,
    pub IndPres: TIndPres,
    pub UFIni: TUFSemEX,
    pub CMunIni: TCodMunIBGE,
    pub UFFim: TUF,
    pub CMunFim: TCodMunIBGE,
    pub DhCont: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub XJust: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NroBPIATA: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GCompraGov: std::option::Option<std::boxed::Box<TCompraGovReduzido>>,
    pub GMultaJuros: std::option::Option<std::boxed::Box<TBPeTAInfBPeIdeGMultaJuros>>,
}
impl crate::XmlValue for TBPeTAInfBPeIde {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            Mod: crate::XmlValue::read_value(&_value["Mod"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NBP: crate::XmlValue::read_value(&_value["NBP"])?,
            CBP: crate::XmlValue::read_value(&_value["CBP"])?,
            CDV: crate::XmlValue::read_value(&_value["CDV"])?,
            Modal: crate::XmlValue::read_value(&_value["Modal"])?,
            DhEmi: crate::XmlValue::read_value(&_value["DhEmi"])?,
            TpEmis: crate::XmlValue::read_value(&_value["TpEmis"])?,
            VerProc: crate::XmlValue::read_value(&_value["VerProc"])?,
            TpBPe: crate::XmlValue::read_value(&_value["TpBPe"])?,
            TpCompra: crate::XmlValue::read_value(&_value["TpCompra"])?,
            IndPres: crate::XmlValue::read_value(&_value["IndPres"])?,
            UFIni: crate::XmlValue::read_value(&_value["UFIni"])?,
            CMunIni: crate::XmlValue::read_value(&_value["CMunIni"])?,
            UFFim: crate::XmlValue::read_value(&_value["UFFim"])?,
            CMunFim: crate::XmlValue::read_value(&_value["CMunFim"])?,
            DhCont: crate::XmlValue::read_value(&_value["DhCont"])?,
            XJust: crate::XmlValue::read_value(&_value["XJust"])?,
            NroBPIATA: crate::XmlValue::read_value(&_value["NroBPIATA"])?,
            GCompraGov: crate::XmlValue::read_value(&_value["GCompraGov"])?,
            GMultaJuros: crate::XmlValue::read_value(&_value["GMultaJuros"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CUF".to_owned(), crate::XmlValue::write_value(&self.CUF));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("Mod".to_owned(), crate::XmlValue::write_value(&self.Mod));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NBP".to_owned(), crate::XmlValue::write_value(&self.NBP));
        fields.insert("CBP".to_owned(), crate::XmlValue::write_value(&self.CBP));
        fields.insert("CDV".to_owned(), crate::XmlValue::write_value(&self.CDV));
        fields.insert("Modal".to_owned(), crate::XmlValue::write_value(&self.Modal));
        fields.insert("DhEmi".to_owned(), crate::XmlValue::write_value(&self.DhEmi));
        fields.insert("TpEmis".to_owned(), crate::XmlValue::write_value(&self.TpEmis));
        fields.insert("VerProc".to_owned(), crate::XmlValue::write_value(&self.VerProc));
        fields.insert("TpBPe".to_owned(), crate::XmlValue::write_value(&self.TpBPe));
        fields.insert("TpCompra".to_owned(), crate::XmlValue::write_value(&self.TpCompra));
        fields.insert("IndPres".to_owned(), crate::XmlValue::write_value(&self.IndPres));
        fields.insert("UFIni".to_owned(), crate::XmlValue::write_value(&self.UFIni));
        fields.insert("CMunIni".to_owned(), crate::XmlValue::write_value(&self.CMunIni));
        fields.insert("UFFim".to_owned(), crate::XmlValue::write_value(&self.UFFim));
        fields.insert("CMunFim".to_owned(), crate::XmlValue::write_value(&self.CMunFim));
        fields.insert("DhCont".to_owned(), crate::XmlValue::write_value(&self.DhCont));
        fields.insert("XJust".to_owned(), crate::XmlValue::write_value(&self.XJust));
        fields.insert("NroBPIATA".to_owned(), crate::XmlValue::write_value(&self.NroBPIATA));
        fields.insert("GCompraGov".to_owned(), crate::XmlValue::write_value(&self.GCompraGov));
        fields.insert("GMultaJuros".to_owned(), crate::XmlValue::write_value(&self.GMultaJuros));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTAInfBPeEmit {
    pub CNPJ: TCNPJ,
    pub IE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub XFant: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CRT: std::string::String,
    pub EnderEmit: TEndeEmi,
    pub ISUFEmit: std::option::Option<std::boxed::Box<std::string::String>>,
    pub TpRegimeIBSCBS: std::option::Option<std::boxed::Box<TRegimeIBSCBS>>,
}
impl crate::XmlValue for TBPeTAInfBPeEmit {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            XFant: crate::XmlValue::read_value(&_value["XFant"])?,
            CRT: crate::XmlValue::read_value(&_value["CRT"])?,
            EnderEmit: crate::XmlValue::read_value(&_value["EnderEmit"])?,
            ISUFEmit: crate::XmlValue::read_value(&_value["ISUFEmit"])?,
            TpRegimeIBSCBS: crate::XmlValue::read_value(&_value["TpRegimeIBSCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("XFant".to_owned(), crate::XmlValue::write_value(&self.XFant));
        fields.insert("CRT".to_owned(), crate::XmlValue::write_value(&self.CRT));
        fields.insert("EnderEmit".to_owned(), crate::XmlValue::write_value(&self.EnderEmit));
        fields.insert("ISUFEmit".to_owned(), crate::XmlValue::write_value(&self.ISUFEmit));
        fields.insert("TpRegimeIBSCBS".to_owned(), crate::XmlValue::write_value(&self.TpRegimeIBSCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTAInfBPeComp {
    pub XNome: std::string::String,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IDEstrangeiro: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderComp: std::option::Option<std::boxed::Box<TEndereco>>,
}
impl crate::XmlValue for TBPeTAInfBPeComp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IDEstrangeiro: crate::XmlValue::read_value(&_value["IDEstrangeiro"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            EnderComp: crate::XmlValue::read_value(&_value["EnderComp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IDEstrangeiro".to_owned(), crate::XmlValue::write_value(&self.IDEstrangeiro));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("EnderComp".to_owned(), crate::XmlValue::write_value(&self.EnderComp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTAInfBPeAgencia {
    pub XNome: std::string::String,
    pub CNPJ: TCNPJOpc,
    pub EnderAgencia: TEndereco,
}
impl crate::XmlValue for TBPeTAInfBPeAgencia {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            EnderAgencia: crate::XmlValue::read_value(&_value["EnderAgencia"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("EnderAgencia".to_owned(), crate::XmlValue::write_value(&self.EnderAgencia));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTAInfBPeInfBPeSub {
    pub ChBPe: TChDFe,
    pub TpSub: TTipoSubstituicaoTA,
}
impl crate::XmlValue for TBPeTAInfBPeInfBPeSub {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChBPe: crate::XmlValue::read_value(&_value["ChBPe"])?,
            TpSub: crate::XmlValue::read_value(&_value["TpSub"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChBPe".to_owned(), crate::XmlValue::write_value(&self.ChBPe));
        fields.insert("TpSub".to_owned(), crate::XmlValue::write_value(&self.TpSub));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTAInfBPeInfPassagemInfPassageiro {
    pub XNome: std::string::String,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub TpDoc: TDoc,
    pub NDoc: std::string::String,
    pub XDoc: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DNasc: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Fone: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Email: std::option::Option<std::boxed::Box<TEmail>>,
}
impl crate::XmlValue for TBPeTAInfBPeInfPassagemInfPassageiro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            TpDoc: crate::XmlValue::read_value(&_value["TpDoc"])?,
            NDoc: crate::XmlValue::read_value(&_value["NDoc"])?,
            XDoc: crate::XmlValue::read_value(&_value["XDoc"])?,
            DNasc: crate::XmlValue::read_value(&_value["DNasc"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("TpDoc".to_owned(), crate::XmlValue::write_value(&self.TpDoc));
        fields.insert("NDoc".to_owned(), crate::XmlValue::write_value(&self.NDoc));
        fields.insert("XDoc".to_owned(), crate::XmlValue::write_value(&self.XDoc));
        fields.insert("DNasc".to_owned(), crate::XmlValue::write_value(&self.DNasc));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTAInfBPeInfPassagem {
    pub DhEmb: TDateTimeUTC,
    pub DhValidade: TDateTimeUTC,
    pub InfPassageiro: std::option::Option<std::boxed::Box<TBPeTAInfBPeInfPassagemInfPassageiro>>,
}
impl crate::XmlValue for TBPeTAInfBPeInfPassagem {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            DhEmb: crate::XmlValue::read_value(&_value["DhEmb"])?,
            DhValidade: crate::XmlValue::read_value(&_value["DhValidade"])?,
            InfPassageiro: crate::XmlValue::read_value(&_value["InfPassageiro"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("DhEmb".to_owned(), crate::XmlValue::write_value(&self.DhEmb));
        fields.insert("DhValidade".to_owned(), crate::XmlValue::write_value(&self.DhValidade));
        fields.insert("InfPassageiro".to_owned(), crate::XmlValue::write_value(&self.InfPassageiro));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTAInfBPeInfViagem {
    pub NroVoo: std::string::String,
    pub SiglaCiaOperVoo: std::string::String,
    pub TpViagem: std::string::String,
    pub CAeroOrig: std::string::String,
    pub CAeroDest: std::string::String,
    pub TpServ: std::string::String,
    pub TpAcomodacao: std::string::String,
    pub TpTrecho: std::string::String,
    pub DhViagem: TDateTimeUTC,
    pub DhConexao: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
}
impl crate::XmlValue for TBPeTAInfBPeInfViagem {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NroVoo: crate::XmlValue::read_value(&_value["NroVoo"])?,
            SiglaCiaOperVoo: crate::XmlValue::read_value(&_value["SiglaCiaOperVoo"])?,
            TpViagem: crate::XmlValue::read_value(&_value["TpViagem"])?,
            CAeroOrig: crate::XmlValue::read_value(&_value["CAeroOrig"])?,
            CAeroDest: crate::XmlValue::read_value(&_value["CAeroDest"])?,
            TpServ: crate::XmlValue::read_value(&_value["TpServ"])?,
            TpAcomodacao: crate::XmlValue::read_value(&_value["TpAcomodacao"])?,
            TpTrecho: crate::XmlValue::read_value(&_value["TpTrecho"])?,
            DhViagem: crate::XmlValue::read_value(&_value["DhViagem"])?,
            DhConexao: crate::XmlValue::read_value(&_value["DhConexao"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NroVoo".to_owned(), crate::XmlValue::write_value(&self.NroVoo));
        fields.insert("SiglaCiaOperVoo".to_owned(), crate::XmlValue::write_value(&self.SiglaCiaOperVoo));
        fields.insert("TpViagem".to_owned(), crate::XmlValue::write_value(&self.TpViagem));
        fields.insert("CAeroOrig".to_owned(), crate::XmlValue::write_value(&self.CAeroOrig));
        fields.insert("CAeroDest".to_owned(), crate::XmlValue::write_value(&self.CAeroDest));
        fields.insert("TpServ".to_owned(), crate::XmlValue::write_value(&self.TpServ));
        fields.insert("TpAcomodacao".to_owned(), crate::XmlValue::write_value(&self.TpAcomodacao));
        fields.insert("TpTrecho".to_owned(), crate::XmlValue::write_value(&self.TpTrecho));
        fields.insert("DhViagem".to_owned(), crate::XmlValue::write_value(&self.DhViagem));
        fields.insert("DhConexao".to_owned(), crate::XmlValue::write_value(&self.DhConexao));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTAInfBPeInfValorBPeComp {
    pub TpComp: std::string::String,
    pub VComp: TDec1302,
}
impl crate::XmlValue for TBPeTAInfBPeInfValorBPeComp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpComp: crate::XmlValue::read_value(&_value["TpComp"])?,
            VComp: crate::XmlValue::read_value(&_value["VComp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpComp".to_owned(), crate::XmlValue::write_value(&self.TpComp));
        fields.insert("VComp".to_owned(), crate::XmlValue::write_value(&self.VComp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTAInfBPeInfValorBPe {
    pub VBP: TDec1302,
    pub VBPLiq: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VDesconto: TDec1302,
    pub VPgto: TDec1302,
    pub VTroco: TDec1302,
    pub TpDesconto: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XDesconto: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CDesconto: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Comp: std::vec::Vec<TBPeTAInfBPeInfValorBPeComp>,
}
impl crate::XmlValue for TBPeTAInfBPeInfValorBPe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBP: crate::XmlValue::read_value(&_value["VBP"])?,
            VBPLiq: crate::XmlValue::read_value(&_value["VBPLiq"])?,
            VDesconto: crate::XmlValue::read_value(&_value["VDesconto"])?,
            VPgto: crate::XmlValue::read_value(&_value["VPgto"])?,
            VTroco: crate::XmlValue::read_value(&_value["VTroco"])?,
            TpDesconto: crate::XmlValue::read_value(&_value["TpDesconto"])?,
            XDesconto: crate::XmlValue::read_value(&_value["XDesconto"])?,
            CDesconto: crate::XmlValue::read_value(&_value["CDesconto"])?,
            Comp: crate::XmlValue::read_value(&_value["Comp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBP".to_owned(), crate::XmlValue::write_value(&self.VBP));
        fields.insert("VBPLiq".to_owned(), crate::XmlValue::write_value(&self.VBPLiq));
        fields.insert("VDesconto".to_owned(), crate::XmlValue::write_value(&self.VDesconto));
        fields.insert("VPgto".to_owned(), crate::XmlValue::write_value(&self.VPgto));
        fields.insert("VTroco".to_owned(), crate::XmlValue::write_value(&self.VTroco));
        fields.insert("TpDesconto".to_owned(), crate::XmlValue::write_value(&self.TpDesconto));
        fields.insert("XDesconto".to_owned(), crate::XmlValue::write_value(&self.XDesconto));
        fields.insert("CDesconto".to_owned(), crate::XmlValue::write_value(&self.CDesconto));
        fields.insert("Comp".to_owned(), crate::XmlValue::write_value(&self.Comp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTAInfBPeImp {
    pub IBSCBS: TTribBPe,
    pub VINSSRet: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VTotTrib: std::option::Option<std::boxed::Box<TDec1302>>,
    pub InfAdFisco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VTotDFe: TDec1302,
}
impl crate::XmlValue for TBPeTAInfBPeImp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IBSCBS: crate::XmlValue::read_value(&_value["IBSCBS"])?,
            VINSSRet: crate::XmlValue::read_value(&_value["VINSSRet"])?,
            VTotTrib: crate::XmlValue::read_value(&_value["VTotTrib"])?,
            InfAdFisco: crate::XmlValue::read_value(&_value["InfAdFisco"])?,
            VTotDFe: crate::XmlValue::read_value(&_value["VTotDFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IBSCBS".to_owned(), crate::XmlValue::write_value(&self.IBSCBS));
        fields.insert("VINSSRet".to_owned(), crate::XmlValue::write_value(&self.VINSSRet));
        fields.insert("VTotTrib".to_owned(), crate::XmlValue::write_value(&self.VTotTrib));
        fields.insert("InfAdFisco".to_owned(), crate::XmlValue::write_value(&self.InfAdFisco));
        fields.insert("VTotDFe".to_owned(), crate::XmlValue::write_value(&self.VTotDFe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTAInfBPePagCard {
    pub TpIntegra: std::string::String,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub TBand: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XBand: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CAut: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NsuTrans: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NsuHost: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NParcelas: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfAdCard: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TBPeTAInfBPePagCard {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpIntegra: crate::XmlValue::read_value(&_value["TpIntegra"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            TBand: crate::XmlValue::read_value(&_value["TBand"])?,
            XBand: crate::XmlValue::read_value(&_value["XBand"])?,
            CAut: crate::XmlValue::read_value(&_value["CAut"])?,
            NsuTrans: crate::XmlValue::read_value(&_value["NsuTrans"])?,
            NsuHost: crate::XmlValue::read_value(&_value["NsuHost"])?,
            NParcelas: crate::XmlValue::read_value(&_value["NParcelas"])?,
            InfAdCard: crate::XmlValue::read_value(&_value["InfAdCard"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpIntegra".to_owned(), crate::XmlValue::write_value(&self.TpIntegra));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("TBand".to_owned(), crate::XmlValue::write_value(&self.TBand));
        fields.insert("XBand".to_owned(), crate::XmlValue::write_value(&self.XBand));
        fields.insert("CAut".to_owned(), crate::XmlValue::write_value(&self.CAut));
        fields.insert("NsuTrans".to_owned(), crate::XmlValue::write_value(&self.NsuTrans));
        fields.insert("NsuHost".to_owned(), crate::XmlValue::write_value(&self.NsuHost));
        fields.insert("NParcelas".to_owned(), crate::XmlValue::write_value(&self.NParcelas));
        fields.insert("InfAdCard".to_owned(), crate::XmlValue::write_value(&self.InfAdCard));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTAInfBPePag {
    pub TPag: std::string::String,
    pub XPag: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NDocPag: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VPag: TDec1302,
    pub Card: std::option::Option<std::boxed::Box<TBPeTAInfBPePagCard>>,
}
impl crate::XmlValue for TBPeTAInfBPePag {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TPag: crate::XmlValue::read_value(&_value["TPag"])?,
            XPag: crate::XmlValue::read_value(&_value["XPag"])?,
            NDocPag: crate::XmlValue::read_value(&_value["NDocPag"])?,
            VPag: crate::XmlValue::read_value(&_value["VPag"])?,
            Card: crate::XmlValue::read_value(&_value["Card"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TPag".to_owned(), crate::XmlValue::write_value(&self.TPag));
        fields.insert("XPag".to_owned(), crate::XmlValue::write_value(&self.XPag));
        fields.insert("NDocPag".to_owned(), crate::XmlValue::write_value(&self.NDocPag));
        fields.insert("VPag".to_owned(), crate::XmlValue::write_value(&self.VPag));
        fields.insert("Card".to_owned(), crate::XmlValue::write_value(&self.Card));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTAInfBPePgtoVinc {
    pub Pgto: std::vec::Vec<TPagamentoRTC>,
}
impl crate::XmlValue for TBPeTAInfBPePgtoVinc {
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
pub struct TBPeTAInfBPeInfBPeVinculado {
    pub ChBPeMultiplo: TChDFe,
}
impl crate::XmlValue for TBPeTAInfBPeInfBPeVinculado {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChBPeMultiplo: crate::XmlValue::read_value(&_value["ChBPeMultiplo"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChBPeMultiplo".to_owned(), crate::XmlValue::write_value(&self.ChBPeMultiplo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTAInfBPeAutXML {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
}
impl crate::XmlValue for TBPeTAInfBPeAutXML {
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
pub struct TBPeTAInfBPeInfAdic {
    pub InfAdFisco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfCpl: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TBPeTAInfBPeInfAdic {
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
pub struct TBPeTAInfBPe {
    pub Versao: TVerBPe,
    pub ID: std::string::String,
    pub Ide: TBPeTAInfBPeIde,
    pub Emit: TBPeTAInfBPeEmit,
    pub Comp: std::option::Option<std::boxed::Box<TBPeTAInfBPeComp>>,
    pub Agencia: std::option::Option<std::boxed::Box<TBPeTAInfBPeAgencia>>,
    pub InfBPeSub: std::option::Option<std::boxed::Box<TBPeTAInfBPeInfBPeSub>>,
    pub InfPassagem: TBPeTAInfBPeInfPassagem,
    pub InfViagem: std::vec::Vec<TBPeTAInfBPeInfViagem>,
    pub InfValorBPe: std::option::Option<std::boxed::Box<TBPeTAInfBPeInfValorBPe>>,
    pub Imp: std::option::Option<std::boxed::Box<TBPeTAInfBPeImp>>,
    pub Pag: std::vec::Vec<TBPeTAInfBPePag>,
    pub PgtoVinc: std::option::Option<std::boxed::Box<TBPeTAInfBPePgtoVinc>>,
    pub InfBPeVinculado: std::option::Option<std::boxed::Box<TBPeTAInfBPeInfBPeVinculado>>,
    pub AutXML: std::vec::Vec<TBPeTAInfBPeAutXML>,
    pub InfAdic: std::option::Option<std::boxed::Box<TBPeTAInfBPeInfAdic>>,
    pub InfRespTec: std::option::Option<std::boxed::Box<TRespTec>>,
}
impl crate::XmlValue for TBPeTAInfBPe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            Ide: crate::XmlValue::read_value(&_value["Ide"])?,
            Emit: crate::XmlValue::read_value(&_value["Emit"])?,
            Comp: crate::XmlValue::read_value(&_value["Comp"])?,
            Agencia: crate::XmlValue::read_value(&_value["Agencia"])?,
            InfBPeSub: crate::XmlValue::read_value(&_value["InfBPeSub"])?,
            InfPassagem: crate::XmlValue::read_value(&_value["InfPassagem"])?,
            InfViagem: crate::XmlValue::read_value(&_value["InfViagem"])?,
            InfValorBPe: crate::XmlValue::read_value(&_value["InfValorBPe"])?,
            Imp: crate::XmlValue::read_value(&_value["Imp"])?,
            Pag: crate::XmlValue::read_value(&_value["Pag"])?,
            PgtoVinc: crate::XmlValue::read_value(&_value["PgtoVinc"])?,
            InfBPeVinculado: crate::XmlValue::read_value(&_value["InfBPeVinculado"])?,
            AutXML: crate::XmlValue::read_value(&_value["AutXML"])?,
            InfAdic: crate::XmlValue::read_value(&_value["InfAdic"])?,
            InfRespTec: crate::XmlValue::read_value(&_value["InfRespTec"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("Ide".to_owned(), crate::XmlValue::write_value(&self.Ide));
        fields.insert("Emit".to_owned(), crate::XmlValue::write_value(&self.Emit));
        fields.insert("Comp".to_owned(), crate::XmlValue::write_value(&self.Comp));
        fields.insert("Agencia".to_owned(), crate::XmlValue::write_value(&self.Agencia));
        fields.insert("InfBPeSub".to_owned(), crate::XmlValue::write_value(&self.InfBPeSub));
        fields.insert("InfPassagem".to_owned(), crate::XmlValue::write_value(&self.InfPassagem));
        fields.insert("InfViagem".to_owned(), crate::XmlValue::write_value(&self.InfViagem));
        fields.insert("InfValorBPe".to_owned(), crate::XmlValue::write_value(&self.InfValorBPe));
        fields.insert("Imp".to_owned(), crate::XmlValue::write_value(&self.Imp));
        fields.insert("Pag".to_owned(), crate::XmlValue::write_value(&self.Pag));
        fields.insert("PgtoVinc".to_owned(), crate::XmlValue::write_value(&self.PgtoVinc));
        fields.insert("InfBPeVinculado".to_owned(), crate::XmlValue::write_value(&self.InfBPeVinculado));
        fields.insert("AutXML".to_owned(), crate::XmlValue::write_value(&self.AutXML));
        fields.insert("InfAdic".to_owned(), crate::XmlValue::write_value(&self.InfAdic));
        fields.insert("InfRespTec".to_owned(), crate::XmlValue::write_value(&self.InfRespTec));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTAInfBPeSupl {
    pub QRCodBPe: std::string::String,
}
impl crate::XmlValue for TBPeTAInfBPeSupl {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QRCodBPe: crate::XmlValue::read_value(&_value["QRCodBPe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QRCodBPe".to_owned(), crate::XmlValue::write_value(&self.QRCodBPe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTA {
    pub InfBPe: TBPeTAInfBPe,
    pub InfBPeSupl: TBPeTAInfBPeSupl,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TBPeTA {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfBPe: crate::XmlValue::read_value(&_value["InfBPe"])?,
            InfBPeSupl: crate::XmlValue::read_value(&_value["InfBPeSupl"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfBPe".to_owned(), crate::XmlValue::write_value(&self.InfBPe));
        fields.insert("InfBPeSupl".to_owned(), crate::XmlValue::write_value(&self.InfBPeSupl));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTMInfBPeIde {
    pub CUF: TCodUFIBGE,
    pub TpAmb: TAmb,
    pub Mod: TModBPe,
    pub Serie: std::string::String,
    pub NBP: TNF,
    pub CBP: std::string::String,
    pub CDV: std::string::String,
    pub Modal: std::string::String,
    pub DhEmi: TDateTimeUTC,
    pub DCompet: TData,
    pub TpEmis: std::string::String,
    pub VerProc: std::string::String,
    pub TpBPe: TTipoBPeTM,
    pub CFOP: TCFOP,
    pub DhCont: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub XJust: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GCompraGov: std::option::Option<std::boxed::Box<TCompraGovReduzido>>,
    pub IndFornecimento: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TBPeTMInfBPeIde {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            Mod: crate::XmlValue::read_value(&_value["Mod"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NBP: crate::XmlValue::read_value(&_value["NBP"])?,
            CBP: crate::XmlValue::read_value(&_value["CBP"])?,
            CDV: crate::XmlValue::read_value(&_value["CDV"])?,
            Modal: crate::XmlValue::read_value(&_value["Modal"])?,
            DhEmi: crate::XmlValue::read_value(&_value["DhEmi"])?,
            DCompet: crate::XmlValue::read_value(&_value["DCompet"])?,
            TpEmis: crate::XmlValue::read_value(&_value["TpEmis"])?,
            VerProc: crate::XmlValue::read_value(&_value["VerProc"])?,
            TpBPe: crate::XmlValue::read_value(&_value["TpBPe"])?,
            CFOP: crate::XmlValue::read_value(&_value["CFOP"])?,
            DhCont: crate::XmlValue::read_value(&_value["DhCont"])?,
            XJust: crate::XmlValue::read_value(&_value["XJust"])?,
            GCompraGov: crate::XmlValue::read_value(&_value["GCompraGov"])?,
            IndFornecimento: crate::XmlValue::read_value(&_value["IndFornecimento"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CUF".to_owned(), crate::XmlValue::write_value(&self.CUF));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("Mod".to_owned(), crate::XmlValue::write_value(&self.Mod));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NBP".to_owned(), crate::XmlValue::write_value(&self.NBP));
        fields.insert("CBP".to_owned(), crate::XmlValue::write_value(&self.CBP));
        fields.insert("CDV".to_owned(), crate::XmlValue::write_value(&self.CDV));
        fields.insert("Modal".to_owned(), crate::XmlValue::write_value(&self.Modal));
        fields.insert("DhEmi".to_owned(), crate::XmlValue::write_value(&self.DhEmi));
        fields.insert("DCompet".to_owned(), crate::XmlValue::write_value(&self.DCompet));
        fields.insert("TpEmis".to_owned(), crate::XmlValue::write_value(&self.TpEmis));
        fields.insert("VerProc".to_owned(), crate::XmlValue::write_value(&self.VerProc));
        fields.insert("TpBPe".to_owned(), crate::XmlValue::write_value(&self.TpBPe));
        fields.insert("CFOP".to_owned(), crate::XmlValue::write_value(&self.CFOP));
        fields.insert("DhCont".to_owned(), crate::XmlValue::write_value(&self.DhCont));
        fields.insert("XJust".to_owned(), crate::XmlValue::write_value(&self.XJust));
        fields.insert("GCompraGov".to_owned(), crate::XmlValue::write_value(&self.GCompraGov));
        fields.insert("IndFornecimento".to_owned(), crate::XmlValue::write_value(&self.IndFornecimento));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTMInfBPeEmit {
    pub CNPJ: TCNPJ,
    pub IE: std::string::String,
    pub IEST: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub XFant: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IM: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CNAE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CRT: std::string::String,
    pub EnderEmit: TEndeEmi,
    pub TAR: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ISUFEmit: std::option::Option<std::boxed::Box<std::string::String>>,
    pub TpRegimeIBSCBS: std::option::Option<std::boxed::Box<TRegimeIBSCBS>>,
}
impl crate::XmlValue for TBPeTMInfBPeEmit {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            IEST: crate::XmlValue::read_value(&_value["IEST"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            XFant: crate::XmlValue::read_value(&_value["XFant"])?,
            IM: crate::XmlValue::read_value(&_value["IM"])?,
            CNAE: crate::XmlValue::read_value(&_value["CNAE"])?,
            CRT: crate::XmlValue::read_value(&_value["CRT"])?,
            EnderEmit: crate::XmlValue::read_value(&_value["EnderEmit"])?,
            TAR: crate::XmlValue::read_value(&_value["TAR"])?,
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
        fields.insert("IM".to_owned(), crate::XmlValue::write_value(&self.IM));
        fields.insert("CNAE".to_owned(), crate::XmlValue::write_value(&self.CNAE));
        fields.insert("CRT".to_owned(), crate::XmlValue::write_value(&self.CRT));
        fields.insert("EnderEmit".to_owned(), crate::XmlValue::write_value(&self.EnderEmit));
        fields.insert("TAR".to_owned(), crate::XmlValue::write_value(&self.TAR));
        fields.insert("ISUFEmit".to_owned(), crate::XmlValue::write_value(&self.ISUFEmit));
        fields.insert("TpRegimeIBSCBS".to_owned(), crate::XmlValue::write_value(&self.TpRegimeIBSCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTMInfBPeDetBPeTMDetImp {
    pub ICMS: TImp,
    pub InfAdFisco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IBSCBS: std::option::Option<std::boxed::Box<TTribBPe>>,
}
impl crate::XmlValue for TBPeTMInfBPeDetBPeTMDetImp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ICMS: crate::XmlValue::read_value(&_value["ICMS"])?,
            InfAdFisco: crate::XmlValue::read_value(&_value["InfAdFisco"])?,
            IBSCBS: crate::XmlValue::read_value(&_value["IBSCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ICMS".to_owned(), crate::XmlValue::write_value(&self.ICMS));
        fields.insert("InfAdFisco".to_owned(), crate::XmlValue::write_value(&self.InfAdFisco));
        fields.insert("IBSCBS".to_owned(), crate::XmlValue::write_value(&self.IBSCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTMInfBPeDetBPeTMDetComp {
    pub XNome: std::string::String,
    pub QComp: std::string::String,
}
impl crate::XmlValue for TBPeTMInfBPeDetBPeTMDetComp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            QComp: crate::XmlValue::read_value(&_value["QComp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("QComp".to_owned(), crate::XmlValue::write_value(&self.QComp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTMInfBPeDetBPeTMDet {
    pub NViagem: std::string::String,
    pub CMunIni: TCodMunIBGE,
    pub CMunFim: std::option::Option<std::boxed::Box<TCodMunIBGE>>,
    pub NContInicio: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NContFim: std::option::Option<std::boxed::Box<std::string::String>>,
    pub QPass: std::string::String,
    pub VBP: TDec1302,
    pub VBPLiq: std::option::Option<std::boxed::Box<TDec1302>>,
    pub Imp: TBPeTMInfBPeDetBPeTMDetImp,
    pub Comp: std::vec::Vec<TBPeTMInfBPeDetBPeTMDetComp>,
}
impl crate::XmlValue for TBPeTMInfBPeDetBPeTMDet {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NViagem: crate::XmlValue::read_value(&_value["NViagem"])?,
            CMunIni: crate::XmlValue::read_value(&_value["CMunIni"])?,
            CMunFim: crate::XmlValue::read_value(&_value["CMunFim"])?,
            NContInicio: crate::XmlValue::read_value(&_value["NContInicio"])?,
            NContFim: crate::XmlValue::read_value(&_value["NContFim"])?,
            QPass: crate::XmlValue::read_value(&_value["QPass"])?,
            VBP: crate::XmlValue::read_value(&_value["VBP"])?,
            VBPLiq: crate::XmlValue::read_value(&_value["VBPLiq"])?,
            Imp: crate::XmlValue::read_value(&_value["Imp"])?,
            Comp: crate::XmlValue::read_value(&_value["Comp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NViagem".to_owned(), crate::XmlValue::write_value(&self.NViagem));
        fields.insert("CMunIni".to_owned(), crate::XmlValue::write_value(&self.CMunIni));
        fields.insert("CMunFim".to_owned(), crate::XmlValue::write_value(&self.CMunFim));
        fields.insert("NContInicio".to_owned(), crate::XmlValue::write_value(&self.NContInicio));
        fields.insert("NContFim".to_owned(), crate::XmlValue::write_value(&self.NContFim));
        fields.insert("QPass".to_owned(), crate::XmlValue::write_value(&self.QPass));
        fields.insert("VBP".to_owned(), crate::XmlValue::write_value(&self.VBP));
        fields.insert("VBPLiq".to_owned(), crate::XmlValue::write_value(&self.VBPLiq));
        fields.insert("Imp".to_owned(), crate::XmlValue::write_value(&self.Imp));
        fields.insert("Comp".to_owned(), crate::XmlValue::write_value(&self.Comp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTMInfBPeDetBPeTM {
    pub IDEqpCont: std::string::String,
    pub UFIniViagem: TUFSemEX,
    pub UFFimViagem: std::option::Option<std::boxed::Box<TUFSemEX>>,
    pub Placa: std::option::Option<std::boxed::Box<TPlaca>>,
    pub Prefixo: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Det: std::vec::Vec<TBPeTMInfBPeDetBPeTMDet>,
}
impl crate::XmlValue for TBPeTMInfBPeDetBPeTM {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IDEqpCont: crate::XmlValue::read_value(&_value["IDEqpCont"])?,
            UFIniViagem: crate::XmlValue::read_value(&_value["UFIniViagem"])?,
            UFFimViagem: crate::XmlValue::read_value(&_value["UFFimViagem"])?,
            Placa: crate::XmlValue::read_value(&_value["Placa"])?,
            Prefixo: crate::XmlValue::read_value(&_value["Prefixo"])?,
            Det: crate::XmlValue::read_value(&_value["Det"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IDEqpCont".to_owned(), crate::XmlValue::write_value(&self.IDEqpCont));
        fields.insert("UFIniViagem".to_owned(), crate::XmlValue::write_value(&self.UFIniViagem));
        fields.insert("UFFimViagem".to_owned(), crate::XmlValue::write_value(&self.UFFimViagem));
        fields.insert("Placa".to_owned(), crate::XmlValue::write_value(&self.Placa));
        fields.insert("Prefixo".to_owned(), crate::XmlValue::write_value(&self.Prefixo));
        fields.insert("Det".to_owned(), crate::XmlValue::write_value(&self.Det));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTMInfBPeTotalICMSTot {
    pub VBC: TDec1302,
    pub VICMS: TDec1302,
}
impl crate::XmlValue for TBPeTMInfBPeTotalICMSTot {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            VICMS: crate::XmlValue::read_value(&_value["VICMS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("VICMS".to_owned(), crate::XmlValue::write_value(&self.VICMS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTMInfBPeTotal {
    pub QPass: std::string::String,
    pub VBP: TDec1302,
    pub VBPLiq: std::option::Option<std::boxed::Box<TDec1302>>,
    pub ICMSTot: TBPeTMInfBPeTotalICMSTot,
    pub IBSCBSTot: std::option::Option<std::boxed::Box<TIBSCBSTot>>,
    pub VTotDFe: std::option::Option<std::boxed::Box<TDec1302>>,
}
impl crate::XmlValue for TBPeTMInfBPeTotal {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QPass: crate::XmlValue::read_value(&_value["QPass"])?,
            VBP: crate::XmlValue::read_value(&_value["VBP"])?,
            VBPLiq: crate::XmlValue::read_value(&_value["VBPLiq"])?,
            ICMSTot: crate::XmlValue::read_value(&_value["ICMSTot"])?,
            IBSCBSTot: crate::XmlValue::read_value(&_value["IBSCBSTot"])?,
            VTotDFe: crate::XmlValue::read_value(&_value["VTotDFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QPass".to_owned(), crate::XmlValue::write_value(&self.QPass));
        fields.insert("VBP".to_owned(), crate::XmlValue::write_value(&self.VBP));
        fields.insert("VBPLiq".to_owned(), crate::XmlValue::write_value(&self.VBPLiq));
        fields.insert("ICMSTot".to_owned(), crate::XmlValue::write_value(&self.ICMSTot));
        fields.insert("IBSCBSTot".to_owned(), crate::XmlValue::write_value(&self.IBSCBSTot));
        fields.insert("VTotDFe".to_owned(), crate::XmlValue::write_value(&self.VTotDFe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTMInfBPePgtoVinc {
    pub Pgto: std::vec::Vec<TPagamentoRTC>,
}
impl crate::XmlValue for TBPeTMInfBPePgtoVinc {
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
pub struct TBPeTMInfBPeAutXML {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
}
impl crate::XmlValue for TBPeTMInfBPeAutXML {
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
pub struct TBPeTMInfBPeInfAdic {
    pub InfAdFisco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfCpl: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TBPeTMInfBPeInfAdic {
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
pub struct TBPeTMInfBPe {
    pub Versao: TVerBPe,
    pub ID: std::string::String,
    pub Ide: TBPeTMInfBPeIde,
    pub Emit: TBPeTMInfBPeEmit,
    pub DetBPeTM: std::vec::Vec<TBPeTMInfBPeDetBPeTM>,
    pub Total: TBPeTMInfBPeTotal,
    pub PgtoVinc: std::option::Option<std::boxed::Box<TBPeTMInfBPePgtoVinc>>,
    pub AutXML: std::vec::Vec<TBPeTMInfBPeAutXML>,
    pub InfAdic: std::option::Option<std::boxed::Box<TBPeTMInfBPeInfAdic>>,
    pub InfRespTec: std::option::Option<std::boxed::Box<TRespTec>>,
}
impl crate::XmlValue for TBPeTMInfBPe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            Ide: crate::XmlValue::read_value(&_value["Ide"])?,
            Emit: crate::XmlValue::read_value(&_value["Emit"])?,
            DetBPeTM: crate::XmlValue::read_value(&_value["DetBPeTM"])?,
            Total: crate::XmlValue::read_value(&_value["Total"])?,
            PgtoVinc: crate::XmlValue::read_value(&_value["PgtoVinc"])?,
            AutXML: crate::XmlValue::read_value(&_value["AutXML"])?,
            InfAdic: crate::XmlValue::read_value(&_value["InfAdic"])?,
            InfRespTec: crate::XmlValue::read_value(&_value["InfRespTec"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("Ide".to_owned(), crate::XmlValue::write_value(&self.Ide));
        fields.insert("Emit".to_owned(), crate::XmlValue::write_value(&self.Emit));
        fields.insert("DetBPeTM".to_owned(), crate::XmlValue::write_value(&self.DetBPeTM));
        fields.insert("Total".to_owned(), crate::XmlValue::write_value(&self.Total));
        fields.insert("PgtoVinc".to_owned(), crate::XmlValue::write_value(&self.PgtoVinc));
        fields.insert("AutXML".to_owned(), crate::XmlValue::write_value(&self.AutXML));
        fields.insert("InfAdic".to_owned(), crate::XmlValue::write_value(&self.InfAdic));
        fields.insert("InfRespTec".to_owned(), crate::XmlValue::write_value(&self.InfRespTec));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TBPeTM {
    pub InfBPe: TBPeTMInfBPe,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TBPeTM {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfBPe: crate::XmlValue::read_value(&_value["InfBPe"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfBPe".to_owned(), crate::XmlValue::write_value(&self.InfBPe));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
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
pub type TCNPJ = std::string::String;
pub type TCNPJBaseRTC = std::string::String;
pub type TCNPJOpc = std::string::String;
pub type TCNPJRTC = std::string::String;
pub type TCodMunIBGE = std::string::String;
pub type TCodUFIBGE = std::string::String;
pub type TCodUFIBGEEX = std::string::String;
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
pub struct TConsSitBPe {
    pub Versao: TVerConsSitBPe,
    pub TpAmb: TAmb,
    pub XServ: TServ,
    pub ChBPe: TChDFe,
}
impl crate::XmlValue for TConsSitBPe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            XServ: crate::XmlValue::read_value(&_value["XServ"])?,
            ChBPe: crate::XmlValue::read_value(&_value["ChBPe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("XServ".to_owned(), crate::XmlValue::write_value(&self.XServ));
        fields.insert("ChBPe".to_owned(), crate::XmlValue::write_value(&self.ChBPe));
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
pub type TDoc = std::string::String;
pub type TEmail = std::string::String;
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
pub struct TEnviBPe {
    pub Versao: TVerBPe,
    pub IDLote: TIDLote,
    pub BPe: TBPe,
}
impl crate::XmlValue for TEnviBPe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            IDLote: crate::XmlValue::read_value(&_value["IDLote"])?,
            BPe: crate::XmlValue::read_value(&_value["BPe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("IDLote".to_owned(), crate::XmlValue::write_value(&self.IDLote));
        fields.insert("BPe".to_owned(), crate::XmlValue::write_value(&self.BPe));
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
#[derive(Debug, Clone, Default)]
pub struct TEventoInfEventoDetEvento {
    pub VersaoEvento: std::string::String,
    pub Any: std::vec::Vec<RawElement>,
}
impl crate::XmlValue for TEventoInfEventoDetEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VersaoEvento: crate::XmlValue::read_value(&_value["VersaoEvento"])?,
            Any: crate::XmlValue::read_value(&_value["Any"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VersaoEvento".to_owned(), crate::XmlValue::write_value(&self.VersaoEvento));
        fields.insert("Any".to_owned(), crate::XmlValue::write_value(&self.Any));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TEventoInfEvento {
    pub ID: std::string::String,
    pub COrgao: TCOrgaoIBGE,
    pub TpAmb: TAmb,
    pub CNPJ: TCNPJ,
    pub ChBPe: TChDFe,
    pub DhEvento: TDateTimeUTC,
    pub TpEvento: std::string::String,
    pub NSeqEvento: std::string::String,
    pub DetEvento: TEventoInfEventoDetEvento,
}
impl crate::XmlValue for TEventoInfEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            COrgao: crate::XmlValue::read_value(&_value["COrgao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            ChBPe: crate::XmlValue::read_value(&_value["ChBPe"])?,
            DhEvento: crate::XmlValue::read_value(&_value["DhEvento"])?,
            TpEvento: crate::XmlValue::read_value(&_value["TpEvento"])?,
            NSeqEvento: crate::XmlValue::read_value(&_value["NSeqEvento"])?,
            DetEvento: crate::XmlValue::read_value(&_value["DetEvento"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("COrgao".to_owned(), crate::XmlValue::write_value(&self.COrgao));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("ChBPe".to_owned(), crate::XmlValue::write_value(&self.ChBPe));
        fields.insert("DhEvento".to_owned(), crate::XmlValue::write_value(&self.DhEvento));
        fields.insert("TpEvento".to_owned(), crate::XmlValue::write_value(&self.TpEvento));
        fields.insert("NSeqEvento".to_owned(), crate::XmlValue::write_value(&self.NSeqEvento));
        fields.insert("DetEvento".to_owned(), crate::XmlValue::write_value(&self.DetEvento));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TEvento {
    pub Versao: TVerEvento,
    pub InfEvento: TEventoInfEvento,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            InfEvento: crate::XmlValue::read_value(&_value["InfEvento"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("InfEvento".to_owned(), crate::XmlValue::write_value(&self.InfEvento));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
pub type TForPag = std::string::String;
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
pub struct TImp {
    pub ICMS00: std::option::Option<std::boxed::Box<TImpICMS00>>,
    pub ICMS20: std::option::Option<std::boxed::Box<TImpICMS20>>,
    pub ICMS45: std::option::Option<std::boxed::Box<TImpICMS45>>,
    pub ICMS90: std::option::Option<std::boxed::Box<TImpICMS90>>,
    pub ICMSSN: std::option::Option<std::boxed::Box<TImpICMSSN>>,
}
impl crate::XmlValue for TImp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ICMS00: crate::XmlValue::read_value(&_value["ICMS00"])?,
            ICMS20: crate::XmlValue::read_value(&_value["ICMS20"])?,
            ICMS45: crate::XmlValue::read_value(&_value["ICMS45"])?,
            ICMS90: crate::XmlValue::read_value(&_value["ICMS90"])?,
            ICMSSN: crate::XmlValue::read_value(&_value["ICMSSN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ICMS00".to_owned(), crate::XmlValue::write_value(&self.ICMS00));
        fields.insert("ICMS20".to_owned(), crate::XmlValue::write_value(&self.ICMS20));
        fields.insert("ICMS45".to_owned(), crate::XmlValue::write_value(&self.ICMS45));
        fields.insert("ICMS90".to_owned(), crate::XmlValue::write_value(&self.ICMS90));
        fields.insert("ICMSSN".to_owned(), crate::XmlValue::write_value(&self.ICMSSN));
        serde_json::Value::Object(fields)
    }
}
pub type TIndDoacao = std::string::String;
pub type TIndPres = std::string::String;
pub type TJust = std::string::String;
pub type TLatitude = std::string::String;
pub type TLongitude = std::string::String;
pub type TMed = std::string::String;
pub type TModBPe = std::string::String;
pub type TModal = std::string::String;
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
pub type TNSU = std::string::String;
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
#[derive(Debug, Clone, Default)]
pub struct TProcEvento {
    pub Versao: TVerEvento,
    pub IpTransmissor: std::option::Option<std::boxed::Box<TIPv4>>,
    pub NPortaCon: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DhConexao: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub EventoBPe: TEvento,
    pub RetEventoBPe: TRetEvento,
}
impl crate::XmlValue for TProcEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            IpTransmissor: crate::XmlValue::read_value(&_value["IpTransmissor"])?,
            NPortaCon: crate::XmlValue::read_value(&_value["NPortaCon"])?,
            DhConexao: crate::XmlValue::read_value(&_value["DhConexao"])?,
            EventoBPe: crate::XmlValue::read_value(&_value["EventoBPe"])?,
            RetEventoBPe: crate::XmlValue::read_value(&_value["RetEventoBPe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("IpTransmissor".to_owned(), crate::XmlValue::write_value(&self.IpTransmissor));
        fields.insert("NPortaCon".to_owned(), crate::XmlValue::write_value(&self.NPortaCon));
        fields.insert("DhConexao".to_owned(), crate::XmlValue::write_value(&self.DhConexao));
        fields.insert("EventoBPe".to_owned(), crate::XmlValue::write_value(&self.EventoBPe));
        fields.insert("RetEventoBPe".to_owned(), crate::XmlValue::write_value(&self.RetEventoBPe));
        serde_json::Value::Object(fields)
    }
}
pub type TProt = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TProtBPeInfProt {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub TpAmb: TAmb,
    pub VerAplic: TVerAplic,
    pub ChBPe: TChDFe,
    pub DhRecbto: TDateTimeUTC,
    pub NProt: std::option::Option<std::boxed::Box<TProt>>,
    pub DigVal: std::option::Option<std::boxed::Box<DigestValueType>>,
    pub CStat: std::string::String,
    pub XMotivo: TMotivo,
}
impl crate::XmlValue for TProtBPeInfProt {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            ChBPe: crate::XmlValue::read_value(&_value["ChBPe"])?,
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
        fields.insert("ChBPe".to_owned(), crate::XmlValue::write_value(&self.ChBPe));
        fields.insert("DhRecbto".to_owned(), crate::XmlValue::write_value(&self.DhRecbto));
        fields.insert("NProt".to_owned(), crate::XmlValue::write_value(&self.NProt));
        fields.insert("DigVal".to_owned(), crate::XmlValue::write_value(&self.DigVal));
        fields.insert("CStat".to_owned(), crate::XmlValue::write_value(&self.CStat));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TProtBPeInfFisco {
    pub CMsg: std::string::String,
    pub XMsg: TMotivo,
}
impl crate::XmlValue for TProtBPeInfFisco {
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
pub struct TProtBPe {
    pub Versao: TVerBPe,
    pub InfProt: TProtBPeInfProt,
    pub InfFisco: std::option::Option<std::boxed::Box<TProtBPeInfFisco>>,
    pub Signature: std::option::Option<std::boxed::Box<SignatureType>>,
}
impl crate::XmlValue for TProtBPe {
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
#[derive(Debug, Clone, Default)]
pub struct TRetBPe {
    pub Versao: TVerBPe,
    pub TpAmb: TAmb,
    pub CUF: TCodUFIBGE,
    pub VerAplic: TVerAplic,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub ProtBPe: std::option::Option<std::boxed::Box<TProtBPe>>,
}
impl crate::XmlValue for TRetBPe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            ProtBPe: crate::XmlValue::read_value(&_value["ProtBPe"])?,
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
        fields.insert("ProtBPe".to_owned(), crate::XmlValue::write_value(&self.ProtBPe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TRetConsSitBPe {
    pub Versao: TVerConsSitBPe,
    pub TpAmb: TAmb,
    pub VerAplic: TVerAplic,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub CUF: TCodUFIBGE,
    pub ProtBPe: std::vec::Vec<TProtBPe>,
    pub ProcEventoBPe: std::vec::Vec<TProcEvento>,
}
impl crate::XmlValue for TRetConsSitBPe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            ProtBPe: crate::XmlValue::read_value(&_value["ProtBPe"])?,
            ProcEventoBPe: crate::XmlValue::read_value(&_value["ProcEventoBPe"])?,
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
        fields.insert("ProtBPe".to_owned(), crate::XmlValue::write_value(&self.ProtBPe));
        fields.insert("ProcEventoBPe".to_owned(), crate::XmlValue::write_value(&self.ProcEventoBPe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TRetEventoInfEvento {
    pub ID: std::option::Option<std::boxed::Box<std::string::String>>,
    pub TpAmb: TAmb,
    pub VerAplic: TVerAplic,
    pub COrgao: TCOrgaoIBGE,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub ChBPe: std::option::Option<std::boxed::Box<TChDFe>>,
    pub TpEvento: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XEvento: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NSeqEvento: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DhRegEvento: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub NProt: std::option::Option<std::boxed::Box<TProt>>,
}
impl crate::XmlValue for TRetEventoInfEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            COrgao: crate::XmlValue::read_value(&_value["COrgao"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            ChBPe: crate::XmlValue::read_value(&_value["ChBPe"])?,
            TpEvento: crate::XmlValue::read_value(&_value["TpEvento"])?,
            XEvento: crate::XmlValue::read_value(&_value["XEvento"])?,
            NSeqEvento: crate::XmlValue::read_value(&_value["NSeqEvento"])?,
            DhRegEvento: crate::XmlValue::read_value(&_value["DhRegEvento"])?,
            NProt: crate::XmlValue::read_value(&_value["NProt"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("VerAplic".to_owned(), crate::XmlValue::write_value(&self.VerAplic));
        fields.insert("COrgao".to_owned(), crate::XmlValue::write_value(&self.COrgao));
        fields.insert("CStat".to_owned(), crate::XmlValue::write_value(&self.CStat));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        fields.insert("ChBPe".to_owned(), crate::XmlValue::write_value(&self.ChBPe));
        fields.insert("TpEvento".to_owned(), crate::XmlValue::write_value(&self.TpEvento));
        fields.insert("XEvento".to_owned(), crate::XmlValue::write_value(&self.XEvento));
        fields.insert("NSeqEvento".to_owned(), crate::XmlValue::write_value(&self.NSeqEvento));
        fields.insert("DhRegEvento".to_owned(), crate::XmlValue::write_value(&self.DhRegEvento));
        fields.insert("NProt".to_owned(), crate::XmlValue::write_value(&self.NProt));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TRetEvento {
    pub Versao: std::string::String,
    pub InfEvento: TRetEventoInfEvento,
    pub Signature: std::option::Option<std::boxed::Box<SignatureType>>,
}
impl crate::XmlValue for TRetEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            InfEvento: crate::XmlValue::read_value(&_value["InfEvento"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("InfEvento".to_owned(), crate::XmlValue::write_value(&self.InfEvento));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
pub type TSegCodBarra = std::string::String;
pub type TSerie = std::string::String;
pub type TServ = std::string::String;
pub type TStat = std::string::String;
pub type TString = std::string::String;
pub type TStringRTC = std::string::String;
pub type TTime = std::string::String;
pub type TTipoBPe = std::string::String;
pub type TTipoBPeTM = std::string::String;
pub type TTipoOper = std::string::String;
pub type TTipoServ = std::string::String;
pub type TTipoSubstituicao = std::string::String;
pub type TTipoSubstituicaoTA = std::string::String;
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
pub type TUF = std::string::String;
pub type TUFSemEX = std::string::String;
pub type TVerAplic = std::string::String;
pub type TVerBPe = std::string::String;
pub type TVerConsSitBPe = std::string::String;
pub type TVerEvento = std::string::String;
pub type Tano = std::string::String;
pub type TcClassTrib = std::string::String;
pub type TcCredPres = std::string::String;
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
pub struct RetConsSitBPe {
    pub XMLName: std::string::String,
    pub Content: TRetConsSitBPe,
}
impl crate::XmlValue for RetConsSitBPe {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"RetConsSitBPe":[["XMLName","http://www.portalfiscal.inf.br/bpe retConsSitBPe","string",false],["Content","","TRetConsSitBPe",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TALCZFMCBS":[["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/bpe pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/bpe vTribRegCBS","TDec1302RTC",false]],"TALCZFMCBSNFe":[["TpALCZFMCBS","http://www.portalfiscal.inf.br/bpe tpALCZFMCBS","string",false],["NProcSuframa","http://www.portalfiscal.inf.br/bpe nProcSuframa,omitempty","string",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/bpe pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/bpe vTribRegCBS","TDec1302RTC",false]],"TAjusteCompet":[["CompetApur","http://www.portalfiscal.inf.br/bpe competApur","TCompetApur",false],["VIBS","http://www.portalfiscal.inf.br/bpe vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/bpe vCBS","TDec1302RTC",false]],"TBPe":[["InfBPe","http://www.portalfiscal.inf.br/bpe infBPe","TBPeInfBPe",false],["InfBPeSupl","http://www.portalfiscal.inf.br/bpe infBPeSupl","TBPeInfBPeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TBPeInfBPe":[["Versao","versao,attr","TVerBPe",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/bpe ide","TBPeInfBPeIde",false],["Emit","http://www.portalfiscal.inf.br/bpe emit","TBPeInfBPeEmit",false],["Comp","http://www.portalfiscal.inf.br/bpe comp,omitempty","TBPeInfBPeComp",false],["Agencia","http://www.portalfiscal.inf.br/bpe agencia,omitempty","TBPeInfBPeAgencia",false],["InfBPeSub","http://www.portalfiscal.inf.br/bpe infBPeSub,omitempty","TBPeInfBPeInfBPeSub",false],["InfPassagem","http://www.portalfiscal.inf.br/bpe infPassagem","TBPeInfBPeInfPassagem",false],["InfViagem","http://www.portalfiscal.inf.br/bpe infViagem,omitempty","TBPeInfBPeInfViagem",true],["InfValorBPe","http://www.portalfiscal.inf.br/bpe infValorBPe","TBPeInfBPeInfValorBPe",false],["Imp","http://www.portalfiscal.inf.br/bpe imp","TBPeInfBPeImp",false],["Pag","http://www.portalfiscal.inf.br/bpe pag,omitempty","TBPeInfBPePag",true],["PgtoVinc","http://www.portalfiscal.inf.br/bpe pgtoVinc,omitempty","TBPeInfBPePgtoVinc",false],["AutXML","http://www.portalfiscal.inf.br/bpe autXML,omitempty","TBPeInfBPeAutXML",true],["InfAdic","http://www.portalfiscal.inf.br/bpe infAdic,omitempty","TBPeInfBPeInfAdic",false],["InfRespTec","http://www.portalfiscal.inf.br/bpe infRespTec,omitempty","TRespTec",false]],"TBPeInfBPeAgencia":[["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ","TCNPJOpc",false],["EnderAgencia","http://www.portalfiscal.inf.br/bpe enderAgencia","TEndereco",false]],"TBPeInfBPeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/bpe CPF,omitempty","TCPF",false]],"TBPeInfBPeComp":[["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/bpe CPF,omitempty","TCPF",false],["IDEstrangeiro","http://www.portalfiscal.inf.br/bpe idEstrangeiro,omitempty","string",false],["IE","http://www.portalfiscal.inf.br/bpe IE,omitempty","string",false],["EnderComp","http://www.portalfiscal.inf.br/bpe enderComp","TEndereco",false]],"TBPeInfBPeEmit":[["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ","TCNPJ",false],["IE","http://www.portalfiscal.inf.br/bpe IE","string",false],["IEST","http://www.portalfiscal.inf.br/bpe IEST,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["XFant","http://www.portalfiscal.inf.br/bpe xFant,omitempty","string",false],["IM","http://www.portalfiscal.inf.br/bpe IM,omitempty","string",false],["CNAE","http://www.portalfiscal.inf.br/bpe CNAE,omitempty","string",false],["CRT","http://www.portalfiscal.inf.br/bpe CRT","string",false],["EnderEmit","http://www.portalfiscal.inf.br/bpe enderEmit","TEndeEmi",false],["TAR","http://www.portalfiscal.inf.br/bpe TAR,omitempty","string",false],["ISUFEmit","http://www.portalfiscal.inf.br/bpe ISUFEmit,omitempty","string",false],["TpRegimeIBSCBS","http://www.portalfiscal.inf.br/bpe tpRegimeIBSCBS,omitempty","TRegimeIBSCBS",false]],"TBPeInfBPeIde":[["CUF","http://www.portalfiscal.inf.br/bpe cUF","TCodUFIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["Mod","http://www.portalfiscal.inf.br/bpe mod","TModBPe",false],["Serie","http://www.portalfiscal.inf.br/bpe serie","string",false],["NBP","http://www.portalfiscal.inf.br/bpe nBP","TNF",false],["CBP","http://www.portalfiscal.inf.br/bpe cBP","string",false],["CDV","http://www.portalfiscal.inf.br/bpe cDV","string",false],["Modal","http://www.portalfiscal.inf.br/bpe modal","string",false],["DhEmi","http://www.portalfiscal.inf.br/bpe dhEmi","TDateTimeUTC",false],["TpEmis","http://www.portalfiscal.inf.br/bpe tpEmis","string",false],["VerProc","http://www.portalfiscal.inf.br/bpe verProc","string",false],["TpBPe","http://www.portalfiscal.inf.br/bpe tpBPe","string",false],["IndPres","http://www.portalfiscal.inf.br/bpe indPres","TIndPres",false],["UFIni","http://www.portalfiscal.inf.br/bpe UFIni","TUFSemEX",false],["CMunIni","http://www.portalfiscal.inf.br/bpe cMunIni","TCodMunIBGE",false],["UFFim","http://www.portalfiscal.inf.br/bpe UFFim","TUF",false],["CMunFim","http://www.portalfiscal.inf.br/bpe cMunFim","TCodMunIBGE",false],["DhCont","http://www.portalfiscal.inf.br/bpe dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/bpe xJust,omitempty","string",false],["GCompraGov","http://www.portalfiscal.inf.br/bpe gCompraGov,omitempty","TCompraGovReduzido",false],["GMultaJuros","http://www.portalfiscal.inf.br/bpe gMultaJuros,omitempty","TBPeInfBPeIdeGMultaJuros",false]],"TBPeInfBPeIdeGMultaJuros":[["ChBPeRef","http://www.portalfiscal.inf.br/bpe chBPeRef","TChDFe",false]],"TBPeInfBPeImp":[["ICMS","http://www.portalfiscal.inf.br/bpe ICMS","TImp",false],["VTotTrib","http://www.portalfiscal.inf.br/bpe vTotTrib,omitempty","TDec1302",false],["InfAdFisco","http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty","string",false],["ICMSUFFim","http://www.portalfiscal.inf.br/bpe ICMSUFFim,omitempty","TBPeInfBPeImpICMSUFFim",false],["IBSCBS","http://www.portalfiscal.inf.br/bpe IBSCBS,omitempty","TTribBPe",false],["VTotDFe","http://www.portalfiscal.inf.br/bpe vTotDFe,omitempty","TDec1302",false]],"TBPeInfBPeImpICMSUFFim":[["VBCUFFim","http://www.portalfiscal.inf.br/bpe vBCUFFim","TDec1302",false],["PFCPUFFim","http://www.portalfiscal.inf.br/bpe pFCPUFFim","TDec0302",false],["PICMSUFFim","http://www.portalfiscal.inf.br/bpe pICMSUFFim","TDec0302",false],["PICMSInter","http://www.portalfiscal.inf.br/bpe pICMSInter","TDec0302",false],["VFCPUFFim","http://www.portalfiscal.inf.br/bpe vFCPUFFim","TDec1302",false],["VICMSUFFim","http://www.portalfiscal.inf.br/bpe vICMSUFFim","TDec1302",false],["VICMSUFIni","http://www.portalfiscal.inf.br/bpe vICMSUFIni","TDec1302",false]],"TBPeInfBPeInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/bpe infCpl,omitempty","string",false]],"TBPeInfBPeInfBPeSub":[["ChBPe","http://www.portalfiscal.inf.br/bpe chBPe","TChDFe",false],["TpSub","http://www.portalfiscal.inf.br/bpe tpSub","TTipoSubstituicao",false]],"TBPeInfBPeInfPassagem":[["CLocOrig","http://www.portalfiscal.inf.br/bpe cLocOrig","string",false],["XLocOrig","http://www.portalfiscal.inf.br/bpe xLocOrig","string",false],["CLocDest","http://www.portalfiscal.inf.br/bpe cLocDest","string",false],["XLocDest","http://www.portalfiscal.inf.br/bpe xLocDest","string",false],["DhEmb","http://www.portalfiscal.inf.br/bpe dhEmb","TDateTimeUTC",false],["DhValidade","http://www.portalfiscal.inf.br/bpe dhValidade","TDateTimeUTC",false],["InfPassageiro","http://www.portalfiscal.inf.br/bpe infPassageiro,omitempty","TBPeInfBPeInfPassagemInfPassageiro",false]],"TBPeInfBPeInfPassagemInfPassageiro":[["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["CPF","http://www.portalfiscal.inf.br/bpe CPF,omitempty","TCPF",false],["TpDoc","http://www.portalfiscal.inf.br/bpe tpDoc","TDoc",false],["NDoc","http://www.portalfiscal.inf.br/bpe nDoc","string",false],["XDoc","http://www.portalfiscal.inf.br/bpe xDoc,omitempty","string",false],["DNasc","http://www.portalfiscal.inf.br/bpe dNasc,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/bpe fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/bpe email,omitempty","TEmail",false]],"TBPeInfBPeInfValorBPe":[["VBP","http://www.portalfiscal.inf.br/bpe vBP","TDec1302",false],["VBPLiq","http://www.portalfiscal.inf.br/bpe vBPLiq,omitempty","TDec1302",false],["VDesconto","http://www.portalfiscal.inf.br/bpe vDesconto","TDec1302",false],["VPgto","http://www.portalfiscal.inf.br/bpe vPgto","TDec1302",false],["VTroco","http://www.portalfiscal.inf.br/bpe vTroco","TDec1302",false],["TpDesconto","http://www.portalfiscal.inf.br/bpe tpDesconto,omitempty","string",false],["XDesconto","http://www.portalfiscal.inf.br/bpe xDesconto,omitempty","string",false],["CDesconto","http://www.portalfiscal.inf.br/bpe cDesconto,omitempty","string",false],["Comp","http://www.portalfiscal.inf.br/bpe Comp,omitempty","TBPeInfBPeInfValorBPeComp",true]],"TBPeInfBPeInfValorBPeComp":[["TpComp","http://www.portalfiscal.inf.br/bpe tpComp","string",false],["VComp","http://www.portalfiscal.inf.br/bpe vComp","TDec1302",false]],"TBPeInfBPeInfViagem":[["CPercurso","http://www.portalfiscal.inf.br/bpe cPercurso","string",false],["XPercurso","http://www.portalfiscal.inf.br/bpe xPercurso","string",false],["TpViagem","http://www.portalfiscal.inf.br/bpe tpViagem","string",false],["TpServ","http://www.portalfiscal.inf.br/bpe tpServ","string",false],["TpAcomodacao","http://www.portalfiscal.inf.br/bpe tpAcomodacao","string",false],["TpTrecho","http://www.portalfiscal.inf.br/bpe tpTrecho","string",false],["DhViagem","http://www.portalfiscal.inf.br/bpe dhViagem","TDateTimeUTC",false],["DhConexao","http://www.portalfiscal.inf.br/bpe dhConexao,omitempty","TDateTimeUTC",false],["Prefixo","http://www.portalfiscal.inf.br/bpe prefixo,omitempty","string",false],["Poltrona","http://www.portalfiscal.inf.br/bpe poltrona,omitempty","string",false],["Plataforma","http://www.portalfiscal.inf.br/bpe plataforma,omitempty","string",false],["InfTravessia","http://www.portalfiscal.inf.br/bpe infTravessia,omitempty","TBPeInfBPeInfViagemInfTravessia",false]],"TBPeInfBPeInfViagemInfTravessia":[["TpVeiculo","http://www.portalfiscal.inf.br/bpe tpVeiculo","string",false],["SitVeiculo","http://www.portalfiscal.inf.br/bpe sitVeiculo","string",false]],"TBPeInfBPePag":[["TPag","http://www.portalfiscal.inf.br/bpe tPag","string",false],["XPag","http://www.portalfiscal.inf.br/bpe xPag,omitempty","string",false],["NDocPag","http://www.portalfiscal.inf.br/bpe nDocPag,omitempty","string",false],["VPag","http://www.portalfiscal.inf.br/bpe vPag","TDec1302",false],["Card","http://www.portalfiscal.inf.br/bpe card,omitempty","TBPeInfBPePagCard",false]],"TBPeInfBPePagCard":[["TpIntegra","http://www.portalfiscal.inf.br/bpe tpIntegra","string",false],["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ,omitempty","TCNPJ",false],["TBand","http://www.portalfiscal.inf.br/bpe tBand,omitempty","string",false],["XBand","http://www.portalfiscal.inf.br/bpe xBand,omitempty","string",false],["CAut","http://www.portalfiscal.inf.br/bpe cAut,omitempty","string",false],["NsuTrans","http://www.portalfiscal.inf.br/bpe nsuTrans,omitempty","string",false],["NsuHost","http://www.portalfiscal.inf.br/bpe nsuHost,omitempty","string",false],["NParcelas","http://www.portalfiscal.inf.br/bpe nParcelas,omitempty","string",false],["InfAdCard","http://www.portalfiscal.inf.br/bpe infAdCard,omitempty","string",false]],"TBPeInfBPePgtoVinc":[["Pgto","http://www.portalfiscal.inf.br/bpe pgto,omitempty","TPagamentoRTC",true]],"TBPeInfBPeSupl":[["QRCodBPe","http://www.portalfiscal.inf.br/bpe qrCodBPe","string",false],["BoardPassBPe","http://www.portalfiscal.inf.br/bpe boardPassBPe,omitempty","string",false]],"TBPeTA":[["InfBPe","http://www.portalfiscal.inf.br/bpe infBPe","TBPeTAInfBPe",false],["InfBPeSupl","http://www.portalfiscal.inf.br/bpe infBPeSupl","TBPeTAInfBPeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TBPeTAInfBPe":[["Versao","versao,attr","TVerBPe",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/bpe ide","TBPeTAInfBPeIde",false],["Emit","http://www.portalfiscal.inf.br/bpe emit","TBPeTAInfBPeEmit",false],["Comp","http://www.portalfiscal.inf.br/bpe comp,omitempty","TBPeTAInfBPeComp",false],["Agencia","http://www.portalfiscal.inf.br/bpe agencia,omitempty","TBPeTAInfBPeAgencia",false],["InfBPeSub","http://www.portalfiscal.inf.br/bpe infBPeSub,omitempty","TBPeTAInfBPeInfBPeSub",false],["InfPassagem","http://www.portalfiscal.inf.br/bpe infPassagem","TBPeTAInfBPeInfPassagem",false],["InfViagem","http://www.portalfiscal.inf.br/bpe infViagem,omitempty","TBPeTAInfBPeInfViagem",true],["InfValorBPe","http://www.portalfiscal.inf.br/bpe infValorBPe,omitempty","TBPeTAInfBPeInfValorBPe",false],["Imp","http://www.portalfiscal.inf.br/bpe imp,omitempty","TBPeTAInfBPeImp",false],["Pag","http://www.portalfiscal.inf.br/bpe pag,omitempty","TBPeTAInfBPePag",true],["PgtoVinc","http://www.portalfiscal.inf.br/bpe pgtoVinc,omitempty","TBPeTAInfBPePgtoVinc",false],["InfBPeVinculado","http://www.portalfiscal.inf.br/bpe infBPeVinculado,omitempty","TBPeTAInfBPeInfBPeVinculado",false],["AutXML","http://www.portalfiscal.inf.br/bpe autXML,omitempty","TBPeTAInfBPeAutXML",true],["InfAdic","http://www.portalfiscal.inf.br/bpe infAdic,omitempty","TBPeTAInfBPeInfAdic",false],["InfRespTec","http://www.portalfiscal.inf.br/bpe infRespTec,omitempty","TRespTec",false]],"TBPeTAInfBPeAgencia":[["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ","TCNPJOpc",false],["EnderAgencia","http://www.portalfiscal.inf.br/bpe enderAgencia","TEndereco",false]],"TBPeTAInfBPeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/bpe CPF,omitempty","TCPF",false]],"TBPeTAInfBPeComp":[["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/bpe CPF,omitempty","TCPF",false],["IDEstrangeiro","http://www.portalfiscal.inf.br/bpe idEstrangeiro,omitempty","string",false],["IE","http://www.portalfiscal.inf.br/bpe IE,omitempty","string",false],["EnderComp","http://www.portalfiscal.inf.br/bpe enderComp,omitempty","TEndereco",false]],"TBPeTAInfBPeEmit":[["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ","TCNPJ",false],["IE","http://www.portalfiscal.inf.br/bpe IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["XFant","http://www.portalfiscal.inf.br/bpe xFant,omitempty","string",false],["CRT","http://www.portalfiscal.inf.br/bpe CRT","string",false],["EnderEmit","http://www.portalfiscal.inf.br/bpe enderEmit","TEndeEmi",false],["ISUFEmit","http://www.portalfiscal.inf.br/bpe ISUFEmit,omitempty","string",false],["TpRegimeIBSCBS","http://www.portalfiscal.inf.br/bpe tpRegimeIBSCBS,omitempty","TRegimeIBSCBS",false]],"TBPeTAInfBPeIde":[["CUF","http://www.portalfiscal.inf.br/bpe cUF","TCodUFIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["Mod","http://www.portalfiscal.inf.br/bpe mod","TModBPe",false],["Serie","http://www.portalfiscal.inf.br/bpe serie","string",false],["NBP","http://www.portalfiscal.inf.br/bpe nBP","TNF",false],["CBP","http://www.portalfiscal.inf.br/bpe cBP","string",false],["CDV","http://www.portalfiscal.inf.br/bpe cDV","string",false],["Modal","http://www.portalfiscal.inf.br/bpe modal","string",false],["DhEmi","http://www.portalfiscal.inf.br/bpe dhEmi","TDateTimeUTC",false],["TpEmis","http://www.portalfiscal.inf.br/bpe tpEmis","string",false],["VerProc","http://www.portalfiscal.inf.br/bpe verProc","string",false],["TpBPe","http://www.portalfiscal.inf.br/bpe tpBPe","string",false],["TpCompra","http://www.portalfiscal.inf.br/bpe tpCompra","string",false],["IndPres","http://www.portalfiscal.inf.br/bpe indPres","TIndPres",false],["UFIni","http://www.portalfiscal.inf.br/bpe UFIni","TUFSemEX",false],["CMunIni","http://www.portalfiscal.inf.br/bpe cMunIni","TCodMunIBGE",false],["UFFim","http://www.portalfiscal.inf.br/bpe UFFim","TUF",false],["CMunFim","http://www.portalfiscal.inf.br/bpe cMunFim","TCodMunIBGE",false],["DhCont","http://www.portalfiscal.inf.br/bpe dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/bpe xJust,omitempty","string",false],["NroBPIATA","http://www.portalfiscal.inf.br/bpe nroBPIATA,omitempty","string",false],["GCompraGov","http://www.portalfiscal.inf.br/bpe gCompraGov,omitempty","TCompraGovReduzido",false],["GMultaJuros","http://www.portalfiscal.inf.br/bpe gMultaJuros,omitempty","TBPeTAInfBPeIdeGMultaJuros",false]],"TBPeTAInfBPeIdeGMultaJuros":[["ChBPeRef","http://www.portalfiscal.inf.br/bpe chBPeRef","TChDFe",false]],"TBPeTAInfBPeImp":[["IBSCBS","http://www.portalfiscal.inf.br/bpe IBSCBS","TTribBPe",false],["VINSSRet","http://www.portalfiscal.inf.br/bpe vINSSRet,omitempty","TDec1302",false],["VTotTrib","http://www.portalfiscal.inf.br/bpe vTotTrib,omitempty","TDec1302",false],["InfAdFisco","http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty","string",false],["VTotDFe","http://www.portalfiscal.inf.br/bpe vTotDFe","TDec1302",false]],"TBPeTAInfBPeInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/bpe infCpl,omitempty","string",false]],"TBPeTAInfBPeInfBPeSub":[["ChBPe","http://www.portalfiscal.inf.br/bpe chBPe","TChDFe",false],["TpSub","http://www.portalfiscal.inf.br/bpe tpSub","TTipoSubstituicaoTA",false]],"TBPeTAInfBPeInfBPeVinculado":[["ChBPeMultiplo","http://www.portalfiscal.inf.br/bpe chBPeMultiplo","TChDFe",false]],"TBPeTAInfBPeInfPassagem":[["DhEmb","http://www.portalfiscal.inf.br/bpe dhEmb","TDateTimeUTC",false],["DhValidade","http://www.portalfiscal.inf.br/bpe dhValidade","TDateTimeUTC",false],["InfPassageiro","http://www.portalfiscal.inf.br/bpe infPassageiro,omitempty","TBPeTAInfBPeInfPassagemInfPassageiro",false]],"TBPeTAInfBPeInfPassagemInfPassageiro":[["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["CPF","http://www.portalfiscal.inf.br/bpe CPF,omitempty","TCPF",false],["TpDoc","http://www.portalfiscal.inf.br/bpe tpDoc","TDoc",false],["NDoc","http://www.portalfiscal.inf.br/bpe nDoc","string",false],["XDoc","http://www.portalfiscal.inf.br/bpe xDoc,omitempty","string",false],["DNasc","http://www.portalfiscal.inf.br/bpe dNasc,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/bpe fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/bpe email,omitempty","TEmail",false]],"TBPeTAInfBPeInfValorBPe":[["VBP","http://www.portalfiscal.inf.br/bpe vBP","TDec1302",false],["VBPLiq","http://www.portalfiscal.inf.br/bpe vBPLiq,omitempty","TDec1302",false],["VDesconto","http://www.portalfiscal.inf.br/bpe vDesconto","TDec1302",false],["VPgto","http://www.portalfiscal.inf.br/bpe vPgto","TDec1302",false],["VTroco","http://www.portalfiscal.inf.br/bpe vTroco","TDec1302",false],["TpDesconto","http://www.portalfiscal.inf.br/bpe tpDesconto,omitempty","string",false],["XDesconto","http://www.portalfiscal.inf.br/bpe xDesconto,omitempty","string",false],["CDesconto","http://www.portalfiscal.inf.br/bpe cDesconto,omitempty","string",false],["Comp","http://www.portalfiscal.inf.br/bpe Comp,omitempty","TBPeTAInfBPeInfValorBPeComp",true]],"TBPeTAInfBPeInfValorBPeComp":[["TpComp","http://www.portalfiscal.inf.br/bpe tpComp","string",false],["VComp","http://www.portalfiscal.inf.br/bpe vComp","TDec1302",false]],"TBPeTAInfBPeInfViagem":[["NroVoo","http://www.portalfiscal.inf.br/bpe nroVoo","string",false],["SiglaCiaOperVoo","http://www.portalfiscal.inf.br/bpe SiglaCiaOperVoo","string",false],["TpViagem","http://www.portalfiscal.inf.br/bpe tpViagem","string",false],["CAeroOrig","http://www.portalfiscal.inf.br/bpe cAeroOrig","string",false],["CAeroDest","http://www.portalfiscal.inf.br/bpe cAeroDest","string",false],["TpServ","http://www.portalfiscal.inf.br/bpe tpServ","string",false],["TpAcomodacao","http://www.portalfiscal.inf.br/bpe tpAcomodacao","string",false],["TpTrecho","http://www.portalfiscal.inf.br/bpe tpTrecho","string",false],["DhViagem","http://www.portalfiscal.inf.br/bpe dhViagem","TDateTimeUTC",false],["DhConexao","http://www.portalfiscal.inf.br/bpe dhConexao,omitempty","TDateTimeUTC",false]],"TBPeTAInfBPePag":[["TPag","http://www.portalfiscal.inf.br/bpe tPag","string",false],["XPag","http://www.portalfiscal.inf.br/bpe xPag,omitempty","string",false],["NDocPag","http://www.portalfiscal.inf.br/bpe nDocPag,omitempty","string",false],["VPag","http://www.portalfiscal.inf.br/bpe vPag","TDec1302",false],["Card","http://www.portalfiscal.inf.br/bpe card,omitempty","TBPeTAInfBPePagCard",false]],"TBPeTAInfBPePagCard":[["TpIntegra","http://www.portalfiscal.inf.br/bpe tpIntegra","string",false],["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ,omitempty","TCNPJ",false],["TBand","http://www.portalfiscal.inf.br/bpe tBand,omitempty","string",false],["XBand","http://www.portalfiscal.inf.br/bpe xBand,omitempty","string",false],["CAut","http://www.portalfiscal.inf.br/bpe cAut,omitempty","string",false],["NsuTrans","http://www.portalfiscal.inf.br/bpe nsuTrans,omitempty","string",false],["NsuHost","http://www.portalfiscal.inf.br/bpe nsuHost,omitempty","string",false],["NParcelas","http://www.portalfiscal.inf.br/bpe nParcelas,omitempty","string",false],["InfAdCard","http://www.portalfiscal.inf.br/bpe infAdCard,omitempty","string",false]],"TBPeTAInfBPePgtoVinc":[["Pgto","http://www.portalfiscal.inf.br/bpe pgto,omitempty","TPagamentoRTC",true]],"TBPeTAInfBPeSupl":[["QRCodBPe","http://www.portalfiscal.inf.br/bpe qrCodBPe","string",false]],"TBPeTM":[["InfBPe","http://www.portalfiscal.inf.br/bpe infBPe","TBPeTMInfBPe",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TBPeTMInfBPe":[["Versao","versao,attr","TVerBPe",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/bpe ide","TBPeTMInfBPeIde",false],["Emit","http://www.portalfiscal.inf.br/bpe emit","TBPeTMInfBPeEmit",false],["DetBPeTM","http://www.portalfiscal.inf.br/bpe detBPeTM,omitempty","TBPeTMInfBPeDetBPeTM",true],["Total","http://www.portalfiscal.inf.br/bpe total","TBPeTMInfBPeTotal",false],["PgtoVinc","http://www.portalfiscal.inf.br/bpe pgtoVinc,omitempty","TBPeTMInfBPePgtoVinc",false],["AutXML","http://www.portalfiscal.inf.br/bpe autXML,omitempty","TBPeTMInfBPeAutXML",true],["InfAdic","http://www.portalfiscal.inf.br/bpe infAdic,omitempty","TBPeTMInfBPeInfAdic",false],["InfRespTec","http://www.portalfiscal.inf.br/bpe infRespTec,omitempty","TRespTec",false]],"TBPeTMInfBPeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/bpe CPF,omitempty","TCPF",false]],"TBPeTMInfBPeDetBPeTM":[["IDEqpCont","idEqpCont,attr","string",false],["UFIniViagem","http://www.portalfiscal.inf.br/bpe UFIniViagem","TUFSemEX",false],["UFFimViagem","http://www.portalfiscal.inf.br/bpe UFFimViagem,omitempty","TUFSemEX",false],["Placa","http://www.portalfiscal.inf.br/bpe placa,omitempty","TPlaca",false],["Prefixo","http://www.portalfiscal.inf.br/bpe prefixo,omitempty","string",false],["Det","http://www.portalfiscal.inf.br/bpe det,omitempty","TBPeTMInfBPeDetBPeTMDet",true]],"TBPeTMInfBPeDetBPeTMDet":[["NViagem","nViagem,attr","string",false],["CMunIni","http://www.portalfiscal.inf.br/bpe cMunIni","TCodMunIBGE",false],["CMunFim","http://www.portalfiscal.inf.br/bpe cMunFim,omitempty","TCodMunIBGE",false],["NContInicio","http://www.portalfiscal.inf.br/bpe nContInicio,omitempty","string",false],["NContFim","http://www.portalfiscal.inf.br/bpe nContFim,omitempty","string",false],["QPass","http://www.portalfiscal.inf.br/bpe qPass","string",false],["VBP","http://www.portalfiscal.inf.br/bpe vBP","TDec1302",false],["VBPLiq","http://www.portalfiscal.inf.br/bpe vBPLiq,omitempty","TDec1302",false],["Imp","http://www.portalfiscal.inf.br/bpe imp","TBPeTMInfBPeDetBPeTMDetImp",false],["Comp","http://www.portalfiscal.inf.br/bpe Comp,omitempty","TBPeTMInfBPeDetBPeTMDetComp",true]],"TBPeTMInfBPeDetBPeTMDetComp":[["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["QComp","http://www.portalfiscal.inf.br/bpe qComp","string",false]],"TBPeTMInfBPeDetBPeTMDetImp":[["ICMS","http://www.portalfiscal.inf.br/bpe ICMS","TImp",false],["InfAdFisco","http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty","string",false],["IBSCBS","http://www.portalfiscal.inf.br/bpe IBSCBS,omitempty","TTribBPe",false]],"TBPeTMInfBPeEmit":[["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ","TCNPJ",false],["IE","http://www.portalfiscal.inf.br/bpe IE","string",false],["IEST","http://www.portalfiscal.inf.br/bpe IEST,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["XFant","http://www.portalfiscal.inf.br/bpe xFant,omitempty","string",false],["IM","http://www.portalfiscal.inf.br/bpe IM,omitempty","string",false],["CNAE","http://www.portalfiscal.inf.br/bpe CNAE,omitempty","string",false],["CRT","http://www.portalfiscal.inf.br/bpe CRT","string",false],["EnderEmit","http://www.portalfiscal.inf.br/bpe enderEmit","TEndeEmi",false],["TAR","http://www.portalfiscal.inf.br/bpe TAR,omitempty","string",false],["ISUFEmit","http://www.portalfiscal.inf.br/bpe ISUFEmit,omitempty","string",false],["TpRegimeIBSCBS","http://www.portalfiscal.inf.br/bpe tpRegimeIBSCBS,omitempty","TRegimeIBSCBS",false]],"TBPeTMInfBPeIde":[["CUF","http://www.portalfiscal.inf.br/bpe cUF","TCodUFIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["Mod","http://www.portalfiscal.inf.br/bpe mod","TModBPe",false],["Serie","http://www.portalfiscal.inf.br/bpe serie","string",false],["NBP","http://www.portalfiscal.inf.br/bpe nBP","TNF",false],["CBP","http://www.portalfiscal.inf.br/bpe cBP","string",false],["CDV","http://www.portalfiscal.inf.br/bpe cDV","string",false],["Modal","http://www.portalfiscal.inf.br/bpe modal","string",false],["DhEmi","http://www.portalfiscal.inf.br/bpe dhEmi","TDateTimeUTC",false],["DCompet","http://www.portalfiscal.inf.br/bpe dCompet","TData",false],["TpEmis","http://www.portalfiscal.inf.br/bpe tpEmis","string",false],["VerProc","http://www.portalfiscal.inf.br/bpe verProc","string",false],["TpBPe","http://www.portalfiscal.inf.br/bpe tpBPe","TTipoBPeTM",false],["CFOP","http://www.portalfiscal.inf.br/bpe CFOP","TCFOP",false],["DhCont","http://www.portalfiscal.inf.br/bpe dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/bpe xJust,omitempty","string",false],["GCompraGov","http://www.portalfiscal.inf.br/bpe gCompraGov,omitempty","TCompraGovReduzido",false],["IndFornecimento","http://www.portalfiscal.inf.br/bpe indFornecimento,omitempty","string",false]],"TBPeTMInfBPeInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/bpe infCpl,omitempty","string",false]],"TBPeTMInfBPePgtoVinc":[["Pgto","http://www.portalfiscal.inf.br/bpe pgto,omitempty","TPagamentoRTC",true]],"TBPeTMInfBPeTotal":[["QPass","http://www.portalfiscal.inf.br/bpe qPass","string",false],["VBP","http://www.portalfiscal.inf.br/bpe vBP","TDec1302",false],["VBPLiq","http://www.portalfiscal.inf.br/bpe vBPLiq,omitempty","TDec1302",false],["ICMSTot","http://www.portalfiscal.inf.br/bpe ICMSTot","TBPeTMInfBPeTotalICMSTot",false],["IBSCBSTot","http://www.portalfiscal.inf.br/bpe IBSCBSTot,omitempty","TIBSCBSTot",false],["VTotDFe","http://www.portalfiscal.inf.br/bpe vTotDFe,omitempty","TDec1302",false]],"TBPeTMInfBPeTotalICMSTot":[["VBC","http://www.portalfiscal.inf.br/bpe vBC","TDec1302",false],["VICMS","http://www.portalfiscal.inf.br/bpe vICMS","TDec1302",false]],"TCIBS":[["VBC","http://www.portalfiscal.inf.br/bpe vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/bpe gIBSUF","TCIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/bpe gIBSMun","TCIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/bpe vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/bpe gCBS","TCIBSGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/bpe gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/bpe gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSGCBS":[["PCBS","http://www.portalfiscal.inf.br/bpe pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/bpe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/bpe gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/bpe gALCZFMCBS,omitempty","TALCZFMCBS",false],["VCBS","http://www.portalfiscal.inf.br/bpe vCBS","TDec1302RTC",false]],"TCIBSGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/bpe pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/bpe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/bpe gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/bpe vIBSMun","TDec1302RTC",false]],"TCIBSGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/bpe pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/bpe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/bpe gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/bpe vIBSUF","TDec1302RTC",false]],"TCIBSNFe":[["VBC","http://www.portalfiscal.inf.br/bpe vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/bpe gIBSUF","TCIBSNFeGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/bpe gIBSMun","TCIBSNFeGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/bpe vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/bpe gCBS","TCIBSNFeGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/bpe gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/bpe gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSNFeGCBS":[["PCBS","http://www.portalfiscal.inf.br/bpe pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/bpe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/bpe gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/bpe gALCZFMCBS,omitempty","TALCZFMCBSNFe",false],["VCBS","http://www.portalfiscal.inf.br/bpe vCBS","TDec1302RTC",false]],"TCIBSNFeGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/bpe pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/bpe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/bpe gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/bpe vIBSMun","TDec1302RTC",false]],"TCIBSNFeGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/bpe pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/bpe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/bpe gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/bpe vIBSUF","TDec1302RTC",false]],"TCompraGov":[["TpEnteGov","http://www.portalfiscal.inf.br/bpe tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/bpe pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/bpe tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/bpe refDFeAnt,omitempty","TChDFeRTC",true]],"TCompraGovReduzido":[["TpEnteGov","http://www.portalfiscal.inf.br/bpe tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/bpe pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/bpe tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/bpe refDFeAnt,omitempty","TChDFeRTC",true]],"TConsSitBPe":[["Versao","versao,attr","TVerConsSitBPe",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["XServ","http://www.portalfiscal.inf.br/bpe xServ","TServ",false],["ChBPe","http://www.portalfiscal.inf.br/bpe chBPe","TChDFe",false]],"TCredPres":[["PCredPres","http://www.portalfiscal.inf.br/bpe pCredPres","TDec030204RTC",false],["VCredPres","http://www.portalfiscal.inf.br/bpe vCredPres,omitempty","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/bpe vCredPresCondSus,omitempty","TDec1302RTC",false]],"TCredPresIBSZFM":[["CompetApur","http://www.portalfiscal.inf.br/bpe competApur","TCompetApur",false],["TpCredPresIBSZFM","http://www.portalfiscal.inf.br/bpe tpCredPresIBSZFM","TTpCredPresIBSZFM",false],["VCredPresIBSZFM","http://www.portalfiscal.inf.br/bpe vCredPresIBSZFM","TDec1302RTC",false]],"TCredPresOper":[["VBCCredPres","http://www.portalfiscal.inf.br/bpe vBCCredPres","TDec1302RTC",false],["CCredPres","http://www.portalfiscal.inf.br/bpe cCredPres","TcCredPres",false],["GIBSCredPres","http://www.portalfiscal.inf.br/bpe gIBSCredPres,omitempty","TCredPres",false],["GCBSCredPres","http://www.portalfiscal.inf.br/bpe gCBSCredPres,omitempty","TCredPres",false]],"TDevTrib":[["PDevTrib","http://www.portalfiscal.inf.br/bpe pDevTrib,omitempty","TDec030204RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/bpe vDevTrib","TDec1302RTC",false]],"TDif":[["PDif","http://www.portalfiscal.inf.br/bpe pDif","TDec030204RTC",false],["VDif","http://www.portalfiscal.inf.br/bpe vDif","TDec1302RTC",false]],"TEndeEmi":[["XLgr","http://www.portalfiscal.inf.br/bpe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/bpe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/bpe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/bpe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/bpe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/bpe xMun","string",false],["CEP","http://www.portalfiscal.inf.br/bpe CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/bpe UF","TUFSemEX",false],["Fone","http://www.portalfiscal.inf.br/bpe fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/bpe email,omitempty","TEmail",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/bpe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/bpe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/bpe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/bpe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/bpe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/bpe xMun","string",false],["CEP","http://www.portalfiscal.inf.br/bpe CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/bpe UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/bpe cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/bpe xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/bpe fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/bpe email,omitempty","TEmail",false]],"TEnviBPe":[["Versao","versao,attr","TVerBPe",false],["IDLote","http://www.portalfiscal.inf.br/bpe idLote","TIDLote",false],["BPe","http://www.portalfiscal.inf.br/bpe BPe","TBPe",false]],"TEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/bpe vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/bpe vCBSEstCred","TDec1302RTC",false]],"TEvento":[["Versao","versao,attr","TVerEvento",false],["InfEvento","http://www.portalfiscal.inf.br/bpe infEvento","TEventoInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TEventoInfEvento":[["ID","Id,attr","string",false],["COrgao","http://www.portalfiscal.inf.br/bpe cOrgao","TCOrgaoIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ","TCNPJ",false],["ChBPe","http://www.portalfiscal.inf.br/bpe chBPe","TChDFe",false],["DhEvento","http://www.portalfiscal.inf.br/bpe dhEvento","TDateTimeUTC",false],["TpEvento","http://www.portalfiscal.inf.br/bpe tpEvento","string",false],["NSeqEvento","http://www.portalfiscal.inf.br/bpe nSeqEvento","string",false],["DetEvento","http://www.portalfiscal.inf.br/bpe detEvento","TEventoInfEventoDetEvento",false]],"TEventoInfEventoDetEvento":[["VersaoEvento","versaoEvento,attr","string",false],["Any",",any","RawElement",true]],"TIBSCBSMonoTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/bpe vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/bpe gIBS,omitempty","TIBSCBSMonoTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/bpe gCBS,omitempty","TIBSCBSMonoTotGCBS",false],["GMono","http://www.portalfiscal.inf.br/bpe gMono,omitempty","TIBSCBSMonoTotGMono",false],["GEstornoCred","http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty","TIBSCBSMonoTotGEstornoCred",false]],"TIBSCBSMonoTotGCBS":[["VDif","http://www.portalfiscal.inf.br/bpe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/bpe vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/bpe vCBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/bpe vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/bpe vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/bpe vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/bpe vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/bpe gIBSUF","TIBSCBSMonoTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/bpe gIBSMun","TIBSCBSMonoTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/bpe vIBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/bpe vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/bpe vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/bpe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/bpe vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/bpe vIBSMun","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/bpe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/bpe vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/bpe vIBSUF","TDec1302RTC",false]],"TIBSCBSMonoTotGMono":[["VIBSMono","http://www.portalfiscal.inf.br/bpe vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/bpe vCBSMono","TDec1302RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/bpe vIBSMonoReten","TDec1302RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/bpe vCBSMonoReten","TDec1302RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/bpe vIBSMonoRet","TDec1302RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/bpe vCBSMonoRet","TDec1302RTC",false]],"TIBSCBSTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/bpe vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/bpe gIBS","TIBSCBSTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/bpe gCBS","TIBSCBSTotGCBS",false],["GTribSN","http://www.portalfiscal.inf.br/bpe gTribSN,omitempty","TIBSCBSTotGTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty","TIBSCBSTotGEstornoCred",false]],"TIBSCBSTotGCBS":[["VDif","http://www.portalfiscal.inf.br/bpe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/bpe vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/bpe vCBS","TDec1302RTC",false]],"TIBSCBSTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/bpe vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/bpe vCBSEstCred","TDec1302RTC",false]],"TIBSCBSTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/bpe gIBSUF","TIBSCBSTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/bpe gIBSMun","TIBSCBSTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/bpe vIBS","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/bpe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/bpe vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/bpe vIBSMun","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/bpe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/bpe vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/bpe vIBSUF","TDec1302RTC",false]],"TIBSCBSTotGTribSN":[["VIBSSN","http://www.portalfiscal.inf.br/bpe vIBSSN","TDec1302RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/bpe vCBSSN","TDec1302RTC",false]],"TIS":[["CSTIS","http://www.portalfiscal.inf.br/bpe CSTIS","TCST",false],["CClassTribIS","http://www.portalfiscal.inf.br/bpe cClassTribIS","TcClassTrib",false],["VBCIS","http://www.portalfiscal.inf.br/bpe vBCIS,omitempty","TDec1302RTC",false],["PIS","http://www.portalfiscal.inf.br/bpe pIS,omitempty","TDec030204RTC",false],["AdRemIS","http://www.portalfiscal.inf.br/bpe adRemIS,omitempty","TDec030204RTC",false],["UTrib","http://www.portalfiscal.inf.br/bpe uTrib,omitempty","string",false],["QTrib","http://www.portalfiscal.inf.br/bpe qTrib,omitempty","TDec1104OpRTC",false],["VIS","http://www.portalfiscal.inf.br/bpe vIS,omitempty","TDec1302RTC",false]],"TISTot":[["VIS","http://www.portalfiscal.inf.br/bpe vIS","TDec1302RTC",false]],"TImp":[["ICMS00","http://www.portalfiscal.inf.br/bpe ICMS00,omitempty","TImpICMS00",false],["ICMS20","http://www.portalfiscal.inf.br/bpe ICMS20,omitempty","TImpICMS20",false],["ICMS45","http://www.portalfiscal.inf.br/bpe ICMS45,omitempty","TImpICMS45",false],["ICMS90","http://www.portalfiscal.inf.br/bpe ICMS90,omitempty","TImpICMS90",false],["ICMSSN","http://www.portalfiscal.inf.br/bpe ICMSSN,omitempty","TImpICMSSN",false]],"TImpICMS00":[["CST","http://www.portalfiscal.inf.br/bpe CST","string",false],["VBC","http://www.portalfiscal.inf.br/bpe vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/bpe pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/bpe vICMS","TDec1302",false]],"TImpICMS20":[["CST","http://www.portalfiscal.inf.br/bpe CST","string",false],["PRedBC","http://www.portalfiscal.inf.br/bpe pRedBC","TDec0302Opc",false],["VBC","http://www.portalfiscal.inf.br/bpe vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/bpe pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/bpe vICMS","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/bpe vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/bpe cBenef,omitempty","string",false]],"TImpICMS45":[["CST","http://www.portalfiscal.inf.br/bpe CST","string",false],["VICMSDeson","http://www.portalfiscal.inf.br/bpe vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/bpe cBenef,omitempty","string",false]],"TImpICMS90":[["CST","http://www.portalfiscal.inf.br/bpe CST","string",false],["PRedBC","http://www.portalfiscal.inf.br/bpe pRedBC,omitempty","TDec0302Opc",false],["VBC","http://www.portalfiscal.inf.br/bpe vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/bpe pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/bpe vICMS","TDec1302",false],["VCred","http://www.portalfiscal.inf.br/bpe vCred,omitempty","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/bpe vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/bpe cBenef,omitempty","string",false]],"TImpICMSSN":[["CST","http://www.portalfiscal.inf.br/bpe CST","string",false],["IndSN","http://www.portalfiscal.inf.br/bpe indSN","string",false]],"TMonofasia":[["GMonoPadrao","http://www.portalfiscal.inf.br/bpe gMonoPadrao,omitempty","TMonofasiaGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/bpe gMonoReten,omitempty","TMonofasiaGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/bpe gMonoRet,omitempty","TMonofasiaGMonoRet",false],["GMonoDif","http://www.portalfiscal.inf.br/bpe gMonoDif,omitempty","TMonofasiaGMonoDif",false],["VTotIBSMonoItem","http://www.portalfiscal.inf.br/bpe vTotIBSMonoItem","TDec1302RTC",false],["VTotCBSMonoItem","http://www.portalfiscal.inf.br/bpe vTotCBSMonoItem","TDec1302RTC",false]],"TMonofasiaGMonoDif":[["PDifIBS","http://www.portalfiscal.inf.br/bpe pDifIBS","TDec030204RTC",false],["VIBSMonoDif","http://www.portalfiscal.inf.br/bpe vIBSMonoDif","TDec1302RTC",false],["PDifCBS","http://www.portalfiscal.inf.br/bpe pDifCBS","TDec030204RTC",false],["VCBSMonoDif","http://www.portalfiscal.inf.br/bpe vCBSMonoDif","TDec1302RTC",false]],"TMonofasiaGMonoPadrao":[["QBCMono","http://www.portalfiscal.inf.br/bpe qBCMono","TDec1104RTC",false],["AdRemIBS","http://www.portalfiscal.inf.br/bpe adRemIBS","TDec030204RTC",false],["AdRemCBS","http://www.portalfiscal.inf.br/bpe adRemCBS","TDec030204RTC",false],["VIBSMono","http://www.portalfiscal.inf.br/bpe vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/bpe vCBSMono","TDec1302RTC",false]],"TMonofasiaGMonoRet":[["QBCMonoRet","http://www.portalfiscal.inf.br/bpe qBCMonoRet","TDec1104RTC",false],["AdRemIBSRet","http://www.portalfiscal.inf.br/bpe adRemIBSRet","TDec030204RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/bpe vIBSMonoRet","TDec1302RTC",false],["AdRemCBSRet","http://www.portalfiscal.inf.br/bpe adRemCBSRet","TDec030204RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/bpe vCBSMonoRet","TDec1302RTC",false]],"TMonofasiaGMonoReten":[["QBCMonoReten","http://www.portalfiscal.inf.br/bpe qBCMonoReten","TDec1104RTC",false],["AdRemIBSReten","http://www.portalfiscal.inf.br/bpe adRemIBSReten","TDec030204RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/bpe vIBSMonoReten","TDec1302RTC",false],["AdRemCBSReten","http://www.portalfiscal.inf.br/bpe adRemCBSReten","TDec030204RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/bpe vCBSMonoReten","TDec1302RTC",false]],"TPagRef":[["RefDFe","http://www.portalfiscal.inf.br/bpe refDFe,omitempty","TChDFeRTC",true]],"TPagamentoRTC":[["NPag","nPag,attr","string",false],["IDTransacao","idTransacao,attr","string",false],["TpMeioPgto","http://www.portalfiscal.inf.br/bpe tpMeioPgto","string",false],["CNPJReceb","http://www.portalfiscal.inf.br/bpe CNPJReceb","TCNPJRTC",false],["CNPJBasePSP","http://www.portalfiscal.inf.br/bpe CNPJBasePSP","TCNPJBaseRTC",false]],"TProcEvento":[["Versao","versao,attr","TVerEvento",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","TDateTimeUTC",false],["EventoBPe","http://www.portalfiscal.inf.br/bpe eventoBPe","TEvento",false],["RetEventoBPe","http://www.portalfiscal.inf.br/bpe retEventoBPe","TRetEvento",false]],"TProtBPe":[["Versao","versao,attr","TVerBPe",false],["InfProt","http://www.portalfiscal.inf.br/bpe infProt","TProtBPeInfProt",false],["InfFisco","http://www.portalfiscal.inf.br/bpe infFisco,omitempty","TProtBPeInfFisco",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtBPeInfFisco":[["CMsg","http://www.portalfiscal.inf.br/bpe cMsg","string",false],["XMsg","http://www.portalfiscal.inf.br/bpe xMsg","TMotivo",false]],"TProtBPeInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/bpe verAplic","TVerAplic",false],["ChBPe","http://www.portalfiscal.inf.br/bpe chBPe","TChDFe",false],["DhRecbto","http://www.portalfiscal.inf.br/bpe dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/bpe nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/bpe digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/bpe cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/bpe xMotivo","TMotivo",false]],"TRed":[["PRedAliq","http://www.portalfiscal.inf.br/bpe pRedAliq","TDec030204RTC",false],["PAliqEfet","http://www.portalfiscal.inf.br/bpe pAliqEfet","TDec030204RTC",false]],"TRespTec":[["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ","TCNPJ",false],["XContato","http://www.portalfiscal.inf.br/bpe xContato","string",false],["Email","http://www.portalfiscal.inf.br/bpe email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/bpe fone","string",false],["IDCSRT","http://www.portalfiscal.inf.br/bpe idCSRT,omitempty","string",false],["HashCSRT","http://www.portalfiscal.inf.br/bpe hashCSRT,omitempty","string",false]],"TRetBPe":[["Versao","versao,attr","TVerBPe",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/bpe cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/bpe verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/bpe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/bpe xMotivo","TMotivo",false],["ProtBPe","http://www.portalfiscal.inf.br/bpe protBPe,omitempty","TProtBPe",false]],"TRetConsSitBPe":[["Versao","versao,attr","TVerConsSitBPe",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/bpe verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/bpe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/bpe xMotivo","TMotivo",false],["CUF","http://www.portalfiscal.inf.br/bpe cUF","TCodUFIBGE",false],["ProtBPe","http://www.portalfiscal.inf.br/bpe protBPe,omitempty","TProtBPe",true],["ProcEventoBPe","http://www.portalfiscal.inf.br/bpe procEventoBPe,omitempty","TProcEvento",true]],"TRetEvento":[["Versao","versao,attr","string",false],["InfEvento","http://www.portalfiscal.inf.br/bpe infEvento","TRetEventoInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TRetEventoInfEvento":[["ID","Id,attr,omitempty","string",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/bpe verAplic","TVerAplic",false],["COrgao","http://www.portalfiscal.inf.br/bpe cOrgao","TCOrgaoIBGE",false],["CStat","http://www.portalfiscal.inf.br/bpe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/bpe xMotivo","TMotivo",false],["ChBPe","http://www.portalfiscal.inf.br/bpe chBPe,omitempty","TChDFe",false],["TpEvento","http://www.portalfiscal.inf.br/bpe tpEvento,omitempty","string",false],["XEvento","http://www.portalfiscal.inf.br/bpe xEvento,omitempty","string",false],["NSeqEvento","http://www.portalfiscal.inf.br/bpe nSeqEvento,omitempty","string",false],["DhRegEvento","http://www.portalfiscal.inf.br/bpe dhRegEvento,omitempty","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/bpe nProt,omitempty","TProt",false]],"TTotalSN":[["VRBSNTot","http://www.portalfiscal.inf.br/bpe vRBSNTot","TDec1302RTC",false],["VIBSSNTot","http://www.portalfiscal.inf.br/bpe vIBSSNTot,omitempty","TDec1302RTC",false],["VIBSSNtotPendSusp","http://www.portalfiscal.inf.br/bpe vIBSSNtotPendSusp,omitempty","TDec1302RTC",false],["VCBSSNTot","http://www.portalfiscal.inf.br/bpe vCBSSNTot,omitempty","TDec1302RTC",false],["VCBSSNtotPendSusp","http://www.portalfiscal.inf.br/bpe vCBSSNtotPendSusp,omitempty","TDec1302RTC",false]],"TTransfCred":[["VIBS","http://www.portalfiscal.inf.br/bpe vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/bpe vCBS","TDec1302RTC",false]],"TTribBPe":[["CST","http://www.portalfiscal.inf.br/bpe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/bpe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/bpe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/bpe gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty","TEstornoCred",false]],"TTribCTe":[["CST","http://www.portalfiscal.inf.br/bpe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/bpe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/bpe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/bpe gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty","TEstornoCred",false]],"TTribCompraGov":[["PAliqIBSUF","http://www.portalfiscal.inf.br/bpe pAliqIBSUF","TDec030204RTC",false],["VTribIBSUF","http://www.portalfiscal.inf.br/bpe vTribIBSUF","TDec1302RTC",false],["PAliqIBSMun","http://www.portalfiscal.inf.br/bpe pAliqIBSMun","TDec030204RTC",false],["VTribIBSMun","http://www.portalfiscal.inf.br/bpe vTribIBSMun","TDec1302RTC",false],["PAliqCBS","http://www.portalfiscal.inf.br/bpe pAliqCBS","TDec030204RTC",false],["VTribCBS","http://www.portalfiscal.inf.br/bpe vTribCBS","TDec1302RTC",false]],"TTribItemSN":[["NItem","nItem,attr","string",false],["VRBSNItem","http://www.portalfiscal.inf.br/bpe vRBSNItem","TDec1302RTC",false],["TpRBSN","http://www.portalfiscal.inf.br/bpe tpRBSN","TRBSN",false],["PIBSSN","http://www.portalfiscal.inf.br/bpe pIBSSN,omitempty","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/bpe vIBSSN,omitempty","TDec1302RTC",false],["PCBSSN","http://www.portalfiscal.inf.br/bpe pCBSSN,omitempty","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/bpe vCBSSN,omitempty","TDec1302RTC",false],["VIBSPendSusp","http://www.portalfiscal.inf.br/bpe vIBSPendSusp,omitempty","TDec1302RTC",false],["VCBSPendSusp","http://www.portalfiscal.inf.br/bpe vCBSPendSusp,omitempty","TDec1302RTC",false]],"TTribNF3e":[["CST","http://www.portalfiscal.inf.br/bpe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/bpe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/bpe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFAg":[["CST","http://www.portalfiscal.inf.br/bpe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/bpe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/bpe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/bpe gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFCe":[["CST","http://www.portalfiscal.inf.br/bpe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/bpe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/bpe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/bpe gIBSCBSMono,omitempty","TMonofasia",false]],"TTribNFCom":[["CST","http://www.portalfiscal.inf.br/bpe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/bpe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/bpe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/bpe gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFGas":[["CST","http://www.portalfiscal.inf.br/bpe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/bpe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/bpe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFe":[["CST","http://www.portalfiscal.inf.br/bpe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/bpe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/bpe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/bpe gIBSCBSMono,omitempty","TMonofasia",false],["GTransfCred","http://www.portalfiscal.inf.br/bpe gTransfCred,omitempty","TTransfCred",false],["GAjusteCompet","http://www.portalfiscal.inf.br/bpe gAjusteCompet,omitempty","TAjusteCompet",false],["GEstornoCred","http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty","TEstornoCred",false],["GCredPresOper","http://www.portalfiscal.inf.br/bpe gCredPresOper,omitempty","TCredPresOper",false],["GCredPresIBSZFM","http://www.portalfiscal.inf.br/bpe gCredPresIBSZFM,omitempty","TCredPresIBSZFM",false]],"TTribRegular":[["CSTReg","http://www.portalfiscal.inf.br/bpe CSTReg","TCST",false],["CClassTribReg","http://www.portalfiscal.inf.br/bpe cClassTribReg","TcClassTrib",false],["PAliqEfetRegIBSUF","http://www.portalfiscal.inf.br/bpe pAliqEfetRegIBSUF","TDec030204RTC",false],["VTribRegIBSUF","http://www.portalfiscal.inf.br/bpe vTribRegIBSUF","TDec1302RTC",false],["PAliqEfetRegIBSMun","http://www.portalfiscal.inf.br/bpe pAliqEfetRegIBSMun","TDec030204RTC",false],["VTribRegIBSMun","http://www.portalfiscal.inf.br/bpe vTribRegIBSMun","TDec1302RTC",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/bpe pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/bpe vTribRegCBS","TDec1302RTC",false]],"TTribSN":[["GIBSSN","http://www.portalfiscal.inf.br/bpe gIBSSN,omitempty","TTribSNGIBSSN",false],["GCBSSN","http://www.portalfiscal.inf.br/bpe gCBSSN,omitempty","TTribSNGCBSSN",false]],"TTribSNGCBSSN":[["PCBSSN","http://www.portalfiscal.inf.br/bpe pCBSSN","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/bpe vCBSSN","TDec1302RTC",false]],"TTribSNGIBSSN":[["PIBSSN","http://www.portalfiscal.inf.br/bpe pIBSSN","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/bpe vIBSSN","TDec1302RTC",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]}"##;
