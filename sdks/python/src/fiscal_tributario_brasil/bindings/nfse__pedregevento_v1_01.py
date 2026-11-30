from __future__ import annotations
from dataclasses import dataclass, field

@dataclass(kw_only=True, slots=True)
class RawElement:
    __fiscal_raw_xml__ = True
    XmlName: str
    Attrs: list[tuple[str, str]]
    InnerXML: str
TBMISSQN = str

@dataclass(kw_only=True, slots=True)
class TCAtvEvento:
    XNome: TSDesc255 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xNome"})
    DtIni: TSData = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse dtIni"})
    DtFim: TSData = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse dtFim"})
    IDAtvEvt: TSIdeEvento | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse idAtvEvt,omitempty"})
    End: TCEnderecoSimples | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse end,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCBeneficioMunicipal:
    NBM: TSNumBeneficioMunicipal = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nBM"})
    VRedBCBM: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vRedBCBM,omitempty"})
    PRedBCBM: TSDec3V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pRedBCBM,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCCServ:
    CTribNac: TSCodTribNac = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cTribNac"})
    CTribMun: TCCodTribMun | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cTribMun,omitempty"})
    XDescServ: TSDesc2000 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDescServ"})
    CNBS: TSCodNBS | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cNBS,omitempty"})
    CIntContrib: TSCodigoInternoContribuinte | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cIntContrib,omitempty"})
TCCodTribMun = str

@dataclass(kw_only=True, slots=True)
class TCComExterior:
    MdPrestacao: TSModoPrestacao = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse mdPrestacao"})
    VincPrest: TSVincPrest = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vincPrest"})
    TpMoeda: TSCodMoeda = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tpMoeda"})
    VServMoeda: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vServMoeda"})
    MecAFComexP: TSMecAFComExPrest = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse mecAFComexP"})
    MecAFComexT: TSMecAFComExToma = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse mecAFComexT"})
    MovTempBens: TSMovTempBens = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse movTempBens"})
    NDI: TSNumDocImport | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nDI,omitempty"})
    NRE: TSNumRegExport | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nRE,omitempty"})
    Mdic: TSEnvMDIC = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse mdic"})

@dataclass(kw_only=True, slots=True)
class TCDPS:
    Versao: TVerNFSe = field(metadata={"xml": "versao,attr"})
    InfDPS: TCInfDPS = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse infDPS"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCDocDedRed:
    ChNFSe: TSChaveNFSe | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse chNFSe,omitempty"})
    ChNFe: TSChaveNFe | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse chNFe,omitempty"})
    NFSeMun: TCDocOutNFSe | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse NFSeMun,omitempty"})
    NFNFS: TCDocNFNFS | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse NFNFS,omitempty"})
    NDocFisc: TSDesc255 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nDocFisc,omitempty"})
    NDoc: TSDesc255 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nDoc,omitempty"})
    TpDedRed: TSIdeDedRed = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tpDedRed"})
    XDescOutDed: TSDescOutDedRed | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDescOutDed,omitempty"})
    DtEmiDoc: Date = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse dtEmiDoc"})
    VDedutivelRedutivel: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vDedutivelRedutivel"})
    VDeducaoReducao: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vDeducaoReducao"})
    Fornec: TCInfoPessoa | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse fornec,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCDocNFNFS:
    NNFS: TSNum7Dig = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nNFS"})
    ModNFS: TSNum15Dig = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse modNFS"})
    SerieNFS: TSSerieNFNFS = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse serieNFS"})

@dataclass(kw_only=True, slots=True)
class TCDocOutNFSe:
    CMunNFSeMun: TSCodMunIBGE = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cMunNFSeMun"})
    NNFSeMun: TSNum15Dig = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nNFSeMun"})
    CVerifNFSeMun: TSCodVerificacao = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cVerifNFSeMun"})

@dataclass(kw_only=True, slots=True)
class TCEmitente:
    CNPJ: TSCNPJ | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty"})
    CPF: TSCPF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CPF,omitempty"})
    IM: TSInscMun | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse IM,omitempty"})
    XNome: TSNomeRazaoSocial = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xNome"})
    XFant: TSNomeFantasia | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xFant,omitempty"})
    EnderNac: TCEnderecoEmitente = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse enderNac"})
    Fone: TSTelefone | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse fone,omitempty"})
    Email: TSEmail | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCEnderExt:
    CPais: TSCodPaisISO = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cPais"})
    CEndPost: TSCodigoEndPostal = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cEndPost"})
    XCidade: TSCidade = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xCidade"})
    XEstProvReg: TSEstadoProvRegiao = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xEstProvReg"})

@dataclass(kw_only=True, slots=True)
class TCEnderExtSimples:
    CEndPost: TSCodigoEndPostal = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cEndPost"})
    XCidade: TSCidade = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xCidade"})
    XEstProvReg: TSEstadoProvRegiao = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xEstProvReg"})

@dataclass(kw_only=True, slots=True)
class TCEnderNac:
    CMun: TSCodMunIBGE = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cMun"})
    CEP: TSCEP = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CEP"})

@dataclass(kw_only=True, slots=True)
class TCEnderObraEvento:
    CEP: TSCEP | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CEP,omitempty"})
    EndExt: TCEnderExtSimples | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse endExt,omitempty"})
    XLgr: TSLogradouro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xLgr"})
    Nro: TSNumeroEndereco = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nro"})
    XCpl: TSComplementoEndereco | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xCpl,omitempty"})
    XBairro: TSBairro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xBairro"})

