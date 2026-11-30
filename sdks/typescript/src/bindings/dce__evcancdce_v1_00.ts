export interface RawElement { XmlName: string; Attrs: ReadonlyArray<XmlAttribute>; InnerXML: string }
export interface XmlAttribute { Name: string; Value: string }
export type TAmb = string;
export type TCOrgaoIBGE = string;
export type TChDFe = string;
export type TCNPJ = string;
export type TCNPJOpc = string;
export type TCNPJVar = string;
export type TCodMunIBGE = string;
export type TCodUFIBGE = string;
export type TCodUFIBGEEX = string;
export type TCPF = string;
export type TCPFVar = string;
export type TData = string;
export type TDateTimeUTC = string;
export type TDec0302 = string;
export type TDec0302Opc = string;
export type TDec03020303 = string;
export type TDec0302a04 = string;
export type TDec0302a04Max100 = string;
export type TDec0302a04Opc = string;
export type TDec0303 = string;
export type TDec0303Opc = string;
export type TDec04020408 = string;
export type TDec0503 = string;
export type TDec0803 = string;
export type TDec0803Opc = string;
export type TDec0804 = string;
export type TDec0804Opc = string;
export type TDec0906 = string;
export type TDec0906Opc = string;
export type TDec0908 = string;
export type TDec0908Opc = string;
export type TDec11001104 = string;
export type TDec1104 = string;
export type TDec1104Opc = string;
export type TDec1203 = string;
export type TDec1203Opc = string;
export type TDec1204 = string;
export type TDec1204Opc = string;
export type TDec1302 = string;
export type TDec1302Opc = string;
export type TDec13021304 = string;
export type TDec13021306 = string;
export type TDec13021308 = string;
export interface TEventoInfEventoDetEvento {
    VersaoEvento: string;
    Any: ReadonlyArray<RawElement>;
}
export interface TEventoInfEvento {
    ID: string;
    COrgao: TCOrgaoIBGE;
    TpAmb: TAmb;
    TpEmit: string;
    CNPJAutor: TCNPJ;
    CNPJUsEmit?: TCNPJ;
    CPFUsEmit?: TCPF;
    IDOutrosUsEmit?: String;
    ChDCe: TChDFe;
    DhEvento: TDateTimeUTC;
    TpEvento: string;
    NSeqEvento: string;
    DetEvento: TEventoInfEventoDetEvento;
}
export interface TEvento {
    Versao: TVerEvento;
    InfEvento: TEventoInfEvento;
    Signature: SignatureType;
}
export type TIPv4 = string;
export type TIe = string;
export type TIeDest = string;
export type TJust = string;
export type TLatitude = string;
export type TLongitude = string;
export type TMed = string;
export type TModDCe = string;
export type TMotivo = string;
export type TNF = string;
export type TNSU = string;
export interface TProcEvento {
    Versao: TVerEvento;
    IpTransmissor?: TIPv4;
    NPortaCon?: string;
    DhConexao?: TDateTimeUTC;
    EventoDCe: TEvento;
    RetEventoDCe: TRetEvento;
}
export type TProt = string;
export type TRec = string;
export interface TRetEventoInfEvento {
    ID?: string;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    COrgao: TCOrgaoIBGE;
    CStat: TStat;
    XMotivo: TMotivo;
    ChDCe?: TChDFe;
    TpEvento?: string;
    XEvento?: string;
    NSeqEvento?: string;
    DhRegEvento?: TDateTimeUTC;
    NProt?: TProt;
}
export interface TRetEvento {
    Versao: string;
    InfEvento: TRetEventoInfEvento;
    Signature?: SignatureType;
}
export type TSerie = string;
export type TServ = string;
export type TStat = string;
export type TString = string;
export type TUF = string;
export type TUFSemEX = string;
export type TVerAplic = string;
export type TVerEvento = string;
export type Tano = string;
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
export interface EvCancDCeContent {
    DescEvento: string;
    NProt: TProt;
    XJust: TJust;
}
export interface EvCancDCe {
    XMLName: string;
    Content: EvCancDCeContent;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"EvCancDCe":[["XMLName","http://www.portalfiscal.inf.br/dce evCancDCe","string",false],["Content","","EvCancDCeContent",false]],"EvCancDCeContent":[["DescEvento","http://www.portalfiscal.inf.br/dce descEvento","string",false],["NProt","http://www.portalfiscal.inf.br/dce nProt","TProt",false],["XJust","http://www.portalfiscal.inf.br/dce xJust","TJust",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TEvento":[["Versao","versao,attr","TVerEvento",false],["InfEvento","http://www.portalfiscal.inf.br/dce infEvento","TEventoInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TEventoInfEvento":[["ID","Id,attr","string",false],["COrgao","http://www.portalfiscal.inf.br/dce cOrgao","TCOrgaoIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/dce tpAmb","TAmb",false],["TpEmit","http://www.portalfiscal.inf.br/dce tpEmit","string",false],["CNPJAutor","http://www.portalfiscal.inf.br/dce CNPJAutor","TCNPJ",false],["CNPJUsEmit","http://www.portalfiscal.inf.br/dce CNPJUsEmit,omitempty","TCNPJ",false],["CPFUsEmit","http://www.portalfiscal.inf.br/dce CPFUsEmit,omitempty","TCPF",false],["IDOutrosUsEmit","http://www.portalfiscal.inf.br/dce IdOutrosUsEmit,omitempty","String",false],["ChDCe","http://www.portalfiscal.inf.br/dce chDCe","TChDFe",false],["DhEvento","http://www.portalfiscal.inf.br/dce dhEvento","TDateTimeUTC",false],["TpEvento","http://www.portalfiscal.inf.br/dce tpEvento","string",false],["NSeqEvento","http://www.portalfiscal.inf.br/dce nSeqEvento","string",false],["DetEvento","http://www.portalfiscal.inf.br/dce detEvento","TEventoInfEventoDetEvento",false]],"TEventoInfEventoDetEvento":[["VersaoEvento","versaoEvento,attr","string",false],["Any",",any","RawElement",true]],"TProcEvento":[["Versao","versao,attr","TVerEvento",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","TDateTimeUTC",false],["EventoDCe","http://www.portalfiscal.inf.br/dce eventoDCe","TEvento",false],["RetEventoDCe","http://www.portalfiscal.inf.br/dce retEventoDCe","TRetEvento",false]],"TRetEvento":[["Versao","versao,attr","string",false],["InfEvento","http://www.portalfiscal.inf.br/dce infEvento","TRetEventoInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TRetEventoInfEvento":[["ID","Id,attr,omitempty","string",false],["TpAmb","http://www.portalfiscal.inf.br/dce tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/dce verAplic","TVerAplic",false],["COrgao","http://www.portalfiscal.inf.br/dce cOrgao","TCOrgaoIBGE",false],["CStat","http://www.portalfiscal.inf.br/dce cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/dce xMotivo","TMotivo",false],["ChDCe","http://www.portalfiscal.inf.br/dce chDCe,omitempty","TChDFe",false],["TpEvento","http://www.portalfiscal.inf.br/dce tpEvento,omitempty","string",false],["XEvento","http://www.portalfiscal.inf.br/dce xEvento,omitempty","string",false],["NSeqEvento","http://www.portalfiscal.inf.br/dce nSeqEvento,omitempty","string",false],["DhRegEvento","http://www.portalfiscal.inf.br/dce dhRegEvento,omitempty","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/dce nProt,omitempty","TProt",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
