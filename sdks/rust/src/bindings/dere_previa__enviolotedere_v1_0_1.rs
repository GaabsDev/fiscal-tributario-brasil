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
pub struct TEventoDere {
    pub ID: ID,
    pub Any: std::vec::Vec<RawElement>,
}
impl crate::XmlValue for TEventoDere {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            Any: crate::XmlValue::read_value(&_value["Any"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("Any".to_owned(), crate::XmlValue::write_value(&self.Any));
        serde_json::Value::Object(fields)
    }
}
pub type ID = std::string::String;
pub type String = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct DeREContentLoteEventosIdeContrib {
    pub NrInsc: std::string::String,
}
impl crate::XmlValue for DeREContentLoteEventosIdeContrib {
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
pub struct DeREContentLoteEventosEventos {
    pub Evento: std::vec::Vec<TEventoDere>,
}
impl crate::XmlValue for DeREContentLoteEventosEventos {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Evento: crate::XmlValue::read_value(&_value["Evento"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Evento".to_owned(), crate::XmlValue::write_value(&self.Evento));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContentLoteEventos {
    pub IdeContrib: DeREContentLoteEventosIdeContrib,
    pub Eventos: DeREContentLoteEventosEventos,
}
impl crate::XmlValue for DeREContentLoteEventos {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IdeContrib: crate::XmlValue::read_value(&_value["IdeContrib"])?,
            Eventos: crate::XmlValue::read_value(&_value["Eventos"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IdeContrib".to_owned(), crate::XmlValue::write_value(&self.IdeContrib));
        fields.insert("Eventos".to_owned(), crate::XmlValue::write_value(&self.Eventos));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DeREContent {
    pub LoteEventos: DeREContentLoteEventos,
}
impl crate::XmlValue for DeREContent {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            LoteEventos: crate::XmlValue::read_value(&_value["LoteEventos"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("LoteEventos".to_owned(), crate::XmlValue::write_value(&self.LoteEventos));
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
pub const XML_LAYOUTS_JSON: &str = r##"{"DeRE":[["XMLName","http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 DeRE","string",false],["Content","","DeREContent",false]],"DeREContent":[["LoteEventos","http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 loteEventos","DeREContentLoteEventos",false]],"DeREContentLoteEventos":[["IdeContrib","http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 ideContrib","DeREContentLoteEventosIdeContrib",false],["Eventos","http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 eventos","DeREContentLoteEventosEventos",false]],"DeREContentLoteEventosEventos":[["Evento","http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 evento,omitempty","TEventoDere",true]],"DeREContentLoteEventosIdeContrib":[["NrInsc","http://www.dere.gov.br/schemas/envioLoteDere/v1_0_1 nrInsc","string",false]],"TEventoDere":[["ID","id,attr","ID",false],["Any",",any","RawElement",true]]}"##;
