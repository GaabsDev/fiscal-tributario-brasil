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
class DeREContentEvtPlAssistSaudeIdeEvento:
    FinEvt: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 finEvt"})
    TpAmb: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 tpAmb"})
    AplicEmi: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 aplicEmi"})
    VerAplic: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 verAplic"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtPlAssistSaudeIdeContrib:
    NrInsc: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 nrInsc"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtPlAssistSaudeIdePeriodo:
    PerApur: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 perApur"})
    SubPer: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 subPer"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtPlAssistSaudeInfoOperGOperIdePartesInfoAdqAdqExterior:
    NIF: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 NIF,omitempty"})
    CNaoNIF: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 cNaoNIF,omitempty"})
    NrDocIdent: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 nrDocIdent,omitempty"})
    CPais: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 cPais"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtPlAssistSaudeInfoOperGOperIdePartesInfoAdq:
    CPF: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 CPF,omitempty"})
    CNPJ: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 CNPJ,omitempty"})
    CMun: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 cMun,omitempty"})
    AdqExterior: DeREContentEvtPlAssistSaudeInfoOperGOperIdePartesInfoAdqAdqExterior | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 adqExterior,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtPlAssistSaudeInfoOperGOperIdePartes:
    InfoAdq: DeREContentEvtPlAssistSaudeInfoOperGOperIdePartesInfoAdq = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 infoAdq"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperQualifOper:
    IDContrato: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 idContrato"})
    TpContrato: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 tpContrato"})
    CNPJEntidRelac: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 CNPJEntidRelac,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGVOper:
    VOper: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 vOper"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCDetBC:
    VBCApur: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 vBCApur"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenefDetBenefDetDependentes:
    DtNascDep: list[str] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 dtNascDep,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenefDetBenef:
    CPFTitular: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 CPFTitular,omitempty"})
    DtNascTitular: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 dtNascTitular,omitempty"})
    VTitularDep: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 vTitularDep,omitempty"})
    DetDependentes: DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenefDetBenefDetDependentes | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 detDependentes,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenef:
    DetBenef: list[DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenefDetBenef] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 detBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBC:
    GVOper: DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGVOper = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 gVOper"})
    DetBC: DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCDetBC | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 detBC,omitempty"})
    GIDBenef: DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBCGIDBenef | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 gIdBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGTributos:
    VBCTrib: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 vBCTrib"})
    PIBSMunTrib: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 pIBSMunTrib"})
    VIBSMunTrib: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 vIBSMunTrib"})
    PIBSUFTrib: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 pIBSUFTrib"})
    VIBSUFTrib: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 vIBSUFTrib"})
    PCBSTrib: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 pCBSTrib"})
    VCBSTrib: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 vCBSTrib"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOper:
    Seq: str = field(metadata={"xml": "seq,attr"})
    SeqRef: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 seqRef,omitempty"})
    DhOper: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 dhOper"})
    QualifOper: DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperQualifOper = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 qualifOper"})
    GBC: DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGBC = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 gBC"})
    GTributos: DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOperGTributos | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 gTributos,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtPlAssistSaudeInfoOperGOperDadosOper:
    DetOper: list[DeREContentEvtPlAssistSaudeInfoOperGOperDadosOperDetOper] = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 detOper,omitempty"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtPlAssistSaudeInfoOperGOper:
    ChAgrup: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 chAgrup"})
    CodBC: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 codBC"})
    ChAgrupRef: str | None = field(default=None, metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 chAgrupRef,omitempty"})
    IdePartes: DeREContentEvtPlAssistSaudeInfoOperGOperIdePartes = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 idePartes"})
    DadosOper: DeREContentEvtPlAssistSaudeInfoOperGOperDadosOper = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 dadosOper"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtPlAssistSaudeInfoOper:
    GOper: DeREContentEvtPlAssistSaudeInfoOperGOper = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 gOper"})

@dataclass(kw_only=True, slots=True)
class DeREContentEvtPlAssistSaude:
    ID: str = field(metadata={"xml": "id,attr"})
    IdeEvento: DeREContentEvtPlAssistSaudeIdeEvento = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 ideEvento"})
    IdeContrib: DeREContentEvtPlAssistSaudeIdeContrib = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 ideContrib"})
    IdePeriodo: DeREContentEvtPlAssistSaudeIdePeriodo = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 idePeriodo"})
    InfoOper: DeREContentEvtPlAssistSaudeInfoOper = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 infoOper"})

@dataclass(kw_only=True, slots=True)
class DeREContent:
    EvtPlAssistSaude: DeREContentEvtPlAssistSaude = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 evtPlAssistSaude"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})

@dataclass(kw_only=True, slots=True)
class DeRE:
    XMLName: str = field(metadata={"xml": "http://www.dere.gov.br/schemas/evtPlAssistSaude/v0_0_2 DeRE"})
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
