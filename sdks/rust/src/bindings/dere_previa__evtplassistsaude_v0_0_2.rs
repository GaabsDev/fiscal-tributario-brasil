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
pub struct DeREContentEvtPlAssistSaudeIdeEvento {
    pub FinEvt: std::string::String,
    pub TpAmb: std::string::String,
    pub AplicEmi: std::string::String,
    pub VerAplic: std::string::String,
}
impl crate::XmlValue for DeREContentEvtPlAssistSaudeIdeEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            FinEvt: crate::XmlValue::read_value(&_value["FinEvt"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            AplicEmi: crate::XmlValue::read_value(&_value["AplicEmi"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("FinEvt".to_owned(), crate::XmlValue::write_value(&self.FinEvt));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("AplicEmi".to_owned(), crate::XmlValue::write_value(&self.AplicEmi));
        fields.insert("VerAplic".to_owned(), crate::XmlValue::write_value(&self.VerAplic));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtPlAssistSaudeIdeContrib {
    pub NrInsc: std::string::String,
}
impl crate::XmlValue for DeREContentEvtPlAssistSaudeIdeContrib {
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
pub struct DeREContentEvtPlAssistSaudeIdePeriodo {
    pub PerApur: std::string::String,
    pub SubPer: std::string::String,
}
impl crate::XmlValue for DeREContentEvtPlAssistSaudeIdePeriodo {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PerApur: crate::XmlValue::read_value(&_value["PerApur"])?,
            SubPer: crate::XmlValue::read_value(&_value["SubPer"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PerApur".to_owned(), crate::XmlValue::write_value(&self.PerApur));
        fields.insert("SubPer".to_owned(), crate::XmlValue::write_value(&self.SubPer));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtPlAssistSaudeInfoOperGOperIdePartesInfoAdqAdqExterior {
    pub NIF: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CNaoNIF: std::option::Option<std::boxed::Box<std::string::String>>,
    pub NrDocIdent: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CPais: std::string::String,
}
impl crate::XmlValue for DeREContentEvtPlAssistSaudeInfoOperGOperIdePartesInfoAdqAdqExterior {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NIF: crate::XmlValue::read_value(&_value["NIF"])?,
            CNaoNIF: crate::XmlValue::read_value(&_value["CNaoNIF"])?,
            NrDocIdent: crate::XmlValue::read_value(&_value["NrDocIdent"])?,
            CPais: crate::XmlValue::read_value(&_value["CPais"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NIF".to_owned(), crate::XmlValue::write_value(&self.NIF));
        fields.insert("CNaoNIF".to_owned(), crate::XmlValue::write_value(&self.CNaoNIF));
        fields.insert("NrDocIdent".to_owned(), crate::XmlValue::write_value(&self.NrDocIdent));
        fields.insert("CPais".to_owned(), crate::XmlValue::write_value(&self.CPais));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtPlAssistSaudeInfoOperGOperIdePartesInfoAdq {
    pub CPF: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CNPJ: std::option::Option<std::boxed::Box<std::string::String>>,
    pub CMun: std::option::Option<std::boxed::Box<std::string::String>>,
    pub AdqExterior: std::option::Option<std::boxed::Box<DeREContentEvtPlAssistSaudeInfoOperGOperIdePartesInfoAdqAdqExterior>>,
}
impl crate::XmlValue for DeREContentEvtPlAssistSaudeInfoOperGOperIdePartesInfoAdq {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CMun: crate::XmlValue::read_value(&_value["CMun"])?,
            AdqExterior: crate::XmlValue::read_value(&_value["AdqExterior"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CMun".to_owned(), crate::XmlValue::write_value(&self.CMun));
        fields.insert("AdqExterior".to_owned(), crate::XmlValue::write_value(&self.AdqExterior));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtPlAssistSaudeInfoOperGOperIdePartes {
    pub InfoAdq: DeREContentEvtPlAssistSaudeInfoOperGOperIdePartesInfoAdq,
}
impl crate::XmlValue for DeREContentEvtPlAssistSaudeInfoOperGOperIdePartes {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfoAdq: crate::XmlValue::read_value(&_value["InfoAdq"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfoAdq".to_owned(), crate::XmlValue::write_value(&self.InfoAdq));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperQualifOper {
    pub IDContrato: std::string::String,
    pub TpContrato: std::string::String,
    pub CNPJEntidRelac: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperQualifOper {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IDContrato: crate::XmlValue::read_value(&_value["IDContrato"])?,
            TpContrato: crate::XmlValue::read_value(&_value["TpContrato"])?,
            CNPJEntidRelac: crate::XmlValue::read_value(&_value["CNPJEntidRelac"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IDContrato".to_owned(), crate::XmlValue::write_value(&self.IDContrato));
        fields.insert("TpContrato".to_owned(), crate::XmlValue::write_value(&self.TpContrato));
        fields.insert("CNPJEntidRelac".to_owned(), crate::XmlValue::write_value(&self.CNPJEntidRelac));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGVOper {
    pub VOper: std::string::String,
}
impl crate::XmlValue for DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGVOper {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VOper: crate::XmlValue::read_value(&_value["VOper"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VOper".to_owned(), crate::XmlValue::write_value(&self.VOper));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCDetBC {
    pub VBCApur: std::string::String,
}
impl crate::XmlValue for DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCDetBC {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCApur: crate::XmlValue::read_value(&_value["VBCApur"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCApur".to_owned(), crate::XmlValue::write_value(&self.VBCApur));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenefDetBenefDetDependentes {
    pub DtNascDep: std::vec::Vec<std::string::String>,
}
impl crate::XmlValue for DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenefDetBenefDetDependentes {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            DtNascDep: crate::XmlValue::read_value(&_value["DtNascDep"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("DtNascDep".to_owned(), crate::XmlValue::write_value(&self.DtNascDep));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenefDetBenef {
    pub CPFTitular: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DtNascTitular: std::option::Option<std::boxed::Box<std::string::String>>,
    pub VTitularDep: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DetDependentes: std::option::Option<std::boxed::Box<DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenefDetBenefDetDependentes>>,
}
impl crate::XmlValue for DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenefDetBenef {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CPFTitular: crate::XmlValue::read_value(&_value["CPFTitular"])?,
            DtNascTitular: crate::XmlValue::read_value(&_value["DtNascTitular"])?,
            VTitularDep: crate::XmlValue::read_value(&_value["VTitularDep"])?,
            DetDependentes: crate::XmlValue::read_value(&_value["DetDependentes"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CPFTitular".to_owned(), crate::XmlValue::write_value(&self.CPFTitular));
        fields.insert("DtNascTitular".to_owned(), crate::XmlValue::write_value(&self.DtNascTitular));
        fields.insert("VTitularDep".to_owned(), crate::XmlValue::write_value(&self.VTitularDep));
        fields.insert("DetDependentes".to_owned(), crate::XmlValue::write_value(&self.DetDependentes));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenef {
    pub DetBenef: std::vec::Vec<DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenefDetBenef>,
}
impl crate::XmlValue for DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenef {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            DetBenef: crate::XmlValue::read_value(&_value["DetBenef"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("DetBenef".to_owned(), crate::XmlValue::write_value(&self.DetBenef));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBC {
    pub GVOper: DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGVOper,
    pub DetBC: std::option::Option<std::boxed::Box<DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCDetBC>>,
    pub GIDBenef: std::option::Option<std::boxed::Box<DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenef>>,
}
impl crate::XmlValue for DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBC {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GVOper: crate::XmlValue::read_value(&_value["GVOper"])?,
            DetBC: crate::XmlValue::read_value(&_value["DetBC"])?,
            GIDBenef: crate::XmlValue::read_value(&_value["GIDBenef"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GVOper".to_owned(), crate::XmlValue::write_value(&self.GVOper));
        fields.insert("DetBC".to_owned(), crate::XmlValue::write_value(&self.DetBC));
        fields.insert("GIDBenef".to_owned(), crate::XmlValue::write_value(&self.GIDBenef));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGTributos {
    pub VBCTrib: std::string::String,
    pub PIBSMunTrib: std::string::String,
    pub VIBSMunTrib: std::string::String,
    pub PIBSUFTrib: std::string::String,
    pub VIBSUFTrib: std::string::String,
    pub PCBSTrib: std::string::String,
    pub VCBSTrib: std::string::String,
}
impl crate::XmlValue for DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGTributos {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBCTrib: crate::XmlValue::read_value(&_value["VBCTrib"])?,
            PIBSMunTrib: crate::XmlValue::read_value(&_value["PIBSMunTrib"])?,
            VIBSMunTrib: crate::XmlValue::read_value(&_value["VIBSMunTrib"])?,
            PIBSUFTrib: crate::XmlValue::read_value(&_value["PIBSUFTrib"])?,
            VIBSUFTrib: crate::XmlValue::read_value(&_value["VIBSUFTrib"])?,
            PCBSTrib: crate::XmlValue::read_value(&_value["PCBSTrib"])?,
            VCBSTrib: crate::XmlValue::read_value(&_value["VCBSTrib"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBCTrib".to_owned(), crate::XmlValue::write_value(&self.VBCTrib));
        fields.insert("PIBSMunTrib".to_owned(), crate::XmlValue::write_value(&self.PIBSMunTrib));
        fields.insert("VIBSMunTrib".to_owned(), crate::XmlValue::write_value(&self.VIBSMunTrib));
        fields.insert("PIBSUFTrib".to_owned(), crate::XmlValue::write_value(&self.PIBSUFTrib));
        fields.insert("VIBSUFTrib".to_owned(), crate::XmlValue::write_value(&self.VIBSUFTrib));
        fields.insert("PCBSTrib".to_owned(), crate::XmlValue::write_value(&self.PCBSTrib));
        fields.insert("VCBSTrib".to_owned(), crate::XmlValue::write_value(&self.VCBSTrib));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOper {
    pub Seq: std::string::String,
    pub SeqRef: std::option::Option<std::boxed::Box<std::string::String>>,
    pub DhOper: std::string::String,
    pub QualifOper: DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperQualifOper,
    pub GBC: DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBC,
    pub GTributos: std::option::Option<std::boxed::Box<DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGTributos>>,
}
impl crate::XmlValue for DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOper {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Seq: crate::XmlValue::read_value(&_value["Seq"])?,
            SeqRef: crate::XmlValue::read_value(&_value["SeqRef"])?,
            DhOper: crate::XmlValue::read_value(&_value["DhOper"])?,
            QualifOper: crate::XmlValue::read_value(&_value["QualifOper"])?,
            GBC: crate::XmlValue::read_value(&_value["GBC"])?,
            GTributos: crate::XmlValue::read_value(&_value["GTributos"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Seq".to_owned(), crate::XmlValue::write_value(&self.Seq));
        fields.insert("SeqRef".to_owned(), crate::XmlValue::write_value(&self.SeqRef));
        fields.insert("DhOper".to_owned(), crate::XmlValue::write_value(&self.DhOper));
        fields.insert("QualifOper".to_owned(), crate::XmlValue::write_value(&self.QualifOper));
        fields.insert("GBC".to_owned(), crate::XmlValue::write_value(&self.GBC));
        fields.insert("GTributos".to_owned(), crate::XmlValue::write_value(&self.GTributos));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtPlAssistSaudeInfoOperGOperDadosOper {
    pub DetOper: std::vec::Vec<DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOper>,
}
impl crate::XmlValue for DeREContentEvtPlAssistSaudeInfoOperGOperDadosOper {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            DetOper: crate::XmlValue::read_value(&_value["DetOper"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("DetOper".to_owned(), crate::XmlValue::write_value(&self.DetOper));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtPlAssistSaudeInfoOperGOper {
    pub ChAgrup: std::string::String,
    pub CodBC: std::string::String,
    pub ChAgrupRef: std::option::Option<std::boxed::Box<std::string::String>>,
    pub IdePartes: DeREContentEvtPlAssistSaudeInfoOperGOperIdePartes,
    pub DadosOper: DeREContentEvtPlAssistSaudeInfoOperGOperDadosOper,
}
impl crate::XmlValue for DeREContentEvtPlAssistSaudeInfoOperGOper {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChAgrup: crate::XmlValue::read_value(&_value["ChAgrup"])?,
            CodBC: crate::XmlValue::read_value(&_value["CodBC"])?,
            ChAgrupRef: crate::XmlValue::read_value(&_value["ChAgrupRef"])?,
            IdePartes: crate::XmlValue::read_value(&_value["IdePartes"])?,
            DadosOper: crate::XmlValue::read_value(&_value["DadosOper"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChAgrup".to_owned(), crate::XmlValue::write_value(&self.ChAgrup));
        fields.insert("CodBC".to_owned(), crate::XmlValue::write_value(&self.CodBC));
        fields.insert("ChAgrupRef".to_owned(), crate::XmlValue::write_value(&self.ChAgrupRef));
        fields.insert("IdePartes".to_owned(), crate::XmlValue::write_value(&self.IdePartes));
        fields.insert("DadosOper".to_owned(), crate::XmlValue::write_value(&self.DadosOper));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtPlAssistSaudeInfoOper {
    pub GOper: DeREContentEvtPlAssistSaudeInfoOperGOper,
}
impl crate::XmlValue for DeREContentEvtPlAssistSaudeInfoOper {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GOper: crate::XmlValue::read_value(&_value["GOper"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GOper".to_owned(), crate::XmlValue::write_value(&self.GOper));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentEvtPlAssistSaude {
    pub ID: std::string::String,
    pub IdeEvento: DeREContentEvtPlAssistSaudeIdeEvento,
    pub IdeContrib: DeREContentEvtPlAssistSaudeIdeContrib,
    pub IdePeriodo: DeREContentEvtPlAssistSaudeIdePeriodo,
    pub InfoOper: DeREContentEvtPlAssistSaudeInfoOper,
}
impl crate::XmlValue for DeREContentEvtPlAssistSaude {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            IdeEvento: crate::XmlValue::read_value(&_value["IdeEvento"])?,
            IdeContrib: crate::XmlValue::read_value(&_value["IdeContrib"])?,
            IdePeriodo: crate::XmlValue::read_value(&_value["IdePeriodo"])?,
            InfoOper: crate::XmlValue::read_value(&_value["InfoOper"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("IdeEvento".to_owned(), crate::XmlValue::write_value(&self.IdeEvento));
        fields.insert("IdeContrib".to_owned(), crate::XmlValue::write_value(&self.IdeContrib));
        fields.insert("IdePeriodo".to_owned(), crate::XmlValue::write_value(&self.IdePeriodo));
        fields.insert("InfoOper".to_owned(), crate::XmlValue::write_value(&self.InfoOper));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContent {
    pub EvtPlAssistSaude: DeREContentEvtPlAssistSaude,
    pub Signature: SignatureType,
}
impl crate::XmlValue for DeREContent {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            EvtPlAssistSaude: crate::XmlValue::read_value(&_value["EvtPlAssistSaude"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("EvtPlAssistSaude".to_owned(), crate::XmlValue::write_value(&self.EvtPlAssistSaude));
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
pub const XML_LAYOUTS_JSON: &str = r##"{"CanonicalizationMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","string",false],["Content","","CanonicalizationMethodType",false]],"CanonicalizationMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"DSAKeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# DSAKeyValue","string",false],["Content","","DSAKeyValueType",false]],"DSAKeyValueType":[["P","http://www.w3.org/2000/09/xmldsig# P,omitempty","CryptoBinary",false],["Q","http://www.w3.org/2000/09/xmldsig# Q,omitempty","CryptoBinary",false],["G","http://www.w3.org/2000/09/xmldsig# G,omitempty","CryptoBinary",false],["Y","http://www.w3.org/2000/09/xmldsig# Y","CryptoBinary",false],["J","http://www.w3.org/2000/09/xmldsig# J,omitempty","CryptoBinary",false],["Seed","http://www.w3.org/2000/09/xmldsig# Seed,omitempty","CryptoBinary",false],["PgenCounter","http://www.w3.org/2000/09/xmldsig# PgenCounter,omitempty","CryptoBinary",false]],"DeRE":[["XMLName","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 DeRE","string",false],["Content","","DeREContent",false]],"DeREContent":[["EvtPlAssistSaude","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 evtPlAssistSaude","DeREContentEvtPlAssistSaude",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"DeREContentEvtPlAssistSaude":[["ID","id,attr","string",false],["IdeEvento","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 ideEvento","DeREContentEvtPlAssistSaudeIdeEvento",false],["IdeContrib","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 ideContrib","DeREContentEvtPlAssistSaudeIdeContrib",false],["IdePeriodo","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 idePeriodo","DeREContentEvtPlAssistSaudeIdePeriodo",false],["InfoOper","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 infoOper","DeREContentEvtPlAssistSaudeInfoOper",false]],"DeREContentEvtPlAssistSaudeIdeContrib":[["NrInsc","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 nrInsc","string",false]],"DeREContentEvtPlAssistSaudeIdeEvento":[["FinEvt","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 finEvt","string",false],["TpAmb","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 tpAmb","string",false],["AplicEmi","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 aplicEmi","string",false],["VerAplic","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 verAplic","string",false]],"DeREContentEvtPlAssistSaudeIdePeriodo":[["PerApur","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 perApur","string",false],["SubPer","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 subPer","string",false]],"DeREContentEvtPlAssistSaudeInfoOper":[["GOper","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 gOper","DeREContentEvtPlAssistSaudeInfoOperGOper",false]],"DeREContentEvtPlAssistSaudeInfoOperGOper":[["ChAgrup","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 chAgrup","string",false],["CodBC","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 codBC","string",false],["ChAgrupRef","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 chAgrupRef,omitempty","string",false],["IdePartes","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 idePartes","DeREContentEvtPlAssistSaudeInfoOperGOperIdePartes",false],["DadosOper","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 dadosOper","DeREContentEvtPlAssistSaudeInfoOperGOperDadosOper",false]],"DeREContentEvtPlAssistSaudeInfoOperGOperDadosOper":[["DetOper","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 detOper,omitempty","DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOper",true]],"DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOper":[["Seq","seq,attr","string",false],["SeqRef","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 seqRef,omitempty","string",false],["DhOper","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 dhOper","string",false],["QualifOper","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 qualifOper","DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperQualifOper",false],["GBC","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 gBC","DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBC",false],["GTributos","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 gTributos,omitempty","DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGTributos",false]],"DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBC":[["GVOper","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 gVOper","DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGVOper",false],["DetBC","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 detBC,omitempty","DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCDetBC",false],["GIDBenef","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 gIdBenef,omitempty","DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenef",false]],"DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCDetBC":[["VBCApur","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 vBCApur","string",false]],"DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenef":[["DetBenef","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 detBenef,omitempty","DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenefDetBenef",true]],"DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenefDetBenef":[["CPFTitular","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 CPFTitular,omitempty","string",false],["DtNascTitular","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 dtNascTitular,omitempty","string",false],["VTitularDep","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 vTitularDep,omitempty","string",false],["DetDependentes","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 detDependentes,omitempty","DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenefDetBenefDetDependentes",false]],"DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenefDetBenefDetDependentes":[["DtNascDep","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 dtNascDep,omitempty","string",true]],"DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGVOper":[["VOper","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 vOper","string",false]],"DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGTributos":[["VBCTrib","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 vBCTrib","string",false],["PIBSMunTrib","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 pIBSMunTrib","string",false],["VIBSMunTrib","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 vIBSMunTrib","string",false],["PIBSUFTrib","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 pIBSUFTrib","string",false],["VIBSUFTrib","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 vIBSUFTrib","string",false],["PCBSTrib","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 pCBSTrib","string",false],["VCBSTrib","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 vCBSTrib","string",false]],"DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperQualifOper":[["IDContrato","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 idContrato","string",false],["TpContrato","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 tpContrato","string",false],["CNPJEntidRelac","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 CNPJEntidRelac,omitempty","string",false]],"DeREContentEvtPlAssistSaudeInfoOperGOperIdePartes":[["InfoAdq","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 infoAdq","DeREContentEvtPlAssistSaudeInfoOperGOperIdePartesInfoAdq",false]],"DeREContentEvtPlAssistSaudeInfoOperGOperIdePartesInfoAdq":[["CPF","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 CPF,omitempty","string",false],["CNPJ","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 CNPJ,omitempty","string",false],["CMun","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 cMun,omitempty","string",false],["AdqExterior","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 adqExterior,omitempty","DeREContentEvtPlAssistSaudeInfoOperGOperIdePartesInfoAdqAdqExterior",false]],"DeREContentEvtPlAssistSaudeInfoOperGOperIdePartesInfoAdqAdqExterior":[["NIF","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 NIF,omitempty","string",false],["CNaoNIF","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 cNaoNIF,omitempty","string",false],["NrDocIdent","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 nrDocIdent,omitempty","string",false],["CPais","http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 cPais","string",false]],"DigestMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# DigestMethod","string",false],["Content","","DigestMethodType",false]],"DigestMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"DigestValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# DigestValue","string",false],["Value",",chardata","DigestValueType",false]],"KeyInfo":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyInfo","string",false],["Content","","KeyInfoType",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"KeyName":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyName","string",false],["Value",",chardata","String",false]],"KeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyValue","string",false],["Content","","KeyValueType",false]],"KeyValueType":[["InnerXML",",innerxml","string",false]],"Manifest":[["XMLName","http://www.w3.org/2000/09/xmldsig# Manifest","string",false],["Content","","ManifestType",false]],"ManifestType":[["ID","Id,attr,omitempty","ID",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference,omitempty","ReferenceType",true]],"MgmtData":[["XMLName","http://www.w3.org/2000/09/xmldsig# MgmtData","string",false],["Value",",chardata","String",false]],"Object":[["XMLName","http://www.w3.org/2000/09/xmldsig# Object","string",false],["Content","","ObjectType",false]],"ObjectType":[["ID","Id,attr,omitempty","ID",false],["MimeType","MimeType,attr,omitempty","String",false],["Encoding","Encoding,attr,omitempty","AnyURI",false],["InnerXML",",innerxml","string",false]],"PGPData":[["XMLName","http://www.w3.org/2000/09/xmldsig# PGPData","string",false],["Content","","PGPDataType",false]],"PGPDataType":[["InnerXML",",innerxml","string",false]],"RSAKeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# RSAKeyValue","string",false],["Content","","RSAKeyValueType",false]],"RSAKeyValueType":[["Modulus","http://www.w3.org/2000/09/xmldsig# Modulus","CryptoBinary",false],["Exponent","http://www.w3.org/2000/09/xmldsig# Exponent","CryptoBinary",false]],"Reference":[["XMLName","http://www.w3.org/2000/09/xmldsig# Reference","string",false],["Content","","ReferenceType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr,omitempty","AnyURI",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms,omitempty","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","DigestMethodType",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"RetrievalMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# RetrievalMethod","string",false],["Content","","RetrievalMethodType",false]],"RetrievalMethodType":[["URI","URI,attr,omitempty","AnyURI",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms,omitempty","TransformsType",false]],"SPKIData":[["XMLName","http://www.w3.org/2000/09/xmldsig# SPKIData","string",false],["Content","","SPKIDataType",false]],"SPKIDataType":[["InnerXML",",innerxml","string",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureMethod","string",false],["Content","","SignatureMethodType",false]],"SignatureMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"SignatureProperties":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureProperties","string",false],["Content","","SignaturePropertiesType",false]],"SignaturePropertiesType":[["ID","Id,attr,omitempty","ID",false],["SignatureProperty","http://www.w3.org/2000/09/xmldsig# SignatureProperty,omitempty","SignaturePropertyType",true]],"SignatureProperty":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureProperty","string",false],["Content","","SignaturePropertyType",false]],"SignaturePropertyType":[["Target","Target,attr","AnyURI",false],["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo,omitempty","KeyInfoType",false],["Object","http://www.w3.org/2000/09/xmldsig# Object,omitempty","ObjectType",true]],"SignatureValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureValue","string",false],["Content","","SignatureValueType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfo":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignedInfo","string",false],["Content","","SignedInfoType",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","CanonicalizationMethodType",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignatureMethodType",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference,omitempty","ReferenceType",true]],"Transform":[["XMLName","http://www.w3.org/2000/09/xmldsig# Transform","string",false],["Content","","TransformType",false]],"TransformType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"Transforms":[["XMLName","http://www.w3.org/2000/09/xmldsig# Transforms","string",false],["Content","","TransformsType",false]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509Data":[["XMLName","http://www.w3.org/2000/09/xmldsig# X509Data","string",false],["Content","","X509DataType",false]],"X509DataType":[["InnerXML",",innerxml","string",false]],"X509IssuerSerialType":[["X509IssuerName","http://www.w3.org/2000/09/xmldsig# X509IssuerName","String",false],["X509SerialNumber","http://www.w3.org/2000/09/xmldsig# X509SerialNumber","Integer",false]]}"##;
