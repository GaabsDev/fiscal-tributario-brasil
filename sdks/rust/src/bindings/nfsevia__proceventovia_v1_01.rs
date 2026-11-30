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
pub struct TCEventoVia {
    pub Versao: TSVerNFSeVia,
    pub InfEventoVia: TCInfEventoVia,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TCEventoVia {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            InfEventoVia: crate::XmlValue::read_value(&_value["InfEventoVia"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("InfEventoVia".to_owned(), crate::XmlValue::write_value(&self.InfEventoVia));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCEventoViaProc {
    pub Evento: TCEventoVia,
    pub ProtEventoVia: TCInfProtEventoVia,
}
impl crate::XmlValue for TCEventoViaProc {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Evento: crate::XmlValue::read_value(&_value["Evento"])?,
            ProtEventoVia: crate::XmlValue::read_value(&_value["ProtEventoVia"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Evento".to_owned(), crate::XmlValue::write_value(&self.Evento));
        fields.insert("ProtEventoVia".to_owned(), crate::XmlValue::write_value(&self.ProtEventoVia));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfEventoVia {
    pub ID: TSIDEvento,
    pub TpAmb: TSTipoAmbiente,
    pub VerAplic: TSVersaoEmissor,
    pub DhEvento: TSDateTimeUTC,
    pub ChNFSeVia: TSChaveNFSeVia,
    pub NSeqEvento: TSNum3Dig,
    pub E101101: std::option::Option<std::boxed::Box<TE101101>>,
    pub E105102: std::option::Option<std::boxed::Box<TE105102>>,
    pub E203202: std::option::Option<std::boxed::Box<TE203202>>,
    pub E203204: std::option::Option<std::boxed::Box<TE203204>>,
}
impl crate::XmlValue for TCInfEventoVia {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            DhEvento: crate::XmlValue::read_value(&_value["DhEvento"])?,
            ChNFSeVia: crate::XmlValue::read_value(&_value["ChNFSeVia"])?,
            NSeqEvento: crate::XmlValue::read_value(&_value["NSeqEvento"])?,
            E101101: crate::XmlValue::read_value(&_value["E101101"])?,
            E105102: crate::XmlValue::read_value(&_value["E105102"])?,
            E203202: crate::XmlValue::read_value(&_value["E203202"])?,
            E203204: crate::XmlValue::read_value(&_value["E203204"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("VerAplic".to_owned(), crate::XmlValue::write_value(&self.VerAplic));
        fields.insert("DhEvento".to_owned(), crate::XmlValue::write_value(&self.DhEvento));
        fields.insert("ChNFSeVia".to_owned(), crate::XmlValue::write_value(&self.ChNFSeVia));
        fields.insert("NSeqEvento".to_owned(), crate::XmlValue::write_value(&self.NSeqEvento));
        fields.insert("E101101".to_owned(), crate::XmlValue::write_value(&self.E101101));
        fields.insert("E105102".to_owned(), crate::XmlValue::write_value(&self.E105102));
        fields.insert("E203202".to_owned(), crate::XmlValue::write_value(&self.E203202));
        fields.insert("E203204".to_owned(), crate::XmlValue::write_value(&self.E203204));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfProtEventoVia {
    pub InfProt: TCProtEventoVia,
}
impl crate::XmlValue for TCInfProtEventoVia {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InfProt: crate::XmlValue::read_value(&_value["InfProt"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InfProt".to_owned(), crate::XmlValue::write_value(&self.InfProt));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCProtEventoVia {
    pub TpAmb: TSTipoAmbiente,
    pub VerAplic: TSVersaoEmissor,
    pub ChNFSeVia: TSChaveNFSeVia,
    pub TpEventoVia: TSTipoEventoVia,
    pub NSeqEvento: TSNum3Dig,
    pub DhRecbto: TSDateTimeUTC,
    pub NProt: TSNumProtocolo,
}
impl crate::XmlValue for TCProtEventoVia {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            ChNFSeVia: crate::XmlValue::read_value(&_value["ChNFSeVia"])?,
            TpEventoVia: crate::XmlValue::read_value(&_value["TpEventoVia"])?,
            NSeqEvento: crate::XmlValue::read_value(&_value["NSeqEvento"])?,
            DhRecbto: crate::XmlValue::read_value(&_value["DhRecbto"])?,
            NProt: crate::XmlValue::read_value(&_value["NProt"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("VerAplic".to_owned(), crate::XmlValue::write_value(&self.VerAplic));
        fields.insert("ChNFSeVia".to_owned(), crate::XmlValue::write_value(&self.ChNFSeVia));
        fields.insert("TpEventoVia".to_owned(), crate::XmlValue::write_value(&self.TpEventoVia));
        fields.insert("NSeqEvento".to_owned(), crate::XmlValue::write_value(&self.NSeqEvento));
        fields.insert("DhRecbto".to_owned(), crate::XmlValue::write_value(&self.DhRecbto));
        fields.insert("NProt".to_owned(), crate::XmlValue::write_value(&self.NProt));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TE101101 {
    pub XDesc: std::string::String,
    pub CMotivo: TSCodJustCanc,
    pub XMotivo: TSMotivo,
}
impl crate::XmlValue for TE101101 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XDesc: crate::XmlValue::read_value(&_value["XDesc"])?,
            CMotivo: crate::XmlValue::read_value(&_value["CMotivo"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XDesc".to_owned(), crate::XmlValue::write_value(&self.XDesc));
        fields.insert("CMotivo".to_owned(), crate::XmlValue::write_value(&self.CMotivo));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TE105102 {
    pub XDesc: std::string::String,
    pub CMotivo: TSCodJustSubst,
    pub XMotivo: std::option::Option<std::boxed::Box<TSMotivo>>,
    pub ChSubstituta: TSChaveNFSeVia,
}
impl crate::XmlValue for TE105102 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XDesc: crate::XmlValue::read_value(&_value["XDesc"])?,
            CMotivo: crate::XmlValue::read_value(&_value["CMotivo"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
            ChSubstituta: crate::XmlValue::read_value(&_value["ChSubstituta"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XDesc".to_owned(), crate::XmlValue::write_value(&self.XDesc));
        fields.insert("CMotivo".to_owned(), crate::XmlValue::write_value(&self.CMotivo));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        fields.insert("ChSubstituta".to_owned(), crate::XmlValue::write_value(&self.ChSubstituta));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TE203202 {
    pub XDesc: std::string::String,
    pub TpNi: std::string::String,
    pub CNPJCPF: std::string::String,
    pub XRazaoSocial: std::string::String,
}
impl crate::XmlValue for TE203202 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XDesc: crate::XmlValue::read_value(&_value["XDesc"])?,
            TpNi: crate::XmlValue::read_value(&_value["TpNi"])?,
            CNPJCPF: crate::XmlValue::read_value(&_value["CNPJCPF"])?,
            XRazaoSocial: crate::XmlValue::read_value(&_value["XRazaoSocial"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XDesc".to_owned(), crate::XmlValue::write_value(&self.XDesc));
        fields.insert("TpNi".to_owned(), crate::XmlValue::write_value(&self.TpNi));
        fields.insert("CNPJCPF".to_owned(), crate::XmlValue::write_value(&self.CNPJCPF));
        fields.insert("XRazaoSocial".to_owned(), crate::XmlValue::write_value(&self.XRazaoSocial));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TE203204 {
    pub XDesc: std::string::String,
    pub TpNi: std::string::String,
    pub CNPJCPF: std::string::String,
    pub XRazaoSocial: std::string::String,
    pub CCodMotivoRejeicao: TSCodMotivoRejeicaoManif,
    pub XMotivoRejeita: std::option::Option<std::boxed::Box<std::string::String>>,
}
impl crate::XmlValue for TE203204 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XDesc: crate::XmlValue::read_value(&_value["XDesc"])?,
            TpNi: crate::XmlValue::read_value(&_value["TpNi"])?,
            CNPJCPF: crate::XmlValue::read_value(&_value["CNPJCPF"])?,
            XRazaoSocial: crate::XmlValue::read_value(&_value["XRazaoSocial"])?,
            CCodMotivoRejeicao: crate::XmlValue::read_value(&_value["CCodMotivoRejeicao"])?,
            XMotivoRejeita: crate::XmlValue::read_value(&_value["XMotivoRejeita"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XDesc".to_owned(), crate::XmlValue::write_value(&self.XDesc));
        fields.insert("TpNi".to_owned(), crate::XmlValue::write_value(&self.TpNi));
        fields.insert("CNPJCPF".to_owned(), crate::XmlValue::write_value(&self.CNPJCPF));
        fields.insert("XRazaoSocial".to_owned(), crate::XmlValue::write_value(&self.XRazaoSocial));
        fields.insert("CCodMotivoRejeicao".to_owned(), crate::XmlValue::write_value(&self.CCodMotivoRejeicao));
        fields.insert("XMotivoRejeita".to_owned(), crate::XmlValue::write_value(&self.XMotivoRejeita));
        serde_json::Value::Object(fields)
    }
}
pub type TSAliqCOFINSDesc2V2 = std::string::String;
pub type TSAliqDesc2V2 = std::string::String;
pub type TSAliqEfetMunDesc2V2 = std::string::String;
pub type TSAliqEfetUFDesc2V2 = std::string::String;
pub type TSAliqPISDesc2V2 = std::string::String;
pub type TSBCDesc15V2 = std::string::String;
pub type TSBCIBSCBSDesc15V2 = std::string::String;
pub type TSBCPISCOFINSDesc15V2 = std::string::String;
pub type TSCNPJ = std::string::String;
pub type TSCNPJFornec = std::string::String;
pub type TSCPF = std::string::String;
pub type TSCategoriaVeiculo = std::string::String;
pub type TSChaveNFSeVia = std::string::String;
pub type TSCodAcessoPedagio = std::string::String;
pub type TSCodCST = std::string::String;
pub type TSCodClassTrib = std::string::String;
pub type TSCodContrato = std::string::String;
pub type TSCodJustCanc = std::string::String;
pub type TSCodJustSubst = std::string::String;
pub type TSCodMotivoRejeicaoManif = std::string::String;
pub type TSCodMunIBGE = std::string::String;
pub type TSCodNaoNIF = std::string::String;
pub type TSCodTribNac = std::string::String;
pub type TSCOFINSDesc15V2 = std::string::String;
pub type TSCompetenciaDateTimeUTC = std::string::String;
pub type TSData = std::string::String;
pub type TSDateTimeUTC = std::string::String;
pub type TSDec15V2 = std::string::String;
pub type TSDec2V2 = std::string::String;
pub type TSDec3V2 = std::string::String;
pub type TSDec7V3 = std::string::String;
pub type TSDec7V6 = std::string::String;
pub type TSDesc150 = std::string::String;
pub type TSDesc2000 = std::string::String;
pub type TSDesc600 = std::string::String;
pub type TSDescCondDesc15V2 = std::string::String;
pub type TSDescIncondDesc15V2 = std::string::String;
pub type TSDescricaoMotivoSubstituicao = std::string::String;
pub type TSEmissaoDateTimeUTC = std::string::String;
pub type TSIBSTotDesc15V2 = std::string::String;
pub type TSISSQNDesc15V2 = std::string::String;
pub type TSIDEvento = std::string::String;
pub type TSIDNFSeVia = std::string::String;
pub type TSIndOperacao = std::string::String;
pub type TSKmPracaEmi = std::string::String;
pub type TSLiqIBSCBSDesc15V2 = std::string::String;
pub type TSLocEmiCodMunIBGE = std::string::String;
pub type TSLocEmiDesc150 = std::string::String;
pub type TSLocOperCodMunIBGE = std::string::String;
pub type TSLocOperDesc150 = std::string::String;
pub type TSModPagamento = std::string::String;
pub type TSModPassagem = std::string::String;
pub type TSMotivo = std::string::String;
pub type TSMotivoSubstituicao = std::string::String;
pub type TSMunFornec = std::string::String;
pub type TSNBS = std::string::String;
pub type TSNIF = std::string::String;
pub type TSNomeFornecDesc150 = std::string::String;
pub type TSNum3Dig = std::string::String;
pub type TSNumNFSeVia = std::string::String;
pub type TSNumProcExigSuspensa = std::string::String;
pub type TSNumProtocolo = std::string::String;
pub type TSOpExigSuspensa = std::string::String;
pub type TSPercCBSDesc2V2 = std::string::String;
pub type TSPISDesc15V2 = std::string::String;
pub type TSPlaca = std::string::String;
pub type TSPracaEmiCodigo = std::string::String;
pub type TSPracaEmiDesc150 = std::string::String;
pub type TSRetCPDesc15V2 = std::string::String;
pub type TSRetCSLLDesc15V2 = std::string::String;
pub type TSRetIRRFDesc15V2 = std::string::String;
pub type TSRodagem = std::string::String;
pub type TSSentido = std::string::String;
pub type TSSerie = std::string::String;
pub type TSServDesc15V2 = std::string::String;
pub type TSString = std::string::String;
pub type TSStringComQuebraDeLinha = std::string::String;
pub type TSTipoAmbiente = std::string::String;
pub type TSTipoCST = std::string::String;
pub type TSTipoEventoVia = std::string::String;
pub type TSTipoRetPISCOFINS = std::string::String;
pub type TSTotNFIBSCBSDesc15V2 = std::string::String;
pub type TSTribISSQN = std::string::String;
pub type TSValorCBSDesc15V2 = std::string::String;
pub type TSValorIBSMunDesc15V2 = std::string::String;
pub type TSValorIBSUFDesc15V2 = std::string::String;
pub type TSVerNFSeVia = std::string::String;
pub type TSVersaoEmissor = std::string::String;
pub type TStat = std::string::String;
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
pub struct EventoViaProc {
    pub XMLName: std::string::String,
    pub Content: TCEventoViaProc,
}
impl crate::XmlValue for EventoViaProc {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"EventoViaProc":[["XMLName","http://www.sped.fazenda.gov.br/nfsevia eventoViaProc","string",false],["Content","","TCEventoViaProc",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TCEventoVia":[["Versao","versao,attr","TSVerNFSeVia",false],["InfEventoVia","http://www.sped.fazenda.gov.br/nfsevia infEventoVia","TCInfEventoVia",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TCEventoViaProc":[["Evento","http://www.sped.fazenda.gov.br/nfsevia evento","TCEventoVia",false],["ProtEventoVia","http://www.sped.fazenda.gov.br/nfsevia protEventoVia","TCInfProtEventoVia",false]],"TCInfEventoVia":[["ID","id,attr","TSIDEvento",false],["TpAmb","http://www.sped.fazenda.gov.br/nfsevia tpAmb","TSTipoAmbiente",false],["VerAplic","http://www.sped.fazenda.gov.br/nfsevia verAplic","TSVersaoEmissor",false],["DhEvento","http://www.sped.fazenda.gov.br/nfsevia dhEvento","TSDateTimeUTC",false],["ChNFSeVia","http://www.sped.fazenda.gov.br/nfsevia chNFSeVia","TSChaveNFSeVia",false],["NSeqEvento","http://www.sped.fazenda.gov.br/nfsevia nSeqEvento","TSNum3Dig",false],["E101101","http://www.sped.fazenda.gov.br/nfsevia e101101,omitempty","TE101101",false],["E105102","http://www.sped.fazenda.gov.br/nfsevia e105102,omitempty","TE105102",false],["E203202","http://www.sped.fazenda.gov.br/nfsevia e203202,omitempty","TE203202",false],["E203204","http://www.sped.fazenda.gov.br/nfsevia e203204,omitempty","TE203204",false]],"TCInfProtEventoVia":[["InfProt","http://www.sped.fazenda.gov.br/nfsevia infProt","TCProtEventoVia",false]],"TCProtEventoVia":[["TpAmb","http://www.sped.fazenda.gov.br/nfsevia tpAmb","TSTipoAmbiente",false],["VerAplic","http://www.sped.fazenda.gov.br/nfsevia verAplic","TSVersaoEmissor",false],["ChNFSeVia","http://www.sped.fazenda.gov.br/nfsevia chNFSeVia","TSChaveNFSeVia",false],["TpEventoVia","http://www.sped.fazenda.gov.br/nfsevia tpEventoVia","TSTipoEventoVia",false],["NSeqEvento","http://www.sped.fazenda.gov.br/nfsevia nSeqEvento","TSNum3Dig",false],["DhRecbto","http://www.sped.fazenda.gov.br/nfsevia dhRecbto","TSDateTimeUTC",false],["NProt","http://www.sped.fazenda.gov.br/nfsevia nProt","TSNumProtocolo",false]],"TE101101":[["XDesc","http://www.sped.fazenda.gov.br/nfsevia xDesc","string",false],["CMotivo","http://www.sped.fazenda.gov.br/nfsevia cMotivo","TSCodJustCanc",false],["XMotivo","http://www.sped.fazenda.gov.br/nfsevia xMotivo","TSMotivo",false]],"TE105102":[["XDesc","http://www.sped.fazenda.gov.br/nfsevia xDesc","string",false],["CMotivo","http://www.sped.fazenda.gov.br/nfsevia cMotivo","TSCodJustSubst",false],["XMotivo","http://www.sped.fazenda.gov.br/nfsevia xMotivo,omitempty","TSMotivo",false],["ChSubstituta","http://www.sped.fazenda.gov.br/nfsevia chSubstituta","TSChaveNFSeVia",false]],"TE203202":[["XDesc","http://www.sped.fazenda.gov.br/nfsevia xDesc","string",false],["TpNi","http://www.sped.fazenda.gov.br/nfsevia tpNi","string",false],["CNPJCPF","http://www.sped.fazenda.gov.br/nfsevia CNPJCPF","string",false],["XRazaoSocial","http://www.sped.fazenda.gov.br/nfsevia xRazaoSocial","string",false]],"TE203204":[["XDesc","http://www.sped.fazenda.gov.br/nfsevia xDesc","string",false],["TpNi","http://www.sped.fazenda.gov.br/nfsevia tpNi","string",false],["CNPJCPF","http://www.sped.fazenda.gov.br/nfsevia CNPJCPF","string",false],["XRazaoSocial","http://www.sped.fazenda.gov.br/nfsevia xRazaoSocial","string",false],["CCodMotivoRejeicao","http://www.sped.fazenda.gov.br/nfsevia cCodMotivoRejeicao","TSCodMotivoRejeicaoManif",false],["XMotivoRejeita","http://www.sped.fazenda.gov.br/nfsevia xMotivoRejeita,omitempty","string",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]}"##;
