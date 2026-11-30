export interface RawElement { XmlName: string; Attrs: ReadonlyArray<XmlAttribute>; InnerXML: string }
export interface XmlAttribute { Name: string; Value: string }
export type TAmb = string;
export type TCOrgaoIBGE = string;
export type TChDFe = string;
export type TCNPJ = string;
export type TCNPJOpc = string;
export type TCodMunIBGE = string;
export type TCodUFIBGE = string;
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
export interface TEventoInfEventoDetEvento {
    VersaoEvento: string;
    Any: ReadonlyArray<RawElement>;
}
export interface TEventoInfEventoInfSolicNFF {
    XSolic: string;
}
export interface TEventoInfEventoInfPAAPAASignature {
    SignatureValue: Base64Binary;
    RSAKeyValue: TRSAKeyValueType;
}
export interface TEventoInfEventoInfPAA {
    CNPJPAA: TCNPJ;
    PAASignature: TEventoInfEventoInfPAAPAASignature;
}
export interface TEventoInfEvento {
    ID: string;
    COrgao: TCOrgaoIBGE;
    TpAmb: TAmb;
    CNPJ?: TCNPJ;
    CPF?: TCPF;
    ChCTe: TChDFe;
    DhEvento: TDateTimeUTC;
    TpEvento: string;
    NSeqEvento: string;
    DetEvento: TEventoInfEventoDetEvento;
    InfSolicNFF?: TEventoInfEventoInfSolicNFF;
    InfPAA?: TEventoInfEventoInfPAA;
}
export interface TEvento {
    Versao: TVerEvento;
    InfEvento: TEventoInfEvento;
    Signature: SignatureType;
}
export type TFone = string;
export type TIPv4 = string;
export type TIe = string;
export type TIeDest = string;
export type TJust = string;
export type TLatitude = string;
export type TLongitude = string;
export type TMed = string;
export type TModCT = string;
export type TModCTOS = string;
export type TModCTCargaOS = string;
export type TModGTVe = string;
export type TModNF = string;
export type TModTransp = string;
export type TMotivo = string;
export type TNF = string;
export type TNSU = string;
export type TPlaca = string;
export interface TProcEvento {
    Versao: TVerEvento;
    IpTransmissor?: TIPv4;
    NPortaCon?: string;
    DhConexao?: TDateTimeUTC;
    EventoCTe: TEvento;
    RetEventoCTe: TRetEvento;
}
export type TProt = string;
export interface TRSAKeyValueType {
    Modulus: Base64Binary;
    Exponent: Base64Binary;
}
export type TRec = string;
export interface TRetEventoInfEvento {
    ID?: string;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    COrgao: TCOrgaoIBGE;
    CStat: TStat;
    XMotivo: TMotivo;
    ChCTe?: TChDFe;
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
export type TUFSemEX = string;
export type TUF = string;
export type TVerAplic = string;
export type TVerEvento = string;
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
export interface EvGTVContentInfGTVInfEspecie {
    TpEspecie: string;
    VEspecie?: TDec1302;
}
export interface EvGTVContentInfGTVRem {
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IE?: string;
    UF: TUF;
    XNome: string;
}
export interface EvGTVContentInfGTVDest {
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IE?: string;
    UF: TUF;
    XNome: string;
}
export interface EvGTVContentInfGTV {
    NDoc: string;
    ID: string;
    Serie?: string;
    Subserie?: string;
    DEmi: TData;
    NDV: string;
    QCarga: TDec1104;
    InfEspecie: ReadonlyArray<EvGTVContentInfGTVInfEspecie>;
    Rem: EvGTVContentInfGTVRem;
    Dest: EvGTVContentInfGTVDest;
    Placa?: TPlaca;
    UF?: TUF;
    RNTRC?: string;
}
export interface EvGTVContent {
    DescEvento: string;
    InfGTV: ReadonlyArray<EvGTVContentInfGTV>;
}
export interface EvGTV {
    XMLName: string;
    Content: EvGTVContent;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"EvGTV":[["XMLName","http://www.portalfiscal.inf.br/cte evGTV","string",false],["Content","","EvGTVContent",false]],"EvGTVContent":[["DescEvento","http://www.portalfiscal.inf.br/cte descEvento","string",false],["InfGTV","http://www.portalfiscal.inf.br/cte infGTV,omitempty","EvGTVContentInfGTV",true]],"EvGTVContentInfGTV":[["NDoc","http://www.portalfiscal.inf.br/cte nDoc","string",false],["ID","http://www.portalfiscal.inf.br/cte id","string",false],["Serie","http://www.portalfiscal.inf.br/cte serie,omitempty","string",false],["Subserie","http://www.portalfiscal.inf.br/cte subserie,omitempty","string",false],["DEmi","http://www.portalfiscal.inf.br/cte dEmi","TData",false],["NDV","http://www.portalfiscal.inf.br/cte nDV","string",false],["QCarga","http://www.portalfiscal.inf.br/cte qCarga","TDec1104",false],["InfEspecie","http://www.portalfiscal.inf.br/cte infEspecie,omitempty","EvGTVContentInfGTVInfEspecie",true],["Rem","http://www.portalfiscal.inf.br/cte rem","EvGTVContentInfGTVRem",false],["Dest","http://www.portalfiscal.inf.br/cte dest","EvGTVContentInfGTVDest",false],["Placa","http://www.portalfiscal.inf.br/cte placa,omitempty","TPlaca",false],["UF","http://www.portalfiscal.inf.br/cte UF,omitempty","TUF",false],["RNTRC","http://www.portalfiscal.inf.br/cte RNTRC,omitempty","string",false]],"EvGTVContentInfGTVDest":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/cte UF","TUF",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false]],"EvGTVContentInfGTVInfEspecie":[["TpEspecie","http://www.portalfiscal.inf.br/cte tpEspecie","string",false],["VEspecie","http://www.portalfiscal.inf.br/cte vEspecie,omitempty","TDec1302",false]],"EvGTVContentInfGTVRem":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/cte UF","TUF",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TEvento":[["Versao","versao,attr","TVerEvento",false],["InfEvento","http://www.portalfiscal.inf.br/cte infEvento","TEventoInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TEventoInfEvento":[["ID","Id,attr","string",false],["COrgao","http://www.portalfiscal.inf.br/cte cOrgao","TCOrgaoIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["ChCTe","http://www.portalfiscal.inf.br/cte chCTe","TChDFe",false],["DhEvento","http://www.portalfiscal.inf.br/cte dhEvento","TDateTimeUTC",false],["TpEvento","http://www.portalfiscal.inf.br/cte tpEvento","string",false],["NSeqEvento","http://www.portalfiscal.inf.br/cte nSeqEvento","string",false],["DetEvento","http://www.portalfiscal.inf.br/cte detEvento","TEventoInfEventoDetEvento",false],["InfSolicNFF","http://www.portalfiscal.inf.br/cte infSolicNFF,omitempty","TEventoInfEventoInfSolicNFF",false],["InfPAA","http://www.portalfiscal.inf.br/cte infPAA,omitempty","TEventoInfEventoInfPAA",false]],"TEventoInfEventoDetEvento":[["VersaoEvento","versaoEvento,attr","string",false],["Any",",any","RawElement",true]],"TEventoInfEventoInfPAA":[["CNPJPAA","http://www.portalfiscal.inf.br/cte CNPJPAA","TCNPJ",false],["PAASignature","http://www.portalfiscal.inf.br/cte PAASignature","TEventoInfEventoInfPAAPAASignature",false]],"TEventoInfEventoInfPAAPAASignature":[["SignatureValue","http://www.portalfiscal.inf.br/cte SignatureValue","Base64Binary",false],["RSAKeyValue","http://www.portalfiscal.inf.br/cte RSAKeyValue","TRSAKeyValueType",false]],"TEventoInfEventoInfSolicNFF":[["XSolic","http://www.portalfiscal.inf.br/cte xSolic","string",false]],"TProcEvento":[["Versao","versao,attr","TVerEvento",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","TDateTimeUTC",false],["EventoCTe","http://www.portalfiscal.inf.br/cte eventoCTe","TEvento",false],["RetEventoCTe","http://www.portalfiscal.inf.br/cte retEventoCTe","TRetEvento",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/cte Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/cte Exponent","Base64Binary",false]],"TRetEvento":[["Versao","versao,attr","string",false],["InfEvento","http://www.portalfiscal.inf.br/cte infEvento","TRetEventoInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TRetEventoInfEvento":[["ID","Id,attr,omitempty","string",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/cte verAplic","TVerAplic",false],["COrgao","http://www.portalfiscal.inf.br/cte cOrgao","TCOrgaoIBGE",false],["CStat","http://www.portalfiscal.inf.br/cte cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/cte xMotivo","TMotivo",false],["ChCTe","http://www.portalfiscal.inf.br/cte chCTe,omitempty","TChDFe",false],["TpEvento","http://www.portalfiscal.inf.br/cte tpEvento,omitempty","string",false],["XEvento","http://www.portalfiscal.inf.br/cte xEvento,omitempty","string",false],["NSeqEvento","http://www.portalfiscal.inf.br/cte nSeqEvento,omitempty","string",false],["DhRegEvento","http://www.portalfiscal.inf.br/cte dhRegEvento,omitempty","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/cte nProt,omitempty","TProt",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
