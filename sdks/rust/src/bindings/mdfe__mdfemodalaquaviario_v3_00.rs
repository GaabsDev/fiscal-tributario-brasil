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
pub type TContainer = std::string::String;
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
pub type TEmail = std::string::String;
pub type TEmit = std::string::String;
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
    pub Fone: std::option::Option<std::boxed::Box<std::string::String>>,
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
pub struct TEnderFer {
    pub XLgr: std::string::String,
    pub Nro: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XCpl: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XBairro: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CMun: TCodMunIBGE,
    pub XMun: std::string::String,
    pub CEP: std::string::String,
    pub UF: TUF,
}
impl crate::XmlValue for TEnderFer {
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
#[derive(Debug, Clone, Default)]
pub struct TEnviMDFe {
    pub Versao: TVerMDe,
    pub IDLote: TIDLote,
    pub MDFe: TMDFe,
}
impl crate::XmlValue for TEnviMDFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            IDLote: crate::XmlValue::read_value(&_value["IDLote"])?,
            MDFe: crate::XmlValue::read_value(&_value["MDFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("IDLote".to_owned(), crate::XmlValue::write_value(&self.IDLote));
        fields.insert("MDFe".to_owned(), crate::XmlValue::write_value(&self.MDFe));
        serde_json::Value::Object(fields)
    }
}
pub type TIPv4 = std::string::String;
pub type TIDLote = std::string::String;
pub type TIe = std::string::String;
pub type TIeDest = std::string::String;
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
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeIdeInfMunCarrega {
    pub CMunCarrega: TCodMunIBGE,
    pub XMunCarrega: std::string::String,
}
impl crate::XmlValue for TMDFeInfMDFeIdeInfMunCarrega {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CMunCarrega: crate::XmlValue::read_value(&_value["CMunCarrega"])?,
            XMunCarrega: crate::XmlValue::read_value(&_value["XMunCarrega"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CMunCarrega".to_owned(), crate::XmlValue::write_value(&self.CMunCarrega));
        fields.insert("XMunCarrega".to_owned(), crate::XmlValue::write_value(&self.XMunCarrega));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeIdeInfPercurso {
    pub UFPer: TUF,
}
impl crate::XmlValue for TMDFeInfMDFeIdeInfPercurso {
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
pub struct TMDFeInfMDFeIde {
    pub CUF: TCodUFIBGE,
    pub TpAmb: TAmb,
    pub TpEmit: TEmit,
    pub TpTransp: std::option::Option<std::boxed::Box<TTransp>>,
    pub Mod: TModMD,
    pub Serie: TSerie,
    pub NMDF: TNF,
    pub CMDF: std::string::String,
    pub CDV: std::string::String,
    pub Modal: TModalMD,
    pub DhEmi: TDateTimeUTC,
    pub TpEmis: std::string::String,
    pub ProcEmi: std::string::String,
    pub VerProc: std::string::String,
    pub UFIni: TUF,
    pub UFFim: TUF,
    pub InfMunCarrega: std::vec::Vec<TMDFeInfMDFeIdeInfMunCarrega>,
    pub InfPercurso: std::vec::Vec<TMDFeInfMDFeIdeInfPercurso>,
    pub DhIniViagem: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub IndCanalVerde: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IndCarregaPosterior: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TMDFeInfMDFeIde {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            TpEmit: crate::XmlValue::read_value(&_value["TpEmit"])?,
            TpTransp: crate::XmlValue::read_value(&_value["TpTransp"])?,
            Mod: crate::XmlValue::read_value(&_value["Mod"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NMDF: crate::XmlValue::read_value(&_value["NMDF"])?,
            CMDF: crate::XmlValue::read_value(&_value["CMDF"])?,
            CDV: crate::XmlValue::read_value(&_value["CDV"])?,
            Modal: crate::XmlValue::read_value(&_value["Modal"])?,
            DhEmi: crate::XmlValue::read_value(&_value["DhEmi"])?,
            TpEmis: crate::XmlValue::read_value(&_value["TpEmis"])?,
            ProcEmi: crate::XmlValue::read_value(&_value["ProcEmi"])?,
            VerProc: crate::XmlValue::read_value(&_value["VerProc"])?,
            UFIni: crate::XmlValue::read_value(&_value["UFIni"])?,
            UFFim: crate::XmlValue::read_value(&_value["UFFim"])?,
            InfMunCarrega: crate::XmlValue::read_value(&_value["InfMunCarrega"])?,
            InfPercurso: crate::XmlValue::read_value(&_value["InfPercurso"])?,
            DhIniViagem: crate::XmlValue::read_value(&_value["DhIniViagem"])?,
            IndCanalVerde: crate::XmlValue::read_value(&_value["IndCanalVerde"])?,
            IndCarregaPosterior: crate::XmlValue::read_value(&_value["IndCarregaPosterior"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CUF".to_owned(), crate::XmlValue::write_value(&self.CUF));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("TpEmit".to_owned(), crate::XmlValue::write_value(&self.TpEmit));
        fields.insert("TpTransp".to_owned(), crate::XmlValue::write_value(&self.TpTransp));
        fields.insert("Mod".to_owned(), crate::XmlValue::write_value(&self.Mod));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NMDF".to_owned(), crate::XmlValue::write_value(&self.NMDF));
        fields.insert("CMDF".to_owned(), crate::XmlValue::write_value(&self.CMDF));
        fields.insert("CDV".to_owned(), crate::XmlValue::write_value(&self.CDV));
        fields.insert("Modal".to_owned(), crate::XmlValue::write_value(&self.Modal));
        fields.insert("DhEmi".to_owned(), crate::XmlValue::write_value(&self.DhEmi));
        fields.insert("TpEmis".to_owned(), crate::XmlValue::write_value(&self.TpEmis));
        fields.insert("ProcEmi".to_owned(), crate::XmlValue::write_value(&self.ProcEmi));
        fields.insert("VerProc".to_owned(), crate::XmlValue::write_value(&self.VerProc));
        fields.insert("UFIni".to_owned(), crate::XmlValue::write_value(&self.UFIni));
        fields.insert("UFFim".to_owned(), crate::XmlValue::write_value(&self.UFFim));
        fields.insert("InfMunCarrega".to_owned(), crate::XmlValue::write_value(&self.InfMunCarrega));
        fields.insert("InfPercurso".to_owned(), crate::XmlValue::write_value(&self.InfPercurso));
        fields.insert("DhIniViagem".to_owned(), crate::XmlValue::write_value(&self.DhIniViagem));
        fields.insert("IndCanalVerde".to_owned(), crate::XmlValue::write_value(&self.IndCanalVerde));
        fields.insert("IndCarregaPosterior".to_owned(), crate::XmlValue::write_value(&self.IndCarregaPosterior));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeEmit {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub IE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XNome: std::string::String,
    pub XFant: std::option::Option<std::boxed::Box<std::string::String>>,
    pub EnderEmit: TEndeEmi,
}
impl crate::XmlValue for TMDFeInfMDFeEmit {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            XFant: crate::XmlValue::read_value(&_value["XFant"])?,
            EnderEmit: crate::XmlValue::read_value(&_value["EnderEmit"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("XFant".to_owned(), crate::XmlValue::write_value(&self.XFant));
        fields.insert("EnderEmit".to_owned(), crate::XmlValue::write_value(&self.EnderEmit));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeInfModal {
    pub VersaoModal: std::string::String,
    pub Any: std::vec::Vec<RawElement>,
}
impl crate::XmlValue for TMDFeInfMDFeInfModal {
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
pub struct TMDFeInfMDFeInfDocInfMunDescargaInfCTePeri {
    pub NONU: std::string::String,
    pub XNomeAE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XClaRisco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GrEmb: std::option::Option<std::boxed::Box<std::string::String>>,
    pub QTotProd: std::string::String,
    pub QVolTipo: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TMDFeInfMDFeInfDocInfMunDescargaInfCTePeri {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NONU: crate::XmlValue::read_value(&_value["NONU"])?,
            XNomeAE: crate::XmlValue::read_value(&_value["XNomeAE"])?,
            XClaRisco: crate::XmlValue::read_value(&_value["XClaRisco"])?,
            GrEmb: crate::XmlValue::read_value(&_value["GrEmb"])?,
            QTotProd: crate::XmlValue::read_value(&_value["QTotProd"])?,
            QVolTipo: crate::XmlValue::read_value(&_value["QVolTipo"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NONU".to_owned(), crate::XmlValue::write_value(&self.NONU));
        fields.insert("XNomeAE".to_owned(), crate::XmlValue::write_value(&self.XNomeAE));
        fields.insert("XClaRisco".to_owned(), crate::XmlValue::write_value(&self.XClaRisco));
        fields.insert("GrEmb".to_owned(), crate::XmlValue::write_value(&self.GrEmb));
        fields.insert("QTotProd".to_owned(), crate::XmlValue::write_value(&self.QTotProd));
        fields.insert("QVolTipo".to_owned(), crate::XmlValue::write_value(&self.QVolTipo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfEntregaParcial {
    pub QtdTotal: TDec1104,
    pub QtdParcial: TDec1104,
}
impl crate::XmlValue for TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfEntregaParcial {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QtdTotal: crate::XmlValue::read_value(&_value["QtdTotal"])?,
            QtdParcial: crate::XmlValue::read_value(&_value["QtdParcial"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QtdTotal".to_owned(), crate::XmlValue::write_value(&self.QtdTotal));
        fields.insert("QtdParcial".to_owned(), crate::XmlValue::write_value(&self.QtdParcial));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfNFePrestParcial {
    pub ChNFe: TChCTe,
}
impl crate::XmlValue for TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfNFePrestParcial {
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
pub struct TMDFeInfMDFeInfDocInfMunDescargaInfCTe {
    pub ChCTe: TChCTe,
    pub SegCodBarra: std::option::Option<std::boxed::Box<TSegCodBarra>>,
    pub IndReentrega: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfUnidTransp: std::vec::Vec<TUnidadeTransp>,
    pub Peri: std::vec::Vec<TMDFeInfMDFeInfDocInfMunDescargaInfCTePeri>,
    pub InfEntregaParcial: std::option::Option<std::boxed::Box<TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfEntregaParcial>>,
    pub IndPrestacaoParcial: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfNFePrestParcial: std::vec::Vec<TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfNFePrestParcial>,
}
impl crate::XmlValue for TMDFeInfMDFeInfDocInfMunDescargaInfCTe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChCTe: crate::XmlValue::read_value(&_value["ChCTe"])?,
            SegCodBarra: crate::XmlValue::read_value(&_value["SegCodBarra"])?,
            IndReentrega: crate::XmlValue::read_value(&_value["IndReentrega"])?,
            InfUnidTransp: crate::XmlValue::read_value(&_value["InfUnidTransp"])?,
            Peri: crate::XmlValue::read_value(&_value["Peri"])?,
            InfEntregaParcial: crate::XmlValue::read_value(&_value["InfEntregaParcial"])?,
            IndPrestacaoParcial: crate::XmlValue::read_value(&_value["IndPrestacaoParcial"])?,
            InfNFePrestParcial: crate::XmlValue::read_value(&_value["InfNFePrestParcial"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChCTe".to_owned(), crate::XmlValue::write_value(&self.ChCTe));
        fields.insert("SegCodBarra".to_owned(), crate::XmlValue::write_value(&self.SegCodBarra));
        fields.insert("IndReentrega".to_owned(), crate::XmlValue::write_value(&self.IndReentrega));
        fields.insert("InfUnidTransp".to_owned(), crate::XmlValue::write_value(&self.InfUnidTransp));
        fields.insert("Peri".to_owned(), crate::XmlValue::write_value(&self.Peri));
        fields.insert("InfEntregaParcial".to_owned(), crate::XmlValue::write_value(&self.InfEntregaParcial));
        fields.insert("IndPrestacaoParcial".to_owned(), crate::XmlValue::write_value(&self.IndPrestacaoParcial));
        fields.insert("InfNFePrestParcial".to_owned(), crate::XmlValue::write_value(&self.InfNFePrestParcial));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeInfDocInfMunDescargaInfNFePeri {
    pub NONU: std::string::String,
    pub XNomeAE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XClaRisco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GrEmb: std::option::Option<std::boxed::Box<std::string::String>>,
    pub QTotProd: std::string::String,
    pub QVolTipo: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TMDFeInfMDFeInfDocInfMunDescargaInfNFePeri {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NONU: crate::XmlValue::read_value(&_value["NONU"])?,
            XNomeAE: crate::XmlValue::read_value(&_value["XNomeAE"])?,
            XClaRisco: crate::XmlValue::read_value(&_value["XClaRisco"])?,
            GrEmb: crate::XmlValue::read_value(&_value["GrEmb"])?,
            QTotProd: crate::XmlValue::read_value(&_value["QTotProd"])?,
            QVolTipo: crate::XmlValue::read_value(&_value["QVolTipo"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NONU".to_owned(), crate::XmlValue::write_value(&self.NONU));
        fields.insert("XNomeAE".to_owned(), crate::XmlValue::write_value(&self.XNomeAE));
        fields.insert("XClaRisco".to_owned(), crate::XmlValue::write_value(&self.XClaRisco));
        fields.insert("GrEmb".to_owned(), crate::XmlValue::write_value(&self.GrEmb));
        fields.insert("QTotProd".to_owned(), crate::XmlValue::write_value(&self.QTotProd));
        fields.insert("QVolTipo".to_owned(), crate::XmlValue::write_value(&self.QVolTipo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeInfDocInfMunDescargaInfNFe {
    pub ChNFe: TChNFe,
    pub SegCodBarra: std::option::Option<std::boxed::Box<TSegCodBarra>>,
    pub IndReentrega: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfUnidTransp: std::vec::Vec<TUnidadeTransp>,
    pub Peri: std::vec::Vec<TMDFeInfMDFeInfDocInfMunDescargaInfNFePeri>,
}
impl crate::XmlValue for TMDFeInfMDFeInfDocInfMunDescargaInfNFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChNFe: crate::XmlValue::read_value(&_value["ChNFe"])?,
            SegCodBarra: crate::XmlValue::read_value(&_value["SegCodBarra"])?,
            IndReentrega: crate::XmlValue::read_value(&_value["IndReentrega"])?,
            InfUnidTransp: crate::XmlValue::read_value(&_value["InfUnidTransp"])?,
            Peri: crate::XmlValue::read_value(&_value["Peri"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChNFe".to_owned(), crate::XmlValue::write_value(&self.ChNFe));
        fields.insert("SegCodBarra".to_owned(), crate::XmlValue::write_value(&self.SegCodBarra));
        fields.insert("IndReentrega".to_owned(), crate::XmlValue::write_value(&self.IndReentrega));
        fields.insert("InfUnidTransp".to_owned(), crate::XmlValue::write_value(&self.InfUnidTransp));
        fields.insert("Peri".to_owned(), crate::XmlValue::write_value(&self.Peri));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTranspPeri {
    pub NONU: std::string::String,
    pub XNomeAE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub XClaRisco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub GrEmb: std::option::Option<std::boxed::Box<std::string::String>>,
    pub QTotProd: std::string::String,
    pub QVolTipo: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTranspPeri {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NONU: crate::XmlValue::read_value(&_value["NONU"])?,
            XNomeAE: crate::XmlValue::read_value(&_value["XNomeAE"])?,
            XClaRisco: crate::XmlValue::read_value(&_value["XClaRisco"])?,
            GrEmb: crate::XmlValue::read_value(&_value["GrEmb"])?,
            QTotProd: crate::XmlValue::read_value(&_value["QTotProd"])?,
            QVolTipo: crate::XmlValue::read_value(&_value["QVolTipo"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NONU".to_owned(), crate::XmlValue::write_value(&self.NONU));
        fields.insert("XNomeAE".to_owned(), crate::XmlValue::write_value(&self.XNomeAE));
        fields.insert("XClaRisco".to_owned(), crate::XmlValue::write_value(&self.XClaRisco));
        fields.insert("GrEmb".to_owned(), crate::XmlValue::write_value(&self.GrEmb));
        fields.insert("QTotProd".to_owned(), crate::XmlValue::write_value(&self.QTotProd));
        fields.insert("QVolTipo".to_owned(), crate::XmlValue::write_value(&self.QVolTipo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTransp {
    pub ChMDFe: TChNFe,
    pub IndReentrega: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfUnidTransp: std::vec::Vec<TUnidadeTransp>,
    pub Peri: std::vec::Vec<TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTranspPeri>,
}
impl crate::XmlValue for TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTransp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChMDFe: crate::XmlValue::read_value(&_value["ChMDFe"])?,
            IndReentrega: crate::XmlValue::read_value(&_value["IndReentrega"])?,
            InfUnidTransp: crate::XmlValue::read_value(&_value["InfUnidTransp"])?,
            Peri: crate::XmlValue::read_value(&_value["Peri"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChMDFe".to_owned(), crate::XmlValue::write_value(&self.ChMDFe));
        fields.insert("IndReentrega".to_owned(), crate::XmlValue::write_value(&self.IndReentrega));
        fields.insert("InfUnidTransp".to_owned(), crate::XmlValue::write_value(&self.InfUnidTransp));
        fields.insert("Peri".to_owned(), crate::XmlValue::write_value(&self.Peri));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeInfDocInfMunDescarga {
    pub CMunDescarga: TCodMunIBGE,
    pub XMunDescarga: std::string::String,
    pub InfCTe: std::vec::Vec<TMDFeInfMDFeInfDocInfMunDescargaInfCTe>,
    pub InfNFe: std::vec::Vec<TMDFeInfMDFeInfDocInfMunDescargaInfNFe>,
    pub InfMDFeTransp: std::vec::Vec<TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTransp>,
}
impl crate::XmlValue for TMDFeInfMDFeInfDocInfMunDescarga {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CMunDescarga: crate::XmlValue::read_value(&_value["CMunDescarga"])?,
            XMunDescarga: crate::XmlValue::read_value(&_value["XMunDescarga"])?,
            InfCTe: crate::XmlValue::read_value(&_value["InfCTe"])?,
            InfNFe: crate::XmlValue::read_value(&_value["InfNFe"])?,
            InfMDFeTransp: crate::XmlValue::read_value(&_value["InfMDFeTransp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CMunDescarga".to_owned(), crate::XmlValue::write_value(&self.CMunDescarga));
        fields.insert("XMunDescarga".to_owned(), crate::XmlValue::write_value(&self.XMunDescarga));
        fields.insert("InfCTe".to_owned(), crate::XmlValue::write_value(&self.InfCTe));
        fields.insert("InfNFe".to_owned(), crate::XmlValue::write_value(&self.InfNFe));
        fields.insert("InfMDFeTransp".to_owned(), crate::XmlValue::write_value(&self.InfMDFeTransp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeInfDoc {
    pub InfMunDescarga: std::vec::Vec<TMDFeInfMDFeInfDocInfMunDescarga>,
}
impl crate::XmlValue for TMDFeInfMDFeInfDoc {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfMunDescarga: crate::XmlValue::read_value(&_value["InfMunDescarga"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfMunDescarga".to_owned(), crate::XmlValue::write_value(&self.InfMunDescarga));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeSegInfResp {
    pub RespSeg: std::string::String,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
}
impl crate::XmlValue for TMDFeInfMDFeSegInfResp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            RespSeg: crate::XmlValue::read_value(&_value["RespSeg"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("RespSeg".to_owned(), crate::XmlValue::write_value(&self.RespSeg));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeSegInfSeg {
    pub XSeg: std::string::String,
    pub CNPJ: TCNPJOpc,
}
impl crate::XmlValue for TMDFeInfMDFeSegInfSeg {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XSeg: crate::XmlValue::read_value(&_value["XSeg"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XSeg".to_owned(), crate::XmlValue::write_value(&self.XSeg));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeSeg {
    pub InfResp: TMDFeInfMDFeSegInfResp,
    pub InfSeg: std::option::Option<std::boxed::Box<TMDFeInfMDFeSegInfSeg>>,
    pub NApol: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NAver: std::vec::Vec<std::string::String>,
}
impl crate::XmlValue for TMDFeInfMDFeSeg {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfResp: crate::XmlValue::read_value(&_value["InfResp"])?,
            InfSeg: crate::XmlValue::read_value(&_value["InfSeg"])?,
            NApol: crate::XmlValue::read_value(&_value["NApol"])?,
            NAver: crate::XmlValue::read_value(&_value["NAver"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfResp".to_owned(), crate::XmlValue::write_value(&self.InfResp));
        fields.insert("InfSeg".to_owned(), crate::XmlValue::write_value(&self.InfSeg));
        fields.insert("NApol".to_owned(), crate::XmlValue::write_value(&self.NApol));
        fields.insert("NAver".to_owned(), crate::XmlValue::write_value(&self.NAver));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeProdPredInfLotacaoInfLocalCarrega {
    pub CEP: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Latitude: std::option::Option<std::boxed::Box<TLatitude>>,
    pub Longitude: std::option::Option<std::boxed::Box<TLongitude>>,
}
impl crate::XmlValue for TMDFeInfMDFeProdPredInfLotacaoInfLocalCarrega {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CEP: crate::XmlValue::read_value(&_value["CEP"])?,
            Latitude: crate::XmlValue::read_value(&_value["Latitude"])?,
            Longitude: crate::XmlValue::read_value(&_value["Longitude"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CEP".to_owned(), crate::XmlValue::write_value(&self.CEP));
        fields.insert("Latitude".to_owned(), crate::XmlValue::write_value(&self.Latitude));
        fields.insert("Longitude".to_owned(), crate::XmlValue::write_value(&self.Longitude));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeProdPredInfLotacaoInfLocalDescarrega {
    pub CEP: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Latitude: std::option::Option<std::boxed::Box<TLatitude>>,
    pub Longitude: std::option::Option<std::boxed::Box<TLongitude>>,
}
impl crate::XmlValue for TMDFeInfMDFeProdPredInfLotacaoInfLocalDescarrega {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CEP: crate::XmlValue::read_value(&_value["CEP"])?,
            Latitude: crate::XmlValue::read_value(&_value["Latitude"])?,
            Longitude: crate::XmlValue::read_value(&_value["Longitude"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CEP".to_owned(), crate::XmlValue::write_value(&self.CEP));
        fields.insert("Latitude".to_owned(), crate::XmlValue::write_value(&self.Latitude));
        fields.insert("Longitude".to_owned(), crate::XmlValue::write_value(&self.Longitude));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeProdPredInfLotacao {
    pub InfLocalCarrega: TMDFeInfMDFeProdPredInfLotacaoInfLocalCarrega,
    pub InfLocalDescarrega: TMDFeInfMDFeProdPredInfLotacaoInfLocalDescarrega,
}
impl crate::XmlValue for TMDFeInfMDFeProdPredInfLotacao {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfLocalCarrega: crate::XmlValue::read_value(&_value["InfLocalCarrega"])?,
            InfLocalDescarrega: crate::XmlValue::read_value(&_value["InfLocalDescarrega"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfLocalCarrega".to_owned(), crate::XmlValue::write_value(&self.InfLocalCarrega));
        fields.insert("InfLocalDescarrega".to_owned(), crate::XmlValue::write_value(&self.InfLocalDescarrega));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeProdPred {
    pub TpCarga: std::string::String,
    pub XProd: std::string::String,
    pub CEAN: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NCM: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfLotacao: std::option::Option<std::boxed::Box<TMDFeInfMDFeProdPredInfLotacao>>,
}
impl crate::XmlValue for TMDFeInfMDFeProdPred {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpCarga: crate::XmlValue::read_value(&_value["TpCarga"])?,
            XProd: crate::XmlValue::read_value(&_value["XProd"])?,
            CEAN: crate::XmlValue::read_value(&_value["CEAN"])?,
            NCM: crate::XmlValue::read_value(&_value["NCM"])?,
            InfLotacao: crate::XmlValue::read_value(&_value["InfLotacao"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpCarga".to_owned(), crate::XmlValue::write_value(&self.TpCarga));
        fields.insert("XProd".to_owned(), crate::XmlValue::write_value(&self.XProd));
        fields.insert("CEAN".to_owned(), crate::XmlValue::write_value(&self.CEAN));
        fields.insert("NCM".to_owned(), crate::XmlValue::write_value(&self.NCM));
        fields.insert("InfLotacao".to_owned(), crate::XmlValue::write_value(&self.InfLotacao));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeTot {
    pub QCTe: std::option::Option<std::boxed::Box<std::string::String>>,
    pub QNFe: std::option::Option<std::boxed::Box<std::string::String>>,
    pub QMDFe: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VCarga: TDec1302,
    pub CUnid: std::string::String,
    pub QCarga: TDec1104,
}
impl crate::XmlValue for TMDFeInfMDFeTot {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QCTe: crate::XmlValue::read_value(&_value["QCTe"])?,
            QNFe: crate::XmlValue::read_value(&_value["QNFe"])?,
            QMDFe: crate::XmlValue::read_value(&_value["QMDFe"])?,
            VCarga: crate::XmlValue::read_value(&_value["VCarga"])?,
            CUnid: crate::XmlValue::read_value(&_value["CUnid"])?,
            QCarga: crate::XmlValue::read_value(&_value["QCarga"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QCTe".to_owned(), crate::XmlValue::write_value(&self.QCTe));
        fields.insert("QNFe".to_owned(), crate::XmlValue::write_value(&self.QNFe));
        fields.insert("QMDFe".to_owned(), crate::XmlValue::write_value(&self.QMDFe));
        fields.insert("VCarga".to_owned(), crate::XmlValue::write_value(&self.VCarga));
        fields.insert("CUnid".to_owned(), crate::XmlValue::write_value(&self.CUnid));
        fields.insert("QCarga".to_owned(), crate::XmlValue::write_value(&self.QCarga));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeLacres {
    pub NLacre: std::string::String,
}
impl crate::XmlValue for TMDFeInfMDFeLacres {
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
pub struct TMDFeInfMDFeAutXML {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
}
impl crate::XmlValue for TMDFeInfMDFeAutXML {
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
pub struct TMDFeInfMDFeInfAdic {
    pub InfAdFisco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfCpl: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TMDFeInfMDFeInfAdic {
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
pub struct TMDFeInfMDFeInfSolicNFF {
    pub XSolic: std::string::String,
}
impl crate::XmlValue for TMDFeInfMDFeInfSolicNFF {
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
pub struct TMDFeInfMDFeInfPAAPAASignature {
    pub SignatureValue: Base64Binary,
    pub RSAKeyValue: TRSAKeyValueType,
}
impl crate::XmlValue for TMDFeInfMDFeInfPAAPAASignature {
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
pub struct TMDFeInfMDFeInfPAA {
    pub CNPJPAA: TCNPJ,
    pub PAASignature: TMDFeInfMDFeInfPAAPAASignature,
}
impl crate::XmlValue for TMDFeInfMDFeInfPAA {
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
pub struct TMDFeInfMDFe {
    pub Versao: TVerMDe,
    pub ID: std::string::String,
    pub Ide: TMDFeInfMDFeIde,
    pub Emit: TMDFeInfMDFeEmit,
    pub InfModal: TMDFeInfMDFeInfModal,
    pub InfDoc: TMDFeInfMDFeInfDoc,
    pub Seg: std::vec::Vec<TMDFeInfMDFeSeg>,
    pub ProdPred: std::option::Option<std::boxed::Box<TMDFeInfMDFeProdPred>>,
    pub Tot: TMDFeInfMDFeTot,
    pub Lacres: std::vec::Vec<TMDFeInfMDFeLacres>,
    pub AutXML: std::vec::Vec<TMDFeInfMDFeAutXML>,
    pub InfAdic: std::option::Option<std::boxed::Box<TMDFeInfMDFeInfAdic>>,
    pub InfRespTec: std::option::Option<std::boxed::Box<TRespTec>>,
    pub InfSolicNFF: std::option::Option<std::boxed::Box<TMDFeInfMDFeInfSolicNFF>>,
    pub InfPAA: std::option::Option<std::boxed::Box<TMDFeInfMDFeInfPAA>>,
}
impl crate::XmlValue for TMDFeInfMDFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            Ide: crate::XmlValue::read_value(&_value["Ide"])?,
            Emit: crate::XmlValue::read_value(&_value["Emit"])?,
            InfModal: crate::XmlValue::read_value(&_value["InfModal"])?,
            InfDoc: crate::XmlValue::read_value(&_value["InfDoc"])?,
            Seg: crate::XmlValue::read_value(&_value["Seg"])?,
            ProdPred: crate::XmlValue::read_value(&_value["ProdPred"])?,
            Tot: crate::XmlValue::read_value(&_value["Tot"])?,
            Lacres: crate::XmlValue::read_value(&_value["Lacres"])?,
            AutXML: crate::XmlValue::read_value(&_value["AutXML"])?,
            InfAdic: crate::XmlValue::read_value(&_value["InfAdic"])?,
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
        fields.insert("Emit".to_owned(), crate::XmlValue::write_value(&self.Emit));
        fields.insert("InfModal".to_owned(), crate::XmlValue::write_value(&self.InfModal));
        fields.insert("InfDoc".to_owned(), crate::XmlValue::write_value(&self.InfDoc));
        fields.insert("Seg".to_owned(), crate::XmlValue::write_value(&self.Seg));
        fields.insert("ProdPred".to_owned(), crate::XmlValue::write_value(&self.ProdPred));
        fields.insert("Tot".to_owned(), crate::XmlValue::write_value(&self.Tot));
        fields.insert("Lacres".to_owned(), crate::XmlValue::write_value(&self.Lacres));
        fields.insert("AutXML".to_owned(), crate::XmlValue::write_value(&self.AutXML));
        fields.insert("InfAdic".to_owned(), crate::XmlValue::write_value(&self.InfAdic));
        fields.insert("InfRespTec".to_owned(), crate::XmlValue::write_value(&self.InfRespTec));
        fields.insert("InfSolicNFF".to_owned(), crate::XmlValue::write_value(&self.InfSolicNFF));
        fields.insert("InfPAA".to_owned(), crate::XmlValue::write_value(&self.InfPAA));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFeInfMDFeSupl {
    pub QRCodMDFe: std::string::String,
}
impl crate::XmlValue for TMDFeInfMDFeSupl {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            QRCodMDFe: crate::XmlValue::read_value(&_value["QRCodMDFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("QRCodMDFe".to_owned(), crate::XmlValue::write_value(&self.QRCodMDFe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TMDFe {
    pub InfMDFe: TMDFeInfMDFe,
    pub InfMDFeSupl: std::option::Option<std::boxed::Box<TMDFeInfMDFeSupl>>,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TMDFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfMDFe: crate::XmlValue::read_value(&_value["InfMDFe"])?,
            InfMDFeSupl: crate::XmlValue::read_value(&_value["InfMDFeSupl"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfMDFe".to_owned(), crate::XmlValue::write_value(&self.InfMDFe));
        fields.insert("InfMDFeSupl".to_owned(), crate::XmlValue::write_value(&self.InfMDFeSupl));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
pub type TMed = std::string::String;
pub type TModDoc = std::string::String;
pub type TModMD = std::string::String;
pub type TModalMD = std::string::String;
pub type TMotivo = std::string::String;
pub type TNF = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TNFeNFInfNFe {
    pub ChNFe: TChNFe,
    pub PIN: std::option::Option<std::boxed::Box<TPIN>>,
}
impl crate::XmlValue for TNFeNFInfNFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChNFe: crate::XmlValue::read_value(&_value["ChNFe"])?,
            PIN: crate::XmlValue::read_value(&_value["PIN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChNFe".to_owned(), crate::XmlValue::write_value(&self.ChNFe));
        fields.insert("PIN".to_owned(), crate::XmlValue::write_value(&self.PIN));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeNFInfNFEmi {
    pub CNPJ: TCNPJ,
    pub XNome: std::string::String,
    pub UF: TUF,
}
impl crate::XmlValue for TNFeNFInfNFEmi {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("UF".to_owned(), crate::XmlValue::write_value(&self.UF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeNFInfNFDest {
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub XNome: std::string::String,
    pub UF: TUF,
}
impl crate::XmlValue for TNFeNFInfNFDest {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("UF".to_owned(), crate::XmlValue::write_value(&self.UF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeNFInfNF {
    pub Emi: TNFeNFInfNFEmi,
    pub Dest: TNFeNFInfNFDest,
    pub Serie: std::string::String,
    pub NNF: std::string::String,
    pub DEmi: TData,
    pub VNF: TDec1302,
    pub PIN: std::option::Option<std::boxed::Box<TPIN>>,
}
impl crate::XmlValue for TNFeNFInfNF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Emi: crate::XmlValue::read_value(&_value["Emi"])?,
            Dest: crate::XmlValue::read_value(&_value["Dest"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NNF: crate::XmlValue::read_value(&_value["NNF"])?,
            DEmi: crate::XmlValue::read_value(&_value["DEmi"])?,
            VNF: crate::XmlValue::read_value(&_value["VNF"])?,
            PIN: crate::XmlValue::read_value(&_value["PIN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Emi".to_owned(), crate::XmlValue::write_value(&self.Emi));
        fields.insert("Dest".to_owned(), crate::XmlValue::write_value(&self.Dest));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NNF".to_owned(), crate::XmlValue::write_value(&self.NNF));
        fields.insert("DEmi".to_owned(), crate::XmlValue::write_value(&self.DEmi));
        fields.insert("VNF".to_owned(), crate::XmlValue::write_value(&self.VNF));
        fields.insert("PIN".to_owned(), crate::XmlValue::write_value(&self.PIN));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TNFeNF {
    pub InfNFe: std::option::Option<std::boxed::Box<TNFeNFInfNFe>>,
    pub InfNF: std::option::Option<std::boxed::Box<TNFeNFInfNF>>,
}
impl crate::XmlValue for TNFeNF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfNFe: crate::XmlValue::read_value(&_value["InfNFe"])?,
            InfNF: crate::XmlValue::read_value(&_value["InfNF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfNFe".to_owned(), crate::XmlValue::write_value(&self.InfNFe));
        fields.insert("InfNF".to_owned(), crate::XmlValue::write_value(&self.InfNF));
        serde_json::Value::Object(fields)
    }
}
pub type TNSU = std::string::String;
pub type TPIN = std::string::String;
pub type TPlaca = std::string::String;
pub type TProcEmi = std::string::String;
pub type TProt = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TProtMDFeInfProt {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub TpAmb: TAmb,
    pub VerAplic: TVerAplic,
    pub ChMDFe: TChMDFe,
    pub DhRecbto: TDateTimeUTC,
    pub NProt: std::option::Option<std::boxed::Box<TProt>>,
    pub DigVal: std::option::Option<std::boxed::Box<DigestValueType>>,
    pub CStat: std::string::String,
    pub XMotivo: TMotivo,
}
impl crate::XmlValue for TProtMDFeInfProt {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            ChMDFe: crate::XmlValue::read_value(&_value["ChMDFe"])?,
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
        fields.insert("ChMDFe".to_owned(), crate::XmlValue::write_value(&self.ChMDFe));
        fields.insert("DhRecbto".to_owned(), crate::XmlValue::write_value(&self.DhRecbto));
        fields.insert("NProt".to_owned(), crate::XmlValue::write_value(&self.NProt));
        fields.insert("DigVal".to_owned(), crate::XmlValue::write_value(&self.DigVal));
        fields.insert("CStat".to_owned(), crate::XmlValue::write_value(&self.CStat));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TProtMDFeInfFisco {
    pub CMsg: std::string::String,
    pub XMsg: TMotivo,
}
impl crate::XmlValue for TProtMDFeInfFisco {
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
pub struct TProtMDFe {
    pub Versao: TVerMDe,
    pub InfProt: TProtMDFeInfProt,
    pub InfFisco: std::option::Option<std::boxed::Box<TProtMDFeInfFisco>>,
    pub Signature: std::option::Option<std::boxed::Box<SignatureType>>,
}
impl crate::XmlValue for TProtMDFe {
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
pub struct TRetEnviMDFeInfRec {
    pub NRec: TRec,
    pub DhRecbto: DateTime,
    pub TMed: std::string::String,
}
impl crate::XmlValue for TRetEnviMDFeInfRec {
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
pub struct TRetEnviMDFe {
    pub Versao: TVerMDe,
    pub TpAmb: RawElement,
    pub CUF: TCodUFIBGE,
    pub VerAplic: TVerAplic,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub InfRec: std::option::Option<std::boxed::Box<TRetEnviMDFeInfRec>>,
}
impl crate::XmlValue for TRetEnviMDFe {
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
pub struct TRetMDFe {
    pub Versao: TVerMDe,
    pub TpAmb: RawElement,
    pub CUF: TCodUFIBGE,
    pub VerAplic: TVerAplic,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub ProtMDFe: std::option::Option<std::boxed::Box<TProtMDFe>>,
}
impl crate::XmlValue for TRetMDFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            CUF: crate::XmlValue::read_value(&_value["CUF"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            ProtMDFe: crate::XmlValue::read_value(&_value["ProtMDFe"])?,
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
        fields.insert("ProtMDFe".to_owned(), crate::XmlValue::write_value(&self.ProtMDFe));
        serde_json::Value::Object(fields)
    }
}
pub type TSegCodBarra = std::string::String;
pub type TSerie = std::string::String;
pub type TServ = std::string::String;
pub type TStat = std::string::String;
pub type TString = std::string::String;
pub type TTime = std::string::String;
pub type TTransp = std::string::String;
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
    pub QtdRat: std::option::Option<std::boxed::Box<std::string::String>>,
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
pub type TVerMDe = std::string::String;
pub type Tano = std::string::String;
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
pub type DateTime = std::string::String;
pub type Integer = std::string::String;
pub type String = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct AquavContentInfTermCarreg {
    pub CTermCarreg: std::string::String,
    pub XTermCarreg: std::string::String,
}
impl crate::XmlValue for AquavContentInfTermCarreg {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CTermCarreg: crate::XmlValue::read_value(&_value["CTermCarreg"])?,
            XTermCarreg: crate::XmlValue::read_value(&_value["XTermCarreg"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CTermCarreg".to_owned(), crate::XmlValue::write_value(&self.CTermCarreg));
        fields.insert("XTermCarreg".to_owned(), crate::XmlValue::write_value(&self.XTermCarreg));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct AquavContentInfTermDescarreg {
    pub CTermDescarreg: std::string::String,
    pub XTermDescarreg: std::string::String,
}
impl crate::XmlValue for AquavContentInfTermDescarreg {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CTermDescarreg: crate::XmlValue::read_value(&_value["CTermDescarreg"])?,
            XTermDescarreg: crate::XmlValue::read_value(&_value["XTermDescarreg"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CTermDescarreg".to_owned(), crate::XmlValue::write_value(&self.CTermDescarreg));
        fields.insert("XTermDescarreg".to_owned(), crate::XmlValue::write_value(&self.XTermDescarreg));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct AquavContentInfEmbComb {
    pub CEmbComb: std::string::String,
    pub XBalsa: std::string::String,
}
impl crate::XmlValue for AquavContentInfEmbComb {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CEmbComb: crate::XmlValue::read_value(&_value["CEmbComb"])?,
            XBalsa: crate::XmlValue::read_value(&_value["XBalsa"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CEmbComb".to_owned(), crate::XmlValue::write_value(&self.CEmbComb));
        fields.insert("XBalsa".to_owned(), crate::XmlValue::write_value(&self.XBalsa));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct AquavContentInfUnidCargaVazia {
    pub IDUnidCargaVazia: TContainer,
    pub TpUnidCargaVazia: std::string::String,
}
impl crate::XmlValue for AquavContentInfUnidCargaVazia {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IDUnidCargaVazia: crate::XmlValue::read_value(&_value["IDUnidCargaVazia"])?,
            TpUnidCargaVazia: crate::XmlValue::read_value(&_value["TpUnidCargaVazia"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IDUnidCargaVazia".to_owned(), crate::XmlValue::write_value(&self.IDUnidCargaVazia));
        fields.insert("TpUnidCargaVazia".to_owned(), crate::XmlValue::write_value(&self.TpUnidCargaVazia));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct AquavContentInfUnidTranspVazia {
    pub IDUnidTranspVazia: TContainer,
    pub TpUnidTranspVazia: std::string::String,
}
impl crate::XmlValue for AquavContentInfUnidTranspVazia {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IDUnidTranspVazia: crate::XmlValue::read_value(&_value["IDUnidTranspVazia"])?,
            TpUnidTranspVazia: crate::XmlValue::read_value(&_value["TpUnidTranspVazia"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IDUnidTranspVazia".to_owned(), crate::XmlValue::write_value(&self.IDUnidTranspVazia));
        fields.insert("TpUnidTranspVazia".to_owned(), crate::XmlValue::write_value(&self.TpUnidTranspVazia));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct AquavContent {
    pub Irin: std::string::String,
    pub TpEmb: std::string::String,
    pub CEmbar: std::string::String,
    pub XEmbar: std::string::String,
    pub NViag: std::string::String,
    pub CPrtEmb: std::string::String,
    pub CPrtDest: std::string::String,
    pub PrtTrans: std::option::Option<std::boxed::Box<std::string::String>>,
    pub TpNav: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfTermCarreg: std::vec::Vec<AquavContentInfTermCarreg>,
    pub InfTermDescarreg: std::vec::Vec<AquavContentInfTermDescarreg>,
    pub InfEmbComb: std::vec::Vec<AquavContentInfEmbComb>,
    pub InfUnidCargaVazia: std::vec::Vec<AquavContentInfUnidCargaVazia>,
    pub InfUnidTranspVazia: std::vec::Vec<AquavContentInfUnidTranspVazia>,
    pub MMSI: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for AquavContent {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Irin: crate::XmlValue::read_value(&_value["Irin"])?,
            TpEmb: crate::XmlValue::read_value(&_value["TpEmb"])?,
            CEmbar: crate::XmlValue::read_value(&_value["CEmbar"])?,
            XEmbar: crate::XmlValue::read_value(&_value["XEmbar"])?,
            NViag: crate::XmlValue::read_value(&_value["NViag"])?,
            CPrtEmb: crate::XmlValue::read_value(&_value["CPrtEmb"])?,
            CPrtDest: crate::XmlValue::read_value(&_value["CPrtDest"])?,
            PrtTrans: crate::XmlValue::read_value(&_value["PrtTrans"])?,
            TpNav: crate::XmlValue::read_value(&_value["TpNav"])?,
            InfTermCarreg: crate::XmlValue::read_value(&_value["InfTermCarreg"])?,
            InfTermDescarreg: crate::XmlValue::read_value(&_value["InfTermDescarreg"])?,
            InfEmbComb: crate::XmlValue::read_value(&_value["InfEmbComb"])?,
            InfUnidCargaVazia: crate::XmlValue::read_value(&_value["InfUnidCargaVazia"])?,
            InfUnidTranspVazia: crate::XmlValue::read_value(&_value["InfUnidTranspVazia"])?,
            MMSI: crate::XmlValue::read_value(&_value["MMSI"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Irin".to_owned(), crate::XmlValue::write_value(&self.Irin));
        fields.insert("TpEmb".to_owned(), crate::XmlValue::write_value(&self.TpEmb));
        fields.insert("CEmbar".to_owned(), crate::XmlValue::write_value(&self.CEmbar));
        fields.insert("XEmbar".to_owned(), crate::XmlValue::write_value(&self.XEmbar));
        fields.insert("NViag".to_owned(), crate::XmlValue::write_value(&self.NViag));
        fields.insert("CPrtEmb".to_owned(), crate::XmlValue::write_value(&self.CPrtEmb));
        fields.insert("CPrtDest".to_owned(), crate::XmlValue::write_value(&self.CPrtDest));
        fields.insert("PrtTrans".to_owned(), crate::XmlValue::write_value(&self.PrtTrans));
        fields.insert("TpNav".to_owned(), crate::XmlValue::write_value(&self.TpNav));
        fields.insert("InfTermCarreg".to_owned(), crate::XmlValue::write_value(&self.InfTermCarreg));
        fields.insert("InfTermDescarreg".to_owned(), crate::XmlValue::write_value(&self.InfTermDescarreg));
        fields.insert("InfEmbComb".to_owned(), crate::XmlValue::write_value(&self.InfEmbComb));
        fields.insert("InfUnidCargaVazia".to_owned(), crate::XmlValue::write_value(&self.InfUnidCargaVazia));
        fields.insert("InfUnidTranspVazia".to_owned(), crate::XmlValue::write_value(&self.InfUnidTranspVazia));
        fields.insert("MMSI".to_owned(), crate::XmlValue::write_value(&self.MMSI));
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
pub const XML_LAYOUTS_JSON: &str = r##"{"Aquav":[["XMLName","http://www.portalfiscal.inf.br/mdfe aquav","string",false],["Content","","AquavContent",false]],"AquavContent":[["Irin","http://www.portalfiscal.inf.br/mdfe irin","string",false],["TpEmb","http://www.portalfiscal.inf.br/mdfe tpEmb","string",false],["CEmbar","http://www.portalfiscal.inf.br/mdfe cEmbar","string",false],["XEmbar","http://www.portalfiscal.inf.br/mdfe xEmbar","string",false],["NViag","http://www.portalfiscal.inf.br/mdfe nViag","string",false],["CPrtEmb","http://www.portalfiscal.inf.br/mdfe cPrtEmb","string",false],["CPrtDest","http://www.portalfiscal.inf.br/mdfe cPrtDest","string",false],["PrtTrans","http://www.portalfiscal.inf.br/mdfe prtTrans,omitempty","string",false],["TpNav","http://www.portalfiscal.inf.br/mdfe tpNav,omitempty","string",false],["InfTermCarreg","http://www.portalfiscal.inf.br/mdfe infTermCarreg,omitempty","AquavContentInfTermCarreg",true],["InfTermDescarreg","http://www.portalfiscal.inf.br/mdfe infTermDescarreg,omitempty","AquavContentInfTermDescarreg",true],["InfEmbComb","http://www.portalfiscal.inf.br/mdfe infEmbComb,omitempty","AquavContentInfEmbComb",true],["InfUnidCargaVazia","http://www.portalfiscal.inf.br/mdfe infUnidCargaVazia,omitempty","AquavContentInfUnidCargaVazia",true],["InfUnidTranspVazia","http://www.portalfiscal.inf.br/mdfe infUnidTranspVazia,omitempty","AquavContentInfUnidTranspVazia",true],["MMSI","http://www.portalfiscal.inf.br/mdfe MMSI,omitempty","string",false]],"AquavContentInfEmbComb":[["CEmbComb","http://www.portalfiscal.inf.br/mdfe cEmbComb","string",false],["XBalsa","http://www.portalfiscal.inf.br/mdfe xBalsa","string",false]],"AquavContentInfTermCarreg":[["CTermCarreg","http://www.portalfiscal.inf.br/mdfe cTermCarreg","string",false],["XTermCarreg","http://www.portalfiscal.inf.br/mdfe xTermCarreg","string",false]],"AquavContentInfTermDescarreg":[["CTermDescarreg","http://www.portalfiscal.inf.br/mdfe cTermDescarreg","string",false],["XTermDescarreg","http://www.portalfiscal.inf.br/mdfe xTermDescarreg","string",false]],"AquavContentInfUnidCargaVazia":[["IDUnidCargaVazia","http://www.portalfiscal.inf.br/mdfe idUnidCargaVazia","TContainer",false],["TpUnidCargaVazia","http://www.portalfiscal.inf.br/mdfe tpUnidCargaVazia","string",false]],"AquavContentInfUnidTranspVazia":[["IDUnidTranspVazia","http://www.portalfiscal.inf.br/mdfe idUnidTranspVazia","TContainer",false],["TpUnidTranspVazia","http://www.portalfiscal.inf.br/mdfe tpUnidTranspVazia","string",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TEndOrg":[["XLgr","http://www.portalfiscal.inf.br/mdfe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/mdfe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/mdfe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/mdfe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/mdfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/mdfe xMun","string",false],["CEP","http://www.portalfiscal.inf.br/mdfe CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/mdfe cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/mdfe xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/mdfe fone,omitempty","string",false]],"TEndReEnt":[["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/mdfe xNome","string",false],["XLgr","http://www.portalfiscal.inf.br/mdfe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/mdfe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/mdfe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/mdfe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/mdfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/mdfe xMun","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF","TUF",false]],"TEndeEmi":[["XLgr","http://www.portalfiscal.inf.br/mdfe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/mdfe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/mdfe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/mdfe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/mdfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/mdfe xMun","string",false],["CEP","http://www.portalfiscal.inf.br/mdfe CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF","TUF",false],["Fone","http://www.portalfiscal.inf.br/mdfe fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/mdfe email,omitempty","TEmail",false]],"TEnderFer":[["XLgr","http://www.portalfiscal.inf.br/mdfe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/mdfe nro,omitempty","string",false],["XCpl","http://www.portalfiscal.inf.br/mdfe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/mdfe xBairro,omitempty","string",false],["CMun","http://www.portalfiscal.inf.br/mdfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/mdfe xMun","string",false],["CEP","http://www.portalfiscal.inf.br/mdfe CEP","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF","TUF",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/mdfe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/mdfe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/mdfe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/mdfe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/mdfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/mdfe xMun","string",false],["CEP","http://www.portalfiscal.inf.br/mdfe CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/mdfe cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/mdfe xPais,omitempty","string",false]],"TEndernac":[["XLgr","http://www.portalfiscal.inf.br/mdfe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/mdfe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/mdfe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/mdfe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/mdfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/mdfe xMun","string",false],["CEP","http://www.portalfiscal.inf.br/mdfe CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF","TUF",false]],"TEnviMDFe":[["Versao","versao,attr","TVerMDe",false],["IDLote","http://www.portalfiscal.inf.br/mdfe idLote","TIDLote",false],["MDFe","http://www.portalfiscal.inf.br/mdfe MDFe","TMDFe",false]],"TLocal":[["CMun","http://www.portalfiscal.inf.br/mdfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/mdfe xMun","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF","TUF",false]],"TMDFe":[["InfMDFe","http://www.portalfiscal.inf.br/mdfe infMDFe","TMDFeInfMDFe",false],["InfMDFeSupl","http://www.portalfiscal.inf.br/mdfe infMDFeSupl,omitempty","TMDFeInfMDFeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TMDFeInfMDFe":[["Versao","versao,attr","TVerMDe",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/mdfe ide","TMDFeInfMDFeIde",false],["Emit","http://www.portalfiscal.inf.br/mdfe emit","TMDFeInfMDFeEmit",false],["InfModal","http://www.portalfiscal.inf.br/mdfe infModal","TMDFeInfMDFeInfModal",false],["InfDoc","http://www.portalfiscal.inf.br/mdfe infDoc","TMDFeInfMDFeInfDoc",false],["Seg","http://www.portalfiscal.inf.br/mdfe seg,omitempty","TMDFeInfMDFeSeg",true],["ProdPred","http://www.portalfiscal.inf.br/mdfe prodPred,omitempty","TMDFeInfMDFeProdPred",false],["Tot","http://www.portalfiscal.inf.br/mdfe tot","TMDFeInfMDFeTot",false],["Lacres","http://www.portalfiscal.inf.br/mdfe lacres,omitempty","TMDFeInfMDFeLacres",true],["AutXML","http://www.portalfiscal.inf.br/mdfe autXML,omitempty","TMDFeInfMDFeAutXML",true],["InfAdic","http://www.portalfiscal.inf.br/mdfe infAdic,omitempty","TMDFeInfMDFeInfAdic",false],["InfRespTec","http://www.portalfiscal.inf.br/mdfe infRespTec,omitempty","TRespTec",false],["InfSolicNFF","http://www.portalfiscal.inf.br/mdfe infSolicNFF,omitempty","TMDFeInfMDFeInfSolicNFF",false],["InfPAA","http://www.portalfiscal.inf.br/mdfe infPAA,omitempty","TMDFeInfMDFeInfPAA",false]],"TMDFeInfMDFeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false]],"TMDFeInfMDFeEmit":[["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/mdfe IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/mdfe xNome","string",false],["XFant","http://www.portalfiscal.inf.br/mdfe xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/mdfe enderEmit","TEndeEmi",false]],"TMDFeInfMDFeIde":[["CUF","http://www.portalfiscal.inf.br/mdfe cUF","TCodUFIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","TAmb",false],["TpEmit","http://www.portalfiscal.inf.br/mdfe tpEmit","TEmit",false],["TpTransp","http://www.portalfiscal.inf.br/mdfe tpTransp,omitempty","TTransp",false],["Mod","http://www.portalfiscal.inf.br/mdfe mod","TModMD",false],["Serie","http://www.portalfiscal.inf.br/mdfe serie","TSerie",false],["NMDF","http://www.portalfiscal.inf.br/mdfe nMDF","TNF",false],["CMDF","http://www.portalfiscal.inf.br/mdfe cMDF","string",false],["CDV","http://www.portalfiscal.inf.br/mdfe cDV","string",false],["Modal","http://www.portalfiscal.inf.br/mdfe modal","TModalMD",false],["DhEmi","http://www.portalfiscal.inf.br/mdfe dhEmi","TDateTimeUTC",false],["TpEmis","http://www.portalfiscal.inf.br/mdfe tpEmis","string",false],["ProcEmi","http://www.portalfiscal.inf.br/mdfe procEmi","string",false],["VerProc","http://www.portalfiscal.inf.br/mdfe verProc","string",false],["UFIni","http://www.portalfiscal.inf.br/mdfe UFIni","TUF",false],["UFFim","http://www.portalfiscal.inf.br/mdfe UFFim","TUF",false],["InfMunCarrega","http://www.portalfiscal.inf.br/mdfe infMunCarrega,omitempty","TMDFeInfMDFeIdeInfMunCarrega",true],["InfPercurso","http://www.portalfiscal.inf.br/mdfe infPercurso,omitempty","TMDFeInfMDFeIdeInfPercurso",true],["DhIniViagem","http://www.portalfiscal.inf.br/mdfe dhIniViagem,omitempty","TDateTimeUTC",false],["IndCanalVerde","http://www.portalfiscal.inf.br/mdfe indCanalVerde,omitempty","string",false],["IndCarregaPosterior","http://www.portalfiscal.inf.br/mdfe indCarregaPosterior,omitempty","string",false]],"TMDFeInfMDFeIdeInfMunCarrega":[["CMunCarrega","http://www.portalfiscal.inf.br/mdfe cMunCarrega","TCodMunIBGE",false],["XMunCarrega","http://www.portalfiscal.inf.br/mdfe xMunCarrega","string",false]],"TMDFeInfMDFeIdeInfPercurso":[["UFPer","http://www.portalfiscal.inf.br/mdfe UFPer","TUF",false]],"TMDFeInfMDFeInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/mdfe infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/mdfe infCpl,omitempty","string",false]],"TMDFeInfMDFeInfDoc":[["InfMunDescarga","http://www.portalfiscal.inf.br/mdfe infMunDescarga,omitempty","TMDFeInfMDFeInfDocInfMunDescarga",true]],"TMDFeInfMDFeInfDocInfMunDescarga":[["CMunDescarga","http://www.portalfiscal.inf.br/mdfe cMunDescarga","TCodMunIBGE",false],["XMunDescarga","http://www.portalfiscal.inf.br/mdfe xMunDescarga","string",false],["InfCTe","http://www.portalfiscal.inf.br/mdfe infCTe,omitempty","TMDFeInfMDFeInfDocInfMunDescargaInfCTe",true],["InfNFe","http://www.portalfiscal.inf.br/mdfe infNFe,omitempty","TMDFeInfMDFeInfDocInfMunDescargaInfNFe",true],["InfMDFeTransp","http://www.portalfiscal.inf.br/mdfe infMDFeTransp,omitempty","TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTransp",true]],"TMDFeInfMDFeInfDocInfMunDescargaInfCTe":[["ChCTe","http://www.portalfiscal.inf.br/mdfe chCTe","TChCTe",false],["SegCodBarra","http://www.portalfiscal.inf.br/mdfe SegCodBarra,omitempty","TSegCodBarra",false],["IndReentrega","http://www.portalfiscal.inf.br/mdfe indReentrega,omitempty","string",false],["InfUnidTransp","http://www.portalfiscal.inf.br/mdfe infUnidTransp,omitempty","TUnidadeTransp",true],["Peri","http://www.portalfiscal.inf.br/mdfe peri,omitempty","TMDFeInfMDFeInfDocInfMunDescargaInfCTePeri",true],["InfEntregaParcial","http://www.portalfiscal.inf.br/mdfe infEntregaParcial,omitempty","TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfEntregaParcial",false],["IndPrestacaoParcial","http://www.portalfiscal.inf.br/mdfe indPrestacaoParcial,omitempty","string",false],["InfNFePrestParcial","http://www.portalfiscal.inf.br/mdfe infNFePrestParcial,omitempty","TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfNFePrestParcial",true]],"TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfEntregaParcial":[["QtdTotal","http://www.portalfiscal.inf.br/mdfe qtdTotal","TDec1104",false],["QtdParcial","http://www.portalfiscal.inf.br/mdfe qtdParcial","TDec1104",false]],"TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfNFePrestParcial":[["ChNFe","http://www.portalfiscal.inf.br/mdfe chNFe","TChCTe",false]],"TMDFeInfMDFeInfDocInfMunDescargaInfCTePeri":[["NONU","http://www.portalfiscal.inf.br/mdfe nONU","string",false],["XNomeAE","http://www.portalfiscal.inf.br/mdfe xNomeAE,omitempty","string",false],["XClaRisco","http://www.portalfiscal.inf.br/mdfe xClaRisco,omitempty","string",false],["GrEmb","http://www.portalfiscal.inf.br/mdfe grEmb,omitempty","string",false],["QTotProd","http://www.portalfiscal.inf.br/mdfe qTotProd","string",false],["QVolTipo","http://www.portalfiscal.inf.br/mdfe qVolTipo,omitempty","string",false]],"TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTransp":[["ChMDFe","http://www.portalfiscal.inf.br/mdfe chMDFe","TChNFe",false],["IndReentrega","http://www.portalfiscal.inf.br/mdfe indReentrega,omitempty","string",false],["InfUnidTransp","http://www.portalfiscal.inf.br/mdfe infUnidTransp,omitempty","TUnidadeTransp",true],["Peri","http://www.portalfiscal.inf.br/mdfe peri,omitempty","TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTranspPeri",true]],"TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTranspPeri":[["NONU","http://www.portalfiscal.inf.br/mdfe nONU","string",false],["XNomeAE","http://www.portalfiscal.inf.br/mdfe xNomeAE,omitempty","string",false],["XClaRisco","http://www.portalfiscal.inf.br/mdfe xClaRisco,omitempty","string",false],["GrEmb","http://www.portalfiscal.inf.br/mdfe grEmb,omitempty","string",false],["QTotProd","http://www.portalfiscal.inf.br/mdfe qTotProd","string",false],["QVolTipo","http://www.portalfiscal.inf.br/mdfe qVolTipo,omitempty","string",false]],"TMDFeInfMDFeInfDocInfMunDescargaInfNFe":[["ChNFe","http://www.portalfiscal.inf.br/mdfe chNFe","TChNFe",false],["SegCodBarra","http://www.portalfiscal.inf.br/mdfe SegCodBarra,omitempty","TSegCodBarra",false],["IndReentrega","http://www.portalfiscal.inf.br/mdfe indReentrega,omitempty","string",false],["InfUnidTransp","http://www.portalfiscal.inf.br/mdfe infUnidTransp,omitempty","TUnidadeTransp",true],["Peri","http://www.portalfiscal.inf.br/mdfe peri,omitempty","TMDFeInfMDFeInfDocInfMunDescargaInfNFePeri",true]],"TMDFeInfMDFeInfDocInfMunDescargaInfNFePeri":[["NONU","http://www.portalfiscal.inf.br/mdfe nONU","string",false],["XNomeAE","http://www.portalfiscal.inf.br/mdfe xNomeAE,omitempty","string",false],["XClaRisco","http://www.portalfiscal.inf.br/mdfe xClaRisco,omitempty","string",false],["GrEmb","http://www.portalfiscal.inf.br/mdfe grEmb,omitempty","string",false],["QTotProd","http://www.portalfiscal.inf.br/mdfe qTotProd","string",false],["QVolTipo","http://www.portalfiscal.inf.br/mdfe qVolTipo,omitempty","string",false]],"TMDFeInfMDFeInfModal":[["VersaoModal","versaoModal,attr","string",false],["Any",",any","RawElement",true]],"TMDFeInfMDFeInfPAA":[["CNPJPAA","http://www.portalfiscal.inf.br/mdfe CNPJPAA","TCNPJ",false],["PAASignature","http://www.portalfiscal.inf.br/mdfe PAASignature","TMDFeInfMDFeInfPAAPAASignature",false]],"TMDFeInfMDFeInfPAAPAASignature":[["SignatureValue","http://www.portalfiscal.inf.br/mdfe SignatureValue","Base64Binary",false],["RSAKeyValue","http://www.portalfiscal.inf.br/mdfe RSAKeyValue","TRSAKeyValueType",false]],"TMDFeInfMDFeInfSolicNFF":[["XSolic","http://www.portalfiscal.inf.br/mdfe xSolic","string",false]],"TMDFeInfMDFeLacres":[["NLacre","http://www.portalfiscal.inf.br/mdfe nLacre","string",false]],"TMDFeInfMDFeProdPred":[["TpCarga","http://www.portalfiscal.inf.br/mdfe tpCarga","string",false],["XProd","http://www.portalfiscal.inf.br/mdfe xProd","string",false],["CEAN","http://www.portalfiscal.inf.br/mdfe cEAN,omitempty","string",false],["NCM","http://www.portalfiscal.inf.br/mdfe NCM,omitempty","string",false],["InfLotacao","http://www.portalfiscal.inf.br/mdfe infLotacao,omitempty","TMDFeInfMDFeProdPredInfLotacao",false]],"TMDFeInfMDFeProdPredInfLotacao":[["InfLocalCarrega","http://www.portalfiscal.inf.br/mdfe infLocalCarrega","TMDFeInfMDFeProdPredInfLotacaoInfLocalCarrega",false],["InfLocalDescarrega","http://www.portalfiscal.inf.br/mdfe infLocalDescarrega","TMDFeInfMDFeProdPredInfLotacaoInfLocalDescarrega",false]],"TMDFeInfMDFeProdPredInfLotacaoInfLocalCarrega":[["CEP","http://www.portalfiscal.inf.br/mdfe CEP,omitempty","string",false],["Latitude","http://www.portalfiscal.inf.br/mdfe latitude,omitempty","TLatitude",false],["Longitude","http://www.portalfiscal.inf.br/mdfe longitude,omitempty","TLongitude",false]],"TMDFeInfMDFeProdPredInfLotacaoInfLocalDescarrega":[["CEP","http://www.portalfiscal.inf.br/mdfe CEP,omitempty","string",false],["Latitude","http://www.portalfiscal.inf.br/mdfe latitude,omitempty","TLatitude",false],["Longitude","http://www.portalfiscal.inf.br/mdfe longitude,omitempty","TLongitude",false]],"TMDFeInfMDFeSeg":[["InfResp","http://www.portalfiscal.inf.br/mdfe infResp","TMDFeInfMDFeSegInfResp",false],["InfSeg","http://www.portalfiscal.inf.br/mdfe infSeg,omitempty","TMDFeInfMDFeSegInfSeg",false],["NApol","http://www.portalfiscal.inf.br/mdfe nApol,omitempty","string",false],["NAver","http://www.portalfiscal.inf.br/mdfe nAver,omitempty","string",true]],"TMDFeInfMDFeSegInfResp":[["RespSeg","http://www.portalfiscal.inf.br/mdfe respSeg","string",false],["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false]],"TMDFeInfMDFeSegInfSeg":[["XSeg","http://www.portalfiscal.inf.br/mdfe xSeg","string",false],["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ","TCNPJOpc",false]],"TMDFeInfMDFeSupl":[["QRCodMDFe","http://www.portalfiscal.inf.br/mdfe qrCodMDFe","string",false]],"TMDFeInfMDFeTot":[["QCTe","http://www.portalfiscal.inf.br/mdfe qCTe,omitempty","string",false],["QNFe","http://www.portalfiscal.inf.br/mdfe qNFe,omitempty","string",false],["QMDFe","http://www.portalfiscal.inf.br/mdfe qMDFe,omitempty","string",false],["VCarga","http://www.portalfiscal.inf.br/mdfe vCarga","TDec1302",false],["CUnid","http://www.portalfiscal.inf.br/mdfe cUnid","string",false],["QCarga","http://www.portalfiscal.inf.br/mdfe qCarga","TDec1104",false]],"TNFeNF":[["InfNFe","http://www.portalfiscal.inf.br/mdfe infNFe,omitempty","TNFeNFInfNFe",false],["InfNF","http://www.portalfiscal.inf.br/mdfe infNF,omitempty","TNFeNFInfNF",false]],"TNFeNFInfNF":[["Emi","http://www.portalfiscal.inf.br/mdfe emi","TNFeNFInfNFEmi",false],["Dest","http://www.portalfiscal.inf.br/mdfe dest","TNFeNFInfNFDest",false],["Serie","http://www.portalfiscal.inf.br/mdfe serie","string",false],["NNF","http://www.portalfiscal.inf.br/mdfe nNF","string",false],["DEmi","http://www.portalfiscal.inf.br/mdfe dEmi","TData",false],["VNF","http://www.portalfiscal.inf.br/mdfe vNF","TDec1302",false],["PIN","http://www.portalfiscal.inf.br/mdfe PIN,omitempty","TPIN",false]],"TNFeNFInfNFDest":[["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/mdfe xNome","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF","TUF",false]],"TNFeNFInfNFEmi":[["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ","TCNPJ",false],["XNome","http://www.portalfiscal.inf.br/mdfe xNome","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF","TUF",false]],"TNFeNFInfNFe":[["ChNFe","http://www.portalfiscal.inf.br/mdfe chNFe","TChNFe",false],["PIN","http://www.portalfiscal.inf.br/mdfe PIN,omitempty","TPIN",false]],"TProtMDFe":[["Versao","versao,attr","TVerMDe",false],["InfProt","http://www.portalfiscal.inf.br/mdfe infProt","TProtMDFeInfProt",false],["InfFisco","http://www.portalfiscal.inf.br/mdfe infFisco,omitempty","TProtMDFeInfFisco",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtMDFeInfFisco":[["CMsg","http://www.portalfiscal.inf.br/mdfe cMsg","string",false],["XMsg","http://www.portalfiscal.inf.br/mdfe xMsg","TMotivo",false]],"TProtMDFeInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/mdfe verAplic","TVerAplic",false],["ChMDFe","http://www.portalfiscal.inf.br/mdfe chMDFe","TChMDFe",false],["DhRecbto","http://www.portalfiscal.inf.br/mdfe dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/mdfe nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/mdfe digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/mdfe cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/mdfe xMotivo","TMotivo",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/mdfe Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/mdfe Exponent","Base64Binary",false]],"TRespTec":[["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ","TCNPJ",false],["XContato","http://www.portalfiscal.inf.br/mdfe xContato","string",false],["Email","http://www.portalfiscal.inf.br/mdfe email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/mdfe fone","string",false],["IDCSRT","http://www.portalfiscal.inf.br/mdfe idCSRT,omitempty","string",false],["HashCSRT","http://www.portalfiscal.inf.br/mdfe hashCSRT,omitempty","string",false]],"TRetEnviMDFe":[["Versao","versao,attr","TVerMDe",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","RawElement",false],["CUF","http://www.portalfiscal.inf.br/mdfe cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/mdfe verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/mdfe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/mdfe xMotivo","TMotivo",false],["InfRec","http://www.portalfiscal.inf.br/mdfe infRec,omitempty","TRetEnviMDFeInfRec",false]],"TRetEnviMDFeInfRec":[["NRec","http://www.portalfiscal.inf.br/mdfe nRec","TRec",false],["DhRecbto","http://www.portalfiscal.inf.br/mdfe dhRecbto","DateTime",false],["TMed","http://www.portalfiscal.inf.br/mdfe tMed","string",false]],"TRetMDFe":[["Versao","versao,attr","TVerMDe",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","RawElement",false],["CUF","http://www.portalfiscal.inf.br/mdfe cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/mdfe verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/mdfe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/mdfe xMotivo","TMotivo",false],["ProtMDFe","http://www.portalfiscal.inf.br/mdfe protMDFe,omitempty","TProtMDFe",false]],"TUnidCarga":[["TpUnidCarga","http://www.portalfiscal.inf.br/mdfe tpUnidCarga","TtipoUnidCarga",false],["IDUnidCarga","http://www.portalfiscal.inf.br/mdfe idUnidCarga","TContainer",false],["LacUnidCarga","http://www.portalfiscal.inf.br/mdfe lacUnidCarga,omitempty","TUnidCargaLacUnidCarga",true],["QtdRat","http://www.portalfiscal.inf.br/mdfe qtdRat,omitempty","string",false]],"TUnidCargaLacUnidCarga":[["NLacre","http://www.portalfiscal.inf.br/mdfe nLacre","string",false]],"TUnidadeTransp":[["TpUnidTransp","http://www.portalfiscal.inf.br/mdfe tpUnidTransp","TtipoUnidTransp",false],["IDUnidTransp","http://www.portalfiscal.inf.br/mdfe idUnidTransp","TContainer",false],["LacUnidTransp","http://www.portalfiscal.inf.br/mdfe lacUnidTransp,omitempty","TUnidadeTranspLacUnidTransp",true],["InfUnidCarga","http://www.portalfiscal.inf.br/mdfe infUnidCarga,omitempty","TUnidCarga",true],["QtdRat","http://www.portalfiscal.inf.br/mdfe qtdRat,omitempty","TDec03020303",false]],"TUnidadeTranspLacUnidTransp":[["NLacre","http://www.portalfiscal.inf.br/mdfe nLacre","string",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]}"##;
