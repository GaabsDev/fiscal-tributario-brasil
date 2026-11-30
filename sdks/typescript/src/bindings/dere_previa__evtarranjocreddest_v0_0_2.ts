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
export type Integer = string;
export type String = string;
export interface DeREContentEvtArranjoCredDestIdeEvento {
    FinEvt: string;
    TpAmb: string;
    AplicEmi: string;
    VerAplic: string;
}
export interface DeREContentEvtArranjoCredDestIdeContrib {
    NrInsc: string;
}
export interface DeREContentEvtArranjoCredDestIdePeriodo {
    PerApur: string;
    SubPer: string;
}
export interface DeREContentEvtArranjoCredDestInfoOperGOperIdePartesInfoAdqAdqExterior {
    NIF?: string;
    CNaoNIF?: string;
    NrDocIdent?: string;
    CPais: string;
}
export interface DeREContentEvtArranjoCredDestInfoOperGOperIdePartesInfoAdq {
    CPF?: string;
    CNPJ?: string;
    CMun?: string;
    AdqExterior?: DeREContentEvtArranjoCredDestInfoOperGOperIdePartesInfoAdqAdqExterior;
}
export interface DeREContentEvtArranjoCredDestInfoOperGOperIdePartes {
    InfoAdq: DeREContentEvtArranjoCredDestInfoOperGOperIdePartesInfoAdq;
}
export interface DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGBCGVOper {
}
export interface DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGBCGDeducoes {
    VISSQNProp?: string;
    VISSQNOutro?: string;
    VPISCOFINS?: string;
    VSomaDeducoes?: string;
}
export interface DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGBCDetBC {
    VBCApur: string;
}
export interface DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGBC {
    GVOper: DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGBCGVOper;
    GDeducoes?: DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGBCGDeducoes;
    DetBC: DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGBCDetBC;
}
export interface DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGTributos {
    VBCTrib: string;
    PIBSMunTrib: string;
    VIBSMunTrib: string;
    PIBSUFTrib: string;
    VIBSUFTrib: string;
    PCBSTrib: string;
    VCBSTrib: string;
}
export interface DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOper {
    Seq: string;
    SeqRef?: string;
    DhOper: string;
    GBC: DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGBC;
    GTributos: DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGTributos;
}
export interface DeREContentEvtArranjoCredDestInfoOperGOperDadosOper {
    DetOper: ReadonlyArray<DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOper>;
}
export interface DeREContentEvtArranjoCredDestInfoOperGOper {
    ChAgrup: string;
    CodBC: string;
    ChAgrupRef?: string;
    IdePartes: DeREContentEvtArranjoCredDestInfoOperGOperIdePartes;
    DadosOper: DeREContentEvtArranjoCredDestInfoOperGOperDadosOper;
}
export interface DeREContentEvtArranjoCredDestInfoOper {
    GOper: DeREContentEvtArranjoCredDestInfoOperGOper;
}
export interface DeREContentEvtArranjoCredDest {
    ID: string;
    IdeEvento: DeREContentEvtArranjoCredDestIdeEvento;
    IdeContrib: DeREContentEvtArranjoCredDestIdeContrib;
    IdePeriodo: DeREContentEvtArranjoCredDestIdePeriodo;
    InfoOper: DeREContentEvtArranjoCredDestInfoOper;
}
export interface DeREContent {
    EvtArranjoCredDest: DeREContentEvtArranjoCredDest;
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
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"CanonicalizationMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","string",false],["Content","","CanonicalizationMethodType",false]],"CanonicalizationMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"DSAKeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# DSAKeyValue","string",false],["Content","","DSAKeyValueType",false]],"DSAKeyValueType":[["P","http://www.w3.org/2000/09/xmldsig# P,omitempty","CryptoBinary",false],["Q","http://www.w3.org/2000/09/xmldsig# Q,omitempty","CryptoBinary",false],["G","http://www.w3.org/2000/09/xmldsig# G,omitempty","CryptoBinary",false],["Y","http://www.w3.org/2000/09/xmldsig# Y","CryptoBinary",false],["J","http://www.w3.org/2000/09/xmldsig# J,omitempty","CryptoBinary",false],["Seed","http://www.w3.org/2000/09/xmldsig# Seed,omitempty","CryptoBinary",false],["PgenCounter","http://www.w3.org/2000/09/xmldsig# PgenCounter,omitempty","CryptoBinary",false]],"DeRE":[["XMLName","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 DeRE","string",false],["Content","","DeREContent",false]],"DeREContent":[["EvtArranjoCredDest","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 evtArranjoCredDest","DeREContentEvtArranjoCredDest",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"DeREContentEvtArranjoCredDest":[["ID","id,attr","string",false],["IdeEvento","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 ideEvento","DeREContentEvtArranjoCredDestIdeEvento",false],["IdeContrib","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 ideContrib","DeREContentEvtArranjoCredDestIdeContrib",false],["IdePeriodo","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 idePeriodo","DeREContentEvtArranjoCredDestIdePeriodo",false],["InfoOper","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 infoOper","DeREContentEvtArranjoCredDestInfoOper",false]],"DeREContentEvtArranjoCredDestIdeContrib":[["NrInsc","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 nrInsc","string",false]],"DeREContentEvtArranjoCredDestIdeEvento":[["FinEvt","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 finEvt","string",false],["TpAmb","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 tpAmb","string",false],["AplicEmi","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 aplicEmi","string",false],["VerAplic","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 verAplic","string",false]],"DeREContentEvtArranjoCredDestIdePeriodo":[["PerApur","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 perApur","string",false],["SubPer","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 subPer","string",false]],"DeREContentEvtArranjoCredDestInfoOper":[["GOper","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 gOper","DeREContentEvtArranjoCredDestInfoOperGOper",false]],"DeREContentEvtArranjoCredDestInfoOperGOper":[["ChAgrup","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 chAgrup","string",false],["CodBC","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 codBC","string",false],["ChAgrupRef","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 chAgrupRef,omitempty","string",false],["IdePartes","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 idePartes","DeREContentEvtArranjoCredDestInfoOperGOperIdePartes",false],["DadosOper","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 dadosOper","DeREContentEvtArranjoCredDestInfoOperGOperDadosOper",false]],"DeREContentEvtArranjoCredDestInfoOperGOperDadosOper":[["DetOper","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 detOper,omitempty","DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOper",true]],"DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOper":[["Seq","seq,attr","string",false],["SeqRef","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 seqRef,omitempty","string",false],["DhOper","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 dhOper","string",false],["GBC","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 gBC","DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGBC",false],["GTributos","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 gTributos","DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGTributos",false]],"DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGBC":[["GVOper","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 gVOper","DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGBCGVOper",false],["GDeducoes","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 gDeducoes,omitempty","DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGBCGDeducoes",false],["DetBC","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 detBC","DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGBCDetBC",false]],"DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGBCDetBC":[["VBCApur","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 vBCApur","string",false]],"DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGBCGDeducoes":[["VISSQNProp","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 vISSQNProp,omitempty","string",false],["VISSQNOutro","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 vISSQNOutro,omitempty","string",false],["VPISCOFINS","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 vPisCofins,omitempty","string",false],["VSomaDeducoes","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 vSomaDeducoes,omitempty","string",false]],"DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGBCGVOper":[],"DeREContentEvtArranjoCredDestInfoOperGOperDadosOperDetOperGTributos":[["VBCTrib","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 vBCTrib","string",false],["PIBSMunTrib","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 pIBSMunTrib","string",false],["VIBSMunTrib","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 vIBSMunTrib","string",false],["PIBSUFTrib","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 pIBSUFTrib","string",false],["VIBSUFTrib","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 vIBSUFTrib","string",false],["PCBSTrib","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 pCBSTrib","string",false],["VCBSTrib","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 vCBSTrib","string",false]],"DeREContentEvtArranjoCredDestInfoOperGOperIdePartes":[["InfoAdq","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 infoAdq","DeREContentEvtArranjoCredDestInfoOperGOperIdePartesInfoAdq",false]],"DeREContentEvtArranjoCredDestInfoOperGOperIdePartesInfoAdq":[["CPF","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 CPF,omitempty","string",false],["CNPJ","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 CNPJ,omitempty","string",false],["CMun","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 cMun,omitempty","string",false],["AdqExterior","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 adqExterior,omitempty","DeREContentEvtArranjoCredDestInfoOperGOperIdePartesInfoAdqAdqExterior",false]],"DeREContentEvtArranjoCredDestInfoOperGOperIdePartesInfoAdqAdqExterior":[["NIF","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 NIF,omitempty","string",false],["CNaoNIF","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 cNaoNIF,omitempty","string",false],["NrDocIdent","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 nrDocIdent,omitempty","string",false],["CPais","http://www.dere.gov.br/schemas/evtArranjoCredDest/v0_0_2 cPais","string",false]],"DigestMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# DigestMethod","string",false],["Content","","DigestMethodType",false]],"DigestMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"DigestValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# DigestValue","string",false],["Value",",chardata","DigestValueType",false]],"KeyInfo":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyInfo","string",false],["Content","","KeyInfoType",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"KeyName":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyName","string",false],["Value",",chardata","String",false]],"KeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyValue","string",false],["Content","","KeyValueType",false]],"KeyValueType":[["InnerXML",",innerxml","string",false]],"Manifest":[["XMLName","http://www.w3.org/2000/09/xmldsig# Manifest","string",false],["Content","","ManifestType",false]],"ManifestType":[["ID","Id,attr,omitempty","ID",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference,omitempty","ReferenceType",true]],"MgmtData":[["XMLName","http://www.w3.org/2000/09/xmldsig# MgmtData","string",false],["Value",",chardata","String",false]],"Object":[["XMLName","http://www.w3.org/2000/09/xmldsig# Object","string",false],["Content","","ObjectType",false]],"ObjectType":[["ID","Id,attr,omitempty","ID",false],["MimeType","MimeType,attr,omitempty","String",false],["Encoding","Encoding,attr,omitempty","AnyURI",false],["InnerXML",",innerxml","string",false]],"PGPData":[["XMLName","http://www.w3.org/2000/09/xmldsig# PGPData","string",false],["Content","","PGPDataType",false]],"PGPDataType":[["InnerXML",",innerxml","string",false]],"RSAKeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# RSAKeyValue","string",false],["Content","","RSAKeyValueType",false]],"RSAKeyValueType":[["Modulus","http://www.w3.org/2000/09/xmldsig# Modulus","CryptoBinary",false],["Exponent","http://www.w3.org/2000/09/xmldsig# Exponent","CryptoBinary",false]],"Reference":[["XMLName","http://www.w3.org/2000/09/xmldsig# Reference","string",false],["Content","","ReferenceType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr,omitempty","AnyURI",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms,omitempty","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","DigestMethodType",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"RetrievalMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# RetrievalMethod","string",false],["Content","","RetrievalMethodType",false]],"RetrievalMethodType":[["URI","URI,attr,omitempty","AnyURI",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms,omitempty","TransformsType",false]],"SPKIData":[["XMLName","http://www.w3.org/2000/09/xmldsig# SPKIData","string",false],["Content","","SPKIDataType",false]],"SPKIDataType":[["InnerXML",",innerxml","string",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureMethod","string",false],["Content","","SignatureMethodType",false]],"SignatureMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"SignatureProperties":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureProperties","string",false],["Content","","SignaturePropertiesType",false]],"SignaturePropertiesType":[["ID","Id,attr,omitempty","ID",false],["SignatureProperty","http://www.w3.org/2000/09/xmldsig# SignatureProperty,omitempty","SignaturePropertyType",true]],"SignatureProperty":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureProperty","string",false],["Content","","SignaturePropertyType",false]],"SignaturePropertyType":[["Target","Target,attr","AnyURI",false],["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo,omitempty","KeyInfoType",false],["Object","http://www.w3.org/2000/09/xmldsig# Object,omitempty","ObjectType",true]],"SignatureValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureValue","string",false],["Content","","SignatureValueType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfo":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignedInfo","string",false],["Content","","SignedInfoType",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","CanonicalizationMethodType",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignatureMethodType",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference,omitempty","ReferenceType",true]],"Transform":[["XMLName","http://www.w3.org/2000/09/xmldsig# Transform","string",false],["Content","","TransformType",false]],"TransformType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"Transforms":[["XMLName","http://www.w3.org/2000/09/xmldsig# Transforms","string",false],["Content","","TransformsType",false]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509Data":[["XMLName","http://www.w3.org/2000/09/xmldsig# X509Data","string",false],["Content","","X509DataType",false]],"X509DataType":[["InnerXML",",innerxml","string",false]],"X509IssuerSerialType":[["X509IssuerName","http://www.w3.org/2000/09/xmldsig# X509IssuerName","String",false],["X509SerialNumber","http://www.w3.org/2000/09/xmldsig# X509SerialNumber","Integer",false]]};
