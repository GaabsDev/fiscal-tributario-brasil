from __future__ import annotations
from dataclasses import dataclass, field

@dataclass(kw_only=True, slots=True)
class RawElement:
    __fiscal_raw_xml__ = True
    XmlName: str
    Attrs: list[tuple[str, str]]
    InnerXML: str

@dataclass(kw_only=True, slots=True)
class TCAtvEvento:
    Desc: TSDesc255 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse desc"})
    DtIni: Date = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse dtIni"})
    DtFim: Date = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse dtFim"})
    ID: TSIdeEvento | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse id,omitempty"})
    End: TCEnderecoSimples | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse end,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCBeneficioMunicipal:
    TpBM: TSOpTipoBM = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tpBM"})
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
    CEndPost: TSCodigoEndPostal = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cEndPost"})
    XLgr: TSLogradouro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xLgr"})
    Nro: TSNumeroEndereco = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nro"})
    XCpl: TSComplementoEndereco | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xCpl,omitempty"})
    XBairro: TSBairro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xBairro"})
    XCidade: TSCidade = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xCidade"})
    XEstProvReg: TSEstadoProvRegiao = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xEstProvReg"})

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
class TCExploracaoRodoviaria:
    CategVeic: TSCategVeic = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse categVeic"})
    NEixos: TSNumEixos = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nEixos"})
    Rodagem: TSRodagem = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse rodagem"})
    Sentido: TSSentido = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse sentido"})
    Placa: TSPlaca = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse placa"})
    CodAcessoPed: TSCodAcessoPed = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse codAcessoPed"})
    CodContrato: TSCodContrato = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse codContrato"})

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
    CLocEmi: TSCodMunIBGE = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cLocEmi"})
    Subst: TCSubstituicao | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse subst,omitempty"})
    Prest: TCInfoPrestador = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse prest"})
    Toma: TCInfoPessoa | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse toma,omitempty"})
    Interm: TCInfoPessoa | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse interm,omitempty"})
    Serv: TCServ = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse serv"})
    Valores: TCInfoValores = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse valores"})

@dataclass(kw_only=True, slots=True)
class TCInfEvento:
    ID: TSIDEvento = field(metadata={"xml": "Id,attr"})
    VerAplic: TSVerAplic | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse verAplic,omitempty"})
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
    DPS: TCDPS = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse DPS"})

@dataclass(kw_only=True, slots=True)
class TCInfPedReg:
    ID: TSIDPedRefEvt = field(metadata={"xml": "Id,attr"})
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
    XInfComp: TSDescInfCompl | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xInfComp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCInfoDedRed:
    PDR: TSDec3V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pDR,omitempty"})
    VDR: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vDR,omitempty"})
    Documentos: TCListaDocDedRed | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse documentos,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCInfoEventoAnulacaoRejeicao:
    CPFAgTrib: TSCPF = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse CPFAgTrib"})
    IDEvManifRej: TSIDNumEvento = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse idEvManifRej"})
    XMotivo: TSMotivo = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xMotivo"})

@dataclass(kw_only=True, slots=True)
class TCInfoEventoRejeicao:
    CMotivo: TSCodMotivoRejeicao = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cMotivo"})
    XMotivo: TSMotivo | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCInfoObra:
    CObra: TSCodObra | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cObra,omitempty"})
    InscImobFisc: TSInscImobFisc | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse inscImobFisc,omitempty"})
    End: TCEnderecoSimples | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse end,omitempty"})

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
class TCListaEventos:
    CodEvento: list[TSCodigoEventoNFSe] = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse codEvento,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCLocPrest:
    CLocPrestacao: TSCodMunIBGE | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cLocPrestacao,omitempty"})
    CPaisPrestacao: TSCodPaisISO | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cPaisPrestacao,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCLocacaoSublocacao:
    Categ: TSCategoriaServico = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse categ"})
    Objeto: TCObjetoLocacao = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse objeto"})
    Extensao: TSExtensaoTotal = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse extensao"})
    NPostes: TSNumeroPostes = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse nPostes"})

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
class TCRegTrib:
    OpSimpNac: TSOpSimpNac = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse opSimpNac"})
    RegApTribSN: TSRegimeApuracaoSimpNac | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse regApTribSN,omitempty"})
    RegEspTrib: TSRegEspTrib = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse regEspTrib"})

@dataclass(kw_only=True, slots=True)
class TCServ:
    LocPrest: TCLocPrest = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse locPrest"})
    CServ: TCCServ = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse cServ"})
    ComExt: TCComExterior | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse comExt,omitempty"})
    Lsadppu: TCLocacaoSublocacao | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse lsadppu,omitempty"})
    Obra: TCInfoObra | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse obra,omitempty"})
    AtvEvento: TCAtvEvento | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse atvEvento,omitempty"})
    ExplRod: TCExploracaoRodoviaria | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse explRod,omitempty"})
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
    BM: TCBeneficioMunicipal | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse BM,omitempty"})
    ExigSusp: TCExigSuspensa | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse exigSusp,omitempty"})
    TpImunidade: TSTipoImunidadeISSQN | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tpImunidade,omitempty"})
    PAliq: TSDec1V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pAliq,omitempty"})
    TpRetISSQN: TSTipoRetISSQN = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tpRetISSQN"})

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
    TpBM: TSDesc40 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse tpBM,omitempty"})
    VCalcBM: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vCalcBM,omitempty"})
    VBC: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vBC,omitempty"})
    PAliqAplic: TSDec1V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pAliqAplic,omitempty"})
    VISSQN: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vISSQN,omitempty"})
    VTotalRet: TSDec15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vTotalRet,omitempty"})
    VLiq: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse vLiq"})
    XOutInf: TSDesc2000 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xOutInf,omitempty"})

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
    InfRej: TCInfoEventoRejeicao = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse infRej"})

