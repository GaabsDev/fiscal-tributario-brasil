export interface RawElement { XmlName: string; Attrs: ReadonlyArray<XmlAttribute>; InnerXML: string }
export interface XmlAttribute { Name: string; Value: string }
export type TAmb = string;
export type TCOrgaoIBGE = string;
export type TChCTe = string;
export type TChMDFe = string;
export type TChNFe = string;
export type TCNPJ = string;
export type TCNPJOpc = string;
export type TCodMunIBGE = string;
export type TCodUFIBGE = string;
export type TCodUFIBGEEX = string;
export interface TConsSitMDFe {
    Versao: string;
    TpAmb: TAmb;
    XServ: TServ;
    ChMDFe: TChNFe;
}
export type TCPF = string;
export type TCPFVar = string;
export type TData = string;
export type TDateTimeUTC = string;
export type TDec0302 = string;
export type TDec0302Opc = string;
export type TDec03020303 = string;
export type TDec0303 = string;
export type TDec0803 = string;
export type TDec0803Opc = string;
export type TDec0804 = string;
export type TDec0804Opc = string;
export type TDec0906Opc = string;
export type TDec1104 = string;
export type TDec1104Opc = string;
export type TDec1203 = string;
export type TDec1203Opc = string;
export type TDec1204 = string;
export type TDec1204Opc = string;
export type TDec1302 = string;
export type TDec1302Opc = string;
export type TEmit = string;
export type TIPv4 = string;
export type TIe = string;
export type TIeDest = string;
export type TJust = string;
export type TLatitude = string;
export type TLongitude = string;
export type TMed = string;
export type TModMD = string;
export type TMotivo = string;
export type TNF = string;
export type TNSU = string;
export type TPlaca = string;
export type TProt = string;
export interface TRSAKeyValueType {
    Modulus: Base64Binary;
    Exponent: Base64Binary;
}
export type TRec = string;
export interface TRetConsSitMDFeProtMDFe {
    Versao: string;
    Any: ReadonlyArray<RawElement>;
}
export interface TRetConsSitMDFeProcEventoMDFe {
    Versao: string;
    Any: ReadonlyArray<RawElement>;
}
export interface TRetConsSitMDFeProcInfraSA {
    NProtDTe: TProt;
    DhProt: TDateTimeUTC;
}
export interface TRetConsSitMDFe {
    Versao: TVerConsSitMDFe;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    CStat: TStat;
    XMotivo: TMotivo;
    CUF: TCodUFIBGE;
    ProtMDFe?: TRetConsSitMDFeProtMDFe;
    ProcEventoMDFe: ReadonlyArray<TRetConsSitMDFeProcEventoMDFe>;
    ProcInfraSA?: TRetConsSitMDFeProcInfraSA;
}
export type TSegCodBarra = string;
export type TSerie = string;
export type TServ = string;
export type TStat = string;
export type TString = string;
export type TTransp = string;
export type TUF = string;
export type TVerAplic = string;
export type TVerConsSitMDFe = string;
export type Tano = string;
export type TtipoUnidCarga = string;
export type TtipoUnidTransp = string;
export type DigestValueType = string;
export interface KeyInfoType {
    ID?: ID;
    X509Data: X509DataType;
}
export interface ReferenceTypeDigestMethod {
    Algorithm: AnyURI;
}
export interface ReferenceType {
    ID?: ID;
    URI: string;
    TypeField?: AnyURI;
    Transforms: TransformsType;
    DigestMethod: ReferenceTypeDigestMethod;
    DigestValue: DigestValueType;
}
export interface SignatureType {
    ID?: ID;
    SignedInfo: SignedInfoType;
    SignatureValue: SignatureValueType;
    KeyInfo: KeyInfoType;
}
export interface SignatureValueType {
    Value: Base64Binary;
    ID?: ID;
}
export interface SignedInfoTypeCanonicalizationMethod {
    Algorithm: AnyURI;
}
export interface SignedInfoTypeSignatureMethod {
    Algorithm: AnyURI;
}
export interface SignedInfoType {
    ID?: ID;
    CanonicalizationMethod: SignedInfoTypeCanonicalizationMethod;
    SignatureMethod: SignedInfoTypeSignatureMethod;
    Reference: ReferenceType;
}
export type TTransformURI = string;
export interface TransformType {
    Algorithm: TTransformURI;
    XPath: ReadonlyArray<String>;
}
export interface TransformsType {
    Transform: ReadonlyArray<TransformType>;
}
export interface X509DataType {
    X509Certificate: Base64Binary;
}
export type ID = string;
export type AnyURI = string;
export type Base64Binary = string;
export type String = string;
export interface RetConsSitMDFe {
    XMLName: string;
    Content: TRetConsSitMDFe;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"RetConsSitMDFe":[["XMLName","http://www.portalfiscal.inf.br/mdfe retConsSitMDFe","string",false],["Content","","TRetConsSitMDFe",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TConsSitMDFe":[["Versao","versao,attr","string",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","TAmb",false],["XServ","http://www.portalfiscal.inf.br/mdfe xServ","TServ",false],["ChMDFe","http://www.portalfiscal.inf.br/mdfe chMDFe","TChNFe",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/mdfe Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/mdfe Exponent","Base64Binary",false]],"TRetConsSitMDFe":[["Versao","versao,attr","TVerConsSitMDFe",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/mdfe verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/mdfe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/mdfe xMotivo","TMotivo",false],["CUF","http://www.portalfiscal.inf.br/mdfe cUF","TCodUFIBGE",false],["ProtMDFe","http://www.portalfiscal.inf.br/mdfe protMDFe,omitempty","TRetConsSitMDFeProtMDFe",false],["ProcEventoMDFe","http://www.portalfiscal.inf.br/mdfe procEventoMDFe,omitempty","TRetConsSitMDFeProcEventoMDFe",true],["ProcInfraSA","http://www.portalfiscal.inf.br/mdfe procInfraSA,omitempty","TRetConsSitMDFeProcInfraSA",false]],"TRetConsSitMDFeProcEventoMDFe":[["Versao","versao,attr","string",false],["Any",",any","RawElement",true]],"TRetConsSitMDFeProcInfraSA":[["NProtDTe","http://www.portalfiscal.inf.br/mdfe nProtDTe","TProt",false],["DhProt","http://www.portalfiscal.inf.br/mdfe dhProt","TDateTimeUTC",false]],"TRetConsSitMDFeProtMDFe":[["Versao","versao,attr","string",false],["Any",",any","RawElement",true]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
