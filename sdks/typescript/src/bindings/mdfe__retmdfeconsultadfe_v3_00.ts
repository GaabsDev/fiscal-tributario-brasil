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
export type TIPv4 = string;
export type TIe = string;
export type TIeDest = string;
export type TJust = string;
export type TLatitude = string;
export type TLongitude = string;
export interface TMDFeConsultaDFe {
    Versao: TVerMDFeConsultaDFe;
    TpAmb: TAmb;
    XServ: TServ;
    ChMDFe: TChNFe;
}
export interface TMDFeDFeProcMDFe {
    Versao: TVerMDFeConsultaDFe;
    Any: ReadonlyArray<RawElement>;
}
export interface TMDFeDFeProcEventoMDFe {
    Versao: TVerMDFeConsultaDFe;
    Any: ReadonlyArray<RawElement>;
}
export interface TMDFeDFe {
    ProcMDFe: TMDFeDFeProcMDFe;
    ProcEventoMDFe: ReadonlyArray<TMDFeDFeProcEventoMDFe>;
}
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
export interface TRetMDFeConsultaDFe {
    Versao: TVerMDFeConsultaDFe;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    CStat: TStat;
    XMotivo: TMotivo;
    MDFeDFe?: TMDFeDFe;
}
export type TSegCodBarra = string;
export type TSerie = string;
export type TServ = string;
export type TStat = string;
export type TString = string;
export type TTransp = string;
export type TUF = string;
export type TVerAplic = string;
export type TVerMDFeConsultaDFe = string;
export type Tano = string;
export type TtipoUnidCarga = string;
export type TtipoUnidTransp = string;
export type Base64Binary = string;
export type String = string;
export interface RetMDFeConsultaDFe {
    XMLName: string;
    Content: TRetMDFeConsultaDFe;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"RetMDFeConsultaDFe":[["XMLName","http://www.portalfiscal.inf.br/mdfe retMDFeConsultaDFe","string",false],["Content","","TRetMDFeConsultaDFe",false]],"TMDFeConsultaDFe":[["Versao","versao,attr","TVerMDFeConsultaDFe",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","TAmb",false],["XServ","http://www.portalfiscal.inf.br/mdfe xServ","TServ",false],["ChMDFe","http://www.portalfiscal.inf.br/mdfe chMDFe","TChNFe",false]],"TMDFeDFe":[["ProcMDFe","http://www.portalfiscal.inf.br/mdfe procMDFe","TMDFeDFeProcMDFe",false],["ProcEventoMDFe","http://www.portalfiscal.inf.br/mdfe procEventoMDFe,omitempty","TMDFeDFeProcEventoMDFe",true]],"TMDFeDFeProcEventoMDFe":[["Versao","versao,attr","TVerMDFeConsultaDFe",false],["Any",",any","RawElement",true]],"TMDFeDFeProcMDFe":[["Versao","versao,attr","TVerMDFeConsultaDFe",false],["Any",",any","RawElement",true]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/mdfe Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/mdfe Exponent","Base64Binary",false]],"TRetMDFeConsultaDFe":[["Versao","versao,attr","TVerMDFeConsultaDFe",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/mdfe verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/mdfe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/mdfe xMotivo","TMotivo",false],["MDFeDFe","http://www.portalfiscal.inf.br/mdfe MDFeDFe,omitempty","TMDFeDFe",false]]};
