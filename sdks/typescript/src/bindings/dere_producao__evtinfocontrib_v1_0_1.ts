export interface RawElement { XmlName: string; Attrs: ReadonlyArray<XmlAttribute>; InnerXML: string }
export interface XmlAttribute { Name: string; Value: string }
export interface CanonicalizationMethodType {
    Algorithm: AnyURI;
    InnerXML: string;
}
export type CryptoBinary = string;
export interface DSAKeyValueType {
    P?: CryptoBinary;
    Q?: CryptoBinary;
    G?: CryptoBinary;
    Y: CryptoBinary;
    J?: CryptoBinary;
    Seed?: CryptoBinary;
    PgenCounter?: CryptoBinary;
}
export interface DigestMethodType {
    Algorithm: AnyURI;
    InnerXML: string;
}
export type DigestValueType = string;
export type HMACOutputLengthType = string;
export interface KeyInfoType {
    ID?: ID;
    InnerXML: string;
}
export interface KeyValueType {
    InnerXML: string;
}
export interface ManifestType {
    ID?: ID;
    Reference: ReadonlyArray<ReferenceType>;
}
export interface ObjectType {
    ID?: ID;
    MimeType?: String;
    Encoding?: AnyURI;
    InnerXML: string;
}
export interface PGPDataType {
    InnerXML: string;
}
export interface RSAKeyValueType {
    Modulus: CryptoBinary;
    Exponent: CryptoBinary;
}
export interface ReferenceType {
    ID?: ID;
    URI?: AnyURI;
    TypeField?: AnyURI;
    Transforms?: TransformsType;
    DigestMethod: DigestMethodType;
    DigestValue: DigestValueType;
}
export interface RetrievalMethodType {
    URI?: AnyURI;
    TypeField?: AnyURI;
    Transforms?: TransformsType;
}
export interface SPKIDataType {
    InnerXML: string;
}
export interface SignatureMethodType {
    Algorithm: AnyURI;
    InnerXML: string;
}
export interface SignaturePropertiesType {
    ID?: ID;
    SignatureProperty: ReadonlyArray<SignaturePropertyType>;
}
export interface SignaturePropertyType {
    Target: AnyURI;
    ID?: ID;
    InnerXML: string;
}
export interface SignatureType {
    ID?: ID;
    SignedInfo: SignedInfoType;
    SignatureValue: SignatureValueType;
    KeyInfo?: KeyInfoType;
    Object: ReadonlyArray<ObjectType>;
}
export interface SignatureValueType {
    Value: Base64Binary;
    ID?: ID;
}
export interface SignedInfoType {
    ID?: ID;
    CanonicalizationMethod: CanonicalizationMethodType;
    SignatureMethod: SignatureMethodType;
    Reference: ReadonlyArray<ReferenceType>;
}
export interface TransformType {
    Algorithm: AnyURI;
    InnerXML: string;
}
export interface TransformsType {
    Transform: ReadonlyArray<TransformType>;
}
export interface X509DataType {
    InnerXML: string;
}
export interface X509IssuerSerialType {
    X509IssuerName: String;
    X509SerialNumber: Integer;
}
export type ID = string;
export type AnyURI = string;
export type Base64Binary = string;
export type Byte = string;
export type Date = string;
export type Integer = string;
export type String = string;
export interface DeREContentEvtInfoContribIdeEvento {
    TpOper: string;
    MotExcl?: string;
    NrProc?: string;
    TpAmb: string;
    AplicEmi: string;
    VerAplic: string;
}
export interface DeREContentEvtInfoContribIdeContrib {
    NrInsc: string;
}
export interface DeREContentEvtInfoContribIdePeriodoNovaValidade {
    IniValid: string;
    FimValid?: string;
}
export interface DeREContentEvtInfoContribIdePeriodo {
    IniValid: string;
    FimValid?: string;
    NovaValidade?: DeREContentEvtInfoContribIdePeriodoNovaValidade;
}
export interface DeREContentEvtInfoContribInfoContribServFinancTpAtividades {
    TpAtividade: ReadonlyArray<string>;
}
export interface DeREContentEvtInfoContribInfoContribServFinanc {
    TpAtividades: DeREContentEvtInfoContribInfoContribServFinancTpAtividades;
}
export interface DeREContentEvtInfoContribInfoContribPlAssistSaudeTpAtividades {
    TpAtividade: ReadonlyArray<string>;
}
export interface DeREContentEvtInfoContribInfoContribPlAssistSaude {
    TpAtividades: DeREContentEvtInfoContribInfoContribPlAssistSaudeTpAtividades;
}
export interface DeREContentEvtInfoContribInfoContribPrognosticosTpAtividades {
    TpAtividade: ReadonlyArray<string>;
}
export interface DeREContentEvtInfoContribInfoContribPrognosticosUFsCredenc {
    UFCredenc: ReadonlyArray<string>;
}
export interface DeREContentEvtInfoContribInfoContribPrognosticos {
    TpAtividades: DeREContentEvtInfoContribInfoContribPrognosticosTpAtividades;
    UFsCredenc?: DeREContentEvtInfoContribInfoContribPrognosticosUFsCredenc;
}
export interface DeREContentEvtInfoContribInfoContrib {
    RegTribPrinc: string;
    RegTribSecund: ReadonlyArray<string>;
    IndNatTrib: string;
    ServFinanc?: DeREContentEvtInfoContribInfoContribServFinanc;
    PlAssistSaude?: DeREContentEvtInfoContribInfoContribPlAssistSaude;
    Prognosticos?: DeREContentEvtInfoContribInfoContribPrognosticos;
}
export interface DeREContentEvtInfoContrib {
    ID: string;
    IdeEvento: DeREContentEvtInfoContribIdeEvento;
    IdeContrib: DeREContentEvtInfoContribIdeContrib;
    IdePeriodo: DeREContentEvtInfoContribIdePeriodo;
    InfoContrib?: DeREContentEvtInfoContribInfoContrib;
}
export interface DeREContent {
    EvtInfoContrib: DeREContentEvtInfoContrib;
    Signature: SignatureType;
}
export interface DeRE {
    XMLName: string;
    Content: DeREContent;
}
export interface CanonicalizationMethod {
    XMLName: string;
    Content: CanonicalizationMethodType;
}
export interface DSAKeyValue {
    XMLName: string;
    Content: DSAKeyValueType;
}
export interface DigestMethod {
    XMLName: string;
    Content: DigestMethodType;
}
export interface DigestValue {
    XMLName: string;
    Value: DigestValueType;
}
export interface KeyInfo {
    XMLName: string;
    Content: KeyInfoType;
}
export interface KeyName {
    XMLName: string;
    Value: String;
}
export interface KeyValue {
    XMLName: string;
    Content: KeyValueType;
}
export interface Manifest {
    XMLName: string;
    Content: ManifestType;
}
export interface MgmtData {
    XMLName: string;
    Value: String;
}
export interface Object {
    XMLName: string;
    Content: ObjectType;
}
export interface PGPData {
    XMLName: string;
    Content: PGPDataType;
}
export interface RSAKeyValue {
    XMLName: string;
    Content: RSAKeyValueType;
}
export interface Reference {
    XMLName: string;
    Content: ReferenceType;
}
export interface RetrievalMethod {
    XMLName: string;
    Content: RetrievalMethodType;
}
export interface SPKIData {
    XMLName: string;
    Content: SPKIDataType;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export interface SignatureMethod {
    XMLName: string;
    Content: SignatureMethodType;
}
export interface SignatureProperties {
    XMLName: string;
    Content: SignaturePropertiesType;
}
export interface SignatureProperty {
    XMLName: string;
    Content: SignaturePropertyType;
}
export interface SignatureValue {
    XMLName: string;
    Content: SignatureValueType;
}
export interface SignedInfo {
    XMLName: string;
    Content: SignedInfoType;
}
export interface Transform {
    XMLName: string;
    Content: TransformType;
}
export interface Transforms {
    XMLName: string;
    Content: TransformsType;
}
export interface X509Data {
    XMLName: string;
    Content: X509DataType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"CanonicalizationMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","string",false],["Content","","CanonicalizationMethodType",false]],"CanonicalizationMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"DSAKeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# DSAKeyValue","string",false],["Content","","DSAKeyValueType",false]],"DSAKeyValueType":[["P","http://www.w3.org/2000/09/xmldsig# P,omitempty","CryptoBinary",false],["Q","http://www.w3.org/2000/09/xmldsig# Q,omitempty","CryptoBinary",false],["G","http://www.w3.org/2000/09/xmldsig# G,omitempty","CryptoBinary",false],["Y","http://www.w3.org/2000/09/xmldsig# Y","CryptoBinary",false],["J","http://www.w3.org/2000/09/xmldsig# J,omitempty","CryptoBinary",false],["Seed","http://www.w3.org/2000/09/xmldsig# Seed,omitempty","CryptoBinary",false],["PgenCounter","http://www.w3.org/2000/09/xmldsig# PgenCounter,omitempty","CryptoBinary",false]],"DeRE":[["XMLName","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 DeRE","string",false],["Content","","DeREContent",false]],"DeREContent":[["EvtInfoContrib","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 evtInfoContrib","DeREContentEvtInfoContrib",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"DeREContentEvtInfoContrib":[["ID","id,attr","string",false],["IdeEvento","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 ideEvento","DeREContentEvtInfoContribIdeEvento",false],["IdeContrib","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 ideContrib","DeREContentEvtInfoContribIdeContrib",false],["IdePeriodo","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 idePeriodo","DeREContentEvtInfoContribIdePeriodo",false],["InfoContrib","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 infoContrib,omitempty","DeREContentEvtInfoContribInfoContrib",false]],"DeREContentEvtInfoContribIdeContrib":[["NrInsc","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 nrInsc","string",false]],"DeREContentEvtInfoContribIdeEvento":[["TpOper","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 tpOper","string",false],["MotExcl","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 motExcl,omitempty","string",false],["NrProc","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 nrProc,omitempty","string",false],["TpAmb","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 tpAmb","string",false],["AplicEmi","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 aplicEmi","string",false],["VerAplic","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 verAplic","string",false]],"DeREContentEvtInfoContribIdePeriodo":[["IniValid","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 iniValid","string",false],["FimValid","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 fimValid,omitempty","string",false],["NovaValidade","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 novaValidade,omitempty","DeREContentEvtInfoContribIdePeriodoNovaValidade",false]],"DeREContentEvtInfoContribIdePeriodoNovaValidade":[["IniValid","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 iniValid","string",false],["FimValid","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 fimValid,omitempty","string",false]],"DeREContentEvtInfoContribInfoContrib":[["RegTribPrinc","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 regTribPrinc","string",false],["RegTribSecund","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 regTribSecund,omitempty","string",true],["IndNatTrib","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 indNatTrib","string",false],["ServFinanc","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 servFinanc,omitempty","DeREContentEvtInfoContribInfoContribServFinanc",false],["PlAssistSaude","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 plAssistSaude,omitempty","DeREContentEvtInfoContribInfoContribPlAssistSaude",false],["Prognosticos","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 prognosticos,omitempty","DeREContentEvtInfoContribInfoContribPrognosticos",false]],"DeREContentEvtInfoContribInfoContribPlAssistSaude":[["TpAtividades","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 tpAtividades","DeREContentEvtInfoContribInfoContribPlAssistSaudeTpAtividades",false]],"DeREContentEvtInfoContribInfoContribPlAssistSaudeTpAtividades":[["TpAtividade","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 tpAtividade,omitempty","string",true]],"DeREContentEvtInfoContribInfoContribPrognosticos":[["TpAtividades","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 tpAtividades","DeREContentEvtInfoContribInfoContribPrognosticosTpAtividades",false],["UFsCredenc","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 UFsCredenc,omitempty","DeREContentEvtInfoContribInfoContribPrognosticosUFsCredenc",false]],"DeREContentEvtInfoContribInfoContribPrognosticosTpAtividades":[["TpAtividade","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 tpAtividade,omitempty","string",true]],"DeREContentEvtInfoContribInfoContribPrognosticosUFsCredenc":[["UFCredenc","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 UFCredenc,omitempty","string",true]],"DeREContentEvtInfoContribInfoContribServFinanc":[["TpAtividades","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 tpAtividades","DeREContentEvtInfoContribInfoContribServFinancTpAtividades",false]],"DeREContentEvtInfoContribInfoContribServFinancTpAtividades":[["TpAtividade","http://www.dere.gov.br/schemas/evtInfoContrib/v1_0_1 tpAtividade,omitempty","string",true]],"DigestMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# DigestMethod","string",false],["Content","","DigestMethodType",false]],"DigestMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"DigestValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# DigestValue","string",false],["Value",",chardata","DigestValueType",false]],"KeyInfo":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyInfo","string",false],["Content","","KeyInfoType",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"KeyName":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyName","string",false],["Value",",chardata","String",false]],"KeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyValue","string",false],["Content","","KeyValueType",false]],"KeyValueType":[["InnerXML",",innerxml","string",false]],"Manifest":[["XMLName","http://www.w3.org/2000/09/xmldsig# Manifest","string",false],["Content","","ManifestType",false]],"ManifestType":[["ID","Id,attr,omitempty","ID",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference,omitempty","ReferenceType",true]],"MgmtData":[["XMLName","http://www.w3.org/2000/09/xmldsig# MgmtData","string",false],["Value",",chardata","String",false]],"Object":[["XMLName","http://www.w3.org/2000/09/xmldsig# Object","string",false],["Content","","ObjectType",false]],"ObjectType":[["ID","Id,attr,omitempty","ID",false],["MimeType","MimeType,attr,omitempty","String",false],["Encoding","Encoding,attr,omitempty","AnyURI",false],["InnerXML",",innerxml","string",false]],"PGPData":[["XMLName","http://www.w3.org/2000/09/xmldsig# PGPData","string",false],["Content","","PGPDataType",false]],"PGPDataType":[["InnerXML",",innerxml","string",false]],"RSAKeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# RSAKeyValue","string",false],["Content","","RSAKeyValueType",false]],"RSAKeyValueType":[["Modulus","http://www.w3.org/2000/09/xmldsig# Modulus","CryptoBinary",false],["Exponent","http://www.w3.org/2000/09/xmldsig# Exponent","CryptoBinary",false]],"Reference":[["XMLName","http://www.w3.org/2000/09/xmldsig# Reference","string",false],["Content","","ReferenceType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr,omitempty","AnyURI",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms,omitempty","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","DigestMethodType",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"RetrievalMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# RetrievalMethod","string",false],["Content","","RetrievalMethodType",false]],"RetrievalMethodType":[["URI","URI,attr,omitempty","AnyURI",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms,omitempty","TransformsType",false]],"SPKIData":[["XMLName","http://www.w3.org/2000/09/xmldsig# SPKIData","string",false],["Content","","SPKIDataType",false]],"SPKIDataType":[["InnerXML",",innerxml","string",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureMethod","string",false],["Content","","SignatureMethodType",false]],"SignatureMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"SignatureProperties":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureProperties","string",false],["Content","","SignaturePropertiesType",false]],"SignaturePropertiesType":[["ID","Id,attr,omitempty","ID",false],["SignatureProperty","http://www.w3.org/2000/09/xmldsig# SignatureProperty,omitempty","SignaturePropertyType",true]],"SignatureProperty":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureProperty","string",false],["Content","","SignaturePropertyType",false]],"SignaturePropertyType":[["Target","Target,attr","AnyURI",false],["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo,omitempty","KeyInfoType",false],["Object","http://www.w3.org/2000/09/xmldsig# Object,omitempty","ObjectType",true]],"SignatureValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureValue","string",false],["Content","","SignatureValueType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfo":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignedInfo","string",false],["Content","","SignedInfoType",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","CanonicalizationMethodType",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignatureMethodType",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference,omitempty","ReferenceType",true]],"Transform":[["XMLName","http://www.w3.org/2000/09/xmldsig# Transform","string",false],["Content","","TransformType",false]],"TransformType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"Transforms":[["XMLName","http://www.w3.org/2000/09/xmldsig# Transforms","string",false],["Content","","TransformsType",false]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509Data":[["XMLName","http://www.w3.org/2000/09/xmldsig# X509Data","string",false],["Content","","X509DataType",false]],"X509DataType":[["InnerXML",",innerxml","string",false]],"X509IssuerSerialType":[["X509IssuerName","http://www.w3.org/2000/09/xmldsig# X509IssuerName","String",false],["X509SerialNumber","http://www.w3.org/2000/09/xmldsig# X509SerialNumber","Integer",false]]};
