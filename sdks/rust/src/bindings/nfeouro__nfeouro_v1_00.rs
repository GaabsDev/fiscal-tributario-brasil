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
pub struct TCCompradorOuro {
    pub TpComp: TSTipoCompOuro,
    pub CNPJ: std::option::Option<std::boxed::Box<TSCNPJ>>,
    pub IDCPF: std::option::Option<std::boxed::Box<TCIDCPFCompVend>>,
    pub NIF: std::option::Option<std::boxed::Box<TSNIF>>,
    pub XNome: std::option::Option<std::boxed::Box<TSNomeFantasia>>,
    pub End: TCEnderecoVendedor,
    pub Fone: std::option::Option<std::boxed::Box<TSTelefone>>,
    pub Email: std::option::Option<std::boxed::Box<TSEmail>>,
}
impl crate::XmlValue for TCCompradorOuro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpComp: crate::XmlValue::read_value(&_value["TpComp"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            IDCPF: crate::XmlValue::read_value(&_value["IDCPF"])?,
            NIF: crate::XmlValue::read_value(&_value["NIF"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            End: crate::XmlValue::read_value(&_value["End"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpComp".to_owned(), crate::XmlValue::write_value(&self.TpComp));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("IDCPF".to_owned(), crate::XmlValue::write_value(&self.IDCPF));
        fields.insert("NIF".to_owned(), crate::XmlValue::write_value(&self.NIF));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("End".to_owned(), crate::XmlValue::write_value(&self.End));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCDAO {
    pub Versao: TVerNFeOuro,
    pub InfDAO: TCInfDAO,
    pub Signature: std::option::Option<std::boxed::Box<SignatureType>>,
}
impl crate::XmlValue for TCDAO {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            InfDAO: crate::XmlValue::read_value(&_value["InfDAO"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("InfDAO".to_owned(), crate::XmlValue::write_value(&self.InfDAO));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCDetInfoOuro {
    pub TpOuro: TSTipologiaOuro,
    pub TeorOuro: TSDec2V2,
    pub Metodo: TSMetodoPurezaOuro,
    pub QtdOuroBruto: TSDec15V2,
    pub CNCM: TSNomComumMercosul,
}
impl crate::XmlValue for TCDetInfoOuro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpOuro: crate::XmlValue::read_value(&_value["TpOuro"])?,
            TeorOuro: crate::XmlValue::read_value(&_value["TeorOuro"])?,
            Metodo: crate::XmlValue::read_value(&_value["Metodo"])?,
            QtdOuroBruto: crate::XmlValue::read_value(&_value["QtdOuroBruto"])?,
            CNCM: crate::XmlValue::read_value(&_value["CNCM"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpOuro".to_owned(), crate::XmlValue::write_value(&self.TpOuro));
        fields.insert("TeorOuro".to_owned(), crate::XmlValue::write_value(&self.TeorOuro));
        fields.insert("Metodo".to_owned(), crate::XmlValue::write_value(&self.Metodo));
        fields.insert("QtdOuroBruto".to_owned(), crate::XmlValue::write_value(&self.QtdOuroBruto));
        fields.insert("CNCM".to_owned(), crate::XmlValue::write_value(&self.CNCM));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCDetOuro {
    pub VUnGrOuro: TSDec15V2,
    pub InfOuro: std::vec::Vec<TCDetInfoOuro>,
}
impl crate::XmlValue for TCDetOuro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VUnGrOuro: crate::XmlValue::read_value(&_value["VUnGrOuro"])?,
            InfOuro: crate::XmlValue::read_value(&_value["InfOuro"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VUnGrOuro".to_owned(), crate::XmlValue::write_value(&self.VUnGrOuro));
        fields.insert("InfOuro".to_owned(), crate::XmlValue::write_value(&self.InfOuro));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCEmitenteDAO {
    pub CNPJ: TSCNPJ,
    pub IM: TSInscMun,
    pub XNome: std::option::Option<std::boxed::Box<TSNomeFantasia>>,
    pub End: std::option::Option<std::boxed::Box<TCEnderecoEmit>>,
    pub Fone: std::option::Option<std::boxed::Box<TSTelefone>>,
    pub Email: std::option::Option<std::boxed::Box<TSEmail>>,
}
impl crate::XmlValue for TCEmitenteDAO {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            IM: crate::XmlValue::read_value(&_value["IM"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            End: crate::XmlValue::read_value(&_value["End"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("IM".to_owned(), crate::XmlValue::write_value(&self.IM));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("End".to_owned(), crate::XmlValue::write_value(&self.End));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCEndExterior {
    pub CPais: TSCodPaisISO,
    pub CEndPost: TSCodigoEndPostal,
    pub XCidade: TSCidade,
    pub XEstProvReg: TSEstadoProvRegiao,
}
impl crate::XmlValue for TCEndExterior {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CPais: crate::XmlValue::read_value(&_value["CPais"])?,
            CEndPost: crate::XmlValue::read_value(&_value["CEndPost"])?,
            XCidade: crate::XmlValue::read_value(&_value["XCidade"])?,
            XEstProvReg: crate::XmlValue::read_value(&_value["XEstProvReg"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CPais".to_owned(), crate::XmlValue::write_value(&self.CPais));
        fields.insert("CEndPost".to_owned(), crate::XmlValue::write_value(&self.CEndPost));
        fields.insert("XCidade".to_owned(), crate::XmlValue::write_value(&self.XCidade));
        fields.insert("XEstProvReg".to_owned(), crate::XmlValue::write_value(&self.XEstProvReg));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCEndNacional {
    pub CMun: TSCodMunIBGE,
    pub CEP: TSCEP,
}
impl crate::XmlValue for TCEndNacional {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CMun: crate::XmlValue::read_value(&_value["CMun"])?,
            CEP: crate::XmlValue::read_value(&_value["CEP"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CMun".to_owned(), crate::XmlValue::write_value(&self.CMun));
        fields.insert("CEP".to_owned(), crate::XmlValue::write_value(&self.CEP));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCEnderecoEmit {
    pub CMun: TSCodMunIBGE,
    pub CEP: TSCEP,
    pub XLgr: TSLogradouro,
    pub Nro: TSNumeroEndereco,
    pub XCpl: std::option::Option<std::boxed::Box<TSComplementoEndereco>>,
    pub XBairro: TSBairro,
}
impl crate::XmlValue for TCEnderecoEmit {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CMun: crate::XmlValue::read_value(&_value["CMun"])?,
            CEP: crate::XmlValue::read_value(&_value["CEP"])?,
            XLgr: crate::XmlValue::read_value(&_value["XLgr"])?,
            Nro: crate::XmlValue::read_value(&_value["Nro"])?,
            XCpl: crate::XmlValue::read_value(&_value["XCpl"])?,
            XBairro: crate::XmlValue::read_value(&_value["XBairro"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CMun".to_owned(), crate::XmlValue::write_value(&self.CMun));
        fields.insert("CEP".to_owned(), crate::XmlValue::write_value(&self.CEP));
        fields.insert("XLgr".to_owned(), crate::XmlValue::write_value(&self.XLgr));
        fields.insert("Nro".to_owned(), crate::XmlValue::write_value(&self.Nro));
        fields.insert("XCpl".to_owned(), crate::XmlValue::write_value(&self.XCpl));
        fields.insert("XBairro".to_owned(), crate::XmlValue::write_value(&self.XBairro));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCEnderecoPostoAtend {
    pub CMun: TSCodMunIBGE,
    pub CEP: std::option::Option<std::boxed::Box<TSCEP>>,
    pub XLgr: TSLogradouro,
    pub Nro: TSNumeroEndereco,
    pub XCpl: std::option::Option<std::boxed::Box<TSComplementoEndereco>>,
    pub XBairro: TSBairro,
}
impl crate::XmlValue for TCEnderecoPostoAtend {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CMun: crate::XmlValue::read_value(&_value["CMun"])?,
            CEP: crate::XmlValue::read_value(&_value["CEP"])?,
            XLgr: crate::XmlValue::read_value(&_value["XLgr"])?,
            Nro: crate::XmlValue::read_value(&_value["Nro"])?,
            XCpl: crate::XmlValue::read_value(&_value["XCpl"])?,
            XBairro: crate::XmlValue::read_value(&_value["XBairro"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CMun".to_owned(), crate::XmlValue::write_value(&self.CMun));
        fields.insert("CEP".to_owned(), crate::XmlValue::write_value(&self.CEP));
        fields.insert("XLgr".to_owned(), crate::XmlValue::write_value(&self.XLgr));
        fields.insert("Nro".to_owned(), crate::XmlValue::write_value(&self.Nro));
        fields.insert("XCpl".to_owned(), crate::XmlValue::write_value(&self.XCpl));
        fields.insert("XBairro".to_owned(), crate::XmlValue::write_value(&self.XBairro));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCEnderecoVendedor {
    pub EndNac: std::option::Option<std::boxed::Box<TCEndNacional>>,
    pub EndExt: std::option::Option<std::boxed::Box<TCEndExterior>>,
    pub XLgr: TSLogradouro,
    pub Nro: TSNumeroEndereco,
    pub XCpl: std::option::Option<std::boxed::Box<TSComplementoEndereco>>,
    pub XBairro: TSBairro,
}
impl crate::XmlValue for TCEnderecoVendedor {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            EndNac: crate::XmlValue::read_value(&_value["EndNac"])?,
            EndExt: crate::XmlValue::read_value(&_value["EndExt"])?,
            XLgr: crate::XmlValue::read_value(&_value["XLgr"])?,
            Nro: crate::XmlValue::read_value(&_value["Nro"])?,
            XCpl: crate::XmlValue::read_value(&_value["XCpl"])?,
            XBairro: crate::XmlValue::read_value(&_value["XBairro"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("EndNac".to_owned(), crate::XmlValue::write_value(&self.EndNac));
        fields.insert("EndExt".to_owned(), crate::XmlValue::write_value(&self.EndExt));
        fields.insert("XLgr".to_owned(), crate::XmlValue::write_value(&self.XLgr));
        fields.insert("Nro".to_owned(), crate::XmlValue::write_value(&self.Nro));
        fields.insert("XCpl".to_owned(), crate::XmlValue::write_value(&self.XCpl));
        fields.insert("XBairro".to_owned(), crate::XmlValue::write_value(&self.XBairro));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCIDCNPJVendedor {
    pub CNPJ: TSCNPJ,
    pub CPFRepPJ: TSCPF,
}
impl crate::XmlValue for TCIDCNPJVendedor {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPFRepPJ: crate::XmlValue::read_value(&_value["CPFRepPJ"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPFRepPJ".to_owned(), crate::XmlValue::write_value(&self.CPFRepPJ));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCIDCPFCompVend {
    pub CPF: TSCPF,
    pub NDI: TSNumDocIdent,
    pub OrgExp: TSDesc60,
}
impl crate::XmlValue for TCIDCPFCompVend {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            NDI: crate::XmlValue::read_value(&_value["NDI"])?,
            OrgExp: crate::XmlValue::read_value(&_value["OrgExp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("NDI".to_owned(), crate::XmlValue::write_value(&self.NDI));
        fields.insert("OrgExp".to_owned(), crate::XmlValue::write_value(&self.OrgExp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCIDTranspOuro {
    pub CNPJ: std::option::Option<std::boxed::Box<TSCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TSCPF>>,
    pub XNome: TSNomeFantasia,
    pub CMunOr: TSCodMunIBGE,
    pub CMunDest: TSCodMunIBGE,
}
impl crate::XmlValue for TCIDTranspOuro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            CMunOr: crate::XmlValue::read_value(&_value["CMunOr"])?,
            CMunDest: crate::XmlValue::read_value(&_value["CMunDest"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("CMunOr".to_owned(), crate::XmlValue::write_value(&self.CMunOr));
        fields.insert("CMunDest".to_owned(), crate::XmlValue::write_value(&self.CMunDest));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfAquisOuro {
    pub NTitLavra: TSNumTitLavra,
    pub CNPJ: std::option::Option<std::boxed::Box<TSCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TSCPF>>,
    pub NProcPermLavra: TSNumProcPermLavra,
    pub CMun: TSCodMunIBGE,
    pub AreaLavra: TSDesc255,
    pub FaseProcPerm: TSTipoFaseProcPerm,
    pub SitPLG: TSTipoSituacoPLG,
    pub DtVencPLG: TSData,
    pub NLicAmb: TSNumLicAmbiental,
    pub OrgLicAmb: TSDesc255,
    pub NGuia: std::option::Option<std::boxed::Box<TSNumGuia>>,
    pub DEmisGuia: std::option::Option<std::boxed::Box<TSData>>,
    pub DFimTrans: std::option::Option<std::boxed::Box<TSData>>,
    pub LocalAq: TCInfLocalAquis,
    pub PgtoOp: std::option::Option<std::boxed::Box<TCInfPgtoAquis>>,
}
impl crate::XmlValue for TCInfAquisOuro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NTitLavra: crate::XmlValue::read_value(&_value["NTitLavra"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            NProcPermLavra: crate::XmlValue::read_value(&_value["NProcPermLavra"])?,
            CMun: crate::XmlValue::read_value(&_value["CMun"])?,
            AreaLavra: crate::XmlValue::read_value(&_value["AreaLavra"])?,
            FaseProcPerm: crate::XmlValue::read_value(&_value["FaseProcPerm"])?,
            SitPLG: crate::XmlValue::read_value(&_value["SitPLG"])?,
            DtVencPLG: crate::XmlValue::read_value(&_value["DtVencPLG"])?,
            NLicAmb: crate::XmlValue::read_value(&_value["NLicAmb"])?,
            OrgLicAmb: crate::XmlValue::read_value(&_value["OrgLicAmb"])?,
            NGuia: crate::XmlValue::read_value(&_value["NGuia"])?,
            DEmisGuia: crate::XmlValue::read_value(&_value["DEmisGuia"])?,
            DFimTrans: crate::XmlValue::read_value(&_value["DFimTrans"])?,
            LocalAq: crate::XmlValue::read_value(&_value["LocalAq"])?,
            PgtoOp: crate::XmlValue::read_value(&_value["PgtoOp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NTitLavra".to_owned(), crate::XmlValue::write_value(&self.NTitLavra));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("NProcPermLavra".to_owned(), crate::XmlValue::write_value(&self.NProcPermLavra));
        fields.insert("CMun".to_owned(), crate::XmlValue::write_value(&self.CMun));
        fields.insert("AreaLavra".to_owned(), crate::XmlValue::write_value(&self.AreaLavra));
        fields.insert("FaseProcPerm".to_owned(), crate::XmlValue::write_value(&self.FaseProcPerm));
        fields.insert("SitPLG".to_owned(), crate::XmlValue::write_value(&self.SitPLG));
        fields.insert("DtVencPLG".to_owned(), crate::XmlValue::write_value(&self.DtVencPLG));
        fields.insert("NLicAmb".to_owned(), crate::XmlValue::write_value(&self.NLicAmb));
        fields.insert("OrgLicAmb".to_owned(), crate::XmlValue::write_value(&self.OrgLicAmb));
        fields.insert("NGuia".to_owned(), crate::XmlValue::write_value(&self.NGuia));
        fields.insert("DEmisGuia".to_owned(), crate::XmlValue::write_value(&self.DEmisGuia));
        fields.insert("DFimTrans".to_owned(), crate::XmlValue::write_value(&self.DFimTrans));
        fields.insert("LocalAq".to_owned(), crate::XmlValue::write_value(&self.LocalAq));
        fields.insert("PgtoOp".to_owned(), crate::XmlValue::write_value(&self.PgtoOp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfComercioExtOuro {
    pub NEdmov: TSNumEDmov,
    pub CMun: std::option::Option<std::boxed::Box<TSCodMunIBGE>>,
}
impl crate::XmlValue for TCInfComercioExtOuro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NEdmov: crate::XmlValue::read_value(&_value["NEdmov"])?,
            CMun: crate::XmlValue::read_value(&_value["CMun"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NEdmov".to_owned(), crate::XmlValue::write_value(&self.NEdmov));
        fields.insert("CMun".to_owned(), crate::XmlValue::write_value(&self.CMun));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfDAO {
    pub ID: TSIDDAO,
    pub TpAmb: TSTipoAmbiente,
    pub DhEmi: TSDateTimeUTC,
    pub VerAplic: TSVerAplic,
    pub SerieDAO: TSSerieDAO,
    pub NDAO: TSNumDAO,
    pub OpDAO: TSTipoOperDAO,
    pub TpOp: TSTipoPapelEmitente,
    pub DCompet: TSData,
    pub CMunEmi: TSCodMunIBGE,
    pub Subst: std::option::Option<std::boxed::Box<TCSubstituicao>>,
    pub Emit: TCEmitenteDAO,
    pub Vendedor: std::option::Option<std::boxed::Box<TCVendedorOuro>>,
    pub Comprador: std::option::Option<std::boxed::Box<TCCompradorOuro>>,
    pub Transp: std::option::Option<std::boxed::Box<TCTranspOuro>>,
    pub InfOp: TCInfOperOuro,
    pub NotasRef: std::option::Option<std::boxed::Box<TCNotasReferenc>>,
    pub Ouro: TCDetOuro,
    pub XInfComp: std::option::Option<std::boxed::Box<TSDesc255>>,
}
impl crate::XmlValue for TCInfDAO {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            DhEmi: crate::XmlValue::read_value(&_value["DhEmi"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            SerieDAO: crate::XmlValue::read_value(&_value["SerieDAO"])?,
            NDAO: crate::XmlValue::read_value(&_value["NDAO"])?,
            OpDAO: crate::XmlValue::read_value(&_value["OpDAO"])?,
            TpOp: crate::XmlValue::read_value(&_value["TpOp"])?,
            DCompet: crate::XmlValue::read_value(&_value["DCompet"])?,
            CMunEmi: crate::XmlValue::read_value(&_value["CMunEmi"])?,
            Subst: crate::XmlValue::read_value(&_value["Subst"])?,
            Emit: crate::XmlValue::read_value(&_value["Emit"])?,
            Vendedor: crate::XmlValue::read_value(&_value["Vendedor"])?,
            Comprador: crate::XmlValue::read_value(&_value["Comprador"])?,
            Transp: crate::XmlValue::read_value(&_value["Transp"])?,
            InfOp: crate::XmlValue::read_value(&_value["InfOp"])?,
            NotasRef: crate::XmlValue::read_value(&_value["NotasRef"])?,
            Ouro: crate::XmlValue::read_value(&_value["Ouro"])?,
            XInfComp: crate::XmlValue::read_value(&_value["XInfComp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("DhEmi".to_owned(), crate::XmlValue::write_value(&self.DhEmi));
        fields.insert("VerAplic".to_owned(), crate::XmlValue::write_value(&self.VerAplic));
        fields.insert("SerieDAO".to_owned(), crate::XmlValue::write_value(&self.SerieDAO));
        fields.insert("NDAO".to_owned(), crate::XmlValue::write_value(&self.NDAO));
        fields.insert("OpDAO".to_owned(), crate::XmlValue::write_value(&self.OpDAO));
        fields.insert("TpOp".to_owned(), crate::XmlValue::write_value(&self.TpOp));
        fields.insert("DCompet".to_owned(), crate::XmlValue::write_value(&self.DCompet));
        fields.insert("CMunEmi".to_owned(), crate::XmlValue::write_value(&self.CMunEmi));
        fields.insert("Subst".to_owned(), crate::XmlValue::write_value(&self.Subst));
        fields.insert("Emit".to_owned(), crate::XmlValue::write_value(&self.Emit));
        fields.insert("Vendedor".to_owned(), crate::XmlValue::write_value(&self.Vendedor));
        fields.insert("Comprador".to_owned(), crate::XmlValue::write_value(&self.Comprador));
        fields.insert("Transp".to_owned(), crate::XmlValue::write_value(&self.Transp));
        fields.insert("InfOp".to_owned(), crate::XmlValue::write_value(&self.InfOp));
        fields.insert("NotasRef".to_owned(), crate::XmlValue::write_value(&self.NotasRef));
        fields.insert("Ouro".to_owned(), crate::XmlValue::write_value(&self.Ouro));
        fields.insert("XInfComp".to_owned(), crate::XmlValue::write_value(&self.XInfComp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfLocalAquis {
    pub CPF: TSCPF,
    pub NUnicad: std::option::Option<std::boxed::Box<TSNumDoisDigitos>>,
    pub XNome: TSNomeFantasia,
    pub End: TCEnderecoPostoAtend,
    pub Fone: std::option::Option<std::boxed::Box<TSTelefone>>,
    pub Email: std::option::Option<std::boxed::Box<TSEmail>>,
}
impl crate::XmlValue for TCInfLocalAquis {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            NUnicad: crate::XmlValue::read_value(&_value["NUnicad"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            End: crate::XmlValue::read_value(&_value["End"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("NUnicad".to_owned(), crate::XmlValue::write_value(&self.NUnicad));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("End".to_owned(), crate::XmlValue::write_value(&self.End));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfNFeOuro {
}
impl crate::XmlValue for TCInfNFeOuro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let fields = serde_json::Map::new();
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfNegocOuro {
    pub NatOp: TSTipoNatNegocOuro,
    pub CustodCNPJ: std::option::Option<std::boxed::Box<TSCNPJ>>,
}
impl crate::XmlValue for TCInfNegocOuro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NatOp: crate::XmlValue::read_value(&_value["NatOp"])?,
            CustodCNPJ: crate::XmlValue::read_value(&_value["CustodCNPJ"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NatOp".to_owned(), crate::XmlValue::write_value(&self.NatOp));
        fields.insert("CustodCNPJ".to_owned(), crate::XmlValue::write_value(&self.CustodCNPJ));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfOperOuro {
    pub Aquis: std::option::Option<std::boxed::Box<TCInfAquisOuro>>,
    pub Regmin: std::option::Option<std::boxed::Box<TCRegAprMineral>>,
    pub Remes: std::option::Option<std::boxed::Box<TCInfRemessaOuro>>,
    pub Negoc: std::option::Option<std::boxed::Box<TCInfNegocOuro>>,
    pub Comex: std::option::Option<std::boxed::Box<TCInfComercioExtOuro>>,
}
impl crate::XmlValue for TCInfOperOuro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Aquis: crate::XmlValue::read_value(&_value["Aquis"])?,
            Regmin: crate::XmlValue::read_value(&_value["Regmin"])?,
            Remes: crate::XmlValue::read_value(&_value["Remes"])?,
            Negoc: crate::XmlValue::read_value(&_value["Negoc"])?,
            Comex: crate::XmlValue::read_value(&_value["Comex"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Aquis".to_owned(), crate::XmlValue::write_value(&self.Aquis));
        fields.insert("Regmin".to_owned(), crate::XmlValue::write_value(&self.Regmin));
        fields.insert("Remes".to_owned(), crate::XmlValue::write_value(&self.Remes));
        fields.insert("Negoc".to_owned(), crate::XmlValue::write_value(&self.Negoc));
        fields.insert("Comex".to_owned(), crate::XmlValue::write_value(&self.Comex));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfPgtoAquis {
    pub NBanco: TSNumBanco,
    pub NAgencia: TSNumAgencia,
    pub NConta: TSNumConta,
}
impl crate::XmlValue for TCInfPgtoAquis {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NBanco: crate::XmlValue::read_value(&_value["NBanco"])?,
            NAgencia: crate::XmlValue::read_value(&_value["NAgencia"])?,
            NConta: crate::XmlValue::read_value(&_value["NConta"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NBanco".to_owned(), crate::XmlValue::write_value(&self.NBanco));
        fields.insert("NAgencia".to_owned(), crate::XmlValue::write_value(&self.NAgencia));
        fields.insert("NConta".to_owned(), crate::XmlValue::write_value(&self.NConta));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfRemessaOuro {
    pub NatRem: TSTipoNatRemessa,
    pub CNPJ: std::option::Option<std::boxed::Box<TSCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TSCPF>>,
    pub XNome: std::option::Option<std::boxed::Box<TSNomeFantasia>>,
    pub End: std::option::Option<std::boxed::Box<TCEnderecoEmit>>,
    pub Fone: std::option::Option<std::boxed::Box<TSTelefone>>,
    pub Email: std::option::Option<std::boxed::Box<TSEmail>>,
}
impl crate::XmlValue for TCInfRemessaOuro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NatRem: crate::XmlValue::read_value(&_value["NatRem"])?,
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            End: crate::XmlValue::read_value(&_value["End"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NatRem".to_owned(), crate::XmlValue::write_value(&self.NatRem));
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("End".to_owned(), crate::XmlValue::write_value(&self.End));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCNFeOuro {
    pub Versao: TVerNFeOuro,
    pub InfNFeOuro: TCInfNFeOuro,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TCNFeOuro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            InfNFeOuro: crate::XmlValue::read_value(&_value["InfNFeOuro"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("InfNFeOuro".to_owned(), crate::XmlValue::write_value(&self.InfNFeOuro));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCNotasReferenc {
    pub ChaveAcesso: std::vec::Vec<TSChaveNFeOuro>,
}
impl crate::XmlValue for TCNotasReferenc {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChaveAcesso: crate::XmlValue::read_value(&_value["ChaveAcesso"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChaveAcesso".to_owned(), crate::XmlValue::write_value(&self.ChaveAcesso));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRegAprMineral {
    pub XInfo: TSDescPrimVendaOuro,
}
impl crate::XmlValue for TCRegAprMineral {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XInfo: crate::XmlValue::read_value(&_value["XInfo"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XInfo".to_owned(), crate::XmlValue::write_value(&self.XInfo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCSubstituicao {
    pub ChSubstda: TSChaveNFeOuro,
    pub CMotivo: TSCodMotivSubst,
    pub XMotivo: std::option::Option<std::boxed::Box<TSMotivo>>,
}
impl crate::XmlValue for TCSubstituicao {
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
pub struct TCTranspOuro {
    pub IDTransp: std::vec::Vec<TCIDTranspOuro>,
}
impl crate::XmlValue for TCTranspOuro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IDTransp: crate::XmlValue::read_value(&_value["IDTransp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IDTransp".to_owned(), crate::XmlValue::write_value(&self.IDTransp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCVendedorOuro {
    pub TpVend: TSTipoVendOuro,
    pub IDCNPJ: std::option::Option<std::boxed::Box<TCIDCNPJVendedor>>,
    pub IDCPF: std::option::Option<std::boxed::Box<TCIDCPFCompVend>>,
    pub NIF: std::option::Option<std::boxed::Box<TSNIF>>,
    pub XNome: std::option::Option<std::boxed::Box<TSNomeFantasia>>,
    pub NRegVend: std::option::Option<std::boxed::Box<TSNumRegComercVend>>,
    pub End: TCEnderecoVendedor,
    pub Fone: std::option::Option<std::boxed::Box<TSTelefone>>,
    pub Email: std::option::Option<std::boxed::Box<TSEmail>>,
}
impl crate::XmlValue for TCVendedorOuro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TpVend: crate::XmlValue::read_value(&_value["TpVend"])?,
            IDCNPJ: crate::XmlValue::read_value(&_value["IDCNPJ"])?,
            IDCPF: crate::XmlValue::read_value(&_value["IDCPF"])?,
            NIF: crate::XmlValue::read_value(&_value["NIF"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            NRegVend: crate::XmlValue::read_value(&_value["NRegVend"])?,
            End: crate::XmlValue::read_value(&_value["End"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TpVend".to_owned(), crate::XmlValue::write_value(&self.TpVend));
        fields.insert("IDCNPJ".to_owned(), crate::XmlValue::write_value(&self.IDCNPJ));
        fields.insert("IDCPF".to_owned(), crate::XmlValue::write_value(&self.IDCPF));
        fields.insert("NIF".to_owned(), crate::XmlValue::write_value(&self.NIF));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("NRegVend".to_owned(), crate::XmlValue::write_value(&self.NRegVend));
        fields.insert("End".to_owned(), crate::XmlValue::write_value(&self.End));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
pub type TSBairro = std::string::String;
pub type TSCEP = std::string::String;
pub type TSCNPJ = std::string::String;
pub type TSCPF = std::string::String;
pub type TSChaveNFeOuro = std::string::String;
pub type TSCidade = std::string::String;
pub type TSCodMotivSubst = std::string::String;
pub type TSCodMunIBGE = std::string::String;
pub type TSCodPaisISO = std::string::String;
pub type TSCodigoEndPostal = std::string::String;
pub type TSComplementoEndereco = std::string::String;
pub type TSData = std::string::String;
pub type TSDateTimeUTC = std::string::String;
pub type TSDec15V2 = std::string::String;
pub type TSDec1V2 = std::string::String;
pub type TSDec2V2 = std::string::String;
pub type TSDesc255 = std::string::String;
pub type TSDesc60 = std::string::String;
pub type TSDescPrimVendaOuro = std::string::String;
pub type TSEmail = std::string::String;
pub type TSEstadoProvRegiao = std::string::String;
pub type TSIDDAO = std::string::String;
pub type TSInscMun = std::string::String;
pub type TSLogradouro = std::string::String;
pub type TSMetodoPurezaOuro = std::string::String;
pub type TSMotivo = std::string::String;
pub type TSNIF = std::string::String;
pub type TSNomComumMercosul = std::string::String;
pub type TSNomeFantasia = std::string::String;
pub type TSNumAgencia = std::string::String;
pub type TSNumBanco = std::string::String;
pub type TSNumConta = std::string::String;
pub type TSNumDAO = std::string::String;
pub type TSNumDocIdent = std::string::String;
pub type TSNumDoisDigitos = std::string::String;
pub type TSNumEDmov = std::string::String;
pub type TSNumGuia = std::string::String;
pub type TSNumLicAmbiental = std::string::String;
pub type TSNumProcPermLavra = std::string::String;
pub type TSNumRegComercVend = std::string::String;
pub type TSNumTitLavra = std::string::String;
pub type TSNumeroEndereco = std::string::String;
pub type TSSerieDAO = std::string::String;
pub type TSString = std::string::String;
pub type TSStringComQuebraDeLinha = std::string::String;
pub type TSTelefone = std::string::String;
pub type TSTipoAmbiente = std::string::String;
pub type TSTipoCompOuro = std::string::String;
pub type TSTipoFaseProcPerm = std::string::String;
pub type TSTipoInscFederal = std::string::String;
pub type TSTipoNatNegocOuro = std::string::String;
pub type TSTipoNatRemessa = std::string::String;
pub type TSTipoOperDAO = std::string::String;
pub type TSTipoPapelEmitente = std::string::String;
pub type TSTipoSituacoPLG = std::string::String;
pub type TSTipoVendOuro = std::string::String;
pub type TSTipologiaOuro = std::string::String;
pub type TSVerAplic = std::string::String;
pub type TVerNFeOuro = std::string::String;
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
pub struct NFeOuro {
    pub XMLName: std::string::String,
    pub Content: TCNFeOuro,
}
impl crate::XmlValue for NFeOuro {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"NFeOuro":[["XMLName","http://www.sped.fazenda.gov.br/nfeouro NFeOuro","string",false],["Content","","TCNFeOuro",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TCCompradorOuro":[["TpComp","http://www.sped.fazenda.gov.br/nfeouro tpComp","TSTipoCompOuro",false],["CNPJ","http://www.sped.fazenda.gov.br/nfeouro CNPJ,omitempty","TSCNPJ",false],["IDCPF","http://www.sped.fazenda.gov.br/nfeouro idCPF,omitempty","TCIDCPFCompVend",false],["NIF","http://www.sped.fazenda.gov.br/nfeouro NIF,omitempty","TSNIF",false],["XNome","http://www.sped.fazenda.gov.br/nfeouro xNome,omitempty","TSNomeFantasia",false],["End","http://www.sped.fazenda.gov.br/nfeouro end","TCEnderecoVendedor",false],["Fone","http://www.sped.fazenda.gov.br/nfeouro fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfeouro email,omitempty","TSEmail",false]],"TCDAO":[["Versao","versao,attr","TVerNFeOuro",false],["InfDAO","http://www.sped.fazenda.gov.br/nfeouro infDAO","TCInfDAO",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TCDetInfoOuro":[["TpOuro","http://www.sped.fazenda.gov.br/nfeouro tpOuro","TSTipologiaOuro",false],["TeorOuro","http://www.sped.fazenda.gov.br/nfeouro teorOuro","TSDec2V2",false],["Metodo","http://www.sped.fazenda.gov.br/nfeouro metodo","TSMetodoPurezaOuro",false],["QtdOuroBruto","http://www.sped.fazenda.gov.br/nfeouro qtdOuroBruto","TSDec15V2",false],["CNCM","http://www.sped.fazenda.gov.br/nfeouro cNCM","TSNomComumMercosul",false]],"TCDetOuro":[["VUnGrOuro","http://www.sped.fazenda.gov.br/nfeouro vUnGrOuro","TSDec15V2",false],["InfOuro","http://www.sped.fazenda.gov.br/nfeouro infOuro,omitempty","TCDetInfoOuro",true]],"TCEmitenteDAO":[["CNPJ","http://www.sped.fazenda.gov.br/nfeouro CNPJ","TSCNPJ",false],["IM","http://www.sped.fazenda.gov.br/nfeouro IM","TSInscMun",false],["XNome","http://www.sped.fazenda.gov.br/nfeouro xNome,omitempty","TSNomeFantasia",false],["End","http://www.sped.fazenda.gov.br/nfeouro end,omitempty","TCEnderecoEmit",false],["Fone","http://www.sped.fazenda.gov.br/nfeouro fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfeouro email,omitempty","TSEmail",false]],"TCEndExterior":[["CPais","http://www.sped.fazenda.gov.br/nfeouro cPais","TSCodPaisISO",false],["CEndPost","http://www.sped.fazenda.gov.br/nfeouro cEndPost","TSCodigoEndPostal",false],["XCidade","http://www.sped.fazenda.gov.br/nfeouro xCidade","TSCidade",false],["XEstProvReg","http://www.sped.fazenda.gov.br/nfeouro xEstProvReg","TSEstadoProvRegiao",false]],"TCEndNacional":[["CMun","http://www.sped.fazenda.gov.br/nfeouro cMun","TSCodMunIBGE",false],["CEP","http://www.sped.fazenda.gov.br/nfeouro CEP","TSCEP",false]],"TCEnderecoEmit":[["CMun","http://www.sped.fazenda.gov.br/nfeouro cMun","TSCodMunIBGE",false],["CEP","http://www.sped.fazenda.gov.br/nfeouro CEP","TSCEP",false],["XLgr","http://www.sped.fazenda.gov.br/nfeouro xLgr","TSLogradouro",false],["Nro","http://www.sped.fazenda.gov.br/nfeouro nro","TSNumeroEndereco",false],["XCpl","http://www.sped.fazenda.gov.br/nfeouro xCpl,omitempty","TSComplementoEndereco",false],["XBairro","http://www.sped.fazenda.gov.br/nfeouro xBairro","TSBairro",false]],"TCEnderecoPostoAtend":[["CMun","http://www.sped.fazenda.gov.br/nfeouro cMun","TSCodMunIBGE",false],["CEP","http://www.sped.fazenda.gov.br/nfeouro CEP,omitempty","TSCEP",false],["XLgr","http://www.sped.fazenda.gov.br/nfeouro xLgr","TSLogradouro",false],["Nro","http://www.sped.fazenda.gov.br/nfeouro nro","TSNumeroEndereco",false],["XCpl","http://www.sped.fazenda.gov.br/nfeouro xCpl,omitempty","TSComplementoEndereco",false],["XBairro","http://www.sped.fazenda.gov.br/nfeouro xBairro","TSBairro",false]],"TCEnderecoVendedor":[["EndNac","http://www.sped.fazenda.gov.br/nfeouro endNac,omitempty","TCEndNacional",false],["EndExt","http://www.sped.fazenda.gov.br/nfeouro endExt,omitempty","TCEndExterior",false],["XLgr","http://www.sped.fazenda.gov.br/nfeouro xLgr","TSLogradouro",false],["Nro","http://www.sped.fazenda.gov.br/nfeouro nro","TSNumeroEndereco",false],["XCpl","http://www.sped.fazenda.gov.br/nfeouro xCpl,omitempty","TSComplementoEndereco",false],["XBairro","http://www.sped.fazenda.gov.br/nfeouro xBairro","TSBairro",false]],"TCIDCNPJVendedor":[["CNPJ","http://www.sped.fazenda.gov.br/nfeouro CNPJ","TSCNPJ",false],["CPFRepPJ","http://www.sped.fazenda.gov.br/nfeouro cpfRepPJ","TSCPF",false]],"TCIDCPFCompVend":[["CPF","http://www.sped.fazenda.gov.br/nfeouro CPF","TSCPF",false],["NDI","http://www.sped.fazenda.gov.br/nfeouro nDI","TSNumDocIdent",false],["OrgExp","http://www.sped.fazenda.gov.br/nfeouro orgExp","TSDesc60",false]],"TCIDTranspOuro":[["CNPJ","http://www.sped.fazenda.gov.br/nfeouro CNPJ,omitempty","TSCNPJ",false],["CPF","http://www.sped.fazenda.gov.br/nfeouro CPF,omitempty","TSCPF",false],["XNome","http://www.sped.fazenda.gov.br/nfeouro xNome","TSNomeFantasia",false],["CMunOr","http://www.sped.fazenda.gov.br/nfeouro cMunOr","TSCodMunIBGE",false],["CMunDest","http://www.sped.fazenda.gov.br/nfeouro cMunDest","TSCodMunIBGE",false]],"TCInfAquisOuro":[["NTitLavra","http://www.sped.fazenda.gov.br/nfeouro nTitLavra","TSNumTitLavra",false],["CNPJ","http://www.sped.fazenda.gov.br/nfeouro CNPJ,omitempty","TSCNPJ",false],["CPF","http://www.sped.fazenda.gov.br/nfeouro CPF,omitempty","TSCPF",false],["NProcPermLavra","http://www.sped.fazenda.gov.br/nfeouro nProcPermLavra","TSNumProcPermLavra",false],["CMun","http://www.sped.fazenda.gov.br/nfeouro cMun","TSCodMunIBGE",false],["AreaLavra","http://www.sped.fazenda.gov.br/nfeouro areaLavra","TSDesc255",false],["FaseProcPerm","http://www.sped.fazenda.gov.br/nfeouro faseProcPerm","TSTipoFaseProcPerm",false],["SitPLG","http://www.sped.fazenda.gov.br/nfeouro sitPLG","TSTipoSituacoPLG",false],["DtVencPLG","http://www.sped.fazenda.gov.br/nfeouro dtVencPLG","TSData",false],["NLicAmb","http://www.sped.fazenda.gov.br/nfeouro nLicAmb","TSNumLicAmbiental",false],["OrgLicAmb","http://www.sped.fazenda.gov.br/nfeouro orgLicAmb","TSDesc255",false],["NGuia","http://www.sped.fazenda.gov.br/nfeouro nGuia,omitempty","TSNumGuia",false],["DEmisGuia","http://www.sped.fazenda.gov.br/nfeouro dEmisGuia,omitempty","TSData",false],["DFimTrans","http://www.sped.fazenda.gov.br/nfeouro dFimTrans,omitempty","TSData",false],["LocalAq","http://www.sped.fazenda.gov.br/nfeouro localAq","TCInfLocalAquis",false],["PgtoOp","http://www.sped.fazenda.gov.br/nfeouro pgtoOp,omitempty","TCInfPgtoAquis",false]],"TCInfComercioExtOuro":[["NEdmov","http://www.sped.fazenda.gov.br/nfeouro nEdmov","TSNumEDmov",false],["CMun","http://www.sped.fazenda.gov.br/nfeouro cMun,omitempty","TSCodMunIBGE",false]],"TCInfDAO":[["ID","Id,attr","TSIDDAO",false],["TpAmb","http://www.sped.fazenda.gov.br/nfeouro tpAmb","TSTipoAmbiente",false],["DhEmi","http://www.sped.fazenda.gov.br/nfeouro dhEmi","TSDateTimeUTC",false],["VerAplic","http://www.sped.fazenda.gov.br/nfeouro verAplic","TSVerAplic",false],["SerieDAO","http://www.sped.fazenda.gov.br/nfeouro serieDAO","TSSerieDAO",false],["NDAO","http://www.sped.fazenda.gov.br/nfeouro nDAO","TSNumDAO",false],["OpDAO","http://www.sped.fazenda.gov.br/nfeouro opDAO","TSTipoOperDAO",false],["TpOp","http://www.sped.fazenda.gov.br/nfeouro tpOp","TSTipoPapelEmitente",false],["DCompet","http://www.sped.fazenda.gov.br/nfeouro dCompet","TSData",false],["CMunEmi","http://www.sped.fazenda.gov.br/nfeouro cMunEmi","TSCodMunIBGE",false],["Subst","http://www.sped.fazenda.gov.br/nfeouro subst,omitempty","TCSubstituicao",false],["Emit","http://www.sped.fazenda.gov.br/nfeouro emit","TCEmitenteDAO",false],["Vendedor","http://www.sped.fazenda.gov.br/nfeouro vendedor,omitempty","TCVendedorOuro",false],["Comprador","http://www.sped.fazenda.gov.br/nfeouro comprador,omitempty","TCCompradorOuro",false],["Transp","http://www.sped.fazenda.gov.br/nfeouro transp,omitempty","TCTranspOuro",false],["InfOp","http://www.sped.fazenda.gov.br/nfeouro infOp","TCInfOperOuro",false],["NotasRef","http://www.sped.fazenda.gov.br/nfeouro notasRef,omitempty","TCNotasReferenc",false],["Ouro","http://www.sped.fazenda.gov.br/nfeouro ouro","TCDetOuro",false],["XInfComp","http://www.sped.fazenda.gov.br/nfeouro xInfComp,omitempty","TSDesc255",false]],"TCInfLocalAquis":[["CPF","http://www.sped.fazenda.gov.br/nfeouro CPF","TSCPF",false],["NUnicad","http://www.sped.fazenda.gov.br/nfeouro nUnicad,omitempty","TSNumDoisDigitos",false],["XNome","http://www.sped.fazenda.gov.br/nfeouro xNome","TSNomeFantasia",false],["End","http://www.sped.fazenda.gov.br/nfeouro end","TCEnderecoPostoAtend",false],["Fone","http://www.sped.fazenda.gov.br/nfeouro fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfeouro email,omitempty","TSEmail",false]],"TCInfNFeOuro":[],"TCInfNegocOuro":[["NatOp","http://www.sped.fazenda.gov.br/nfeouro natOp","TSTipoNatNegocOuro",false],["CustodCNPJ","http://www.sped.fazenda.gov.br/nfeouro custodCNPJ,omitempty","TSCNPJ",false]],"TCInfOperOuro":[["Aquis","http://www.sped.fazenda.gov.br/nfeouro aquis,omitempty","TCInfAquisOuro",false],["Regmin","http://www.sped.fazenda.gov.br/nfeouro regmin,omitempty","TCRegAprMineral",false],["Remes","http://www.sped.fazenda.gov.br/nfeouro remes,omitempty","TCInfRemessaOuro",false],["Negoc","http://www.sped.fazenda.gov.br/nfeouro negoc,omitempty","TCInfNegocOuro",false],["Comex","http://www.sped.fazenda.gov.br/nfeouro comex,omitempty","TCInfComercioExtOuro",false]],"TCInfPgtoAquis":[["NBanco","http://www.sped.fazenda.gov.br/nfeouro nBanco","TSNumBanco",false],["NAgencia","http://www.sped.fazenda.gov.br/nfeouro nAgencia","TSNumAgencia",false],["NConta","http://www.sped.fazenda.gov.br/nfeouro nConta","TSNumConta",false]],"TCInfRemessaOuro":[["NatRem","http://www.sped.fazenda.gov.br/nfeouro natRem","TSTipoNatRemessa",false],["CNPJ","http://www.sped.fazenda.gov.br/nfeouro CNPJ,omitempty","TSCNPJ",false],["CPF","http://www.sped.fazenda.gov.br/nfeouro CPF,omitempty","TSCPF",false],["XNome","http://www.sped.fazenda.gov.br/nfeouro xNome,omitempty","TSNomeFantasia",false],["End","http://www.sped.fazenda.gov.br/nfeouro end,omitempty","TCEnderecoEmit",false],["Fone","http://www.sped.fazenda.gov.br/nfeouro fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfeouro email,omitempty","TSEmail",false]],"TCNFeOuro":[["Versao","versao,attr","TVerNFeOuro",false],["InfNFeOuro","http://www.sped.fazenda.gov.br/nfeouro infNFeOuro","TCInfNFeOuro",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TCNotasReferenc":[["ChaveAcesso","http://www.sped.fazenda.gov.br/nfeouro chaveAcesso,omitempty","TSChaveNFeOuro",true]],"TCRegAprMineral":[["XInfo","http://www.sped.fazenda.gov.br/nfeouro xInfo","TSDescPrimVendaOuro",false]],"TCSubstituicao":[["ChSubstda","http://www.sped.fazenda.gov.br/nfeouro chSubstda","TSChaveNFeOuro",false],["CMotivo","http://www.sped.fazenda.gov.br/nfeouro cMotivo","TSCodMotivSubst",false],["XMotivo","http://www.sped.fazenda.gov.br/nfeouro xMotivo,omitempty","TSMotivo",false]],"TCTranspOuro":[["IDTransp","http://www.sped.fazenda.gov.br/nfeouro idTransp,omitempty","TCIDTranspOuro",true]],"TCVendedorOuro":[["TpVend","http://www.sped.fazenda.gov.br/nfeouro tpVend","TSTipoVendOuro",false],["IDCNPJ","http://www.sped.fazenda.gov.br/nfeouro idCNPJ,omitempty","TCIDCNPJVendedor",false],["IDCPF","http://www.sped.fazenda.gov.br/nfeouro idCPF,omitempty","TCIDCPFCompVend",false],["NIF","http://www.sped.fazenda.gov.br/nfeouro NIF,omitempty","TSNIF",false],["XNome","http://www.sped.fazenda.gov.br/nfeouro xNome,omitempty","TSNomeFantasia",false],["NRegVend","http://www.sped.fazenda.gov.br/nfeouro nRegVend,omitempty","TSNumRegComercVend",false],["End","http://www.sped.fazenda.gov.br/nfeouro end","TCEnderecoVendedor",false],["Fone","http://www.sped.fazenda.gov.br/nfeouro fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfeouro email,omitempty","TSEmail",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]}"##;