@dataclass(kw_only=True, slots=True)
class TCEndereco:
    EndNac: TCEnderNac | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse endNac,omitempty"})
    EndExt: TCEnderExt | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse endExt,omitempty"})
    XLgr: TSLogradouro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xLgr"})
    Nro: TSNumeroEndereco = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nro"})
    XCpl: TSComplementoEndereco | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xCpl,omitempty"})
    XBairro: TSBairro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xBairro"})

@dataclass(kw_only=True, slots=True)
class TCEnderecoEmitente:
    XLgr: TSLogradouro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xLgr"})
    Nro: TSNumeroEndereco = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nro"})
    XCpl: TSComplementoEndereco | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xCpl,omitempty"})
    XBairro: TSBairro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xBairro"})
    CMun: TSCodMunIBGE = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cMun"})
    UF: TSUF = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse UF"})
    CEP: TSCEP = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CEP"})

@dataclass(kw_only=True, slots=True)
class TCEnderecoSimples:
    CEP: TSCEP | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CEP,omitempty"})
    EndExt: TCEnderExtSimples | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse endExt,omitempty"})
    XLgr: TSLogradouro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xLgr"})
    Nro: TSNumeroEndereco = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nro"})
    XCpl: TSComplementoEndereco | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xCpl,omitempty"})
    XBairro: TSBairro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xBairro"})

@dataclass(kw_only=True, slots=True)
class TCEvento:
    Versao: TVerNFSe = field(metadata={"xml": "versao,attr"})
    InfEvento: TCInfEvento = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse infEvento"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})

@dataclass(kw_only=True, slots=True)
class TCExigSuspensa:
    TpSusp: TSOpExigSuspensa = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tpSusp"})
    NProcesso: TSNumProcExigSuspensa = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nProcesso"})

@dataclass(kw_only=True, slots=True)
class TCInfDPS:
    ID: TSIDDPS = field(metadata={"xml": "Id,attr"})
    TpAmb: TSTipoAmbiente = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tpAmb"})
    DhEmi: TSDateTimeUTC = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse dhEmi"})
    VerAplic: TSVerAplic = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse verAplic"})
    Serie: TSSerieDPS = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse serie"})
    NDPS: TSNumDPS = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nDPS"})
    DCompet: TSData = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse dCompet"})
    TpEmit: TSEmitenteDPS = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tpEmit"})
    CMotivoEmisTI: TSMotivoEmisTI | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cMotivoEmisTI,omitempty"})
    ChNFSeRej: TSChaveNFSe | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse chNFSeRej,omitempty"})
    CLocEmi: TSCodMunIBGE = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cLocEmi"})
    Subst: TCSubstituicao | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse subst,omitempty"})
    Prest: TCInfoPrestador = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse prest"})
    Toma: TCInfoPessoa | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse toma,omitempty"})
    Interm: TCInfoPessoa | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse interm,omitempty"})
    Serv: TCServ = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse serv"})
    Valores: TCInfoValores = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse valores"})
    IBSCBS: TCRTCInfoIBSCBS | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse IBSCBS,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCInfEvento:
    ID: TSIDEvento = field(metadata={"xml": "Id,attr"})
    VerAplic: TSVerAplic = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse verAplic"})
    AmbGer: TSAmbGeradorEvt = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse ambGer"})
    NSeqEvento: TSNum3Dig = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nSeqEvento"})
    DhProc: TSDateTimeUTC = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse dhProc"})
    NDFSe: TSNumDFe = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nDFSe"})
    PedRegEvento: TCPedRegEvt = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pedRegEvento"})

@dataclass(kw_only=True, slots=True)
class TCInfNFSe:
    ID: TSIDNFSe = field(metadata={"xml": "Id,attr"})
    XLocEmi: TSDesc150 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xLocEmi"})
    XLocPrestacao: TSDesc150 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xLocPrestacao"})
    NNFSe: TSNNFSe = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nNFSe"})
    CLocIncid: TSCodMunIBGE | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cLocIncid,omitempty"})
    XLocIncid: TSDesc150 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xLocIncid,omitempty"})
    XTribNac: TSDesc600 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xTribNac"})
    XTribMun: TSDesc600 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xTribMun,omitempty"})
    XNBS: TSDesc600 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xNBS,omitempty"})
    VerAplic: TSVerAplic = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse verAplic"})
    AmbGer: TSAmbGeradorNFSe = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse ambGer"})
    TpEmis: TSTipoEmissao = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tpEmis"})
    ProcEmi: TSProcEmissao | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse procEmi,omitempty"})
    CStat: TStat = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cStat"})
    DhProc: TSDateTimeUTC = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse dhProc"})
    NDFSe: TSNDFSe = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nDFSe"})
    Emit: TCEmitente = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse emit"})
    Valores: TCValoresNFSe = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse valores"})
    XOutInf: TSDesc2000 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xOutInf,omitempty"})
    IBSCBS: TCRTCIBSCBS | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse IBSCBS,omitempty"})
    DPS: TCDPS = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse DPS"})

