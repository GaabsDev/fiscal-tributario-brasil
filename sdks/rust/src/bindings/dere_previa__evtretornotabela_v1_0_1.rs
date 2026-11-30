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
pub struct CanonicalizationMethodType {
    pub Algorithm: AnyURI,
    pub InnerXML: crate::XmlFragment,
}
impl crate::XmlValue for CanonicalizationMethodType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Algorithm: crate::XmlValue::read_value(&_value["Algorithm"])?,
            InnerXML: crate::XmlValue::read_value(&_value["InnerXML"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Algorithm".to_owned(), crate::XmlValue::write_value(&self.Algorithm));
        fields.insert("InnerXML".to_owned(), crate::XmlValue::write_value(&self.InnerXML));
        serde_json::Value::Object(fields)
    }
}
pub type CryptoBinary = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct DSAKeyValueType {
    pub P: std::option::Option<std::boxed::Box<CryptoBinary>>,
    pub Q: std::option::Option<std::boxed::Box<CryptoBinary>>,
    pub G: std::option::Option<std::boxed::Box<CryptoBinary>>,
    pub Y: CryptoBinary,
    pub J: std::option::Option<std::boxed::Box<CryptoBinary>>,
    pub Seed: std::option::Option<std::boxed::Box<CryptoBinary>>,
    pub PgenCounter: std::option::Option<std::boxed::Box<CryptoBinary>>,
}
impl crate::XmlValue for DSAKeyValueType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            P: crate::XmlValue::read_value(&_value["P"])?,
            Q: crate::XmlValue::read_value(&_value["Q"])?,
            G: crate::XmlValue::read_value(&_value["G"])?,
            Y: crate::XmlValue::read_value(&_value["Y"])?,
            J: crate::XmlValue::read_value(&_value["J"])?,
            Seed: crate::XmlValue::read_value(&_value["Seed"])?,
            PgenCounter: crate::XmlValue::read_value(&_value["PgenCounter"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("P".to_owned(), crate::XmlValue::write_value(&self.P));
        fields.insert("Q".to_owned(), crate::XmlValue::write_value(&self.Q));
        fields.insert("G".to_owned(), crate::XmlValue::write_value(&self.G));
        fields.insert("Y".to_owned(), crate::XmlValue::write_value(&self.Y));
        fields.insert("J".to_owned(), crate::XmlValue::write_value(&self.J));
        fields.insert("Seed".to_owned(), crate::XmlValue::write_value(&self.Seed));
        fields.insert("PgenCounter".to_owned(), crate::XmlValue::write_value(&self.PgenCounter));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DigestMethodType {
    pub Algorithm: AnyURI,
    pub InnerXML: crate::XmlFragment,
}
impl crate::XmlValue for DigestMethodType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Algorithm: crate::XmlValue::read_value(&_value["Algorithm"])?,
            InnerXML: crate::XmlValue::read_value(&_value["InnerXML"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Algorithm".to_owned(), crate::XmlValue::write_value(&self.Algorithm));
        fields.insert("InnerXML".to_owned(), crate::XmlValue::write_value(&self.InnerXML));
        serde_json::Value::Object(fields)
    }
}
pub type DigestValueType = std::string::String;
pub type HMACOutputLengthType = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct KeyInfoType {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub InnerXML: crate::XmlFragment,
}
impl crate::XmlValue for KeyInfoType {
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
pub struct KeyValueType {
    pub InnerXML: crate::XmlFragment,
}
impl crate::XmlValue for KeyValueType {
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
pub struct ManifestType {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub Reference: std::vec::Vec<ReferenceType>,
}
impl crate::XmlValue for ManifestType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            Reference: crate::XmlValue::read_value(&_value["Reference"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("Reference".to_owned(), crate::XmlValue::write_value(&self.Reference));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct ObjectType {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub MimeType: std::option::Option<std::boxed::Box<String>>,
    pub Encoding: std::option::Option<std::boxed::Box<AnyURI>>,
    pub InnerXML: crate::XmlFragment,
}
impl crate::XmlValue for ObjectType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            MimeType: crate::XmlValue::read_value(&_value["MimeType"])?,
            Encoding: crate::XmlValue::read_value(&_value["Encoding"])?,
            InnerXML: crate::XmlValue::read_value(&_value["InnerXML"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("MimeType".to_owned(), crate::XmlValue::write_value(&self.MimeType));
        fields.insert("Encoding".to_owned(), crate::XmlValue::write_value(&self.Encoding));
        fields.insert("InnerXML".to_owned(), crate::XmlValue::write_value(&self.InnerXML));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct PGPDataType {
    pub InnerXML: crate::XmlFragment,
}
impl crate::XmlValue for PGPDataType {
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
pub struct RSAKeyValueType {
    pub Modulus: CryptoBinary,
    pub Exponent: CryptoBinary,
}
impl crate::XmlValue for RSAKeyValueType {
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
#[derive(Debug, Clone, Default)]
pub struct ReferenceType {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub URI: std::option::Option<std::boxed::Box<AnyURI>>,
    pub TypeField: std::option::Option<std::boxed::Box<AnyURI>>,
    pub Transforms: std::option::Option<std::boxed::Box<TransformsType>>,
    pub DigestMethod: DigestMethodType,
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
pub struct RetrievalMethodType {
    pub URI: std::option::Option<std::boxed::Box<AnyURI>>,
    pub TypeField: std::option::Option<std::boxed::Box<AnyURI>>,
    pub Transforms: std::option::Option<std::boxed::Box<TransformsType>>,
}
impl crate::XmlValue for RetrievalMethodType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            URI: crate::XmlValue::read_value(&_value["URI"])?,
            TypeField: crate::XmlValue::read_value(&_value["TypeField"])?,
            Transforms: crate::XmlValue::read_value(&_value["Transforms"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("URI".to_owned(), crate::XmlValue::write_value(&self.URI));
        fields.insert("TypeField".to_owned(), crate::XmlValue::write_value(&self.TypeField));
        fields.insert("Transforms".to_owned(), crate::XmlValue::write_value(&self.Transforms));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct SPKIDataType {
    pub InnerXML: crate::XmlFragment,
}
impl crate::XmlValue for SPKIDataType {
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
pub struct SignatureMethodType {
    pub Algorithm: AnyURI,
    pub InnerXML: crate::XmlFragment,
}
impl crate::XmlValue for SignatureMethodType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Algorithm: crate::XmlValue::read_value(&_value["Algorithm"])?,
            InnerXML: crate::XmlValue::read_value(&_value["InnerXML"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Algorithm".to_owned(), crate::XmlValue::write_value(&self.Algorithm));
        fields.insert("InnerXML".to_owned(), crate::XmlValue::write_value(&self.InnerXML));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct SignaturePropertiesType {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub SignatureProperty: std::vec::Vec<SignaturePropertyType>,
}
impl crate::XmlValue for SignaturePropertiesType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            SignatureProperty: crate::XmlValue::read_value(&_value["SignatureProperty"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("SignatureProperty".to_owned(), crate::XmlValue::write_value(&self.SignatureProperty));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct SignaturePropertyType {
    pub Target: AnyURI,
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub InnerXML: crate::XmlFragment,
}
impl crate::XmlValue for SignaturePropertyType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Target: crate::XmlValue::read_value(&_value["Target"])?,
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            InnerXML: crate::XmlValue::read_value(&_value["InnerXML"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Target".to_owned(), crate::XmlValue::write_value(&self.Target));
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("InnerXML".to_owned(), crate::XmlValue::write_value(&self.InnerXML));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct SignatureType {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub SignedInfo: SignedInfoType,
    pub SignatureValue: SignatureValueType,
    pub KeyInfo: std::option::Option<std::boxed::Box<KeyInfoType>>,
    pub Object: std::vec::Vec<ObjectType>,
}
impl crate::XmlValue for SignatureType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            SignedInfo: crate::XmlValue::read_value(&_value["SignedInfo"])?,
            SignatureValue: crate::XmlValue::read_value(&_value["SignatureValue"])?,
            KeyInfo: crate::XmlValue::read_value(&_value["KeyInfo"])?,
            Object: crate::XmlValue::read_value(&_value["Object"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("SignedInfo".to_owned(), crate::XmlValue::write_value(&self.SignedInfo));
        fields.insert("SignatureValue".to_owned(), crate::XmlValue::write_value(&self.SignatureValue));
        fields.insert("KeyInfo".to_owned(), crate::XmlValue::write_value(&self.KeyInfo));
        fields.insert("Object".to_owned(), crate::XmlValue::write_value(&self.Object));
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
pub struct SignedInfoType {
    pub ID: std::option::Option<std::boxed::Box<ID>>,
    pub CanonicalizationMethod: CanonicalizationMethodType,
    pub SignatureMethod: SignatureMethodType,
    pub Reference: std::vec::Vec<ReferenceType>,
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
#[derive(Debug, Clone, Default)]
pub struct TransformType {
    pub Algorithm: AnyURI,
    pub InnerXML: crate::XmlFragment,
}
impl crate::XmlValue for TransformType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Algorithm: crate::XmlValue::read_value(&_value["Algorithm"])?,
            InnerXML: crate::XmlValue::read_value(&_value["InnerXML"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Algorithm".to_owned(), crate::XmlValue::write_value(&self.Algorithm));
        fields.insert("InnerXML".to_owned(), crate::XmlValue::write_value(&self.InnerXML));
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
    pub InnerXML: crate::XmlFragment,
}
impl crate::XmlValue for X509DataType {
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
pub struct X509IssuerSerialType {
    pub X509IssuerName: String,
    pub X509SerialNumber: Integer,
}
impl crate::XmlValue for X509IssuerSerialType {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            X509IssuerName: crate::XmlValue::read_value(&_value["X509IssuerName"])?,
            X509SerialNumber: crate::XmlValue::read_value(&_value["X509SerialNumber"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("X509IssuerName".to_owned(), crate::XmlValue::write_value(&self.X509IssuerName));
        fields.insert("X509SerialNumber".to_owned(), crate::XmlValue::write_value(&self.X509SerialNumber));
        serde_json::Value::Object(fields)
    }
}
pub type ID = std::string::String;
pub type AnyURI = std::string::String;
pub type Base64Binary = std::string::String;
pub type Byte = std::string::String;
pub type Date = std::string::String;
pub type DateTime = std::string::String;
pub type Integer = std::string::String;
pub type String = std::string::String;
pub type UnsignedByte = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoTabelaIdeContrib {
    pub NrInsc: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoTabelaIdeContrib {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NrInsc: crate::XmlValue::read_value(&_value["NrInsc"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NrInsc".to_owned(), crate::XmlValue::write_value(&self.NrInsc));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoTabelaIdeStatusOcorrencias {
    pub Codigo: std::string::String,
    pub Descricao: std::string::String,
    pub Tipo: UnsignedByte,
    pub Localizacao: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for DeREContentEvtRetornoTabelaIdeStatusOcorrencias {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Codigo: crate::XmlValue::read_value(&_value["Codigo"])?,
            Descricao: crate::XmlValue::read_value(&_value["Descricao"])?,
            Tipo: crate::XmlValue::read_value(&_value["Tipo"])?,
            Localizacao: crate::XmlValue::read_value(&_value["Localizacao"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Codigo".to_owned(), crate::XmlValue::write_value(&self.Codigo));
        fields.insert("Descricao".to_owned(), crate::XmlValue::write_value(&self.Descricao));
        fields.insert("Tipo".to_owned(), crate::XmlValue::write_value(&self.Tipo));
        fields.insert("Localizacao".to_owned(), crate::XmlValue::write_value(&self.Localizacao));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoTabelaIdeStatus {
    pub CdRetorno: std::string::String,
    pub DescRetorno: std::string::String,
    pub Ocorrencias: std::vec::Vec<DeREContentEvtRetornoTabelaIdeStatusOcorrencias>,
}
impl crate::XmlValue for DeREContentEvtRetornoTabelaIdeStatus {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CdRetorno: crate::XmlValue::read_value(&_value["CdRetorno"])?,
            DescRetorno: crate::XmlValue::read_value(&_value["DescRetorno"])?,
            Ocorrencias: crate::XmlValue::read_value(&_value["Ocorrencias"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CdRetorno".to_owned(), crate::XmlValue::write_value(&self.CdRetorno));
        fields.insert("DescRetorno".to_owned(), crate::XmlValue::write_value(&self.DescRetorno));
        fields.insert("Ocorrencias".to_owned(), crate::XmlValue::write_value(&self.Ocorrencias));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoTabelaInfoRecEv {
    pub NrRecibo: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ProtocoloLote: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DhRecepcao: DateTime,
    pub DhProcess: DateTime,
    pub TpEv: std::string::String,
    pub Hash: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoTabelaInfoRecEv {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NrRecibo: crate::XmlValue::read_value(&_value["NrRecibo"])?,
            ProtocoloLote: crate::XmlValue::read_value(&_value["ProtocoloLote"])?,
            DhRecepcao: crate::XmlValue::read_value(&_value["DhRecepcao"])?,
            DhProcess: crate::XmlValue::read_value(&_value["DhProcess"])?,
            TpEv: crate::XmlValue::read_value(&_value["TpEv"])?,
            Hash: crate::XmlValue::read_value(&_value["Hash"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NrRecibo".to_owned(), crate::XmlValue::write_value(&self.NrRecibo));
        fields.insert("ProtocoloLote".to_owned(), crate::XmlValue::write_value(&self.ProtocoloLote));
        fields.insert("DhRecepcao".to_owned(), crate::XmlValue::write_value(&self.DhRecepcao));
        fields.insert("DhProcess".to_owned(), crate::XmlValue::write_value(&self.DhProcess));
        fields.insert("TpEv".to_owned(), crate::XmlValue::write_value(&self.TpEv));
        fields.insert("Hash".to_owned(), crate::XmlValue::write_value(&self.Hash));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoTabelaInfoEventoIdePeriodoNovaValidade {
    pub IniValid: std::string::String,
    pub FimValid: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for DeREContentEvtRetornoTabelaInfoEventoIdePeriodoNovaValidade {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IniValid: crate::XmlValue::read_value(&_value["IniValid"])?,
            FimValid: crate::XmlValue::read_value(&_value["FimValid"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IniValid".to_owned(), crate::XmlValue::write_value(&self.IniValid));
        fields.insert("FimValid".to_owned(), crate::XmlValue::write_value(&self.FimValid));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoTabelaInfoEventoIdePeriodo {
    pub IniValid: std::string::String,
    pub FimValid: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NovaValidade: std::option::Option<std::boxed::Box<DeREContentEvtRetornoTabelaInfoEventoIdePeriodoNovaValidade>>,
}
impl crate::XmlValue for DeREContentEvtRetornoTabelaInfoEventoIdePeriodo {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IniValid: crate::XmlValue::read_value(&_value["IniValid"])?,
            FimValid: crate::XmlValue::read_value(&_value["FimValid"])?,
            NovaValidade: crate::XmlValue::read_value(&_value["NovaValidade"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IniValid".to_owned(), crate::XmlValue::write_value(&self.IniValid));
        fields.insert("FimValid".to_owned(), crate::XmlValue::write_value(&self.FimValid));
        fields.insert("NovaValidade".to_owned(), crate::XmlValue::write_value(&self.NovaValidade));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoTabelaInfoEvento {
    pub IdePeriodo: DeREContentEvtRetornoTabelaInfoEventoIdePeriodo,
}
impl crate::XmlValue for DeREContentEvtRetornoTabelaInfoEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IdePeriodo: crate::XmlValue::read_value(&_value["IdePeriodo"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IdePeriodo".to_owned(), crate::XmlValue::write_value(&self.IdePeriodo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoTabelaExtratoEventosDetEvento {
    pub NrRecibo: std::string::String,
    pub IniValid: std::string::String,
    pub FimValid: std::option::Option<std::boxed::Box<std::string::String>>,
    pub FimValidEfetiva: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IndAjusteAuto: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for DeREContentEvtRetornoTabelaExtratoEventosDetEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NrRecibo: crate::XmlValue::read_value(&_value["NrRecibo"])?,
            IniValid: crate::XmlValue::read_value(&_value["IniValid"])?,
            FimValid: crate::XmlValue::read_value(&_value["FimValid"])?,
            FimValidEfetiva: crate::XmlValue::read_value(&_value["FimValidEfetiva"])?,
            IndAjusteAuto: crate::XmlValue::read_value(&_value["IndAjusteAuto"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NrRecibo".to_owned(), crate::XmlValue::write_value(&self.NrRecibo));
        fields.insert("IniValid".to_owned(), crate::XmlValue::write_value(&self.IniValid));
        fields.insert("FimValid".to_owned(), crate::XmlValue::write_value(&self.FimValid));
        fields.insert("FimValidEfetiva".to_owned(), crate::XmlValue::write_value(&self.FimValidEfetiva));
        fields.insert("IndAjusteAuto".to_owned(), crate::XmlValue::write_value(&self.IndAjusteAuto));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoTabelaExtratoEventosDetLacuna {
    pub IniLacuna: std::string::String,
    pub FimLacuna: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for DeREContentEvtRetornoTabelaExtratoEventosDetLacuna {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IniLacuna: crate::XmlValue::read_value(&_value["IniLacuna"])?,
            FimLacuna: crate::XmlValue::read_value(&_value["FimLacuna"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IniLacuna".to_owned(), crate::XmlValue::write_value(&self.IniLacuna));
        fields.insert("FimLacuna".to_owned(), crate::XmlValue::write_value(&self.FimLacuna));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoTabelaExtratoEventos {
    pub DetEvento: std::vec::Vec<DeREContentEvtRetornoTabelaExtratoEventosDetEvento>,
    pub DetLacuna: std::vec::Vec<DeREContentEvtRetornoTabelaExtratoEventosDetLacuna>,
}
impl crate::XmlValue for DeREContentEvtRetornoTabelaExtratoEventos {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            DetEvento: crate::XmlValue::read_value(&_value["DetEvento"])?,
            DetLacuna: crate::XmlValue::read_value(&_value["DetLacuna"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("DetEvento".to_owned(), crate::XmlValue::write_value(&self.DetEvento));
        fields.insert("DetLacuna".to_owned(), crate::XmlValue::write_value(&self.DetLacuna));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoTabela {
    pub ID: std::string::String,
    pub IdeContrib: DeREContentEvtRetornoTabelaIdeContrib,
    pub IdeStatus: DeREContentEvtRetornoTabelaIdeStatus,
    pub InfoRecEv: DeREContentEvtRetornoTabelaInfoRecEv,
    pub InfoEvento: std::option::Option<std::boxed::Box<DeREContentEvtRetornoTabelaInfoEvento>>,
    pub ExtratoEventos: std::option::Option<std::boxed::Box<DeREContentEvtRetornoTabelaExtratoEventos>>,
}
impl crate::XmlValue for DeREContentEvtRetornoTabela {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            IdeContrib: crate::XmlValue::read_value(&_value["IdeContrib"])?,
            IdeStatus: crate::XmlValue::read_value(&_value["IdeStatus"])?,
            InfoRecEv: crate::XmlValue::read_value(&_value["InfoRecEv"])?,
            InfoEvento: crate::XmlValue::read_value(&_value["InfoEvento"])?,
            ExtratoEventos: crate::XmlValue::read_value(&_value["ExtratoEventos"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("IdeContrib".to_owned(), crate::XmlValue::write_value(&self.IdeContrib));
        fields.insert("IdeStatus".to_owned(), crate::XmlValue::write_value(&self.IdeStatus));
        fields.insert("InfoRecEv".to_owned(), crate::XmlValue::write_value(&self.InfoRecEv));
        fields.insert("InfoEvento".to_owned(), crate::XmlValue::write_value(&self.InfoEvento));
        fields.insert("ExtratoEventos".to_owned(), crate::XmlValue::write_value(&self.ExtratoEventos));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContent {
    pub EvtRetornoTabela: DeREContentEvtRetornoTabela,
    pub Signature: SignatureType,
}
impl crate::XmlValue for DeREContent {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            EvtRetornoTabela: crate::XmlValue::read_value(&_value["EvtRetornoTabela"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("EvtRetornoTabela".to_owned(), crate::XmlValue::write_value(&self.EvtRetornoTabela));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeRE {
    pub XMLName: std::string::String,
    pub Content: DeREContent,
}
impl crate::XmlValue for DeRE {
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
pub struct CanonicalizationMethod {
    pub XMLName: std::string::String,
    pub Content: CanonicalizationMethodType,
}
impl crate::XmlValue for CanonicalizationMethod {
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
pub struct DSAKeyValue {
    pub XMLName: std::string::String,
    pub Content: DSAKeyValueType,
}
impl crate::XmlValue for DSAKeyValue {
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
pub struct DigestMethod {
    pub XMLName: std::string::String,
    pub Content: DigestMethodType,
}
impl crate::XmlValue for DigestMethod {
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
pub struct DigestValue {
    pub XMLName: std::string::String,
    pub Value: DigestValueType,
}
impl crate::XmlValue for DigestValue {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XMLName: crate::XmlValue::read_value(&_value["XMLName"])?,
            Value: crate::XmlValue::read_value(&_value["Value"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XMLName".to_owned(), crate::XmlValue::write_value(&self.XMLName));
        fields.insert("Value".to_owned(), crate::XmlValue::write_value(&self.Value));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct KeyInfo {
    pub XMLName: std::string::String,
    pub Content: KeyInfoType,
}
impl crate::XmlValue for KeyInfo {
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
pub struct KeyName {
    pub XMLName: std::string::String,
    pub Value: String,
}
impl crate::XmlValue for KeyName {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XMLName: crate::XmlValue::read_value(&_value["XMLName"])?,
            Value: crate::XmlValue::read_value(&_value["Value"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XMLName".to_owned(), crate::XmlValue::write_value(&self.XMLName));
        fields.insert("Value".to_owned(), crate::XmlValue::write_value(&self.Value));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct KeyValue {
    pub XMLName: std::string::String,
    pub Content: KeyValueType,
}
impl crate::XmlValue for KeyValue {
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
pub struct Manifest {
    pub XMLName: std::string::String,
    pub Content: ManifestType,
}
impl crate::XmlValue for Manifest {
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
pub struct MgmtData {
    pub XMLName: std::string::String,
    pub Value: String,
}
impl crate::XmlValue for MgmtData {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XMLName: crate::XmlValue::read_value(&_value["XMLName"])?,
            Value: crate::XmlValue::read_value(&_value["Value"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XMLName".to_owned(), crate::XmlValue::write_value(&self.XMLName));
        fields.insert("Value".to_owned(), crate::XmlValue::write_value(&self.Value));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct Object {
    pub XMLName: std::string::String,
    pub Content: ObjectType,
}
impl crate::XmlValue for Object {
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
pub struct PGPData {
    pub XMLName: std::string::String,
    pub Content: PGPDataType,
}
impl crate::XmlValue for PGPData {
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
pub struct RSAKeyValue {
    pub XMLName: std::string::String,
    pub Content: RSAKeyValueType,
}
impl crate::XmlValue for RSAKeyValue {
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
pub struct Reference {
    pub XMLName: std::string::String,
    pub Content: ReferenceType,
}
impl crate::XmlValue for Reference {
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
pub struct RetrievalMethod {
    pub XMLName: std::string::String,
    pub Content: RetrievalMethodType,
}
impl crate::XmlValue for RetrievalMethod {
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
pub struct SPKIData {
    pub XMLName: std::string::String,
    pub Content: SPKIDataType,
}
impl crate::XmlValue for SPKIData {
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
#[derive(Debug, Clone, Default)]
pub struct SignatureMethod {
    pub XMLName: std::string::String,
    pub Content: SignatureMethodType,
}
impl crate::XmlValue for SignatureMethod {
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
pub struct SignatureProperties {
    pub XMLName: std::string::String,
    pub Content: SignaturePropertiesType,
}
impl crate::XmlValue for SignatureProperties {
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
pub struct SignatureProperty {
    pub XMLName: std::string::String,
    pub Content: SignaturePropertyType,
}
impl crate::XmlValue for SignatureProperty {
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
pub struct SignatureValue {
    pub XMLName: std::string::String,
    pub Content: SignatureValueType,
}
impl crate::XmlValue for SignatureValue {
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
pub struct SignedInfo {
    pub XMLName: std::string::String,
    pub Content: SignedInfoType,
}
impl crate::XmlValue for SignedInfo {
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
pub struct Transform {
    pub XMLName: std::string::String,
    pub Content: TransformType,
}
impl crate::XmlValue for Transform {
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
pub struct Transforms {
    pub XMLName: std::string::String,
    pub Content: TransformsType,
}
impl crate::XmlValue for Transforms {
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
pub struct X509Data {
    pub XMLName: std::string::String,
    pub Content: X509DataType,
}
impl crate::XmlValue for X509Data {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"CanonicalizationMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","string",false],["Content","","CanonicalizationMethodType",false]],"CanonicalizationMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"DSAKeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# DSAKeyValue","string",false],["Content","","DSAKeyValueType",false]],"DSAKeyValueType":[["P","http://www.w3.org/2000/09/xmldsig# P,omitempty","CryptoBinary",false],["Q","http://www.w3.org/2000/09/xmldsig# Q,omitempty","CryptoBinary",false],["G","http://www.w3.org/2000/09/xmldsig# G,omitempty","CryptoBinary",false],["Y","http://www.w3.org/2000/09/xmldsig# Y","CryptoBinary",false],["J","http://www.w3.org/2000/09/xmldsig# J,omitempty","CryptoBinary",false],["Seed","http://www.w3.org/2000/09/xmldsig# Seed,omitempty","CryptoBinary",false],["PgenCounter","http://www.w3.org/2000/09/xmldsig# PgenCounter,omitempty","CryptoBinary",false]],"DeRE":[["XMLName","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 DeRE","string",false],["Content","","DeREContent",false]],"DeREContent":[["EvtRetornoTabela","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 evtRetornoTabela","DeREContentEvtRetornoTabela",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"DeREContentEvtRetornoTabela":[["ID","id,attr","string",false],["IdeContrib","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 ideContrib","DeREContentEvtRetornoTabelaIdeContrib",false],["IdeStatus","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 ideStatus","DeREContentEvtRetornoTabelaIdeStatus",false],["InfoRecEv","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 infoRecEv","DeREContentEvtRetornoTabelaInfoRecEv",false],["InfoEvento","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 infoEvento,omitempty","DeREContentEvtRetornoTabelaInfoEvento",false],["ExtratoEventos","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 extratoEventos,omitempty","DeREContentEvtRetornoTabelaExtratoEventos",false]],"DeREContentEvtRetornoTabelaExtratoEventos":[["DetEvento","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 detEvento,omitempty","DeREContentEvtRetornoTabelaExtratoEventosDetEvento",true],["DetLacuna","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 detLacuna,omitempty","DeREContentEvtRetornoTabelaExtratoEventosDetLacuna",true]],"DeREContentEvtRetornoTabelaExtratoEventosDetEvento":[["NrRecibo","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 nrRecibo","string",false],["IniValid","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 iniValid","string",false],["FimValid","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 fimValid,omitempty","string",false],["FimValidEfetiva","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 fimValidEfetiva,omitempty","string",false],["IndAjusteAuto","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 indAjusteAuto,omitempty","string",false]],"DeREContentEvtRetornoTabelaExtratoEventosDetLacuna":[["IniLacuna","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 iniLacuna","string",false],["FimLacuna","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 fimLacuna,omitempty","string",false]],"DeREContentEvtRetornoTabelaIdeContrib":[["NrInsc","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 nrInsc","string",false]],"DeREContentEvtRetornoTabelaIdeStatus":[["CdRetorno","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 cdRetorno","string",false],["DescRetorno","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 descRetorno","string",false],["Ocorrencias","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 ocorrencias,omitempty","DeREContentEvtRetornoTabelaIdeStatusOcorrencias",true]],"DeREContentEvtRetornoTabelaIdeStatusOcorrencias":[["Codigo","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 codigo","string",false],["Descricao","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 descricao","string",false],["Tipo","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 tipo","UnsignedByte",false],["Localizacao","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 localizacao,omitempty","string",false]],"DeREContentEvtRetornoTabelaInfoEvento":[["IdePeriodo","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 idePeriodo","DeREContentEvtRetornoTabelaInfoEventoIdePeriodo",false]],"DeREContentEvtRetornoTabelaInfoEventoIdePeriodo":[["IniValid","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 iniValid","string",false],["FimValid","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 fimValid,omitempty","string",false],["NovaValidade","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 novaValidade,omitempty","DeREContentEvtRetornoTabelaInfoEventoIdePeriodoNovaValidade",false]],"DeREContentEvtRetornoTabelaInfoEventoIdePeriodoNovaValidade":[["IniValid","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 iniValid","string",false],["FimValid","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 fimValid,omitempty","string",false]],"DeREContentEvtRetornoTabelaInfoRecEv":[["NrRecibo","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 nrRecibo,omitempty","string",false],["ProtocoloLote","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 protocoloLote,omitempty","string",false],["DhRecepcao","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 dhRecepcao","DateTime",false],["DhProcess","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 dhProcess","DateTime",false],["TpEv","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 tpEv","string",false],["Hash","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 hash","string",false]],"DigestMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# DigestMethod","string",false],["Content","","DigestMethodType",false]],"DigestMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"DigestValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# DigestValue","string",false],["Value",",chardata","DigestValueType",false]],"KeyInfo":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyInfo","string",false],["Content","","KeyInfoType",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"KeyName":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyName","string",false],["Value",",chardata","String",false]],"KeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyValue","string",false],["Content","","KeyValueType",false]],"KeyValueType":[["InnerXML",",innerxml","string",false]],"Manifest":[["XMLName","http://www.w3.org/2000/09/xmldsig# Manifest","string",false],["Content","","ManifestType",false]],"ManifestType":[["ID","Id,attr,omitempty","ID",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference,omitempty","ReferenceType",true]],"MgmtData":[["XMLName","http://www.w3.org/2000/09/xmldsig# MgmtData","string",false],["Value",",chardata","String",false]],"Object":[["XMLName","http://www.w3.org/2000/09/xmldsig# Object","string",false],["Content","","ObjectType",false]],"ObjectType":[["ID","Id,attr,omitempty","ID",false],["MimeType","MimeType,attr,omitempty","String",false],["Encoding","Encoding,attr,omitempty","AnyURI",false],["InnerXML",",innerxml","string",false]],"PGPData":[["XMLName","http://www.w3.org/2000/09/xmldsig# PGPData","string",false],["Content","","PGPDataType",false]],"PGPDataType":[["InnerXML",",innerxml","string",false]],"RSAKeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# RSAKeyValue","string",false],["Content","","RSAKeyValueType",false]],"RSAKeyValueType":[["Modulus","http://www.w3.org/2000/09/xmldsig# Modulus","CryptoBinary",false],["Exponent","http://www.w3.org/2000/09/xmldsig# Exponent","CryptoBinary",false]],"Reference":[["XMLName","http://www.w3.org/2000/09/xmldsig# Reference","string",false],["Content","","ReferenceType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr,omitempty","AnyURI",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms,omitempty","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","DigestMethodType",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"RetrievalMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# RetrievalMethod","string",false],["Content","","RetrievalMethodType",false]],"RetrievalMethodType":[["URI","URI,attr,omitempty","AnyURI",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms,omitempty","TransformsType",false]],"SPKIData":[["XMLName","http://www.w3.org/2000/09/xmldsig# SPKIData","string",false],["Content","","SPKIDataType",false]],"SPKIDataType":[["InnerXML",",innerxml","string",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureMethod","string",false],["Content","","SignatureMethodType",false]],"SignatureMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"SignatureProperties":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureProperties","string",false],["Content","","SignaturePropertiesType",false]],"SignaturePropertiesType":[["ID","Id,attr,omitempty","ID",false],["SignatureProperty","http://www.w3.org/2000/09/xmldsig# SignatureProperty,omitempty","SignaturePropertyType",true]],"SignatureProperty":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureProperty","string",false],["Content","","SignaturePropertyType",false]],"SignaturePropertyType":[["Target","Target,attr","AnyURI",false],["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo,omitempty","KeyInfoType",false],["Object","http://www.w3.org/2000/09/xmldsig# Object,omitempty","ObjectType",true]],"SignatureValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureValue","string",false],["Content","","SignatureValueType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfo":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignedInfo","string",false],["Content","","SignedInfoType",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","CanonicalizationMethodType",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignatureMethodType",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference,omitempty","ReferenceType",true]],"Transform":[["XMLName","http://www.w3.org/2000/09/xmldsig# Transform","string",false],["Content","","TransformType",false]],"TransformType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"Transforms":[["XMLName","http://www.w3.org/2000/09/xmldsig# Transforms","string",false],["Content","","TransformsType",false]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509Data":[["XMLName","http://www.w3.org/2000/09/xmldsig# X509Data","string",false],["Content","","X509DataType",false]],"X509DataType":[["InnerXML",",innerxml","string",false]],"X509IssuerSerialType":[["X509IssuerName","http://www.w3.org/2000/09/xmldsig# X509IssuerName","String",false],["X509SerialNumber","http://www.w3.org/2000/09/xmldsig# X509SerialNumber","Integer",false]]}"##;
