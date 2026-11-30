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
TChCTe = str
TChMDFe = str
TChNFe = str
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
TEmit = str

@dataclass(kw_only=True, slots=True)
class TEventoInfEventoDetEvento:
    VersaoEvento: TVerEvento = field(metadata={"xml": "versaoEvento,attr"})
    Any: list[RawElement] = field(metadata={"xml": ",any"})

@dataclass(kw_only=True, slots=True)
class TEventoInfEventoInfSolicNFF:
    XSolic: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xSolic"})

@dataclass(kw_only=True, slots=True)
class TEventoInfEventoInfPAAPAASignature:
    SignatureValue: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe SignatureValue"})
    RSAKeyValue: TRSAKeyValueType = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe RSAKeyValue"})

@dataclass(kw_only=True, slots=True)
class TEventoInfEventoInfPAA:
    CNPJPAA: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJPAA"})
    PAASignature: TEventoInfEventoInfPAAPAASignature = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe PAASignature"})

@dataclass(kw_only=True, slots=True)
class TEventoInfEvento:
    ID: str = field(metadata={"xml": "Id,attr"})
    COrgao: TCOrgaoIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cOrgao"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpAmb"})
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CPF,omitempty"})
    ChMDFe: TChMDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe chMDFe"})
    DhEvento: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe dhEvento"})
    TpEvento: String = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpEvento"})
    NSeqEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nSeqEvento"})
    DetEvento: TEventoInfEventoDetEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe detEvento"})
    InfSolicNFF: TEventoInfEventoInfSolicNFF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infSolicNFF,omitempty"})
    InfPAA: TEventoInfEventoInfPAA | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infPAA,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEvento:
    Versao: TVerEvento = field(metadata={"xml": "versao,attr"})
    InfEvento: TEventoInfEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infEvento"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
TIPv4 = str
TIe = str
TIeDest = str
TJust = str
TLatitude = str
TLongitude = str
TMed = str
TModMD = str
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
    EventoMDFe: TEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe eventoMDFe"})
    RetEventoMDFe: TRetEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe retEventoMDFe"})
TProt = str

@dataclass(kw_only=True, slots=True)
class TRSAKeyValueType:
    Modulus: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe Modulus"})
    Exponent: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe Exponent"})
TRec = str

@dataclass(kw_only=True, slots=True)
class TRetEventoInfEvento:
    ID: str | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe verAplic"})
    COrgao: TCOrgaoIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cOrgao"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xMotivo"})
    ChMDFe: TChMDFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe chMDFe,omitempty"})
    TpEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpEvento,omitempty"})
    XEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xEvento,omitempty"})
    NSeqEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nSeqEvento,omitempty"})
    DhRegEvento: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe dhRegEvento,omitempty"})
    NProt: TProt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nProt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetEvento:
    Versao: TVerEvento = field(metadata={"xml": "versao,attr"})
    InfEvento: TRetEventoInfEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infEvento"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})
TSegCodBarra = str
TSerie = str
TServ = str
TStat = str
TString = str
TTransp = str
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
class EvPagtoOperMDFeContentInfViagens:
    QtdViagens: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe qtdViagens"})
    NroViagem: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nroViagem"})

@dataclass(kw_only=True, slots=True)
class EvPagtoOperMDFeContentInfPagComp:
    TpComp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpComp"})
    VComp: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe vComp"})
    XComp: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xComp,omitempty"})

@dataclass(kw_only=True, slots=True)
class EvPagtoOperMDFeContentInfPagInfPrazo:
    NParcela: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nParcela"})
    DVenc: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe dVenc"})
    VParcela: TDec1302Opc = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe vParcela"})

@dataclass(kw_only=True, slots=True)
class EvPagtoOperMDFeContentInfPagInfBanc:
    CodBanco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe codBanco,omitempty"})
    CodAgencia: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe codAgencia,omitempty"})
    CNPJIPEF: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJIPEF,omitempty"})
    PIX: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe PIX,omitempty"})

@dataclass(kw_only=True, slots=True)
class EvPagtoOperMDFeContentInfPag:
    XNome: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xNome,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CPF,omitempty"})
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty"})
    IDEstrangeiro: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe idEstrangeiro,omitempty"})
    Comp: list[EvPagtoOperMDFeContentInfPagComp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe Comp,omitempty"})
    VContrato: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe vContrato"})
    IndPag: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe indPag"})
    VAdiant: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe vAdiant,omitempty"})
    IndAntecipaAdiant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe indAntecipaAdiant,omitempty"})
    InfPrazo: list[EvPagtoOperMDFeContentInfPagInfPrazo] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infPrazo,omitempty"})
    TpAntecip: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpAntecip,omitempty"})
    InfBanc: EvPagtoOperMDFeContentInfPagInfBanc = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infBanc"})

@dataclass(kw_only=True, slots=True)
class EvPagtoOperMDFeContent:
    DescEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe descEvento"})
    NProt: TProt = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nProt"})
    InfViagens: EvPagtoOperMDFeContentInfViagens = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infViagens"})
    InfPag: list[EvPagtoOperMDFeContentInfPag] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infPag,omitempty"})

@dataclass(kw_only=True, slots=True)
class EvPagtoOperMDFe:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe evPagtoOperMDFe"})
    Content: EvPagtoOperMDFeContent = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