@dataclass(kw_only=True, slots=True)
class TCInfPedReg:
    ID: TSIDPedRegEvt = field(metadata={"xml": "Id,attr"})
    TpAmb: TSTipoAmbiente = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tpAmb"})
    VerAplic: TSVerAplic = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse verAplic"})
    DhEvento: TSDateTimeUTC = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse dhEvento"})
    CNPJAutor: TSCNPJ | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CNPJAutor,omitempty"})
    CPFAutor: TSCPF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CPFAutor,omitempty"})
    ChNFSe: TSChaveNFSe = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse chNFSe"})
    E101101: TE101101 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse e101101,omitempty"})
    E105102: TE105102 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse e105102,omitempty"})
    E101103: TE101103 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse e101103,omitempty"})
    E105104: TE105104 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse e105104,omitempty"})
    E105105: TE105105 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse e105105,omitempty"})
    E202201: TE202201 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse e202201,omitempty"})
    E203202: TE203202 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse e203202,omitempty"})
    E204203: TE204203 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse e204203,omitempty"})
    E205204: TE205204 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse e205204,omitempty"})
    E202205: TE202205 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse e202205,omitempty"})
    E203206: TE203206 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse e203206,omitempty"})
    E204207: TE204207 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse e204207,omitempty"})
    E205208: TE205208 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse e205208,omitempty"})
    E305101: TE305101 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse e305101,omitempty"})
    E305102: TE305102 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse e305102,omitempty"})
    E305103: TE305103 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse e305103,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCInfoCompl:
    IDDocTec: TSDRT | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse idDocTec,omitempty"})
    DocRef: TSDesc255 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse docRef,omitempty"})
    XPed: TSNumeroEndereco | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xPed,omitempty"})
    GItemPed: TCInfoItemPed | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse gItemPed,omitempty"})
    XInfComp: TSDescInfCompl | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xInfComp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCInfoDedRed:
    PDR: TSDec3V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pDR,omitempty"})
    VDR: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vDR,omitempty"})
    Documentos: TCListaDocDedRed | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse documentos,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCInfoItemPed:
    XItemPed: list[TSNumeroEndereco] = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xItemPed,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCInfoObra:
    InscImobFisc: TSInscImobFisc | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse inscImobFisc,omitempty"})
    CObra: TSCodObra | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cObra,omitempty"})
    CCIB: TSCodCIB | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cCIB,omitempty"})
    End: TCEnderObraEvento | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse end,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCInfoPessoa:
    CNPJ: TSCNPJ | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty"})
    CPF: TSCPF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CPF,omitempty"})
    NIF: TSNIF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse NIF,omitempty"})
    CNaoNIF: TSCodNaoNIF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cNaoNIF,omitempty"})
    CAEPF: TSCAEPF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CAEPF,omitempty"})
    IM: TSInscMun | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse IM,omitempty"})
    XNome: TSNomeRazaoSocial = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xNome"})
    End: TCEndereco | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse end,omitempty"})
    Fone: TSTelefone | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse fone,omitempty"})
    Email: TSEmail | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCInfoPrestador:
    CNPJ: TSCNPJ | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty"})
    CPF: TSCPF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CPF,omitempty"})
    NIF: TSNIF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse NIF,omitempty"})
    CNaoNIF: TSCodNaoNIF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cNaoNIF,omitempty"})
    CAEPF: TSCAEPF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CAEPF,omitempty"})
    IM: TSInscMun | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse IM,omitempty"})
    XNome: TSNomeRazaoSocial | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xNome,omitempty"})
    End: TCEndereco | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse end,omitempty"})
    Fone: TSTelefone | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse fone,omitempty"})
    Email: TSEmail | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse email,omitempty"})
    RegTrib: TCRegTrib = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse regTrib"})

@dataclass(kw_only=True, slots=True)
class TCInfoRefNFSe:
    RefNFSe: list[TSChaveNFSe] = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse refNFSe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCInfoTributacao:
    TribMun: TCTribMunicipal = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tribMun"})
    TribFed: TCTribFederal | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tribFed,omitempty"})
    TotTrib: TCTribTotal = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse totTrib"})

@dataclass(kw_only=True, slots=True)
class TCInfoValores:
    VServPrest: TCVServPrest = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vServPrest"})
    VDescCondIncond: TCVDescCondIncond | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vDescCondIncond,omitempty"})
    VDedRed: TCInfoDedRed | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vDedRed,omitempty"})
    Trib: TCInfoTributacao = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse trib"})

@dataclass(kw_only=True, slots=True)
class TCListaDocDedRed:
    DocDedRed: list[TCDocDedRed] = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse docDedRed,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCLocPrest:
    CLocPrestacao: TSCodMunIBGE | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cLocPrestacao,omitempty"})
    CPaisPrestacao: TSCodPaisISO | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cPaisPrestacao,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCNFSe:
    Versao: TVerNFSe = field(metadata={"xml": "versao,attr"})
    InfNFSe: TCInfNFSe = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse infNFSe"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
TCObjetoLocacao = str

@dataclass(kw_only=True, slots=True)
class TCPedRegEvt:
    Versao: TVerNFSe = field(metadata={"xml": "versao,attr"})
    InfPedReg: TCInfPedReg = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse infPedReg"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCRTCIBSCBS:
    CLocalidadeIncid: TSCodMunIBGE = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cLocalidadeIncid"})
    XLocalidadeIncid: TSDesc600 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xLocalidadeIncid"})
    PRedutor: TSDec2V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pRedutor,omitempty"})
    Valores: TCRTCValoresIBSCBS = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse valores"})
    TotCIBS: TCRTCTotalCIBS = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse totCIBS"})

