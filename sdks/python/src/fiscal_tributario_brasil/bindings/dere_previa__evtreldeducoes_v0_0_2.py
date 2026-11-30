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
class DeREContentEvtRelDeducoesIdeEvento:
    TpOper: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 tpOper"})
    MotExcl: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 motExcl,omitempty"})
    NrProc: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 nrProc,omitempty"})
    NrRecibo: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 nrRecibo,omitempty"})
    TpAmb: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 tpAmb"})
    AplicEmi: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 aplicEmi"})
    VerAplic: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 verAplic"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRelDeducoesIdeContrib:
    NrInsc: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 nrInsc"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRelDeducoesIdePeriodo:
    PerApur: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 perApur"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoInfoDFe:
    ChDFe: str | None = field(default=None, metadata={"xml": "chDFe,attr,omitempty"})
    ChDFeRetif: str | None = field(default=None, metadata={"xml": "chDFeRetif,attr,omitempty"})
    TpDFe: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 tpDFe,omitempty"})
    DtEmi: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 dtEmi,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoInfoImovel:
    CPFAlien: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 CPFAlien"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoDetDeducaoDesdobDeducaoItemDFe:
    NItem: str = field(metadata={"xml": "nItem,attr"})
    VItem: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 vItem"})
    VItemDedTotal: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 vItemDedTotal,omitempty"})
    VItemDed: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 vItemDed"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoDetDeducaoDesdobDeducao:
    TpAtiv: str = field(metadata={"xml": "tpAtiv,attr"})
    CCta: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 cCta"})
    VDedTotal: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 vDedTotal,omitempty"})
    VDed: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 vDed"})
    ItemDFe: list[DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoDetDeducaoDesdobDeducaoItemDFe] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 itemDFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoDetDeducao:
    VOper: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 vOper"})
    DesdobDeducao: list[DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoDetDeducaoDesdobDeducao] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 desdobDeducao,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRelDeducoesInfoDeducoesInfoDeducao:
    InfoDFe: DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoInfoDFe | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 infoDFe,omitempty"})
    InfoImovel: DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoInfoImovel | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 infoImovel,omitempty"})
    DetDeducao: DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoDetDeducao | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 detDeducao,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRelDeducoesInfoDeducoes:
    FinEvt: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 finEvt,omitempty"})
    InfoDeducao: list[DeREContentEvtRelDeducoesInfoDeducoesInfoDeducao] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 infoDeducao,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtRelDeducoes:
    ID: str = field(metadata={"xml": "id,attr"})
    IdeEvento: DeREContentEvtRelDeducoesIdeEvento = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 ideEvento"})
    IdeContrib: DeREContentEvtRelDeducoesIdeContrib = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 ideContrib"})
    IdePeriodo: DeREContentEvtRelDeducoesIdePeriodo = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 idePeriodo"})
    InfoDeducoes: DeREContentEvtRelDeducoesInfoDeducoes | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 infoDeducoes,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContent:
    EvtRelDeducoes: DeREContentEvtRelDeducoes = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 evtRelDeducoes"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})

@dataclass(kw_only=True, slots=True)
class DeRE:
    XMLName: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 DeRE"})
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
