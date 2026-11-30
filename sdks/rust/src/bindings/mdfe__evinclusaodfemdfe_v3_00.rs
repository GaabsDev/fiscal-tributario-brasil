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
#[derive(Debug, Clone, Default)]
pub struct TEventoInfEventoDetEvento {
    pub VersaoEvento: TVerEvento,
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
pub struct TEventoInfEventoInfSolicNFF {
    pub XSolic: std::string::String,
}
impl crate::XmlValue for TEventoInfEventoInfSolicNFF {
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
pub struct TEventoInfEventoInfPAAPAASignature {
    pub SignatureValue: Base64Binary,
    pub RSAKeyValue: TRSAKeyValueType,
}
impl crate::XmlValue for TEventoInfEventoInfPAAPAASignature {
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
pub struct TEventoInfEventoInfPAA {
    pub CNPJPAA: TCNPJ,
    pub PAASignature: TEventoInfEventoInfPAAPAASignature,
}
impl crate::XmlValue for TEventoInfEventoInfPAA {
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
pub struct TEventoInfEvento {
    pub ID: std::string::String,
    pub COrgao: TCOrgaoIBGE,
    pub TpAmb: TAmb,
    pub CNPJ: std::option::Option<std::boxed::Box<TCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TCPF>>,
    pub ChMDFe: TChMDFe,
    pub DhEvento: TDateTimeUTC,
    pub TpEvento: String,
    pub NSeqEvento: std::string::String,
    pub DetEvento: TEventoInfEventoDetEvento,
    pub InfSolicNFF: std::option::Option<std::boxed::Box<TEventoInfEventoInfSolicNFF>>,
    pub InfPAA: std::option::Option<std::boxed::Box<TEventoInfEventoInfPAA>>,
}
impl crate::XmlValue for TEventoInfEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            COrgao: crate::XmlValue::read_value(&_value["COrgao"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            ChMDFe: crate::XmlValue::read_value(&_value["ChMDFe"])?,
            DhEvento: crate::XmlValue::read_value(&_value["DhEvento"])?,
            TpEvento: crate::XmlValue::read_value(&_value["TpEvento"])?,
            NSeqEvento: crate::XmlValue::read_value(&_value["NSeqEvento"])?,
            DetEvento: crate::XmlValue::read_value(&_value["DetEvento"])?,
            InfSolicNFF: crate::XmlValue::read_value(&_value["InfSolicNFF"])?,
            InfPAA: crate::XmlValue::read_value(&_value["InfPAA"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("COrgao".to_owned(), crate::XmlValue::write_value(&self.COrgao));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("ChMDFe".to_owned(), crate::XmlValue::write_value(&self.ChMDFe));
        fields.insert("DhEvento".to_owned(), crate::XmlValue::write_value(&self.DhEvento));
        fields.insert("TpEvento".to_owned(), crate::XmlValue::write_value(&self.TpEvento));
        fields.insert("NSeqEvento".to_owned(), crate::XmlValue::write_value(&self.NSeqEvento));
        fields.insert("DetEvento".to_owned(), crate::XmlValue::write_value(&self.DetEvento));
        fields.insert("InfSolicNFF".to_owned(), crate::XmlValue::write_value(&self.InfSolicNFF));
        fields.insert("InfPAA".to_owned(), crate::XmlValue::write_value(&self.InfPAA));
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
#[derive(Debug, Clone, Default)]
pub struct TProcEvento {
    pub Versao: TVerEvento,
    pub IpTransmissor: std::option::Option<std::boxed::Box<TIPv4>>,
    pub NPortaCon: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DhConexao: std::option::Option<std::boxed::Box<TDateTimeUTC>>,
    pub EventoMDFe: TEvento,
    pub RetEventoMDFe: TRetEvento,
}
impl crate::XmlValue for TProcEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            IpTransmissor: crate::XmlValue::read_value(&_value["IpTransmissor"])?,
            NPortaCon: crate::XmlValue::read_value(&_value["NPortaCon"])?,
            DhConexao: crate::XmlValue::read_value(&_value["DhConexao"])?,
            EventoMDFe: crate::XmlValue::read_value(&_value["EventoMDFe"])?,
            RetEventoMDFe: crate::XmlValue::read_value(&_value["RetEventoMDFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("IpTransmissor".to_owned(), crate::XmlValue::write_value(&self.IpTransmissor));
        fields.insert("NPortaCon".to_owned(), crate::XmlValue::write_value(&self.NPortaCon));
        fields.insert("DhConexao".to_owned(), crate::XmlValue::write_value(&self.DhConexao));
        fields.insert("EventoMDFe".to_owned(), crate::XmlValue::write_value(&self.EventoMDFe));
        fields.insert("RetEventoMDFe".to_owned(), crate::XmlValue::write_value(&self.RetEventoMDFe));
        serde_json::Value::Object(fields)
    }
}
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
#[derive(Debug, Clone, Default)]
pub struct TRetEventoInfEvento {
    pub ID: std::option::Option<std::boxed::Box<std::string::String>>,
    pub TpAmb: TAmb,
    pub VerAplic: TVerAplic,
    pub COrgao: TCOrgaoIBGE,
    pub CStat: TStat,
    pub XMotivo: TMotivo,
    pub ChMDFe: std::option::Option<std::boxed::Box<TChMDFe>>,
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
            ChMDFe: crate::XmlValue::read_value(&_value["ChMDFe"])?,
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
        fields.insert("ChMDFe".to_owned(), crate::XmlValue::write_value(&self.ChMDFe));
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
    pub Versao: TVerEvento,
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
pub type TTransp = std::string::String;
pub type TUF = std::string::String;
pub type TVerAplic = std::string::String;
pub type TVerEvento = std::string::String;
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
pub type String = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct EvIncDFeMDFeContentInfDoc {
    pub CMunDescarga: TCodMunIBGE,
    pub XMunDescarga: std::string::String,
    pub ChNFe: TChNFe,
}
impl crate::XmlValue for EvIncDFeMDFeContentInfDoc {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CMunDescarga: crate::XmlValue::read_value(&_value["CMunDescarga"])?,
            XMunDescarga: crate::XmlValue::read_value(&_value["XMunDescarga"])?,
            ChNFe: crate::XmlValue::read_value(&_value["ChNFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CMunDescarga".to_owned(), crate::XmlValue::write_value(&self.CMunDescarga));
        fields.insert("XMunDescarga".to_owned(), crate::XmlValue::write_value(&self.XMunDescarga));
        fields.insert("ChNFe".to_owned(), crate::XmlValue::write_value(&self.ChNFe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct EvIncDFeMDFeContent {
    pub DescEvento: std::string::String,
    pub NProt: TProt,
    pub CMunCarrega: TCodMunIBGE,
    pub XMunCarrega: std::string::String,
    pub InfDoc: std::vec::Vec<EvIncDFeMDFeContentInfDoc>,
}
impl crate::XmlValue for EvIncDFeMDFeContent {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            DescEvento: crate::XmlValue::read_value(&_value["DescEvento"])?,
            NProt: crate::XmlValue::read_value(&_value["NProt"])?,
            CMunCarrega: crate::XmlValue::read_value(&_value["CMunCarrega"])?,
            XMunCarrega: crate::XmlValue::read_value(&_value["XMunCarrega"])?,
            InfDoc: crate::XmlValue::read_value(&_value["InfDoc"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("DescEvento".to_owned(), crate::XmlValue::write_value(&self.DescEvento));
        fields.insert("NProt".to_owned(), crate::XmlValue::write_value(&self.NProt));
        fields.insert("CMunCarrega".to_owned(), crate::XmlValue::write_value(&self.CMunCarrega));
        fields.insert("XMunCarrega".to_owned(), crate::XmlValue::write_value(&self.XMunCarrega));
        fields.insert("InfDoc".to_owned(), crate::XmlValue::write_value(&self.InfDoc));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct EvIncDFeMDFe {
    pub XMLName: std::string::String,
    pub Content: EvIncDFeMDFeContent,
}
impl crate::XmlValue for EvIncDFeMDFe {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"EvIncDFeMDFe":[["XMLName","http://www.portalfiscal.inf.br/mdfe evIncDFeMDFe","string",false],["Content","","EvIncDFeMDFeContent",false]],"EvIncDFeMDFeContent":[["DescEvento","http://www.portalfiscal.inf.br/mdfe descEvento","string",false],["NProt","http://www.portalfiscal.inf.br/mdfe nProt","TProt",false],["CMunCarrega","http://www.portalfiscal.inf.br/mdfe cMunCarrega","TCodMunIBGE",false],["XMunCarrega","http://www.portalfiscal.inf.br/mdfe xMunCarrega","string",false],["InfDoc","http://www.portalfiscal.inf.br/mdfe infDoc,omitempty","EvIncDFeMDFeContentInfDoc",true]],"EvIncDFeMDFeContentInfDoc":[["CMunDescarga","http://www.portalfiscal.inf.br/mdfe cMunDescarga","TCodMunIBGE",false],["XMunDescarga","http://www.portalfiscal.inf.br/mdfe xMunDescarga","string",false],["ChNFe","http://www.portalfiscal.inf.br/mdfe chNFe","TChNFe",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TEvento":[["Versao","versao,attr","TVerEvento",false],["InfEvento","http://www.portalfiscal.inf.br/mdfe infEvento","TEventoInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TEventoInfEvento":[["ID","Id,attr","string",false],["COrgao","http://www.portalfiscal.inf.br/mdfe cOrgao","TCOrgaoIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","TAmb",false],["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false],["ChMDFe","http://www.portalfiscal.inf.br/mdfe chMDFe","TChMDFe",false],["DhEvento","http://www.portalfiscal.inf.br/mdfe dhEvento","TDateTimeUTC",false],["TpEvento","http://www.portalfiscal.inf.br/mdfe tpEvento","String",false],["NSeqEvento","http://www.portalfiscal.inf.br/mdfe nSeqEvento","string",false],["DetEvento","http://www.portalfiscal.inf.br/mdfe detEvento","TEventoInfEventoDetEvento",false],["InfSolicNFF","http://www.portalfiscal.inf.br/mdfe infSolicNFF,omitempty","TEventoInfEventoInfSolicNFF",false],["InfPAA","http://www.portalfiscal.inf.br/mdfe infPAA,omitempty","TEventoInfEventoInfPAA",false]],"TEventoInfEventoDetEvento":[["VersaoEvento","versaoEvento,attr","TVerEvento",false],["Any",",any","RawElement",true]],"TEventoInfEventoInfPAA":[["CNPJPAA","http://www.portalfiscal.inf.br/mdfe CNPJPAA","TCNPJ",false],["PAASignature","http://www.portalfiscal.inf.br/mdfe PAASignature","TEventoInfEventoInfPAAPAASignature",false]],"TEventoInfEventoInfPAAPAASignature":[["SignatureValue","http://www.portalfiscal.inf.br/mdfe SignatureValue","Base64Binary",false],["RSAKeyValue","http://www.portalfiscal.inf.br/mdfe RSAKeyValue","TRSAKeyValueType",false]],"TEventoInfEventoInfSolicNFF":[["XSolic","http://www.portalfiscal.inf.br/mdfe xSolic","string",false]],"TProcEvento":[["Versao","versao,attr","TVerEvento",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","TDateTimeUTC",false],["EventoMDFe","http://www.portalfiscal.inf.br/mdfe eventoMDFe","TEvento",false],["RetEventoMDFe","http://www.portalfiscal.inf.br/mdfe retEventoMDFe","TRetEvento",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/mdfe Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/mdfe Exponent","Base64Binary",false]],"TRetEvento":[["Versao","versao,attr","TVerEvento",false],["InfEvento","http://www.portalfiscal.inf.br/mdfe infEvento","TRetEventoInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TRetEventoInfEvento":[["ID","Id,attr,omitempty","string",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/mdfe verAplic","TVerAplic",false],["COrgao","http://www.portalfiscal.inf.br/mdfe cOrgao","TCOrgaoIBGE",false],["CStat","http://www.portalfiscal.inf.br/mdfe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/mdfe xMotivo","TMotivo",false],["ChMDFe","http://www.portalfiscal.inf.br/mdfe chMDFe,omitempty","TChMDFe",false],["TpEvento","http://www.portalfiscal.inf.br/mdfe tpEvento,omitempty","string",false],["XEvento","http://www.portalfiscal.inf.br/mdfe xEvento,omitempty","string",false],["NSeqEvento","http://www.portalfiscal.inf.br/mdfe nSeqEvento,omitempty","string",false],["DhRegEvento","http://www.portalfiscal.inf.br/mdfe dhRegEvento,omitempty","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/mdfe nProt,omitempty","TProt",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]}"##;