@dataclass(kw_only=True, slots=True)
class TCRTCInfoDest:
    CNPJ: TSCNPJ | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty"})
    CPF: TSCPF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CPF,omitempty"})
    NIF: TSNIF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse NIF,omitempty"})
    CNaoNIF: TSCodNaoNIF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cNaoNIF,omitempty"})
    XNome: TSDesc150 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xNome"})
    End: TCEndereco | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse end,omitempty"})
    Fone: TSTelefone | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse fone,omitempty"})
    Email: TSEmail | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCRTCInfoIBSCBS:
    FinNFSe: TSRTCFinNFSe = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse finNFSe"})
    IndFinal: TSRTCIndFinal | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse indFinal,omitempty"})
    CIndOp: TSRTCCodIndOp = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cIndOp"})
    TpOper: TSRTCTpOper | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tpOper,omitempty"})
    GRefNFSe: TCInfoRefNFSe | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse gRefNFSe,omitempty"})
    TpEnteGov: TSRTCTpEnteGov | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tpEnteGov,omitempty"})
    IndDest: TSRTCIndDest = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse indDest"})
    Dest: TCRTCInfoDest | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse dest,omitempty"})
    Imovel: TCRTCInfoImovel | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse imovel,omitempty"})
    Valores: TCRTCInfoValoresIBSCBS = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse valores"})

@dataclass(kw_only=True, slots=True)
class TCRTCInfoImovel:
    InscImobFisc: TSInscImobFisc | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse inscImobFisc,omitempty"})
    CCIB: TSCodCIB | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cCIB,omitempty"})
    End: TCEnderObraEvento | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse end,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCRTCInfoReeRepRes:
    Documentos: list[TCRTCListaDoc] = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse documentos,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCRTCInfoTributosDif:
    PDifUF: TSDec3V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pDifUF"})
    PDifMun: TSDec3V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pDifMun"})
    PDifCBS: TSDec3V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pDifCBS"})

@dataclass(kw_only=True, slots=True)
class TCRTCInfoTributosIBSCBS:
    GIBSCBS: TCRTCInfoTributosSitClas = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse gIBSCBS"})

@dataclass(kw_only=True, slots=True)
class TCRTCInfoTributosSitClas:
    CST: TSRTCCodSitTrib = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CST"})
    CClassTrib: TSRTCCodClassTrib = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cClassTrib"})
    CCredPres: TSRTCCodCredPres | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cCredPres,omitempty"})
    GTribRegular: TCRTCInfoTributosTribRegular | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse gTribRegular,omitempty"})
    GDif: TCRTCInfoTributosDif | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse gDif,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCRTCInfoTributosTribRegular:
    CSTReg: TSRTCCodSitTrib = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CSTReg"})
    CClassTribReg: TSRTCCodClassTrib = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cClassTribReg"})

@dataclass(kw_only=True, slots=True)
class TCRTCInfoValoresIBSCBS:
    GReeRepRes: TCRTCInfoReeRepRes | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse gReeRepRes,omitempty"})
    Trib: TCRTCInfoTributosIBSCBS = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse trib"})

@dataclass(kw_only=True, slots=True)
class TCRTCListaDoc:
    DFeNacional: TCRTCListaDocDFe | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse dFeNacional,omitempty"})
    DocFiscalOutro: TCRTCListaDocFiscalOutro | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse docFiscalOutro,omitempty"})
    DocOutro: TCRTCListaDocOutro | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse docOutro,omitempty"})
    Fornec: TCRTCListaDocFornec | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse fornec,omitempty"})
    DtEmiDoc: TSData = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse dtEmiDoc"})
    DtCompDoc: TSData = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse dtCompDoc"})
    TpReeRepRes: TSRTCTpReeRepRes = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tpReeRepRes"})
    XTpReeRepRes: TSDesc150 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xTpReeRepRes,omitempty"})
    VlrReeRepRes: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vlrReeRepRes"})

@dataclass(kw_only=True, slots=True)
class TCRTCListaDocDFe:
    TipoChaveDFe: TSRTCTipoChaveDFe = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tipoChaveDFe"})
    XTipoChaveDFe: TSDesc255 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xTipoChaveDFe,omitempty"})
    ChaveDFe: TSRTCChaveDFe = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse chaveDFe"})

@dataclass(kw_only=True, slots=True)
class TCRTCListaDocFiscalOutro:
    CMunDocFiscal: TSNum7Dig = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cMunDocFiscal"})
    NDocFiscal: TSDesc255 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nDocFiscal"})
    XDocFiscal: TSDesc255 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDocFiscal"})

@dataclass(kw_only=True, slots=True)
class TCRTCListaDocFornec:
    CNPJ: TSCNPJ | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty"})
    CPF: TSCPF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CPF,omitempty"})
    NIF: TSNIF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse NIF,omitempty"})
    CNaoNIF: TSCodNaoNIF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cNaoNIF,omitempty"})
    XNome: TSDesc150 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xNome"})

@dataclass(kw_only=True, slots=True)
class TCRTCListaDocOutro:
    NDoc: TSDesc255 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nDoc"})
    XDoc: TSDesc255 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDoc"})

@dataclass(kw_only=True, slots=True)
class TCRTCTotalCBS:
    GCBSCredPres: TCRTCTotalCBSCredPres | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse gCBSCredPres,omitempty"})
    VDifCBS: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vDifCBS,omitempty"})
    VCBS: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vCBS"})

@dataclass(kw_only=True, slots=True)
class TCRTCTotalCBSCredPres:
    PCredPresCBS: TSDec2V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pCredPresCBS"})
    VCredPresCBS: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vCredPresCBS"})

