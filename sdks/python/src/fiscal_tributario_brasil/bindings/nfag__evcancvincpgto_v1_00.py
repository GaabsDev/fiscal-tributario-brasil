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
TCodUFIBGEEX = str
TCPF = str
TCPFVar = str
TData = str
TDateTimeUTC = str
TDec0302 = str
TDec0302Opc = str
TDec03020303 = str
TDec0302a04 = str
TDec0302a04Max100 = str
TDec0302a04Opc = str
TDec0303 = str
TDec0303Opc = str
TDec04020408 = str
TDec0503 = str
TDec0803 = str
TDec0803Opc = str
TDec0804 = str
TDec0804Opc = str
TDec0906 = str
TDec0906Opc = str
TDec0908 = str
TDec0908Opc = str
TDec11001104 = str
TDec1104 = str
TDec1104Opc = str
TDec1203 = str
TDec1203Opc = str
TDec1204 = str
TDec1204Opc = str
TDec1302 = str
TDec1302Opc = str
TDec13021304 = str
TDec13021306 = str
TDec13021308 = str
TDec13021310 = str

@dataclass(kw_only=True, slots=True)
class TEventoInfEventoDetEvento:
    VersaoEvento: str = field(metadata={"xml": "versaoEvento,attr"})
    Any: list[RawElement] = field(metadata={"xml": ",any"})

@dataclass(kw_only=True, slots=True)
class TEventoInfEventoInfPAA:
    CNPJPAA: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CNPJPAA"})

@dataclass(kw_only=True, slots=True)
class TEventoInfEvento:
    ID: str = field(metadata={"xml": "Id,attr"})
    COrgao: TCOrgaoIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cOrgao"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpAmb"})
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CNPJ"})
    ChNFAg: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag chNFAg"})
    DhEvento: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag dhEvento"})
    TpEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpEvento"})
    NSeqEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag nSeqEvento"})
    DetEvento: TEventoInfEventoDetEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag detEvento"})
    InfPAA: TEventoInfEventoInfPAA | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag infPAA,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEvento:
    Versao: TVerEvento = field(metadata={"xml": "versao,attr"})
    InfEvento: TEventoInfEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag infEvento"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
TIPv4 = str
TIe = str
TIeDest = str
TJust = str
TLatitude = str
TLongitude = str
TMed = str
TModNFAg = str
TMotivo = str
TNF = str
TNSU = str

@dataclass(kw_only=True, slots=True)
class TProcEvento:
    Versao: TVerEvento = field(metadata={"xml": "versao,attr"})
    IpTransmissor: TIPv4 | None = field(default=None, metadata={"xml": "ipTransmissor,attr,omitempty"})
    NPortaCon: str | None = field(default=None, metadata={"xml": "nPortaCon,attr,omitempty"})
    DhConexao: TDateTimeUTC | None = field(default=None, metadata={"xml": "dhConexao,attr,omitempty"})
    EventoNFAg: TEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag eventoNFAg"})
    RetEventoNFAg: TRetEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag retEventoNFAg"})
TProt = str
TRec = str

@dataclass(kw_only=True, slots=True)
class TRetEventoInfEvento:
    ID: str | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag verAplic"})
    COrgao: TCOrgaoIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cOrgao"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag xMotivo"})
    ChNFAg: TChDFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag chNFAg,omitempty"})
    TpEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpEvento,omitempty"})
    XEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag xEvento,omitempty"})
    NSeqEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag nSeqEvento,omitempty"})
    DhRegEvento: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag dhRegEvento,omitempty"})
    NProt: TProt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag nProt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetEvento:
    Versao: str = field(metadata={"xml": "versao,attr"})
    InfEvento: TRetEventoInfEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag infEvento"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})
TSegCodBarra = str
TSerie = str
TServ = str
TStat = str
TString = str
TUF = str
TUFSemEX = str
TVerAplic = str
TVerEvento = str
Tano = str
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
class EvCancVincPgtoContent:
    DescEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag descEvento"})
    NProt: TProt = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag nProt"})
    NProtVincPgto: TProt = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag nProtVincPgto"})

@dataclass(kw_only=True, slots=True)
class EvCancVincPgto:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag evCancVincPgto"})
    Content: EvCancVincPgtoContent = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
