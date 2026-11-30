from __future__ import annotations
from dataclasses import dataclass, field

@dataclass(kw_only=True, slots=True)
class RawElement:
    __fiscal_raw_xml__ = True
    XmlName: str
    Attrs: list[tuple[str, str]]
    InnerXML: str

@dataclass(kw_only=True, slots=True)
class TCEventoVia:
    Versao: TSVerNFSeVia = field(metadata={"xml": "versao,attr"})
    InfEventoVia: TCInfEventoVia = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia infEventoVia"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})

@dataclass(kw_only=True, slots=True)
class TCEventoViaProc:
    Evento: TCEventoVia = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia evento"})
    ProtEventoVia: TCInfProtEventoVia = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia protEventoVia"})

@dataclass(kw_only=True, slots=True)
class TCInfEventoVia:
    ID: TSIDEvento = field(metadata={"xml": "id,attr"})
    TpAmb: TSTipoAmbiente = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia tpAmb"})
    VerAplic: TSVersaoEmissor = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia verAplic"})
    DhEvento: TSDateTimeUTC = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia dhEvento"})
    ChNFSeVia: TSChaveNFSeVia = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia chNFSeVia"})
    NSeqEvento: TSNum3Dig = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia nSeqEvento"})
    E101101: TE101101 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia e101101,omitempty"})
    E105102: TE105102 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia e105102,omitempty"})
    E203202: TE203202 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia e203202,omitempty"})
    E203204: TE203204 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia e203204,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCInfProtEventoVia:
    InfProt: TCProtEventoVia = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia infProt"})

@dataclass(kw_only=True, slots=True)
class TCProtEventoVia:
    TpAmb: TSTipoAmbiente = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia tpAmb"})
    VerAplic: TSVersaoEmissor = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia verAplic"})
    ChNFSeVia: TSChaveNFSeVia = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia chNFSeVia"})
    TpEventoVia: TSTipoEventoVia = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia tpEventoVia"})
    NSeqEvento: TSNum3Dig = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia nSeqEvento"})
    DhRecbto: TSDateTimeUTC = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia dhRecbto"})
    NProt: TSNumProtocolo = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia nProt"})

@dataclass(kw_only=True, slots=True)
class TE101101:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia xDesc"})
    CMotivo: TSCodJustCanc = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia cMotivo"})
    XMotivo: TSMotivo = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia xMotivo"})

@dataclass(kw_only=True, slots=True)
class TE105102:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia xDesc"})
    CMotivo: TSCodJustSubst = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia cMotivo"})
    XMotivo: TSMotivo | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia xMotivo,omitempty"})
    ChSubstituta: TSChaveNFSeVia = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia chSubstituta"})

@dataclass(kw_only=True, slots=True)
class TE203202:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia xDesc"})
    TpNi: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia tpNi"})
    CNPJCPF: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia CNPJCPF"})
    XRazaoSocial: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia xRazaoSocial"})

@dataclass(kw_only=True, slots=True)
class TE203204:
    XDesc: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia xDesc"})
    TpNi: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia tpNi"})
    CNPJCPF: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia CNPJCPF"})
    XRazaoSocial: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia xRazaoSocial"})
    CCodMotivoRejeicao: TSCodMotivoRejeicaoManif = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia cCodMotivoRejeicao"})
    XMotivoRejeita: str | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia xMotivoRejeita,omitempty"})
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
TSTipoEventoVia = str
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
class EventoViaProc:
    XMLName: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfsevia eventoViaProc"})
    Content: TCEventoViaProc = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
