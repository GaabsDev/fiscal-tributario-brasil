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
pub struct TCCBS {
    pub PAliq: TSPercCBSDesc2V2,
    pub VCBS: TSValorCBSDesc15V2,
}
impl crate::XmlValue for TCCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PAliq: crate::XmlValue::read_value(&_value["PAliq"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PAliq".to_owned(), crate::XmlValue::write_value(&self.PAliq));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCDescCondIncond {
    pub VDescIncond: std::option::Option<std::boxed::Box<TSDescIncondDesc15V2>>,
    pub VDescCond: std::option::Option<std::boxed::Box<TSDescCondDesc15V2>>,
}
impl crate::XmlValue for TCDescCondIncond {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VDescIncond: crate::XmlValue::read_value(&_value["VDescIncond"])?,
            VDescCond: crate::XmlValue::read_value(&_value["VDescCond"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VDescIncond".to_owned(), crate::XmlValue::write_value(&self.VDescIncond));
        fields.insert("VDescCond".to_owned(), crate::XmlValue::write_value(&self.VDescCond));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCExigSusp {
    pub TpSusp: TSOpExigSuspensa,
    pub NProcesso: TSNumProcExigSuspensa,
}
impl crate::XmlValue for TCExigSusp {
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
pub struct TCExplVia {
    pub CategVeic: TSCategoriaVeiculo,
    pub Sentido: TSSentido,
    pub Placa: TSPlaca,
    pub CodAcessoPed: TSCodAcessoPedagio,
    pub ModPassagem: TSModPassagem,
    pub CodContrato: TSCodContrato,
    pub XInfComp: std::option::Option<std::boxed::Box<TSDesc2000>>,
}
impl crate::XmlValue for TCExplVia {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CategVeic: crate::XmlValue::read_value(&_value["CategVeic"])?,
            Sentido: crate::XmlValue::read_value(&_value["Sentido"])?,
            Placa: crate::XmlValue::read_value(&_value["Placa"])?,
            CodAcessoPed: crate::XmlValue::read_value(&_value["CodAcessoPed"])?,
            ModPassagem: crate::XmlValue::read_value(&_value["ModPassagem"])?,
            CodContrato: crate::XmlValue::read_value(&_value["CodContrato"])?,
            XInfComp: crate::XmlValue::read_value(&_value["XInfComp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CategVeic".to_owned(), crate::XmlValue::write_value(&self.CategVeic));
        fields.insert("Sentido".to_owned(), crate::XmlValue::write_value(&self.Sentido));
        fields.insert("Placa".to_owned(), crate::XmlValue::write_value(&self.Placa));
        fields.insert("CodAcessoPed".to_owned(), crate::XmlValue::write_value(&self.CodAcessoPed));
        fields.insert("ModPassagem".to_owned(), crate::XmlValue::write_value(&self.ModPassagem));
        fields.insert("CodContrato".to_owned(), crate::XmlValue::write_value(&self.CodContrato));
        fields.insert("XInfComp".to_owned(), crate::XmlValue::write_value(&self.XInfComp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCFornec {
    pub CNPJ: TSCNPJFornec,
    pub XNome: std::option::Option<std::boxed::Box<TSNomeFornecDesc150>>,
    pub CMun: TSMunFornec,
}
impl crate::XmlValue for TCFornec {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            CMun: crate::XmlValue::read_value(&_value["CMun"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("CMun".to_owned(), crate::XmlValue::write_value(&self.CMun));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCGIBS {
    pub VIBSTot: TSIBSTotDesc15V2,
    pub UF: TCIBSUF,
    pub Mun: TCIBSMun,
}
impl crate::XmlValue for TCGIBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VIBSTot: crate::XmlValue::read_value(&_value["VIBSTot"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
            Mun: crate::XmlValue::read_value(&_value["Mun"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VIBSTot".to_owned(), crate::XmlValue::write_value(&self.VIBSTot));
        fields.insert("UF".to_owned(), crate::XmlValue::write_value(&self.UF));
        fields.insert("Mun".to_owned(), crate::XmlValue::write_value(&self.Mun));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCIBSCBS {
    pub CST: TSCodCST,
    pub CClassTrib: TSCodClassTrib,
    pub CIndOp: TSIndOperacao,
    pub VBC: TSBCIBSCBSDesc15V2,
    pub VLiq: TSLiqIBSCBSDesc15V2,
    pub VTotNF: TSTotNFIBSCBSDesc15V2,
    pub GIBS: TCGIBS,
    pub GCBS: TCCBS,
}
impl crate::XmlValue for TCIBSCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            CIndOp: crate::XmlValue::read_value(&_value["CIndOp"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            VLiq: crate::XmlValue::read_value(&_value["VLiq"])?,
            VTotNF: crate::XmlValue::read_value(&_value["VTotNF"])?,
            GIBS: crate::XmlValue::read_value(&_value["GIBS"])?,
            GCBS: crate::XmlValue::read_value(&_value["GCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("CIndOp".to_owned(), crate::XmlValue::write_value(&self.CIndOp));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("VLiq".to_owned(), crate::XmlValue::write_value(&self.VLiq));
        fields.insert("VTotNF".to_owned(), crate::XmlValue::write_value(&self.VTotNF));
        fields.insert("GIBS".to_owned(), crate::XmlValue::write_value(&self.GIBS));
        fields.insert("GCBS".to_owned(), crate::XmlValue::write_value(&self.GCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCIBSMun {
    pub PAliqEfetMun: TSAliqEfetMunDesc2V2,
    pub VIBSMun: TSValorIBSMunDesc15V2,
}
impl crate::XmlValue for TCIBSMun {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PAliqEfetMun: crate::XmlValue::read_value(&_value["PAliqEfetMun"])?,
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PAliqEfetMun".to_owned(), crate::XmlValue::write_value(&self.PAliqEfetMun));
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCIBSUF {
    pub PAliqEfetUF: TSAliqEfetUFDesc2V2,
    pub VIBSUF: TSValorIBSUFDesc15V2,
}
impl crate::XmlValue for TCIBSUF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PAliqEfetUF: crate::XmlValue::read_value(&_value["PAliqEfetUF"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PAliqEfetUF".to_owned(), crate::XmlValue::write_value(&self.PAliqEfetUF));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCISSQN {
    pub VBC: TSBCDesc15V2,
    pub PAliq: TSAliqDesc2V2,
    pub VISSQN: TSISSQNDesc15V2,
}
impl crate::XmlValue for TCISSQN {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            PAliq: crate::XmlValue::read_value(&_value["PAliq"])?,
            VISSQN: crate::XmlValue::read_value(&_value["VISSQN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("PAliq".to_owned(), crate::XmlValue::write_value(&self.PAliq));
        fields.insert("VISSQN".to_owned(), crate::XmlValue::write_value(&self.VISSQN));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfNFSeVia {
    pub ID: TSIDNFSeVia,
    pub TpAmb: TSTipoAmbiente,
    pub VerAplic: TSVersaoEmissor,
    pub CStat: TStat,
    pub DhEmi: TSEmissaoDateTimeUTC,
    pub DhCompet: TSCompetenciaDateTimeUTC,
    pub Subst: std::option::Option<std::boxed::Box<TCSubst>>,
    pub Fornec: TCFornec,
    pub Serv: TCServ,
    pub Valores: TCValores,
}
impl crate::XmlValue for TCInfNFSeVia {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            DhEmi: crate::XmlValue::read_value(&_value["DhEmi"])?,
            DhCompet: crate::XmlValue::read_value(&_value["DhCompet"])?,
            Subst: crate::XmlValue::read_value(&_value["Subst"])?,
            Fornec: crate::XmlValue::read_value(&_value["Fornec"])?,
            Serv: crate::XmlValue::read_value(&_value["Serv"])?,
            Valores: crate::XmlValue::read_value(&_value["Valores"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("VerAplic".to_owned(), crate::XmlValue::write_value(&self.VerAplic));
        fields.insert("CStat".to_owned(), crate::XmlValue::write_value(&self.CStat));
        fields.insert("DhEmi".to_owned(), crate::XmlValue::write_value(&self.DhEmi));
        fields.insert("DhCompet".to_owned(), crate::XmlValue::write_value(&self.DhCompet));
        fields.insert("Subst".to_owned(), crate::XmlValue::write_value(&self.Subst));
        fields.insert("Fornec".to_owned(), crate::XmlValue::write_value(&self.Fornec));
        fields.insert("Serv".to_owned(), crate::XmlValue::write_value(&self.Serv));
        fields.insert("Valores".to_owned(), crate::XmlValue::write_value(&self.Valores));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfProtNFSeVia {
    pub InfProt: TCProtNFSeVia,
}
impl crate::XmlValue for TCInfProtNFSeVia {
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
pub struct TCNFSeVia {
    pub Versao: TSVerNFSeVia,
    pub InfNFSeVia: TCInfNFSeVia,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TCNFSeVia {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            InfNFSeVia: crate::XmlValue::read_value(&_value["InfNFSeVia"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("InfNFSeVia".to_owned(), crate::XmlValue::write_value(&self.InfNFSeVia));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCNFSeViaProc {
    pub NFSeVia: TCNFSeVia,
    pub ProtNFSeVia: TCInfProtNFSeVia,
}
impl crate::XmlValue for TCNFSeViaProc {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NFSeVia: crate::XmlValue::read_value(&_value["NFSeVia"])?,
            ProtNFSeVia: crate::XmlValue::read_value(&_value["ProtNFSeVia"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NFSeVia".to_owned(), crate::XmlValue::write_value(&self.NFSeVia));
        fields.insert("ProtNFSeVia".to_owned(), crate::XmlValue::write_value(&self.ProtNFSeVia));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCPiscofins {
    pub CST: TSTipoCST,
    pub VBCPISCOFINS: std::option::Option<std::boxed::Box<TSBCPISCOFINSDesc15V2>>,
    pub PAliqPIS: std::option::Option<std::boxed::Box<TSAliqPISDesc2V2>>,
    pub PAliqCOFINS: std::option::Option<std::boxed::Box<TSAliqCOFINSDesc2V2>>,
    pub VPIS: std::option::Option<std::boxed::Box<TSPISDesc15V2>>,
    pub VCOFINS: std::option::Option<std::boxed::Box<TSCOFINSDesc15V2>>,
}
impl crate::XmlValue for TCPiscofins {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            VBCPISCOFINS: crate::XmlValue::read_value(&_value["VBCPISCOFINS"])?,
            PAliqPIS: crate::XmlValue::read_value(&_value["PAliqPIS"])?,
            PAliqCOFINS: crate::XmlValue::read_value(&_value["PAliqCOFINS"])?,
            VPIS: crate::XmlValue::read_value(&_value["VPIS"])?,
            VCOFINS: crate::XmlValue::read_value(&_value["VCOFINS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("VBCPISCOFINS".to_owned(), crate::XmlValue::write_value(&self.VBCPISCOFINS));
        fields.insert("PAliqPIS".to_owned(), crate::XmlValue::write_value(&self.PAliqPIS));
        fields.insert("PAliqCOFINS".to_owned(), crate::XmlValue::write_value(&self.PAliqCOFINS));
        fields.insert("VPIS".to_owned(), crate::XmlValue::write_value(&self.VPIS));
        fields.insert("VCOFINS".to_owned(), crate::XmlValue::write_value(&self.VCOFINS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCProtNFSeVia {
    pub TpAmb: TSTipoAmbiente,
    pub VerAplic: TSVersaoEmissor,
    pub ChNFSeVia: TSChaveNFSeVia,
    pub DhRecbto: TSDateTimeUTC,
    pub NProt: TSNumProtocolo,
}
impl crate::XmlValue for TCProtNFSeVia {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            ChNFSeVia: crate::XmlValue::read_value(&_value["ChNFSeVia"])?,
            DhRecbto: crate::XmlValue::read_value(&_value["DhRecbto"])?,
            NProt: crate::XmlValue::read_value(&_value["NProt"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("VerAplic".to_owned(), crate::XmlValue::write_value(&self.VerAplic));
        fields.insert("ChNFSeVia".to_owned(), crate::XmlValue::write_value(&self.ChNFSeVia));
        fields.insert("DhRecbto".to_owned(), crate::XmlValue::write_value(&self.DhRecbto));
        fields.insert("NProt".to_owned(), crate::XmlValue::write_value(&self.NProt));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCServ {
    pub CLocOper: TSLocOperCodMunIBGE,
    pub XLocOper: TSLocOperDesc150,
    pub CPracaEmi: TSPracaEmiCodigo,
    pub XPracaEmi: TSPracaEmiDesc150,
    pub KmPracaEmi: TSKmPracaEmi,
    pub CLocEmi: TSLocEmiCodMunIBGE,
    pub XLocEmi: TSLocEmiDesc150,
    pub NNFSeVia: TSNumNFSeVia,
    pub Serie: TSSerie,
    pub CTribNac: TSCodTribNac,
    pub CNBS: TSNBS,
    pub ExplVia: TCExplVia,
}
impl crate::XmlValue for TCServ {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CLocOper: crate::XmlValue::read_value(&_value["CLocOper"])?,
            XLocOper: crate::XmlValue::read_value(&_value["XLocOper"])?,
            CPracaEmi: crate::XmlValue::read_value(&_value["CPracaEmi"])?,
            XPracaEmi: crate::XmlValue::read_value(&_value["XPracaEmi"])?,
            KmPracaEmi: crate::XmlValue::read_value(&_value["KmPracaEmi"])?,
            CLocEmi: crate::XmlValue::read_value(&_value["CLocEmi"])?,
            XLocEmi: crate::XmlValue::read_value(&_value["XLocEmi"])?,
            NNFSeVia: crate::XmlValue::read_value(&_value["NNFSeVia"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            CTribNac: crate::XmlValue::read_value(&_value["CTribNac"])?,
            CNBS: crate::XmlValue::read_value(&_value["CNBS"])?,
            ExplVia: crate::XmlValue::read_value(&_value["ExplVia"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CLocOper".to_owned(), crate::XmlValue::write_value(&self.CLocOper));
        fields.insert("XLocOper".to_owned(), crate::XmlValue::write_value(&self.XLocOper));
        fields.insert("CPracaEmi".to_owned(), crate::XmlValue::write_value(&self.CPracaEmi));
        fields.insert("XPracaEmi".to_owned(), crate::XmlValue::write_value(&self.XPracaEmi));
        fields.insert("KmPracaEmi".to_owned(), crate::XmlValue::write_value(&self.KmPracaEmi));
        fields.insert("CLocEmi".to_owned(), crate::XmlValue::write_value(&self.CLocEmi));
        fields.insert("XLocEmi".to_owned(), crate::XmlValue::write_value(&self.XLocEmi));
        fields.insert("NNFSeVia".to_owned(), crate::XmlValue::write_value(&self.NNFSeVia));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("CTribNac".to_owned(), crate::XmlValue::write_value(&self.CTribNac));
        fields.insert("CNBS".to_owned(), crate::XmlValue::write_value(&self.CNBS));
        fields.insert("ExplVia".to_owned(), crate::XmlValue::write_value(&self.ExplVia));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCSubst {
    pub ChSubstda: TSChaveNFSeVia,
    pub CMotivo: TSMotivoSubstituicao,
    pub XMotivo: std::option::Option<std::boxed::Box<TSDescricaoMotivoSubstituicao>>,
}
impl crate::XmlValue for TCSubst {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChSubstda: crate::XmlValue::read_value(&_value["ChSubstda"])?,
            CMotivo: crate::XmlValue::read_value(&_value["CMotivo"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChSubstda".to_owned(), crate::XmlValue::write_value(&self.ChSubstda));
        fields.insert("CMotivo".to_owned(), crate::XmlValue::write_value(&self.CMotivo));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTrib {
    pub ISSQN: TCISSQN,
    pub TribFed: std::option::Option<std::boxed::Box<TCTribFed>>,
    pub Ibscbs: std::option::Option<std::boxed::Box<TCIBSCBS>>,
}
impl crate::XmlValue for TCTrib {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ISSQN: crate::XmlValue::read_value(&_value["ISSQN"])?,
            TribFed: crate::XmlValue::read_value(&_value["TribFed"])?,
            Ibscbs: crate::XmlValue::read_value(&_value["Ibscbs"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ISSQN".to_owned(), crate::XmlValue::write_value(&self.ISSQN));
        fields.insert("TribFed".to_owned(), crate::XmlValue::write_value(&self.TribFed));
        fields.insert("Ibscbs".to_owned(), crate::XmlValue::write_value(&self.Ibscbs));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTribFed {
    pub Piscofins: std::option::Option<std::boxed::Box<TCPiscofins>>,
}
impl crate::XmlValue for TCTribFed {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Piscofins: crate::XmlValue::read_value(&_value["Piscofins"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Piscofins".to_owned(), crate::XmlValue::write_value(&self.Piscofins));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCValores {
    pub VServ: TSServDesc15V2,
    pub ModPagamento: TSModPagamento,
    pub VDescCondIncond: std::option::Option<std::boxed::Box<TCDescCondIncond>>,
    pub Trib: TCTrib,
}
impl crate::XmlValue for TCValores {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VServ: crate::XmlValue::read_value(&_value["VServ"])?,
            ModPagamento: crate::XmlValue::read_value(&_value["ModPagamento"])?,
            VDescCondIncond: crate::XmlValue::read_value(&_value["VDescCondIncond"])?,
            Trib: crate::XmlValue::read_value(&_value["Trib"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VServ".to_owned(), crate::XmlValue::write_value(&self.VServ));
        fields.insert("ModPagamento".to_owned(), crate::XmlValue::write_value(&self.ModPagamento));
        fields.insert("VDescCondIncond".to_owned(), crate::XmlValue::write_value(&self.VDescCondIncond));
        fields.insert("Trib".to_owned(), crate::XmlValue::write_value(&self.Trib));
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
pub struct NFSeViaProc {
    pub XMLName: std::string::String,
    pub Content: TCNFSeViaProc,
}
impl crate::XmlValue for NFSeViaProc {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"NFSeViaProc":[["XMLName","http://www.sped.fazenda.gov.br/nfsevia nfseViaProc","string",false],["Content","","TCNFSeViaProc",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TCCBS":[["PAliq","http://www.sped.fazenda.gov.br/nfsevia pAliq","TSPercCBSDesc2V2",false],["VCBS","http://www.sped.fazenda.gov.br/nfsevia vCBS","TSValorCBSDesc15V2",false]],"TCDescCondIncond":[["VDescIncond","http://www.sped.fazenda.gov.br/nfsevia vDescIncond,omitempty","TSDescIncondDesc15V2",false],["VDescCond","http://www.sped.fazenda.gov.br/nfsevia vDescCond,omitempty","TSDescCondDesc15V2",false]],"TCExigSusp":[["TpSusp","http://www.sped.fazenda.gov.br/nfsevia tpSusp","TSOpExigSuspensa",false],["NProcesso","http://www.sped.fazenda.gov.br/nfsevia nProcesso","TSNumProcExigSuspensa",false]],"TCExplVia":[["CategVeic","http://www.sped.fazenda.gov.br/nfsevia categVeic","TSCategoriaVeiculo",false],["Sentido","http://www.sped.fazenda.gov.br/nfsevia sentido","TSSentido",false],["Placa","http://www.sped.fazenda.gov.br/nfsevia placa","TSPlaca",false],["CodAcessoPed","http://www.sped.fazenda.gov.br/nfsevia codAcessoPed","TSCodAcessoPedagio",false],["ModPassagem","http://www.sped.fazenda.gov.br/nfsevia modPassagem","TSModPassagem",false],["CodContrato","http://www.sped.fazenda.gov.br/nfsevia codContrato","TSCodContrato",false],["XInfComp","http://www.sped.fazenda.gov.br/nfsevia xInfComp,omitempty","TSDesc2000",false]],"TCFornec":[["CNPJ","http://www.sped.fazenda.gov.br/nfsevia CNPJ","TSCNPJFornec",false],["XNome","http://www.sped.fazenda.gov.br/nfsevia xNome,omitempty","TSNomeFornecDesc150",false],["CMun","http://www.sped.fazenda.gov.br/nfsevia cMun","TSMunFornec",false]],"TCGIBS":[["VIBSTot","http://www.sped.fazenda.gov.br/nfsevia vIBSTot","TSIBSTotDesc15V2",false],["UF","http://www.sped.fazenda.gov.br/nfsevia uf","TCIBSUF",false],["Mun","http://www.sped.fazenda.gov.br/nfsevia mun","TCIBSMun",false]],"TCIBSCBS":[["CST","http://www.sped.fazenda.gov.br/nfsevia CST","TSCodCST",false],["CClassTrib","http://www.sped.fazenda.gov.br/nfsevia cClassTrib","TSCodClassTrib",false],["CIndOp","http://www.sped.fazenda.gov.br/nfsevia cIndOp","TSIndOperacao",false],["VBC","http://www.sped.fazenda.gov.br/nfsevia vBC","TSBCIBSCBSDesc15V2",false],["VLiq","http://www.sped.fazenda.gov.br/nfsevia vLiq","TSLiqIBSCBSDesc15V2",false],["VTotNF","http://www.sped.fazenda.gov.br/nfsevia vTotNF","TSTotNFIBSCBSDesc15V2",false],["GIBS","http://www.sped.fazenda.gov.br/nfsevia gIBS","TCGIBS",false],["GCBS","http://www.sped.fazenda.gov.br/nfsevia gCBS","TCCBS",false]],"TCIBSMun":[["PAliqEfetMun","http://www.sped.fazenda.gov.br/nfsevia pAliqEfetMun","TSAliqEfetMunDesc2V2",false],["VIBSMun","http://www.sped.fazenda.gov.br/nfsevia vIBSMun","TSValorIBSMunDesc15V2",false]],"TCIBSUF":[["PAliqEfetUF","http://www.sped.fazenda.gov.br/nfsevia pAliqEfetUF","TSAliqEfetUFDesc2V2",false],["VIBSUF","http://www.sped.fazenda.gov.br/nfsevia vIBSUF","TSValorIBSUFDesc15V2",false]],"TCISSQN":[["VBC","http://www.sped.fazenda.gov.br/nfsevia vBC","TSBCDesc15V2",false],["PAliq","http://www.sped.fazenda.gov.br/nfsevia pAliq","TSAliqDesc2V2",false],["VISSQN","http://www.sped.fazenda.gov.br/nfsevia vISSQN","TSISSQNDesc15V2",false]],"TCInfNFSeVia":[["ID","id,attr","TSIDNFSeVia",false],["TpAmb","http://www.sped.fazenda.gov.br/nfsevia tpAmb","TSTipoAmbiente",false],["VerAplic","http://www.sped.fazenda.gov.br/nfsevia verAplic","TSVersaoEmissor",false],["CStat","http://www.sped.fazenda.gov.br/nfsevia cStat","TStat",false],["DhEmi","http://www.sped.fazenda.gov.br/nfsevia dhEmi","TSEmissaoDateTimeUTC",false],["DhCompet","http://www.sped.fazenda.gov.br/nfsevia dhCompet","TSCompetenciaDateTimeUTC",false],["Subst","http://www.sped.fazenda.gov.br/nfsevia subst,omitempty","TCSubst",false],["Fornec","http://www.sped.fazenda.gov.br/nfsevia fornec","TCFornec",false],["Serv","http://www.sped.fazenda.gov.br/nfsevia serv","TCServ",false],["Valores","http://www.sped.fazenda.gov.br/nfsevia valores","TCValores",false]],"TCInfProtNFSeVia":[["InfProt","http://www.sped.fazenda.gov.br/nfsevia infProt","TCProtNFSeVia",false]],"TCNFSeVia":[["Versao","versao,attr","TSVerNFSeVia",false],["InfNFSeVia","http://www.sped.fazenda.gov.br/nfsevia infNFSeVia","TCInfNFSeVia",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TCNFSeViaProc":[["NFSeVia","http://www.sped.fazenda.gov.br/nfsevia NFSeVia","TCNFSeVia",false],["ProtNFSeVia","http://www.sped.fazenda.gov.br/nfsevia protNFSeVia","TCInfProtNFSeVia",false]],"TCPiscofins":[["CST","http://www.sped.fazenda.gov.br/nfsevia CST","TSTipoCST",false],["VBCPISCOFINS","http://www.sped.fazenda.gov.br/nfsevia vBCPisCofins,omitempty","TSBCPISCOFINSDesc15V2",false],["PAliqPIS","http://www.sped.fazenda.gov.br/nfsevia pAliqPis,omitempty","TSAliqPISDesc2V2",false],["PAliqCOFINS","http://www.sped.fazenda.gov.br/nfsevia pAliqCofins,omitempty","TSAliqCOFINSDesc2V2",false],["VPIS","http://www.sped.fazenda.gov.br/nfsevia vPis,omitempty","TSPISDesc15V2",false],["VCOFINS","http://www.sped.fazenda.gov.br/nfsevia vCofins,omitempty","TSCOFINSDesc15V2",false]],"TCProtNFSeVia":[["TpAmb","http://www.sped.fazenda.gov.br/nfsevia tpAmb","TSTipoAmbiente",false],["VerAplic","http://www.sped.fazenda.gov.br/nfsevia verAplic","TSVersaoEmissor",false],["ChNFSeVia","http://www.sped.fazenda.gov.br/nfsevia chNFSeVia","TSChaveNFSeVia",false],["DhRecbto","http://www.sped.fazenda.gov.br/nfsevia dhRecbto","TSDateTimeUTC",false],["NProt","http://www.sped.fazenda.gov.br/nfsevia nProt","TSNumProtocolo",false]],"TCServ":[["CLocOper","http://www.sped.fazenda.gov.br/nfsevia cLocOper","TSLocOperCodMunIBGE",false],["XLocOper","http://www.sped.fazenda.gov.br/nfsevia xLocOper","TSLocOperDesc150",false],["CPracaEmi","http://www.sped.fazenda.gov.br/nfsevia cPracaEmi","TSPracaEmiCodigo",false],["XPracaEmi","http://www.sped.fazenda.gov.br/nfsevia xPracaEmi","TSPracaEmiDesc150",false],["KmPracaEmi","http://www.sped.fazenda.gov.br/nfsevia kmPracaEmi","TSKmPracaEmi",false],["CLocEmi","http://www.sped.fazenda.gov.br/nfsevia cLocEmi","TSLocEmiCodMunIBGE",false],["XLocEmi","http://www.sped.fazenda.gov.br/nfsevia xLocEmi","TSLocEmiDesc150",false],["NNFSeVia","http://www.sped.fazenda.gov.br/nfsevia nNFSeVia","TSNumNFSeVia",false],["Serie","http://www.sped.fazenda.gov.br/nfsevia serie","TSSerie",false],["CTribNac","http://www.sped.fazenda.gov.br/nfsevia cTribNac","TSCodTribNac",false],["CNBS","http://www.sped.fazenda.gov.br/nfsevia cNBS","TSNBS",false],["ExplVia","http://www.sped.fazenda.gov.br/nfsevia explVia","TCExplVia",false]],"TCSubst":[["ChSubstda","http://www.sped.fazenda.gov.br/nfsevia chSubstda","TSChaveNFSeVia",false],["CMotivo","http://www.sped.fazenda.gov.br/nfsevia cMotivo","TSMotivoSubstituicao",false],["XMotivo","http://www.sped.fazenda.gov.br/nfsevia xMotivo,omitempty","TSDescricaoMotivoSubstituicao",false]],"TCTrib":[["ISSQN","http://www.sped.fazenda.gov.br/nfsevia issqn","TCISSQN",false],["TribFed","http://www.sped.fazenda.gov.br/nfsevia tribFed,omitempty","TCTribFed",false],["Ibscbs","http://www.sped.fazenda.gov.br/nfsevia ibscbs,omitempty","TCIBSCBS",false]],"TCTribFed":[["Piscofins","http://www.sped.fazenda.gov.br/nfsevia piscofins,omitempty","TCPiscofins",false]],"TCValores":[["VServ","http://www.sped.fazenda.gov.br/nfsevia vServ","TSServDesc15V2",false],["ModPagamento","http://www.sped.fazenda.gov.br/nfsevia modPagamento","TSModPagamento",false],["VDescCondIncond","http://www.sped.fazenda.gov.br/nfsevia vDescCondIncond,omitempty","TCDescCondIncond",false],["Trib","http://www.sped.fazenda.gov.br/nfsevia trib","TCTrib",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]}"##;
