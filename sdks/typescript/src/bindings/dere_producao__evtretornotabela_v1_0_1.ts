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
export type DateTime = string;
export type Integer = string;
export type String = string;
export type UnsignedByte = string;
export interface DeREContentEvtRetornoTabelaIdeContrib {
    NrInsc: string;
}
export interface DeREContentEvtRetornoTabelaIdeStatusOcorrencias {
    Codigo: string;
    Descricao: string;
    Tipo: UnsignedByte;
    Localizacao?: string;
}
export interface DeREContentEvtRetornoTabelaIdeStatus {
    CdRetorno: string;
    DescRetorno: string;
    Ocorrencias: ReadonlyArray<DeREContentEvtRetornoTabelaIdeStatusOcorrencias>;
}
export interface DeREContentEvtRetornoTabelaInfoRecEv {
    NrRecibo?: string;
    ProtocoloLote?: string;
    DhRecepcao: DateTime;
    DhProcess: DateTime;
    TpEv: string;
    Hash: string;
}
export interface DeREContentEvtRetornoTabelaInfoEventoIdePeriodoNovaValidade {
    IniValid: string;
    FimValid?: string;
}
export interface DeREContentEvtRetornoTabelaInfoEventoIdePeriodo {
    IniValid: string;
    FimValid?: string;
    NovaValidade?: DeREContentEvtRetornoTabelaInfoEventoIdePeriodoNovaValidade;
}
export interface DeREContentEvtRetornoTabelaInfoEvento {
    IdePeriodo: DeREContentEvtRetornoTabelaInfoEventoIdePeriodo;
}
export interface DeREContentEvtRetornoTabelaExtratoEventosDetEvento {
    NrRecibo: string;
    IniValid: string;
    FimValid?: string;
    FimValidEfetiva?: string;
    IndAjusteAuto?: string;
}
export interface DeREContentEvtRetornoTabelaExtratoEventosDetLacuna {
    IniLacuna: string;
    FimLacuna?: string;
}
export interface DeREContentEvtRetornoTabelaExtratoEventos {
    DetEvento: ReadonlyArray<DeREContentEvtRetornoTabelaExtratoEventosDetEvento>;
    DetLacuna: ReadonlyArray<DeREContentEvtRetornoTabelaExtratoEventosDetLacuna>;
}
export interface DeREContentEvtRetornoTabela {
    ID: string;
    IdeContrib: DeREContentEvtRetornoTabelaIdeContrib;
    IdeStatus: DeREContentEvtRetornoTabelaIdeStatus;
    InfoRecEv: DeREContentEvtRetornoTabelaInfoRecEv;
    InfoEvento?: DeREContentEvtRetornoTabelaInfoEvento;
    ExtratoEventos?: DeREContentEvtRetornoTabelaExtratoEventos;
}
export interface DeREContent {
    EvtRetornoTabela: DeREContentEvtRetornoTabela;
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
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"CanonicalizationMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","string",false],["Content","","CanonicalizationMethodType",false]],"CanonicalizationMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"DSAKeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# DSAKeyValue","string",false],["Content","","DSAKeyValueType",false]],"DSAKeyValueType":[["P","http://www.w3.org/2000/09/xmldsig# P,omitempty","CryptoBinary",false],["Q","http://www.w3.org/2000/09/xmldsig# Q,omitempty","CryptoBinary",false],["G","http://www.w3.org/2000/09/xmldsig# G,omitempty","CryptoBinary",false],["Y","http://www.w3.org/2000/09/xmldsig# Y","CryptoBinary",false],["J","http://www.w3.org/2000/09/xmldsig# J,omitempty","CryptoBinary",false],["Seed","http://www.w3.org/2000/09/xmldsig# Seed,omitempty","CryptoBinary",false],["PgenCounter","http://www.w3.org/2000/09/xmldsig# PgenCounter,omitempty","CryptoBinary",false]],"DeRE":[["XMLName","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 DeRE","string",false],["Content","","DeREContent",false]],"DeREContent":[["EvtRetornoTabela","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 evtRetornoTabela","DeREContentEvtRetornoTabela",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"DeREContentEvtRetornoTabela":[["ID","id,attr","string",false],["IdeContrib","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 ideContrib","DeREContentEvtRetornoTabelaIdeContrib",false],["IdeStatus","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 ideStatus","DeREContentEvtRetornoTabelaIdeStatus",false],["InfoRecEv","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 infoRecEv","DeREContentEvtRetornoTabelaInfoRecEv",false],["InfoEvento","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 infoEvento,omitempty","DeREContentEvtRetornoTabelaInfoEvento",false],["ExtratoEventos","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 extratoEventos,omitempty","DeREContentEvtRetornoTabelaExtratoEventos",false]],"DeREContentEvtRetornoTabelaExtratoEventos":[["DetEvento","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 detEvento,omitempty","DeREContentEvtRetornoTabelaExtratoEventosDetEvento",true],["DetLacuna","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 detLacuna,omitempty","DeREContentEvtRetornoTabelaExtratoEventosDetLacuna",true]],"DeREContentEvtRetornoTabelaExtratoEventosDetEvento":[["NrRecibo","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 nrRecibo","string",false],["IniValid","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 iniValid","string",false],["FimValid","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 fimValid,omitempty","string",false],["FimValidEfetiva","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 fimValidEfetiva,omitempty","string",false],["IndAjusteAuto","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 indAjusteAuto,omitempty","string",false]],"DeREContentEvtRetornoTabelaExtratoEventosDetLacuna":[["IniLacuna","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 iniLacuna","string",false],["FimLacuna","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 fimLacuna,omitempty","string",false]],"DeREContentEvtRetornoTabelaIdeContrib":[["NrInsc","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 nrInsc","string",false]],"DeREContentEvtRetornoTabelaIdeStatus":[["CdRetorno","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 cdRetorno","string",false],["DescRetorno","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 descRetorno","string",false],["Ocorrencias","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 ocorrencias,omitempty","DeREContentEvtRetornoTabelaIdeStatusOcorrencias",true]],"DeREContentEvtRetornoTabelaIdeStatusOcorrencias":[["Codigo","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 codigo","string",false],["Descricao","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 descricao","string",false],["Tipo","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 tipo","UnsignedByte",false],["Localizacao","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 localizacao,omitempty","string",false]],"DeREContentEvtRetornoTabelaInfoEvento":[["IdePeriodo","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 idePeriodo","DeREContentEvtRetornoTabelaInfoEventoIdePeriodo",false]],"DeREContentEvtRetornoTabelaInfoEventoIdePeriodo":[["IniValid","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 iniValid","string",false],["FimValid","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 fimValid,omitempty","string",false],["NovaValidade","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 novaValidade,omitempty","DeREContentEvtRetornoTabelaInfoEventoIdePeriodoNovaValidade",false]],"DeREContentEvtRetornoTabelaInfoEventoIdePeriodoNovaValidade":[["IniValid","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 iniValid","string",false],["FimValid","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 fimValid,omitempty","string",false]],"DeREContentEvtRetornoTabelaInfoRecEv":[["NrRecibo","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 nrRecibo,omitempty","string",false],["ProtocoloLote","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 protocoloLote,omitempty","string",false],["DhRecepcao","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 dhRecepcao","DateTime",false],["DhProcess","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 dhProcess","DateTime",false],["TpEv","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 tpEv","string",false],["Hash","http://www.dere.gov.br/schemas/evtRetornoTabela/v1_0_1 hash","string",false]],"DigestMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# DigestMethod","string",false],["Content","","DigestMethodType",false]],"DigestMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"DigestValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# DigestValue","string",false],["Value",",chardata","DigestValueType",false]],"KeyInfo":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyInfo","string",false],["Content","","KeyInfoType",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"KeyName":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyName","string",false],["Value",",chardata","String",false]],"KeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyValue","string",false],["Content","","KeyValueType",false]],"KeyValueType":[["InnerXML",",innerxml","string",false]],"Manifest":[["XMLName","http://www.w3.org/2000/09/xmldsig# Manifest","string",false],["Content","","ManifestType",false]],"ManifestType":[["ID","Id,attr,omitempty","ID",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference,omitempty","ReferenceType",true]],"MgmtData":[["XMLName","http://www.w3.org/2000/09/xmldsig# MgmtData","string",false],["Value",",chardata","String",false]],"Object":[["XMLName","http://www.w3.org/2000/09/xmldsig# Object","string",false],["Content","","ObjectType",false]],"ObjectType":[["ID","Id,attr,omitempty","ID",false],["MimeType","MimeType,attr,omitempty","String",false],["Encoding","Encoding,attr,omitempty","AnyURI",false],["InnerXML",",innerxml","string",false]],"PGPData":[["XMLName","http://www.w3.org/2000/09/xmldsig# PGPData","string",false],["Content","","PGPDataType",false]],"PGPDataType":[["InnerXML",",innerxml","string",false]],"RSAKeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# RSAKeyValue","string",false],["Content","","RSAKeyValueType",false]],"RSAKeyValueType":[["Modulus","http://www.w3.org/2000/09/xmldsig# Modulus","CryptoBinary",false],["Exponent","http://www.w3.org/2000/09/xmldsig# Exponent","CryptoBinary",false]],"Reference":[["XMLName","http://www.w3.org/2000/09/xmldsig# Reference","string",false],["Content","","ReferenceType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr,omitempty","AnyURI",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms,omitempty","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","DigestMethodType",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"RetrievalMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# RetrievalMethod","string",false],["Content","","RetrievalMethodType",false]],"RetrievalMethodType":[["URI","URI,attr,omitempty","AnyURI",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms,omitempty","TransformsType",false]],"SPKIData":[["XMLName","http://www.w3.org/2000/09/xmldsig# SPKIData","string",false],["Content","","SPKIDataType",false]],"SPKIDataType":[["InnerXML",",innerxml","string",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureMethod","string",false],["Content","","SignatureMethodType",false]],"SignatureMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"SignatureProperties":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureProperties","string",false],["Content","","SignaturePropertiesType",false]],"SignaturePropertiesType":[["ID","Id,attr,omitempty","ID",false],["SignatureProperty","http://www.w3.org/2000/09/xmldsig# SignatureProperty,omitempty","SignaturePropertyType",true]],"SignatureProperty":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureProperty","string",false],["Content","","SignaturePropertyType",false]],"SignaturePropertyType":[["Target","Target,attr","AnyURI",false],["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo,omitempty","KeyInfoType",false],["Object","http://www.w3.org/2000/09/xmldsig# Object,omitempty","ObjectType",true]],"SignatureValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureValue","string",false],["Content","","SignatureValueType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfo":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignedInfo","string",false],["Content","","SignedInfoType",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","CanonicalizationMethodType",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignatureMethodType",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference,omitempty","ReferenceType",true]],"Transform":[["XMLName","http://www.w3.org/2000/09/xmldsig# Transform","string",false],["Content","","TransformType",false]],"TransformType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"Transforms":[["XMLName","http://www.w3.org/2000/09/xmldsig# Transforms","string",false],["Content","","TransformsType",false]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509Data":[["XMLName","http://www.w3.org/2000/09/xmldsig# X509Data","string",false],["Content","","X509DataType",false]],"X509DataType":[["InnerXML",",innerxml","string",false]],"X509IssuerSerialType":[["X509IssuerName","http://www.w3.org/2000/09/xmldsig# X509IssuerName","String",false],["X509SerialNumber","http://www.w3.org/2000/09/xmldsig# X509SerialNumber","Integer",false]]};
