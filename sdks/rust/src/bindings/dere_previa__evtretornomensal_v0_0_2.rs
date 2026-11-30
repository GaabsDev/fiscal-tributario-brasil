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
pub type Integer = std::string::String;
pub type String = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalIdeContrib {
    pub NrInsc: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalIdeContrib {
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
pub struct DeREContentEvtRetornoMensalIdeStatusOcorrencias {
    pub Codigo: std::string::String,
    pub Descricao: std::string::String,
    pub Tipo: std::string::String,
    pub Localizacao: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalIdeStatusOcorrencias {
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
pub struct DeREContentEvtRetornoMensalIdeStatus {
    pub CdRetorno: std::string::String,
    pub DescRetorno: std::string::String,
    pub Ocorrencias: std::vec::Vec<DeREContentEvtRetornoMensalIdeStatusOcorrencias>,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalIdeStatus {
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
pub struct DeREContentEvtRetornoMensalInfoRecEv {
    pub NrRecibo: std::option::Option<std::boxed::Box<std::string::String>>,
    pub SeqEvento: std::option::Option<std::boxed::Box<std::string::String>>,
    pub ProtocoloLote: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DhRecepcao: std::string::String,
    pub DhProcess: std::string::String,
    pub TpEv: std::string::String,
    pub Hash: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoRecEv {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NrRecibo: crate::XmlValue::read_value(&_value["NrRecibo"])?,
            SeqEvento: crate::XmlValue::read_value(&_value["SeqEvento"])?,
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
        fields.insert("SeqEvento".to_owned(), crate::XmlValue::write_value(&self.SeqEvento));
        fields.insert("ProtocoloLote".to_owned(), crate::XmlValue::write_value(&self.ProtocoloLote));
        fields.insert("DhRecepcao".to_owned(), crate::XmlValue::write_value(&self.DhRecepcao));
        fields.insert("DhProcess".to_owned(), crate::XmlValue::write_value(&self.DhProcess));
        fields.insert("TpEv".to_owned(), crate::XmlValue::write_value(&self.TpEv));
        fields.insert("Hash".to_owned(), crate::XmlValue::write_value(&self.Hash));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoIdePeriodo {
    pub PerApur: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoIdePeriodo {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PerApur: crate::XmlValue::read_value(&_value["PerApur"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PerApur".to_owned(), crate::XmlValue::write_value(&self.PerApur));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoAdic {
    pub NrReciboBalancete: std::string::String,
    pub NrReciboAplicFin: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NrReciboRelDedu: std::vec::Vec<std::string::String>,
    pub NrReciboOperTitPub: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoAdic {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NrReciboBalancete: crate::XmlValue::read_value(&_value["NrReciboBalancete"])?,
            NrReciboAplicFin: crate::XmlValue::read_value(&_value["NrReciboAplicFin"])?,
            NrReciboRelDedu: crate::XmlValue::read_value(&_value["NrReciboRelDedu"])?,
            NrReciboOperTitPub: crate::XmlValue::read_value(&_value["NrReciboOperTitPub"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NrReciboBalancete".to_owned(), crate::XmlValue::write_value(&self.NrReciboBalancete));
        fields.insert("NrReciboAplicFin".to_owned(), crate::XmlValue::write_value(&self.NrReciboAplicFin));
        fields.insert("NrReciboRelDedu".to_owned(), crate::XmlValue::write_value(&self.NrReciboRelDedu));
        fields.insert("NrReciboOperTitPub".to_owned(), crate::XmlValue::write_value(&self.NrReciboOperTitPub));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGCoeficientes {
    pub PRateioDespCapt: std::option::Option<std::boxed::Box<std::string::String>>,
    pub PRevDedAtoCoop: std::option::Option<std::boxed::Box<std::string::String>>,
    pub PExportIaV: std::option::Option<std::boxed::Box<std::string::String>>,
    pub PExportVI: std::option::Option<std::boxed::Box<std::string::String>>,
    pub PExportIX: std::option::Option<std::boxed::Box<std::string::String>>,
    pub PExportXI: std::option::Option<std::boxed::Box<std::string::String>>,
    pub PExportXIII: std::option::Option<std::boxed::Box<std::string::String>>,
    pub PExportXIV: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGCoeficientes {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PRateioDespCapt: crate::XmlValue::read_value(&_value["PRateioDespCapt"])?,
            PRevDedAtoCoop: crate::XmlValue::read_value(&_value["PRevDedAtoCoop"])?,
            PExportIaV: crate::XmlValue::read_value(&_value["PExportIaV"])?,
            PExportVI: crate::XmlValue::read_value(&_value["PExportVI"])?,
            PExportIX: crate::XmlValue::read_value(&_value["PExportIX"])?,
            PExportXI: crate::XmlValue::read_value(&_value["PExportXI"])?,
            PExportXIII: crate::XmlValue::read_value(&_value["PExportXIII"])?,
            PExportXIV: crate::XmlValue::read_value(&_value["PExportXIV"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PRateioDespCapt".to_owned(), crate::XmlValue::write_value(&self.PRateioDespCapt));
        fields.insert("PRevDedAtoCoop".to_owned(), crate::XmlValue::write_value(&self.PRevDedAtoCoop));
        fields.insert("PExportIaV".to_owned(), crate::XmlValue::write_value(&self.PExportIaV));
        fields.insert("PExportVI".to_owned(), crate::XmlValue::write_value(&self.PExportVI));
        fields.insert("PExportIX".to_owned(), crate::XmlValue::write_value(&self.PExportIX));
        fields.insert("PExportXI".to_owned(), crate::XmlValue::write_value(&self.PExportXI));
        fields.insert("PExportXIII".to_owned(), crate::XmlValue::write_value(&self.PExportXIII));
        fields.insert("PExportXIV".to_owned(), crate::XmlValue::write_value(&self.PExportXIV));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCIBS {
    pub VBCIBS: std::string::String,
    pub VBCNIBS: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VDedBCN: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VBCApurIBS: std::string::String,
    pub PIBSMun: std::string::String,
    pub VIBSMun: std::string::String,
    pub PIBSUF: std::string::String,
    pub VIBSUF: std::string::String,
    pub PIBS: std::string::String,
    pub VIBSTot: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCIBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCIBS: crate::XmlValue::read_value(&_value["VBCIBS"])?,
            VBCNIBS: crate::XmlValue::read_value(&_value["VBCNIBS"])?,
            VDedBCN: crate::XmlValue::read_value(&_value["VDedBCN"])?,
            VBCApurIBS: crate::XmlValue::read_value(&_value["VBCApurIBS"])?,
            PIBSMun: crate::XmlValue::read_value(&_value["PIBSMun"])?,
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
            PIBSUF: crate::XmlValue::read_value(&_value["PIBSUF"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
            PIBS: crate::XmlValue::read_value(&_value["PIBS"])?,
            VIBSTot: crate::XmlValue::read_value(&_value["VIBSTot"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCIBS".to_owned(), crate::XmlValue::write_value(&self.VBCIBS));
        fields.insert("VBCNIBS".to_owned(), crate::XmlValue::write_value(&self.VBCNIBS));
        fields.insert("VDedBCN".to_owned(), crate::XmlValue::write_value(&self.VDedBCN));
        fields.insert("VBCApurIBS".to_owned(), crate::XmlValue::write_value(&self.VBCApurIBS));
        fields.insert("PIBSMun".to_owned(), crate::XmlValue::write_value(&self.PIBSMun));
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        fields.insert("PIBSUF".to_owned(), crate::XmlValue::write_value(&self.PIBSUF));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        fields.insert("PIBS".to_owned(), crate::XmlValue::write_value(&self.PIBS));
        fields.insert("VIBSTot".to_owned(), crate::XmlValue::write_value(&self.VIBSTot));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCCBS {
    pub VBCCBS: std::string::String,
    pub VBCNCBS: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VDedBCN: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VBCApurCBS: std::string::String,
    pub PCBS: std::string::String,
    pub VCBS: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCCBS: crate::XmlValue::read_value(&_value["VBCCBS"])?,
            VBCNCBS: crate::XmlValue::read_value(&_value["VBCNCBS"])?,
            VDedBCN: crate::XmlValue::read_value(&_value["VDedBCN"])?,
            VBCApurCBS: crate::XmlValue::read_value(&_value["VBCApurCBS"])?,
            PCBS: crate::XmlValue::read_value(&_value["PCBS"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCCBS".to_owned(), crate::XmlValue::write_value(&self.VBCCBS));
        fields.insert("VBCNCBS".to_owned(), crate::XmlValue::write_value(&self.VBCNCBS));
        fields.insert("VDedBCN".to_owned(), crate::XmlValue::write_value(&self.VDedBCN));
        fields.insert("VBCApurCBS".to_owned(), crate::XmlValue::write_value(&self.VBCApurCBS));
        fields.insert("PCBS".to_owned(), crate::XmlValue::write_value(&self.PCBS));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBSDetBCN {
    pub CodBCN: std::string::String,
    pub PerOrigem: std::string::String,
    pub VOrigemIni: std::string::String,
    pub VSaldoAnt: std::string::String,
    pub VUtilPer: std::string::String,
    pub VSaldoFinal: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBSDetBCN {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CodBCN: crate::XmlValue::read_value(&_value["CodBCN"])?,
            PerOrigem: crate::XmlValue::read_value(&_value["PerOrigem"])?,
            VOrigemIni: crate::XmlValue::read_value(&_value["VOrigemIni"])?,
            VSaldoAnt: crate::XmlValue::read_value(&_value["VSaldoAnt"])?,
            VUtilPer: crate::XmlValue::read_value(&_value["VUtilPer"])?,
            VSaldoFinal: crate::XmlValue::read_value(&_value["VSaldoFinal"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CodBCN".to_owned(), crate::XmlValue::write_value(&self.CodBCN));
        fields.insert("PerOrigem".to_owned(), crate::XmlValue::write_value(&self.PerOrigem));
        fields.insert("VOrigemIni".to_owned(), crate::XmlValue::write_value(&self.VOrigemIni));
        fields.insert("VSaldoAnt".to_owned(), crate::XmlValue::write_value(&self.VSaldoAnt));
        fields.insert("VUtilPer".to_owned(), crate::XmlValue::write_value(&self.VUtilPer));
        fields.insert("VSaldoFinal".to_owned(), crate::XmlValue::write_value(&self.VSaldoFinal));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBS {
    pub CodBCNRaiz: std::string::String,
    pub VSaldoAnt: std::string::String,
    pub VUtilPer: std::string::String,
    pub VSaldoFinal: std::string::String,
    pub QtdOrigens: std::string::String,
    pub DetBCN: std::vec::Vec<DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBSDetBCN>,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CodBCNRaiz: crate::XmlValue::read_value(&_value["CodBCNRaiz"])?,
            VSaldoAnt: crate::XmlValue::read_value(&_value["VSaldoAnt"])?,
            VUtilPer: crate::XmlValue::read_value(&_value["VUtilPer"])?,
            VSaldoFinal: crate::XmlValue::read_value(&_value["VSaldoFinal"])?,
            QtdOrigens: crate::XmlValue::read_value(&_value["QtdOrigens"])?,
            DetBCN: crate::XmlValue::read_value(&_value["DetBCN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CodBCNRaiz".to_owned(), crate::XmlValue::write_value(&self.CodBCNRaiz));
        fields.insert("VSaldoAnt".to_owned(), crate::XmlValue::write_value(&self.VSaldoAnt));
        fields.insert("VUtilPer".to_owned(), crate::XmlValue::write_value(&self.VUtilPer));
        fields.insert("VSaldoFinal".to_owned(), crate::XmlValue::write_value(&self.VSaldoFinal));
        fields.insert("QtdOrigens".to_owned(), crate::XmlValue::write_value(&self.QtdOrigens));
        fields.insert("DetBCN".to_owned(), crate::XmlValue::write_value(&self.DetBCN));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBSDetBCN {
    pub CodBCN: std::string::String,
    pub PerOrigem: std::string::String,
    pub VOrigemIni: std::string::String,
    pub VSaldoAnt: std::string::String,
    pub VUtilPer: std::string::String,
    pub VSaldoFinal: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBSDetBCN {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CodBCN: crate::XmlValue::read_value(&_value["CodBCN"])?,
            PerOrigem: crate::XmlValue::read_value(&_value["PerOrigem"])?,
            VOrigemIni: crate::XmlValue::read_value(&_value["VOrigemIni"])?,
            VSaldoAnt: crate::XmlValue::read_value(&_value["VSaldoAnt"])?,
            VUtilPer: crate::XmlValue::read_value(&_value["VUtilPer"])?,
            VSaldoFinal: crate::XmlValue::read_value(&_value["VSaldoFinal"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CodBCN".to_owned(), crate::XmlValue::write_value(&self.CodBCN));
        fields.insert("PerOrigem".to_owned(), crate::XmlValue::write_value(&self.PerOrigem));
        fields.insert("VOrigemIni".to_owned(), crate::XmlValue::write_value(&self.VOrigemIni));
        fields.insert("VSaldoAnt".to_owned(), crate::XmlValue::write_value(&self.VSaldoAnt));
        fields.insert("VUtilPer".to_owned(), crate::XmlValue::write_value(&self.VUtilPer));
        fields.insert("VSaldoFinal".to_owned(), crate::XmlValue::write_value(&self.VSaldoFinal));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBS {
    pub CodBCNRaiz: std::string::String,
    pub VSaldoAnt: std::string::String,
    pub VUtilPer: std::string::String,
    pub VSaldoFinal: std::string::String,
    pub QtdOrigens: std::string::String,
    pub DetBCN: std::vec::Vec<DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBSDetBCN>,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CodBCNRaiz: crate::XmlValue::read_value(&_value["CodBCNRaiz"])?,
            VSaldoAnt: crate::XmlValue::read_value(&_value["VSaldoAnt"])?,
            VUtilPer: crate::XmlValue::read_value(&_value["VUtilPer"])?,
            VSaldoFinal: crate::XmlValue::read_value(&_value["VSaldoFinal"])?,
            QtdOrigens: crate::XmlValue::read_value(&_value["QtdOrigens"])?,
            DetBCN: crate::XmlValue::read_value(&_value["DetBCN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CodBCNRaiz".to_owned(), crate::XmlValue::write_value(&self.CodBCNRaiz));
        fields.insert("VSaldoAnt".to_owned(), crate::XmlValue::write_value(&self.VSaldoAnt));
        fields.insert("VUtilPer".to_owned(), crate::XmlValue::write_value(&self.VUtilPer));
        fields.insert("VSaldoFinal".to_owned(), crate::XmlValue::write_value(&self.VSaldoFinal));
        fields.insert("QtdOrigens".to_owned(), crate::XmlValue::write_value(&self.QtdOrigens));
        fields.insert("DetBCN".to_owned(), crate::XmlValue::write_value(&self.DetBCN));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCN {
    pub GBCNIBS: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBS,
    pub GBCNCBS: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBS,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCN {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GBCNIBS: crate::XmlValue::read_value(&_value["GBCNIBS"])?,
            GBCNCBS: crate::XmlValue::read_value(&_value["GBCNCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GBCNIBS".to_owned(), crate::XmlValue::write_value(&self.GBCNIBS));
        fields.insert("GBCNCBS".to_owned(), crate::XmlValue::write_value(&self.GBCNCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBC {
    pub CodBC: std::string::String,
    pub XDetBC: std::string::String,
    pub GCoeficientes: std::option::Option<std::boxed::Box<DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGCoeficientes>>,
    pub MemoriaCalculo: std::string::String,
    pub GBCIBS: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCIBS,
    pub GBCCBS: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCCBS,
    pub InfoBCN: std::option::Option<std::boxed::Box<DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCN>>,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBC {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CodBC: crate::XmlValue::read_value(&_value["CodBC"])?,
            XDetBC: crate::XmlValue::read_value(&_value["XDetBC"])?,
            GCoeficientes: crate::XmlValue::read_value(&_value["GCoeficientes"])?,
            MemoriaCalculo: crate::XmlValue::read_value(&_value["MemoriaCalculo"])?,
            GBCIBS: crate::XmlValue::read_value(&_value["GBCIBS"])?,
            GBCCBS: crate::XmlValue::read_value(&_value["GBCCBS"])?,
            InfoBCN: crate::XmlValue::read_value(&_value["InfoBCN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CodBC".to_owned(), crate::XmlValue::write_value(&self.CodBC));
        fields.insert("XDetBC".to_owned(), crate::XmlValue::write_value(&self.XDetBC));
        fields.insert("GCoeficientes".to_owned(), crate::XmlValue::write_value(&self.GCoeficientes));
        fields.insert("MemoriaCalculo".to_owned(), crate::XmlValue::write_value(&self.MemoriaCalculo));
        fields.insert("GBCIBS".to_owned(), crate::XmlValue::write_value(&self.GBCIBS));
        fields.insert("GBCCBS".to_owned(), crate::XmlValue::write_value(&self.GBCCBS));
        fields.insert("InfoBCN".to_owned(), crate::XmlValue::write_value(&self.InfoBCN));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroTotalTributos {
    pub VIBSMun: std::string::String,
    pub VIBSUF: std::string::String,
    pub VIBSTot: std::string::String,
    pub VCBS: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroTotalTributos {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
            VIBSTot: crate::XmlValue::read_value(&_value["VIBSTot"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        fields.insert("VIBSTot".to_owned(), crate::XmlValue::write_value(&self.VIBSTot));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiro {
    pub DetBC: std::vec::Vec<DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBC>,
    pub TotalTributos: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroTotalTributos,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            DetBC: crate::XmlValue::read_value(&_value["DetBC"])?,
            TotalTributos: crate::XmlValue::read_value(&_value["TotalTributos"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("DetBC".to_owned(), crate::XmlValue::write_value(&self.DetBC));
        fields.insert("TotalTributos".to_owned(), crate::XmlValue::write_value(&self.TotalTributos));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCIBS {
    pub VBCIBS: std::string::String,
    pub VBCNIBS: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VDedBCN: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VBCApurIBS: std::string::String,
    pub PIBSMun: std::string::String,
    pub VIBSMun: std::string::String,
    pub PIBSUF: std::string::String,
    pub VIBSUF: std::string::String,
    pub PIBS: std::string::String,
    pub VIBSTot: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCIBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCIBS: crate::XmlValue::read_value(&_value["VBCIBS"])?,
            VBCNIBS: crate::XmlValue::read_value(&_value["VBCNIBS"])?,
            VDedBCN: crate::XmlValue::read_value(&_value["VDedBCN"])?,
            VBCApurIBS: crate::XmlValue::read_value(&_value["VBCApurIBS"])?,
            PIBSMun: crate::XmlValue::read_value(&_value["PIBSMun"])?,
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
            PIBSUF: crate::XmlValue::read_value(&_value["PIBSUF"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
            PIBS: crate::XmlValue::read_value(&_value["PIBS"])?,
            VIBSTot: crate::XmlValue::read_value(&_value["VIBSTot"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCIBS".to_owned(), crate::XmlValue::write_value(&self.VBCIBS));
        fields.insert("VBCNIBS".to_owned(), crate::XmlValue::write_value(&self.VBCNIBS));
        fields.insert("VDedBCN".to_owned(), crate::XmlValue::write_value(&self.VDedBCN));
        fields.insert("VBCApurIBS".to_owned(), crate::XmlValue::write_value(&self.VBCApurIBS));
        fields.insert("PIBSMun".to_owned(), crate::XmlValue::write_value(&self.PIBSMun));
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        fields.insert("PIBSUF".to_owned(), crate::XmlValue::write_value(&self.PIBSUF));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        fields.insert("PIBS".to_owned(), crate::XmlValue::write_value(&self.PIBS));
        fields.insert("VIBSTot".to_owned(), crate::XmlValue::write_value(&self.VIBSTot));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCCBS {
    pub VBCCBS: std::string::String,
    pub VBCNCBS: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VDedBCN: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VBCApurCBS: std::string::String,
    pub PCBS: std::string::String,
    pub VCBS: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCCBS: crate::XmlValue::read_value(&_value["VBCCBS"])?,
            VBCNCBS: crate::XmlValue::read_value(&_value["VBCNCBS"])?,
            VDedBCN: crate::XmlValue::read_value(&_value["VDedBCN"])?,
            VBCApurCBS: crate::XmlValue::read_value(&_value["VBCApurCBS"])?,
            PCBS: crate::XmlValue::read_value(&_value["PCBS"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCCBS".to_owned(), crate::XmlValue::write_value(&self.VBCCBS));
        fields.insert("VBCNCBS".to_owned(), crate::XmlValue::write_value(&self.VBCNCBS));
        fields.insert("VDedBCN".to_owned(), crate::XmlValue::write_value(&self.VDedBCN));
        fields.insert("VBCApurCBS".to_owned(), crate::XmlValue::write_value(&self.VBCApurCBS));
        fields.insert("PCBS".to_owned(), crate::XmlValue::write_value(&self.PCBS));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBSDetBCN {
    pub CodBCN: std::string::String,
    pub PerOrigem: std::string::String,
    pub VOrigemIni: std::string::String,
    pub VSaldoAnt: std::string::String,
    pub VUtilPer: std::string::String,
    pub VSaldoFinal: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBSDetBCN {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CodBCN: crate::XmlValue::read_value(&_value["CodBCN"])?,
            PerOrigem: crate::XmlValue::read_value(&_value["PerOrigem"])?,
            VOrigemIni: crate::XmlValue::read_value(&_value["VOrigemIni"])?,
            VSaldoAnt: crate::XmlValue::read_value(&_value["VSaldoAnt"])?,
            VUtilPer: crate::XmlValue::read_value(&_value["VUtilPer"])?,
            VSaldoFinal: crate::XmlValue::read_value(&_value["VSaldoFinal"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CodBCN".to_owned(), crate::XmlValue::write_value(&self.CodBCN));
        fields.insert("PerOrigem".to_owned(), crate::XmlValue::write_value(&self.PerOrigem));
        fields.insert("VOrigemIni".to_owned(), crate::XmlValue::write_value(&self.VOrigemIni));
        fields.insert("VSaldoAnt".to_owned(), crate::XmlValue::write_value(&self.VSaldoAnt));
        fields.insert("VUtilPer".to_owned(), crate::XmlValue::write_value(&self.VUtilPer));
        fields.insert("VSaldoFinal".to_owned(), crate::XmlValue::write_value(&self.VSaldoFinal));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBS {
    pub CodBCNRaiz: std::string::String,
    pub VSaldoAnt: std::string::String,
    pub VUtilPer: std::string::String,
    pub VSaldoFinal: std::string::String,
    pub QtdOrigens: std::string::String,
    pub DetBCN: std::vec::Vec<DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBSDetBCN>,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CodBCNRaiz: crate::XmlValue::read_value(&_value["CodBCNRaiz"])?,
            VSaldoAnt: crate::XmlValue::read_value(&_value["VSaldoAnt"])?,
            VUtilPer: crate::XmlValue::read_value(&_value["VUtilPer"])?,
            VSaldoFinal: crate::XmlValue::read_value(&_value["VSaldoFinal"])?,
            QtdOrigens: crate::XmlValue::read_value(&_value["QtdOrigens"])?,
            DetBCN: crate::XmlValue::read_value(&_value["DetBCN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CodBCNRaiz".to_owned(), crate::XmlValue::write_value(&self.CodBCNRaiz));
        fields.insert("VSaldoAnt".to_owned(), crate::XmlValue::write_value(&self.VSaldoAnt));
        fields.insert("VUtilPer".to_owned(), crate::XmlValue::write_value(&self.VUtilPer));
        fields.insert("VSaldoFinal".to_owned(), crate::XmlValue::write_value(&self.VSaldoFinal));
        fields.insert("QtdOrigens".to_owned(), crate::XmlValue::write_value(&self.QtdOrigens));
        fields.insert("DetBCN".to_owned(), crate::XmlValue::write_value(&self.DetBCN));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBSDetBCN {
    pub CodBCN: std::string::String,
    pub PerOrigem: std::string::String,
    pub VOrigemIni: std::string::String,
    pub VSaldoAnt: std::string::String,
    pub VUtilPer: std::string::String,
    pub VSaldoFinal: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBSDetBCN {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CodBCN: crate::XmlValue::read_value(&_value["CodBCN"])?,
            PerOrigem: crate::XmlValue::read_value(&_value["PerOrigem"])?,
            VOrigemIni: crate::XmlValue::read_value(&_value["VOrigemIni"])?,
            VSaldoAnt: crate::XmlValue::read_value(&_value["VSaldoAnt"])?,
            VUtilPer: crate::XmlValue::read_value(&_value["VUtilPer"])?,
            VSaldoFinal: crate::XmlValue::read_value(&_value["VSaldoFinal"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CodBCN".to_owned(), crate::XmlValue::write_value(&self.CodBCN));
        fields.insert("PerOrigem".to_owned(), crate::XmlValue::write_value(&self.PerOrigem));
        fields.insert("VOrigemIni".to_owned(), crate::XmlValue::write_value(&self.VOrigemIni));
        fields.insert("VSaldoAnt".to_owned(), crate::XmlValue::write_value(&self.VSaldoAnt));
        fields.insert("VUtilPer".to_owned(), crate::XmlValue::write_value(&self.VUtilPer));
        fields.insert("VSaldoFinal".to_owned(), crate::XmlValue::write_value(&self.VSaldoFinal));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBS {
    pub CodBCNRaiz: std::string::String,
    pub VSaldoAnt: std::string::String,
    pub VUtilPer: std::string::String,
    pub VSaldoFinal: std::string::String,
    pub QtdOrigens: std::string::String,
    pub DetBCN: std::vec::Vec<DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBSDetBCN>,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CodBCNRaiz: crate::XmlValue::read_value(&_value["CodBCNRaiz"])?,
            VSaldoAnt: crate::XmlValue::read_value(&_value["VSaldoAnt"])?,
            VUtilPer: crate::XmlValue::read_value(&_value["VUtilPer"])?,
            VSaldoFinal: crate::XmlValue::read_value(&_value["VSaldoFinal"])?,
            QtdOrigens: crate::XmlValue::read_value(&_value["QtdOrigens"])?,
            DetBCN: crate::XmlValue::read_value(&_value["DetBCN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CodBCNRaiz".to_owned(), crate::XmlValue::write_value(&self.CodBCNRaiz));
        fields.insert("VSaldoAnt".to_owned(), crate::XmlValue::write_value(&self.VSaldoAnt));
        fields.insert("VUtilPer".to_owned(), crate::XmlValue::write_value(&self.VUtilPer));
        fields.insert("VSaldoFinal".to_owned(), crate::XmlValue::write_value(&self.VSaldoFinal));
        fields.insert("QtdOrigens".to_owned(), crate::XmlValue::write_value(&self.QtdOrigens));
        fields.insert("DetBCN".to_owned(), crate::XmlValue::write_value(&self.DetBCN));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCN {
    pub GBCNIBS: DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBS,
    pub GBCNCBS: DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBS,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCN {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GBCNIBS: crate::XmlValue::read_value(&_value["GBCNIBS"])?,
            GBCNCBS: crate::XmlValue::read_value(&_value["GBCNCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GBCNIBS".to_owned(), crate::XmlValue::write_value(&self.GBCNIBS));
        fields.insert("GBCNCBS".to_owned(), crate::XmlValue::write_value(&self.GBCNCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBC {
    pub CodBC: std::string::String,
    pub XDetBC: std::string::String,
    pub MemoriaCalculo: std::string::String,
    pub GBCIBS: DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCIBS,
    pub GBCCBS: DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCCBS,
    pub InfoBCN: std::option::Option<std::boxed::Box<DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCN>>,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBC {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CodBC: crate::XmlValue::read_value(&_value["CodBC"])?,
            XDetBC: crate::XmlValue::read_value(&_value["XDetBC"])?,
            MemoriaCalculo: crate::XmlValue::read_value(&_value["MemoriaCalculo"])?,
            GBCIBS: crate::XmlValue::read_value(&_value["GBCIBS"])?,
            GBCCBS: crate::XmlValue::read_value(&_value["GBCCBS"])?,
            InfoBCN: crate::XmlValue::read_value(&_value["InfoBCN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CodBC".to_owned(), crate::XmlValue::write_value(&self.CodBC));
        fields.insert("XDetBC".to_owned(), crate::XmlValue::write_value(&self.XDetBC));
        fields.insert("MemoriaCalculo".to_owned(), crate::XmlValue::write_value(&self.MemoriaCalculo));
        fields.insert("GBCIBS".to_owned(), crate::XmlValue::write_value(&self.GBCIBS));
        fields.insert("GBCCBS".to_owned(), crate::XmlValue::write_value(&self.GBCCBS));
        fields.insert("InfoBCN".to_owned(), crate::XmlValue::write_value(&self.InfoBCN));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeTotalTributos {
    pub VIBSMun: std::string::String,
    pub VIBSUF: std::string::String,
    pub VIBSTot: std::string::String,
    pub VCBS: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeTotalTributos {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
            VIBSTot: crate::XmlValue::read_value(&_value["VIBSTot"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        fields.insert("VIBSTot".to_owned(), crate::XmlValue::write_value(&self.VIBSTot));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotSaude {
    pub DetBC: std::vec::Vec<DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBC>,
    pub TotalTributos: DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeTotalTributos,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotSaude {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            DetBC: crate::XmlValue::read_value(&_value["DetBC"])?,
            TotalTributos: crate::XmlValue::read_value(&_value["TotalTributos"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("DetBC".to_owned(), crate::XmlValue::write_value(&self.DetBC));
        fields.insert("TotalTributos".to_owned(), crate::XmlValue::write_value(&self.TotalTributos));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGCoeficientes {
    pub PExportProg: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGCoeficientes {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PExportProg: crate::XmlValue::read_value(&_value["PExportProg"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PExportProg".to_owned(), crate::XmlValue::write_value(&self.PExportProg));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIBS {
    pub VBCIBS: std::string::String,
    pub VBCNIBS: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VDedBCN: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VBCApurIBS: std::string::String,
    pub PIBSMun: std::string::String,
    pub VIBSMun: std::string::String,
    pub PIBSUF: std::string::String,
    pub VIBSUF: std::string::String,
    pub PIBS: std::string::String,
    pub VIBSTot: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCIBS: crate::XmlValue::read_value(&_value["VBCIBS"])?,
            VBCNIBS: crate::XmlValue::read_value(&_value["VBCNIBS"])?,
            VDedBCN: crate::XmlValue::read_value(&_value["VDedBCN"])?,
            VBCApurIBS: crate::XmlValue::read_value(&_value["VBCApurIBS"])?,
            PIBSMun: crate::XmlValue::read_value(&_value["PIBSMun"])?,
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
            PIBSUF: crate::XmlValue::read_value(&_value["PIBSUF"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
            PIBS: crate::XmlValue::read_value(&_value["PIBS"])?,
            VIBSTot: crate::XmlValue::read_value(&_value["VIBSTot"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCIBS".to_owned(), crate::XmlValue::write_value(&self.VBCIBS));
        fields.insert("VBCNIBS".to_owned(), crate::XmlValue::write_value(&self.VBCNIBS));
        fields.insert("VDedBCN".to_owned(), crate::XmlValue::write_value(&self.VDedBCN));
        fields.insert("VBCApurIBS".to_owned(), crate::XmlValue::write_value(&self.VBCApurIBS));
        fields.insert("PIBSMun".to_owned(), crate::XmlValue::write_value(&self.PIBSMun));
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        fields.insert("PIBSUF".to_owned(), crate::XmlValue::write_value(&self.PIBSUF));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        fields.insert("PIBS".to_owned(), crate::XmlValue::write_value(&self.PIBS));
        fields.insert("VIBSTot".to_owned(), crate::XmlValue::write_value(&self.VIBSTot));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCCBS {
    pub VBCCBS: std::string::String,
    pub VBCNCBS: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VDedBCN: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VBCApurCBS: std::string::String,
    pub PCBS: std::string::String,
    pub VCBS: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCCBS: crate::XmlValue::read_value(&_value["VBCCBS"])?,
            VBCNCBS: crate::XmlValue::read_value(&_value["VBCNCBS"])?,
            VDedBCN: crate::XmlValue::read_value(&_value["VDedBCN"])?,
            VBCApurCBS: crate::XmlValue::read_value(&_value["VBCApurCBS"])?,
            PCBS: crate::XmlValue::read_value(&_value["PCBS"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCCBS".to_owned(), crate::XmlValue::write_value(&self.VBCCBS));
        fields.insert("VBCNCBS".to_owned(), crate::XmlValue::write_value(&self.VBCNCBS));
        fields.insert("VDedBCN".to_owned(), crate::XmlValue::write_value(&self.VDedBCN));
        fields.insert("VBCApurCBS".to_owned(), crate::XmlValue::write_value(&self.VBCApurCBS));
        fields.insert("PCBS".to_owned(), crate::XmlValue::write_value(&self.PCBS));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIS {
    pub VBCIS: std::string::String,
    pub VBCApurIS: std::string::String,
    pub PIS: std::string::String,
    pub VIS: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCIS: crate::XmlValue::read_value(&_value["VBCIS"])?,
            VBCApurIS: crate::XmlValue::read_value(&_value["VBCApurIS"])?,
            PIS: crate::XmlValue::read_value(&_value["PIS"])?,
            VIS: crate::XmlValue::read_value(&_value["VIS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCIS".to_owned(), crate::XmlValue::write_value(&self.VBCIS));
        fields.insert("VBCApurIS".to_owned(), crate::XmlValue::write_value(&self.VBCApurIS));
        fields.insert("PIS".to_owned(), crate::XmlValue::write_value(&self.PIS));
        fields.insert("VIS".to_owned(), crate::XmlValue::write_value(&self.VIS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBSDetBCN {
    pub CodBCN: std::string::String,
    pub PerOrigem: std::string::String,
    pub VOrigemIni: std::string::String,
    pub VSaldoAnt: std::string::String,
    pub VUtilPer: std::string::String,
    pub VSaldoFinal: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBSDetBCN {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CodBCN: crate::XmlValue::read_value(&_value["CodBCN"])?,
            PerOrigem: crate::XmlValue::read_value(&_value["PerOrigem"])?,
            VOrigemIni: crate::XmlValue::read_value(&_value["VOrigemIni"])?,
            VSaldoAnt: crate::XmlValue::read_value(&_value["VSaldoAnt"])?,
            VUtilPer: crate::XmlValue::read_value(&_value["VUtilPer"])?,
            VSaldoFinal: crate::XmlValue::read_value(&_value["VSaldoFinal"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CodBCN".to_owned(), crate::XmlValue::write_value(&self.CodBCN));
        fields.insert("PerOrigem".to_owned(), crate::XmlValue::write_value(&self.PerOrigem));
        fields.insert("VOrigemIni".to_owned(), crate::XmlValue::write_value(&self.VOrigemIni));
        fields.insert("VSaldoAnt".to_owned(), crate::XmlValue::write_value(&self.VSaldoAnt));
        fields.insert("VUtilPer".to_owned(), crate::XmlValue::write_value(&self.VUtilPer));
        fields.insert("VSaldoFinal".to_owned(), crate::XmlValue::write_value(&self.VSaldoFinal));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBS {
    pub CodBCNRaiz: std::string::String,
    pub VSaldoAnt: std::string::String,
    pub VUtilPer: std::string::String,
    pub VSaldoFinal: std::string::String,
    pub QtdOrigens: std::string::String,
    pub DetBCN: std::vec::Vec<DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBSDetBCN>,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CodBCNRaiz: crate::XmlValue::read_value(&_value["CodBCNRaiz"])?,
            VSaldoAnt: crate::XmlValue::read_value(&_value["VSaldoAnt"])?,
            VUtilPer: crate::XmlValue::read_value(&_value["VUtilPer"])?,
            VSaldoFinal: crate::XmlValue::read_value(&_value["VSaldoFinal"])?,
            QtdOrigens: crate::XmlValue::read_value(&_value["QtdOrigens"])?,
            DetBCN: crate::XmlValue::read_value(&_value["DetBCN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CodBCNRaiz".to_owned(), crate::XmlValue::write_value(&self.CodBCNRaiz));
        fields.insert("VSaldoAnt".to_owned(), crate::XmlValue::write_value(&self.VSaldoAnt));
        fields.insert("VUtilPer".to_owned(), crate::XmlValue::write_value(&self.VUtilPer));
        fields.insert("VSaldoFinal".to_owned(), crate::XmlValue::write_value(&self.VSaldoFinal));
        fields.insert("QtdOrigens".to_owned(), crate::XmlValue::write_value(&self.QtdOrigens));
        fields.insert("DetBCN".to_owned(), crate::XmlValue::write_value(&self.DetBCN));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBSDetBCN {
    pub CodBCN: std::string::String,
    pub PerOrigem: std::string::String,
    pub VOrigemIni: std::string::String,
    pub VSaldoAnt: std::string::String,
    pub VUtilPer: std::string::String,
    pub VSaldoFinal: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBSDetBCN {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CodBCN: crate::XmlValue::read_value(&_value["CodBCN"])?,
            PerOrigem: crate::XmlValue::read_value(&_value["PerOrigem"])?,
            VOrigemIni: crate::XmlValue::read_value(&_value["VOrigemIni"])?,
            VSaldoAnt: crate::XmlValue::read_value(&_value["VSaldoAnt"])?,
            VUtilPer: crate::XmlValue::read_value(&_value["VUtilPer"])?,
            VSaldoFinal: crate::XmlValue::read_value(&_value["VSaldoFinal"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CodBCN".to_owned(), crate::XmlValue::write_value(&self.CodBCN));
        fields.insert("PerOrigem".to_owned(), crate::XmlValue::write_value(&self.PerOrigem));
        fields.insert("VOrigemIni".to_owned(), crate::XmlValue::write_value(&self.VOrigemIni));
        fields.insert("VSaldoAnt".to_owned(), crate::XmlValue::write_value(&self.VSaldoAnt));
        fields.insert("VUtilPer".to_owned(), crate::XmlValue::write_value(&self.VUtilPer));
        fields.insert("VSaldoFinal".to_owned(), crate::XmlValue::write_value(&self.VSaldoFinal));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBS {
    pub CodBCNRaiz: std::string::String,
    pub VSaldoAnt: std::string::String,
    pub VUtilPer: std::string::String,
    pub VSaldoFinal: std::string::String,
    pub QtdOrigens: std::string::String,
    pub DetBCN: std::vec::Vec<DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBSDetBCN>,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CodBCNRaiz: crate::XmlValue::read_value(&_value["CodBCNRaiz"])?,
            VSaldoAnt: crate::XmlValue::read_value(&_value["VSaldoAnt"])?,
            VUtilPer: crate::XmlValue::read_value(&_value["VUtilPer"])?,
            VSaldoFinal: crate::XmlValue::read_value(&_value["VSaldoFinal"])?,
            QtdOrigens: crate::XmlValue::read_value(&_value["QtdOrigens"])?,
            DetBCN: crate::XmlValue::read_value(&_value["DetBCN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CodBCNRaiz".to_owned(), crate::XmlValue::write_value(&self.CodBCNRaiz));
        fields.insert("VSaldoAnt".to_owned(), crate::XmlValue::write_value(&self.VSaldoAnt));
        fields.insert("VUtilPer".to_owned(), crate::XmlValue::write_value(&self.VUtilPer));
        fields.insert("VSaldoFinal".to_owned(), crate::XmlValue::write_value(&self.VSaldoFinal));
        fields.insert("QtdOrigens".to_owned(), crate::XmlValue::write_value(&self.QtdOrigens));
        fields.insert("DetBCN".to_owned(), crate::XmlValue::write_value(&self.DetBCN));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCN {
    pub GBCNIBS: DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBS,
    pub GBCNCBS: DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBS,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCN {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GBCNIBS: crate::XmlValue::read_value(&_value["GBCNIBS"])?,
            GBCNCBS: crate::XmlValue::read_value(&_value["GBCNCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GBCNIBS".to_owned(), crate::XmlValue::write_value(&self.GBCNIBS));
        fields.insert("GBCNCBS".to_owned(), crate::XmlValue::write_value(&self.GBCNCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBC {
    pub CodBC: std::string::String,
    pub XDetBC: std::string::String,
    pub GCoeficientes: std::option::Option<std::boxed::Box<DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGCoeficientes>>,
    pub MemoriaCalculo: std::string::String,
    pub GBCIBS: DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIBS,
    pub GBCCBS: DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCCBS,
    pub GBCIS: DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIS,
    pub InfoBCN: std::option::Option<std::boxed::Box<DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCN>>,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBC {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CodBC: crate::XmlValue::read_value(&_value["CodBC"])?,
            XDetBC: crate::XmlValue::read_value(&_value["XDetBC"])?,
            GCoeficientes: crate::XmlValue::read_value(&_value["GCoeficientes"])?,
            MemoriaCalculo: crate::XmlValue::read_value(&_value["MemoriaCalculo"])?,
            GBCIBS: crate::XmlValue::read_value(&_value["GBCIBS"])?,
            GBCCBS: crate::XmlValue::read_value(&_value["GBCCBS"])?,
            GBCIS: crate::XmlValue::read_value(&_value["GBCIS"])?,
            InfoBCN: crate::XmlValue::read_value(&_value["InfoBCN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CodBC".to_owned(), crate::XmlValue::write_value(&self.CodBC));
        fields.insert("XDetBC".to_owned(), crate::XmlValue::write_value(&self.XDetBC));
        fields.insert("GCoeficientes".to_owned(), crate::XmlValue::write_value(&self.GCoeficientes));
        fields.insert("MemoriaCalculo".to_owned(), crate::XmlValue::write_value(&self.MemoriaCalculo));
        fields.insert("GBCIBS".to_owned(), crate::XmlValue::write_value(&self.GBCIBS));
        fields.insert("GBCCBS".to_owned(), crate::XmlValue::write_value(&self.GBCCBS));
        fields.insert("GBCIS".to_owned(), crate::XmlValue::write_value(&self.GBCIS));
        fields.insert("InfoBCN".to_owned(), crate::XmlValue::write_value(&self.InfoBCN));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotProgTotalTributos {
    pub VIS: std::string::String,
    pub VIBSMun: std::string::String,
    pub VIBSUF: std::string::String,
    pub VIBSTot: std::string::String,
    pub VCBS: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotProgTotalTributos {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VIS: crate::XmlValue::read_value(&_value["VIS"])?,
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
            VIBSTot: crate::XmlValue::read_value(&_value["VIBSTot"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VIS".to_owned(), crate::XmlValue::write_value(&self.VIS));
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        fields.insert("VIBSTot".to_owned(), crate::XmlValue::write_value(&self.VIBSTot));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoInfoTotProg {
    pub DetBC: std::vec::Vec<DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBC>,
    pub TotalTributos: DeREContentEvtRetornoMensalInfoEventoInfoTotProgTotalTributos,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoInfoTotProg {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            DetBC: crate::XmlValue::read_value(&_value["DetBC"])?,
            TotalTributos: crate::XmlValue::read_value(&_value["TotalTributos"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("DetBC".to_owned(), crate::XmlValue::write_value(&self.DetBC));
        fields.insert("TotalTributos".to_owned(), crate::XmlValue::write_value(&self.TotalTributos));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEventoTotalTributosGeral {
    pub VIS: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VIBSMun: std::string::String,
    pub VIBSUF: std::string::String,
    pub VIBSTot: std::string::String,
    pub VCBS: std::string::String,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEventoTotalTributosGeral {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VIS: crate::XmlValue::read_value(&_value["VIS"])?,
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
            VIBSTot: crate::XmlValue::read_value(&_value["VIBSTot"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VIS".to_owned(), crate::XmlValue::write_value(&self.VIS));
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        fields.insert("VIBSTot".to_owned(), crate::XmlValue::write_value(&self.VIBSTot));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensalInfoEvento {
    pub IdePeriodo: DeREContentEvtRetornoMensalInfoEventoIdePeriodo,
    pub InfoAdic: DeREContentEvtRetornoMensalInfoEventoInfoAdic,
    pub InfoTotFinanceiro: std::option::Option<std::boxed::Box<DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiro>>,
    pub InfoTotSaude: std::option::Option<std::boxed::Box<DeREContentEvtRetornoMensalInfoEventoInfoTotSaude>>,
    pub InfoTotProg: std::option::Option<std::boxed::Box<DeREContentEvtRetornoMensalInfoEventoInfoTotProg>>,
    pub TotalTributosGeral: DeREContentEvtRetornoMensalInfoEventoTotalTributosGeral,
}
impl crate::XmlValue for DeREContentEvtRetornoMensalInfoEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IdePeriodo: crate::XmlValue::read_value(&_value["IdePeriodo"])?,
            InfoAdic: crate::XmlValue::read_value(&_value["InfoAdic"])?,
            InfoTotFinanceiro: crate::XmlValue::read_value(&_value["InfoTotFinanceiro"])?,
            InfoTotSaude: crate::XmlValue::read_value(&_value["InfoTotSaude"])?,
            InfoTotProg: crate::XmlValue::read_value(&_value["InfoTotProg"])?,
            TotalTributosGeral: crate::XmlValue::read_value(&_value["TotalTributosGeral"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IdePeriodo".to_owned(), crate::XmlValue::write_value(&self.IdePeriodo));
        fields.insert("InfoAdic".to_owned(), crate::XmlValue::write_value(&self.InfoAdic));
        fields.insert("InfoTotFinanceiro".to_owned(), crate::XmlValue::write_value(&self.InfoTotFinanceiro));
        fields.insert("InfoTotSaude".to_owned(), crate::XmlValue::write_value(&self.InfoTotSaude));
        fields.insert("InfoTotProg".to_owned(), crate::XmlValue::write_value(&self.InfoTotProg));
        fields.insert("TotalTributosGeral".to_owned(), crate::XmlValue::write_value(&self.TotalTributosGeral));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtRetornoMensal {
    pub ID: std::string::String,
    pub IdeContrib: DeREContentEvtRetornoMensalIdeContrib,
    pub IdeStatus: DeREContentEvtRetornoMensalIdeStatus,
    pub InfoRecEv: DeREContentEvtRetornoMensalInfoRecEv,
    pub InfoEvento: std::option::Option<std::boxed::Box<DeREContentEvtRetornoMensalInfoEvento>>,
}
impl crate::XmlValue for DeREContentEvtRetornoMensal {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            IdeContrib: crate::XmlValue::read_value(&_value["IdeContrib"])?,
            IdeStatus: crate::XmlValue::read_value(&_value["IdeStatus"])?,
            InfoRecEv: crate::XmlValue::read_value(&_value["InfoRecEv"])?,
            InfoEvento: crate::XmlValue::read_value(&_value["InfoEvento"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("IdeContrib".to_owned(), crate::XmlValue::write_value(&self.IdeContrib));
        fields.insert("IdeStatus".to_owned(), crate::XmlValue::write_value(&self.IdeStatus));
        fields.insert("InfoRecEv".to_owned(), crate::XmlValue::write_value(&self.InfoRecEv));
        fields.insert("InfoEvento".to_owned(), crate::XmlValue::write_value(&self.InfoEvento));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContent {
    pub EvtRetornoMensal: DeREContentEvtRetornoMensal,
    pub Signature: SignatureType,
}
impl crate::XmlValue for DeREContent {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            EvtRetornoMensal: crate::XmlValue::read_value(&_value["EvtRetornoMensal"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("EvtRetornoMensal".to_owned(), crate::XmlValue::write_value(&self.EvtRetornoMensal));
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
pub const XML_LAYOUTS_JSON: &str = r##"{"CanonicalizationMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","string",false],["Content","","CanonicalizationMethodType",false]],"CanonicalizationMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"DSAKeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# DSAKeyValue","string",false],["Content","","DSAKeyValueType",false]],"DSAKeyValueType":[["P","http://www.w3.org/2000/09/xmldsig# P,omitempty","CryptoBinary",false],["Q","http://www.w3.org/2000/09/xmldsig# Q,omitempty","CryptoBinary",false],["G","http://www.w3.org/2000/09/xmldsig# G,omitempty","CryptoBinary",false],["Y","http://www.w3.org/2000/09/xmldsig# Y","CryptoBinary",false],["J","http://www.w3.org/2000/09/xmldsig# J,omitempty","CryptoBinary",false],["Seed","http://www.w3.org/2000/09/xmldsig# Seed,omitempty","CryptoBinary",false],["PgenCounter","http://www.w3.org/2000/09/xmldsig# PgenCounter,omitempty","CryptoBinary",false]],"DeRE":[["XMLName","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 DeRE","string",false],["Content","","DeREContent",false]],"DeREContent":[["EvtRetornoMensal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 evtRetornoMensal","DeREContentEvtRetornoMensal",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"DeREContentEvtRetornoMensal":[["ID","id,attr","string",false],["IdeContrib","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 ideContrib","DeREContentEvtRetornoMensalIdeContrib",false],["IdeStatus","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 ideStatus","DeREContentEvtRetornoMensalIdeStatus",false],["InfoRecEv","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoRecEv","DeREContentEvtRetornoMensalInfoRecEv",false],["InfoEvento","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoEvento,omitempty","DeREContentEvtRetornoMensalInfoEvento",false]],"DeREContentEvtRetornoMensalIdeContrib":[["NrInsc","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrInsc","string",false]],"DeREContentEvtRetornoMensalIdeStatus":[["CdRetorno","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 cdRetorno","string",false],["DescRetorno","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 descRetorno","string",false],["Ocorrencias","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 ocorrencias,omitempty","DeREContentEvtRetornoMensalIdeStatusOcorrencias",true]],"DeREContentEvtRetornoMensalIdeStatusOcorrencias":[["Codigo","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codigo","string",false],["Descricao","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 descricao","string",false],["Tipo","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 tipo","string",false],["Localizacao","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 localizacao,omitempty","string",false]],"DeREContentEvtRetornoMensalInfoEvento":[["IdePeriodo","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 idePeriodo","DeREContentEvtRetornoMensalInfoEventoIdePeriodo",false],["InfoAdic","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoAdic","DeREContentEvtRetornoMensalInfoEventoInfoAdic",false],["InfoTotFinanceiro","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoTotFinanceiro,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiro",false],["InfoTotSaude","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoTotSaude,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotSaude",false],["InfoTotProg","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoTotProg,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotProg",false],["TotalTributosGeral","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 totalTributosGeral","DeREContentEvtRetornoMensalInfoEventoTotalTributosGeral",false]],"DeREContentEvtRetornoMensalInfoEventoIdePeriodo":[["PerApur","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perApur","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoAdic":[["NrReciboBalancete","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrReciboBalancete","string",false],["NrReciboAplicFin","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrReciboAplicFin,omitempty","string",false],["NrReciboRelDedu","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrReciboRelDedu,omitempty","string",true],["NrReciboOperTitPub","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrReciboOperTitPub,omitempty","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiro":[["DetBC","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBC,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBC",true],["TotalTributos","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 totalTributos","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroTotalTributos",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBC":[["CodBC","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBC","string",false],["XDetBC","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 xDetBC","string",false],["GCoeficientes","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gCoeficientes,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGCoeficientes",false],["MemoriaCalculo","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 memoriaCalculo","string",false],["GBCIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCIBS","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCIBS",false],["GBCCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCCBS","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCCBS",false],["InfoBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoBCN,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCN",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCCBS":[["VBCCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCCBS","string",false],["VBCNCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNCBS,omitempty","string",false],["VDedBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty","string",false],["VBCApurCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurCBS","string",false],["PCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pCBS","string",false],["VCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCIBS":[["VBCIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCIBS","string",false],["VBCNIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNIBS,omitempty","string",false],["VDedBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty","string",false],["VBCApurIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurIBS","string",false],["PIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSMun","string",false],["VIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun","string",false],["PIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSUF","string",false],["VIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF","string",false],["PIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBS","string",false],["VIBSTot","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGCoeficientes":[["PRateioDespCapt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pRateioDespCapt,omitempty","string",false],["PRevDedAtoCoop","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pRevDedAtoCoop,omitempty","string",false],["PExportIaV","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportIaV,omitempty","string",false],["PExportVI","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportVI,omitempty","string",false],["PExportIX","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportIX,omitempty","string",false],["PExportXI","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportXI,omitempty","string",false],["PExportXIII","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportXIII,omitempty","string",false],["PExportXIV","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportXIV,omitempty","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCN":[["GBCNIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNIBS","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBS",false],["GBCNCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNCBS","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBS",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBS":[["CodBCNRaiz","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false],["QtdOrigens","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens","string",false],["DetBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBSDetBCN",true]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBSDetBCN":[["CodBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN","string",false],["PerOrigem","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem","string",false],["VOrigemIni","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBS":[["CodBCNRaiz","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false],["QtdOrigens","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens","string",false],["DetBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBSDetBCN",true]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBSDetBCN":[["CodBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN","string",false],["PerOrigem","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem","string",false],["VOrigemIni","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroTotalTributos":[["VIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun","string",false],["VIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF","string",false],["VIBSTot","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot","string",false],["VCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProg":[["DetBC","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBC,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBC",true],["TotalTributos","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 totalTributos","DeREContentEvtRetornoMensalInfoEventoInfoTotProgTotalTributos",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBC":[["CodBC","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBC","string",false],["XDetBC","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 xDetBC","string",false],["GCoeficientes","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gCoeficientes,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGCoeficientes",false],["MemoriaCalculo","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 memoriaCalculo","string",false],["GBCIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCIBS","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIBS",false],["GBCCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCCBS","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCCBS",false],["GBCIS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCIS","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIS",false],["InfoBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoBCN,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCN",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCCBS":[["VBCCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCCBS","string",false],["VBCNCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNCBS,omitempty","string",false],["VDedBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty","string",false],["VBCApurCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurCBS","string",false],["PCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pCBS","string",false],["VCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIBS":[["VBCIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCIBS","string",false],["VBCNIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNIBS,omitempty","string",false],["VDedBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty","string",false],["VBCApurIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurIBS","string",false],["PIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSMun","string",false],["VIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun","string",false],["PIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSUF","string",false],["VIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF","string",false],["PIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBS","string",false],["VIBSTot","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIS":[["VBCIS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCIS","string",false],["VBCApurIS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurIS","string",false],["PIS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIS","string",false],["VIS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIS","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGCoeficientes":[["PExportProg","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportProg,omitempty","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCN":[["GBCNIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNIBS","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBS",false],["GBCNCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNCBS","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBS",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBS":[["CodBCNRaiz","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false],["QtdOrigens","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens","string",false],["DetBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBSDetBCN",true]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBSDetBCN":[["CodBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN","string",false],["PerOrigem","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem","string",false],["VOrigemIni","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBS":[["CodBCNRaiz","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false],["QtdOrigens","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens","string",false],["DetBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBSDetBCN",true]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBSDetBCN":[["CodBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN","string",false],["PerOrigem","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem","string",false],["VOrigemIni","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotProgTotalTributos":[["VIS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIS","string",false],["VIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun","string",false],["VIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF","string",false],["VIBSTot","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot","string",false],["VCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaude":[["DetBC","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBC,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBC",true],["TotalTributos","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 totalTributos","DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeTotalTributos",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBC":[["CodBC","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBC","string",false],["XDetBC","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 xDetBC","string",false],["MemoriaCalculo","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 memoriaCalculo","string",false],["GBCIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCIBS","DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCIBS",false],["GBCCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCCBS","DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCCBS",false],["InfoBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoBCN,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCN",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCCBS":[["VBCCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCCBS","string",false],["VBCNCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNCBS,omitempty","string",false],["VDedBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty","string",false],["VBCApurCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurCBS","string",false],["PCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pCBS","string",false],["VCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCIBS":[["VBCIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCIBS","string",false],["VBCNIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNIBS,omitempty","string",false],["VDedBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty","string",false],["VBCApurIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurIBS","string",false],["PIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSMun","string",false],["VIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun","string",false],["PIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSUF","string",false],["VIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF","string",false],["PIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBS","string",false],["VIBSTot","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCN":[["GBCNIBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNIBS","DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBS",false],["GBCNCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNCBS","DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBS",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBS":[["CodBCNRaiz","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false],["QtdOrigens","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens","string",false],["DetBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBSDetBCN",true]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBSDetBCN":[["CodBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN","string",false],["PerOrigem","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem","string",false],["VOrigemIni","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBS":[["CodBCNRaiz","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false],["QtdOrigens","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens","string",false],["DetBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty","DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBSDetBCN",true]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBSDetBCN":[["CodBCN","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN","string",false],["PerOrigem","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem","string",false],["VOrigemIni","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni","string",false],["VSaldoAnt","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt","string",false],["VUtilPer","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer","string",false],["VSaldoFinal","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal","string",false]],"DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeTotalTributos":[["VIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun","string",false],["VIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF","string",false],["VIBSTot","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot","string",false],["VCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS","string",false]],"DeREContentEvtRetornoMensalInfoEventoTotalTributosGeral":[["VIS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIS,omitempty","string",false],["VIBSMun","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun","string",false],["VIBSUF","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF","string",false],["VIBSTot","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot","string",false],["VCBS","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS","string",false]],"DeREContentEvtRetornoMensalInfoRecEv":[["NrRecibo","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrRecibo,omitempty","string",false],["SeqEvento","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 seqEvento,omitempty","string",false],["ProtocoloLote","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 protocoloLote,omitempty","string",false],["DhRecepcao","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 dhRecepcao","string",false],["DhProcess","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 dhProcess","string",false],["TpEv","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 tpEv","string",false],["Hash","http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 hash","string",false]],"DigestMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# DigestMethod","string",false],["Content","","DigestMethodType",false]],"DigestMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"DigestValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# DigestValue","string",false],["Value",",chardata","DigestValueType",false]],"KeyInfo":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyInfo","string",false],["Content","","KeyInfoType",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"KeyName":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyName","string",false],["Value",",chardata","String",false]],"KeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyValue","string",false],["Content","","KeyValueType",false]],"KeyValueType":[["InnerXML",",innerxml","string",false]],"Manifest":[["XMLName","http://www.w3.org/2000/09/xmldsig# Manifest","string",false],["Content","","ManifestType",false]],"ManifestType":[["ID","Id,attr,omitempty","ID",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference,omitempty","ReferenceType",true]],"MgmtData":[["XMLName","http://www.w3.org/2000/09/xmldsig# MgmtData","string",false],["Value",",chardata","String",false]],"Object":[["XMLName","http://www.w3.org/2000/09/xmldsig# Object","string",false],["Content","","ObjectType",false]],"ObjectType":[["ID","Id,attr,omitempty","ID",false],["MimeType","MimeType,attr,omitempty","String",false],["Encoding","Encoding,attr,omitempty","AnyURI",false],["InnerXML",",innerxml","string",false]],"PGPData":[["XMLName","http://www.w3.org/2000/09/xmldsig# PGPData","string",false],["Content","","PGPDataType",false]],"PGPDataType":[["InnerXML",",innerxml","string",false]],"RSAKeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# RSAKeyValue","string",false],["Content","","RSAKeyValueType",false]],"RSAKeyValueType":[["Modulus","http://www.w3.org/2000/09/xmldsig# Modulus","CryptoBinary",false],["Exponent","http://www.w3.org/2000/09/xmldsig# Exponent","CryptoBinary",false]],"Reference":[["XMLName","http://www.w3.org/2000/09/xmldsig# Reference","string",false],["Content","","ReferenceType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr,omitempty","AnyURI",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms,omitempty","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","DigestMethodType",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"RetrievalMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# RetrievalMethod","string",false],["Content","","RetrievalMethodType",false]],"RetrievalMethodType":[["URI","URI,attr,omitempty","AnyURI",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms,omitempty","TransformsType",false]],"SPKIData":[["XMLName","http://www.w3.org/2000/09/xmldsig# SPKIData","string",false],["Content","","SPKIDataType",false]],"SPKIDataType":[["InnerXML",",innerxml","string",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureMethod","string",false],["Content","","SignatureMethodType",false]],"SignatureMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"SignatureProperties":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureProperties","string",false],["Content","","SignaturePropertiesType",false]],"SignaturePropertiesType":[["ID","Id,attr,omitempty","ID",false],["SignatureProperty","http://www.w3.org/2000/09/xmldsig# SignatureProperty,omitempty","SignaturePropertyType",true]],"SignatureProperty":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureProperty","string",false],["Content","","SignaturePropertyType",false]],"SignaturePropertyType":[["Target","Target,attr","AnyURI",false],["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo,omitempty","KeyInfoType",false],["Object","http://www.w3.org/2000/09/xmldsig# Object,omitempty","ObjectType",true]],"SignatureValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureValue","string",false],["Content","","SignatureValueType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfo":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignedInfo","string",false],["Content","","SignedInfoType",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","CanonicalizationMethodType",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignatureMethodType",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference,omitempty","ReferenceType",true]],"Transform":[["XMLName","http://www.w3.org/2000/09/xmldsig# Transform","string",false],["Content","","TransformType",false]],"TransformType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"Transforms":[["XMLName","http://www.w3.org/2000/09/xmldsig# Transforms","string",false],["Content","","TransformsType",false]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509Data":[["XMLName","http://www.w3.org/2000/09/xmldsig# X509Data","string",false],["Content","","X509DataType",false]],"X509DataType":[["InnerXML",",innerxml","string",false]],"X509IssuerSerialType":[["X509IssuerName","http://www.w3.org/2000/09/xmldsig# X509IssuerName","String",false],["X509SerialNumber","http://www.w3.org/2000/09/xmldsig# X509SerialNumber","Integer",false]]}"##;