@dataclass(kw_only=True, slots=True)
class TCRTCTotalCIBS:
    VTotNF: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vTotNF"})
    GIBS: TCRTCTotalIBS = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse gIBS"})
    GCBS: TCRTCTotalCBS = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse gCBS"})
    GTribRegular: TCRTCTotalTribRegular | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse gTribRegular,omitempty"})
    GTribCompraGov: TCRTCTotalTribCompraGov | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse gTribCompraGov,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCRTCTotalIBS:
    VIBSTot: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vIBSTot"})
    GIBSCredPres: TCRTCTotalIBSCredPres | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse gIBSCredPres,omitempty"})
    GIBSUFTot: TCRTCTotalIBSUF = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse gIBSUFTot"})
    GIBSMunTot: TCRTCTotalIBSMun = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse gIBSMunTot"})

@dataclass(kw_only=True, slots=True)
class TCRTCTotalIBSCredPres:
    PCredPresIBS: TSDec2V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pCredPresIBS"})
    VCredPresIBS: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vCredPresIBS"})

@dataclass(kw_only=True, slots=True)
class TCRTCTotalIBSMun:
    VDifMun: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vDifMun,omitempty"})
    VIBSMun: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TCRTCTotalIBSUF:
    VDifUF: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vDifUF,omitempty"})
    VIBSUF: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TCRTCTotalTribCompraGov:
    PIBSUF: TSDec2V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pIBSUF"})
    VIBSUF: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vIBSUF"})
    PIBSMun: TSDec2V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pIBSMun"})
    VIBSMun: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vIBSMun"})
    PCBS: TSDec2V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pCBS"})
    VCBS: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vCBS"})

@dataclass(kw_only=True, slots=True)
class TCRTCTotalTribRegular:
    PAliqEfeRegIBSUF: TSDec2V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pAliqEfeRegIBSUF"})
    VTribRegIBSUF: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vTribRegIBSUF"})
    PAliqEfeRegIBSMun: TSDec2V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pAliqEfeRegIBSMun"})
    VTribRegIBSMun: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vTribRegIBSMun"})
    PAliqEfeRegCBS: TSDec2V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pAliqEfeRegCBS"})
    VTribRegCBS: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TCRTCValoresIBSCBS:
    VBC: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vBC"})
    VCalcReeRepRes: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vCalcReeRepRes,omitempty"})
    UF: TCRTCValoresIBSCBSUF = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse uf"})
    Mun: TCRTCValoresIBSCBSMun = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse mun"})
    Fed: TCRTCValoresIBSCBSFed = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse fed"})

@dataclass(kw_only=True, slots=True)
class TCRTCValoresIBSCBSFed:
    PCBS: TSDec2V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pCBS"})
    PRedAliqCBS: TSDec3V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pRedAliqCBS,omitempty"})
    PAliqEfetCBS: TSDec2V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pAliqEfetCBS"})

@dataclass(kw_only=True, slots=True)
class TCRTCValoresIBSCBSMun:
    PIBSMun: TSDec2V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pIBSMun"})
    PRedAliqMun: TSDec3V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pRedAliqMun,omitempty"})
    PAliqEfetMun: TSDec2V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pAliqEfetMun"})

@dataclass(kw_only=True, slots=True)
class TCRTCValoresIBSCBSUF:
    PIBSUF: TSDec2V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pIBSUF"})
    PRedAliqUF: TSDec3V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pRedAliqUF,omitempty"})
    PAliqEfetUF: TSDec2V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pAliqEfetUF"})

@dataclass(kw_only=True, slots=True)
class TCRegTrib:
    OpSimpNac: TSOpSimpNac = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse opSimpNac"})
    RegApTribSN: TSRegimeApuracaoSimpNac | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse regApTribSN,omitempty"})
    RegEspTrib: TSRegEspTrib = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse regEspTrib"})

@dataclass(kw_only=True, slots=True)
class TCServ:
    LocPrest: TCLocPrest = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse locPrest"})
    CServ: TCCServ = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cServ"})
    ComExt: TCComExterior | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse comExt,omitempty"})
    Obra: TCInfoObra | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse obra,omitempty"})
    AtvEvento: TCAtvEvento | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse atvEvento,omitempty"})
    InfoCompl: TCInfoCompl | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse infoCompl,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCSubstituicao:
    ChSubstda: TSChaveNFSe = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse chSubstda"})
    CMotivo: TSCodJustSubst = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cMotivo"})
    XMotivo: TSMotivo | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTribFederal:
    Piscofins: TCTribOutrosPISCOFINS | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse piscofins,omitempty"})
    VRetCP: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vRetCP,omitempty"})
    VRetIRRF: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vRetIRRF,omitempty"})
    VRetCSLL: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vRetCSLL,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTribMunicipal:
    TribISSQN: TSTribISSQN = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tribISSQN"})
    CPaisResult: TSCodPaisISO | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cPaisResult,omitempty"})
    TpImunidade: TSTipoImunidadeISSQN | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tpImunidade,omitempty"})
    ExigSusp: TCExigSuspensa | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse exigSusp,omitempty"})
    BM: TCBeneficioMunicipal | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse BM,omitempty"})
    TpRetISSQN: TSTipoRetISSQN = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tpRetISSQN"})
    PAliq: TSDec1V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pAliq,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTribOutrosPISCOFINS:
    CST: TSTipoCST = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CST"})
    VBCPISCOFINS: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vBCPisCofins,omitempty"})
    PAliqPIS: TSDec2V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pAliqPis,omitempty"})
    PAliqCOFINS: TSDec2V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pAliqCofins,omitempty"})
    VPIS: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vPis,omitempty"})
    VCOFINS: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vCofins,omitempty"})
    TpRetPISCOFINS: TSTipoRetPISCOFINS | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tpRetPisCofins,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTribTotal:
    VTotTrib: TCTribTotalMonet | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vTotTrib,omitempty"})
    PTotTrib: TCTribTotalPercent | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pTotTrib,omitempty"})
    IndTotTrib: TSTipoIndTotTrib | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse indTotTrib,omitempty"})
    PTotTribSN: TSDec2V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pTotTribSN,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTribTotalMonet:
    VTotTribFed: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vTotTribFed"})
    VTotTribEst: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vTotTribEst"})
    VTotTribMun: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vTotTribMun"})

