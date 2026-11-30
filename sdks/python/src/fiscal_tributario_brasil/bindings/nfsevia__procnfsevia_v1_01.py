from __future__ import annotations
from dataclasses import dataclass, field

@dataclass(kw_only=True, slots=True)
class RawElement:
    __fiscal_raw_xml__ = True
    XmlName: str
    Attrs: list[tuple[str, str]]
    InnerXML: str

@dataclass(kw_only=True, slots=True)
class TCCBS:
    PAliq: TSPercCBSDesc2V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia pAliq"})
    VCBS: TSValorCBSDesc15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia vCBS"})

@dataclass(kw_only=True, slots=True)
class TCDescCondIncond:
    VDescIncond: TSDescIncondDesc15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia vDescIncond,omitempty"})
    VDescCond: TSDescCondDesc15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia vDescCond,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCExigSusp:
    TpSusp: TSOpExigSuspensa = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia tpSusp"})
    NProcesso: TSNumProcExigSuspensa = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia nProcesso"})

@dataclass(kw_only=True, slots=True)
class TCExplVia:
    CategVeic: TSCategoriaVeiculo = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia categVeic"})
    Sentido: TSSentido = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia sentido"})
    Placa: TSPlaca = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia placa"})
    CodAcessoPed: TSCodAcessoPedagio = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia codAcessoPed"})
    ModPassagem: TSModPassagem = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia modPassagem"})
    CodContrato: TSCodContrato = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia codContrato"})
    XInfComp: TSDesc2000 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia xInfComp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCFornec:
    CNPJ: TSCNPJFornec = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia CNPJ"})
    XNome: TSNomeFornecDesc150 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia xNome,omitempty"})
    CMun: TSMunFornec = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia cMun"})

@dataclass(kw_only=True, slots=True)
class TCGIBS:
    VIBSTot: TSIBSTotDesc15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia vIBSTot"})
    UF: TCIBSUF = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia uf"})
    Mun: TCIBSMun = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia mun"})

@dataclass(kw_only=True, slots=True)
class TCIBSCBS:
    CST: TSCodCST = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia CST"})
    CClassTrib: TSCodClassTrib = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia cClassTrib"})
    CIndOp: TSIndOperacao = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia cIndOp"})
    VBC: TSBCIBSCBSDesc15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia vBC"})
    VLiq: TSLiqIBSCBSDesc15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia vLiq"})
    VTotNF: TSTotNFIBSCBSDesc15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia vTotNF"})
    GIBS: TCGIBS = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia gIBS"})
    GCBS: TCCBS = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia gCBS"})

@dataclass(kw_only=True, slots=True)
class TCIBSMun:
    PAliqEfetMun: TSAliqEfetMunDesc2V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia pAliqEfetMun"})
    VIBSMun: TSValorIBSMunDesc15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TCIBSUF:
    PAliqEfetUF: TSAliqEfetUFDesc2V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia pAliqEfetUF"})
    VIBSUF: TSValorIBSUFDesc15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TCISSQN:
    VBC: TSBCDesc15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia vBC"})
    PAliq: TSAliqDesc2V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia pAliq"})
    VISSQN: TSISSQNDesc15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia vISSQN"})

@dataclass(kw_only=True, slots=True)
class TCInfNFSeVia:
    ID: TSIDNFSeVia = field(metadata={"xml": "id,attr"})
    TpAmb: TSTipoAmbiente = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia tpAmb"})
    VerAplic: TSVersaoEmissor = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia cStat"})
    DhEmi: TSEmissaoDateTimeUTC = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia dhEmi"})
    DhCompet: TSCompetenciaDateTimeUTC = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia dhCompet"})
    Subst: TCSubst | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia subst,omitempty"})
    Fornec: TCFornec = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia fornec"})
    Serv: TCServ = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia serv"})
    Valores: TCValores = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia valores"})

@dataclass(kw_only=True, slots=True)
class TCInfProtNFSeVia:
    InfProt: TCProtNFSeVia = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia infProt"})

@dataclass(kw_only=True, slots=True)
class TCNFSeVia:
    Versao: TSVerNFSeVia = field(metadata={"xml": "versao,attr"})
    InfNFSeVia: TCInfNFSeVia = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia infNFSeVia"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})

@dataclass(kw_only=True, slots=True)
class TCNFSeViaProc:
    NFSeVia: TCNFSeVia = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia NFSeVia"})
    ProtNFSeVia: TCInfProtNFSeVia = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia protNFSeVia"})

@dataclass(kw_only=True, slots=True)
class TCPiscofins:
    CST: TSTipoCST = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia CST"})
    VBCPISCOFINS: TSBCPISCOFINSDesc15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia vBCPisCofins,omitempty"})
    PAliqPIS: TSAliqPISDesc2V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia pAliqPis,omitempty"})
    PAliqCOFINS: TSAliqCOFINSDesc2V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia pAliqCofins,omitempty"})
    VPIS: TSPISDesc15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia vPis,omitempty"})
    VCOFINS: TSCOFINSDesc15V2 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia vCofins,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCProtNFSeVia:
    TpAmb: TSTipoAmbiente = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia tpAmb"})
    VerAplic: TSVersaoEmissor = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia verAplic"})
    ChNFSeVia: TSChaveNFSeVia = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia chNFSeVia"})
    DhRecbto: TSDateTimeUTC = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia dhRecbto"})
    NProt: TSNumProtocolo = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia nProt"})

