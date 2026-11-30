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
pub type TCIOT = std::string::String;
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
pub struct RodoContentInfANTTInfCIOT {
    pub CIOT: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
}
impl crate::XmlValue for RodoContentInfANTTInfCIOT {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CIOT: crate::XmlValue::read_value(&_value["CIOT"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CIOT".to_owned(), crate::XmlValue::write_value(&self.CIOT));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct RodoContentInfANTTValePedDisp {
    pub CNPJForn: std::string::String,
    pub CNPJPg: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub CPFPg: std::option::Option<std::boxed::Box<TCPF>>,
    pub NCompra: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VValePed: TDec1302,
    pub TpValePed: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for RodoContentInfANTTValePedDisp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJForn: crate::XmlValue::read_value(&_value["CNPJForn"])?,
            CNPJPg: crate::XmlValue::read_value(&_value["CNPJPg"])?,
            CPFPg: crate::XmlValue::read_value(&_value["CPFPg"])?,
            NCompra: crate::XmlValue::read_value(&_value["NCompra"])?,
            VValePed: crate::XmlValue::read_value(&_value["VValePed"])?,
            TpValePed: crate::XmlValue::read_value(&_value["TpValePed"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJForn".to_owned(), crate::XmlValue::write_value(&self.CNPJForn));
        fields.insert("CNPJPg".to_owned(), crate::XmlValue::write_value(&self.CNPJPg));
        fields.insert("CPFPg".to_owned(), crate::XmlValue::write_value(&self.CPFPg));
        fields.insert("NCompra".to_owned(), crate::XmlValue::write_value(&self.NCompra));
        fields.insert("VValePed".to_owned(), crate::XmlValue::write_value(&self.VValePed));
        fields.insert("TpValePed".to_owned(), crate::XmlValue::write_value(&self.TpValePed));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct RodoContentInfANTTValePed {
    pub Disp: std::vec::Vec<RodoContentInfANTTValePedDisp>,
    pub CategCombVeic: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for RodoContentInfANTTValePed {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Disp: crate::XmlValue::read_value(&_value["Disp"])?,
            CategCombVeic: crate::XmlValue::read_value(&_value["CategCombVeic"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Disp".to_owned(), crate::XmlValue::write_value(&self.Disp));
        fields.insert("CategCombVeic".to_owned(), crate::XmlValue::write_value(&self.CategCombVeic));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct RodoContentInfANTTInfContratanteInfContrato {
    pub NroContrato: std::string::String,
    pub VContratoGlobal: TDec1302Opc,
}
impl crate::XmlValue for RodoContentInfANTTInfContratanteInfContrato {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NroContrato: crate::XmlValue::read_value(&_value["NroContrato"])?,
            VContratoGlobal: crate::XmlValue::read_value(&_value["VContratoGlobal"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NroContrato".to_owned(), crate::XmlValue::write_value(&self.NroContrato));
        fields.insert("VContratoGlobal".to_owned(), crate::XmlValue::write_value(&self.VContratoGlobal));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct RodoContentInfANTTInfContratante {
    pub XNome: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub IDEstrangeiro: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfContrato: std::option::Option<std::boxed::Box<RodoContentInfANTTInfContratanteInfContrato>>,
}
impl crate::XmlValue for RodoContentInfANTTInfContratante {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            IDEstrangeiro: crate::XmlValue::read_value(&_value["IDEstrangeiro"])?,
            InfContrato: crate::XmlValue::read_value(&_value["InfContrato"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("IDEstrangeiro".to_owned(), crate::XmlValue::write_value(&self.IDEstrangeiro));
        fields.insert("InfContrato".to_owned(), crate::XmlValue::write_value(&self.InfContrato));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct RodoContentInfANTTInfPagComp {
    pub TpComp: std::string::String,
    pub VComp: TDec1302,
    pub XComp: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for RodoContentInfANTTInfPagComp {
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
pub struct RodoContentInfANTTInfPagInfPrazo {
    pub NParcela: std::string::String,
    pub DVenc: TData,
    pub VParcela: TDec1302Opc,
}
impl crate::XmlValue for RodoContentInfANTTInfPagInfPrazo {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NParcela: crate::XmlValue::read_value(&_value["NParcela"])?,
            DVenc: crate::XmlValue::read_value(&_value["DVenc"])?,
            VParcela: crate::XmlValue::read_value(&_value["VParcela"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NParcela".to_owned(), crate::XmlValue::write_value(&self.NParcela));
        fields.insert("DVenc".to_owned(), crate::XmlValue::write_value(&self.DVenc));
        fields.insert("VParcela".to_owned(), crate::XmlValue::write_value(&self.VParcela));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct RodoContentInfANTTInfPagInfBanc {
    pub CodBanco: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CodAgencia: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CNPJIPEF: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub PIX: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for RodoContentInfANTTInfPagInfBanc {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CodBanco: crate::XmlValue::read_value(&_value["CodBanco"])?,
            CodAgencia: crate::XmlValue::read_value(&_value["CodAgencia"])?,
            CNPJIPEF: crate::XmlValue::read_value(&_value["CNPJIPEF"])?,
            PIX: crate::XmlValue::read_value(&_value["PIX"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CodBanco".to_owned(), crate::XmlValue::write_value(&self.CodBanco));
        fields.insert("CodAgencia".to_owned(), crate::XmlValue::write_value(&self.CodAgencia));
        fields.insert("CNPJIPEF".to_owned(), crate::XmlValue::write_value(&self.CNPJIPEF));
        fields.insert("PIX".to_owned(), crate::XmlValue::write_value(&self.PIX));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct RodoContentInfANTTInfPag {
    pub XNome: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub IDEstrangeiro: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Comp: std::vec::Vec<RodoContentInfANTTInfPagComp>,
    pub VContrato: TDec1302,
    pub IndAltoDesemp: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IndPag: std::string::String,
    pub VAdiant: std::option::Option<std::boxed::Box<TDec1302>>,
    pub IndAntecipaAdiant: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfPrazo: std::vec::Vec<RodoContentInfANTTInfPagInfPrazo>,
    pub TpAntecip: std::option::Option<std::boxed::Box<std::string::String>>,
    pub InfBanc: RodoContentInfANTTInfPagInfBanc,
}
impl crate::XmlValue for RodoContentInfANTTInfPag {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            IDEstrangeiro: crate::XmlValue::read_value(&_value["IDEstrangeiro"])?,
            Comp: crate::XmlValue::read_value(&_value["Comp"])?,
            VContrato: crate::XmlValue::read_value(&_value["VContrato"])?,
            IndAltoDesemp: crate::XmlValue::read_value(&_value["IndAltoDesemp"])?,
            IndPag: crate::XmlValue::read_value(&_value["IndPag"])?,
            VAdiant: crate::XmlValue::read_value(&_value["VAdiant"])?,
            IndAntecipaAdiant: crate::XmlValue::read_value(&_value["IndAntecipaAdiant"])?,
            InfPrazo: crate::XmlValue::read_value(&_value["InfPrazo"])?,
            TpAntecip: crate::XmlValue::read_value(&_value["TpAntecip"])?,
            InfBanc: crate::XmlValue::read_value(&_value["InfBanc"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("IDEstrangeiro".to_owned(), crate::XmlValue::write_value(&self.IDEstrangeiro));
        fields.insert("Comp".to_owned(), crate::XmlValue::write_value(&self.Comp));
        fields.insert("VContrato".to_owned(), crate::XmlValue::write_value(&self.VContrato));
        fields.insert("IndAltoDesemp".to_owned(), crate::XmlValue::write_value(&self.IndAltoDesemp));
        fields.insert("IndPag".to_owned(), crate::XmlValue::write_value(&self.IndPag));
        fields.insert("VAdiant".to_owned(), crate::XmlValue::write_value(&self.VAdiant));
        fields.insert("IndAntecipaAdiant".to_owned(), crate::XmlValue::write_value(&self.IndAntecipaAdiant));
        fields.insert("InfPrazo".to_owned(), crate::XmlValue::write_value(&self.InfPrazo));
        fields.insert("TpAntecip".to_owned(), crate::XmlValue::write_value(&self.TpAntecip));
        fields.insert("InfBanc".to_owned(), crate::XmlValue::write_value(&self.InfBanc));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct RodoContentInfANTT {
    pub RNTRC: std::option::Option<std::boxed::Box<TRNTRC>>,
    pub InfCIOT: std::vec::Vec<RodoContentInfANTTInfCIOT>,
    pub ValePed: std::option::Option<std::boxed::Box<RodoContentInfANTTValePed>>,
    pub InfContratante: std::vec::Vec<RodoContentInfANTTInfContratante>,
    pub InfPag: std::vec::Vec<RodoContentInfANTTInfPag>,
}
impl crate::XmlValue for RodoContentInfANTT {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            RNTRC: crate::XmlValue::read_value(&_value["RNTRC"])?,
            InfCIOT: crate::XmlValue::read_value(&_value["InfCIOT"])?,
            ValePed: crate::XmlValue::read_value(&_value["ValePed"])?,
            InfContratante: crate::XmlValue::read_value(&_value["InfContratante"])?,
            InfPag: crate::XmlValue::read_value(&_value["InfPag"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("RNTRC".to_owned(), crate::XmlValue::write_value(&self.RNTRC));
        fields.insert("InfCIOT".to_owned(), crate::XmlValue::write_value(&self.InfCIOT));
        fields.insert("ValePed".to_owned(), crate::XmlValue::write_value(&self.ValePed));
        fields.insert("InfContratante".to_owned(), crate::XmlValue::write_value(&self.InfContratante));
        fields.insert("InfPag".to_owned(), crate::XmlValue::write_value(&self.InfPag));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct RodoContentVeicTracaoProp {
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub RNTRC: TRNTRC,
    pub XNome: std::string::String,
    pub IE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub UF: std::option::Option<std::boxed::Box<TUF>>,
    pub TpProp: std::string::String,
}
impl crate::XmlValue for RodoContentVeicTracaoProp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            RNTRC: crate::XmlValue::read_value(&_value["RNTRC"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
            TpProp: crate::XmlValue::read_value(&_value["TpProp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("RNTRC".to_owned(), crate::XmlValue::write_value(&self.RNTRC));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("UF".to_owned(), crate::XmlValue::write_value(&self.UF));
        fields.insert("TpProp".to_owned(), crate::XmlValue::write_value(&self.TpProp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct RodoContentVeicTracaoCondutor {
    pub XNome: std::string::String,
    pub CPF: TCPF,
}
impl crate::XmlValue for RodoContentVeicTracaoCondutor {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct RodoContentVeicTracao {
    pub CInt: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Placa: std::string::String,
    pub RENAVAM: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Tara: std::string::String,
    pub CapKG: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CapM3: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Prop: std::option::Option<std::boxed::Box<RodoContentVeicTracaoProp>>,
    pub Condutor: std::vec::Vec<RodoContentVeicTracaoCondutor>,
    pub TpRod: std::string::String,
    pub TpCar: std::string::String,
    pub UF: std::option::Option<std::boxed::Box<TUF>>,
}
impl crate::XmlValue for RodoContentVeicTracao {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CInt: crate::XmlValue::read_value(&_value["CInt"])?,
            Placa: crate::XmlValue::read_value(&_value["Placa"])?,
            RENAVAM: crate::XmlValue::read_value(&_value["RENAVAM"])?,
            Tara: crate::XmlValue::read_value(&_value["Tara"])?,
            CapKG: crate::XmlValue::read_value(&_value["CapKG"])?,
            CapM3: crate::XmlValue::read_value(&_value["CapM3"])?,
            Prop: crate::XmlValue::read_value(&_value["Prop"])?,
            Condutor: crate::XmlValue::read_value(&_value["Condutor"])?,
            TpRod: crate::XmlValue::read_value(&_value["TpRod"])?,
            TpCar: crate::XmlValue::read_value(&_value["TpCar"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CInt".to_owned(), crate::XmlValue::write_value(&self.CInt));
        fields.insert("Placa".to_owned(), crate::XmlValue::write_value(&self.Placa));
        fields.insert("RENAVAM".to_owned(), crate::XmlValue::write_value(&self.RENAVAM));
        fields.insert("Tara".to_owned(), crate::XmlValue::write_value(&self.Tara));
        fields.insert("CapKG".to_owned(), crate::XmlValue::write_value(&self.CapKG));
        fields.insert("CapM3".to_owned(), crate::XmlValue::write_value(&self.CapM3));
        fields.insert("Prop".to_owned(), crate::XmlValue::write_value(&self.Prop));
        fields.insert("Condutor".to_owned(), crate::XmlValue::write_value(&self.Condutor));
        fields.insert("TpRod".to_owned(), crate::XmlValue::write_value(&self.TpRod));
        fields.insert("TpCar".to_owned(), crate::XmlValue::write_value(&self.TpCar));
        fields.insert("UF".to_owned(), crate::XmlValue::write_value(&self.UF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct RodoContentVeicReboqueProp {
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJOpc>>,
    pub RNTRC: TRNTRC,
    pub XNome: std::string::String,
    pub IE: std::option::Option<std::boxed::Box<std::string::String>>,
    pub UF: std::option::Option<std::boxed::Box<TUF>>,
    pub TpProp: std::string::String,
}
impl crate::XmlValue for RodoContentVeicReboqueProp {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            RNTRC: crate::XmlValue::read_value(&_value["RNTRC"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            IE: crate::XmlValue::read_value(&_value["IE"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
            TpProp: crate::XmlValue::read_value(&_value["TpProp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("RNTRC".to_owned(), crate::XmlValue::write_value(&self.RNTRC));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("IE".to_owned(), crate::XmlValue::write_value(&self.IE));
        fields.insert("UF".to_owned(), crate::XmlValue::write_value(&self.UF));
        fields.insert("TpProp".to_owned(), crate::XmlValue::write_value(&self.TpProp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct RodoContentVeicReboque {
    pub CInt: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Placa: std::string::String,
    pub RENAVAM: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Tara: std::string::String,
    pub CapKG: std::string::String,
    pub CapM3: std::option::Option<std::boxed::Box<std::string::String>>,
    pub Prop: std::option::Option<std::boxed::Box<RodoContentVeicReboqueProp>>,
    pub TpCar: std::string::String,
    pub UF: std::option::Option<std::boxed::Box<TUF>>,
}
impl crate::XmlValue for RodoContentVeicReboque {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CInt: crate::XmlValue::read_value(&_value["CInt"])?,
            Placa: crate::XmlValue::read_value(&_value["Placa"])?,
            RENAVAM: crate::XmlValue::read_value(&_value["RENAVAM"])?,
            Tara: crate::XmlValue::read_value(&_value["Tara"])?,
            CapKG: crate::XmlValue::read_value(&_value["CapKG"])?,
            CapM3: crate::XmlValue::read_value(&_value["CapM3"])?,
            Prop: crate::XmlValue::read_value(&_value["Prop"])?,
            TpCar: crate::XmlValue::read_value(&_value["TpCar"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CInt".to_owned(), crate::XmlValue::write_value(&self.CInt));
        fields.insert("Placa".to_owned(), crate::XmlValue::write_value(&self.Placa));
        fields.insert("RENAVAM".to_owned(), crate::XmlValue::write_value(&self.RENAVAM));
        fields.insert("Tara".to_owned(), crate::XmlValue::write_value(&self.Tara));
        fields.insert("CapKG".to_owned(), crate::XmlValue::write_value(&self.CapKG));
        fields.insert("CapM3".to_owned(), crate::XmlValue::write_value(&self.CapM3));
        fields.insert("Prop".to_owned(), crate::XmlValue::write_value(&self.Prop));
        fields.insert("TpCar".to_owned(), crate::XmlValue::write_value(&self.TpCar));
        fields.insert("UF".to_owned(), crate::XmlValue::write_value(&self.UF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct RodoContentLacRodo {
    pub NLacre: std::string::String,
}
impl crate::XmlValue for RodoContentLacRodo {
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
pub struct RodoContent {
    pub InfANTT: std::option::Option<std::boxed::Box<RodoContentInfANTT>>,
    pub VeicTracao: RodoContentVeicTracao,
    pub VeicReboque: std::vec::Vec<RodoContentVeicReboque>,
    pub CodAgPorto: std::option::Option<std::boxed::Box<std::string::String>>,
    pub LacRodo: std::vec::Vec<RodoContentLacRodo>,
}
impl crate::XmlValue for RodoContent {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfANTT: crate::XmlValue::read_value(&_value["InfANTT"])?,
            VeicTracao: crate::XmlValue::read_value(&_value["VeicTracao"])?,
            VeicReboque: crate::XmlValue::read_value(&_value["VeicReboque"])?,
            CodAgPorto: crate::XmlValue::read_value(&_value["CodAgPorto"])?,
            LacRodo: crate::XmlValue::read_value(&_value["LacRodo"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfANTT".to_owned(), crate::XmlValue::write_value(&self.InfANTT));
        fields.insert("VeicTracao".to_owned(), crate::XmlValue::write_value(&self.VeicTracao));
        fields.insert("VeicReboque".to_owned(), crate::XmlValue::write_value(&self.VeicReboque));
        fields.insert("CodAgPorto".to_owned(), crate::XmlValue::write_value(&self.CodAgPorto));
        fields.insert("LacRodo".to_owned(), crate::XmlValue::write_value(&self.LacRodo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct Rodo {
    pub XMLName: std::string::String,
    pub Content: RodoContent,
}
impl crate::XmlValue for Rodo {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"Rodo":[["XMLName","http://www.portalfiscal.inf.br/mdfe rodo","string",false],["Content","","RodoContent",false]],"RodoContent":[["InfANTT","http://www.portalfiscal.inf.br/mdfe infANTT,omitempty","RodoContentInfANTT",false],["VeicTracao","http://www.portalfiscal.inf.br/mdfe veicTracao","RodoContentVeicTracao",false],["VeicReboque","http://www.portalfiscal.inf.br/mdfe veicReboque,omitempty","RodoContentVeicReboque",true],["CodAgPorto","http://www.portalfiscal.inf.br/mdfe codAgPorto,omitempty","string",false],["LacRodo","http://www.portalfiscal.inf.br/mdfe lacRodo,omitempty","RodoContentLacRodo",true]],"RodoContentInfANTT":[["RNTRC","http://www.portalfiscal.inf.br/mdfe RNTRC,omitempty","TRNTRC",false],["InfCIOT","http://www.portalfiscal.inf.br/mdfe infCIOT,omitempty","RodoContentInfANTTInfCIOT",true],["ValePed","http://www.portalfiscal.inf.br/mdfe valePed,omitempty","RodoContentInfANTTValePed",false],["InfContratante","http://www.portalfiscal.inf.br/mdfe infContratante,omitempty","RodoContentInfANTTInfContratante",true],["InfPag","http://www.portalfiscal.inf.br/mdfe infPag,omitempty","RodoContentInfANTTInfPag",true]],"RodoContentInfANTTInfCIOT":[["CIOT","http://www.portalfiscal.inf.br/mdfe CIOT,omitempty","string",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false],["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJOpc",false]],"RodoContentInfANTTInfContratante":[["XNome","http://www.portalfiscal.inf.br/mdfe xNome,omitempty","string",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false],["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJ",false],["IDEstrangeiro","http://www.portalfiscal.inf.br/mdfe idEstrangeiro,omitempty","string",false],["InfContrato","http://www.portalfiscal.inf.br/mdfe infContrato,omitempty","RodoContentInfANTTInfContratanteInfContrato",false]],"RodoContentInfANTTInfContratanteInfContrato":[["NroContrato","http://www.portalfiscal.inf.br/mdfe NroContrato","string",false],["VContratoGlobal","http://www.portalfiscal.inf.br/mdfe vContratoGlobal","TDec1302Opc",false]],"RodoContentInfANTTInfPag":[["XNome","http://www.portalfiscal.inf.br/mdfe xNome,omitempty","string",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false],["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJOpc",false],["IDEstrangeiro","http://www.portalfiscal.inf.br/mdfe idEstrangeiro,omitempty","string",false],["Comp","http://www.portalfiscal.inf.br/mdfe Comp,omitempty","RodoContentInfANTTInfPagComp",true],["VContrato","http://www.portalfiscal.inf.br/mdfe vContrato","TDec1302",false],["IndAltoDesemp","http://www.portalfiscal.inf.br/mdfe indAltoDesemp,omitempty","string",false],["IndPag","http://www.portalfiscal.inf.br/mdfe indPag","string",false],["VAdiant","http://www.portalfiscal.inf.br/mdfe vAdiant,omitempty","TDec1302",false],["IndAntecipaAdiant","http://www.portalfiscal.inf.br/mdfe indAntecipaAdiant,omitempty","string",false],["InfPrazo","http://www.portalfiscal.inf.br/mdfe infPrazo,omitempty","RodoContentInfANTTInfPagInfPrazo",true],["TpAntecip","http://www.portalfiscal.inf.br/mdfe tpAntecip,omitempty","string",false],["InfBanc","http://www.portalfiscal.inf.br/mdfe infBanc","RodoContentInfANTTInfPagInfBanc",false]],"RodoContentInfANTTInfPagComp":[["TpComp","http://www.portalfiscal.inf.br/mdfe tpComp","string",false],["VComp","http://www.portalfiscal.inf.br/mdfe vComp","TDec1302",false],["XComp","http://www.portalfiscal.inf.br/mdfe xComp,omitempty","string",false]],"RodoContentInfANTTInfPagInfBanc":[["CodBanco","http://www.portalfiscal.inf.br/mdfe codBanco,omitempty","string",false],["CodAgencia","http://www.portalfiscal.inf.br/mdfe codAgencia,omitempty","string",false],["CNPJIPEF","http://www.portalfiscal.inf.br/mdfe CNPJIPEF,omitempty","TCNPJOpc",false],["PIX","http://www.portalfiscal.inf.br/mdfe PIX,omitempty","string",false]],"RodoContentInfANTTInfPagInfPrazo":[["NParcela","http://www.portalfiscal.inf.br/mdfe nParcela","string",false],["DVenc","http://www.portalfiscal.inf.br/mdfe dVenc","TData",false],["VParcela","http://www.portalfiscal.inf.br/mdfe vParcela","TDec1302Opc",false]],"RodoContentInfANTTValePed":[["Disp","http://www.portalfiscal.inf.br/mdfe disp,omitempty","RodoContentInfANTTValePedDisp",true],["CategCombVeic","http://www.portalfiscal.inf.br/mdfe categCombVeic,omitempty","string",false]],"RodoContentInfANTTValePedDisp":[["CNPJForn","http://www.portalfiscal.inf.br/mdfe CNPJForn","string",false],["CNPJPg","http://www.portalfiscal.inf.br/mdfe CNPJPg,omitempty","TCNPJOpc",false],["CPFPg","http://www.portalfiscal.inf.br/mdfe CPFPg,omitempty","TCPF",false],["NCompra","http://www.portalfiscal.inf.br/mdfe nCompra,omitempty","string",false],["VValePed","http://www.portalfiscal.inf.br/mdfe vValePed","TDec1302",false],["TpValePed","http://www.portalfiscal.inf.br/mdfe tpValePed,omitempty","string",false]],"RodoContentLacRodo":[["NLacre","http://www.portalfiscal.inf.br/mdfe nLacre","string",false]],"RodoContentVeicReboque":[["CInt","http://www.portalfiscal.inf.br/mdfe cInt,omitempty","string",false],["Placa","http://www.portalfiscal.inf.br/mdfe placa","string",false],["RENAVAM","http://www.portalfiscal.inf.br/mdfe RENAVAM,omitempty","string",false],["Tara","http://www.portalfiscal.inf.br/mdfe tara","string",false],["CapKG","http://www.portalfiscal.inf.br/mdfe capKG","string",false],["CapM3","http://www.portalfiscal.inf.br/mdfe capM3,omitempty","string",false],["Prop","http://www.portalfiscal.inf.br/mdfe prop,omitempty","RodoContentVeicReboqueProp",false],["TpCar","http://www.portalfiscal.inf.br/mdfe tpCar","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF,omitempty","TUF",false]],"RodoContentVeicReboqueProp":[["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false],["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJOpc",false],["RNTRC","http://www.portalfiscal.inf.br/mdfe RNTRC","TRNTRC",false],["XNome","http://www.portalfiscal.inf.br/mdfe xNome","string",false],["IE","http://www.portalfiscal.inf.br/mdfe IE,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF,omitempty","TUF",false],["TpProp","http://www.portalfiscal.inf.br/mdfe tpProp","string",false]],"RodoContentVeicTracao":[["CInt","http://www.portalfiscal.inf.br/mdfe cInt,omitempty","string",false],["Placa","http://www.portalfiscal.inf.br/mdfe placa","string",false],["RENAVAM","http://www.portalfiscal.inf.br/mdfe RENAVAM,omitempty","string",false],["Tara","http://www.portalfiscal.inf.br/mdfe tara","string",false],["CapKG","http://www.portalfiscal.inf.br/mdfe capKG,omitempty","string",false],["CapM3","http://www.portalfiscal.inf.br/mdfe capM3,omitempty","string",false],["Prop","http://www.portalfiscal.inf.br/mdfe prop,omitempty","RodoContentVeicTracaoProp",false],["Condutor","http://www.portalfiscal.inf.br/mdfe condutor,omitempty","RodoContentVeicTracaoCondutor",true],["TpRod","http://www.portalfiscal.inf.br/mdfe tpRod","string",false],["TpCar","http://www.portalfiscal.inf.br/mdfe tpCar","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF,omitempty","TUF",false]],"RodoContentVeicTracaoCondutor":[["XNome","http://www.portalfiscal.inf.br/mdfe xNome","string",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF","TCPF",false]],"RodoContentVeicTracaoProp":[["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false],["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJOpc",false],["RNTRC","http://www.portalfiscal.inf.br/mdfe RNTRC","TRNTRC",false],["XNome","http://www.portalfiscal.inf.br/mdfe xNome","string",false],["IE","http://www.portalfiscal.inf.br/mdfe IE,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF,omitempty","TUF",false],["TpProp","http://www.portalfiscal.inf.br/mdfe tpProp","string",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/mdfe Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/mdfe Exponent","Base64Binary",false]]}"##;