@dataclass(kw_only=True, slots=True)
class TCTribTotalPercent:
    PTotTribFed: TSDec3V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pTotTribFed"})
    PTotTribEst: TSDec3V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pTotTribEst"})
    PTotTribMun: TSDec3V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pTotTribMun"})

@dataclass(kw_only=True, slots=True)
class TCVDescCondIncond:
    VDescIncond: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vDescIncond,omitempty"})
    VDescCond: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vDescCond,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCVServPrest:
    VReceb: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vReceb,omitempty"})
    VServ: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vServ"})

@dataclass(kw_only=True, slots=True)
class TCValoresNFSe:
    VCalcDR: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vCalcDR,omitempty"})
    TpBM: TBMISSQN | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tpBM,omitempty"})
    VCalcBM: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vCalcBM,omitempty"})
    VBC: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vBC,omitempty"})
    PAliqAplic: TSDec1V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pAliqAplic,omitempty"})
    VISSQN: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vISSQN,omitempty"})
    VTotalRet: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vTotalRet,omitempty"})
    VLiq: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vLiq"})

@dataclass(kw_only=True, slots=True)
class TE101101:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})
    CMotivo: TSCodJustCanc = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cMotivo"})
    XMotivo: TSMotivo = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xMotivo"})

@dataclass(kw_only=True, slots=True)
class TE101103:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})
    CMotivo: TSCodJustAnaliseFiscalCanc = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cMotivo"})
    XMotivo: TSMotivo = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xMotivo"})

@dataclass(kw_only=True, slots=True)
class TE105102:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})
    CMotivo: TSCodJustSubst = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cMotivo"})
    XMotivo: TSMotivo | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty"})
    ChSubstituta: TSChaveNFSe = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse chSubstituta"})

@dataclass(kw_only=True, slots=True)
class TE105104:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})
    CPFAgTrib: TSCPF = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CPFAgTrib"})
    NProcAdm: TSNumProcAdmAnaliseFiscalCanc | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nProcAdm,omitempty"})
    CMotivo: TSCodJustAnaliseFiscalCancDef = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cMotivo"})
    XMotivo: TSMotivo = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xMotivo"})

@dataclass(kw_only=True, slots=True)
class TE105105:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})
    CPFAgTrib: TSCPF = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CPFAgTrib"})
    NProcAdm: TSNumProcAdmAnaliseFiscalCanc | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nProcAdm,omitempty"})
    CMotivo: TSCodJustAnaliseFiscalCancIndef = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cMotivo"})
    XMotivo: TSMotivo = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xMotivo"})

@dataclass(kw_only=True, slots=True)
class TE202201:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})

@dataclass(kw_only=True, slots=True)
class TE202205:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})
    CMotivo: TSCodMotivoRejeicao = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cMotivo"})
    XMotivo: TSMotivo | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty"})

@dataclass(kw_only=True, slots=True)
class TE203202:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})

@dataclass(kw_only=True, slots=True)
class TE203206:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})
    CMotivo: TSCodMotivoRejeicao = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cMotivo"})
    XMotivo: TSMotivo | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty"})

@dataclass(kw_only=True, slots=True)
class TE204203:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})

@dataclass(kw_only=True, slots=True)
class TE204207:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})
    CMotivo: TSCodMotivoRejeicao = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cMotivo"})
    XMotivo: TSMotivo | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty"})

@dataclass(kw_only=True, slots=True)
class TE205204:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})

@dataclass(kw_only=True, slots=True)
class TE205208:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})
    CPFAgTrib: TSCPF = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CPFAgTrib"})
    IDEvManifRej: TSIDNumEvento = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse idEvManifRej"})
    XMotivo: TSMotivo = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xMotivo"})

@dataclass(kw_only=True, slots=True)
class TE305101:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})
    CPFAgTrib: TSCPF = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CPFAgTrib"})
    NProcAdm: TSNumProcAdmAnaliseFiscalCanc = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nProcAdm"})
    XProcAdm: TSMotivo = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xProcAdm"})

@dataclass(kw_only=True, slots=True)
class TE305102:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})
    CPFAgTrib: TSCPF = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CPFAgTrib"})
    CodEvento: TSCodigoEventoNFSe = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse codEvento"})
    XMotivo: TSMotivo = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xMotivo"})

@dataclass(kw_only=True, slots=True)
class TE305103:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})
    CPFAgTrib: TSCPF = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CPFAgTrib"})
    IDBloqOfic: TSIDNumEvento = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse idBloqOfic"})