@dataclass(kw_only=True, slots=True)
class TE203202:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})

@dataclass(kw_only=True, slots=True)
class TE203206:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})
    InfRej: TCInfoEventoRejeicao = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse infRej"})

@dataclass(kw_only=True, slots=True)
class TE204203:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})

@dataclass(kw_only=True, slots=True)
class TE204207:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})
    InfRej: TCInfoEventoRejeicao = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse infRej"})

@dataclass(kw_only=True, slots=True)
class TE205204:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})

@dataclass(kw_only=True, slots=True)
class TE205208:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xDesc"})
    InfAnRej: TCInfoEventoAnulacaoRejeicao = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse infAnRej"})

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
    XMotivo: TSMotivo = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse xMotivo"})
    CodEvento: TSCodigoEventoNFSe = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse codEvento"})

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
TSDataCNC = str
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
TSDesc600 = str
TSDescInfCompl = str
TSDescOutDedRed = str
TSEmail = str
TSEmitenteDPS = str
TSEnderCompletoExt = str
TSEnvMDIC = str
TSEstadoProvRegiao = str
TSExtensaoTotal = str
TSIDCNC = str
TSIDDPS = str
TSIDEvento = str
TSIDNFSe = str
TSIDNumEvento = str
TSIDPedRefEvt = str
TSIdeDedRed = str
TSIdeEvento = str
TSInscImobFisc = str
TSInscMun = str
TSLogradouro = str
TSMecAFComExPrest = str
TSMecAFComExToma = str
TSModoPrestacao = str
TSMotivo = str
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
TSOpTipoBM = str
TSPlaca = str
TSProcEmissao = str
TSRegEspTrib = str
TSRegimeApuracaoSimpNac = str
TSRodagem = str
TSSentido = str
TSSerieDPS = str
TSSerieNFNFS = str
TSSituacaoCadastroContribuinte = str
TSSituacaoCadastroContribuinteCNC = str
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
DigestValueType = str

@dataclass(kw_only=True, slots=True)
class KeyInfoType:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    X509Data: X509DataType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# X509Data"})

@dataclass(kw_only=True, slots=True)
class ReferenceTypeDigestMethod:
    Algorithm: AnyURI = field(metadata={"xml": "Algorithm,attr"})

@dataclass(kw_only=True, slots=True)
class ReferenceType:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    URI: str = field(metadata={"xml": "URI,attr"})
    TypeField: AnyURI | None = field(default=None, metadata={"xml": "Type,attr,omitempty"})
    Transforms: TransformsType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Transforms"})
    DigestMethod: ReferenceTypeDigestMethod = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# DigestMethod"})
    DigestValue: DigestValueType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# DigestValue"})

@dataclass(kw_only=True, slots=True)
class SignatureType:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    SignedInfo: SignedInfoType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# SignedInfo"})
    SignatureValue: SignatureValueType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# SignatureValue"})
    KeyInfo: KeyInfoType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# KeyInfo"})

@dataclass(kw_only=True, slots=True)
class SignatureValueType:
    Value: Base64Binary = field(metadata={"xml": ",chardata"})
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})

@dataclass(kw_only=True, slots=True)
class SignedInfoTypeCanonicalizationMethod:
    Algorithm: AnyURI = field(metadata={"xml": "Algorithm,attr"})

@dataclass(kw_only=True, slots=True)
class SignedInfoTypeSignatureMethod:
    Algorithm: AnyURI = field(metadata={"xml": "Algorithm,attr"})

@dataclass(kw_only=True, slots=True)
class SignedInfoType:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    CanonicalizationMethod: SignedInfoTypeCanonicalizationMethod = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod"})
    SignatureMethod: SignedInfoTypeSignatureMethod = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# SignatureMethod"})
    Reference: ReferenceType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Reference"})
TTransformURI = str

@dataclass(kw_only=True, slots=True)
class TransformType:
    Algorithm: TTransformURI = field(metadata={"xml": "Algorithm,attr"})
    XPath: list[String] = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# XPath,omitempty"})

@dataclass(kw_only=True, slots=True)
class TransformsType:
    Transform: list[TransformType] = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Transform,omitempty"})

@dataclass(kw_only=True, slots=True)
class X509DataType:
    X509Certificate: Base64Binary = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# X509Certificate"})
ID = str
AnyURI = str
Base64Binary = str
Date = str
String = str

@dataclass(kw_only=True, slots=True)
class PedRegEvento:
    XMLName: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfse pedRegEvento"})
    Content: TCPedRegEvt = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
