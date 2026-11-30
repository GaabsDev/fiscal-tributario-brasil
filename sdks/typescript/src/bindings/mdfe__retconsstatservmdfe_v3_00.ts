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
export interface TConsStatServ {
    Versao: TVerConsStat;
    TpAmb: TAmb;
    XServ: TServ;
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
export interface TRetConsStatServ {
    Versao: TVerConsStat;
    TpAmb: TAmb;
    VerAplic: string;
    CStat: TStat;
    XMotivo: TMotivo;
    CUF: TCodUFIBGE;
    DhRecbto: TDateTimeUTC;
    TMed?: string;
    DhRetorno?: TDateTimeUTC;
    XObs?: string;
}
export type TSegCodBarra = string;
export type TSerie = string;
export type TServ = string;
export type TStat = string;
export type TString = string;
export type TTransp = string;
export type TUF = string;
export type TVerAplic = string;
export type TVerConsStat = string;
export type Tano = string;
export type TtipoUnidCarga = string;
export type TtipoUnidTransp = string;
export type Base64Binary = string;
export type Integer = string;
export type String = string;
export interface RetConsStatServMDFe {
    XMLName: string;
    Content: TRetConsStatServ;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"RetConsStatServMDFe":[["XMLName","http://www.portalfiscal.inf.br/mdfe retConsStatServMDFe","string",false],["Content","","TRetConsStatServ",false]],"TConsStatServ":[["Versao","versao,attr","TVerConsStat",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","TAmb",false],["XServ","http://www.portalfiscal.inf.br/mdfe xServ","TServ",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/mdfe Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/mdfe Exponent","Base64Binary",false]],"TRetConsStatServ":[["Versao","versao,attr","TVerConsStat",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/mdfe verAplic","string",false],["CStat","http://www.portalfiscal.inf.br/mdfe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/mdfe xMotivo","TMotivo",false],["CUF","http://www.portalfiscal.inf.br/mdfe cUF","TCodUFIBGE",false],["DhRecbto","http://www.portalfiscal.inf.br/mdfe dhRecbto","TDateTimeUTC",false],["TMed","http://www.portalfiscal.inf.br/mdfe tMed,omitempty","string",false],["DhRetorno","http://www.portalfiscal.inf.br/mdfe dhRetorno,omitempty","TDateTimeUTC",false],["XObs","http://www.portalfiscal.inf.br/mdfe xObs,omitempty","string",false]]};