@dataclass(kw_only=True, slots=True)
class TCServ:
    CLocOper: TSLocOperCodMunIBGE = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia cLocOper"})
    XLocOper: TSLocOperDesc150 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia xLocOper"})
    CPracaEmi: TSPracaEmiCodigo = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia cPracaEmi"})
    XPracaEmi: TSPracaEmiDesc150 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia xPracaEmi"})
    KmPracaEmi: TSKmPracaEmi = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia kmPracaEmi"})
    CLocEmi: TSLocEmiCodMunIBGE = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia cLocEmi"})
    XLocEmi: TSLocEmiDesc150 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia xLocEmi"})
    NNFSeVia: TSNumNFSeVia = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia nNFSeVia"})
    Serie: TSSerie = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia serie"})
    CTribNac: TSCodTribNac = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia cTribNac"})
    CNBS: TSNBS = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia cNBS"})
    ExplVia: TCExplVia = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia explVia"})

@dataclass(kw_only=True, slots=True)
class TCSubst:
    ChSubstda: TSChaveNFSeVia = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia chSubstda"})
    CMotivo: TSMotivoSubstituicao = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia cMotivo"})
    XMotivo: TSDescricaoMotivoSubstituicao | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia xMotivo,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTrib:
    ISSQN: TCISSQN = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia issqn"})
    TribFed: TCTribFed | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia tribFed,omitempty"})
    Ibscbs: TCIBSCBS | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia ibscbs,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTribFed:
    Piscofins: TCPiscofins | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia piscofins,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCValores:
    VServ: TSServDesc15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia vServ"})
    ModPagamento: TSModPagamento = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia modPagamento"})
    VDescCondIncond: TCDescCondIncond | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia vDescCondIncond,omitempty"})
    Trib: TCTrib = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia trib"})
TSAliqCOFINSDesc2V2 = str
TSAliqDesc2V2 = str
TSAliqEfetMunDesc2V2 = str
TSAliqEfetUFDesc2V2 = str
TSAliqPISDesc2V2 = str
TSBCDesc15V2 = str
TSBCIBSCBSDesc15V2 = str
TSBCPISCOFINSDesc15V2 = str
TSCNPJ = str
TSCNPJFornec = str
TSCPF = str
TSCategoriaVeiculo = str
TSChaveNFSeVia = str
TSCodAcessoPedagio = str
TSCodCST = str
TSCodClassTrib = str
TSCodContrato = str
TSCodJustCanc = str
TSCodJustSubst = str
TSCodMotivoRejeicaoManif = str
TSCodMunIBGE = str
TSCodNaoNIF = str
TSCodTribNac = str
TSCOFINSDesc15V2 = str
TSCompetenciaDateTimeUTC = str
TSData = str
TSDateTimeUTC = str
TSDec15V2 = str
TSDec2V2 = str
TSDec3V2 = str
TSDec7V3 = str
TSDec7V6 = str
TSDesc150 = str
TSDesc2000 = str
TSDesc600 = str
TSDescCondDesc15V2 = str
TSDescIncondDesc15V2 = str
TSDescricaoMotivoSubstituicao = str
TSEmissaoDateTimeUTC = str
TSIBSTotDesc15V2 = str
TSISSQNDesc15V2 = str
TSIDEvento = str
TSIDNFSeVia = str
TSIndOperacao = str
TSKmPracaEmi = str
TSLiqIBSCBSDesc15V2 = str
TSLocEmiCodMunIBGE = str
TSLocEmiDesc150 = str
TSLocOperCodMunIBGE = str
TSLocOperDesc150 = str
TSModPagamento = str
TSModPassagem = str
TSMotivo = str
TSMotivoSubstituicao = str
TSMunFornec = str
TSNBS = str
TSNIF = str
TSNomeFornecDesc150 = str
TSNum3Dig = str
TSNumNFSeVia = str
TSNumProcExigSuspensa = str
TSNumProtocolo = str
TSOpExigSuspensa = str
TSPercCBSDesc2V2 = str
TSPISDesc15V2 = str
TSPlaca = str
TSPracaEmiCodigo = str
TSPracaEmiDesc150 = str
TSRetCPDesc15V2 = str
TSRetCSLLDesc15V2 = str
TSRetIRRFDesc15V2 = str
TSRodagem = str
TSSentido = str
TSSerie = str
TSServDesc15V2 = str
TSString = str
TSStringComQuebraDeLinha = str
TSTipoAmbiente = str
TSTipoCST = str
TSTipoRetPISCOFINS = str
TSTotNFIBSCBSDesc15V2 = str
TSTribISSQN = str
TSValorCBSDesc15V2 = str
TSValorIBSMunDesc15V2 = str
TSValorIBSUFDesc15V2 = str
TSVerNFSeVia = str
TSVersaoEmissor = str
TStat = str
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
String = str

@dataclass(kw_only=True, slots=True)
class NFSeViaProc:
    XMLName: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia nfseViaProc"})
    Content: TCNFSeViaProc = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
