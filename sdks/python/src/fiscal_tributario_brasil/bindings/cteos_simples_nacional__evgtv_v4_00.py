from __future__ import annotations
from dataclasses import dataclass, field

@dataclass(kw_only=True, slots=True)
class RawElement:
    __fiscal_raw_xml__ = True
    XmlName: str
    Attrs: list[tuple[str, str]]
    InnerXML: str
TAmb = str
TCOrgaoIBGE = str
TChDFe = str
TCNPJ = str
TCNPJOpc = str
TCodMunIBGE = str
TCodUFIBGE = str
TCPF = str
TCPFVar = str
TData = str
TDateTimeUTC = str
TDec0302 = str
TDec0302Opc = str
TDec03020303 = str
TDec0303 = str
TDec0803 = str
TDec0803Opc = str
TDec0804 = str
TDec0804Opc = str
TDec0906Opc = str
TDec1104 = str
TDec1104Opc = str
TDec1203 = str
TDec1203Opc = str
TDec1204 = str
TDec1204Opc = str
TDec1302 = str
TDec1302Opc = str

@dataclass(kw_only=True, slots=True)
class TEventoInfEventoDetEvento:
    VersaoEvento: str = field(metadata={"xml": "versaoEvento,attr"})
    Any: list[RawElement] = field(metadata={"xml": ",any"})

@dataclass(kw_only=True, slots=True)
class TEventoInfEventoInfSolicNFF:
    XSolic: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xSolic"})

@dataclass(kw_only=True, slots=True)
class TEventoInfEventoInfPAAPAASignature:
    SignatureValue: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte SignatureValue"})
    RSAKeyValue: TRSAKeyValueType = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte RSAKeyValue"})

@dataclass(kw_only=True, slots=True)
class TEventoInfEventoInfPAA:
    CNPJPAA: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJPAA"})
    PAASignature: TEventoInfEventoInfPAAPAASignature = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte PAASignature"})

@dataclass(kw_only=True, slots=True)
class TEventoInfEvento:
    ID: str = field(metadata={"xml": "Id,attr"})
    COrgao: TCOrgaoIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cOrgao"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpAmb"})
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})
    ChCTe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chCTe"})
    DhEvento: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dhEvento"})
    TpEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpEvento"})
    NSeqEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nSeqEvento"})
    DetEvento: TEventoInfEventoDetEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte detEvento"})
    InfSolicNFF: TEventoInfEventoInfSolicNFF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infSolicNFF,omitempty"})
    InfPAA: TEventoInfEventoInfPAA | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infPAA,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEvento:
    Versao: TVerEvento = field(metadata={"xml": "versao,attr"})
    InfEvento: TEventoInfEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infEvento"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
TFone = str
TIPv4 = str
TIe = str
TIeDest = str
TJust = str
TLatitude = str
TLongitude = str
TMed = str
TModCT = str
TModCTOS = str
TModCTCargaOS = str
TModGTVe = str
TModNF = str
TModTransp = str
TMotivo = str
TNF = str
TNSU = str
TPlaca = str

@dataclass(kw_only=True, slots=True)
class TProcEvento:
    Versao: TVerEvento = field(metadata={"xml": "versao,attr"})
    IpTransmissor: TIPv4 | None = field(default=None, metadata={"xml": "ipTransmissor,attr,omitempty"})
    NPortaCon: str | None = field(default=None, metadata={"xml": "nPortaCon,attr,omitempty"})
    DhConexao: TDateTimeUTC | None = field(default=None, metadata={"xml": "dhConexao,attr,omitempty"})
    EventoCTe: TEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte eventoCTe"})
    RetEventoCTe: TRetEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte retEventoCTe"})
TProt = str

@dataclass(kw_only=True, slots=True)
class TRSAKeyValueType:
    Modulus: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte Modulus"})
    Exponent: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte Exponent"})
TRec = str

@dataclass(kw_only=True, slots=True)
class TRetEventoInfEvento:
    ID: str | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte verAplic"})
    COrgao: TCOrgaoIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cOrgao"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMotivo"})
    ChCTe: TChDFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte chCTe,omitempty"})
    TpEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte tpEvento,omitempty"})
    XEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xEvento,omitempty"})
    NSeqEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nSeqEvento,omitempty"})
    DhRegEvento: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte dhRegEvento,omitempty"})
    NProt: TProt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nProt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetEvento:
    Versao: str = field(metadata={"xml": "versao,attr"})
    InfEvento: TRetEventoInfEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infEvento"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})
TSerie = str
TServ = str
TStat = str
TString = str
TUFSemEX = str
TUF = str
TVerAplic = str
TVerEvento = str
Tano = str
TtipoUnidCarga = str
TtipoUnidTransp = str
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
class EvGTVContentInfGTVInfEspecie:
    TpEspecie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpEspecie"})
    VEspecie: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vEspecie,omitempty"})

@dataclass(kw_only=True, slots=True)
class EvGTVContentInfGTVRem:
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IE,omitempty"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte UF"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})

@dataclass(kw_only=True, slots=True)
class EvGTVContentInfGTVDest:
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IE,omitempty"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte UF"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})

@dataclass(kw_only=True, slots=True)
class EvGTVContentInfGTV:
    NDoc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nDoc"})
    ID: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte id"})
    Serie: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte serie,omitempty"})
    Subserie: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte subserie,omitempty"})
    DEmi: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dEmi"})
    NDV: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nDV"})
    QCarga: TDec1104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte qCarga"})
    InfEspecie: list[EvGTVContentInfGTVInfEspecie] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infEspecie,omitempty"})
    Rem: EvGTVContentInfGTVRem = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte rem"})
    Dest: EvGTVContentInfGTVDest = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dest"})
    Placa: TPlaca | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte placa,omitempty"})
    UF: TUF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte UF,omitempty"})
    RNTRC: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte RNTRC,omitempty"})

@dataclass(kw_only=True, slots=True)
class EvGTVContent:
    DescEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte descEvento"})
    InfGTV: list[EvGTVContentInfGTV] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infGTV,omitempty"})

@dataclass(kw_only=True, slots=True)
class EvGTV:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte evGTV"})
    Content: EvGTVContent = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
