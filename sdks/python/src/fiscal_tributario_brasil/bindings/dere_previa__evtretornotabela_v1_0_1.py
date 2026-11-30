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
Byte = str
Date = str
DateTime = str
Integer = str
String = str
UnsignedByte = str

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoTabelaIdeContrib:
    NrInsc: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 nrInsc"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoTabelaIdeStatusOcorrencias:
    Codigo: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 codigo"})
    Descricao: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 descricao"})
    Tipo: UnsignedByte = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 tipo"})
    Localizacao: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 localizacao,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoTabelaIdeStatus:
    CdRetorno: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 cdRetorno"})
    DescRetorno: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 descRetorno"})
    Ocorrencias: list[DeREContentEvtRetornoTabelaIdeStatusOcorrencias] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 ocorrencias,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoTabelaInfoRecEv:
    NrRecibo: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 nrRecibo,omitempty"})
    ProtocoloLote: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 protocoloLote,omitempty"})
    DhRecepcao: DateTime = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 dhRecepcao"})
    DhProcess: DateTime = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 dhProcess"})
    TpEv: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 tpEv"})
    Hash: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 hash"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoTabelaInfoEventoIdePeriodoNovaValidade:
    IniValid: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 iniValid"})
    FimValid: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 fimValid,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoTabelaInfoEventoIdePeriodo:
    IniValid: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 iniValid"})
    FimValid: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 fimValid,omitempty"})
    NovaValidade: DeREContentEvtRetornoTabelaInfoEventoIdePeriodoNovaValidade | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 novaValidade,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoTabelaInfoEvento:
    IdePeriodo: DeREContentEvtRetornoTabelaInfoEventoIdePeriodo = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 idePeriodo"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoTabelaExtratoEventosDetEvento:
    NrRecibo: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 nrRecibo"})
    IniValid: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 iniValid"})
    FimValid: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 fimValid,omitempty"})
    FimValidEfetiva: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 fimValidEfetiva,omitempty"})
    IndAjusteAuto: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 indAjusteAuto,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoTabelaExtratoEventosDetLacuna:
    IniLacuna: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 iniLacuna"})
    FimLacuna: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 fimLacuna,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoTabelaExtratoEventos:
    DetEvento: list[DeREContentEvtRetornoTabelaExtratoEventosDetEvento] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 detEvento,omitempty"})
    DetLacuna: list[DeREContentEvtRetornoTabelaExtratoEventosDetLacuna] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 detLacuna,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRetornoTabela:
    ID: str = field(metadata={"xml": "id,attr"})
    IdeContrib: DeREContentEvtRetornoTabelaIdeContrib = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 ideContrib"})
    IdeStatus: DeREContentEvtRetornoTabelaIdeStatus = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 ideStatus"})
    InfoRecEv: DeREContentEvtRetornoTabelaInfoRecEv = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 infoRecEv"})
    InfoEvento: DeREContentEvtRetornoTabelaInfoEvento | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 infoEvento,omitempty"})
    ExtratoEventos: DeREContentEvtRetornoTabelaExtratoEventos | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 extratoEventos,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContent:
    EvtRetornoTabela: DeREContentEvtRetornoTabela = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 evtRetornoTabela"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})

@dataclass(kw_only=True, slots=True)
class DeRE:
    XMLName: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 DeRE"})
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
