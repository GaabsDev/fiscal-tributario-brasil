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
export interface TEventoInfEventoDetEvento {
    VersaoEvento: TVerEvento;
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
    ChMDFe: TChMDFe;
    DhEvento: TDateTimeUTC;
    TpEvento: String;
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
export interface TProcEvento {
    Versao: TVerEvento;
    IpTransmissor?: TIPv4;
    NPortaCon?: string;
    DhConexao?: TDateTimeUTC;
    EventoMDFe: TEvento;
    RetEventoMDFe: TRetEvento;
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
    ChMDFe?: TChMDFe;
    TpEvento?: string;
    XEvento?: string;
    NSeqEvento?: string;
    DhRegEvento?: TDateTimeUTC;
    NProt?: TProt;
}
export interface TRetEvento {
    Versao: TVerEvento;
    InfEvento: TRetEventoInfEvento;
    Signature?: SignatureType;
}
export type TSegCodBarra = string;
export type TSerie = string;
export type TServ = string;
export type TStat = string;
export type TString = string;
export type TTransp = string;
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
export interface EvPagtoOperMDFeContentInfViagens {
    QtdViagens: string;
    NroViagem: string;
}
export interface EvPagtoOperMDFeContentInfPagComp {
    TpComp: string;
    VComp: TDec1302;
    XComp?: string;
}
export interface EvPagtoOperMDFeContentInfPagInfPrazo {
    NParcela: string;
    DVenc: TData;
    VParcela: TDec1302Opc;
}
export interface EvPagtoOperMDFeContentInfPagInfBanc {
    CodBanco?: string;
    CodAgencia?: string;
    CNPJIPEF?: TCNPJOpc;
    PIX?: string;
}
export interface EvPagtoOperMDFeContentInfPag {
    XNome?: string;
    CPF?: TCPF;
    CNPJ?: TCNPJOpc;
    IDEstrangeiro?: string;
    Comp: ReadonlyArray<EvPagtoOperMDFeContentInfPagComp>;
    VContrato: TDec1302;
    IndPag: string;
    VAdiant?: TDec1302;
    IndAntecipaAdiant?: string;
    InfPrazo: ReadonlyArray<EvPagtoOperMDFeContentInfPagInfPrazo>;
    TpAntecip?: string;
    InfBanc: EvPagtoOperMDFeContentInfPagInfBanc;
}
export interface EvPagtoOperMDFeContent {
    DescEvento: string;
    NProt: TProt;
    InfViagens: EvPagtoOperMDFeContentInfViagens;
    InfPag: ReadonlyArray<EvPagtoOperMDFeContentInfPag>;
}
export interface EvPagtoOperMDFe {
    XMLName: string;
    Content: EvPagtoOperMDFeContent;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"EvPagtoOperMDFe":[["XMLName","http://www.portalfiscal.inf.br/mdfe evPagtoOperMDFe","string",false],["Content","","EvPagtoOperMDFeContent",false]],"EvPagtoOperMDFeContent":[["DescEvento","http://www.portalfiscal.inf.br/mdfe descEvento","string",false],["NProt","http://www.portalfiscal.inf.br/mdfe nProt","TProt",false],["InfViagens","http://www.portalfiscal.inf.br/mdfe infViagens","EvPagtoOperMDFeContentInfViagens",false],["InfPag","http://www.portalfiscal.inf.br/mdfe infPag,omitempty","EvPagtoOperMDFeContentInfPag",true]],"EvPagtoOperMDFeContentInfPag":[["XNome","http://www.portalfiscal.inf.br/mdfe xNome,omitempty","string",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false],["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJOpc",false],["IDEstrangeiro","http://www.portalfiscal.inf.br/mdfe idEstrangeiro,omitempty","string",false],["Comp","http://www.portalfiscal.inf.br/mdfe Comp,omitempty","EvPagtoOperMDFeContentInfPagComp",true],["VContrato","http://www.portalfiscal.inf.br/mdfe vContrato","TDec1302",false],["IndPag","http://www.portalfiscal.inf.br/mdfe indPag","string",false],["VAdiant","http://www.portalfiscal.inf.br/mdfe vAdiant,omitempty","TDec1302",false],["IndAntecipaAdiant","http://www.portalfiscal.inf.br/mdfe indAntecipaAdiant,omitempty","string",false],["InfPrazo","http://www.portalfiscal.inf.br/mdfe infPrazo,omitempty","EvPagtoOperMDFeContentInfPagInfPrazo",true],["TpAntecip","http://www.portalfiscal.inf.br/mdfe tpAntecip,omitempty","string",false],["InfBanc","http://www.portalfiscal.inf.br/mdfe infBanc","EvPagtoOperMDFeContentInfPagInfBanc",false]],"EvPagtoOperMDFeContentInfPagComp":[["TpComp","http://www.portalfiscal.inf.br/mdfe tpComp","string",false],["VComp","http://www.portalfiscal.inf.br/mdfe vComp","TDec1302",false],["XComp","http://www.portalfiscal.inf.br/mdfe xComp,omitempty","string",false]],"EvPagtoOperMDFeContentInfPagInfBanc":[["CodBanco","http://www.portalfiscal.inf.br/mdfe codBanco,omitempty","string",false],["CodAgencia","http://www.portalfiscal.inf.br/mdfe codAgencia,omitempty","string",false],["CNPJIPEF","http://www.portalfiscal.inf.br/mdfe CNPJIPEF,omitempty","TCNPJOpc",false],["PIX","http://www.portalfiscal.inf.br/mdfe PIX,omitempty","string",false]],"EvPagtoOperMDFeContentInfPagInfPrazo":[["NParcela","http://www.portalfiscal.inf.br/mdfe nParcela","string",false],["DVenc","http://www.portalfiscal.inf.br/mdfe dVenc","TData",false],["VParcela","http://www.portalfiscal.inf.br/mdfe vParcela","TDec1302Opc",false]],"EvPagtoOperMDFeContentInfViagens":[["QtdViagens","http://www.portalfiscal.inf.br/mdfe qtdViagens","string",false],["NroViagem","http://www.portalfiscal.inf.br/mdfe nroViagem","string",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TEvento":[["Versao","versao,attr","TVerEvento",false],["InfEvento","http://www.portalfiscal.inf.br/mdfe infEvento","TEventoInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TEventoInfEvento":[["ID","Id,attr","string",false],["COrgao","http://www.portalfiscal.inf.br/mdfe cOrgao","TCOrgaoIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","TAmb",false],["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false],["ChMDFe","http://www.portalfiscal.inf.br/mdfe chMDFe","TChMDFe",false],["DhEvento","http://www.portalfiscal.inf.br/mdfe dhEvento","TDateTimeUTC",false],["TpEvento","http://www.portalfiscal.inf.br/mdfe tpEvento","String",false],["NSeqEvento","http://www.portalfiscal.inf.br/mdfe nSeqEvento","string",false],["DetEvento","http://www.portalfiscal.inf.br/mdfe detEvento","TEventoInfEventoDetEvento",false],["InfSolicNFF","http://www.portalfiscal.inf.br/mdfe infSolicNFF,omitempty","TEventoInfEventoInfSolicNFF",false],["InfPAA","http://www.portalfiscal.inf.br/mdfe infPAA,omitempty","TEventoInfEventoInfPAA",false]],"TEventoInfEventoDetEvento":[["VersaoEvento","versaoEvento,attr","TVerEvento",false],["Any",",any","RawElement",true]],"TEventoInfEventoInfPAA":[["CNPJPAA","http://www.portalfiscal.inf.br/mdfe CNPJPAA","TCNPJ",false],["PAASignature","http://www.portalfiscal.inf.br/mdfe PAASignature","TEventoInfEventoInfPAAPAASignature",false]],"TEventoInfEventoInfPAAPAASignature":[["SignatureValue","http://www.portalfiscal.inf.br/mdfe SignatureValue","Base64Binary",false],["RSAKeyValue","http://www.portalfiscal.inf.br/mdfe RSAKeyValue","TRSAKeyValueType",false]],"TEventoInfEventoInfSolicNFF":[["XSolic","http://www.portalfiscal.inf.br/mdfe xSolic","string",false]],"TProcEvento":[["Versao","versao,attr","TVerEvento",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","TDateTimeUTC",false],["EventoMDFe","http://www.portalfiscal.inf.br/mdfe eventoMDFe","TEvento",false],["RetEventoMDFe","http://www.portalfiscal.inf.br/mdfe retEventoMDFe","TRetEvento",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/mdfe Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/mdfe Exponent","Base64Binary",false]],"TRetEvento":[["Versao","versao,attr","TVerEvento",false],["InfEvento","http://www.portalfiscal.inf.br/mdfe infEvento","TRetEventoInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TRetEventoInfEvento":[["ID","Id,attr,omitempty","string",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/mdfe verAplic","TVerAplic",false],["COrgao","http://www.portalfiscal.inf.br/mdfe cOrgao","TCOrgaoIBGE",false],["CStat","http://www.portalfiscal.inf.br/mdfe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/mdfe xMotivo","TMotivo",false],["ChMDFe","http://www.portalfiscal.inf.br/mdfe chMDFe,omitempty","TChMDFe",false],["TpEvento","http://www.portalfiscal.inf.br/mdfe tpEvento,omitempty","string",false],["XEvento","http://www.portalfiscal.inf.br/mdfe xEvento,omitempty","string",false],["NSeqEvento","http://www.portalfiscal.inf.br/mdfe nSeqEvento,omitempty","string",false],["DhRegEvento","http://www.portalfiscal.inf.br/mdfe dhRegEvento,omitempty","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/mdfe nProt,omitempty","TProt",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
