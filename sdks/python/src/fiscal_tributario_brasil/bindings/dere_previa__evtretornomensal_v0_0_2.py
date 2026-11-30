from __future__ import annotations
from dataclasses import dataclass, field

@dataclass(kw_only=True, slots=True)
class RawElement:
    __fiscal_raw_xml__ = True
    XmlName: str
    Attrs: list[tuple[str, str]]
    InnerXML: str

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
Integer = str
String = str

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalIdeContrib:
    NrInsc: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrInsc"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalIdeStatusOcorrencias:
    Codigo: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codigo"})
    Descricao: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 descricao"})
    Tipo: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 tipo"})
    Localizacao: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 localizacao,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalIdeStatus:
    CdRetorno: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 cdRetorno"})
    DescRetorno: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 descRetorno"})
    Ocorrencias: list[DeREContentEvtRetornoMensalIdeStatusOcorrencias] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 ocorrencias,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoRecEv:
    NrRecibo: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrRecibo,omitempty"})
    SeqEvento: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 seqEvento,omitempty"})
    ProtocoloLote: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 protocoloLote,omitempty"})
    DhRecepcao: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 dhRecepcao"})
    DhProcess: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 dhProcess"})
    TpEv: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 tpEv"})
    Hash: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 hash"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoIdePeriodo:
    PerApur: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perApur"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoAdic:
    NrReciboBalancete: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrReciboBalancete"})
    NrReciboAplicFin: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrReciboAplicFin,omitempty"})
    NrReciboRelDedu: list[str] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrReciboRelDedu,omitempty"})
    NrReciboOperTitPub: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrReciboOperTitPub,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGCoeficientes:
    PRateioDespCapt: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pRateioDespCapt,omitempty"})
    PRevDedAtoCoop: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pRevDedAtoCoop,omitempty"})
    PExportIaV: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportIaV,omitempty"})
    PExportVI: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportVI,omitempty"})
    PExportIX: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportIX,omitempty"})
    PExportXI: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportXI,omitempty"})
    PExportXIII: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportXIII,omitempty"})
    PExportXIV: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportXIV,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCIBS:
    VBCIBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCIBS"})
    VBCNIBS: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNIBS,omitempty"})
    VDedBCN: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty"})
    VBCApurIBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurIBS"})
    PIBSMun: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSMun"})
    VIBSMun: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun"})
    PIBSUF: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSUF"})
    VIBSUF: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF"})
    PIBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBS"})
    VIBSTot: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCCBS:
    VBCCBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCCBS"})
    VBCNCBS: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNCBS,omitempty"})
    VDedBCN: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty"})
    VBCApurCBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurCBS"})
    PCBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pCBS"})
    VCBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBSDetBCN:
    CodBCN: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN"})
    PerOrigem: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem"})
    VOrigemIni: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni"})
    VSaldoAnt: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt"})
    VUtilPer: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer"})
    VSaldoFinal: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBS:
    CodBCNRaiz: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz"})
    VSaldoAnt: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt"})
    VUtilPer: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer"})
    VSaldoFinal: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal"})
    QtdOrigens: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens"})
    DetBCN: list[DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBSDetBCN] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBSDetBCN:
    CodBCN: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN"})
    PerOrigem: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem"})
    VOrigemIni: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni"})
    VSaldoAnt: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt"})
    VUtilPer: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer"})
    VSaldoFinal: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBS:
    CodBCNRaiz: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz"})
    VSaldoAnt: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt"})
    VUtilPer: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer"})
    VSaldoFinal: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal"})
    QtdOrigens: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens"})
    DetBCN: list[DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBSDetBCN] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCN:
    GBCNIBS: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBS = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNIBS"})
    GBCNCBS: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBS = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNCBS"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBC:
    CodBC: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBC"})
    XDetBC: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 xDetBC"})
    GCoeficientes: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGCoeficientes | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gCoeficientes,omitempty"})
    MemoriaCalculo: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 memoriaCalculo"})
    GBCIBS: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCIBS = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCIBS"})
    GBCCBS: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCCBS = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCCBS"})
    InfoBCN: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCN | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoBCN,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroTotalTributos:
    VIBSMun: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun"})
    VIBSUF: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF"})
    VIBSTot: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot"})
    VCBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiro:
    DetBC: list[DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBC] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBC,omitempty"})
    TotalTributos: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroTotalTributos = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 totalTributos"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCIBS:
    VBCIBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCIBS"})
    VBCNIBS: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNIBS,omitempty"})
    VDedBCN: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty"})
    VBCApurIBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurIBS"})
    PIBSMun: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSMun"})
    VIBSMun: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun"})
    PIBSUF: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSUF"})
    VIBSUF: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF"})
    PIBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBS"})
    VIBSTot: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCCBS:
    VBCCBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCCBS"})
    VBCNCBS: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNCBS,omitempty"})
    VDedBCN: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty"})
    VBCApurCBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurCBS"})
    PCBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pCBS"})
    VCBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBSDetBCN:
    CodBCN: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN"})
    PerOrigem: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem"})
    VOrigemIni: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni"})
    VSaldoAnt: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt"})
    VUtilPer: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer"})
    VSaldoFinal: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBS:
    CodBCNRaiz: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz"})
    VSaldoAnt: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt"})
    VUtilPer: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer"})
    VSaldoFinal: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal"})
    QtdOrigens: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens"})
    DetBCN: list[DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBSDetBCN] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBSDetBCN:
    CodBCN: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN"})
    PerOrigem: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem"})
    VOrigemIni: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni"})
    VSaldoAnt: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt"})
    VUtilPer: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer"})
    VSaldoFinal: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBS:
    CodBCNRaiz: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz"})
    VSaldoAnt: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt"})
    VUtilPer: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer"})
    VSaldoFinal: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal"})
    QtdOrigens: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens"})
    DetBCN: list[DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBSDetBCN] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCN:
    GBCNIBS: DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBS = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNIBS"})
    GBCNCBS: DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBS = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNCBS"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBC:
    CodBC: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBC"})
    XDetBC: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 xDetBC"})
    MemoriaCalculo: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 memoriaCalculo"})
    GBCIBS: DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCIBS = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCIBS"})
    GBCCBS: DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCCBS = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCCBS"})
    InfoBCN: DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCN | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoBCN,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeTotalTributos:
    VIBSMun: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun"})
    VIBSUF: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF"})
    VIBSTot: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot"})
    VCBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotSaude:
    DetBC: list[DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBC] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBC,omitempty"})
    TotalTributos: DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeTotalTributos = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 totalTributos"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGCoeficientes:
    PExportProg: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportProg,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIBS:
    VBCIBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCIBS"})
    VBCNIBS: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNIBS,omitempty"})
    VDedBCN: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty"})
    VBCApurIBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurIBS"})
    PIBSMun: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSMun"})
    VIBSMun: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun"})
    PIBSUF: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSUF"})
    VIBSUF: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF"})
    PIBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBS"})
    VIBSTot: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCCBS:
    VBCCBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCCBS"})
    VBCNCBS: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNCBS,omitempty"})
    VDedBCN: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty"})
    VBCApurCBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurCBS"})
    PCBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pCBS"})
    VCBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIS:
    VBCIS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCIS"})
    VBCApurIS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurIS"})
    PIS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIS"})
    VIS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIS"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBSDetBCN:
    CodBCN: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN"})
    PerOrigem: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem"})
    VOrigemIni: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni"})
    VSaldoAnt: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt"})
    VUtilPer: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer"})
    VSaldoFinal: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBS:
    CodBCNRaiz: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz"})
    VSaldoAnt: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt"})
    VUtilPer: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer"})
    VSaldoFinal: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal"})
    QtdOrigens: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens"})
    DetBCN: list[DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBSDetBCN] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBSDetBCN:
    CodBCN: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN"})
    PerOrigem: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem"})
    VOrigemIni: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni"})
    VSaldoAnt: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt"})
    VUtilPer: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer"})
    VSaldoFinal: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBS:
    CodBCNRaiz: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz"})
    VSaldoAnt: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt"})
    VUtilPer: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer"})
    VSaldoFinal: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal"})
    QtdOrigens: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens"})
    DetBCN: list[DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBSDetBCN] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCN:
    GBCNIBS: DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBS = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNIBS"})
    GBCNCBS: DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBS = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNCBS"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBC:
    CodBC: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBC"})
    XDetBC: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 xDetBC"})
    GCoeficientes: DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGCoeficientes | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gCoeficientes,omitempty"})
    MemoriaCalculo: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 memoriaCalculo"})
    GBCIBS: DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIBS = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCIBS"})
    GBCCBS: DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCCBS = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCCBS"})
    GBCIS: DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIS = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCIS"})
    InfoBCN: DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCN | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoBCN,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotProgTotalTributos:
    VIS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIS"})
    VIBSMun: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun"})
    VIBSUF: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF"})
    VIBSTot: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot"})
    VCBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoInfoTotProg:
    DetBC: list[DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBC] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBC,omitempty"})
    TotalTributos: DeREContentEvtRetornoMensalInfoEventoInfoTotProgTotalTributos = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 totalTributos"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEventoTotalTributosGeral:
    VIS: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIS,omitempty"})
    VIBSMun: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun"})
    VIBSUF: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF"})
    VIBSTot: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot"})
    VCBS: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensalInfoEvento:
    IdePeriodo: DeREContentEvtRetornoMensalInfoEventoIdePeriodo = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 idePeriodo"})
    InfoAdic: DeREContentEvtRetornoMensalInfoEventoInfoAdic = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoAdic"})
    InfoTotFinanceiro: DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiro | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoTotFinanceiro,omitempty"})
    InfoTotSaude: DeREContentEvtRetornoMensalInfoEventoInfoTotSaude | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoTotSaude,omitempty"})
    InfoTotProg: DeREContentEvtRetornoMensalInfoEventoInfoTotProg | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoTotProg,omitempty"})
    TotalTributosGeral: DeREContentEvtRetornoMensalInfoEventoTotalTributosGeral = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 totalTributosGeral"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoMensal:
    ID: str = field(metadata={"xml": "id,attr"})
    IdeContrib: DeREContentEvtRetornoMensalIdeContrib = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 ideContrib"})
    IdeStatus: DeREContentEvtRetornoMensalIdeStatus = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 ideStatus"})
    InfoRecEv: DeREContentEvtRetornoMensalInfoRecEv = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoRecEv"})
    InfoEvento: DeREContentEvtRetornoMensalInfoEvento | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoEvento,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContent:
    EvtRetornoMensal: DeREContentEvtRetornoMensal = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 evtRetornoMensal"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})

@dataclass(kw_only=True, slots=True)
class DeRE:
    XMLName: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 DeRE"})
    Content: DeREContent = field(metadata={"xml": ""})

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