TSAmbGeradorEvt = str
TSAmbGeradorNFSe = str
TSBairro = str
TSCAEPF = str
TSCEP = str
TSCNPJ = str
TSCPF = str
TSCategVeic = str
TSCategoriaServico = str
TSChaveNFSe = str
TSChaveNFe = str
TSCidade = str
TSCodAcessoPed = str
TSCodAutorManifestacao = str
TSCodCIB = str
TSCodContrato = str
TSCodJustAnaliseFiscalCanc = str
TSCodJustAnaliseFiscalCancDef = str
TSCodJustAnaliseFiscalCancIndef = str
TSCodJustCanc = str
TSCodJustSubst = str
TSCodMoeda = str
TSCodMotivoRejeicao = str
TSCodMunIBGE = str
TSCodNBS = str
TSCodNaoNIF = str
TSCodObra = str
TSCodPaisISO = str
TSCodTribNac = str
TSCodVerificacao = str
TSCodigoEndPostal = str
TSCodigoEventoNFSe = str
TSCodigoInternoContribuinte = str
TSComplementoEndereco = str
TSDRT = str
TSData = str
TSDateTimeUTC = str
TSDec15V2 = str
TSDec1V2 = str
TSDec2V2 = str
TSDec3V2 = str
TSDesc1000 = str
TSDesc150 = str
TSDesc2000 = str
TSDesc255 = str
TSDesc40 = str
TSDesc500 = str
TSDesc600 = str
TSDescInfCompl = str
TSDescOutDedRed = str
TSEmail = str
TSEmitenteDPS = str
TSEnderCompletoExt = str
TSEnvMDIC = str
TSEstadoProvRegiao = str
TSExtensaoTotal = str
TSIDDPS = str
TSIDEvento = str
TSIDNFSe = str
TSIDNumEvento = str
TSIDPedRegEvt = str
TSIdeDedRed = str
TSIdeEvento = str
TSInscImobFisc = str
TSInscMun = str
TSLogradouro = str
TSMecAFComExPrest = str
TSMecAFComExToma = str
TSModoPrestacao = str
TSMotivo = str
TSMotivoEmisTI = str
TSMotivoSituacaoCadastroContribuinte = str
TSMovTempBens = str
TSNDFSe = str
TSNIF = str
TSNNFSe = str
TSNomeFantasia = str
TSNomeRazaoSocial = str
TSNum14Dig = str
TSNum15Dig = str
TSNum3Dig = str
TSNum7Dig = str
TSNumBeneficioMunicipal = str
TSNumDFe = str
TSNumDPS = str
TSNumDocImport = str
TSNumEixos = str
TSNumProcAdmAnaliseFiscalCanc = str
TSNumProcExigSuspensa = str
TSNumProcesso = str
TSNumRegExport = str
TSNumeroEndereco = str
TSNumeroPostes = str
TSOpConsumServ = str
TSOpExigSuspensa = str
TSOpSNLimUltrap = str
TSOpSimpNac = str
TSPlaca = str
TSProcEmissao = str
TSRTCChaveDFe = str
TSRTCCodClassTrib = str
TSRTCCodCredPres = str
TSRTCCodIndOp = str
TSRTCCodSitTrib = str
TSRTCFinNFSe = str
TSRTCIndDest = str
TSRTCIndFinal = str
TSRTCTipoChaveDFe = str
TSRTCTpEnteGov = str
TSRTCTpOper = str
TSRTCTpReeRepRes = str
TSRegEspTrib = str
TSRegimeApuracaoSimpNac = str
TSRodagem = str
TSSentido = str
TSSerieDPS = str
TSSerieNFNFS = str
TSSituacaoCadastroContribuinte = str
TSSituacaoEmissaoNFSe = str
TSString = str
TSStringComQuebraDeLinha = str
TSTelefone = str
TSTipoAmbiente = str
TSTipoCST = str
TSTipoEmissao = str
TSTipoImunidadeISSQN = str
TSTipoIndTotTrib = str
TSTipoRetISSQN = str
TSTipoRetPISCOFINS = str
TSTribISSQN = str
TSUF = str
TSVerAplic = str
TSVincPrest = str
TStat = str
TVerNFSe = str

@dataclass(kw_only=True, slots=True)
class CanonicalizationMethodType:
    Algorithm: AnyURI = field(metadata={"xml": "Algorithm,attr"})
    InnerXML: str = field(metadata={"xml": ",innerxml"})
CryptoBinary = str

@dataclass(kw_only=True, slots=True)
class DSAKeyValueType:
    P: CryptoBinary | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# P,omitempty"})
    Q: CryptoBinary | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Q,omitempty"})
    G: CryptoBinary | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# G,omitempty"})
    Y: CryptoBinary = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Y"})
    J: CryptoBinary | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# J,omitempty"})
    Seed: CryptoBinary | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Seed,omitempty"})
    PgenCounter: CryptoBinary | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# PgenCounter,omitempty"})

@dataclass(kw_only=True, slots=True)
class DigestMethodType:
    Algorithm: AnyURI = field(metadata={"xml": "Algorithm,attr"})
    InnerXML: str = field(metadata={"xml": ",innerxml"})
DigestValueType = str
HMACOutputLengthType = str

@dataclass(kw_only=True, slots=True)
class KeyInfoType:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    InnerXML: str = field(metadata={"xml": ",innerxml"})

@dataclass(kw_only=True, slots=True)
class KeyValueType:
    InnerXML: str = field(metadata={"xml": ",innerxml"})

@dataclass(kw_only=True, slots=True)
class ManifestType:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    Reference: list[ReferenceType] = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Reference,omitempty"})

@dataclass(kw_only=True, slots=True)
class ObjectType:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    MimeType: String | None = field(default=None, metadata={"xml": "MimeType,attr,omitempty"})
    Encoding: AnyURI | None = field(default=None, metadata={"xml": "Encoding,attr,omitempty"})
    InnerXML: str = field(metadata={"xml": ",innerxml"})

