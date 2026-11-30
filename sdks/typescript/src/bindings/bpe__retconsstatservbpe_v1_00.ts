export interface RawElement { XmlName: string; Attrs: ReadonlyArray<XmlAttribute>; InnerXML: string }
export interface XmlAttribute { Name: string; Value: string }
export type TAmb = string;
export type TCOrgaoIBGE = string;
export type TChDFe = string;
export type TCNPJ = string;
export type TCNPJOpc = string;
export type TCodMunIBGE = string;
export type TCodUFIBGE = string;
export type TCodUFIBGEEX = string;
export interface TConsStatServ {
    Versao: string;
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
export type TIPv4 = string;
export type TIe = string;
export type TIeDest = string;
export type TJust = string;
export type TLatitude = string;
export type TLongitude = string;
export type TMed = string;
export type TModBPe = string;
export type TMotivo = string;
export type TNF = string;
export type TNSU = string;
export type TPlaca = string;
export type TProt = string;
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
export type TUF = string;
export type TUFSemEX = string;
export type TVerAplic = string;
export type TVerConsStat = string;
export type Tano = string;
export type Integer = string;
export type String = string;
export interface RetConsStatServBPe {
    XMLName: string;
    Content: TRetConsStatServ;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"RetConsStatServBPe":[["XMLName","http://www.portalfiscal.inf.br/bpe retConsStatServBPe","string",false],["Content","","TRetConsStatServ",false]],"TConsStatServ":[["Versao","versao,attr","string",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["XServ","http://www.portalfiscal.inf.br/bpe xServ","TServ",false]],"TRetConsStatServ":[["Versao","versao,attr","TVerConsStat",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/bpe verAplic","string",false],["CStat","http://www.portalfiscal.inf.br/bpe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/bpe xMotivo","TMotivo",false],["CUF","http://www.portalfiscal.inf.br/bpe cUF","TCodUFIBGE",false],["DhRecbto","http://www.portalfiscal.inf.br/bpe dhRecbto","TDateTimeUTC",false],["TMed","http://www.portalfiscal.inf.br/bpe tMed,omitempty","string",false],["DhRetorno","http://www.portalfiscal.inf.br/bpe dhRetorno,omitempty","TDateTimeUTC",false],["XObs","http://www.portalfiscal.inf.br/bpe xObs,omitempty","string",false]]};
