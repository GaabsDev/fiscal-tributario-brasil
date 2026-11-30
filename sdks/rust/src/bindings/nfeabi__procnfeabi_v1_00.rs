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
pub struct GTorna {
    pub VTorna: TDec1302,
    pub ImovelTorna: std::vec::Vec<TImovel>,
}
impl crate::XmlValue for GTorna {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VTorna: crate::XmlValue::read_value(&_value["VTorna"])?,
            ImovelTorna: crate::XmlValue::read_value(&_value["ImovelTorna"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VTorna".to_owned(), crate::XmlValue::write_value(&self.VTorna));
        fields.insert("ImovelTorna".to_owned(), crate::XmlValue::write_value(&self.ImovelTorna));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TAdquirente {
    pub NAdquir: std::string::String,
    pub IndDeclarante: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub XNome: std::string::String,
    pub EnderAdquirente: TEndereco,
    pub PAquisicao: std::option::Option<std::boxed::Box<TDec0304>>,
    pub IndContrib: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TAdquirente {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NAdquir: crate::XmlValue::read_value(&_value["NAdquir"])?,
            IndDeclarante: crate::XmlValue::read_value(&_value["IndDeclarante"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            EnderAdquirente: crate::XmlValue::read_value(&_value["EnderAdquirente"])?,
            PAquisicao: crate::XmlValue::read_value(&_value["PAquisicao"])?,
            IndContrib: crate::XmlValue::read_value(&_value["IndContrib"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NAdquir".to_owned(), crate::XmlValue::write_value(&self.NAdquir));
        fields.insert("IndDeclarante".to_owned(), crate::XmlValue::write_value(&self.IndDeclarante));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("EnderAdquirente".to_owned(), crate::XmlValue::write_value(&self.EnderAdquirente));
        fields.insert("PAquisicao".to_owned(), crate::XmlValue::write_value(&self.PAquisicao));
        fields.insert("IndContrib".to_owned(), crate::XmlValue::write_value(&self.IndContrib));
        serde_json::Value::Object(fields)
    }
}
pub type TAmb = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TAutXML {
    pub NAutXML: String,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
}
impl crate::XmlValue for TAutXML {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NAutXML: crate::XmlValue::read_value(&_value["NAutXML"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NAutXML".to_owned(), crate::XmlValue::write_value(&self.NAutXML));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        serde_json::Value::Object(fields)
    }
}
pub type TCOrgaoIBGE = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TCadastroImovel {
    pub CCIB: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IndIPTU: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NIPTU: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IndINCRA: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NINCRA: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IndRIP: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NRIP: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TCadastroImovel {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CCIB: crate::XmlValue::read_value(&_value["CCIB"])?,
            IndIPTU: crate::XmlValue::read_value(&_value["IndIPTU"])?,
            NIPTU: crate::XmlValue::read_value(&_value["NIPTU"])?,
            IndINCRA: crate::XmlValue::read_value(&_value["IndINCRA"])?,
            NINCRA: crate::XmlValue::read_value(&_value["NINCRA"])?,
            IndRIP: crate::XmlValue::read_value(&_value["IndRIP"])?,
            NRIP: crate::XmlValue::read_value(&_value["NRIP"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CCIB".to_owned(), crate::XmlValue::write_value(&self.CCIB));
        fields.insert("IndIPTU".to_owned(), crate::XmlValue::write_value(&self.IndIPTU));
        fields.insert("NIPTU".to_owned(), crate::XmlValue::write_value(&self.NIPTU));
        fields.insert("IndINCRA".to_owned(), crate::XmlValue::write_value(&self.IndINCRA));
        fields.insert("NINCRA".to_owned(), crate::XmlValue::write_value(&self.NINCRA));
        fields.insert("IndRIP".to_owned(), crate::XmlValue::write_value(&self.IndRIP));
        fields.insert("NRIP".to_owned(), crate::XmlValue::write_value(&self.NRIP));
        serde_json::Value::Object(fields)
    }
}
pub type TChDFe = std::string::String;
pub type TChNFeABI = std::string::String;
pub type TCNPJ = std::string::String;
pub type TCNPJOpc = std::string::String;
pub type TCNPJVar = std::string::String;
pub type TCodMunIBGE = std::string::String;
pub type TCodUFIBGE = std::string::String;
pub type TCodUFIBGEEX = std::string::String;
pub type TCPF = std::string::String;
pub type TCPFVar = std::string::String;
pub type TData = std::string::String;
pub type TDate = std::string::String;
pub type TDateTimeUTC = std::string::String;
pub type TDec0302 = std::string::String;
pub type TDec0302Opc = std::string::String;
pub type TDec03020303 = std::string::String;
pub type TDec030204 = std::string::String;
pub type TDec0302a04 = std::string::String;
pub type TDec0302a04Max100 = std::string::String;
pub type TDec0302a04Opc = std::string::String;
pub type TDec0303 = std::string::String;
pub type TDec0303Opc = std::string::String;
pub type TDec0304 = std::string::String;
pub type TDec04020408 = std::string::String;
pub type TDec0503 = std::string::String;
pub type TDec0702 = std::string::String;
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
pub struct TDetPagImovel {
    pub NDetPag: std::string::String,
    pub TPag: std::string::String,
    pub XPag: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VPag: TDec1302,
}
impl crate::XmlValue for TDetPagImovel {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NDetPag: crate::XmlValue::read_value(&_value["NDetPag"])?,
            TPag: crate::XmlValue::read_value(&_value["TPag"])?,
            XPag: crate::XmlValue::read_value(&_value["XPag"])?,
            VPag: crate::XmlValue::read_value(&_value["VPag"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NDetPag".to_owned(), crate::XmlValue::write_value(&self.NDetPag));
        fields.insert("TPag".to_owned(), crate::XmlValue::write_value(&self.TPag));
        fields.insert("XPag".to_owned(), crate::XmlValue::write_value(&self.XPag));
        fields.insert("VPag".to_owned(), crate::XmlValue::write_value(&self.VPag));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TDetPagIncorpLote {
    pub NDetPag: String,
    pub TParcela: std::string::String,
    pub NParcela: std::string::String,
    pub XParcela: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TDetPagIncorpLote {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NDetPag: crate::XmlValue::read_value(&_value["NDetPag"])?,
            TParcela: crate::XmlValue::read_value(&_value["TParcela"])?,
            NParcela: crate::XmlValue::read_value(&_value["NParcela"])?,
            XParcela: crate::XmlValue::read_value(&_value["XParcela"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NDetPag".to_owned(), crate::XmlValue::write_value(&self.NDetPag));
        fields.insert("TParcela".to_owned(), crate::XmlValue::write_value(&self.TParcela));
        fields.insert("NParcela".to_owned(), crate::XmlValue::write_value(&self.NParcela));
        fields.insert("XParcela".to_owned(), crate::XmlValue::write_value(&self.XParcela));
        serde_json::Value::Object(fields)
    }
}
pub type TEmail = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TEmit {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub XNome: std::string::String,
    pub XFant: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderEmit: TEndereco,
    pub TpEmit: std::string::String,
}
impl crate::XmlValue for TEmit {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            XFant: crate::XmlValue::read_value(&_value["XFant"])?,
            EnderEmit: crate::XmlValue::read_value(&_value["EnderEmit"])?,
            TpEmit: crate::XmlValue::read_value(&_value["TpEmit"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("XFant".to_owned(), crate::XmlValue::write_value(&self.XFant));
        fields.insert("EnderEmit".to_owned(), crate::XmlValue::write_value(&self.EnderEmit));
        fields.insert("TpEmit".to_owned(), crate::XmlValue::write_value(&self.TpEmit));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TEndereco {
    pub XLgr: std::string::String,
    pub Nro: std::string::String,
    pub XCpl: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XBairro: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CMun: std::string::String,
    pub XMun: std::string::String,
    pub UF: std::string::String,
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
#[derive(Debug, Clone, Default)]
pub struct TGCBS {
    pub PCBS: TDec0304,
    pub GRed: TGRed,
    pub VCBS: TDec1302,
}
impl crate::XmlValue for TGCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PCBS: crate::XmlValue::read_value(&_value["PCBS"])?,
            GRed: crate::XmlValue::read_value(&_value["GRed"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PCBS".to_owned(), crate::XmlValue::write_value(&self.PCBS));
        fields.insert("GRed".to_owned(), crate::XmlValue::write_value(&self.GRed));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGCBSTransic {
    pub PCBS: TDec0304,
    pub VCBS: TDec1302,
}
impl crate::XmlValue for TGCBSTransic {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PCBS: crate::XmlValue::read_value(&_value["PCBS"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PCBS".to_owned(), crate::XmlValue::write_value(&self.PCBS));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGCompraGov {
    pub TpEnteGov: std::string::String,
    pub PRedutor: TDec030204,
    pub TpOperGov: std::string::String,
}
impl crate::XmlValue for TGCompraGov {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpEnteGov: crate::XmlValue::read_value(&_value["TpEnteGov"])?,
            PRedutor: crate::XmlValue::read_value(&_value["PRedutor"])?,
            TpOperGov: crate::XmlValue::read_value(&_value["TpOperGov"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpEnteGov".to_owned(), crate::XmlValue::write_value(&self.TpEnteGov));
        fields.insert("PRedutor".to_owned(), crate::XmlValue::write_value(&self.PRedutor));
        fields.insert("TpOperGov".to_owned(), crate::XmlValue::write_value(&self.TpOperGov));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGCont {
    pub DhCont: TDateTimeUTC,
    pub XJust: std::string::String,
}
impl crate::XmlValue for TGCont {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            DhCont: crate::XmlValue::read_value(&_value["DhCont"])?,
            XJust: crate::XmlValue::read_value(&_value["XJust"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("DhCont".to_owned(), crate::XmlValue::write_value(&self.DhCont));
        fields.insert("XJust".to_owned(), crate::XmlValue::write_value(&self.XJust));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGEstornoCred {
    pub VIBSEstCred: TDec1302,
    pub VCBSEstCred: TDec1302,
}
impl crate::XmlValue for TGEstornoCred {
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
pub struct TGExigSusp {
    pub TpSusp: std::string::String,
    pub NProcesso: std::string::String,
}
impl crate::XmlValue for TGExigSusp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpSusp: crate::XmlValue::read_value(&_value["TpSusp"])?,
            NProcesso: crate::XmlValue::read_value(&_value["NProcesso"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpSusp".to_owned(), crate::XmlValue::write_value(&self.TpSusp));
        fields.insert("NProcesso".to_owned(), crate::XmlValue::write_value(&self.NProcesso));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGIBSCBS {
    pub GInfPagAntecip: std::option::Option<std::boxed::Box<TGInfPagAntecip>>,
    pub VOperacIndiv: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VTornaIndiv: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VRedAjusteIndiv: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VRedSocialIndiv: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VBC: TDec1302,
    pub GIBSUF: TGIBSUF,
    pub GIBSMun: TGIBSMun,
    pub GCBS: TGCBS,
    pub GTribCompraGov: std::option::Option<std::boxed::Box<TGTribCompraGov>>,
}
impl crate::XmlValue for TGIBSCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GInfPagAntecip: crate::XmlValue::read_value(&_value["GInfPagAntecip"])?,
            VOperacIndiv: crate::XmlValue::read_value(&_value["VOperacIndiv"])?,
            VTornaIndiv: crate::XmlValue::read_value(&_value["VTornaIndiv"])?,
            VRedAjusteIndiv: crate::XmlValue::read_value(&_value["VRedAjusteIndiv"])?,
            VRedSocialIndiv: crate::XmlValue::read_value(&_value["VRedSocialIndiv"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            GIBSUF: crate::XmlValue::read_value(&_value["GIBSUF"])?,
            GIBSMun: crate::XmlValue::read_value(&_value["GIBSMun"])?,
            GCBS: crate::XmlValue::read_value(&_value["GCBS"])?,
            GTribCompraGov: crate::XmlValue::read_value(&_value["GTribCompraGov"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GInfPagAntecip".to_owned(), crate::XmlValue::write_value(&self.GInfPagAntecip));
        fields.insert("VOperacIndiv".to_owned(), crate::XmlValue::write_value(&self.VOperacIndiv));
        fields.insert("VTornaIndiv".to_owned(), crate::XmlValue::write_value(&self.VTornaIndiv));
        fields.insert("VRedAjusteIndiv".to_owned(), crate::XmlValue::write_value(&self.VRedAjusteIndiv));
        fields.insert("VRedSocialIndiv".to_owned(), crate::XmlValue::write_value(&self.VRedSocialIndiv));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("GIBSUF".to_owned(), crate::XmlValue::write_value(&self.GIBSUF));
        fields.insert("GIBSMun".to_owned(), crate::XmlValue::write_value(&self.GIBSMun));
        fields.insert("GCBS".to_owned(), crate::XmlValue::write_value(&self.GCBS));
        fields.insert("GTribCompraGov".to_owned(), crate::XmlValue::write_value(&self.GTribCompraGov));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGIBSCBSTransic {
    pub CNPJIncImob: TCNPJ,
    pub DtRecUni: std::option::Option<std::boxed::Box<TDate>>,
    pub VRecRecebRET: TDec1302,
    pub VRecFinRET: TDec1302,
    pub VRecTotal: TDec1302,
    pub VBC: TDec1302,
    pub GIBSUF: TGIBSUFTransic,
    pub GIBSMun: TGIBSMunTransic,
    pub GCBS: TGCBSTransic,
}
impl crate::XmlValue for TGIBSCBSTransic {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJIncImob: crate::XmlValue::read_value(&_value["CNPJIncImob"])?,
            DtRecUni: crate::XmlValue::read_value(&_value["DtRecUni"])?,
            VRecRecebRET: crate::XmlValue::read_value(&_value["VRecRecebRET"])?,
            VRecFinRET: crate::XmlValue::read_value(&_value["VRecFinRET"])?,
            VRecTotal: crate::XmlValue::read_value(&_value["VRecTotal"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            GIBSUF: crate::XmlValue::read_value(&_value["GIBSUF"])?,
            GIBSMun: crate::XmlValue::read_value(&_value["GIBSMun"])?,
            GCBS: crate::XmlValue::read_value(&_value["GCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJIncImob".to_owned(), crate::XmlValue::write_value(&self.CNPJIncImob));
        fields.insert("DtRecUni".to_owned(), crate::XmlValue::write_value(&self.DtRecUni));
        fields.insert("VRecRecebRET".to_owned(), crate::XmlValue::write_value(&self.VRecRecebRET));
        fields.insert("VRecFinRET".to_owned(), crate::XmlValue::write_value(&self.VRecFinRET));
        fields.insert("VRecTotal".to_owned(), crate::XmlValue::write_value(&self.VRecTotal));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("GIBSUF".to_owned(), crate::XmlValue::write_value(&self.GIBSUF));
        fields.insert("GIBSMun".to_owned(), crate::XmlValue::write_value(&self.GIBSMun));
        fields.insert("GCBS".to_owned(), crate::XmlValue::write_value(&self.GCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGIBSMun {
    pub PIBSMun: TDec0304,
    pub GRed: TGRed,
    pub VIBSMun: TDec1302,
}
impl crate::XmlValue for TGIBSMun {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PIBSMun: crate::XmlValue::read_value(&_value["PIBSMun"])?,
            GRed: crate::XmlValue::read_value(&_value["GRed"])?,
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PIBSMun".to_owned(), crate::XmlValue::write_value(&self.PIBSMun));
        fields.insert("GRed".to_owned(), crate::XmlValue::write_value(&self.GRed));
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGIBSMunTransic {
    pub PIBSMun: TDec0304,
    pub VIBSMun: TDec1302,
}
impl crate::XmlValue for TGIBSMunTransic {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PIBSMun: crate::XmlValue::read_value(&_value["PIBSMun"])?,
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PIBSMun".to_owned(), crate::XmlValue::write_value(&self.PIBSMun));
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGIBSUF {
    pub PIBSUF: TDec0304,
    pub GRed: TGRed,
    pub VIBSUF: TDec1302,
}
impl crate::XmlValue for TGIBSUF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PIBSUF: crate::XmlValue::read_value(&_value["PIBSUF"])?,
            GRed: crate::XmlValue::read_value(&_value["GRed"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PIBSUF".to_owned(), crate::XmlValue::write_value(&self.PIBSUF));
        fields.insert("GRed".to_owned(), crate::XmlValue::write_value(&self.GRed));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGIBSUFTransic {
    pub PIBSUF: TDec0304,
    pub VIBSUF: TDec1302,
}
impl crate::XmlValue for TGIBSUFTransic {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PIBSUF: crate::XmlValue::read_value(&_value["PIBSUF"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PIBSUF".to_owned(), crate::XmlValue::write_value(&self.PIBSUF));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGIncorpLote {
    pub IndIncorpLote: std::string::String,
    pub CNPJempImob: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CCIBObra: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CNO: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TGIncorpLote {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IndIncorpLote: crate::XmlValue::read_value(&_value["IndIncorpLote"])?,
            CNPJempImob: crate::XmlValue::read_value(&_value["CNPJempImob"])?,
            CCIBObra: crate::XmlValue::read_value(&_value["CCIBObra"])?,
            CNO: crate::XmlValue::read_value(&_value["CNO"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IndIncorpLote".to_owned(), crate::XmlValue::write_value(&self.IndIncorpLote));
        fields.insert("CNPJempImob".to_owned(), crate::XmlValue::write_value(&self.CNPJempImob));
        fields.insert("CCIBObra".to_owned(), crate::XmlValue::write_value(&self.CCIBObra));
        fields.insert("CNO".to_owned(), crate::XmlValue::write_value(&self.CNO));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGInfPagAntecip {
    pub VPagAntecip: TDec1302,
    pub DtPagAntecip: TDate,
    pub IndCNPJempImob: std::string::String,
    pub CNPJempImob: std::option::Option<std::boxed::Box<TCNPJ>>,
}
impl crate::XmlValue for TGInfPagAntecip {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VPagAntecip: crate::XmlValue::read_value(&_value["VPagAntecip"])?,
            DtPagAntecip: crate::XmlValue::read_value(&_value["DtPagAntecip"])?,
            IndCNPJempImob: crate::XmlValue::read_value(&_value["IndCNPJempImob"])?,
            CNPJempImob: crate::XmlValue::read_value(&_value["CNPJempImob"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VPagAntecip".to_owned(), crate::XmlValue::write_value(&self.VPagAntecip));
        fields.insert("DtPagAntecip".to_owned(), crate::XmlValue::write_value(&self.DtPagAntecip));
        fields.insert("IndCNPJempImob".to_owned(), crate::XmlValue::write_value(&self.IndCNPJempImob));
        fields.insert("CNPJempImob".to_owned(), crate::XmlValue::write_value(&self.CNPJempImob));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGInfTrib {
    pub GCompraGov: std::option::Option<std::boxed::Box<TGCompraGov>>,
    pub IBSCBS: TIBSCBS,
}
impl crate::XmlValue for TGInfTrib {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GCompraGov: crate::XmlValue::read_value(&_value["GCompraGov"])?,
            IBSCBS: crate::XmlValue::read_value(&_value["IBSCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GCompraGov".to_owned(), crate::XmlValue::write_value(&self.GCompraGov));
        fields.insert("IBSCBS".to_owned(), crate::XmlValue::write_value(&self.IBSCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGInfTribTransic {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub XNome: std::string::String,
    pub IBSCBS: TIBSCBSTransic,
}
impl crate::XmlValue for TGInfTribTransic {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            IBSCBS: crate::XmlValue::read_value(&_value["IBSCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("IBSCBS".to_owned(), crate::XmlValue::write_value(&self.IBSCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGIntermedCorret {
    pub NCorretagem: std::string::String,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub XNome: std::string::String,
    pub VCorretagem: TDec1302,
}
impl crate::XmlValue for TGIntermedCorret {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NCorretagem: crate::XmlValue::read_value(&_value["NCorretagem"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            VCorretagem: crate::XmlValue::read_value(&_value["VCorretagem"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NCorretagem".to_owned(), crate::XmlValue::write_value(&self.NCorretagem));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("VCorretagem".to_owned(), crate::XmlValue::write_value(&self.VCorretagem));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGModNat {
    pub ModOper: std::string::String,
    pub NatOper: std::string::String,
    pub DetOper: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TGModNat {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ModOper: crate::XmlValue::read_value(&_value["ModOper"])?,
            NatOper: crate::XmlValue::read_value(&_value["NatOper"])?,
            DetOper: crate::XmlValue::read_value(&_value["DetOper"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ModOper".to_owned(), crate::XmlValue::write_value(&self.ModOper));
        fields.insert("NatOper".to_owned(), crate::XmlValue::write_value(&self.NatOper));
        fields.insert("DetOper".to_owned(), crate::XmlValue::write_value(&self.DetOper));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGPagAntecipado {
    pub ChNFePagAnt: std::vec::Vec<TChNFeABI>,
}
impl crate::XmlValue for TGPagAntecipado {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChNFePagAnt: crate::XmlValue::read_value(&_value["ChNFePagAnt"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChNFePagAnt".to_owned(), crate::XmlValue::write_value(&self.ChNFePagAnt));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGRed {
    pub PRedAliq: TDec0304,
    pub PAliqEfet: TDec0304,
}
impl crate::XmlValue for TGRed {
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
pub struct TGRedAjusteImovel {
    pub VInicial: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VITBI: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VLaudemio: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VContrap: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VRedAjusteImovel: TDec1302,
}
impl crate::XmlValue for TGRedAjusteImovel {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VInicial: crate::XmlValue::read_value(&_value["VInicial"])?,
            VITBI: crate::XmlValue::read_value(&_value["VITBI"])?,
            VLaudemio: crate::XmlValue::read_value(&_value["VLaudemio"])?,
            VContrap: crate::XmlValue::read_value(&_value["VContrap"])?,
            VRedAjusteImovel: crate::XmlValue::read_value(&_value["VRedAjusteImovel"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VInicial".to_owned(), crate::XmlValue::write_value(&self.VInicial));
        fields.insert("VITBI".to_owned(), crate::XmlValue::write_value(&self.VITBI));
        fields.insert("VLaudemio".to_owned(), crate::XmlValue::write_value(&self.VLaudemio));
        fields.insert("VContrap".to_owned(), crate::XmlValue::write_value(&self.VContrap));
        fields.insert("VRedAjusteImovel".to_owned(), crate::XmlValue::write_value(&self.VRedAjusteImovel));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TGTribCompraGov {
    pub PAliqIBSUF: TDec0304,
    pub VTribIBSUF: TDec1302,
    pub PAliqIBSMun: TDec0304,
    pub VTribIBSMun: TDec1302,
    pub PAliqCBS: TDec0304,
    pub VTribCBS: TDec1302,
}
impl crate::XmlValue for TGTribCompraGov {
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
pub struct TIBSCBS {
    pub CST: std::string::String,
    pub CClassTrib: std::string::String,
    pub GIBSCBS: std::option::Option<std::boxed::Box<TGIBSCBS>>,
    pub GEstornoCred: std::option::Option<std::boxed::Box<TGEstornoCred>>,
}
impl crate::XmlValue for TIBSCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            GIBSCBS: crate::XmlValue::read_value(&_value["GIBSCBS"])?,
            GEstornoCred: crate::XmlValue::read_value(&_value["GEstornoCred"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        fields.insert("GEstornoCred".to_owned(), crate::XmlValue::write_value(&self.GEstornoCred));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TIBSCBSTransic {
    pub CST: std::string::String,
    pub CClassTrib: std::string::String,
    pub GExigSusp: std::option::Option<std::boxed::Box<TGExigSusp>>,
    pub GIBSCBSTransic: TGIBSCBSTransic,
}
impl crate::XmlValue for TIBSCBSTransic {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            GExigSusp: crate::XmlValue::read_value(&_value["GExigSusp"])?,
            GIBSCBSTransic: crate::XmlValue::read_value(&_value["GIBSCBSTransic"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("GExigSusp".to_owned(), crate::XmlValue::write_value(&self.GExigSusp));
        fields.insert("GIBSCBSTransic".to_owned(), crate::XmlValue::write_value(&self.GIBSCBSTransic));
        serde_json::Value::Object(fields)
    }
}
pub type TIPv4 = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TIde {
    pub CUF: TCodUFIBGE,
    pub CNF: std::string::String,
    pub Mod: TModNFeABI,
    pub Serie: TSerie,
    pub NNF: TNF,
    pub DhEmi: TDateTimeUTC,
    pub TpNF: std::string::String,
    pub TpImp: std::string::String,
    pub GModNat: std::option::Option<std::boxed::Box<TGModNat>>,
    pub TpEmis: std::string::String,
    pub NSiteAutoriz: std::string::String,
    pub CDV: std::string::String,
    pub TpAmb: TAmb,
    pub FinNFe: std::string::String,
    pub TpPagAnt: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ProcEmi: std::string::String,
    pub VerProc: std::string::String,
    pub GCont: std::option::Option<std::boxed::Box<TGCont>>,
}
impl crate::XmlValue for TIde {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            CNF: crate::XmlValue::read_value(&_value["CNF"])?,
            Mod: crate::XmlValue::read_value(&_value["Mod"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NNF: crate::XmlValue::read_value(&_value["NNF"])?,
            DhEmi: crate::XmlValue::read_value(&_value["DhEmi"])?,
            TpNF: crate::XmlValue::read_value(&_value["TpNF"])?,
            TpImp: crate::XmlValue::read_value(&_value["TpImp"])?,
            GModNat: crate::XmlValue::read_value(&_value["GModNat"])?,
            TpEmis: crate::XmlValue::read_value(&_value["TpEmis"])?,
            NSiteAutoriz: crate::XmlValue::read_value(&_value["NSiteAutoriz"])?,
            CDV: crate::XmlValue::read_value(&_value["CDV"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            FinNFe: crate::XmlValue::read_value(&_value["FinNFe"])?,
            TpPagAnt: crate::XmlValue::read_value(&_value["TpPagAnt"])?,
            ProcEmi: crate::XmlValue::read_value(&_value["ProcEmi"])?,
            VerProc: crate::XmlValue::read_value(&_value["VerProc"])?,
            GCont: crate::XmlValue::read_value(&_value["GCont"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CUF".to_owned(), crate::XmlValue::write_value(&self.CUF));
        fields.insert("CNF".to_owned(), crate::XmlValue::write_value(&self.CNF));
        fields.insert("Mod".to_owned(), crate::XmlValue::write_value(&self.Mod));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NNF".to_owned(), crate::XmlValue::write_value(&self.NNF));
        fields.insert("DhEmi".to_owned(), crate::XmlValue::write_value(&self.DhEmi));
        fields.insert("TpNF".to_owned(), crate::XmlValue::write_value(&self.TpNF));
        fields.insert("TpImp".to_owned(), crate::XmlValue::write_value(&self.TpImp));
        fields.insert("GModNat".to_owned(), crate::XmlValue::write_value(&self.GModNat));
        fields.insert("TpEmis".to_owned(), crate::XmlValue::write_value(&self.TpEmis));
        fields.insert("NSiteAutoriz".to_owned(), crate::XmlValue::write_value(&self.NSiteAutoriz));
        fields.insert("CDV".to_owned(), crate::XmlValue::write_value(&self.CDV));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("FinNFe".to_owned(), crate::XmlValue::write_value(&self.FinNFe));
        fields.insert("TpPagAnt".to_owned(), crate::XmlValue::write_value(&self.TpPagAnt));
        fields.insert("ProcEmi".to_owned(), crate::XmlValue::write_value(&self.ProcEmi));
        fields.insert("VerProc".to_owned(), crate::XmlValue::write_value(&self.VerProc));
        fields.insert("GCont".to_owned(), crate::XmlValue::write_value(&self.GCont));
        serde_json::Value::Object(fields)
    }
}
pub type TIe = std::string::String;
pub type TIeDest = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TImovel {
    pub Tipo: std::string::String,
    pub Cadastro: TCadastroImovel,
    pub EspImovel: std::string::String,
    pub XOutrosEspecies: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Enquadramento: std::string::String,
    pub EnderImovel: TEndereco,
    pub ObsLocalImovel: std::option::Option<std::boxed::Box<std::string::String>>,
    pub AreaTotal: std::option::Option<std::boxed::Box<TDec1302>>,
    pub UAreaTotal: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CartorioRegistro: std::option::Option<std::boxed::Box<std::string::String>>,
    pub MatricTransc: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TImovel {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Tipo: crate::XmlValue::read_value(&_value["Tipo"])?,
            Cadastro: crate::XmlValue::read_value(&_value["Cadastro"])?,
            EspImovel: crate::XmlValue::read_value(&_value["EspImovel"])?,
            XOutrosEspecies: crate::XmlValue::read_value(&_value["XOutrosEspecies"])?,
            Enquadramento: crate::XmlValue::read_value(&_value["Enquadramento"])?,
            EnderImovel: crate::XmlValue::read_value(&_value["EnderImovel"])?,
            ObsLocalImovel: crate::XmlValue::read_value(&_value["ObsLocalImovel"])?,
            AreaTotal: crate::XmlValue::read_value(&_value["AreaTotal"])?,
            UAreaTotal: crate::XmlValue::read_value(&_value["UAreaTotal"])?,
            CartorioRegistro: crate::XmlValue::read_value(&_value["CartorioRegistro"])?,
            MatricTransc: crate::XmlValue::read_value(&_value["MatricTransc"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Tipo".to_owned(), crate::XmlValue::write_value(&self.Tipo));
        fields.insert("Cadastro".to_owned(), crate::XmlValue::write_value(&self.Cadastro));
        fields.insert("EspImovel".to_owned(), crate::XmlValue::write_value(&self.EspImovel));
        fields.insert("XOutrosEspecies".to_owned(), crate::XmlValue::write_value(&self.XOutrosEspecies));
        fields.insert("Enquadramento".to_owned(), crate::XmlValue::write_value(&self.Enquadramento));
        fields.insert("EnderImovel".to_owned(), crate::XmlValue::write_value(&self.EnderImovel));
        fields.insert("ObsLocalImovel".to_owned(), crate::XmlValue::write_value(&self.ObsLocalImovel));
        fields.insert("AreaTotal".to_owned(), crate::XmlValue::write_value(&self.AreaTotal));
        fields.insert("UAreaTotal".to_owned(), crate::XmlValue::write_value(&self.UAreaTotal));
        fields.insert("CartorioRegistro".to_owned(), crate::XmlValue::write_value(&self.CartorioRegistro));
        fields.insert("MatricTransc".to_owned(), crate::XmlValue::write_value(&self.MatricTransc));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TInfAdic {
    pub InfAdFisco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfCpl: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ObsCont: std::vec::Vec<TObs>,
    pub ObsFisco: std::vec::Vec<TObs>,
}
impl crate::XmlValue for TInfAdic {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfAdFisco: crate::XmlValue::read_value(&_value["InfAdFisco"])?,
            InfCpl: crate::XmlValue::read_value(&_value["InfCpl"])?,
            ObsCont: crate::XmlValue::read_value(&_value["ObsCont"])?,
            ObsFisco: crate::XmlValue::read_value(&_value["ObsFisco"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfAdFisco".to_owned(), crate::XmlValue::write_value(&self.InfAdFisco));
        fields.insert("InfCpl".to_owned(), crate::XmlValue::write_value(&self.InfCpl));
        fields.insert("ObsCont".to_owned(), crate::XmlValue::write_value(&self.ObsCont));
        fields.insert("ObsFisco".to_owned(), crate::XmlValue::write_value(&self.ObsFisco));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TInfNFeABI {
    pub Versao: TVerNFeABI,
    pub ID: ID,
    pub Ide: TIde,
    pub NFref: std::vec::Vec<TNFref>,
    pub GPagAntecipado: std::option::Option<std::boxed::Box<TGPagAntecipado>>,
    pub Emit: TEmit,
    pub Transmit: std::vec::Vec<TTransmit>,
    pub Adquirente: std::vec::Vec<TAdquirente>,
    pub Imovel: std::option::Option<std::boxed::Box<TImovel>>,
    pub AutXML: std::vec::Vec<TAutXML>,
    pub InfOper: std::option::Option<std::boxed::Box<TInfOper>>,
    pub GInfTrib: std::option::Option<std::boxed::Box<TGInfTrib>>,
    pub GInfTribTransic: std::option::Option<std::boxed::Box<TGInfTribTransic>>,
    pub Pag: std::option::Option<std::boxed::Box<TPag>>,
    pub Total: std::option::Option<std::boxed::Box<TTotal>>,
    pub InfAdic: std::option::Option<std::boxed::Box<TInfAdic>>,
    pub InfRespTec: TInfRespTec,
}
impl crate::XmlValue for TInfNFeABI {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            Ide: crate::XmlValue::read_value(&_value["Ide"])?,
            NFref: crate::XmlValue::read_value(&_value["NFref"])?,
            GPagAntecipado: crate::XmlValue::read_value(&_value["GPagAntecipado"])?,
            Emit: crate::XmlValue::read_value(&_value["Emit"])?,
            Transmit: crate::XmlValue::read_value(&_value["Transmit"])?,
            Adquirente: crate::XmlValue::read_value(&_value["Adquirente"])?,
            Imovel: crate::XmlValue::read_value(&_value["Imovel"])?,
            AutXML: crate::XmlValue::read_value(&_value["AutXML"])?,
            InfOper: crate::XmlValue::read_value(&_value["InfOper"])?,
            GInfTrib: crate::XmlValue::read_value(&_value["GInfTrib"])?,
            GInfTribTransic: crate::XmlValue::read_value(&_value["GInfTribTransic"])?,
            Pag: crate::XmlValue::read_value(&_value["Pag"])?,
            Total: crate::XmlValue::read_value(&_value["Total"])?,
            InfAdic: crate::XmlValue::read_value(&_value["InfAdic"])?,
            InfRespTec: crate::XmlValue::read_value(&_value["InfRespTec"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("Ide".to_owned(), crate::XmlValue::write_value(&self.Ide));
        fields.insert("NFref".to_owned(), crate::XmlValue::write_value(&self.NFref));
        fields.insert("GPagAntecipado".to_owned(), crate::XmlValue::write_value(&self.GPagAntecipado));
        fields.insert("Emit".to_owned(), crate::XmlValue::write_value(&self.Emit));
        fields.insert("Transmit".to_owned(), crate::XmlValue::write_value(&self.Transmit));
        fields.insert("Adquirente".to_owned(), crate::XmlValue::write_value(&self.Adquirente));
        fields.insert("Imovel".to_owned(), crate::XmlValue::write_value(&self.Imovel));
        fields.insert("AutXML".to_owned(), crate::XmlValue::write_value(&self.AutXML));
        fields.insert("InfOper".to_owned(), crate::XmlValue::write_value(&self.InfOper));
        fields.insert("GInfTrib".to_owned(), crate::XmlValue::write_value(&self.GInfTrib));
        fields.insert("GInfTribTransic".to_owned(), crate::XmlValue::write_value(&self.GInfTribTransic));
        fields.insert("Pag".to_owned(), crate::XmlValue::write_value(&self.Pag));
        fields.insert("Total".to_owned(), crate::XmlValue::write_value(&self.Total));
        fields.insert("InfAdic".to_owned(), crate::XmlValue::write_value(&self.InfAdic));
        fields.insert("InfRespTec".to_owned(), crate::XmlValue::write_value(&self.InfRespTec));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TInfNFeSupl {
    pub QRCode: std::string::String,
    pub URLChave: std::string::String,
}
impl crate::XmlValue for TInfNFeSupl {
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
pub struct TInfOper {
    pub PTransImovel: std::option::Option<std::boxed::Box<TDec0304>>,
    pub VTotalOperacao: TDec1302,
    pub IndTorna: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GTorna: std::option::Option<std::boxed::Box<GTorna>>,
    pub GIncorpLote: std::option::Option<std::boxed::Box<TGIncorpLote>>,
    pub GRedAjusteImovel: std::option::Option<std::boxed::Box<TGRedAjusteImovel>>,
    pub IndRedSocial: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VRedSocial: std::option::Option<std::boxed::Box<TDec0702>>,
    pub Instrumento: TInstrumento,
    pub IndIntermedCorret: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GIntermedCorret: std::vec::Vec<TGIntermedCorret>,
}
impl crate::XmlValue for TInfOper {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PTransImovel: crate::XmlValue::read_value(&_value["PTransImovel"])?,
            VTotalOperacao: crate::XmlValue::read_value(&_value["VTotalOperacao"])?,
            IndTorna: crate::XmlValue::read_value(&_value["IndTorna"])?,
            GTorna: crate::XmlValue::read_value(&_value["GTorna"])?,
            GIncorpLote: crate::XmlValue::read_value(&_value["GIncorpLote"])?,
            GRedAjusteImovel: crate::XmlValue::read_value(&_value["GRedAjusteImovel"])?,
            IndRedSocial: crate::XmlValue::read_value(&_value["IndRedSocial"])?,
            VRedSocial: crate::XmlValue::read_value(&_value["VRedSocial"])?,
            Instrumento: crate::XmlValue::read_value(&_value["Instrumento"])?,
            IndIntermedCorret: crate::XmlValue::read_value(&_value["IndIntermedCorret"])?,
            GIntermedCorret: crate::XmlValue::read_value(&_value["GIntermedCorret"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PTransImovel".to_owned(), crate::XmlValue::write_value(&self.PTransImovel));
        fields.insert("VTotalOperacao".to_owned(), crate::XmlValue::write_value(&self.VTotalOperacao));
        fields.insert("IndTorna".to_owned(), crate::XmlValue::write_value(&self.IndTorna));
        fields.insert("GTorna".to_owned(), crate::XmlValue::write_value(&self.GTorna));
        fields.insert("GIncorpLote".to_owned(), crate::XmlValue::write_value(&self.GIncorpLote));
        fields.insert("GRedAjusteImovel".to_owned(), crate::XmlValue::write_value(&self.GRedAjusteImovel));
        fields.insert("IndRedSocial".to_owned(), crate::XmlValue::write_value(&self.IndRedSocial));
        fields.insert("VRedSocial".to_owned(), crate::XmlValue::write_value(&self.VRedSocial));
        fields.insert("Instrumento".to_owned(), crate::XmlValue::write_value(&self.Instrumento));
        fields.insert("IndIntermedCorret".to_owned(), crate::XmlValue::write_value(&self.IndIntermedCorret));
        fields.insert("GIntermedCorret".to_owned(), crate::XmlValue::write_value(&self.GIntermedCorret));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TInfRespTec {
    pub CNPJ: TCNPJ,
    pub XContato: std::string::String,
    pub Email: TEmail,
    pub Fone: std::string::String,
}
impl crate::XmlValue for TInfRespTec {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            XContato: crate::XmlValue::read_value(&_value["XContato"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("XContato".to_owned(), crate::XmlValue::write_value(&self.XContato));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TInstrumento {
    pub TpInstrumento: std::string::String,
    pub XOutrosInst: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DtInstrumento: TDate,
}
impl crate::XmlValue for TInstrumento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpInstrumento: crate::XmlValue::read_value(&_value["TpInstrumento"])?,
            XOutrosInst: crate::XmlValue::read_value(&_value["XOutrosInst"])?,
            DtInstrumento: crate::XmlValue::read_value(&_value["DtInstrumento"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpInstrumento".to_owned(), crate::XmlValue::write_value(&self.TpInstrumento));
        fields.insert("XOutrosInst".to_owned(), crate::XmlValue::write_value(&self.XOutrosInst));
        fields.insert("DtInstrumento".to_owned(), crate::XmlValue::write_value(&self.DtInstrumento));
        serde_json::Value::Object(fields)
    }
}
pub type TJust = std::string::String;
pub type TLatitude = std::string::String;
pub type TLongitude = std::string::String;
pub type TMed = std::string::String;
pub type TModNFeABI = std::string::String;
pub type TMotivo = std::string::String;
pub type TNF = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TNFeABI {
    pub InfNFeABI: TInfNFeABI,
    pub InfNFeSupl: TInfNFeSupl,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TNFeABI {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfNFeABI: crate::XmlValue::read_value(&_value["InfNFeABI"])?,
            InfNFeSupl: crate::XmlValue::read_value(&_value["InfNFeSupl"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfNFeABI".to_owned(), crate::XmlValue::write_value(&self.InfNFeABI));
        fields.insert("InfNFeSupl".to_owned(), crate::XmlValue::write_value(&self.InfNFeSupl));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFref {
    pub RefNFeABI: TChNFeABI,
}
impl crate::XmlValue for TNFref {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            RefNFeABI: crate::XmlValue::read_value(&_value["RefNFeABI"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("RefNFeABI".to_owned(), crate::XmlValue::write_value(&self.RefNFeABI));
        serde_json::Value::Object(fields)
    }
}
pub type TNSU = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TObs {
    pub XCampo: String,
    pub XTexto: std::string::String,
}
impl crate::XmlValue for TObs {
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
pub struct TPag {
    pub DetPagImovel: std::vec::Vec<TDetPagImovel>,
    pub DetPagIncorpLote: std::vec::Vec<TDetPagIncorpLote>,
}
impl crate::XmlValue for TPag {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            DetPagImovel: crate::XmlValue::read_value(&_value["DetPagImovel"])?,
            DetPagIncorpLote: crate::XmlValue::read_value(&_value["DetPagIncorpLote"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("DetPagImovel".to_owned(), crate::XmlValue::write_value(&self.DetPagImovel));
        fields.insert("DetPagIncorpLote".to_owned(), crate::XmlValue::write_value(&self.DetPagIncorpLote));
        serde_json::Value::Object(fields)
    }
}
pub type TProt = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TProtNFeABIInfProt {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub TpAmb: TAmb,
    pub VerAplic: std::string::String,
    pub ChNFeABI: TChNFeABI,
    pub DhRecbto: TDateTimeUTC,
    pub NProt: std::option::Option<std::boxed::Box<TProt>>,
    pub DigVal: std::option::Option<std::boxed::Box<DigestValueType>>,
    pub CStat: std::string::String,
    pub XMotivo: std::string::String,
}
impl crate::XmlValue for TProtNFeABIInfProt {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            ChNFeABI: crate::XmlValue::read_value(&_value["ChNFeABI"])?,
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
        fields.insert("ChNFeABI".to_owned(), crate::XmlValue::write_value(&self.ChNFeABI));
        fields.insert("DhRecbto".to_owned(), crate::XmlValue::write_value(&self.DhRecbto));
        fields.insert("NProt".to_owned(), crate::XmlValue::write_value(&self.NProt));
        fields.insert("DigVal".to_owned(), crate::XmlValue::write_value(&self.DigVal));
        fields.insert("CStat".to_owned(), crate::XmlValue::write_value(&self.CStat));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TProtNFeABI {
    pub Versao: TVerNFeABI,
    pub InfProt: TProtNFeABIInfProt,
    pub Signature: std::option::Option<std::boxed::Box<SignatureType>>,
}
impl crate::XmlValue for TProtNFeABI {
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
pub type TRec = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TRetNFeABI {
    pub Versao: TVerNFeABI,
    pub TpAmb: TAmb,
    pub VerAplic: std::string::String,
    pub CStat: std::string::String,
    pub XMotivo: std::string::String,
    pub CUF: TCodUFIBGE,
    pub DhRecbto: TDateTimeUTC,
    pub ProtNFeABI: std::option::Option<std::boxed::Box<TProtNFeABI>>,
}
impl crate::XmlValue for TRetNFeABI {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            DhRecbto: crate::XmlValue::read_value(&_value["DhRecbto"])?,
            ProtNFeABI: crate::XmlValue::read_value(&_value["ProtNFeABI"])?,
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
        fields.insert("ProtNFeABI".to_owned(), crate::XmlValue::write_value(&self.ProtNFeABI));
        serde_json::Value::Object(fields)
    }
}
pub type TSerie = std::string::String;
pub type TServ = std::string::String;
pub type TStat = std::string::String;
pub type TString = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TTotal {
    pub VTotalOperacao: std::option::Option<std::boxed::Box<TDec1302>>,
    pub VOperacIndiv: std::option::Option<std::boxed::Box<TDec1302>>,
    pub TribTot: TTribTot,
    pub VNF: TDec1302,
}
impl crate::XmlValue for TTotal {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VTotalOperacao: crate::XmlValue::read_value(&_value["VTotalOperacao"])?,
            VOperacIndiv: crate::XmlValue::read_value(&_value["VOperacIndiv"])?,
            TribTot: crate::XmlValue::read_value(&_value["TribTot"])?,
            VNF: crate::XmlValue::read_value(&_value["VNF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VTotalOperacao".to_owned(), crate::XmlValue::write_value(&self.VTotalOperacao));
        fields.insert("VOperacIndiv".to_owned(), crate::XmlValue::write_value(&self.VOperacIndiv));
        fields.insert("TribTot".to_owned(), crate::XmlValue::write_value(&self.TribTot));
        fields.insert("VNF".to_owned(), crate::XmlValue::write_value(&self.VNF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TTransmit {
    pub NTransmit: std::string::String,
    pub IndDeclarante: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub XNome: std::string::String,
    pub EnderTransmit: std::option::Option<std::boxed::Box<TEndereco>>,
    pub PTransIndiv: std::option::Option<std::boxed::Box<TDec0304>>,
    pub IndContrib: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TTransmit {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NTransmit: crate::XmlValue::read_value(&_value["NTransmit"])?,
            IndDeclarante: crate::XmlValue::read_value(&_value["IndDeclarante"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            EnderTransmit: crate::XmlValue::read_value(&_value["EnderTransmit"])?,
            PTransIndiv: crate::XmlValue::read_value(&_value["PTransIndiv"])?,
            IndContrib: crate::XmlValue::read_value(&_value["IndContrib"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NTransmit".to_owned(), crate::XmlValue::write_value(&self.NTransmit));
        fields.insert("IndDeclarante".to_owned(), crate::XmlValue::write_value(&self.IndDeclarante));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("EnderTransmit".to_owned(), crate::XmlValue::write_value(&self.EnderTransmit));
        fields.insert("PTransIndiv".to_owned(), crate::XmlValue::write_value(&self.PTransIndiv));
        fields.insert("IndContrib".to_owned(), crate::XmlValue::write_value(&self.IndContrib));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TTribTot {
    pub VRedAjusteIndiv: TDec1302,
    pub VRedSocialIndiv: TDec1302,
    pub VBC: TDec1302,
    pub VIBSUF: TDec1302,
    pub VIBSMun: TDec1302,
    pub VCBS: TDec1302,
}
impl crate::XmlValue for TTribTot {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VRedAjusteIndiv: crate::XmlValue::read_value(&_value["VRedAjusteIndiv"])?,
            VRedSocialIndiv: crate::XmlValue::read_value(&_value["VRedSocialIndiv"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VRedAjusteIndiv".to_owned(), crate::XmlValue::write_value(&self.VRedAjusteIndiv));
        fields.insert("VRedSocialIndiv".to_owned(), crate::XmlValue::write_value(&self.VRedSocialIndiv));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
pub type TUF = std::string::String;
pub type TUFSemEX = std::string::String;
pub type TVerAplic = std::string::String;
pub type TVerNFeABI = std::string::String;
pub type Tano = std::string::String;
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
pub type String = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct NFeABI {
    pub XMLName: std::string::String,
    pub Content: TNFeABI,
}
impl crate::XmlValue for NFeABI {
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
pub struct NFeABIProcContent {
    pub Versao: TVerNFeABI,
    pub IpTransmissor: std::option::Option<std::boxed::Box<TIPv4>>,
    pub NPortaCon: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DhConexao: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub NFeABI: TNFeABI,
    pub ProtNFeABI: TProtNFeABI,
}
impl crate::XmlValue for NFeABIProcContent {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            IpTransmissor: crate::XmlValue::read_value(&_value["IpTransmissor"])?,
            NPortaCon: crate::XmlValue::read_value(&_value["NPortaCon"])?,
            DhConexao: crate::XmlValue::read_value(&_value["DhConexao"])?,
            NFeABI: crate::XmlValue::read_value(&_value["NFeABI"])?,
            ProtNFeABI: crate::XmlValue::read_value(&_value["ProtNFeABI"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("IpTransmissor".to_owned(), crate::XmlValue::write_value(&self.IpTransmissor));
        fields.insert("NPortaCon".to_owned(), crate::XmlValue::write_value(&self.NPortaCon));
        fields.insert("DhConexao".to_owned(), crate::XmlValue::write_value(&self.DhConexao));
        fields.insert("NFeABI".to_owned(), crate::XmlValue::write_value(&self.NFeABI));
        fields.insert("ProtNFeABI".to_owned(), crate::XmlValue::write_value(&self.ProtNFeABI));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct NFeABIProc {
    pub XMLName: std::string::String,
    pub Content: NFeABIProcContent,
}
impl crate::XmlValue for NFeABIProc {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"GTorna":[["VTorna","http://www.portalfiscal.inf.br/nfeabi vTorna","TDec1302",false],["ImovelTorna","http://www.portalfiscal.inf.br/nfeabi imovelTorna,omitempty","TImovel",true]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"NFeABI":[["XMLName","http://www.portalfiscal.inf.br/nfeabi NFeABI","string",false],["Content","","TNFeABI",false]],"NFeABIProc":[["XMLName","http://www.portalfiscal.inf.br/nfeabi nfeabiProc","string",false],["Content","","NFeABIProcContent",false]],"NFeABIProcContent":[["Versao","versao,attr","TVerNFeABI",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","TDateTimeUTC",false],["NFeABI","http://www.portalfiscal.inf.br/nfeabi NFeABI","TNFeABI",false],["ProtNFeABI","http://www.portalfiscal.inf.br/nfeabi protNFeABI","TProtNFeABI",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TAdquirente":[["NAdquir","nAdquir,attr","string",false],["IndDeclarante","http://www.portalfiscal.inf.br/nfeabi indDeclarante,omitempty","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfeabi CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfeabi xNome","string",false],["EnderAdquirente","http://www.portalfiscal.inf.br/nfeabi enderAdquirente","TEndereco",false],["PAquisicao","http://www.portalfiscal.inf.br/nfeabi pAquisicao,omitempty","TDec0304",false],["IndContrib","http://www.portalfiscal.inf.br/nfeabi indContrib,omitempty","string",false]],"TAutXML":[["NAutXML","nAutXML,attr","String",false],["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfeabi CPF,omitempty","TCPF",false]],"TCadastroImovel":[["CCIB","http://www.portalfiscal.inf.br/nfeabi cCIB,omitempty","string",false],["IndIPTU","http://www.portalfiscal.inf.br/nfeabi indIPTU,omitempty","string",false],["NIPTU","http://www.portalfiscal.inf.br/nfeabi nIPTU,omitempty","string",false],["IndINCRA","http://www.portalfiscal.inf.br/nfeabi indINCRA,omitempty","string",false],["NINCRA","http://www.portalfiscal.inf.br/nfeabi nINCRA,omitempty","string",false],["IndRIP","http://www.portalfiscal.inf.br/nfeabi indRIP,omitempty","string",false],["NRIP","http://www.portalfiscal.inf.br/nfeabi nRIP,omitempty","string",false]],"TDetPagImovel":[["NDetPag","nDetPag,attr","string",false],["TPag","http://www.portalfiscal.inf.br/nfeabi tPag","string",false],["XPag","http://www.portalfiscal.inf.br/nfeabi xPag,omitempty","string",false],["VPag","http://www.portalfiscal.inf.br/nfeabi vPag","TDec1302",false]],"TDetPagIncorpLote":[["NDetPag","nDetPag,attr","String",false],["TParcela","http://www.portalfiscal.inf.br/nfeabi tParcela","string",false],["NParcela","http://www.portalfiscal.inf.br/nfeabi nParcela","string",false],["XParcela","http://www.portalfiscal.inf.br/nfeabi xParcela,omitempty","string",false]],"TEmit":[["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfeabi CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfeabi xNome","string",false],["XFant","http://www.portalfiscal.inf.br/nfeabi xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/nfeabi enderEmit","TEndereco",false],["TpEmit","http://www.portalfiscal.inf.br/nfeabi tpEmit","string",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/nfeabi xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfeabi nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfeabi xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfeabi xBairro,omitempty","string",false],["CMun","http://www.portalfiscal.inf.br/nfeabi cMun","string",false],["XMun","http://www.portalfiscal.inf.br/nfeabi xMun","string",false],["UF","http://www.portalfiscal.inf.br/nfeabi UF","string",false],["CEP","http://www.portalfiscal.inf.br/nfeabi CEP,omitempty","string",false],["CPais","http://www.portalfiscal.inf.br/nfeabi cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/nfeabi xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/nfeabi fone,omitempty","string",false]],"TGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfeabi pCBS","TDec0304",false],["GRed","http://www.portalfiscal.inf.br/nfeabi gRed","TGRed",false],["VCBS","http://www.portalfiscal.inf.br/nfeabi vCBS","TDec1302",false]],"TGCBSTransic":[["PCBS","http://www.portalfiscal.inf.br/nfeabi pCBS","TDec0304",false],["VCBS","http://www.portalfiscal.inf.br/nfeabi vCBS","TDec1302",false]],"TGCompraGov":[["TpEnteGov","http://www.portalfiscal.inf.br/nfeabi tpEnteGov","string",false],["PRedutor","http://www.portalfiscal.inf.br/nfeabi pRedutor","TDec030204",false],["TpOperGov","http://www.portalfiscal.inf.br/nfeabi tpOperGov","string",false]],"TGCont":[["DhCont","http://www.portalfiscal.inf.br/nfeabi dhCont","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/nfeabi xJust","string",false]],"TGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfeabi vIBSEstCred","TDec1302",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfeabi vCBSEstCred","TDec1302",false]],"TGExigSusp":[["TpSusp","http://www.portalfiscal.inf.br/nfeabi tpSusp","string",false],["NProcesso","http://www.portalfiscal.inf.br/nfeabi nProcesso","string",false]],"TGIBSCBS":[["GInfPagAntecip","http://www.portalfiscal.inf.br/nfeabi gInfPagAntecip,omitempty","TGInfPagAntecip",false],["VOperacIndiv","http://www.portalfiscal.inf.br/nfeabi vOperacIndiv,omitempty","TDec1302",false],["VTornaIndiv","http://www.portalfiscal.inf.br/nfeabi vTornaIndiv,omitempty","TDec1302",false],["VRedAjusteIndiv","http://www.portalfiscal.inf.br/nfeabi vRedAjusteIndiv,omitempty","TDec1302",false],["VRedSocialIndiv","http://www.portalfiscal.inf.br/nfeabi vRedSocialIndiv,omitempty","TDec1302",false],["VBC","http://www.portalfiscal.inf.br/nfeabi vBC","TDec1302",false],["GIBSUF","http://www.portalfiscal.inf.br/nfeabi gIBSUF","TGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfeabi gIBSMun","TGIBSMun",false],["GCBS","http://www.portalfiscal.inf.br/nfeabi gCBS","TGCBS",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfeabi gTribCompraGov,omitempty","TGTribCompraGov",false]],"TGIBSCBSTransic":[["CNPJIncImob","http://www.portalfiscal.inf.br/nfeabi CNPJIncImob","TCNPJ",false],["DtRecUni","http://www.portalfiscal.inf.br/nfeabi dtRecUni,omitempty","TDate",false],["VRecRecebRET","http://www.portalfiscal.inf.br/nfeabi vRecRecebRET","TDec1302",false],["VRecFinRET","http://www.portalfiscal.inf.br/nfeabi vRecFinRET","TDec1302",false],["VRecTotal","http://www.portalfiscal.inf.br/nfeabi vRecTotal","TDec1302",false],["VBC","http://www.portalfiscal.inf.br/nfeabi vBC","TDec1302",false],["GIBSUF","http://www.portalfiscal.inf.br/nfeabi gIBSUF","TGIBSUFTransic",false],["GIBSMun","http://www.portalfiscal.inf.br/nfeabi gIBSMun","TGIBSMunTransic",false],["GCBS","http://www.portalfiscal.inf.br/nfeabi gCBS","TGCBSTransic",false]],"TGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfeabi pIBSMun","TDec0304",false],["GRed","http://www.portalfiscal.inf.br/nfeabi gRed","TGRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfeabi vIBSMun","TDec1302",false]],"TGIBSMunTransic":[["PIBSMun","http://www.portalfiscal.inf.br/nfeabi pIBSMun","TDec0304",false],["VIBSMun","http://www.portalfiscal.inf.br/nfeabi vIBSMun","TDec1302",false]],"TGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfeabi pIBSUF","TDec0304",false],["GRed","http://www.portalfiscal.inf.br/nfeabi gRed","TGRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfeabi vIBSUF","TDec1302",false]],"TGIBSUFTransic":[["PIBSUF","http://www.portalfiscal.inf.br/nfeabi pIBSUF","TDec0304",false],["VIBSUF","http://www.portalfiscal.inf.br/nfeabi vIBSUF","TDec1302",false]],"TGIncorpLote":[["IndIncorpLote","http://www.portalfiscal.inf.br/nfeabi indIncorpLote","string",false],["CNPJempImob","http://www.portalfiscal.inf.br/nfeabi CNPJempImob,omitempty","TCNPJ",false],["CCIBObra","http://www.portalfiscal.inf.br/nfeabi cCIBObra,omitempty","string",false],["CNO","http://www.portalfiscal.inf.br/nfeabi CNO,omitempty","string",false]],"TGInfPagAntecip":[["VPagAntecip","http://www.portalfiscal.inf.br/nfeabi vPagAntecip","TDec1302",false],["DtPagAntecip","http://www.portalfiscal.inf.br/nfeabi dtPagAntecip","TDate",false],["IndCNPJempImob","http://www.portalfiscal.inf.br/nfeabi indCNPJempImob","string",false],["CNPJempImob","http://www.portalfiscal.inf.br/nfeabi CNPJempImob,omitempty","TCNPJ",false]],"TGInfTrib":[["GCompraGov","http://www.portalfiscal.inf.br/nfeabi gCompraGov,omitempty","TGCompraGov",false],["IBSCBS","http://www.portalfiscal.inf.br/nfeabi IBSCBS","TIBSCBS",false]],"TGInfTribTransic":[["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfeabi CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfeabi xNome","string",false],["IBSCBS","http://www.portalfiscal.inf.br/nfeabi IBSCBS","TIBSCBSTransic",false]],"TGIntermedCorret":[["NCorretagem","nCorretagem,attr","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfeabi CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfeabi xNome","string",false],["VCorretagem","http://www.portalfiscal.inf.br/nfeabi vCorretagem","TDec1302",false]],"TGModNat":[["ModOper","http://www.portalfiscal.inf.br/nfeabi modOper","string",false],["NatOper","http://www.portalfiscal.inf.br/nfeabi natOper","string",false],["DetOper","http://www.portalfiscal.inf.br/nfeabi detOper,omitempty","string",false]],"TGPagAntecipado":[["ChNFePagAnt","http://www.portalfiscal.inf.br/nfeabi chNFePagAnt,omitempty","TChNFeABI",true]],"TGRed":[["PRedAliq","http://www.portalfiscal.inf.br/nfeabi pRedAliq","TDec0304",false],["PAliqEfet","http://www.portalfiscal.inf.br/nfeabi pAliqEfet","TDec0304",false]],"TGRedAjusteImovel":[["VInicial","http://www.portalfiscal.inf.br/nfeabi vInicial,omitempty","TDec1302",false],["VITBI","http://www.portalfiscal.inf.br/nfeabi vITBI,omitempty","TDec1302",false],["VLaudemio","http://www.portalfiscal.inf.br/nfeabi vLaudemio,omitempty","TDec1302",false],["VContrap","http://www.portalfiscal.inf.br/nfeabi vContrap,omitempty","TDec1302",false],["VRedAjusteImovel","http://www.portalfiscal.inf.br/nfeabi vRedAjusteImovel","TDec1302",false]],"TGTribCompraGov":[["PAliqIBSUF","http://www.portalfiscal.inf.br/nfeabi pAliqIBSUF","TDec0304",false],["VTribIBSUF","http://www.portalfiscal.inf.br/nfeabi vTribIBSUF","TDec1302",false],["PAliqIBSMun","http://www.portalfiscal.inf.br/nfeabi pAliqIBSMun","TDec0304",false],["VTribIBSMun","http://www.portalfiscal.inf.br/nfeabi vTribIBSMun","TDec1302",false],["PAliqCBS","http://www.portalfiscal.inf.br/nfeabi pAliqCBS","TDec0304",false],["VTribCBS","http://www.portalfiscal.inf.br/nfeabi vTribCBS","TDec1302",false]],"TIBSCBS":[["CST","http://www.portalfiscal.inf.br/nfeabi CST","string",false],["CClassTrib","http://www.portalfiscal.inf.br/nfeabi cClassTrib","string",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfeabi gIBSCBS,omitempty","TGIBSCBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfeabi gEstornoCred,omitempty","TGEstornoCred",false]],"TIBSCBSTransic":[["CST","http://www.portalfiscal.inf.br/nfeabi CST","string",false],["CClassTrib","http://www.portalfiscal.inf.br/nfeabi cClassTrib","string",false],["GExigSusp","http://www.portalfiscal.inf.br/nfeabi gExigSusp,omitempty","TGExigSusp",false],["GIBSCBSTransic","http://www.portalfiscal.inf.br/nfeabi gIBSCBSTransic","TGIBSCBSTransic",false]],"TIde":[["CUF","http://www.portalfiscal.inf.br/nfeabi cUF","TCodUFIBGE",false],["CNF","http://www.portalfiscal.inf.br/nfeabi cNF","string",false],["Mod","http://www.portalfiscal.inf.br/nfeabi mod","TModNFeABI",false],["Serie","http://www.portalfiscal.inf.br/nfeabi serie","TSerie",false],["NNF","http://www.portalfiscal.inf.br/nfeabi nNF","TNF",false],["DhEmi","http://www.portalfiscal.inf.br/nfeabi dhEmi","TDateTimeUTC",false],["TpNF","http://www.portalfiscal.inf.br/nfeabi tpNF","string",false],["TpImp","http://www.portalfiscal.inf.br/nfeabi tpImp","string",false],["GModNat","http://www.portalfiscal.inf.br/nfeabi gModNat,omitempty","TGModNat",false],["TpEmis","http://www.portalfiscal.inf.br/nfeabi tpEmis","string",false],["NSiteAutoriz","http://www.portalfiscal.inf.br/nfeabi nSiteAutoriz","string",false],["CDV","http://www.portalfiscal.inf.br/nfeabi cDV","string",false],["TpAmb","http://www.portalfiscal.inf.br/nfeabi tpAmb","TAmb",false],["FinNFe","http://www.portalfiscal.inf.br/nfeabi finNFe","string",false],["TpPagAnt","http://www.portalfiscal.inf.br/nfeabi tpPagAnt,omitempty","string",false],["ProcEmi","http://www.portalfiscal.inf.br/nfeabi procEmi","string",false],["VerProc","http://www.portalfiscal.inf.br/nfeabi verProc","string",false],["GCont","http://www.portalfiscal.inf.br/nfeabi gCont,omitempty","TGCont",false]],"TImovel":[["Tipo","http://www.portalfiscal.inf.br/nfeabi tipo","string",false],["Cadastro","http://www.portalfiscal.inf.br/nfeabi cadastro","TCadastroImovel",false],["EspImovel","http://www.portalfiscal.inf.br/nfeabi espImovel","string",false],["XOutrosEspecies","http://www.portalfiscal.inf.br/nfeabi xOutrosEspecies,omitempty","string",false],["Enquadramento","http://www.portalfiscal.inf.br/nfeabi enquadramento","string",false],["EnderImovel","http://www.portalfiscal.inf.br/nfeabi enderImovel","TEndereco",false],["ObsLocalImovel","http://www.portalfiscal.inf.br/nfeabi obsLocalImovel,omitempty","string",false],["AreaTotal","http://www.portalfiscal.inf.br/nfeabi areaTotal,omitempty","TDec1302",false],["UAreaTotal","http://www.portalfiscal.inf.br/nfeabi uAreaTotal,omitempty","string",false],["CartorioRegistro","http://www.portalfiscal.inf.br/nfeabi cartorioRegistro,omitempty","string",false],["MatricTransc","http://www.portalfiscal.inf.br/nfeabi matricTransc,omitempty","string",false]],"TInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/nfeabi infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/nfeabi infCpl,omitempty","string",false],["ObsCont","http://www.portalfiscal.inf.br/nfeabi obsCont,omitempty","TObs",true],["ObsFisco","http://www.portalfiscal.inf.br/nfeabi obsFisco,omitempty","TObs",true]],"TInfNFeABI":[["Versao","versao,attr","TVerNFeABI",false],["ID","Id,attr","ID",false],["Ide","http://www.portalfiscal.inf.br/nfeabi ide","TIde",false],["NFref","http://www.portalfiscal.inf.br/nfeabi NFref,omitempty","TNFref",true],["GPagAntecipado","http://www.portalfiscal.inf.br/nfeabi gPagAntecipado,omitempty","TGPagAntecipado",false],["Emit","http://www.portalfiscal.inf.br/nfeabi emit","TEmit",false],["Transmit","http://www.portalfiscal.inf.br/nfeabi transmit,omitempty","TTransmit",true],["Adquirente","http://www.portalfiscal.inf.br/nfeabi adquirente,omitempty","TAdquirente",true],["Imovel","http://www.portalfiscal.inf.br/nfeabi imovel,omitempty","TImovel",false],["AutXML","http://www.portalfiscal.inf.br/nfeabi autXML,omitempty","TAutXML",true],["InfOper","http://www.portalfiscal.inf.br/nfeabi infOper,omitempty","TInfOper",false],["GInfTrib","http://www.portalfiscal.inf.br/nfeabi gInfTrib,omitempty","TGInfTrib",false],["GInfTribTransic","http://www.portalfiscal.inf.br/nfeabi gInfTribTransic,omitempty","TGInfTribTransic",false],["Pag","http://www.portalfiscal.inf.br/nfeabi pag,omitempty","TPag",false],["Total","http://www.portalfiscal.inf.br/nfeabi total,omitempty","TTotal",false],["InfAdic","http://www.portalfiscal.inf.br/nfeabi infAdic,omitempty","TInfAdic",false],["InfRespTec","http://www.portalfiscal.inf.br/nfeabi infRespTec","TInfRespTec",false]],"TInfNFeSupl":[["QRCode","http://www.portalfiscal.inf.br/nfeabi qrCode","string",false],["URLChave","http://www.portalfiscal.inf.br/nfeabi urlChave","string",false]],"TInfOper":[["PTransImovel","http://www.portalfiscal.inf.br/nfeabi pTransImovel,omitempty","TDec0304",false],["VTotalOperacao","http://www.portalfiscal.inf.br/nfeabi vTotalOperacao","TDec1302",false],["IndTorna","http://www.portalfiscal.inf.br/nfeabi indTorna,omitempty","string",false],["GTorna","http://www.portalfiscal.inf.br/nfeabi gTorna,omitempty","GTorna",false],["GIncorpLote","http://www.portalfiscal.inf.br/nfeabi gIncorpLote,omitempty","TGIncorpLote",false],["GRedAjusteImovel","http://www.portalfiscal.inf.br/nfeabi gRedAjusteImovel,omitempty","TGRedAjusteImovel",false],["IndRedSocial","http://www.portalfiscal.inf.br/nfeabi indRedSocial,omitempty","string",false],["VRedSocial","http://www.portalfiscal.inf.br/nfeabi vRedSocial,omitempty","TDec0702",false],["Instrumento","http://www.portalfiscal.inf.br/nfeabi instrumento","TInstrumento",false],["IndIntermedCorret","http://www.portalfiscal.inf.br/nfeabi indIntermedCorret,omitempty","string",false],["GIntermedCorret","http://www.portalfiscal.inf.br/nfeabi gIntermedCorret,omitempty","TGIntermedCorret",true]],"TInfRespTec":[["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ","TCNPJ",false],["XContato","http://www.portalfiscal.inf.br/nfeabi xContato","string",false],["Email","http://www.portalfiscal.inf.br/nfeabi email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/nfeabi fone","string",false]],"TInstrumento":[["TpInstrumento","http://www.portalfiscal.inf.br/nfeabi tpInstrumento","string",false],["XOutrosInst","http://www.portalfiscal.inf.br/nfeabi xOutrosInst,omitempty","string",false],["DtInstrumento","http://www.portalfiscal.inf.br/nfeabi dtInstrumento","TDate",false]],"TNFeABI":[["InfNFeABI","http://www.portalfiscal.inf.br/nfeabi infNFeABI","TInfNFeABI",false],["InfNFeSupl","http://www.portalfiscal.inf.br/nfeabi infNFeSupl","TInfNFeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TNFref":[["RefNFeABI","http://www.portalfiscal.inf.br/nfeabi refNFeABI","TChNFeABI",false]],"TObs":[["XCampo","xCampo,attr","String",false],["XTexto","http://www.portalfiscal.inf.br/nfeabi xTexto","string",false]],"TPag":[["DetPagImovel","http://www.portalfiscal.inf.br/nfeabi detPagImovel,omitempty","TDetPagImovel",true],["DetPagIncorpLote","http://www.portalfiscal.inf.br/nfeabi detPagIncorpLote,omitempty","TDetPagIncorpLote",true]],"TProtNFeABI":[["Versao","versao,attr","TVerNFeABI",false],["InfProt","http://www.portalfiscal.inf.br/nfeabi infProt","TProtNFeABIInfProt",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtNFeABIInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/nfeabi tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nfeabi verAplic","string",false],["ChNFeABI","http://www.portalfiscal.inf.br/nfeabi chNFeABI","TChNFeABI",false],["DhRecbto","http://www.portalfiscal.inf.br/nfeabi dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/nfeabi nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/nfeabi digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/nfeabi cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/nfeabi xMotivo","string",false]],"TRetNFeABI":[["Versao","versao,attr","TVerNFeABI",false],["TpAmb","http://www.portalfiscal.inf.br/nfeabi tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nfeabi verAplic","string",false],["CStat","http://www.portalfiscal.inf.br/nfeabi cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/nfeabi xMotivo","string",false],["CUF","http://www.portalfiscal.inf.br/nfeabi cUF","TCodUFIBGE",false],["DhRecbto","http://www.portalfiscal.inf.br/nfeabi dhRecbto","TDateTimeUTC",false],["ProtNFeABI","http://www.portalfiscal.inf.br/nfeabi protNFeABI,omitempty","TProtNFeABI",false]],"TTotal":[["VTotalOperacao","http://www.portalfiscal.inf.br/nfeabi vTotalOperacao,omitempty","TDec1302",false],["VOperacIndiv","http://www.portalfiscal.inf.br/nfeabi vOperacIndiv,omitempty","TDec1302",false],["TribTot","http://www.portalfiscal.inf.br/nfeabi tribTot","TTribTot",false],["VNF","http://www.portalfiscal.inf.br/nfeabi vNF","TDec1302",false]],"TTransmit":[["NTransmit","nTransmit,attr","string",false],["IndDeclarante","http://www.portalfiscal.inf.br/nfeabi indDeclarante,omitempty","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfeabi CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfeabi xNome","string",false],["EnderTransmit","http://www.portalfiscal.inf.br/nfeabi enderTransmit,omitempty","TEndereco",false],["PTransIndiv","http://www.portalfiscal.inf.br/nfeabi pTransIndiv,omitempty","TDec0304",false],["IndContrib","http://www.portalfiscal.inf.br/nfeabi indContrib,omitempty","string",false]],"TTribTot":[["VRedAjusteIndiv","http://www.portalfiscal.inf.br/nfeabi vRedAjusteIndiv","TDec1302",false],["VRedSocialIndiv","http://www.portalfiscal.inf.br/nfeabi vRedSocialIndiv","TDec1302",false],["VBC","http://www.portalfiscal.inf.br/nfeabi vBC","TDec1302",false],["VIBSUF","http://www.portalfiscal.inf.br/nfeabi vIBSUF","TDec1302",false],["VIBSMun","http://www.portalfiscal.inf.br/nfeabi vIBSMun","TDec1302",false],["VCBS","http://www.portalfiscal.inf.br/nfeabi vCBS","TDec1302",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]}"##;