@dataclass(kw_only=True, slots=True)
class PGPDataType:
    InnerXML: str = field(metadata={"xml": ",innerxml"})

@dataclass(kw_only=True, slots=True)
class RSAKeyValueType:
    Modulus: CryptoBinary = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Modulus"})
    Exponent: CryptoBinary = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Exponent"})

@dataclass(kw_only=True, slots=True)
class ReferenceType:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    URI: AnyURI | None = field(default=None, metadata={"xml": "URI,attr,omitempty"})
    TypeField: AnyURI | None = field(default=None, metadata={"xml": "Type,attr,omitempty"})
    Transforms: TransformsType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Transforms,omitempty"})
    DigestMethod: DigestMethodType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# DigestMethod"})
    DigestValue: DigestValueType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# DigestValue"})

@dataclass(kw_only=True, slots=True)
class RetrievalMethodType:
    URI: AnyURI | None = field(default=None, metadata={"xml": "URI,attr,omitempty"})
    TypeField: AnyURI | None = field(default=None, metadata={"xml": "Type,attr,omitempty"})
    Transforms: TransformsType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Transforms,omitempty"})

@dataclass(kw_only=True, slots=True)
class SPKIDataType:
    InnerXML: str = field(metadata={"xml": ",innerxml"})

@dataclass(kw_only=True, slots=True)
class SignatureMethodType:
    Algorithm: AnyURI = field(metadata={"xml": "Algorithm,attr"})
    InnerXML: str = field(metadata={"xml": ",innerxml"})

@dataclass(kw_only=True, slots=True)
class SignaturePropertiesType:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    SignatureProperty: list[SignaturePropertyType] = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# SignatureProperty,omitempty"})

@dataclass(kw_only=True, slots=True)
class SignaturePropertyType:
    Target: AnyURI = field(metadata={"xml": "Target,attr"})
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    InnerXML: str = field(metadata={"xml": ",innerxml"})

@dataclass(kw_only=True, slots=True)
class SignatureType:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    SignedInfo: SignedInfoType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# SignedInfo"})
    SignatureValue: SignatureValueType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# SignatureValue"})
    KeyInfo: KeyInfoType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# KeyInfo,omitempty"})
    Object: list[ObjectType] = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Object,omitempty"})

@dataclass(kw_only=True, slots=True)
class SignatureValueType:
    Value: Base64Binary = field(metadata={"xml": ",chardata"})
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})

@dataclass(kw_only=True, slots=True)
class SignedInfoType:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    CanonicalizationMethod: CanonicalizationMethodType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod"})
    SignatureMethod: SignatureMethodType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# SignatureMethod"})
    Reference: list[ReferenceType] = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Reference,omitempty"})

@dataclass(kw_only=True, slots=True)
class TransformType:
    Algorithm: AnyURI = field(metadata={"xml": "Algorithm,attr"})
    InnerXML: str = field(metadata={"xml": ",innerxml"})

@dataclass(kw_only=True, slots=True)
class TransformsType:
    Transform: list[TransformType] = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Transform,omitempty"})

@dataclass(kw_only=True, slots=True)
class X509DataType:
    InnerXML: str = field(metadata={"xml": ",innerxml"})

@dataclass(kw_only=True, slots=True)
class X509IssuerSerialType:
    X509IssuerName: String = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# X509IssuerName"})
    X509SerialNumber: Integer = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# X509SerialNumber"})
ID = str
AnyURI = str
Base64Binary = str
Date = str
Integer = str
String = str

@dataclass(kw_only=True, slots=True)
class PedRegEvento:
    XMLName: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pedRegEvento"})
    Content: TCPedRegEvt = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class CanonicalizationMethod:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod"})
    Content: CanonicalizationMethodType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class DSAKeyValue:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# DSAKeyValue"})
    Content: DSAKeyValueType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class DigestMethod:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# DigestMethod"})
    Content: DigestMethodType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class DigestValue:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# DigestValue"})
    Value: DigestValueType = field(metadata={"xml": ",chardata"})

@dataclass(kw_only=True, slots=True)
class KeyInfo:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# KeyInfo"})
    Content: KeyInfoType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class KeyName:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# KeyName"})
    Value: String = field(metadata={"xml": ",chardata"})

@dataclass(kw_only=True, slots=True)
class KeyValue:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# KeyValue"})
    Content: KeyValueType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Manifest:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Manifest"})
    Content: ManifestType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class MgmtData:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# MgmtData"})
    Value: String = field(metadata={"xml": ",chardata"})

@dataclass(kw_only=True, slots=True)
class Object:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Object"})
    Content: ObjectType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class PGPData:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# PGPData"})
    Content: PGPDataType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class RSAKeyValue:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# RSAKeyValue"})
    Content: RSAKeyValueType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Reference:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Reference"})
    Content: ReferenceType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class RetrievalMethod:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# RetrievalMethod"})
    Content: RetrievalMethodType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class SPKIData:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# SPKIData"})
    Content: SPKIDataType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class SignatureMethod:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# SignatureMethod"})
    Content: SignatureMethodType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class SignatureProperties:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# SignatureProperties"})
    Content: SignaturePropertiesType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class SignatureProperty:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# SignatureProperty"})
    Content: SignaturePropertyType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class SignatureValue:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# SignatureValue"})
    Content: SignatureValueType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class SignedInfo:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# SignedInfo"})
    Content: SignedInfoType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Transform:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Transform"})
    Content: TransformType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Transforms:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Transforms"})
    Content: TransformsType = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class X509Data:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# X509Data"})
    Content: X509DataType = field(metadata={"xml": ""})
