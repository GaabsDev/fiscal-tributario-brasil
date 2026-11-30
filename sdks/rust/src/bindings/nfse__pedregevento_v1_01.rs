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
pub type TBMISSQN = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TCAtvEvento {
    pub XNome: TSDesc255,
    pub DtIni: TSData,
    pub DtFim: TSData,
    pub IDAtvEvt: std::option::Option<std::boxed::Box<TSIdeEvento>>,
    pub End: std::option::Option<std::boxed::Box<TCEnderecoSimples>>,
}
impl crate::XmlValue for TCAtvEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            DtIni: crate::XmlValue::read_value(&_value["DtIni"])?,
            DtFim: crate::XmlValue::read_value(&_value["DtFim"])?,
            IDAtvEvt: crate::XmlValue::read_value(&_value["IDAtvEvt"])?,
            End: crate::XmlValue::read_value(&_value["End"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("DtIni".to_owned(), crate::XmlValue::write_value(&self.DtIni));
        fields.insert("DtFim".to_owned(), crate::XmlValue::write_value(&self.DtFim));
        fields.insert("IDAtvEvt".to_owned(), crate::XmlValue::write_value(&self.IDAtvEvt));
        fields.insert("End".to_owned(), crate::XmlValue::write_value(&self.End));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCBeneficioMunicipal {
    pub NBM: TSNumBeneficioMunicipal,
    pub VRedBCBM: std::option::Option<std::boxed::Box<TSDec15V2>>,
    pub PRedBCBM: std::option::Option<std::boxed::Box<TSDec3V2>>,
}
impl crate::XmlValue for TCBeneficioMunicipal {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NBM: crate::XmlValue::read_value(&_value["NBM"])?,
            VRedBCBM: crate::XmlValue::read_value(&_value["VRedBCBM"])?,
            PRedBCBM: crate::XmlValue::read_value(&_value["PRedBCBM"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NBM".to_owned(), crate::XmlValue::write_value(&self.NBM));
        fields.insert("VRedBCBM".to_owned(), crate::XmlValue::write_value(&self.VRedBCBM));
        fields.insert("PRedBCBM".to_owned(), crate::XmlValue::write_value(&self.PRedBCBM));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCCServ {
    pub CTribNac: TSCodTribNac,
    pub CTribMun: std::option::Option<std::boxed::Box<TCCodTribMun>>,
    pub XDescServ: TSDesc2000,
    pub CNBS: std::option::Option<std::boxed::Box<TSCodNBS>>,
    pub CIntContrib: std::option::Option<std::boxed::Box<TSCodigoInternoContribuinte>>,
}
impl crate::XmlValue for TCCServ {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CTribNac: crate::XmlValue::read_value(&_value["CTribNac"])?,
            CTribMun: crate::XmlValue::read_value(&_value["CTribMun"])?,
            XDescServ: crate::XmlValue::read_value(&_value["XDescServ"])?,
            CNBS: crate::XmlValue::read_value(&_value["CNBS"])?,
            CIntContrib: crate::XmlValue::read_value(&_value["CIntContrib"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CTribNac".to_owned(), crate::XmlValue::write_value(&self.CTribNac));
        fields.insert("CTribMun".to_owned(), crate::XmlValue::write_value(&self.CTribMun));
        fields.insert("XDescServ".to_owned(), crate::XmlValue::write_value(&self.XDescServ));
        fields.insert("CNBS".to_owned(), crate::XmlValue::write_value(&self.CNBS));
        fields.insert("CIntContrib".to_owned(), crate::XmlValue::write_value(&self.CIntContrib));
        serde_json::Value::Object(fields)
    }
}
pub type TCCodTribMun = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TCComExterior {
    pub MdPrestacao: TSModoPrestacao,
    pub VincPrest: TSVincPrest,
    pub TpMoeda: TSCodMoeda,
    pub VServMoeda: TSDec15V2,
    pub MecAFComexP: TSMecAFComExPrest,
    pub MecAFComexT: TSMecAFComExToma,
    pub MovTempBens: TSMovTempBens,
    pub NDI: std::option::Option<std::boxed::Box<TSNumDocImport>>,
    pub NRE: std::option::Option<std::boxed::Box<TSNumRegExport>>,
    pub Mdic: TSEnvMDIC,
}
impl crate::XmlValue for TCComExterior {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            MdPrestacao: crate::XmlValue::read_value(&_value["MdPrestacao"])?,
            VincPrest: crate::XmlValue::read_value(&_value["VincPrest"])?,
            TpMoeda: crate::XmlValue::read_value(&_value["TpMoeda"])?,
            VServMoeda: crate::XmlValue::read_value(&_value["VServMoeda"])?,
            MecAFComexP: crate::XmlValue::read_value(&_value["MecAFComexP"])?,
            MecAFComexT: crate::XmlValue::read_value(&_value["MecAFComexT"])?,
            MovTempBens: crate::XmlValue::read_value(&_value["MovTempBens"])?,
            NDI: crate::XmlValue::read_value(&_value["NDI"])?,
            NRE: crate::XmlValue::read_value(&_value["NRE"])?,
            Mdic: crate::XmlValue::read_value(&_value["Mdic"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("MdPrestacao".to_owned(), crate::XmlValue::write_value(&self.MdPrestacao));
        fields.insert("VincPrest".to_owned(), crate::XmlValue::write_value(&self.VincPrest));
        fields.insert("TpMoeda".to_owned(), crate::XmlValue::write_value(&self.TpMoeda));
        fields.insert("VServMoeda".to_owned(), crate::XmlValue::write_value(&self.VServMoeda));
        fields.insert("MecAFComexP".to_owned(), crate::XmlValue::write_value(&self.MecAFComexP));
        fields.insert("MecAFComexT".to_owned(), crate::XmlValue::write_value(&self.MecAFComexT));
        fields.insert("MovTempBens".to_owned(), crate::XmlValue::write_value(&self.MovTempBens));
        fields.insert("NDI".to_owned(), crate::XmlValue::write_value(&self.NDI));
        fields.insert("NRE".to_owned(), crate::XmlValue::write_value(&self.NRE));
        fields.insert("Mdic".to_owned(), crate::XmlValue::write_value(&self.Mdic));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCDPS {
    pub Versao: TVerNFSe,
    pub InfDPS: TCInfDPS,
    pub Signature: std::option::Option<std::boxed::Box<SignatureType>>,
}
impl crate::XmlValue for TCDPS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            InfDPS: crate::XmlValue::read_value(&_value["InfDPS"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("InfDPS".to_owned(), crate::XmlValue::write_value(&self.InfDPS));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCDocDedRed {
    pub ChNFSe: std::option::Option<std::boxed::Box<TSChaveNFSe>>,
    pub ChNFe: std::option::Option<std::boxed::Box<TSChaveNFe>>,
    pub NFSeMun: std::option::Option<std::boxed::Box<TCDocOutNFSe>>,
    pub NFNFS: std::option::Option<std::boxed::Box<TCDocNFNFS>>,
    pub NDocFisc: std::option::Option<std::boxed::Box<TSDesc255>>,
    pub NDoc: std::option::Option<std::boxed::Box<TSDesc255>>,
    pub TpDedRed: TSIdeDedRed,
    pub XDescOutDed: std::option::Option<std::boxed::Box<TSDescOutDedRed>>,
    pub DtEmiDoc: Date,
    pub VDedutivelRedutivel: TSDec15V2,
    pub VDeducaoReducao: TSDec15V2,
    pub Fornec: std::option::Option<std::boxed::Box<TCInfoPessoa>>,
}
impl crate::XmlValue for TCDocDedRed {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ChNFSe: crate::XmlValue::read_value(&_value["ChNFSe"])?,
            ChNFe: crate::XmlValue::read_value(&_value["ChNFe"])?,
            NFSeMun: crate::XmlValue::read_value(&_value["NFSeMun"])?,
            NFNFS: crate::XmlValue::read_value(&_value["NFNFS"])?,
            NDocFisc: crate::XmlValue::read_value(&_value["NDocFisc"])?,
            NDoc: crate::XmlValue::read_value(&_value["NDoc"])?,
            TpDedRed: crate::XmlValue::read_value(&_value["TpDedRed"])?,
            XDescOutDed: crate::XmlValue::read_value(&_value["XDescOutDed"])?,
            DtEmiDoc: crate::XmlValue::read_value(&_value["DtEmiDoc"])?,
            VDedutivelRedutivel: crate::XmlValue::read_value(&_value["VDedutivelRedutivel"])?,
            VDeducaoReducao: crate::XmlValue::read_value(&_value["VDeducaoReducao"])?,
            Fornec: crate::XmlValue::read_value(&_value["Fornec"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ChNFSe".to_owned(), crate::XmlValue::write_value(&self.ChNFSe));
        fields.insert("ChNFe".to_owned(), crate::XmlValue::write_value(&self.ChNFe));
        fields.insert("NFSeMun".to_owned(), crate::XmlValue::write_value(&self.NFSeMun));
        fields.insert("NFNFS".to_owned(), crate::XmlValue::write_value(&self.NFNFS));
        fields.insert("NDocFisc".to_owned(), crate::XmlValue::write_value(&self.NDocFisc));
        fields.insert("NDoc".to_owned(), crate::XmlValue::write_value(&self.NDoc));
        fields.insert("TpDedRed".to_owned(), crate::XmlValue::write_value(&self.TpDedRed));
        fields.insert("XDescOutDed".to_owned(), crate::XmlValue::write_value(&self.XDescOutDed));
        fields.insert("DtEmiDoc".to_owned(), crate::XmlValue::write_value(&self.DtEmiDoc));
        fields.insert("VDedutivelRedutivel".to_owned(), crate::XmlValue::write_value(&self.VDedutivelRedutivel));
        fields.insert("VDeducaoReducao".to_owned(), crate::XmlValue::write_value(&self.VDeducaoReducao));
        fields.insert("Fornec".to_owned(), crate::XmlValue::write_value(&self.Fornec));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCDocNFNFS {
    pub NNFS: TSNum7Dig,
    pub ModNFS: TSNum15Dig,
    pub SerieNFS: TSSerieNFNFS,
}
impl crate::XmlValue for TCDocNFNFS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NNFS: crate::XmlValue::read_value(&_value["NNFS"])?,
            ModNFS: crate::XmlValue::read_value(&_value["ModNFS"])?,
            SerieNFS: crate::XmlValue::read_value(&_value["SerieNFS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NNFS".to_owned(), crate::XmlValue::write_value(&self.NNFS));
        fields.insert("ModNFS".to_owned(), crate::XmlValue::write_value(&self.ModNFS));
        fields.insert("SerieNFS".to_owned(), crate::XmlValue::write_value(&self.SerieNFS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCDocOutNFSe {
    pub CMunNFSeMun: TSCodMunIBGE,
    pub NNFSeMun: TSNum15Dig,
    pub CVerifNFSeMun: TSCodVerificacao,
}
impl crate::XmlValue for TCDocOutNFSe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CMunNFSeMun: crate::XmlValue::read_value(&_value["CMunNFSeMun"])?,
            NNFSeMun: crate::XmlValue::read_value(&_value["NNFSeMun"])?,
            CVerifNFSeMun: crate::XmlValue::read_value(&_value["CVerifNFSeMun"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CMunNFSeMun".to_owned(), crate::XmlValue::write_value(&self.CMunNFSeMun));
        fields.insert("NNFSeMun".to_owned(), crate::XmlValue::write_value(&self.NNFSeMun));
        fields.insert("CVerifNFSeMun".to_owned(), crate::XmlValue::write_value(&self.CVerifNFSeMun));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCEmitente {
    pub CNPJ: std::option::Option<std::boxed::Box<TSCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TSCPF>>,
    pub IM: std::option::Option<std::boxed::Box<TSInscMun>>,
    pub XNome: TSNomeRazaoSocial,
    pub XFant: std::option::Option<std::boxed::Box<TSNomeFantasia>>,
    pub EnderNac: TCEnderecoEmitente,
    pub Fone: std::option::Option<std::boxed::Box<TSTelefone>>,
    pub Email: std::option::Option<std::boxed::Box<TSEmail>>,
}
impl crate::XmlValue for TCEmitente {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            IM: crate::XmlValue::read_value(&_value["IM"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            XFant: crate::XmlValue::read_value(&_value["XFant"])?,
            EnderNac: crate::XmlValue::read_value(&_value["EnderNac"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("IM".to_owned(), crate::XmlValue::write_value(&self.IM));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("XFant".to_owned(), crate::XmlValue::write_value(&self.XFant));
        fields.insert("EnderNac".to_owned(), crate::XmlValue::write_value(&self.EnderNac));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCEnderExt {
    pub CPais: TSCodPaisISO,
    pub CEndPost: TSCodigoEndPostal,
    pub XCidade: TSCidade,
    pub XEstProvReg: TSEstadoProvRegiao,
}
impl crate::XmlValue for TCEnderExt {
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
pub struct TCEnderExtSimples {
    pub CEndPost: TSCodigoEndPostal,
    pub XCidade: TSCidade,
    pub XEstProvReg: TSEstadoProvRegiao,
}
impl crate::XmlValue for TCEnderExtSimples {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CEndPost: crate::XmlValue::read_value(&_value["CEndPost"])?,
            XCidade: crate::XmlValue::read_value(&_value["XCidade"])?,
            XEstProvReg: crate::XmlValue::read_value(&_value["XEstProvReg"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CEndPost".to_owned(), crate::XmlValue::write_value(&self.CEndPost));
        fields.insert("XCidade".to_owned(), crate::XmlValue::write_value(&self.XCidade));
        fields.insert("XEstProvReg".to_owned(), crate::XmlValue::write_value(&self.XEstProvReg));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCEnderNac {
    pub CMun: TSCodMunIBGE,
    pub CEP: TSCEP,
}
impl crate::XmlValue for TCEnderNac {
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
pub struct TCEnderObraEvento {
    pub CEP: std::option::Option<std::boxed::Box<TSCEP>>,
    pub EndExt: std::option::Option<std::boxed::Box<TCEnderExtSimples>>,
    pub XLgr: TSLogradouro,
    pub Nro: TSNumeroEndereco,
    pub XCpl: std::option::Option<std::boxed::Box<TSComplementoEndereco>>,
    pub XBairro: TSBairro,
}
impl crate::XmlValue for TCEnderObraEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CEP: crate::XmlValue::read_value(&_value["CEP"])?,
            EndExt: crate::XmlValue::read_value(&_value["EndExt"])?,
            XLgr: crate::XmlValue::read_value(&_value["XLgr"])?,
            Nro: crate::XmlValue::read_value(&_value["Nro"])?,
            XCpl: crate::XmlValue::read_value(&_value["XCpl"])?,
            XBairro: crate::XmlValue::read_value(&_value["XBairro"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CEP".to_owned(), crate::XmlValue::write_value(&self.CEP));
        fields.insert("EndExt".to_owned(), crate::XmlValue::write_value(&self.EndExt));
        fields.insert("XLgr".to_owned(), crate::XmlValue::write_value(&self.XLgr));
        fields.insert("Nro".to_owned(), crate::XmlValue::write_value(&self.Nro));
        fields.insert("XCpl".to_owned(), crate::XmlValue::write_value(&self.XCpl));
        fields.insert("XBairro".to_owned(), crate::XmlValue::write_value(&self.XBairro));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCEndereco {
    pub EndNac: std::option::Option<std::boxed::Box<TCEnderNac>>,
    pub EndExt: std::option::Option<std::boxed::Box<TCEnderExt>>,
    pub XLgr: TSLogradouro,
    pub Nro: TSNumeroEndereco,
    pub XCpl: std::option::Option<std::boxed::Box<TSComplementoEndereco>>,
    pub XBairro: TSBairro,
}
impl crate::XmlValue for TCEndereco {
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
pub struct TCEnderecoEmitente {
    pub XLgr: TSLogradouro,
    pub Nro: TSNumeroEndereco,
    pub XCpl: std::option::Option<std::boxed::Box<TSComplementoEndereco>>,
    pub XBairro: TSBairro,
    pub CMun: TSCodMunIBGE,
    pub UF: TSUF,
    pub CEP: TSCEP,
}
impl crate::XmlValue for TCEnderecoEmitente {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XLgr: crate::XmlValue::read_value(&_value["XLgr"])?,
            Nro: crate::XmlValue::read_value(&_value["Nro"])?,
            XCpl: crate::XmlValue::read_value(&_value["XCpl"])?,
            XBairro: crate::XmlValue::read_value(&_value["XBairro"])?,
            CMun: crate::XmlValue::read_value(&_value["CMun"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
            CEP: crate::XmlValue::read_value(&_value["CEP"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XLgr".to_owned(), crate::XmlValue::write_value(&self.XLgr));
        fields.insert("Nro".to_owned(), crate::XmlValue::write_value(&self.Nro));
        fields.insert("XCpl".to_owned(), crate::XmlValue::write_value(&self.XCpl));
        fields.insert("XBairro".to_owned(), crate::XmlValue::write_value(&self.XBairro));
        fields.insert("CMun".to_owned(), crate::XmlValue::write_value(&self.CMun));
        fields.insert("UF".to_owned(), crate::XmlValue::write_value(&self.UF));
        fields.insert("CEP".to_owned(), crate::XmlValue::write_value(&self.CEP));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCEnderecoSimples {
    pub CEP: std::option::Option<std::boxed::Box<TSCEP>>,
    pub EndExt: std::option::Option<std::boxed::Box<TCEnderExtSimples>>,
    pub XLgr: TSLogradouro,
    pub Nro: TSNumeroEndereco,
    pub XCpl: std::option::Option<std::boxed::Box<TSComplementoEndereco>>,
    pub XBairro: TSBairro,
}
impl crate::XmlValue for TCEnderecoSimples {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CEP: crate::XmlValue::read_value(&_value["CEP"])?,
            EndExt: crate::XmlValue::read_value(&_value["EndExt"])?,
            XLgr: crate::XmlValue::read_value(&_value["XLgr"])?,
            Nro: crate::XmlValue::read_value(&_value["Nro"])?,
            XCpl: crate::XmlValue::read_value(&_value["XCpl"])?,
            XBairro: crate::XmlValue::read_value(&_value["XBairro"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CEP".to_owned(), crate::XmlValue::write_value(&self.CEP));
        fields.insert("EndExt".to_owned(), crate::XmlValue::write_value(&self.EndExt));
        fields.insert("XLgr".to_owned(), crate::XmlValue::write_value(&self.XLgr));
        fields.insert("Nro".to_owned(), crate::XmlValue::write_value(&self.Nro));
        fields.insert("XCpl".to_owned(), crate::XmlValue::write_value(&self.XCpl));
        fields.insert("XBairro".to_owned(), crate::XmlValue::write_value(&self.XBairro));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCEvento {
    pub Versao: TVerNFSe,
    pub InfEvento: TCInfEvento,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TCEvento {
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
#[derive(Debug, Clone, Default)]
pub struct TCExigSuspensa {
    pub TpSusp: TSOpExigSuspensa,
    pub NProcesso: TSNumProcExigSuspensa,
}
impl crate::XmlValue for TCExigSuspensa {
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
pub struct TCInfDPS {
    pub ID: TSIDDPS,
    pub TpAmb: TSTipoAmbiente,
    pub DhEmi: TSDateTimeUTC,
    pub VerAplic: TSVerAplic,
    pub Serie: TSSerieDPS,
    pub NDPS: TSNumDPS,
    pub DCompet: TSData,
    pub TpEmit: TSEmitenteDPS,
    pub CMotivoEmisTI: std::option::Option<std::boxed::Box<TSMotivoEmisTI>>,
    pub ChNFSeRej: std::option::Option<std::boxed::Box<TSChaveNFSe>>,
    pub CLocEmi: TSCodMunIBGE,
    pub Subst: std::option::Option<std::boxed::Box<TCSubstituicao>>,
    pub Prest: TCInfoPrestador,
    pub Toma: std::option::Option<std::boxed::Box<TCInfoPessoa>>,
    pub Interm: std::option::Option<std::boxed::Box<TCInfoPessoa>>,
    pub Serv: TCServ,
    pub Valores: TCInfoValores,
    pub IBSCBS: std::option::Option<std::boxed::Box<TCRTCInfoIBSCBS>>,
}
impl crate::XmlValue for TCInfDPS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            DhEmi: crate::XmlValue::read_value(&_value["DhEmi"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            Serie: crate::XmlValue::read_value(&_value["Serie"])?,
            NDPS: crate::XmlValue::read_value(&_value["NDPS"])?,
            DCompet: crate::XmlValue::read_value(&_value["DCompet"])?,
            TpEmit: crate::XmlValue::read_value(&_value["TpEmit"])?,
            CMotivoEmisTI: crate::XmlValue::read_value(&_value["CMotivoEmisTI"])?,
            ChNFSeRej: crate::XmlValue::read_value(&_value["ChNFSeRej"])?,
            CLocEmi: crate::XmlValue::read_value(&_value["CLocEmi"])?,
            Subst: crate::XmlValue::read_value(&_value["Subst"])?,
            Prest: crate::XmlValue::read_value(&_value["Prest"])?,
            Toma: crate::XmlValue::read_value(&_value["Toma"])?,
            Interm: crate::XmlValue::read_value(&_value["Interm"])?,
            Serv: crate::XmlValue::read_value(&_value["Serv"])?,
            Valores: crate::XmlValue::read_value(&_value["Valores"])?,
            IBSCBS: crate::XmlValue::read_value(&_value["IBSCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("DhEmi".to_owned(), crate::XmlValue::write_value(&self.DhEmi));
        fields.insert("VerAplic".to_owned(), crate::XmlValue::write_value(&self.VerAplic));
        fields.insert("Serie".to_owned(), crate::XmlValue::write_value(&self.Serie));
        fields.insert("NDPS".to_owned(), crate::XmlValue::write_value(&self.NDPS));
        fields.insert("DCompet".to_owned(), crate::XmlValue::write_value(&self.DCompet));
        fields.insert("TpEmit".to_owned(), crate::XmlValue::write_value(&self.TpEmit));
        fields.insert("CMotivoEmisTI".to_owned(), crate::XmlValue::write_value(&self.CMotivoEmisTI));
        fields.insert("ChNFSeRej".to_owned(), crate::XmlValue::write_value(&self.ChNFSeRej));
        fields.insert("CLocEmi".to_owned(), crate::XmlValue::write_value(&self.CLocEmi));
        fields.insert("Subst".to_owned(), crate::XmlValue::write_value(&self.Subst));
        fields.insert("Prest".to_owned(), crate::XmlValue::write_value(&self.Prest));
        fields.insert("Toma".to_owned(), crate::XmlValue::write_value(&self.Toma));
        fields.insert("Interm".to_owned(), crate::XmlValue::write_value(&self.Interm));
        fields.insert("Serv".to_owned(), crate::XmlValue::write_value(&self.Serv));
        fields.insert("Valores".to_owned(), crate::XmlValue::write_value(&self.Valores));
        fields.insert("IBSCBS".to_owned(), crate::XmlValue::write_value(&self.IBSCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfEvento {
    pub ID: TSIDEvento,
    pub VerAplic: TSVerAplic,
    pub AmbGer: TSAmbGeradorEvt,
    pub NSeqEvento: TSNum3Dig,
    pub DhProc: TSDateTimeUTC,
    pub NDFSe: TSNumDFe,
    pub PedRegEvento: TCPedRegEvt,
}
impl crate::XmlValue for TCInfEvento {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            AmbGer: crate::XmlValue::read_value(&_value["AmbGer"])?,
            NSeqEvento: crate::XmlValue::read_value(&_value["NSeqEvento"])?,
            DhProc: crate::XmlValue::read_value(&_value["DhProc"])?,
            NDFSe: crate::XmlValue::read_value(&_value["NDFSe"])?,
            PedRegEvento: crate::XmlValue::read_value(&_value["PedRegEvento"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("VerAplic".to_owned(), crate::XmlValue::write_value(&self.VerAplic));
        fields.insert("AmbGer".to_owned(), crate::XmlValue::write_value(&self.AmbGer));
        fields.insert("NSeqEvento".to_owned(), crate::XmlValue::write_value(&self.NSeqEvento));
        fields.insert("DhProc".to_owned(), crate::XmlValue::write_value(&self.DhProc));
        fields.insert("NDFSe".to_owned(), crate::XmlValue::write_value(&self.NDFSe));
        fields.insert("PedRegEvento".to_owned(), crate::XmlValue::write_value(&self.PedRegEvento));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfNFSe {
    pub ID: TSIDNFSe,
    pub XLocEmi: TSDesc150,
    pub XLocPrestacao: TSDesc150,
    pub NNFSe: TSNNFSe,
    pub CLocIncid: std::option::Option<std::boxed::Box<TSCodMunIBGE>>,
    pub XLocIncid: std::option::Option<std::boxed::Box<TSDesc150>>,
    pub XTribNac: TSDesc600,
    pub XTribMun: std::option::Option<std::boxed::Box<TSDesc600>>,
    pub XNBS: std::option::Option<std::boxed::Box<TSDesc600>>,
    pub VerAplic: TSVerAplic,
    pub AmbGer: TSAmbGeradorNFSe,
    pub TpEmis: TSTipoEmissao,
    pub ProcEmi: std::option::Option<std::boxed::Box<TSProcEmissao>>,
    pub CStat: TStat,
    pub DhProc: TSDateTimeUTC,
    pub NDFSe: TSNDFSe,
    pub Emit: TCEmitente,
    pub Valores: TCValoresNFSe,
    pub XOutInf: std::option::Option<std::boxed::Box<TSDesc2000>>,
    pub IBSCBS: std::option::Option<std::boxed::Box<TCRTCIBSCBS>>,
    pub DPS: TCDPS,
}
impl crate::XmlValue for TCInfNFSe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            XLocEmi: crate::XmlValue::read_value(&_value["XLocEmi"])?,
            XLocPrestacao: crate::XmlValue::read_value(&_value["XLocPrestacao"])?,
            NNFSe: crate::XmlValue::read_value(&_value["NNFSe"])?,
            CLocIncid: crate::XmlValue::read_value(&_value["CLocIncid"])?,
            XLocIncid: crate::XmlValue::read_value(&_value["XLocIncid"])?,
            XTribNac: crate::XmlValue::read_value(&_value["XTribNac"])?,
            XTribMun: crate::XmlValue::read_value(&_value["XTribMun"])?,
            XNBS: crate::XmlValue::read_value(&_value["XNBS"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            AmbGer: crate::XmlValue::read_value(&_value["AmbGer"])?,
            TpEmis: crate::XmlValue::read_value(&_value["TpEmis"])?,
            ProcEmi: crate::XmlValue::read_value(&_value["ProcEmi"])?,
            CStat: crate::XmlValue::read_value(&_value["CStat"])?,
            DhProc: crate::XmlValue::read_value(&_value["DhProc"])?,
            NDFSe: crate::XmlValue::read_value(&_value["NDFSe"])?,
            Emit: crate::XmlValue::read_value(&_value["Emit"])?,
            Valores: crate::XmlValue::read_value(&_value["Valores"])?,
            XOutInf: crate::XmlValue::read_value(&_value["XOutInf"])?,
            IBSCBS: crate::XmlValue::read_value(&_value["IBSCBS"])?,
            DPS: crate::XmlValue::read_value(&_value["DPS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("XLocEmi".to_owned(), crate::XmlValue::write_value(&self.XLocEmi));
        fields.insert("XLocPrestacao".to_owned(), crate::XmlValue::write_value(&self.XLocPrestacao));
        fields.insert("NNFSe".to_owned(), crate::XmlValue::write_value(&self.NNFSe));
        fields.insert("CLocIncid".to_owned(), crate::XmlValue::write_value(&self.CLocIncid));
        fields.insert("XLocIncid".to_owned(), crate::XmlValue::write_value(&self.XLocIncid));
        fields.insert("XTribNac".to_owned(), crate::XmlValue::write_value(&self.XTribNac));
        fields.insert("XTribMun".to_owned(), crate::XmlValue::write_value(&self.XTribMun));
        fields.insert("XNBS".to_owned(), crate::XmlValue::write_value(&self.XNBS));
        fields.insert("VerAplic".to_owned(), crate::XmlValue::write_value(&self.VerAplic));
        fields.insert("AmbGer".to_owned(), crate::XmlValue::write_value(&self.AmbGer));
        fields.insert("TpEmis".to_owned(), crate::XmlValue::write_value(&self.TpEmis));
        fields.insert("ProcEmi".to_owned(), crate::XmlValue::write_value(&self.ProcEmi));
        fields.insert("CStat".to_owned(), crate::XmlValue::write_value(&self.CStat));
        fields.insert("DhProc".to_owned(), crate::XmlValue::write_value(&self.DhProc));
        fields.insert("NDFSe".to_owned(), crate::XmlValue::write_value(&self.NDFSe));
        fields.insert("Emit".to_owned(), crate::XmlValue::write_value(&self.Emit));
        fields.insert("Valores".to_owned(), crate::XmlValue::write_value(&self.Valores));
        fields.insert("XOutInf".to_owned(), crate::XmlValue::write_value(&self.XOutInf));
        fields.insert("IBSCBS".to_owned(), crate::XmlValue::write_value(&self.IBSCBS));
        fields.insert("DPS".to_owned(), crate::XmlValue::write_value(&self.DPS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfPedReg {
    pub ID: TSIDPedRegEvt,
    pub TpAmb: TSTipoAmbiente,
    pub VerAplic: TSVerAplic,
    pub DhEvento: TSDateTimeUTC,
    pub CNPJAutor: std::option::Option<std::boxed::Box<TSCNPJ>>,
    pub CPFAutor: std::option::Option<std::boxed::Box<TSCPF>>,
    pub ChNFSe: TSChaveNFSe,
    pub E101101: std::option::Option<std::boxed::Box<TE101101>>,
    pub E105102: std::option::Option<std::boxed::Box<TE105102>>,
    pub E101103: std::option::Option<std::boxed::Box<TE101103>>,
    pub E105104: std::option::Option<std::boxed::Box<TE105104>>,
    pub E105105: std::option::Option<std::boxed::Box<TE105105>>,
    pub E202201: std::option::Option<std::boxed::Box<TE202201>>,
    pub E203202: std::option::Option<std::boxed::Box<TE203202>>,
    pub E204203: std::option::Option<std::boxed::Box<TE204203>>,
    pub E205204: std::option::Option<std::boxed::Box<TE205204>>,
    pub E202205: std::option::Option<std::boxed::Box<TE202205>>,
    pub E203206: std::option::Option<std::boxed::Box<TE203206>>,
    pub E204207: std::option::Option<std::boxed::Box<TE204207>>,
    pub E205208: std::option::Option<std::boxed::Box<TE205208>>,
    pub E305101: std::option::Option<std::boxed::Box<TE305101>>,
    pub E305102: std::option::Option<std::boxed::Box<TE305102>>,
    pub E305103: std::option::Option<std::boxed::Box<TE305103>>,
}
impl crate::XmlValue for TCInfPedReg {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            ID: crate::XmlValue::read_value(&_value["ID"])?,
            TpAmb: crate::XmlValue::read_value(&_value["TpAmb"])?,
            VerAplic: crate::XmlValue::read_value(&_value["VerAplic"])?,
            DhEvento: crate::XmlValue::read_value(&_value["DhEvento"])?,
            CNPJAutor: crate::XmlValue::read_value(&_value["CNPJAutor"])?,
            CPFAutor: crate::XmlValue::read_value(&_value["CPFAutor"])?,
            ChNFSe: crate::XmlValue::read_value(&_value["ChNFSe"])?,
            E101101: crate::XmlValue::read_value(&_value["E101101"])?,
            E105102: crate::XmlValue::read_value(&_value["E105102"])?,
            E101103: crate::XmlValue::read_value(&_value["E101103"])?,
            E105104: crate::XmlValue::read_value(&_value["E105104"])?,
            E105105: crate::XmlValue::read_value(&_value["E105105"])?,
            E202201: crate::XmlValue::read_value(&_value["E202201"])?,
            E203202: crate::XmlValue::read_value(&_value["E203202"])?,
            E204203: crate::XmlValue::read_value(&_value["E204203"])?,
            E205204: crate::XmlValue::read_value(&_value["E205204"])?,
            E202205: crate::XmlValue::read_value(&_value["E202205"])?,
            E203206: crate::XmlValue::read_value(&_value["E203206"])?,
            E204207: crate::XmlValue::read_value(&_value["E204207"])?,
            E205208: crate::XmlValue::read_value(&_value["E205208"])?,
            E305101: crate::XmlValue::read_value(&_value["E305101"])?,
            E305102: crate::XmlValue::read_value(&_value["E305102"])?,
            E305103: crate::XmlValue::read_value(&_value["E305103"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("ID".to_owned(), crate::XmlValue::write_value(&self.ID));
        fields.insert("TpAmb".to_owned(), crate::XmlValue::write_value(&self.TpAmb));
        fields.insert("VerAplic".to_owned(), crate::XmlValue::write_value(&self.VerAplic));
        fields.insert("DhEvento".to_owned(), crate::XmlValue::write_value(&self.DhEvento));
        fields.insert("CNPJAutor".to_owned(), crate::XmlValue::write_value(&self.CNPJAutor));
        fields.insert("CPFAutor".to_owned(), crate::XmlValue::write_value(&self.CPFAutor));
        fields.insert("ChNFSe".to_owned(), crate::XmlValue::write_value(&self.ChNFSe));
        fields.insert("E101101".to_owned(), crate::XmlValue::write_value(&self.E101101));
        fields.insert("E105102".to_owned(), crate::XmlValue::write_value(&self.E105102));
        fields.insert("E101103".to_owned(), crate::XmlValue::write_value(&self.E101103));
        fields.insert("E105104".to_owned(), crate::XmlValue::write_value(&self.E105104));
        fields.insert("E105105".to_owned(), crate::XmlValue::write_value(&self.E105105));
        fields.insert("E202201".to_owned(), crate::XmlValue::write_value(&self.E202201));
        fields.insert("E203202".to_owned(), crate::XmlValue::write_value(&self.E203202));
        fields.insert("E204203".to_owned(), crate::XmlValue::write_value(&self.E204203));
        fields.insert("E205204".to_owned(), crate::XmlValue::write_value(&self.E205204));
        fields.insert("E202205".to_owned(), crate::XmlValue::write_value(&self.E202205));
        fields.insert("E203206".to_owned(), crate::XmlValue::write_value(&self.E203206));
        fields.insert("E204207".to_owned(), crate::XmlValue::write_value(&self.E204207));
        fields.insert("E205208".to_owned(), crate::XmlValue::write_value(&self.E205208));
        fields.insert("E305101".to_owned(), crate::XmlValue::write_value(&self.E305101));
        fields.insert("E305102".to_owned(), crate::XmlValue::write_value(&self.E305102));
        fields.insert("E305103".to_owned(), crate::XmlValue::write_value(&self.E305103));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfoCompl {
    pub IDDocTec: std::option::Option<std::boxed::Box<TSDRT>>,
    pub DocRef: std::option::Option<std::boxed::Box<TSDesc255>>,
    pub XPed: std::option::Option<std::boxed::Box<TSNumeroEndereco>>,
    pub GItemPed: std::option::Option<std::boxed::Box<TCInfoItemPed>>,
    pub XInfComp: std::option::Option<std::boxed::Box<TSDescInfCompl>>,
}
impl crate::XmlValue for TCInfoCompl {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            IDDocTec: crate::XmlValue::read_value(&_value["IDDocTec"])?,
            DocRef: crate::XmlValue::read_value(&_value["DocRef"])?,
            XPed: crate::XmlValue::read_value(&_value["XPed"])?,
            GItemPed: crate::XmlValue::read_value(&_value["GItemPed"])?,
            XInfComp: crate::XmlValue::read_value(&_value["XInfComp"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("IDDocTec".to_owned(), crate::XmlValue::write_value(&self.IDDocTec));
        fields.insert("DocRef".to_owned(), crate::XmlValue::write_value(&self.DocRef));
        fields.insert("XPed".to_owned(), crate::XmlValue::write_value(&self.XPed));
        fields.insert("GItemPed".to_owned(), crate::XmlValue::write_value(&self.GItemPed));
        fields.insert("XInfComp".to_owned(), crate::XmlValue::write_value(&self.XInfComp));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfoDedRed {
    pub PDR: std::option::Option<std::boxed::Box<TSDec3V2>>,
    pub VDR: std::option::Option<std::boxed::Box<TSDec15V2>>,
    pub Documentos: std::option::Option<std::boxed::Box<TCListaDocDedRed>>,
}
impl crate::XmlValue for TCInfoDedRed {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PDR: crate::XmlValue::read_value(&_value["PDR"])?,
            VDR: crate::XmlValue::read_value(&_value["VDR"])?,
            Documentos: crate::XmlValue::read_value(&_value["Documentos"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PDR".to_owned(), crate::XmlValue::write_value(&self.PDR));
        fields.insert("VDR".to_owned(), crate::XmlValue::write_value(&self.VDR));
        fields.insert("Documentos".to_owned(), crate::XmlValue::write_value(&self.Documentos));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfoItemPed {
    pub XItemPed: std::vec::Vec<TSNumeroEndereco>,
}
impl crate::XmlValue for TCInfoItemPed {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XItemPed: crate::XmlValue::read_value(&_value["XItemPed"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XItemPed".to_owned(), crate::XmlValue::write_value(&self.XItemPed));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfoObra {
    pub InscImobFisc: std::option::Option<std::boxed::Box<TSInscImobFisc>>,
    pub CObra: std::option::Option<std::boxed::Box<TSCodObra>>,
    pub CCIB: std::option::Option<std::boxed::Box<TSCodCIB>>,
    pub End: std::option::Option<std::boxed::Box<TCEnderObraEvento>>,
}
impl crate::XmlValue for TCInfoObra {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InscImobFisc: crate::XmlValue::read_value(&_value["InscImobFisc"])?,
            CObra: crate::XmlValue::read_value(&_value["CObra"])?,
            CCIB: crate::XmlValue::read_value(&_value["CCIB"])?,
            End: crate::XmlValue::read_value(&_value["End"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InscImobFisc".to_owned(), crate::XmlValue::write_value(&self.InscImobFisc));
        fields.insert("CObra".to_owned(), crate::XmlValue::write_value(&self.CObra));
        fields.insert("CCIB".to_owned(), crate::XmlValue::write_value(&self.CCIB));
        fields.insert("End".to_owned(), crate::XmlValue::write_value(&self.End));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfoPessoa {
    pub CNPJ: std::option::Option<std::boxed::Box<TSCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TSCPF>>,
    pub NIF: std::option::Option<std::boxed::Box<TSNIF>>,
    pub CNaoNIF: std::option::Option<std::boxed::Box<TSCodNaoNIF>>,
    pub CAEPF: std::option::Option<std::boxed::Box<TSCAEPF>>,
    pub IM: std::option::Option<std::boxed::Box<TSInscMun>>,
    pub XNome: TSNomeRazaoSocial,
    pub End: std::option::Option<std::boxed::Box<TCEndereco>>,
    pub Fone: std::option::Option<std::boxed::Box<TSTelefone>>,
    pub Email: std::option::Option<std::boxed::Box<TSEmail>>,
}
impl crate::XmlValue for TCInfoPessoa {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            NIF: crate::XmlValue::read_value(&_value["NIF"])?,
            CNaoNIF: crate::XmlValue::read_value(&_value["CNaoNIF"])?,
            CAEPF: crate::XmlValue::read_value(&_value["CAEPF"])?,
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
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("NIF".to_owned(), crate::XmlValue::write_value(&self.NIF));
        fields.insert("CNaoNIF".to_owned(), crate::XmlValue::write_value(&self.CNaoNIF));
        fields.insert("CAEPF".to_owned(), crate::XmlValue::write_value(&self.CAEPF));
        fields.insert("IM".to_owned(), crate::XmlValue::write_value(&self.IM));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("End".to_owned(), crate::XmlValue::write_value(&self.End));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfoPrestador {
    pub CNPJ: std::option::Option<std::boxed::Box<TSCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TSCPF>>,
    pub NIF: std::option::Option<std::boxed::Box<TSNIF>>,
    pub CNaoNIF: std::option::Option<std::boxed::Box<TSCodNaoNIF>>,
    pub CAEPF: std::option::Option<std::boxed::Box<TSCAEPF>>,
    pub IM: std::option::Option<std::boxed::Box<TSInscMun>>,
    pub XNome: std::option::Option<std::boxed::Box<TSNomeRazaoSocial>>,
    pub End: std::option::Option<std::boxed::Box<TCEndereco>>,
    pub Fone: std::option::Option<std::boxed::Box<TSTelefone>>,
    pub Email: std::option::Option<std::boxed::Box<TSEmail>>,
    pub RegTrib: TCRegTrib,
}
impl crate::XmlValue for TCInfoPrestador {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            NIF: crate::XmlValue::read_value(&_value["NIF"])?,
            CNaoNIF: crate::XmlValue::read_value(&_value["CNaoNIF"])?,
            CAEPF: crate::XmlValue::read_value(&_value["CAEPF"])?,
            IM: crate::XmlValue::read_value(&_value["IM"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            End: crate::XmlValue::read_value(&_value["End"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
            RegTrib: crate::XmlValue::read_value(&_value["RegTrib"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("NIF".to_owned(), crate::XmlValue::write_value(&self.NIF));
        fields.insert("CNaoNIF".to_owned(), crate::XmlValue::write_value(&self.CNaoNIF));
        fields.insert("CAEPF".to_owned(), crate::XmlValue::write_value(&self.CAEPF));
        fields.insert("IM".to_owned(), crate::XmlValue::write_value(&self.IM));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("End".to_owned(), crate::XmlValue::write_value(&self.End));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        fields.insert("RegTrib".to_owned(), crate::XmlValue::write_value(&self.RegTrib));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfoRefNFSe {
    pub RefNFSe: std::vec::Vec<TSChaveNFSe>,
}
impl crate::XmlValue for TCInfoRefNFSe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            RefNFSe: crate::XmlValue::read_value(&_value["RefNFSe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("RefNFSe".to_owned(), crate::XmlValue::write_value(&self.RefNFSe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfoTributacao {
    pub TribMun: TCTribMunicipal,
    pub TribFed: std::option::Option<std::boxed::Box<TCTribFederal>>,
    pub TotTrib: TCTribTotal,
}
impl crate::XmlValue for TCInfoTributacao {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TribMun: crate::XmlValue::read_value(&_value["TribMun"])?,
            TribFed: crate::XmlValue::read_value(&_value["TribFed"])?,
            TotTrib: crate::XmlValue::read_value(&_value["TotTrib"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TribMun".to_owned(), crate::XmlValue::write_value(&self.TribMun));
        fields.insert("TribFed".to_owned(), crate::XmlValue::write_value(&self.TribFed));
        fields.insert("TotTrib".to_owned(), crate::XmlValue::write_value(&self.TotTrib));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCInfoValores {
    pub VServPrest: TCVServPrest,
    pub VDescCondIncond: std::option::Option<std::boxed::Box<TCVDescCondIncond>>,
    pub VDedRed: std::option::Option<std::boxed::Box<TCInfoDedRed>>,
    pub Trib: TCInfoTributacao,
}
impl crate::XmlValue for TCInfoValores {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VServPrest: crate::XmlValue::read_value(&_value["VServPrest"])?,
            VDescCondIncond: crate::XmlValue::read_value(&_value["VDescCondIncond"])?,
            VDedRed: crate::XmlValue::read_value(&_value["VDedRed"])?,
            Trib: crate::XmlValue::read_value(&_value["Trib"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VServPrest".to_owned(), crate::XmlValue::write_value(&self.VServPrest));
        fields.insert("VDescCondIncond".to_owned(), crate::XmlValue::write_value(&self.VDescCondIncond));
        fields.insert("VDedRed".to_owned(), crate::XmlValue::write_value(&self.VDedRed));
        fields.insert("Trib".to_owned(), crate::XmlValue::write_value(&self.Trib));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCListaDocDedRed {
    pub DocDedRed: std::vec::Vec<TCDocDedRed>,
}
impl crate::XmlValue for TCListaDocDedRed {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            DocDedRed: crate::XmlValue::read_value(&_value["DocDedRed"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("DocDedRed".to_owned(), crate::XmlValue::write_value(&self.DocDedRed));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCLocPrest {
    pub CLocPrestacao: std::option::Option<std::boxed::Box<TSCodMunIBGE>>,
    pub CPaisPrestacao: std::option::Option<std::boxed::Box<TSCodPaisISO>>,
}
impl crate::XmlValue for TCLocPrest {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CLocPrestacao: crate::XmlValue::read_value(&_value["CLocPrestacao"])?,
            CPaisPrestacao: crate::XmlValue::read_value(&_value["CPaisPrestacao"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CLocPrestacao".to_owned(), crate::XmlValue::write_value(&self.CLocPrestacao));
        fields.insert("CPaisPrestacao".to_owned(), crate::XmlValue::write_value(&self.CPaisPrestacao));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCNFSe {
    pub Versao: TVerNFSe,
    pub InfNFSe: TCInfNFSe,
    pub Signature: SignatureType,
}
impl crate::XmlValue for TCNFSe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            InfNFSe: crate::XmlValue::read_value(&_value["InfNFSe"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("InfNFSe".to_owned(), crate::XmlValue::write_value(&self.InfNFSe));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
pub type TCObjetoLocacao = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct TCPedRegEvt {
    pub Versao: TVerNFSe,
    pub InfPedReg: TCInfPedReg,
    pub Signature: std::option::Option<std::boxed::Box<SignatureType>>,
}
impl crate::XmlValue for TCPedRegEvt {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Versao: crate::XmlValue::read_value(&_value["Versao"])?,
            InfPedReg: crate::XmlValue::read_value(&_value["InfPedReg"])?,
            Signature: crate::XmlValue::read_value(&_value["Signature"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Versao".to_owned(), crate::XmlValue::write_value(&self.Versao));
        fields.insert("InfPedReg".to_owned(), crate::XmlValue::write_value(&self.InfPedReg));
        fields.insert("Signature".to_owned(), crate::XmlValue::write_value(&self.Signature));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCIBSCBS {
    pub CLocalidadeIncid: TSCodMunIBGE,
    pub XLocalidadeIncid: TSDesc600,
    pub PRedutor: std::option::Option<std::boxed::Box<TSDec2V2>>,
    pub Valores: TCRTCValoresIBSCBS,
    pub TotCIBS: TCRTCTotalCIBS,
}
impl crate::XmlValue for TCRTCIBSCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CLocalidadeIncid: crate::XmlValue::read_value(&_value["CLocalidadeIncid"])?,
            XLocalidadeIncid: crate::XmlValue::read_value(&_value["XLocalidadeIncid"])?,
            PRedutor: crate::XmlValue::read_value(&_value["PRedutor"])?,
            Valores: crate::XmlValue::read_value(&_value["Valores"])?,
            TotCIBS: crate::XmlValue::read_value(&_value["TotCIBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CLocalidadeIncid".to_owned(), crate::XmlValue::write_value(&self.CLocalidadeIncid));
        fields.insert("XLocalidadeIncid".to_owned(), crate::XmlValue::write_value(&self.XLocalidadeIncid));
        fields.insert("PRedutor".to_owned(), crate::XmlValue::write_value(&self.PRedutor));
        fields.insert("Valores".to_owned(), crate::XmlValue::write_value(&self.Valores));
        fields.insert("TotCIBS".to_owned(), crate::XmlValue::write_value(&self.TotCIBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCInfoDest {
    pub CNPJ: std::option::Option<std::boxed::Box<TSCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TSCPF>>,
    pub NIF: std::option::Option<std::boxed::Box<TSNIF>>,
    pub CNaoNIF: std::option::Option<std::boxed::Box<TSCodNaoNIF>>,
    pub XNome: TSDesc150,
    pub End: std::option::Option<std::boxed::Box<TCEndereco>>,
    pub Fone: std::option::Option<std::boxed::Box<TSTelefone>>,
    pub Email: std::option::Option<std::boxed::Box<TSEmail>>,
}
impl crate::XmlValue for TCRTCInfoDest {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            NIF: crate::XmlValue::read_value(&_value["NIF"])?,
            CNaoNIF: crate::XmlValue::read_value(&_value["CNaoNIF"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
            End: crate::XmlValue::read_value(&_value["End"])?,
            Fone: crate::XmlValue::read_value(&_value["Fone"])?,
            Email: crate::XmlValue::read_value(&_value["Email"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("NIF".to_owned(), crate::XmlValue::write_value(&self.NIF));
        fields.insert("CNaoNIF".to_owned(), crate::XmlValue::write_value(&self.CNaoNIF));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        fields.insert("End".to_owned(), crate::XmlValue::write_value(&self.End));
        fields.insert("Fone".to_owned(), crate::XmlValue::write_value(&self.Fone));
        fields.insert("Email".to_owned(), crate::XmlValue::write_value(&self.Email));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCInfoIBSCBS {
    pub FinNFSe: TSRTCFinNFSe,
    pub IndFinal: std::option::Option<std::boxed::Box<TSRTCIndFinal>>,
    pub CIndOp: TSRTCCodIndOp,
    pub TpOper: std::option::Option<std::boxed::Box<TSRTCTpOper>>,
    pub GRefNFSe: std::option::Option<std::boxed::Box<TCInfoRefNFSe>>,
    pub TpEnteGov: std::option::Option<std::boxed::Box<TSRTCTpEnteGov>>,
    pub IndDest: TSRTCIndDest,
    pub Dest: std::option::Option<std::boxed::Box<TCRTCInfoDest>>,
    pub Imovel: std::option::Option<std::boxed::Box<TCRTCInfoImovel>>,
    pub Valores: TCRTCInfoValoresIBSCBS,
}
impl crate::XmlValue for TCRTCInfoIBSCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            FinNFSe: crate::XmlValue::read_value(&_value["FinNFSe"])?,
            IndFinal: crate::XmlValue::read_value(&_value["IndFinal"])?,
            CIndOp: crate::XmlValue::read_value(&_value["CIndOp"])?,
            TpOper: crate::XmlValue::read_value(&_value["TpOper"])?,
            GRefNFSe: crate::XmlValue::read_value(&_value["GRefNFSe"])?,
            TpEnteGov: crate::XmlValue::read_value(&_value["TpEnteGov"])?,
            IndDest: crate::XmlValue::read_value(&_value["IndDest"])?,
            Dest: crate::XmlValue::read_value(&_value["Dest"])?,
            Imovel: crate::XmlValue::read_value(&_value["Imovel"])?,
            Valores: crate::XmlValue::read_value(&_value["Valores"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("FinNFSe".to_owned(), crate::XmlValue::write_value(&self.FinNFSe));
        fields.insert("IndFinal".to_owned(), crate::XmlValue::write_value(&self.IndFinal));
        fields.insert("CIndOp".to_owned(), crate::XmlValue::write_value(&self.CIndOp));
        fields.insert("TpOper".to_owned(), crate::XmlValue::write_value(&self.TpOper));
        fields.insert("GRefNFSe".to_owned(), crate::XmlValue::write_value(&self.GRefNFSe));
        fields.insert("TpEnteGov".to_owned(), crate::XmlValue::write_value(&self.TpEnteGov));
        fields.insert("IndDest".to_owned(), crate::XmlValue::write_value(&self.IndDest));
        fields.insert("Dest".to_owned(), crate::XmlValue::write_value(&self.Dest));
        fields.insert("Imovel".to_owned(), crate::XmlValue::write_value(&self.Imovel));
        fields.insert("Valores".to_owned(), crate::XmlValue::write_value(&self.Valores));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCInfoImovel {
    pub InscImobFisc: std::option::Option<std::boxed::Box<TSInscImobFisc>>,
    pub CCIB: std::option::Option<std::boxed::Box<TSCodCIB>>,
    pub End: std::option::Option<std::boxed::Box<TCEnderObraEvento>>,
}
impl crate::XmlValue for TCRTCInfoImovel {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            InscImobFisc: crate::XmlValue::read_value(&_value["InscImobFisc"])?,
            CCIB: crate::XmlValue::read_value(&_value["CCIB"])?,
            End: crate::XmlValue::read_value(&_value["End"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("InscImobFisc".to_owned(), crate::XmlValue::write_value(&self.InscImobFisc));
        fields.insert("CCIB".to_owned(), crate::XmlValue::write_value(&self.CCIB));
        fields.insert("End".to_owned(), crate::XmlValue::write_value(&self.End));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCInfoReeRepRes {
    pub Documentos: std::vec::Vec<TCRTCListaDoc>,
}
impl crate::XmlValue for TCRTCInfoReeRepRes {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Documentos: crate::XmlValue::read_value(&_value["Documentos"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Documentos".to_owned(), crate::XmlValue::write_value(&self.Documentos));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCInfoTributosDif {
    pub PDifUF: TSDec3V2,
    pub PDifMun: TSDec3V2,
    pub PDifCBS: TSDec3V2,
}
impl crate::XmlValue for TCRTCInfoTributosDif {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PDifUF: crate::XmlValue::read_value(&_value["PDifUF"])?,
            PDifMun: crate::XmlValue::read_value(&_value["PDifMun"])?,
            PDifCBS: crate::XmlValue::read_value(&_value["PDifCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PDifUF".to_owned(), crate::XmlValue::write_value(&self.PDifUF));
        fields.insert("PDifMun".to_owned(), crate::XmlValue::write_value(&self.PDifMun));
        fields.insert("PDifCBS".to_owned(), crate::XmlValue::write_value(&self.PDifCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCInfoTributosIBSCBS {
    pub GIBSCBS: TCRTCInfoTributosSitClas,
}
impl crate::XmlValue for TCRTCInfoTributosIBSCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GIBSCBS: crate::XmlValue::read_value(&_value["GIBSCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GIBSCBS".to_owned(), crate::XmlValue::write_value(&self.GIBSCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCInfoTributosSitClas {
    pub CST: TSRTCCodSitTrib,
    pub CClassTrib: TSRTCCodClassTrib,
    pub CCredPres: std::option::Option<std::boxed::Box<TSRTCCodCredPres>>,
    pub GTribRegular: std::option::Option<std::boxed::Box<TCRTCInfoTributosTribRegular>>,
    pub GDif: std::option::Option<std::boxed::Box<TCRTCInfoTributosDif>>,
}
impl crate::XmlValue for TCRTCInfoTributosSitClas {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            CClassTrib: crate::XmlValue::read_value(&_value["CClassTrib"])?,
            CCredPres: crate::XmlValue::read_value(&_value["CCredPres"])?,
            GTribRegular: crate::XmlValue::read_value(&_value["GTribRegular"])?,
            GDif: crate::XmlValue::read_value(&_value["GDif"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CST".to_owned(), crate::XmlValue::write_value(&self.CST));
        fields.insert("CClassTrib".to_owned(), crate::XmlValue::write_value(&self.CClassTrib));
        fields.insert("CCredPres".to_owned(), crate::XmlValue::write_value(&self.CCredPres));
        fields.insert("GTribRegular".to_owned(), crate::XmlValue::write_value(&self.GTribRegular));
        fields.insert("GDif".to_owned(), crate::XmlValue::write_value(&self.GDif));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCInfoTributosTribRegular {
    pub CSTReg: TSRTCCodSitTrib,
    pub CClassTribReg: TSRTCCodClassTrib,
}
impl crate::XmlValue for TCRTCInfoTributosTribRegular {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CSTReg: crate::XmlValue::read_value(&_value["CSTReg"])?,
            CClassTribReg: crate::XmlValue::read_value(&_value["CClassTribReg"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CSTReg".to_owned(), crate::XmlValue::write_value(&self.CSTReg));
        fields.insert("CClassTribReg".to_owned(), crate::XmlValue::write_value(&self.CClassTribReg));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCInfoValoresIBSCBS {
    pub GReeRepRes: std::option::Option<std::boxed::Box<TCRTCInfoReeRepRes>>,
    pub Trib: TCRTCInfoTributosIBSCBS,
}
impl crate::XmlValue for TCRTCInfoValoresIBSCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GReeRepRes: crate::XmlValue::read_value(&_value["GReeRepRes"])?,
            Trib: crate::XmlValue::read_value(&_value["Trib"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GReeRepRes".to_owned(), crate::XmlValue::write_value(&self.GReeRepRes));
        fields.insert("Trib".to_owned(), crate::XmlValue::write_value(&self.Trib));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCListaDoc {
    pub DFeNacional: std::option::Option<std::boxed::Box<TCRTCListaDocDFe>>,
    pub DocFiscalOutro: std::option::Option<std::boxed::Box<TCRTCListaDocFiscalOutro>>,
    pub DocOutro: std::option::Option<std::boxed::Box<TCRTCListaDocOutro>>,
    pub Fornec: std::option::Option<std::boxed::Box<TCRTCListaDocFornec>>,
    pub DtEmiDoc: TSData,
    pub DtCompDoc: TSData,
    pub TpReeRepRes: TSRTCTpReeRepRes,
    pub XTpReeRepRes: std::option::Option<std::boxed::Box<TSDesc150>>,
    pub VlrReeRepRes: TSDec15V2,
}
impl crate::XmlValue for TCRTCListaDoc {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            DFeNacional: crate::XmlValue::read_value(&_value["DFeNacional"])?,
            DocFiscalOutro: crate::XmlValue::read_value(&_value["DocFiscalOutro"])?,
            DocOutro: crate::XmlValue::read_value(&_value["DocOutro"])?,
            Fornec: crate::XmlValue::read_value(&_value["Fornec"])?,
            DtEmiDoc: crate::XmlValue::read_value(&_value["DtEmiDoc"])?,
            DtCompDoc: crate::XmlValue::read_value(&_value["DtCompDoc"])?,
            TpReeRepRes: crate::XmlValue::read_value(&_value["TpReeRepRes"])?,
            XTpReeRepRes: crate::XmlValue::read_value(&_value["XTpReeRepRes"])?,
            VlrReeRepRes: crate::XmlValue::read_value(&_value["VlrReeRepRes"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("DFeNacional".to_owned(), crate::XmlValue::write_value(&self.DFeNacional));
        fields.insert("DocFiscalOutro".to_owned(), crate::XmlValue::write_value(&self.DocFiscalOutro));
        fields.insert("DocOutro".to_owned(), crate::XmlValue::write_value(&self.DocOutro));
        fields.insert("Fornec".to_owned(), crate::XmlValue::write_value(&self.Fornec));
        fields.insert("DtEmiDoc".to_owned(), crate::XmlValue::write_value(&self.DtEmiDoc));
        fields.insert("DtCompDoc".to_owned(), crate::XmlValue::write_value(&self.DtCompDoc));
        fields.insert("TpReeRepRes".to_owned(), crate::XmlValue::write_value(&self.TpReeRepRes));
        fields.insert("XTpReeRepRes".to_owned(), crate::XmlValue::write_value(&self.XTpReeRepRes));
        fields.insert("VlrReeRepRes".to_owned(), crate::XmlValue::write_value(&self.VlrReeRepRes));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCListaDocDFe {
    pub TipoChaveDFe: TSRTCTipoChaveDFe,
    pub XTipoChaveDFe: std::option::Option<std::boxed::Box<TSDesc255>>,
    pub ChaveDFe: TSRTCChaveDFe,
}
impl crate::XmlValue for TCRTCListaDocDFe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TipoChaveDFe: crate::XmlValue::read_value(&_value["TipoChaveDFe"])?,
            XTipoChaveDFe: crate::XmlValue::read_value(&_value["XTipoChaveDFe"])?,
            ChaveDFe: crate::XmlValue::read_value(&_value["ChaveDFe"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TipoChaveDFe".to_owned(), crate::XmlValue::write_value(&self.TipoChaveDFe));
        fields.insert("XTipoChaveDFe".to_owned(), crate::XmlValue::write_value(&self.XTipoChaveDFe));
        fields.insert("ChaveDFe".to_owned(), crate::XmlValue::write_value(&self.ChaveDFe));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCListaDocFiscalOutro {
    pub CMunDocFiscal: TSNum7Dig,
    pub NDocFiscal: TSDesc255,
    pub XDocFiscal: TSDesc255,
}
impl crate::XmlValue for TCRTCListaDocFiscalOutro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CMunDocFiscal: crate::XmlValue::read_value(&_value["CMunDocFiscal"])?,
            NDocFiscal: crate::XmlValue::read_value(&_value["NDocFiscal"])?,
            XDocFiscal: crate::XmlValue::read_value(&_value["XDocFiscal"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CMunDocFiscal".to_owned(), crate::XmlValue::write_value(&self.CMunDocFiscal));
        fields.insert("NDocFiscal".to_owned(), crate::XmlValue::write_value(&self.NDocFiscal));
        fields.insert("XDocFiscal".to_owned(), crate::XmlValue::write_value(&self.XDocFiscal));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCListaDocFornec {
    pub CNPJ: std::option::Option<std::boxed::Box<TSCNPJ>>,
    pub CPF: std::option::Option<std::boxed::Box<TSCPF>>,
    pub NIF: std::option::Option<std::boxed::Box<TSNIF>>,
    pub CNaoNIF: std::option::Option<std::boxed::Box<TSCodNaoNIF>>,
    pub XNome: TSDesc150,
}
impl crate::XmlValue for TCRTCListaDocFornec {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CNPJ: crate::XmlValue::read_value(&_value["CNPJ"])?,
            CPF: crate::XmlValue::read_value(&_value["CPF"])?,
            NIF: crate::XmlValue::read_value(&_value["NIF"])?,
            CNaoNIF: crate::XmlValue::read_value(&_value["CNaoNIF"])?,
            XNome: crate::XmlValue::read_value(&_value["XNome"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("CNPJ".to_owned(), crate::XmlValue::write_value(&self.CNPJ));
        fields.insert("CPF".to_owned(), crate::XmlValue::write_value(&self.CPF));
        fields.insert("NIF".to_owned(), crate::XmlValue::write_value(&self.NIF));
        fields.insert("CNaoNIF".to_owned(), crate::XmlValue::write_value(&self.CNaoNIF));
        fields.insert("XNome".to_owned(), crate::XmlValue::write_value(&self.XNome));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCListaDocOutro {
    pub NDoc: TSDesc255,
    pub XDoc: TSDesc255,
}
impl crate::XmlValue for TCRTCListaDocOutro {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            NDoc: crate::XmlValue::read_value(&_value["NDoc"])?,
            XDoc: crate::XmlValue::read_value(&_value["XDoc"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("NDoc".to_owned(), crate::XmlValue::write_value(&self.NDoc));
        fields.insert("XDoc".to_owned(), crate::XmlValue::write_value(&self.XDoc));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCTotalCBS {
    pub GCBSCredPres: std::option::Option<std::boxed::Box<TCRTCTotalCBSCredPres>>,
    pub VDifCBS: std::option::Option<std::boxed::Box<TSDec15V2>>,
    pub VCBS: TSDec15V2,
}
impl crate::XmlValue for TCRTCTotalCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            GCBSCredPres: crate::XmlValue::read_value(&_value["GCBSCredPres"])?,
            VDifCBS: crate::XmlValue::read_value(&_value["VDifCBS"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("GCBSCredPres".to_owned(), crate::XmlValue::write_value(&self.GCBSCredPres));
        fields.insert("VDifCBS".to_owned(), crate::XmlValue::write_value(&self.VDifCBS));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCTotalCBSCredPres {
    pub PCredPresCBS: TSDec2V2,
    pub VCredPresCBS: TSDec15V2,
}
impl crate::XmlValue for TCRTCTotalCBSCredPres {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PCredPresCBS: crate::XmlValue::read_value(&_value["PCredPresCBS"])?,
            VCredPresCBS: crate::XmlValue::read_value(&_value["VCredPresCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PCredPresCBS".to_owned(), crate::XmlValue::write_value(&self.PCredPresCBS));
        fields.insert("VCredPresCBS".to_owned(), crate::XmlValue::write_value(&self.VCredPresCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCTotalCIBS {
    pub VTotNF: TSDec15V2,
    pub GIBS: TCRTCTotalIBS,
    pub GCBS: TCRTCTotalCBS,
    pub GTribRegular: std::option::Option<std::boxed::Box<TCRTCTotalTribRegular>>,
    pub GTribCompraGov: std::option::Option<std::boxed::Box<TCRTCTotalTribCompraGov>>,
}
impl crate::XmlValue for TCRTCTotalCIBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VTotNF: crate::XmlValue::read_value(&_value["VTotNF"])?,
            GIBS: crate::XmlValue::read_value(&_value["GIBS"])?,
            GCBS: crate::XmlValue::read_value(&_value["GCBS"])?,
            GTribRegular: crate::XmlValue::read_value(&_value["GTribRegular"])?,
            GTribCompraGov: crate::XmlValue::read_value(&_value["GTribCompraGov"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VTotNF".to_owned(), crate::XmlValue::write_value(&self.VTotNF));
        fields.insert("GIBS".to_owned(), crate::XmlValue::write_value(&self.GIBS));
        fields.insert("GCBS".to_owned(), crate::XmlValue::write_value(&self.GCBS));
        fields.insert("GTribRegular".to_owned(), crate::XmlValue::write_value(&self.GTribRegular));
        fields.insert("GTribCompraGov".to_owned(), crate::XmlValue::write_value(&self.GTribCompraGov));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCTotalIBS {
    pub VIBSTot: TSDec15V2,
    pub GIBSCredPres: std::option::Option<std::boxed::Box<TCRTCTotalIBSCredPres>>,
    pub GIBSUFTot: TCRTCTotalIBSUF,
    pub GIBSMunTot: TCRTCTotalIBSMun,
}
impl crate::XmlValue for TCRTCTotalIBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VIBSTot: crate::XmlValue::read_value(&_value["VIBSTot"])?,
            GIBSCredPres: crate::XmlValue::read_value(&_value["GIBSCredPres"])?,
            GIBSUFTot: crate::XmlValue::read_value(&_value["GIBSUFTot"])?,
            GIBSMunTot: crate::XmlValue::read_value(&_value["GIBSMunTot"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VIBSTot".to_owned(), crate::XmlValue::write_value(&self.VIBSTot));
        fields.insert("GIBSCredPres".to_owned(), crate::XmlValue::write_value(&self.GIBSCredPres));
        fields.insert("GIBSUFTot".to_owned(), crate::XmlValue::write_value(&self.GIBSUFTot));
        fields.insert("GIBSMunTot".to_owned(), crate::XmlValue::write_value(&self.GIBSMunTot));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCTotalIBSCredPres {
    pub PCredPresIBS: TSDec2V2,
    pub VCredPresIBS: TSDec15V2,
}
impl crate::XmlValue for TCRTCTotalIBSCredPres {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PCredPresIBS: crate::XmlValue::read_value(&_value["PCredPresIBS"])?,
            VCredPresIBS: crate::XmlValue::read_value(&_value["VCredPresIBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PCredPresIBS".to_owned(), crate::XmlValue::write_value(&self.PCredPresIBS));
        fields.insert("VCredPresIBS".to_owned(), crate::XmlValue::write_value(&self.VCredPresIBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCTotalIBSMun {
    pub VDifMun: std::option::Option<std::boxed::Box<TSDec15V2>>,
    pub VIBSMun: TSDec15V2,
}
impl crate::XmlValue for TCRTCTotalIBSMun {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VDifMun: crate::XmlValue::read_value(&_value["VDifMun"])?,
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VDifMun".to_owned(), crate::XmlValue::write_value(&self.VDifMun));
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCTotalIBSUF {
    pub VDifUF: std::option::Option<std::boxed::Box<TSDec15V2>>,
    pub VIBSUF: TSDec15V2,
}
impl crate::XmlValue for TCRTCTotalIBSUF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VDifUF: crate::XmlValue::read_value(&_value["VDifUF"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VDifUF".to_owned(), crate::XmlValue::write_value(&self.VDifUF));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCTotalTribCompraGov {
    pub PIBSUF: TSDec2V2,
    pub VIBSUF: TSDec15V2,
    pub PIBSMun: TSDec2V2,
    pub VIBSMun: TSDec15V2,
    pub PCBS: TSDec2V2,
    pub VCBS: TSDec15V2,
}
impl crate::XmlValue for TCRTCTotalTribCompraGov {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PIBSUF: crate::XmlValue::read_value(&_value["PIBSUF"])?,
            VIBSUF: crate::XmlValue::read_value(&_value["VIBSUF"])?,
            PIBSMun: crate::XmlValue::read_value(&_value["PIBSMun"])?,
            VIBSMun: crate::XmlValue::read_value(&_value["VIBSMun"])?,
            PCBS: crate::XmlValue::read_value(&_value["PCBS"])?,
            VCBS: crate::XmlValue::read_value(&_value["VCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PIBSUF".to_owned(), crate::XmlValue::write_value(&self.PIBSUF));
        fields.insert("VIBSUF".to_owned(), crate::XmlValue::write_value(&self.VIBSUF));
        fields.insert("PIBSMun".to_owned(), crate::XmlValue::write_value(&self.PIBSMun));
        fields.insert("VIBSMun".to_owned(), crate::XmlValue::write_value(&self.VIBSMun));
        fields.insert("PCBS".to_owned(), crate::XmlValue::write_value(&self.PCBS));
        fields.insert("VCBS".to_owned(), crate::XmlValue::write_value(&self.VCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCTotalTribRegular {
    pub PAliqEfeRegIBSUF: TSDec2V2,
    pub VTribRegIBSUF: TSDec15V2,
    pub PAliqEfeRegIBSMun: TSDec2V2,
    pub VTribRegIBSMun: TSDec15V2,
    pub PAliqEfeRegCBS: TSDec2V2,
    pub VTribRegCBS: TSDec15V2,
}
impl crate::XmlValue for TCRTCTotalTribRegular {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PAliqEfeRegIBSUF: crate::XmlValue::read_value(&_value["PAliqEfeRegIBSUF"])?,
            VTribRegIBSUF: crate::XmlValue::read_value(&_value["VTribRegIBSUF"])?,
            PAliqEfeRegIBSMun: crate::XmlValue::read_value(&_value["PAliqEfeRegIBSMun"])?,
            VTribRegIBSMun: crate::XmlValue::read_value(&_value["VTribRegIBSMun"])?,
            PAliqEfeRegCBS: crate::XmlValue::read_value(&_value["PAliqEfeRegCBS"])?,
            VTribRegCBS: crate::XmlValue::read_value(&_value["VTribRegCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PAliqEfeRegIBSUF".to_owned(), crate::XmlValue::write_value(&self.PAliqEfeRegIBSUF));
        fields.insert("VTribRegIBSUF".to_owned(), crate::XmlValue::write_value(&self.VTribRegIBSUF));
        fields.insert("PAliqEfeRegIBSMun".to_owned(), crate::XmlValue::write_value(&self.PAliqEfeRegIBSMun));
        fields.insert("VTribRegIBSMun".to_owned(), crate::XmlValue::write_value(&self.VTribRegIBSMun));
        fields.insert("PAliqEfeRegCBS".to_owned(), crate::XmlValue::write_value(&self.PAliqEfeRegCBS));
        fields.insert("VTribRegCBS".to_owned(), crate::XmlValue::write_value(&self.VTribRegCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCValoresIBSCBS {
    pub VBC: TSDec15V2,
    pub VCalcReeRepRes: std::option::Option<std::boxed::Box<TSDec15V2>>,
    pub UF: TCRTCValoresIBSCBSUF,
    pub Mun: TCRTCValoresIBSCBSMun,
    pub Fed: TCRTCValoresIBSCBSFed,
}
impl crate::XmlValue for TCRTCValoresIBSCBS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            VCalcReeRepRes: crate::XmlValue::read_value(&_value["VCalcReeRepRes"])?,
            UF: crate::XmlValue::read_value(&_value["UF"])?,
            Mun: crate::XmlValue::read_value(&_value["Mun"])?,
            Fed: crate::XmlValue::read_value(&_value["Fed"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("VCalcReeRepRes".to_owned(), crate::XmlValue::write_value(&self.VCalcReeRepRes));
        fields.insert("UF".to_owned(), crate::XmlValue::write_value(&self.UF));
        fields.insert("Mun".to_owned(), crate::XmlValue::write_value(&self.Mun));
        fields.insert("Fed".to_owned(), crate::XmlValue::write_value(&self.Fed));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCValoresIBSCBSFed {
    pub PCBS: TSDec2V2,
    pub PRedAliqCBS: std::option::Option<std::boxed::Box<TSDec3V2>>,
    pub PAliqEfetCBS: TSDec2V2,
}
impl crate::XmlValue for TCRTCValoresIBSCBSFed {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PCBS: crate::XmlValue::read_value(&_value["PCBS"])?,
            PRedAliqCBS: crate::XmlValue::read_value(&_value["PRedAliqCBS"])?,
            PAliqEfetCBS: crate::XmlValue::read_value(&_value["PAliqEfetCBS"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PCBS".to_owned(), crate::XmlValue::write_value(&self.PCBS));
        fields.insert("PRedAliqCBS".to_owned(), crate::XmlValue::write_value(&self.PRedAliqCBS));
        fields.insert("PAliqEfetCBS".to_owned(), crate::XmlValue::write_value(&self.PAliqEfetCBS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCValoresIBSCBSMun {
    pub PIBSMun: TSDec2V2,
    pub PRedAliqMun: std::option::Option<std::boxed::Box<TSDec3V2>>,
    pub PAliqEfetMun: TSDec2V2,
}
impl crate::XmlValue for TCRTCValoresIBSCBSMun {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PIBSMun: crate::XmlValue::read_value(&_value["PIBSMun"])?,
            PRedAliqMun: crate::XmlValue::read_value(&_value["PRedAliqMun"])?,
            PAliqEfetMun: crate::XmlValue::read_value(&_value["PAliqEfetMun"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PIBSMun".to_owned(), crate::XmlValue::write_value(&self.PIBSMun));
        fields.insert("PRedAliqMun".to_owned(), crate::XmlValue::write_value(&self.PRedAliqMun));
        fields.insert("PAliqEfetMun".to_owned(), crate::XmlValue::write_value(&self.PAliqEfetMun));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRTCValoresIBSCBSUF {
    pub PIBSUF: TSDec2V2,
    pub PRedAliqUF: std::option::Option<std::boxed::Box<TSDec3V2>>,
    pub PAliqEfetUF: TSDec2V2,
}
impl crate::XmlValue for TCRTCValoresIBSCBSUF {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PIBSUF: crate::XmlValue::read_value(&_value["PIBSUF"])?,
            PRedAliqUF: crate::XmlValue::read_value(&_value["PRedAliqUF"])?,
            PAliqEfetUF: crate::XmlValue::read_value(&_value["PAliqEfetUF"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PIBSUF".to_owned(), crate::XmlValue::write_value(&self.PIBSUF));
        fields.insert("PRedAliqUF".to_owned(), crate::XmlValue::write_value(&self.PRedAliqUF));
        fields.insert("PAliqEfetUF".to_owned(), crate::XmlValue::write_value(&self.PAliqEfetUF));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCRegTrib {
    pub OpSimpNac: TSOpSimpNac,
    pub RegApTribSN: std::option::Option<std::boxed::Box<TSRegimeApuracaoSimpNac>>,
    pub RegEspTrib: TSRegEspTrib,
}
impl crate::XmlValue for TCRegTrib {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            OpSimpNac: crate::XmlValue::read_value(&_value["OpSimpNac"])?,
            RegApTribSN: crate::XmlValue::read_value(&_value["RegApTribSN"])?,
            RegEspTrib: crate::XmlValue::read_value(&_value["RegEspTrib"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("OpSimpNac".to_owned(), crate::XmlValue::write_value(&self.OpSimpNac));
        fields.insert("RegApTribSN".to_owned(), crate::XmlValue::write_value(&self.RegApTribSN));
        fields.insert("RegEspTrib".to_owned(), crate::XmlValue::write_value(&self.RegEspTrib));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCServ {
    pub LocPrest: TCLocPrest,
    pub CServ: TCCServ,
    pub ComExt: std::option::Option<std::boxed::Box<TCComExterior>>,
    pub Obra: std::option::Option<std::boxed::Box<TCInfoObra>>,
    pub AtvEvento: std::option::Option<std::boxed::Box<TCAtvEvento>>,
    pub InfoCompl: std::option::Option<std::boxed::Box<TCInfoCompl>>,
}
impl crate::XmlValue for TCServ {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            LocPrest: crate::XmlValue::read_value(&_value["LocPrest"])?,
            CServ: crate::XmlValue::read_value(&_value["CServ"])?,
            ComExt: crate::XmlValue::read_value(&_value["ComExt"])?,
            Obra: crate::XmlValue::read_value(&_value["Obra"])?,
            AtvEvento: crate::XmlValue::read_value(&_value["AtvEvento"])?,
            InfoCompl: crate::XmlValue::read_value(&_value["InfoCompl"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("LocPrest".to_owned(), crate::XmlValue::write_value(&self.LocPrest));
        fields.insert("CServ".to_owned(), crate::XmlValue::write_value(&self.CServ));
        fields.insert("ComExt".to_owned(), crate::XmlValue::write_value(&self.ComExt));
        fields.insert("Obra".to_owned(), crate::XmlValue::write_value(&self.Obra));
        fields.insert("AtvEvento".to_owned(), crate::XmlValue::write_value(&self.AtvEvento));
        fields.insert("InfoCompl".to_owned(), crate::XmlValue::write_value(&self.InfoCompl));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCSubstituicao {
    pub ChSubstda: TSChaveNFSe,
    pub CMotivo: TSCodJustSubst,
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
pub struct TCTribFederal {
    pub Piscofins: std::option::Option<std::boxed::Box<TCTribOutrosPISCOFINS>>,
    pub VRetCP: std::option::Option<std::boxed::Box<TSDec15V2>>,
    pub VRetIRRF: std::option::Option<std::boxed::Box<TSDec15V2>>,
    pub VRetCSLL: std::option::Option<std::boxed::Box<TSDec15V2>>,
}
impl crate::XmlValue for TCTribFederal {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            Piscofins: crate::XmlValue::read_value(&_value["Piscofins"])?,
            VRetCP: crate::XmlValue::read_value(&_value["VRetCP"])?,
            VRetIRRF: crate::XmlValue::read_value(&_value["VRetIRRF"])?,
            VRetCSLL: crate::XmlValue::read_value(&_value["VRetCSLL"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("Piscofins".to_owned(), crate::XmlValue::write_value(&self.Piscofins));
        fields.insert("VRetCP".to_owned(), crate::XmlValue::write_value(&self.VRetCP));
        fields.insert("VRetIRRF".to_owned(), crate::XmlValue::write_value(&self.VRetIRRF));
        fields.insert("VRetCSLL".to_owned(), crate::XmlValue::write_value(&self.VRetCSLL));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTribMunicipal {
    pub TribISSQN: TSTribISSQN,
    pub CPaisResult: std::option::Option<std::boxed::Box<TSCodPaisISO>>,
    pub TpImunidade: std::option::Option<std::boxed::Box<TSTipoImunidadeISSQN>>,
    pub ExigSusp: std::option::Option<std::boxed::Box<TCExigSuspensa>>,
    pub BM: std::option::Option<std::boxed::Box<TCBeneficioMunicipal>>,
    pub TpRetISSQN: TSTipoRetISSQN,
    pub PAliq: std::option::Option<std::boxed::Box<TSDec1V2>>,
}
impl crate::XmlValue for TCTribMunicipal {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            TribISSQN: crate::XmlValue::read_value(&_value["TribISSQN"])?,
            CPaisResult: crate::XmlValue::read_value(&_value["CPaisResult"])?,
            TpImunidade: crate::XmlValue::read_value(&_value["TpImunidade"])?,
            ExigSusp: crate::XmlValue::read_value(&_value["ExigSusp"])?,
            BM: crate::XmlValue::read_value(&_value["BM"])?,
            TpRetISSQN: crate::XmlValue::read_value(&_value["TpRetISSQN"])?,
            PAliq: crate::XmlValue::read_value(&_value["PAliq"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("TribISSQN".to_owned(), crate::XmlValue::write_value(&self.TribISSQN));
        fields.insert("CPaisResult".to_owned(), crate::XmlValue::write_value(&self.CPaisResult));
        fields.insert("TpImunidade".to_owned(), crate::XmlValue::write_value(&self.TpImunidade));
        fields.insert("ExigSusp".to_owned(), crate::XmlValue::write_value(&self.ExigSusp));
        fields.insert("BM".to_owned(), crate::XmlValue::write_value(&self.BM));
        fields.insert("TpRetISSQN".to_owned(), crate::XmlValue::write_value(&self.TpRetISSQN));
        fields.insert("PAliq".to_owned(), crate::XmlValue::write_value(&self.PAliq));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTribOutrosPISCOFINS {
    pub CST: TSTipoCST,
    pub VBCPISCOFINS: std::option::Option<std::boxed::Box<TSDec15V2>>,
    pub PAliqPIS: std::option::Option<std::boxed::Box<TSDec2V2>>,
    pub PAliqCOFINS: std::option::Option<std::boxed::Box<TSDec2V2>>,
    pub VPIS: std::option::Option<std::boxed::Box<TSDec15V2>>,
    pub VCOFINS: std::option::Option<std::boxed::Box<TSDec15V2>>,
    pub TpRetPISCOFINS: std::option::Option<std::boxed::Box<TSTipoRetPISCOFINS>>,
}
impl crate::XmlValue for TCTribOutrosPISCOFINS {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            CST: crate::XmlValue::read_value(&_value["CST"])?,
            VBCPISCOFINS: crate::XmlValue::read_value(&_value["VBCPISCOFINS"])?,
            PAliqPIS: crate::XmlValue::read_value(&_value["PAliqPIS"])?,
            PAliqCOFINS: crate::XmlValue::read_value(&_value["PAliqCOFINS"])?,
            VPIS: crate::XmlValue::read_value(&_value["VPIS"])?,
            VCOFINS: crate::XmlValue::read_value(&_value["VCOFINS"])?,
            TpRetPISCOFINS: crate::XmlValue::read_value(&_value["TpRetPISCOFINS"])?,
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
        fields.insert("TpRetPISCOFINS".to_owned(), crate::XmlValue::write_value(&self.TpRetPISCOFINS));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTribTotal {
    pub VTotTrib: std::option::Option<std::boxed::Box<TCTribTotalMonet>>,
    pub PTotTrib: std::option::Option<std::boxed::Box<TCTribTotalPercent>>,
    pub IndTotTrib: std::option::Option<std::boxed::Box<TSTipoIndTotTrib>>,
    pub PTotTribSN: std::option::Option<std::boxed::Box<TSDec2V2>>,
}
impl crate::XmlValue for TCTribTotal {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VTotTrib: crate::XmlValue::read_value(&_value["VTotTrib"])?,
            PTotTrib: crate::XmlValue::read_value(&_value["PTotTrib"])?,
            IndTotTrib: crate::XmlValue::read_value(&_value["IndTotTrib"])?,
            PTotTribSN: crate::XmlValue::read_value(&_value["PTotTribSN"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VTotTrib".to_owned(), crate::XmlValue::write_value(&self.VTotTrib));
        fields.insert("PTotTrib".to_owned(), crate::XmlValue::write_value(&self.PTotTrib));
        fields.insert("IndTotTrib".to_owned(), crate::XmlValue::write_value(&self.IndTotTrib));
        fields.insert("PTotTribSN".to_owned(), crate::XmlValue::write_value(&self.PTotTribSN));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTribTotalMonet {
    pub VTotTribFed: TSDec15V2,
    pub VTotTribEst: TSDec15V2,
    pub VTotTribMun: TSDec15V2,
}
impl crate::XmlValue for TCTribTotalMonet {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VTotTribFed: crate::XmlValue::read_value(&_value["VTotTribFed"])?,
            VTotTribEst: crate::XmlValue::read_value(&_value["VTotTribEst"])?,
            VTotTribMun: crate::XmlValue::read_value(&_value["VTotTribMun"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VTotTribFed".to_owned(), crate::XmlValue::write_value(&self.VTotTribFed));
        fields.insert("VTotTribEst".to_owned(), crate::XmlValue::write_value(&self.VTotTribEst));
        fields.insert("VTotTribMun".to_owned(), crate::XmlValue::write_value(&self.VTotTribMun));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCTribTotalPercent {
    pub PTotTribFed: TSDec3V2,
    pub PTotTribEst: TSDec3V2,
    pub PTotTribMun: TSDec3V2,
}
impl crate::XmlValue for TCTribTotalPercent {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            PTotTribFed: crate::XmlValue::read_value(&_value["PTotTribFed"])?,
            PTotTribEst: crate::XmlValue::read_value(&_value["PTotTribEst"])?,
            PTotTribMun: crate::XmlValue::read_value(&_value["PTotTribMun"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("PTotTribFed".to_owned(), crate::XmlValue::write_value(&self.PTotTribFed));
        fields.insert("PTotTribEst".to_owned(), crate::XmlValue::write_value(&self.PTotTribEst));
        fields.insert("PTotTribMun".to_owned(), crate::XmlValue::write_value(&self.PTotTribMun));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCVDescCondIncond {
    pub VDescIncond: std::option::Option<std::boxed::Box<TSDec15V2>>,
    pub VDescCond: std::option::Option<std::boxed::Box<TSDec15V2>>,
}
impl crate::XmlValue for TCVDescCondIncond {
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
pub struct TCVServPrest {
    pub VReceb: std::option::Option<std::boxed::Box<TSDec15V2>>,
    pub VServ: TSDec15V2,
}
impl crate::XmlValue for TCVServPrest {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VReceb: crate::XmlValue::read_value(&_value["VReceb"])?,
            VServ: crate::XmlValue::read_value(&_value["VServ"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VReceb".to_owned(), crate::XmlValue::write_value(&self.VReceb));
        fields.insert("VServ".to_owned(), crate::XmlValue::write_value(&self.VServ));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TCValoresNFSe {
    pub VCalcDR: std::option::Option<std::boxed::Box<TSDec15V2>>,
    pub TpBM: std::option::Option<std::boxed::Box<TBMISSQN>>,
    pub VCalcBM: std::option::Option<std::boxed::Box<TSDec15V2>>,
    pub VBC: std::option::Option<std::boxed::Box<TSDec15V2>>,
    pub PAliqAplic: std::option::Option<std::boxed::Box<TSDec1V2>>,
    pub VISSQN: std::option::Option<std::boxed::Box<TSDec15V2>>,
    pub VTotalRet: std::option::Option<std::boxed::Box<TSDec15V2>>,
    pub VLiq: TSDec15V2,
}
impl crate::XmlValue for TCValoresNFSe {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            VCalcDR: crate::XmlValue::read_value(&_value["VCalcDR"])?,
            TpBM: crate::XmlValue::read_value(&_value["TpBM"])?,
            VCalcBM: crate::XmlValue::read_value(&_value["VCalcBM"])?,
            VBC: crate::XmlValue::read_value(&_value["VBC"])?,
            PAliqAplic: crate::XmlValue::read_value(&_value["PAliqAplic"])?,
            VISSQN: crate::XmlValue::read_value(&_value["VISSQN"])?,
            VTotalRet: crate::XmlValue::read_value(&_value["VTotalRet"])?,
            VLiq: crate::XmlValue::read_value(&_value["VLiq"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("VCalcDR".to_owned(), crate::XmlValue::write_value(&self.VCalcDR));
        fields.insert("TpBM".to_owned(), crate::XmlValue::write_value(&self.TpBM));
        fields.insert("VCalcBM".to_owned(), crate::XmlValue::write_value(&self.VCalcBM));
        fields.insert("VBC".to_owned(), crate::XmlValue::write_value(&self.VBC));
        fields.insert("PAliqAplic".to_owned(), crate::XmlValue::write_value(&self.PAliqAplic));
        fields.insert("VISSQN".to_owned(), crate::XmlValue::write_value(&self.VISSQN));
        fields.insert("VTotalRet".to_owned(), crate::XmlValue::write_value(&self.VTotalRet));
        fields.insert("VLiq".to_owned(), crate::XmlValue::write_value(&self.VLiq));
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
pub struct TE101103 {
    pub XDesc: std::string::String,
    pub CMotivo: TSCodJustAnaliseFiscalCanc,
    pub XMotivo: TSMotivo,
}
impl crate::XmlValue for TE101103 {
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
    pub ChSubstituta: TSChaveNFSe,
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
pub struct TE105104 {
    pub XDesc: std::string::String,
    pub CPFAgTrib: TSCPF,
    pub NProcAdm: std::option::Option<std::boxed::Box<TSNumProcAdmAnaliseFiscalCanc>>,
    pub CMotivo: TSCodJustAnaliseFiscalCancDef,
    pub XMotivo: TSMotivo,
}
impl crate::XmlValue for TE105104 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XDesc: crate::XmlValue::read_value(&_value["XDesc"])?,
            CPFAgTrib: crate::XmlValue::read_value(&_value["CPFAgTrib"])?,
            NProcAdm: crate::XmlValue::read_value(&_value["NProcAdm"])?,
            CMotivo: crate::XmlValue::read_value(&_value["CMotivo"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XDesc".to_owned(), crate::XmlValue::write_value(&self.XDesc));
        fields.insert("CPFAgTrib".to_owned(), crate::XmlValue::write_value(&self.CPFAgTrib));
        fields.insert("NProcAdm".to_owned(), crate::XmlValue::write_value(&self.NProcAdm));
        fields.insert("CMotivo".to_owned(), crate::XmlValue::write_value(&self.CMotivo));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TE105105 {
    pub XDesc: std::string::String,
    pub CPFAgTrib: TSCPF,
    pub NProcAdm: std::option::Option<std::boxed::Box<TSNumProcAdmAnaliseFiscalCanc>>,
    pub CMotivo: TSCodJustAnaliseFiscalCancIndef,
    pub XMotivo: TSMotivo,
}
impl crate::XmlValue for TE105105 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XDesc: crate::XmlValue::read_value(&_value["XDesc"])?,
            CPFAgTrib: crate::XmlValue::read_value(&_value["CPFAgTrib"])?,
            NProcAdm: crate::XmlValue::read_value(&_value["NProcAdm"])?,
            CMotivo: crate::XmlValue::read_value(&_value["CMotivo"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XDesc".to_owned(), crate::XmlValue::write_value(&self.XDesc));
        fields.insert("CPFAgTrib".to_owned(), crate::XmlValue::write_value(&self.CPFAgTrib));
        fields.insert("NProcAdm".to_owned(), crate::XmlValue::write_value(&self.NProcAdm));
        fields.insert("CMotivo".to_owned(), crate::XmlValue::write_value(&self.CMotivo));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TE202201 {
    pub XDesc: std::string::String,
}
impl crate::XmlValue for TE202201 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XDesc: crate::XmlValue::read_value(&_value["XDesc"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XDesc".to_owned(), crate::XmlValue::write_value(&self.XDesc));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TE202205 {
    pub XDesc: std::string::String,
    pub CMotivo: TSCodMotivoRejeicao,
    pub XMotivo: std::option::Option<std::boxed::Box<TSMotivo>>,
}
impl crate::XmlValue for TE202205 {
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
pub struct TE203202 {
    pub XDesc: std::string::String,
}
impl crate::XmlValue for TE203202 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XDesc: crate::XmlValue::read_value(&_value["XDesc"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XDesc".to_owned(), crate::XmlValue::write_value(&self.XDesc));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TE203206 {
    pub XDesc: std::string::String,
    pub CMotivo: TSCodMotivoRejeicao,
    pub XMotivo: std::option::Option<std::boxed::Box<TSMotivo>>,
}
impl crate::XmlValue for TE203206 {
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
pub struct TE204203 {
    pub XDesc: std::string::String,
}
impl crate::XmlValue for TE204203 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XDesc: crate::XmlValue::read_value(&_value["XDesc"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XDesc".to_owned(), crate::XmlValue::write_value(&self.XDesc));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TE204207 {
    pub XDesc: std::string::String,
    pub CMotivo: TSCodMotivoRejeicao,
    pub XMotivo: std::option::Option<std::boxed::Box<TSMotivo>>,
}
impl crate::XmlValue for TE204207 {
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
pub struct TE205204 {
    pub XDesc: std::string::String,
}
impl crate::XmlValue for TE205204 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XDesc: crate::XmlValue::read_value(&_value["XDesc"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XDesc".to_owned(), crate::XmlValue::write_value(&self.XDesc));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TE205208 {
    pub XDesc: std::string::String,
    pub CPFAgTrib: TSCPF,
    pub IDEvManifRej: TSIDNumEvento,
    pub XMotivo: TSMotivo,
}
impl crate::XmlValue for TE205208 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XDesc: crate::XmlValue::read_value(&_value["XDesc"])?,
            CPFAgTrib: crate::XmlValue::read_value(&_value["CPFAgTrib"])?,
            IDEvManifRej: crate::XmlValue::read_value(&_value["IDEvManifRej"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XDesc".to_owned(), crate::XmlValue::write_value(&self.XDesc));
        fields.insert("CPFAgTrib".to_owned(), crate::XmlValue::write_value(&self.CPFAgTrib));
        fields.insert("IDEvManifRej".to_owned(), crate::XmlValue::write_value(&self.IDEvManifRej));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TE305101 {
    pub XDesc: std::string::String,
    pub CPFAgTrib: TSCPF,
    pub NProcAdm: TSNumProcAdmAnaliseFiscalCanc,
    pub XProcAdm: TSMotivo,
}
impl crate::XmlValue for TE305101 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XDesc: crate::XmlValue::read_value(&_value["XDesc"])?,
            CPFAgTrib: crate::XmlValue::read_value(&_value["CPFAgTrib"])?,
            NProcAdm: crate::XmlValue::read_value(&_value["NProcAdm"])?,
            XProcAdm: crate::XmlValue::read_value(&_value["XProcAdm"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XDesc".to_owned(), crate::XmlValue::write_value(&self.XDesc));
        fields.insert("CPFAgTrib".to_owned(), crate::XmlValue::write_value(&self.CPFAgTrib));
        fields.insert("NProcAdm".to_owned(), crate::XmlValue::write_value(&self.NProcAdm));
        fields.insert("XProcAdm".to_owned(), crate::XmlValue::write_value(&self.XProcAdm));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TE305102 {
    pub XDesc: std::string::String,
    pub CPFAgTrib: TSCPF,
    pub CodEvento: TSCodigoEventoNFSe,
    pub XMotivo: TSMotivo,
}
impl crate::XmlValue for TE305102 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XDesc: crate::XmlValue::read_value(&_value["XDesc"])?,
            CPFAgTrib: crate::XmlValue::read_value(&_value["CPFAgTrib"])?,
            CodEvento: crate::XmlValue::read_value(&_value["CodEvento"])?,
            XMotivo: crate::XmlValue::read_value(&_value["XMotivo"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XDesc".to_owned(), crate::XmlValue::write_value(&self.XDesc));
        fields.insert("CPFAgTrib".to_owned(), crate::XmlValue::write_value(&self.CPFAgTrib));
        fields.insert("CodEvento".to_owned(), crate::XmlValue::write_value(&self.CodEvento));
        fields.insert("XMotivo".to_owned(), crate::XmlValue::write_value(&self.XMotivo));
        serde_json::Value::Object(fields)
    }
}
#[derive(Debug, Clone, Default)]
pub struct TE305103 {
    pub XDesc: std::string::String,
    pub CPFAgTrib: TSCPF,
    pub IDBloqOfic: TSIDNumEvento,
}
impl crate::XmlValue for TE305103 {
    fn read_value(_value: &serde_json::Value) -> std::io::Result<Self> {
        Ok(Self {
            XDesc: crate::XmlValue::read_value(&_value["XDesc"])?,
            CPFAgTrib: crate::XmlValue::read_value(&_value["CPFAgTrib"])?,
            IDBloqOfic: crate::XmlValue::read_value(&_value["IDBloqOfic"])?,
        })
    }
    fn write_value(&self) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        fields.insert("XDesc".to_owned(), crate::XmlValue::write_value(&self.XDesc));
        fields.insert("CPFAgTrib".to_owned(), crate::XmlValue::write_value(&self.CPFAgTrib));
        fields.insert("IDBloqOfic".to_owned(), crate::XmlValue::write_value(&self.IDBloqOfic));
        serde_json::Value::Object(fields)
    }
}
pub type TSAmbGeradorEvt = std::string::String;
pub type TSAmbGeradorNFSe = std::string::String;
pub type TSBairro = std::string::String;
pub type TSCAEPF = std::string::String;
pub type TSCEP = std::string::String;
pub type TSCNPJ = std::string::String;
pub type TSCPF = std::string::String;
pub type TSCategVeic = std::string::String;
pub type TSCategoriaServico = std::string::String;
pub type TSChaveNFSe = std::string::String;
pub type TSChaveNFe = std::string::String;
pub type TSCidade = std::string::String;
pub type TSCodAcessoPed = std::string::String;
pub type TSCodAutorManifestacao = std::string::String;
pub type TSCodCIB = std::string::String;
pub type TSCodContrato = std::string::String;
pub type TSCodJustAnaliseFiscalCanc = std::string::String;
pub type TSCodJustAnaliseFiscalCancDef = std::string::String;
pub type TSCodJustAnaliseFiscalCancIndef = std::string::String;
pub type TSCodJustCanc = std::string::String;
pub type TSCodJustSubst = std::string::String;
pub type TSCodMoeda = std::string::String;
pub type TSCodMotivoRejeicao = std::string::String;
pub type TSCodMunIBGE = std::string::String;
pub type TSCodNBS = std::string::String;
pub type TSCodNaoNIF = std::string::String;
pub type TSCodObra = std::string::String;
pub type TSCodPaisISO = std::string::String;
pub type TSCodTribNac = std::string::String;
pub type TSCodVerificacao = std::string::String;
pub type TSCodigoEndPostal = std::string::String;
pub type TSCodigoEventoNFSe = std::string::String;
pub type TSCodigoInternoContribuinte = std::string::String;
pub type TSComplementoEndereco = std::string::String;
pub type TSDRT = std::string::String;
pub type TSData = std::string::String;
pub type TSDateTimeUTC = std::string::String;
pub type TSDec15V2 = std::string::String;
pub type TSDec1V2 = std::string::String;
pub type TSDec2V2 = std::string::String;
pub type TSDec3V2 = std::string::String;
pub type TSDesc1000 = std::string::String;
pub type TSDesc150 = std::string::String;
pub type TSDesc2000 = std::string::String;
pub type TSDesc255 = std::string::String;
pub type TSDesc40 = std::string::String;
pub type TSDesc500 = std::string::String;
pub type TSDesc600 = std::string::String;
pub type TSDescInfCompl = std::string::String;
pub type TSDescOutDedRed = std::string::String;
pub type TSEmail = std::string::String;
pub type TSEmitenteDPS = std::string::String;
pub type TSEnderCompletoExt = std::string::String;
pub type TSEnvMDIC = std::string::String;
pub type TSEstadoProvRegiao = std::string::String;
pub type TSExtensaoTotal = std::string::String;
pub type TSIDDPS = std::string::String;
pub type TSIDEvento = std::string::String;
pub type TSIDNFSe = std::string::String;
pub type TSIDNumEvento = std::string::String;
pub type TSIDPedRegEvt = std::string::String;
pub type TSIdeDedRed = std::string::String;
pub type TSIdeEvento = std::string::String;
pub type TSInscImobFisc = std::string::String;
pub type TSInscMun = std::string::String;
pub type TSLogradouro = std::string::String;
pub type TSMecAFComExPrest = std::string::String;
pub type TSMecAFComExToma = std::string::String;
pub type TSModoPrestacao = std::string::String;
pub type TSMotivo = std::string::String;
pub type TSMotivoEmisTI = std::string::String;
pub type TSMotivoSituacaoCadastroContribuinte = std::string::String;
pub type TSMovTempBens = std::string::String;
pub type TSNDFSe = std::string::String;
pub type TSNIF = std::string::String;
pub type TSNNFSe = std::string::String;
pub type TSNomeFantasia = std::string::String;
pub type TSNomeRazaoSocial = std::string::String;
pub type TSNum14Dig = std::string::String;
pub type TSNum15Dig = std::string::String;
pub type TSNum3Dig = std::string::String;
pub type TSNum7Dig = std::string::String;
pub type TSNumBeneficioMunicipal = std::string::String;
pub type TSNumDFe = std::string::String;
pub type TSNumDPS = std::string::String;
pub type TSNumDocImport = std::string::String;
pub type TSNumEixos = std::string::String;
pub type TSNumProcAdmAnaliseFiscalCanc = std::string::String;
pub type TSNumProcExigSuspensa = std::string::String;
pub type TSNumProcesso = std::string::String;
pub type TSNumRegExport = std::string::String;
pub type TSNumeroEndereco = std::string::String;
pub type TSNumeroPostes = std::string::String;
pub type TSOpConsumServ = std::string::String;
pub type TSOpExigSuspensa = std::string::String;
pub type TSOpSNLimUltrap = std::string::String;
pub type TSOpSimpNac = std::string::String;
pub type TSPlaca = std::string::String;
pub type TSProcEmissao = std::string::String;
pub type TSRTCChaveDFe = std::string::String;
pub type TSRTCCodClassTrib = std::string::String;
pub type TSRTCCodCredPres = std::string::String;
pub type TSRTCCodIndOp = std::string::String;
pub type TSRTCCodSitTrib = std::string::String;
pub type TSRTCFinNFSe = std::string::String;
pub type TSRTCIndDest = std::string::String;
pub type TSRTCIndFinal = std::string::String;
pub type TSRTCTipoChaveDFe = std::string::String;
pub type TSRTCTpEnteGov = std::string::String;
pub type TSRTCTpOper = std::string::String;
pub type TSRTCTpReeRepRes = std::string::String;
pub type TSRegEspTrib = std::string::String;
pub type TSRegimeApuracaoSimpNac = std::string::String;
pub type TSRodagem = std::string::String;
pub type TSSentido = std::string::String;
pub type TSSerieDPS = std::string::String;
pub type TSSerieNFNFS = std::string::String;
pub type TSSituacaoCadastroContribuinte = std::string::String;
pub type TSSituacaoEmissaoNFSe = std::string::String;
pub type TSString = std::string::String;
pub type TSStringComQuebraDeLinha = std::string::String;
pub type TSTelefone = std::string::String;
pub type TSTipoAmbiente = std::string::String;
pub type TSTipoCST = std::string::String;
pub type TSTipoEmissao = std::string::String;
pub type TSTipoImunidadeISSQN = std::string::String;
pub type TSTipoIndTotTrib = std::string::String;
pub type TSTipoRetISSQN = std::string::String;
pub type TSTipoRetPISCOFINS = std::string::String;
pub type TSTribISSQN = std::string::String;
pub type TSUF = std::string::String;
pub type TSVerAplic = std::string::String;
pub type TSVincPrest = std::string::String;
pub type TStat = std::string::String;
pub type TVerNFSe = std::string::String;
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
pub type Date = std::string::String;
pub type Integer = std::string::String;
pub type String = std::string::String;
#[derive(Debug, Clone, Default)]
pub struct PedRegEvento {
    pub XMLName: std::string::String,
    pub Content: TCPedRegEvt,
}
impl crate::XmlValue for PedRegEvento {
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
pub const XML_LAYOUTS_JSON: &str = r##"{"CanonicalizationMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","string",false],["Content","","CanonicalizationMethodType",false]],"CanonicalizationMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"DSAKeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# DSAKeyValue","string",false],["Content","","DSAKeyValueType",false]],"DSAKeyValueType":[["P","http://www.w3.org/2000/09/xmldsig# P,omitempty","CryptoBinary",false],["Q","http://www.w3.org/2000/09/xmldsig# Q,omitempty","CryptoBinary",false],["G","http://www.w3.org/2000/09/xmldsig# G,omitempty","CryptoBinary",false],["Y","http://www.w3.org/2000/09/xmldsig# Y","CryptoBinary",false],["J","http://www.w3.org/2000/09/xmldsig# J,omitempty","CryptoBinary",false],["Seed","http://www.w3.org/2000/09/xmldsig# Seed,omitempty","CryptoBinary",false],["PgenCounter","http://www.w3.org/2000/09/xmldsig# PgenCounter,omitempty","CryptoBinary",false]],"DigestMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# DigestMethod","string",false],["Content","","DigestMethodType",false]],"DigestMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"DigestValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# DigestValue","string",false],["Value",",chardata","DigestValueType",false]],"KeyInfo":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyInfo","string",false],["Content","","KeyInfoType",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"KeyName":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyName","string",false],["Value",",chardata","String",false]],"KeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyValue","string",false],["Content","","KeyValueType",false]],"KeyValueType":[["InnerXML",",innerxml","string",false]],"Manifest":[["XMLName","http://www.w3.org/2000/09/xmldsig# Manifest","string",false],["Content","","ManifestType",false]],"ManifestType":[["ID","Id,attr,omitempty","ID",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference,omitempty","ReferenceType",true]],"MgmtData":[["XMLName","http://www.w3.org/2000/09/xmldsig# MgmtData","string",false],["Value",",chardata","String",false]],"Object":[["XMLName","http://www.w3.org/2000/09/xmldsig# Object","string",false],["Content","","ObjectType",false]],"ObjectType":[["ID","Id,attr,omitempty","ID",false],["MimeType","MimeType,attr,omitempty","String",false],["Encoding","Encoding,attr,omitempty","AnyURI",false],["InnerXML",",innerxml","string",false]],"PGPData":[["XMLName","http://www.w3.org/2000/09/xmldsig# PGPData","string",false],["Content","","PGPDataType",false]],"PGPDataType":[["InnerXML",",innerxml","string",false]],"PedRegEvento":[["XMLName","http://www.sped.fazenda.gov.br/nfse pedRegEvento","string",false],["Content","","TCPedRegEvt",false]],"RSAKeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# RSAKeyValue","string",false],["Content","","RSAKeyValueType",false]],"RSAKeyValueType":[["Modulus","http://www.w3.org/2000/09/xmldsig# Modulus","CryptoBinary",false],["Exponent","http://www.w3.org/2000/09/xmldsig# Exponent","CryptoBinary",false]],"Reference":[["XMLName","http://www.w3.org/2000/09/xmldsig# Reference","string",false],["Content","","ReferenceType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr,omitempty","AnyURI",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms,omitempty","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","DigestMethodType",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"RetrievalMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# RetrievalMethod","string",false],["Content","","RetrievalMethodType",false]],"RetrievalMethodType":[["URI","URI,attr,omitempty","AnyURI",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms,omitempty","TransformsType",false]],"SPKIData":[["XMLName","http://www.w3.org/2000/09/xmldsig# SPKIData","string",false],["Content","","SPKIDataType",false]],"SPKIDataType":[["InnerXML",",innerxml","string",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureMethod","string",false],["Content","","SignatureMethodType",false]],"SignatureMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"SignatureProperties":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureProperties","string",false],["Content","","SignaturePropertiesType",false]],"SignaturePropertiesType":[["ID","Id,attr,omitempty","ID",false],["SignatureProperty","http://www.w3.org/2000/09/xmldsig# SignatureProperty,omitempty","SignaturePropertyType",true]],"SignatureProperty":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureProperty","string",false],["Content","","SignaturePropertyType",false]],"SignaturePropertyType":[["Target","Target,attr","AnyURI",false],["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo,omitempty","KeyInfoType",false],["Object","http://www.w3.org/2000/09/xmldsig# Object,omitempty","ObjectType",true]],"SignatureValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureValue","string",false],["Content","","SignatureValueType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfo":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignedInfo","string",false],["Content","","SignedInfoType",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","CanonicalizationMethodType",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignatureMethodType",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference,omitempty","ReferenceType",true]],"TCAtvEvento":[["XNome","http://www.sped.fazenda.gov.br/nfse xNome","TSDesc255",false],["DtIni","http://www.sped.fazenda.gov.br/nfse dtIni","TSData",false],["DtFim","http://www.sped.fazenda.gov.br/nfse dtFim","TSData",false],["IDAtvEvt","http://www.sped.fazenda.gov.br/nfse idAtvEvt,omitempty","TSIdeEvento",false],["End","http://www.sped.fazenda.gov.br/nfse end,omitempty","TCEnderecoSimples",false]],"TCBeneficioMunicipal":[["NBM","http://www.sped.fazenda.gov.br/nfse nBM","TSNumBeneficioMunicipal",false],["VRedBCBM","http://www.sped.fazenda.gov.br/nfse vRedBCBM,omitempty","TSDec15V2",false],["PRedBCBM","http://www.sped.fazenda.gov.br/nfse pRedBCBM,omitempty","TSDec3V2",false]],"TCCServ":[["CTribNac","http://www.sped.fazenda.gov.br/nfse cTribNac","TSCodTribNac",false],["CTribMun","http://www.sped.fazenda.gov.br/nfse cTribMun,omitempty","TCCodTribMun",false],["XDescServ","http://www.sped.fazenda.gov.br/nfse xDescServ","TSDesc2000",false],["CNBS","http://www.sped.fazenda.gov.br/nfse cNBS,omitempty","TSCodNBS",false],["CIntContrib","http://www.sped.fazenda.gov.br/nfse cIntContrib,omitempty","TSCodigoInternoContribuinte",false]],"TCComExterior":[["MdPrestacao","http://www.sped.fazenda.gov.br/nfse mdPrestacao","TSModoPrestacao",false],["VincPrest","http://www.sped.fazenda.gov.br/nfse vincPrest","TSVincPrest",false],["TpMoeda","http://www.sped.fazenda.gov.br/nfse tpMoeda","TSCodMoeda",false],["VServMoeda","http://www.sped.fazenda.gov.br/nfse vServMoeda","TSDec15V2",false],["MecAFComexP","http://www.sped.fazenda.gov.br/nfse mecAFComexP","TSMecAFComExPrest",false],["MecAFComexT","http://www.sped.fazenda.gov.br/nfse mecAFComexT","TSMecAFComExToma",false],["MovTempBens","http://www.sped.fazenda.gov.br/nfse movTempBens","TSMovTempBens",false],["NDI","http://www.sped.fazenda.gov.br/nfse nDI,omitempty","TSNumDocImport",false],["NRE","http://www.sped.fazenda.gov.br/nfse nRE,omitempty","TSNumRegExport",false],["Mdic","http://www.sped.fazenda.gov.br/nfse mdic","TSEnvMDIC",false]],"TCDPS":[["Versao","versao,attr","TVerNFSe",false],["InfDPS","http://www.sped.fazenda.gov.br/nfse infDPS","TCInfDPS",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TCDocDedRed":[["ChNFSe","http://www.sped.fazenda.gov.br/nfse chNFSe,omitempty","TSChaveNFSe",false],["ChNFe","http://www.sped.fazenda.gov.br/nfse chNFe,omitempty","TSChaveNFe",false],["NFSeMun","http://www.sped.fazenda.gov.br/nfse NFSeMun,omitempty","TCDocOutNFSe",false],["NFNFS","http://www.sped.fazenda.gov.br/nfse NFNFS,omitempty","TCDocNFNFS",false],["NDocFisc","http://www.sped.fazenda.gov.br/nfse nDocFisc,omitempty","TSDesc255",false],["NDoc","http://www.sped.fazenda.gov.br/nfse nDoc,omitempty","TSDesc255",false],["TpDedRed","http://www.sped.fazenda.gov.br/nfse tpDedRed","TSIdeDedRed",false],["XDescOutDed","http://www.sped.fazenda.gov.br/nfse xDescOutDed,omitempty","TSDescOutDedRed",false],["DtEmiDoc","http://www.sped.fazenda.gov.br/nfse dtEmiDoc","Date",false],["VDedutivelRedutivel","http://www.sped.fazenda.gov.br/nfse vDedutivelRedutivel","TSDec15V2",false],["VDeducaoReducao","http://www.sped.fazenda.gov.br/nfse vDeducaoReducao","TSDec15V2",false],["Fornec","http://www.sped.fazenda.gov.br/nfse fornec,omitempty","TCInfoPessoa",false]],"TCDocNFNFS":[["NNFS","http://www.sped.fazenda.gov.br/nfse nNFS","TSNum7Dig",false],["ModNFS","http://www.sped.fazenda.gov.br/nfse modNFS","TSNum15Dig",false],["SerieNFS","http://www.sped.fazenda.gov.br/nfse serieNFS","TSSerieNFNFS",false]],"TCDocOutNFSe":[["CMunNFSeMun","http://www.sped.fazenda.gov.br/nfse cMunNFSeMun","TSCodMunIBGE",false],["NNFSeMun","http://www.sped.fazenda.gov.br/nfse nNFSeMun","TSNum15Dig",false],["CVerifNFSeMun","http://www.sped.fazenda.gov.br/nfse cVerifNFSeMun","TSCodVerificacao",false]],"TCEmitente":[["CNPJ","http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty","TSCNPJ",false],["CPF","http://www.sped.fazenda.gov.br/nfse CPF,omitempty","TSCPF",false],["IM","http://www.sped.fazenda.gov.br/nfse IM,omitempty","TSInscMun",false],["XNome","http://www.sped.fazenda.gov.br/nfse xNome","TSNomeRazaoSocial",false],["XFant","http://www.sped.fazenda.gov.br/nfse xFant,omitempty","TSNomeFantasia",false],["EnderNac","http://www.sped.fazenda.gov.br/nfse enderNac","TCEnderecoEmitente",false],["Fone","http://www.sped.fazenda.gov.br/nfse fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfse email,omitempty","TSEmail",false]],"TCEnderExt":[["CPais","http://www.sped.fazenda.gov.br/nfse cPais","TSCodPaisISO",false],["CEndPost","http://www.sped.fazenda.gov.br/nfse cEndPost","TSCodigoEndPostal",false],["XCidade","http://www.sped.fazenda.gov.br/nfse xCidade","TSCidade",false],["XEstProvReg","http://www.sped.fazenda.gov.br/nfse xEstProvReg","TSEstadoProvRegiao",false]],"TCEnderExtSimples":[["CEndPost","http://www.sped.fazenda.gov.br/nfse cEndPost","TSCodigoEndPostal",false],["XCidade","http://www.sped.fazenda.gov.br/nfse xCidade","TSCidade",false],["XEstProvReg","http://www.sped.fazenda.gov.br/nfse xEstProvReg","TSEstadoProvRegiao",false]],"TCEnderNac":[["CMun","http://www.sped.fazenda.gov.br/nfse cMun","TSCodMunIBGE",false],["CEP","http://www.sped.fazenda.gov.br/nfse CEP","TSCEP",false]],"TCEnderObraEvento":[["CEP","http://www.sped.fazenda.gov.br/nfse CEP,omitempty","TSCEP",false],["EndExt","http://www.sped.fazenda.gov.br/nfse endExt,omitempty","TCEnderExtSimples",false],["XLgr","http://www.sped.fazenda.gov.br/nfse xLgr","TSLogradouro",false],["Nro","http://www.sped.fazenda.gov.br/nfse nro","TSNumeroEndereco",false],["XCpl","http://www.sped.fazenda.gov.br/nfse xCpl,omitempty","TSComplementoEndereco",false],["XBairro","http://www.sped.fazenda.gov.br/nfse xBairro","TSBairro",false]],"TCEndereco":[["EndNac","http://www.sped.fazenda.gov.br/nfse endNac,omitempty","TCEnderNac",false],["EndExt","http://www.sped.fazenda.gov.br/nfse endExt,omitempty","TCEnderExt",false],["XLgr","http://www.sped.fazenda.gov.br/nfse xLgr","TSLogradouro",false],["Nro","http://www.sped.fazenda.gov.br/nfse nro","TSNumeroEndereco",false],["XCpl","http://www.sped.fazenda.gov.br/nfse xCpl,omitempty","TSComplementoEndereco",false],["XBairro","http://www.sped.fazenda.gov.br/nfse xBairro","TSBairro",false]],"TCEnderecoEmitente":[["XLgr","http://www.sped.fazenda.gov.br/nfse xLgr","TSLogradouro",false],["Nro","http://www.sped.fazenda.gov.br/nfse nro","TSNumeroEndereco",false],["XCpl","http://www.sped.fazenda.gov.br/nfse xCpl,omitempty","TSComplementoEndereco",false],["XBairro","http://www.sped.fazenda.gov.br/nfse xBairro","TSBairro",false],["CMun","http://www.sped.fazenda.gov.br/nfse cMun","TSCodMunIBGE",false],["UF","http://www.sped.fazenda.gov.br/nfse UF","TSUF",false],["CEP","http://www.sped.fazenda.gov.br/nfse CEP","TSCEP",false]],"TCEnderecoSimples":[["CEP","http://www.sped.fazenda.gov.br/nfse CEP,omitempty","TSCEP",false],["EndExt","http://www.sped.fazenda.gov.br/nfse endExt,omitempty","TCEnderExtSimples",false],["XLgr","http://www.sped.fazenda.gov.br/nfse xLgr","TSLogradouro",false],["Nro","http://www.sped.fazenda.gov.br/nfse nro","TSNumeroEndereco",false],["XCpl","http://www.sped.fazenda.gov.br/nfse xCpl,omitempty","TSComplementoEndereco",false],["XBairro","http://www.sped.fazenda.gov.br/nfse xBairro","TSBairro",false]],"TCEvento":[["Versao","versao,attr","TVerNFSe",false],["InfEvento","http://www.sped.fazenda.gov.br/nfse infEvento","TCInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TCExigSuspensa":[["TpSusp","http://www.sped.fazenda.gov.br/nfse tpSusp","TSOpExigSuspensa",false],["NProcesso","http://www.sped.fazenda.gov.br/nfse nProcesso","TSNumProcExigSuspensa",false]],"TCInfDPS":[["ID","Id,attr","TSIDDPS",false],["TpAmb","http://www.sped.fazenda.gov.br/nfse tpAmb","TSTipoAmbiente",false],["DhEmi","http://www.sped.fazenda.gov.br/nfse dhEmi","TSDateTimeUTC",false],["VerAplic","http://www.sped.fazenda.gov.br/nfse verAplic","TSVerAplic",false],["Serie","http://www.sped.fazenda.gov.br/nfse serie","TSSerieDPS",false],["NDPS","http://www.sped.fazenda.gov.br/nfse nDPS","TSNumDPS",false],["DCompet","http://www.sped.fazenda.gov.br/nfse dCompet","TSData",false],["TpEmit","http://www.sped.fazenda.gov.br/nfse tpEmit","TSEmitenteDPS",false],["CMotivoEmisTI","http://www.sped.fazenda.gov.br/nfse cMotivoEmisTI,omitempty","TSMotivoEmisTI",false],["ChNFSeRej","http://www.sped.fazenda.gov.br/nfse chNFSeRej,omitempty","TSChaveNFSe",false],["CLocEmi","http://www.sped.fazenda.gov.br/nfse cLocEmi","TSCodMunIBGE",false],["Subst","http://www.sped.fazenda.gov.br/nfse subst,omitempty","TCSubstituicao",false],["Prest","http://www.sped.fazenda.gov.br/nfse prest","TCInfoPrestador",false],["Toma","http://www.sped.fazenda.gov.br/nfse toma,omitempty","TCInfoPessoa",false],["Interm","http://www.sped.fazenda.gov.br/nfse interm,omitempty","TCInfoPessoa",false],["Serv","http://www.sped.fazenda.gov.br/nfse serv","TCServ",false],["Valores","http://www.sped.fazenda.gov.br/nfse valores","TCInfoValores",false],["IBSCBS","http://www.sped.fazenda.gov.br/nfse IBSCBS,omitempty","TCRTCInfoIBSCBS",false]],"TCInfEvento":[["ID","Id,attr","TSIDEvento",false],["VerAplic","http://www.sped.fazenda.gov.br/nfse verAplic","TSVerAplic",false],["AmbGer","http://www.sped.fazenda.gov.br/nfse ambGer","TSAmbGeradorEvt",false],["NSeqEvento","http://www.sped.fazenda.gov.br/nfse nSeqEvento","TSNum3Dig",false],["DhProc","http://www.sped.fazenda.gov.br/nfse dhProc","TSDateTimeUTC",false],["NDFSe","http://www.sped.fazenda.gov.br/nfse nDFSe","TSNumDFe",false],["PedRegEvento","http://www.sped.fazenda.gov.br/nfse pedRegEvento","TCPedRegEvt",false]],"TCInfNFSe":[["ID","Id,attr","TSIDNFSe",false],["XLocEmi","http://www.sped.fazenda.gov.br/nfse xLocEmi","TSDesc150",false],["XLocPrestacao","http://www.sped.fazenda.gov.br/nfse xLocPrestacao","TSDesc150",false],["NNFSe","http://www.sped.fazenda.gov.br/nfse nNFSe","TSNNFSe",false],["CLocIncid","http://www.sped.fazenda.gov.br/nfse cLocIncid,omitempty","TSCodMunIBGE",false],["XLocIncid","http://www.sped.fazenda.gov.br/nfse xLocIncid,omitempty","TSDesc150",false],["XTribNac","http://www.sped.fazenda.gov.br/nfse xTribNac","TSDesc600",false],["XTribMun","http://www.sped.fazenda.gov.br/nfse xTribMun,omitempty","TSDesc600",false],["XNBS","http://www.sped.fazenda.gov.br/nfse xNBS,omitempty","TSDesc600",false],["VerAplic","http://www.sped.fazenda.gov.br/nfse verAplic","TSVerAplic",false],["AmbGer","http://www.sped.fazenda.gov.br/nfse ambGer","TSAmbGeradorNFSe",false],["TpEmis","http://www.sped.fazenda.gov.br/nfse tpEmis","TSTipoEmissao",false],["ProcEmi","http://www.sped.fazenda.gov.br/nfse procEmi,omitempty","TSProcEmissao",false],["CStat","http://www.sped.fazenda.gov.br/nfse cStat","TStat",false],["DhProc","http://www.sped.fazenda.gov.br/nfse dhProc","TSDateTimeUTC",false],["NDFSe","http://www.sped.fazenda.gov.br/nfse nDFSe","TSNDFSe",false],["Emit","http://www.sped.fazenda.gov.br/nfse emit","TCEmitente",false],["Valores","http://www.sped.fazenda.gov.br/nfse valores","TCValoresNFSe",false],["XOutInf","http://www.sped.fazenda.gov.br/nfse xOutInf,omitempty","TSDesc2000",false],["IBSCBS","http://www.sped.fazenda.gov.br/nfse IBSCBS,omitempty","TCRTCIBSCBS",false],["DPS","http://www.sped.fazenda.gov.br/nfse DPS","TCDPS",false]],"TCInfPedReg":[["ID","Id,attr","TSIDPedRegEvt",false],["TpAmb","http://www.sped.fazenda.gov.br/nfse tpAmb","TSTipoAmbiente",false],["VerAplic","http://www.sped.fazenda.gov.br/nfse verAplic","TSVerAplic",false],["DhEvento","http://www.sped.fazenda.gov.br/nfse dhEvento","TSDateTimeUTC",false],["CNPJAutor","http://www.sped.fazenda.gov.br/nfse CNPJAutor,omitempty","TSCNPJ",false],["CPFAutor","http://www.sped.fazenda.gov.br/nfse CPFAutor,omitempty","TSCPF",false],["ChNFSe","http://www.sped.fazenda.gov.br/nfse chNFSe","TSChaveNFSe",false],["E101101","http://www.sped.fazenda.gov.br/nfse e101101,omitempty","TE101101",false],["E105102","http://www.sped.fazenda.gov.br/nfse e105102,omitempty","TE105102",false],["E101103","http://www.sped.fazenda.gov.br/nfse e101103,omitempty","TE101103",false],["E105104","http://www.sped.fazenda.gov.br/nfse e105104,omitempty","TE105104",false],["E105105","http://www.sped.fazenda.gov.br/nfse e105105,omitempty","TE105105",false],["E202201","http://www.sped.fazenda.gov.br/nfse e202201,omitempty","TE202201",false],["E203202","http://www.sped.fazenda.gov.br/nfse e203202,omitempty","TE203202",false],["E204203","http://www.sped.fazenda.gov.br/nfse e204203,omitempty","TE204203",false],["E205204","http://www.sped.fazenda.gov.br/nfse e205204,omitempty","TE205204",false],["E202205","http://www.sped.fazenda.gov.br/nfse e202205,omitempty","TE202205",false],["E203206","http://www.sped.fazenda.gov.br/nfse e203206,omitempty","TE203206",false],["E204207","http://www.sped.fazenda.gov.br/nfse e204207,omitempty","TE204207",false],["E205208","http://www.sped.fazenda.gov.br/nfse e205208,omitempty","TE205208",false],["E305101","http://www.sped.fazenda.gov.br/nfse e305101,omitempty","TE305101",false],["E305102","http://www.sped.fazenda.gov.br/nfse e305102,omitempty","TE305102",false],["E305103","http://www.sped.fazenda.gov.br/nfse e305103,omitempty","TE305103",false]],"TCInfoCompl":[["IDDocTec","http://www.sped.fazenda.gov.br/nfse idDocTec,omitempty","TSDRT",false],["DocRef","http://www.sped.fazenda.gov.br/nfse docRef,omitempty","TSDesc255",false],["XPed","http://www.sped.fazenda.gov.br/nfse xPed,omitempty","TSNumeroEndereco",false],["GItemPed","http://www.sped.fazenda.gov.br/nfse gItemPed,omitempty","TCInfoItemPed",false],["XInfComp","http://www.sped.fazenda.gov.br/nfse xInfComp,omitempty","TSDescInfCompl",false]],"TCInfoDedRed":[["PDR","http://www.sped.fazenda.gov.br/nfse pDR,omitempty","TSDec3V2",false],["VDR","http://www.sped.fazenda.gov.br/nfse vDR,omitempty","TSDec15V2",false],["Documentos","http://www.sped.fazenda.gov.br/nfse documentos,omitempty","TCListaDocDedRed",false]],"TCInfoItemPed":[["XItemPed","http://www.sped.fazenda.gov.br/nfse xItemPed,omitempty","TSNumeroEndereco",true]],"TCInfoObra":[["InscImobFisc","http://www.sped.fazenda.gov.br/nfse inscImobFisc,omitempty","TSInscImobFisc",false],["CObra","http://www.sped.fazenda.gov.br/nfse cObra,omitempty","TSCodObra",false],["CCIB","http://www.sped.fazenda.gov.br/nfse cCIB,omitempty","TSCodCIB",false],["End","http://www.sped.fazenda.gov.br/nfse end,omitempty","TCEnderObraEvento",false]],"TCInfoPessoa":[["CNPJ","http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty","TSCNPJ",false],["CPF","http://www.sped.fazenda.gov.br/nfse CPF,omitempty","TSCPF",false],["NIF","http://www.sped.fazenda.gov.br/nfse NIF,omitempty","TSNIF",false],["CNaoNIF","http://www.sped.fazenda.gov.br/nfse cNaoNIF,omitempty","TSCodNaoNIF",false],["CAEPF","http://www.sped.fazenda.gov.br/nfse CAEPF,omitempty","TSCAEPF",false],["IM","http://www.sped.fazenda.gov.br/nfse IM,omitempty","TSInscMun",false],["XNome","http://www.sped.fazenda.gov.br/nfse xNome","TSNomeRazaoSocial",false],["End","http://www.sped.fazenda.gov.br/nfse end,omitempty","TCEndereco",false],["Fone","http://www.sped.fazenda.gov.br/nfse fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfse email,omitempty","TSEmail",false]],"TCInfoPrestador":[["CNPJ","http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty","TSCNPJ",false],["CPF","http://www.sped.fazenda.gov.br/nfse CPF,omitempty","TSCPF",false],["NIF","http://www.sped.fazenda.gov.br/nfse NIF,omitempty","TSNIF",false],["CNaoNIF","http://www.sped.fazenda.gov.br/nfse cNaoNIF,omitempty","TSCodNaoNIF",false],["CAEPF","http://www.sped.fazenda.gov.br/nfse CAEPF,omitempty","TSCAEPF",false],["IM","http://www.sped.fazenda.gov.br/nfse IM,omitempty","TSInscMun",false],["XNome","http://www.sped.fazenda.gov.br/nfse xNome,omitempty","TSNomeRazaoSocial",false],["End","http://www.sped.fazenda.gov.br/nfse end,omitempty","TCEndereco",false],["Fone","http://www.sped.fazenda.gov.br/nfse fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfse email,omitempty","TSEmail",false],["RegTrib","http://www.sped.fazenda.gov.br/nfse regTrib","TCRegTrib",false]],"TCInfoRefNFSe":[["RefNFSe","http://www.sped.fazenda.gov.br/nfse refNFSe,omitempty","TSChaveNFSe",true]],"TCInfoTributacao":[["TribMun","http://www.sped.fazenda.gov.br/nfse tribMun","TCTribMunicipal",false],["TribFed","http://www.sped.fazenda.gov.br/nfse tribFed,omitempty","TCTribFederal",false],["TotTrib","http://www.sped.fazenda.gov.br/nfse totTrib","TCTribTotal",false]],"TCInfoValores":[["VServPrest","http://www.sped.fazenda.gov.br/nfse vServPrest","TCVServPrest",false],["VDescCondIncond","http://www.sped.fazenda.gov.br/nfse vDescCondIncond,omitempty","TCVDescCondIncond",false],["VDedRed","http://www.sped.fazenda.gov.br/nfse vDedRed,omitempty","TCInfoDedRed",false],["Trib","http://www.sped.fazenda.gov.br/nfse trib","TCInfoTributacao",false]],"TCListaDocDedRed":[["DocDedRed","http://www.sped.fazenda.gov.br/nfse docDedRed,omitempty","TCDocDedRed",true]],"TCLocPrest":[["CLocPrestacao","http://www.sped.fazenda.gov.br/nfse cLocPrestacao,omitempty","TSCodMunIBGE",false],["CPaisPrestacao","http://www.sped.fazenda.gov.br/nfse cPaisPrestacao,omitempty","TSCodPaisISO",false]],"TCNFSe":[["Versao","versao,attr","TVerNFSe",false],["InfNFSe","http://www.sped.fazenda.gov.br/nfse infNFSe","TCInfNFSe",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TCPedRegEvt":[["Versao","versao,attr","TVerNFSe",false],["InfPedReg","http://www.sped.fazenda.gov.br/nfse infPedReg","TCInfPedReg",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TCRTCIBSCBS":[["CLocalidadeIncid","http://www.sped.fazenda.gov.br/nfse cLocalidadeIncid","TSCodMunIBGE",false],["XLocalidadeIncid","http://www.sped.fazenda.gov.br/nfse xLocalidadeIncid","TSDesc600",false],["PRedutor","http://www.sped.fazenda.gov.br/nfse pRedutor,omitempty","TSDec2V2",false],["Valores","http://www.sped.fazenda.gov.br/nfse valores","TCRTCValoresIBSCBS",false],["TotCIBS","http://www.sped.fazenda.gov.br/nfse totCIBS","TCRTCTotalCIBS",false]],"TCRTCInfoDest":[["CNPJ","http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty","TSCNPJ",false],["CPF","http://www.sped.fazenda.gov.br/nfse CPF,omitempty","TSCPF",false],["NIF","http://www.sped.fazenda.gov.br/nfse NIF,omitempty","TSNIF",false],["CNaoNIF","http://www.sped.fazenda.gov.br/nfse cNaoNIF,omitempty","TSCodNaoNIF",false],["XNome","http://www.sped.fazenda.gov.br/nfse xNome","TSDesc150",false],["End","http://www.sped.fazenda.gov.br/nfse end,omitempty","TCEndereco",false],["Fone","http://www.sped.fazenda.gov.br/nfse fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfse email,omitempty","TSEmail",false]],"TCRTCInfoIBSCBS":[["FinNFSe","http://www.sped.fazenda.gov.br/nfse finNFSe","TSRTCFinNFSe",false],["IndFinal","http://www.sped.fazenda.gov.br/nfse indFinal,omitempty","TSRTCIndFinal",false],["CIndOp","http://www.sped.fazenda.gov.br/nfse cIndOp","TSRTCCodIndOp",false],["TpOper","http://www.sped.fazenda.gov.br/nfse tpOper,omitempty","TSRTCTpOper",false],["GRefNFSe","http://www.sped.fazenda.gov.br/nfse gRefNFSe,omitempty","TCInfoRefNFSe",false],["TpEnteGov","http://www.sped.fazenda.gov.br/nfse tpEnteGov,omitempty","TSRTCTpEnteGov",false],["IndDest","http://www.sped.fazenda.gov.br/nfse indDest","TSRTCIndDest",false],["Dest","http://www.sped.fazenda.gov.br/nfse dest,omitempty","TCRTCInfoDest",false],["Imovel","http://www.sped.fazenda.gov.br/nfse imovel,omitempty","TCRTCInfoImovel",false],["Valores","http://www.sped.fazenda.gov.br/nfse valores","TCRTCInfoValoresIBSCBS",false]],"TCRTCInfoImovel":[["InscImobFisc","http://www.sped.fazenda.gov.br/nfse inscImobFisc,omitempty","TSInscImobFisc",false],["CCIB","http://www.sped.fazenda.gov.br/nfse cCIB,omitempty","TSCodCIB",false],["End","http://www.sped.fazenda.gov.br/nfse end,omitempty","TCEnderObraEvento",false]],"TCRTCInfoReeRepRes":[["Documentos","http://www.sped.fazenda.gov.br/nfse documentos,omitempty","TCRTCListaDoc",true]],"TCRTCInfoTributosDif":[["PDifUF","http://www.sped.fazenda.gov.br/nfse pDifUF","TSDec3V2",false],["PDifMun","http://www.sped.fazenda.gov.br/nfse pDifMun","TSDec3V2",false],["PDifCBS","http://www.sped.fazenda.gov.br/nfse pDifCBS","TSDec3V2",false]],"TCRTCInfoTributosIBSCBS":[["GIBSCBS","http://www.sped.fazenda.gov.br/nfse gIBSCBS","TCRTCInfoTributosSitClas",false]],"TCRTCInfoTributosSitClas":[["CST","http://www.sped.fazenda.gov.br/nfse CST","TSRTCCodSitTrib",false],["CClassTrib","http://www.sped.fazenda.gov.br/nfse cClassTrib","TSRTCCodClassTrib",false],["CCredPres","http://www.sped.fazenda.gov.br/nfse cCredPres,omitempty","TSRTCCodCredPres",false],["GTribRegular","http://www.sped.fazenda.gov.br/nfse gTribRegular,omitempty","TCRTCInfoTributosTribRegular",false],["GDif","http://www.sped.fazenda.gov.br/nfse gDif,omitempty","TCRTCInfoTributosDif",false]],"TCRTCInfoTributosTribRegular":[["CSTReg","http://www.sped.fazenda.gov.br/nfse CSTReg","TSRTCCodSitTrib",false],["CClassTribReg","http://www.sped.fazenda.gov.br/nfse cClassTribReg","TSRTCCodClassTrib",false]],"TCRTCInfoValoresIBSCBS":[["GReeRepRes","http://www.sped.fazenda.gov.br/nfse gReeRepRes,omitempty","TCRTCInfoReeRepRes",false],["Trib","http://www.sped.fazenda.gov.br/nfse trib","TCRTCInfoTributosIBSCBS",false]],"TCRTCListaDoc":[["DFeNacional","http://www.sped.fazenda.gov.br/nfse dFeNacional,omitempty","TCRTCListaDocDFe",false],["DocFiscalOutro","http://www.sped.fazenda.gov.br/nfse docFiscalOutro,omitempty","TCRTCListaDocFiscalOutro",false],["DocOutro","http://www.sped.fazenda.gov.br/nfse docOutro,omitempty","TCRTCListaDocOutro",false],["Fornec","http://www.sped.fazenda.gov.br/nfse fornec,omitempty","TCRTCListaDocFornec",false],["DtEmiDoc","http://www.sped.fazenda.gov.br/nfse dtEmiDoc","TSData",false],["DtCompDoc","http://www.sped.fazenda.gov.br/nfse dtCompDoc","TSData",false],["TpReeRepRes","http://www.sped.fazenda.gov.br/nfse tpReeRepRes","TSRTCTpReeRepRes",false],["XTpReeRepRes","http://www.sped.fazenda.gov.br/nfse xTpReeRepRes,omitempty","TSDesc150",false],["VlrReeRepRes","http://www.sped.fazenda.gov.br/nfse vlrReeRepRes","TSDec15V2",false]],"TCRTCListaDocDFe":[["TipoChaveDFe","http://www.sped.fazenda.gov.br/nfse tipoChaveDFe","TSRTCTipoChaveDFe",false],["XTipoChaveDFe","http://www.sped.fazenda.gov.br/nfse xTipoChaveDFe,omitempty","TSDesc255",false],["ChaveDFe","http://www.sped.fazenda.gov.br/nfse chaveDFe","TSRTCChaveDFe",false]],"TCRTCListaDocFiscalOutro":[["CMunDocFiscal","http://www.sped.fazenda.gov.br/nfse cMunDocFiscal","TSNum7Dig",false],["NDocFiscal","http://www.sped.fazenda.gov.br/nfse nDocFiscal","TSDesc255",false],["XDocFiscal","http://www.sped.fazenda.gov.br/nfse xDocFiscal","TSDesc255",false]],"TCRTCListaDocFornec":[["CNPJ","http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty","TSCNPJ",false],["CPF","http://www.sped.fazenda.gov.br/nfse CPF,omitempty","TSCPF",false],["NIF","http://www.sped.fazenda.gov.br/nfse NIF,omitempty","TSNIF",false],["CNaoNIF","http://www.sped.fazenda.gov.br/nfse cNaoNIF,omitempty","TSCodNaoNIF",false],["XNome","http://www.sped.fazenda.gov.br/nfse xNome","TSDesc150",false]],"TCRTCListaDocOutro":[["NDoc","http://www.sped.fazenda.gov.br/nfse nDoc","TSDesc255",false],["XDoc","http://www.sped.fazenda.gov.br/nfse xDoc","TSDesc255",false]],"TCRTCTotalCBS":[["GCBSCredPres","http://www.sped.fazenda.gov.br/nfse gCBSCredPres,omitempty","TCRTCTotalCBSCredPres",false],["VDifCBS","http://www.sped.fazenda.gov.br/nfse vDifCBS,omitempty","TSDec15V2",false],["VCBS","http://www.sped.fazenda.gov.br/nfse vCBS","TSDec15V2",false]],"TCRTCTotalCBSCredPres":[["PCredPresCBS","http://www.sped.fazenda.gov.br/nfse pCredPresCBS","TSDec2V2",false],["VCredPresCBS","http://www.sped.fazenda.gov.br/nfse vCredPresCBS","TSDec15V2",false]],"TCRTCTotalCIBS":[["VTotNF","http://www.sped.fazenda.gov.br/nfse vTotNF","TSDec15V2",false],["GIBS","http://www.sped.fazenda.gov.br/nfse gIBS","TCRTCTotalIBS",false],["GCBS","http://www.sped.fazenda.gov.br/nfse gCBS","TCRTCTotalCBS",false],["GTribRegular","http://www.sped.fazenda.gov.br/nfse gTribRegular,omitempty","TCRTCTotalTribRegular",false],["GTribCompraGov","http://www.sped.fazenda.gov.br/nfse gTribCompraGov,omitempty","TCRTCTotalTribCompraGov",false]],"TCRTCTotalIBS":[["VIBSTot","http://www.sped.fazenda.gov.br/nfse vIBSTot","TSDec15V2",false],["GIBSCredPres","http://www.sped.fazenda.gov.br/nfse gIBSCredPres,omitempty","TCRTCTotalIBSCredPres",false],["GIBSUFTot","http://www.sped.fazenda.gov.br/nfse gIBSUFTot","TCRTCTotalIBSUF",false],["GIBSMunTot","http://www.sped.fazenda.gov.br/nfse gIBSMunTot","TCRTCTotalIBSMun",false]],"TCRTCTotalIBSCredPres":[["PCredPresIBS","http://www.sped.fazenda.gov.br/nfse pCredPresIBS","TSDec2V2",false],["VCredPresIBS","http://www.sped.fazenda.gov.br/nfse vCredPresIBS","TSDec15V2",false]],"TCRTCTotalIBSMun":[["VDifMun","http://www.sped.fazenda.gov.br/nfse vDifMun,omitempty","TSDec15V2",false],["VIBSMun","http://www.sped.fazenda.gov.br/nfse vIBSMun","TSDec15V2",false]],"TCRTCTotalIBSUF":[["VDifUF","http://www.sped.fazenda.gov.br/nfse vDifUF,omitempty","TSDec15V2",false],["VIBSUF","http://www.sped.fazenda.gov.br/nfse vIBSUF","TSDec15V2",false]],"TCRTCTotalTribCompraGov":[["PIBSUF","http://www.sped.fazenda.gov.br/nfse pIBSUF","TSDec2V2",false],["VIBSUF","http://www.sped.fazenda.gov.br/nfse vIBSUF","TSDec15V2",false],["PIBSMun","http://www.sped.fazenda.gov.br/nfse pIBSMun","TSDec2V2",false],["VIBSMun","http://www.sped.fazenda.gov.br/nfse vIBSMun","TSDec15V2",false],["PCBS","http://www.sped.fazenda.gov.br/nfse pCBS","TSDec2V2",false],["VCBS","http://www.sped.fazenda.gov.br/nfse vCBS","TSDec15V2",false]],"TCRTCTotalTribRegular":[["PAliqEfeRegIBSUF","http://www.sped.fazenda.gov.br/nfse pAliqEfeRegIBSUF","TSDec2V2",false],["VTribRegIBSUF","http://www.sped.fazenda.gov.br/nfse vTribRegIBSUF","TSDec15V2",false],["PAliqEfeRegIBSMun","http://www.sped.fazenda.gov.br/nfse pAliqEfeRegIBSMun","TSDec2V2",false],["VTribRegIBSMun","http://www.sped.fazenda.gov.br/nfse vTribRegIBSMun","TSDec15V2",false],["PAliqEfeRegCBS","http://www.sped.fazenda.gov.br/nfse pAliqEfeRegCBS","TSDec2V2",false],["VTribRegCBS","http://www.sped.fazenda.gov.br/nfse vTribRegCBS","TSDec15V2",false]],"TCRTCValoresIBSCBS":[["VBC","http://www.sped.fazenda.gov.br/nfse vBC","TSDec15V2",false],["VCalcReeRepRes","http://www.sped.fazenda.gov.br/nfse vCalcReeRepRes,omitempty","TSDec15V2",false],["UF","http://www.sped.fazenda.gov.br/nfse uf","TCRTCValoresIBSCBSUF",false],["Mun","http://www.sped.fazenda.gov.br/nfse mun","TCRTCValoresIBSCBSMun",false],["Fed","http://www.sped.fazenda.gov.br/nfse fed","TCRTCValoresIBSCBSFed",false]],"TCRTCValoresIBSCBSFed":[["PCBS","http://www.sped.fazenda.gov.br/nfse pCBS","TSDec2V2",false],["PRedAliqCBS","http://www.sped.fazenda.gov.br/nfse pRedAliqCBS,omitempty","TSDec3V2",false],["PAliqEfetCBS","http://www.sped.fazenda.gov.br/nfse pAliqEfetCBS","TSDec2V2",false]],"TCRTCValoresIBSCBSMun":[["PIBSMun","http://www.sped.fazenda.gov.br/nfse pIBSMun","TSDec2V2",false],["PRedAliqMun","http://www.sped.fazenda.gov.br/nfse pRedAliqMun,omitempty","TSDec3V2",false],["PAliqEfetMun","http://www.sped.fazenda.gov.br/nfse pAliqEfetMun","TSDec2V2",false]],"TCRTCValoresIBSCBSUF":[["PIBSUF","http://www.sped.fazenda.gov.br/nfse pIBSUF","TSDec2V2",false],["PRedAliqUF","http://www.sped.fazenda.gov.br/nfse pRedAliqUF,omitempty","TSDec3V2",false],["PAliqEfetUF","http://www.sped.fazenda.gov.br/nfse pAliqEfetUF","TSDec2V2",false]],"TCRegTrib":[["OpSimpNac","http://www.sped.fazenda.gov.br/nfse opSimpNac","TSOpSimpNac",false],["RegApTribSN","http://www.sped.fazenda.gov.br/nfse regApTribSN,omitempty","TSRegimeApuracaoSimpNac",false],["RegEspTrib","http://www.sped.fazenda.gov.br/nfse regEspTrib","TSRegEspTrib",false]],"TCServ":[["LocPrest","http://www.sped.fazenda.gov.br/nfse locPrest","TCLocPrest",false],["CServ","http://www.sped.fazenda.gov.br/nfse cServ","TCCServ",false],["ComExt","http://www.sped.fazenda.gov.br/nfse comExt,omitempty","TCComExterior",false],["Obra","http://www.sped.fazenda.gov.br/nfse obra,omitempty","TCInfoObra",false],["AtvEvento","http://www.sped.fazenda.gov.br/nfse atvEvento,omitempty","TCAtvEvento",false],["InfoCompl","http://www.sped.fazenda.gov.br/nfse infoCompl,omitempty","TCInfoCompl",false]],"TCSubstituicao":[["ChSubstda","http://www.sped.fazenda.gov.br/nfse chSubstda","TSChaveNFSe",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodJustSubst",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty","TSMotivo",false]],"TCTribFederal":[["Piscofins","http://www.sped.fazenda.gov.br/nfse piscofins,omitempty","TCTribOutrosPISCOFINS",false],["VRetCP","http://www.sped.fazenda.gov.br/nfse vRetCP,omitempty","TSDec15V2",false],["VRetIRRF","http://www.sped.fazenda.gov.br/nfse vRetIRRF,omitempty","TSDec15V2",false],["VRetCSLL","http://www.sped.fazenda.gov.br/nfse vRetCSLL,omitempty","TSDec15V2",false]],"TCTribMunicipal":[["TribISSQN","http://www.sped.fazenda.gov.br/nfse tribISSQN","TSTribISSQN",false],["CPaisResult","http://www.sped.fazenda.gov.br/nfse cPaisResult,omitempty","TSCodPaisISO",false],["TpImunidade","http://www.sped.fazenda.gov.br/nfse tpImunidade,omitempty","TSTipoImunidadeISSQN",false],["ExigSusp","http://www.sped.fazenda.gov.br/nfse exigSusp,omitempty","TCExigSuspensa",false],["BM","http://www.sped.fazenda.gov.br/nfse BM,omitempty","TCBeneficioMunicipal",false],["TpRetISSQN","http://www.sped.fazenda.gov.br/nfse tpRetISSQN","TSTipoRetISSQN",false],["PAliq","http://www.sped.fazenda.gov.br/nfse pAliq,omitempty","TSDec1V2",false]],"TCTribOutrosPISCOFINS":[["CST","http://www.sped.fazenda.gov.br/nfse CST","TSTipoCST",false],["VBCPISCOFINS","http://www.sped.fazenda.gov.br/nfse vBCPisCofins,omitempty","TSDec15V2",false],["PAliqPIS","http://www.sped.fazenda.gov.br/nfse pAliqPis,omitempty","TSDec2V2",false],["PAliqCOFINS","http://www.sped.fazenda.gov.br/nfse pAliqCofins,omitempty","TSDec2V2",false],["VPIS","http://www.sped.fazenda.gov.br/nfse vPis,omitempty","TSDec15V2",false],["VCOFINS","http://www.sped.fazenda.gov.br/nfse vCofins,omitempty","TSDec15V2",false],["TpRetPISCOFINS","http://www.sped.fazenda.gov.br/nfse tpRetPisCofins,omitempty","TSTipoRetPISCOFINS",false]],"TCTribTotal":[["VTotTrib","http://www.sped.fazenda.gov.br/nfse vTotTrib,omitempty","TCTribTotalMonet",false],["PTotTrib","http://www.sped.fazenda.gov.br/nfse pTotTrib,omitempty","TCTribTotalPercent",false],["IndTotTrib","http://www.sped.fazenda.gov.br/nfse indTotTrib,omitempty","TSTipoIndTotTrib",false],["PTotTribSN","http://www.sped.fazenda.gov.br/nfse pTotTribSN,omitempty","TSDec2V2",false]],"TCTribTotalMonet":[["VTotTribFed","http://www.sped.fazenda.gov.br/nfse vTotTribFed","TSDec15V2",false],["VTotTribEst","http://www.sped.fazenda.gov.br/nfse vTotTribEst","TSDec15V2",false],["VTotTribMun","http://www.sped.fazenda.gov.br/nfse vTotTribMun","TSDec15V2",false]],"TCTribTotalPercent":[["PTotTribFed","http://www.sped.fazenda.gov.br/nfse pTotTribFed","TSDec3V2",false],["PTotTribEst","http://www.sped.fazenda.gov.br/nfse pTotTribEst","TSDec3V2",false],["PTotTribMun","http://www.sped.fazenda.gov.br/nfse pTotTribMun","TSDec3V2",false]],"TCVDescCondIncond":[["VDescIncond","http://www.sped.fazenda.gov.br/nfse vDescIncond,omitempty","TSDec15V2",false],["VDescCond","http://www.sped.fazenda.gov.br/nfse vDescCond,omitempty","TSDec15V2",false]],"TCVServPrest":[["VReceb","http://www.sped.fazenda.gov.br/nfse vReceb,omitempty","TSDec15V2",false],["VServ","http://www.sped.fazenda.gov.br/nfse vServ","TSDec15V2",false]],"TCValoresNFSe":[["VCalcDR","http://www.sped.fazenda.gov.br/nfse vCalcDR,omitempty","TSDec15V2",false],["TpBM","http://www.sped.fazenda.gov.br/nfse tpBM,omitempty","TBMISSQN",false],["VCalcBM","http://www.sped.fazenda.gov.br/nfse vCalcBM,omitempty","TSDec15V2",false],["VBC","http://www.sped.fazenda.gov.br/nfse vBC,omitempty","TSDec15V2",false],["PAliqAplic","http://www.sped.fazenda.gov.br/nfse pAliqAplic,omitempty","TSDec1V2",false],["VISSQN","http://www.sped.fazenda.gov.br/nfse vISSQN,omitempty","TSDec15V2",false],["VTotalRet","http://www.sped.fazenda.gov.br/nfse vTotalRet,omitempty","TSDec15V2",false],["VLiq","http://www.sped.fazenda.gov.br/nfse vLiq","TSDec15V2",false]],"TE101101":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodJustCanc",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo","TSMotivo",false]],"TE101103":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodJustAnaliseFiscalCanc",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo","TSMotivo",false]],"TE105102":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodJustSubst",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty","TSMotivo",false],["ChSubstituta","http://www.sped.fazenda.gov.br/nfse chSubstituta","TSChaveNFSe",false]],"TE105104":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CPFAgTrib","http://www.sped.fazenda.gov.br/nfse CPFAgTrib","TSCPF",false],["NProcAdm","http://www.sped.fazenda.gov.br/nfse nProcAdm,omitempty","TSNumProcAdmAnaliseFiscalCanc",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodJustAnaliseFiscalCancDef",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo","TSMotivo",false]],"TE105105":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CPFAgTrib","http://www.sped.fazenda.gov.br/nfse CPFAgTrib","TSCPF",false],["NProcAdm","http://www.sped.fazenda.gov.br/nfse nProcAdm,omitempty","TSNumProcAdmAnaliseFiscalCanc",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodJustAnaliseFiscalCancIndef",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo","TSMotivo",false]],"TE202201":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false]],"TE202205":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodMotivoRejeicao",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty","TSMotivo",false]],"TE203202":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false]],"TE203206":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodMotivoRejeicao",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty","TSMotivo",false]],"TE204203":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false]],"TE204207":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodMotivoRejeicao",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty","TSMotivo",false]],"TE205204":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false]],"TE205208":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CPFAgTrib","http://www.sped.fazenda.gov.br/nfse CPFAgTrib","TSCPF",false],["IDEvManifRej","http://www.sped.fazenda.gov.br/nfse idEvManifRej","TSIDNumEvento",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo","TSMotivo",false]],"TE305101":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CPFAgTrib","http://www.sped.fazenda.gov.br/nfse CPFAgTrib","TSCPF",false],["NProcAdm","http://www.sped.fazenda.gov.br/nfse nProcAdm","TSNumProcAdmAnaliseFiscalCanc",false],["XProcAdm","http://www.sped.fazenda.gov.br/nfse xProcAdm","TSMotivo",false]],"TE305102":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CPFAgTrib","http://www.sped.fazenda.gov.br/nfse CPFAgTrib","TSCPF",false],["CodEvento","http://www.sped.fazenda.gov.br/nfse codEvento","TSCodigoEventoNFSe",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo","TSMotivo",false]],"TE305103":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CPFAgTrib","http://www.sped.fazenda.gov.br/nfse CPFAgTrib","TSCPF",false],["IDBloqOfic","http://www.sped.fazenda.gov.br/nfse idBloqOfic","TSIDNumEvento",false]],"Transform":[["XMLName","http://www.w3.org/2000/09/xmldsig# Transform","string",false],["Content","","TransformType",false]],"TransformType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"Transforms":[["XMLName","http://www.w3.org/2000/09/xmldsig# Transforms","string",false],["Content","","TransformsType",false]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509Data":[["XMLName","http://www.w3.org/2000/09/xmldsig# X509Data","string",false],["Content","","X509DataType",false]],"X509DataType":[["InnerXML",",innerxml","string",false]],"X509IssuerSerialType":[["X509IssuerName","http://www.w3.org/2000/09/xmldsig# X509IssuerName","String",false],["X509SerialNumber","http://www.w3.org/2000/09/xmldsig# X509SerialNumber","Integer",false]]}"##;
