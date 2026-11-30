export interface RawElement { XmlName: string; Attrs: ReadonlyArray<XmlAttribute>; InnerXML: string }
export interface XmlAttribute { Name: string; Value: string }
export type TAmb = string;
export type TCOrgaoIBGE = string;
export type TCRT = string;
export type TChDFe = string;
export type TCNPJ = string;
export type TCNPJOpc = string;
export type TCNPJVar = string;
export type TCodMunIBGE = string;
export type TCodUFIBGE = string;
export type TCodUFIBGEEX = string;
export type TCompet = string;
export type TCPF = string;
export type TCPFVar = string;
export interface TDCeInfDCeIde {
    CUF: TCodUFIBGE;
    CDC: string;
    Mod: TModDCe;
    Serie: TSerie;
    NDC: TNF;
    DhEmi: TDateTimeUTC;
    TpEmis: TtpEmis;
    TpEmit: string;
    NSiteAutoriz: string;
    CDV: string;
    TpAmb: TAmb;
    VerProc: string;
}
export interface TDCeInfDCeEmit {
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IDOutros?: string;
    XNome: string;
    EnderEmit: TEndeEmi;
}
export interface TDCeInfDCeFisco {
    CNPJ: TCNPJOpc;
    XOrgao: string;
    UF: TUF;
}
export interface TDCeInfDCeMarketplace {
    CNPJ: TCNPJOpc;
    XNome: string;
    Site: string;
}
export interface TDCeInfDCeTransportadora {
    CNPJ: TCNPJOpc;
    XNome: string;
}
export interface TDCeInfDCeECT {
    CNPJ: TCNPJOpc;
    XNome: string;
}
export interface TDCeInfDCeDest {
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IDOutros?: string;
    XNome: string;
    EnderDest: TEndeDest;
}
export interface TDCeInfDCeAutXML {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
}
export interface TDCeInfDCeDetProd {
    XProd: string;
    NCM: string;
    QCom: TDec1104Opc;
    VUnCom: string;
    VProd: string;
}
export interface TDCeInfDCeDet {
    NItem: string;
    Prod: TDCeInfDCeDetProd;
    InfAdProd?: string;
}
export interface TDCeInfDCeTotal {
    VDC: TDec1302;
}
export interface TDCeInfDCeTransp {
    ModTrans: string;
    CNPJTransp: TCNPJOpc;
}
export interface TDCeInfDCeInfAdicObsEmit {
    XCampo?: string;
    XTexto: string;
}
export interface TDCeInfDCeInfAdicObsFisco {
    XCampo?: string;
    XTexto: string;
}
export interface TDCeInfDCeInfAdicObsMarketplace {
    XCampo?: string;
    XTexto: string;
}
export interface TDCeInfDCeInfAdicObsECT {
    XCampo?: string;
    XTexto: string;
}
export interface TDCeInfDCeInfAdic {
    InfAdFisco?: string;
    InfCpl?: string;
    InfAdMarketplace?: string;
    InfAdECT?: string;
    ObsEmit: ReadonlyArray<TDCeInfDCeInfAdicObsEmit>;
    ObsFisco: ReadonlyArray<TDCeInfDCeInfAdicObsFisco>;
    ObsMarketplace: ReadonlyArray<TDCeInfDCeInfAdicObsMarketplace>;
    ObsECT: ReadonlyArray<TDCeInfDCeInfAdicObsECT>;
}
export interface TDCeInfDCeInfDec {
    XObs1: string;
    XObs2: string;
}
export interface TDCeInfDCe {
    Versao: TVerDCe;
    ID: string;
    Ide: TDCeInfDCeIde;
    Emit: TDCeInfDCeEmit;
    Fisco?: TDCeInfDCeFisco;
    Marketplace?: TDCeInfDCeMarketplace;
    Transportadora?: TDCeInfDCeTransportadora;
    ECT?: TDCeInfDCeECT;
    Dest: TDCeInfDCeDest;
    AutXML: ReadonlyArray<TDCeInfDCeAutXML>;
    Det: ReadonlyArray<TDCeInfDCeDet>;
    Total: TDCeInfDCeTotal;
    Transp: TDCeInfDCeTransp;
    InfAdic?: TDCeInfDCeInfAdic;
    InfDec: TDCeInfDCeInfDec;
}
export interface TDCeInfSolicDCe {
    XSolic: string;
}
export interface TDCeInfDCeSupl {
    QRCodDCe: string;
    URLChave: string;
}
export interface TDCe {
    InfDCe: TDCeInfDCe;
    InfSolicDCe: TDCeInfSolicDCe;
    InfDCeSupl: TDCeInfDCeSupl;
    Signature: SignatureType;
}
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
export type TDoc = string;
export type TEmail = string;
export interface TEndeDest {
    XLgr: string;
    Nro: string;
    XCpl?: string;
    XBairro: string;
    CMun: TCodMunIBGE;
    XMun: string;
    UF: TUF;
    CEP: string;
    CPais: string;
    XPais: string;
    Fone?: string;
    Email?: TEmail;
}
export interface TEndeEmi {
    XLgr: string;
    Nro: string;
    XCpl?: string;
    XBairro: string;
    CMun: TCodMunIBGE;
    XMun: string;
    UF: TUF;
    CEP: string;
    CPais: string;
    XPais: string;
    Fone?: string;
}
export interface TEndereco {
    XLgr: string;
    Nro: string;
    XCpl?: string;
    XBairro: string;
    CMun: TCodMunIBGE;
    XMun: string;
    CEP?: string;
    UF: TUF;
    CPais?: string;
    XPais?: string;
    Fone?: string;
    Email?: TEmail;
}
export type TFinDCe = string;
export type TIPv4 = string;
export type TIe = string;
export type TIeDest = string;
export interface TImp {
}
export type TJust = string;
export type TLatitude = string;
export type TLongitude = string;
export type TMed = string;
export type TModDCe = string;
export type TMotivo = string;
export type TNF = string;
export type TNSU = string;
export type TProcEmi = string;
export type TProt = string;
export interface TProtDCeInfProt {
    ID?: ID;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    ChDCe: TChDFe;
    DhRecbto: TDateTimeUTC;
    NProt?: TProt;
    DigVal?: DigestValueType;
    CStat: string;
    XMotivo: TMotivo;
}
export interface TProtDCeInfFisco {
    CMsg: string;
    XMsg: TMotivo;
}
export interface TProtDCe {
    Versao: TVerDCe;
    InfProt: TProtDCeInfProt;
    InfFisco?: TProtDCeInfFisco;
    Signature?: SignatureType;
}
export type TRec = string;
export interface TRetDCe {
    Versao: TVerDCe;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    CStat: TStat;
    XMotivo: TMotivo;
    CUF: TCodUFIBGE;
    DhRecbto: TDateTimeUTC;
    ProtDCe?: TProtDCe;
}
export type TSerie = string;
export type TServ = string;
export type TStat = string;
export type TString = string;
export type TTime = string;
export type TUF = string;
export type TUFSemEX = string;
export type TUtilizacao = string;
export type TVerAplic = string;
export type TVerDCe = string;
export type Tano = string;
export type TtpEmis = string;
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
export interface DCeProcContent {
    Versao: TVerDCe;
    IpTransmissor?: TIPv4;
    NPortaCon?: string;
    DhConexao?: TDateTimeUTC;
    DCe: TDCe;
    ProtDCe: TProtDCe;
}
export interface DCeProc {
    XMLName: string;
    Content: DCeProcContent;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"DCeProc":[["XMLName","http://www.portalfiscal.inf.br/dce dceProc","string",false],["Content","","DCeProcContent",false]],"DCeProcContent":[["Versao","versao,attr","TVerDCe",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","TDateTimeUTC",false],["DCe","http://www.portalfiscal.inf.br/dce DCe","TDCe",false],["ProtDCe","http://www.portalfiscal.inf.br/dce protDCe","TProtDCe",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TDCe":[["InfDCe","http://www.portalfiscal.inf.br/dce infDCe","TDCeInfDCe",false],["InfSolicDCe","http://www.portalfiscal.inf.br/dce infSolicDCe","TDCeInfSolicDCe",false],["InfDCeSupl","http://www.portalfiscal.inf.br/dce infDCeSupl","TDCeInfDCeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TDCeInfDCe":[["Versao","versao,attr","TVerDCe",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/dce ide","TDCeInfDCeIde",false],["Emit","http://www.portalfiscal.inf.br/dce emit","TDCeInfDCeEmit",false],["Fisco","http://www.portalfiscal.inf.br/dce Fisco,omitempty","TDCeInfDCeFisco",false],["Marketplace","http://www.portalfiscal.inf.br/dce Marketplace,omitempty","TDCeInfDCeMarketplace",false],["Transportadora","http://www.portalfiscal.inf.br/dce Transportadora,omitempty","TDCeInfDCeTransportadora",false],["ECT","http://www.portalfiscal.inf.br/dce ECT,omitempty","TDCeInfDCeECT",false],["Dest","http://www.portalfiscal.inf.br/dce dest","TDCeInfDCeDest",false],["AutXML","http://www.portalfiscal.inf.br/dce autXML,omitempty","TDCeInfDCeAutXML",true],["Det","http://www.portalfiscal.inf.br/dce det,omitempty","TDCeInfDCeDet",true],["Total","http://www.portalfiscal.inf.br/dce total","TDCeInfDCeTotal",false],["Transp","http://www.portalfiscal.inf.br/dce transp","TDCeInfDCeTransp",false],["InfAdic","http://www.portalfiscal.inf.br/dce infAdic,omitempty","TDCeInfDCeInfAdic",false],["InfDec","http://www.portalfiscal.inf.br/dce infDec","TDCeInfDCeInfDec",false]],"TDCeInfDCeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/dce CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/dce CPF,omitempty","TCPF",false]],"TDCeInfDCeDest":[["CNPJ","http://www.portalfiscal.inf.br/dce CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/dce CPF,omitempty","TCPF",false],["IDOutros","http://www.portalfiscal.inf.br/dce idOutros,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/dce xNome","string",false],["EnderDest","http://www.portalfiscal.inf.br/dce enderDest","TEndeDest",false]],"TDCeInfDCeDet":[["NItem","nItem,attr","string",false],["Prod","http://www.portalfiscal.inf.br/dce prod","TDCeInfDCeDetProd",false],["InfAdProd","http://www.portalfiscal.inf.br/dce infAdProd,omitempty","string",false]],"TDCeInfDCeDetProd":[["XProd","http://www.portalfiscal.inf.br/dce xProd","string",false],["NCM","http://www.portalfiscal.inf.br/dce NCM","string",false],["QCom","http://www.portalfiscal.inf.br/dce qCom","TDec1104Opc",false],["VUnCom","http://www.portalfiscal.inf.br/dce vUnCom","string",false],["VProd","http://www.portalfiscal.inf.br/dce vProd","string",false]],"TDCeInfDCeECT":[["CNPJ","http://www.portalfiscal.inf.br/dce CNPJ","TCNPJOpc",false],["XNome","http://www.portalfiscal.inf.br/dce xNome","string",false]],"TDCeInfDCeEmit":[["CNPJ","http://www.portalfiscal.inf.br/dce CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/dce CPF,omitempty","TCPF",false],["IDOutros","http://www.portalfiscal.inf.br/dce idOutros,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/dce xNome","string",false],["EnderEmit","http://www.portalfiscal.inf.br/dce enderEmit","TEndeEmi",false]],"TDCeInfDCeFisco":[["CNPJ","http://www.portalfiscal.inf.br/dce CNPJ","TCNPJOpc",false],["XOrgao","http://www.portalfiscal.inf.br/dce xOrgao","string",false],["UF","http://www.portalfiscal.inf.br/dce UF","TUF",false]],"TDCeInfDCeIde":[["CUF","http://www.portalfiscal.inf.br/dce cUF","TCodUFIBGE",false],["CDC","http://www.portalfiscal.inf.br/dce cDC","string",false],["Mod","http://www.portalfiscal.inf.br/dce mod","TModDCe",false],["Serie","http://www.portalfiscal.inf.br/dce serie","TSerie",false],["NDC","http://www.portalfiscal.inf.br/dce nDC","TNF",false],["DhEmi","http://www.portalfiscal.inf.br/dce dhEmi","TDateTimeUTC",false],["TpEmis","http://www.portalfiscal.inf.br/dce tpEmis","TtpEmis",false],["TpEmit","http://www.portalfiscal.inf.br/dce tpEmit","string",false],["NSiteAutoriz","http://www.portalfiscal.inf.br/dce nSiteAutoriz","string",false],["CDV","http://www.portalfiscal.inf.br/dce cDV","string",false],["TpAmb","http://www.portalfiscal.inf.br/dce tpAmb","TAmb",false],["VerProc","http://www.portalfiscal.inf.br/dce verProc","string",false]],"TDCeInfDCeInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/dce infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/dce infCpl,omitempty","string",false],["InfAdMarketplace","http://www.portalfiscal.inf.br/dce infAdMarketplace,omitempty","string",false],["InfAdECT","http://www.portalfiscal.inf.br/dce infAdECT,omitempty","string",false],["ObsEmit","http://www.portalfiscal.inf.br/dce obsEmit,omitempty","TDCeInfDCeInfAdicObsEmit",true],["ObsFisco","http://www.portalfiscal.inf.br/dce obsFisco,omitempty","TDCeInfDCeInfAdicObsFisco",true],["ObsMarketplace","http://www.portalfiscal.inf.br/dce obsMarketplace,omitempty","TDCeInfDCeInfAdicObsMarketplace",true],["ObsECT","http://www.portalfiscal.inf.br/dce obsECT,omitempty","TDCeInfDCeInfAdicObsECT",true]],"TDCeInfDCeInfAdicObsECT":[["XCampo","xCampo,attr,omitempty","string",false],["XTexto","http://www.portalfiscal.inf.br/dce xTexto","string",false]],"TDCeInfDCeInfAdicObsEmit":[["XCampo","xCampo,attr,omitempty","string",false],["XTexto","http://www.portalfiscal.inf.br/dce xTexto","string",false]],"TDCeInfDCeInfAdicObsFisco":[["XCampo","xCampo,attr,omitempty","string",false],["XTexto","http://www.portalfiscal.inf.br/dce xTexto","string",false]],"TDCeInfDCeInfAdicObsMarketplace":[["XCampo","xCampo,attr,omitempty","string",false],["XTexto","http://www.portalfiscal.inf.br/dce xTexto","string",false]],"TDCeInfDCeInfDec":[["XObs1","http://www.portalfiscal.inf.br/dce xObs1","string",false],["XObs2","http://www.portalfiscal.inf.br/dce xObs2","string",false]],"TDCeInfDCeMarketplace":[["CNPJ","http://www.portalfiscal.inf.br/dce CNPJ","TCNPJOpc",false],["XNome","http://www.portalfiscal.inf.br/dce xNome","string",false],["Site","http://www.portalfiscal.inf.br/dce Site","string",false]],"TDCeInfDCeSupl":[["QRCodDCe","http://www.portalfiscal.inf.br/dce qrCodDCe","string",false],["URLChave","http://www.portalfiscal.inf.br/dce urlChave","string",false]],"TDCeInfDCeTotal":[["VDC","http://www.portalfiscal.inf.br/dce vDC","TDec1302",false]],"TDCeInfDCeTransp":[["ModTrans","http://www.portalfiscal.inf.br/dce modTrans","string",false],["CNPJTransp","http://www.portalfiscal.inf.br/dce CNPJTransp","TCNPJOpc",false]],"TDCeInfDCeTransportadora":[["CNPJ","http://www.portalfiscal.inf.br/dce CNPJ","TCNPJOpc",false],["XNome","http://www.portalfiscal.inf.br/dce xNome","string",false]],"TDCeInfSolicDCe":[["XSolic","http://www.portalfiscal.inf.br/dce xSolic","string",false]],"TEndeDest":[["XLgr","http://www.portalfiscal.inf.br/dce xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/dce nro","string",false],["XCpl","http://www.portalfiscal.inf.br/dce xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/dce xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/dce cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/dce xMun","string",false],["UF","http://www.portalfiscal.inf.br/dce UF","TUF",false],["CEP","http://www.portalfiscal.inf.br/dce CEP","string",false],["CPais","http://www.portalfiscal.inf.br/dce cPais","string",false],["XPais","http://www.portalfiscal.inf.br/dce xPais","string",false],["Fone","http://www.portalfiscal.inf.br/dce fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/dce email,omitempty","TEmail",false]],"TEndeEmi":[["XLgr","http://www.portalfiscal.inf.br/dce xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/dce nro","string",false],["XCpl","http://www.portalfiscal.inf.br/dce xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/dce xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/dce cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/dce xMun","string",false],["UF","http://www.portalfiscal.inf.br/dce UF","TUF",false],["CEP","http://www.portalfiscal.inf.br/dce CEP","string",false],["CPais","http://www.portalfiscal.inf.br/dce cPais","string",false],["XPais","http://www.portalfiscal.inf.br/dce xPais","string",false],["Fone","http://www.portalfiscal.inf.br/dce fone,omitempty","string",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/dce xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/dce nro","string",false],["XCpl","http://www.portalfiscal.inf.br/dce xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/dce xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/dce cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/dce xMun","string",false],["CEP","http://www.portalfiscal.inf.br/dce CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/dce UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/dce cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/dce xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/dce fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/dce email,omitempty","TEmail",false]],"TImp":[],"TProtDCe":[["Versao","versao,attr","TVerDCe",false],["InfProt","http://www.portalfiscal.inf.br/dce infProt","TProtDCeInfProt",false],["InfFisco","http://www.portalfiscal.inf.br/dce infFisco,omitempty","TProtDCeInfFisco",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtDCeInfFisco":[["CMsg","http://www.portalfiscal.inf.br/dce cMsg","string",false],["XMsg","http://www.portalfiscal.inf.br/dce xMsg","TMotivo",false]],"TProtDCeInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/dce tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/dce verAplic","TVerAplic",false],["ChDCe","http://www.portalfiscal.inf.br/dce chDCe","TChDFe",false],["DhRecbto","http://www.portalfiscal.inf.br/dce dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/dce nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/dce digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/dce cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/dce xMotivo","TMotivo",false]],"TRetDCe":[["Versao","versao,attr","TVerDCe",false],["TpAmb","http://www.portalfiscal.inf.br/dce tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/dce verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/dce cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/dce xMotivo","TMotivo",false],["CUF","http://www.portalfiscal.inf.br/dce cUF","TCodUFIBGE",false],["DhRecbto","http://www.portalfiscal.inf.br/dce dhRecbto","TDateTimeUTC",false],["ProtDCe","http://www.portalfiscal.inf.br/dce protDCe,omitempty","TProtDCe",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
