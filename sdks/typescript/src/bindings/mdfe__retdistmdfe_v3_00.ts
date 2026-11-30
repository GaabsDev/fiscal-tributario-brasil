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
export interface TDistDFe {
    Versao: TVerDFe;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    IndDFe: string;
    IndCompRet: string;
    UltNSU: TNSU;
}
export type TEmit = string;
export type TIPv4 = string;
export type TIe = string;
export type TIeDest = string;
export type TJust = string;
export type TLatitude = string;
export type TLongitude = string;
export interface TLoteDistDFeProc {
    Schema: String;
    NSU: TNSU;
    IpTransmissor?: TIPv4;
    Any: ReadonlyArray<RawElement>;
}
export interface TLoteDistDFe {
    Versao: TVerDFe;
    Proc: ReadonlyArray<TLoteDistDFeProc>;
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
export interface TRetDistDFe {
    Versao: TVerDFe;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    CStat: TStat;
    XMotivo: TMotivo;
    UltNSU?: TNSU;
    LoteDistMDFeComp?: Base64Binary;
    LoteDistMDFe?: TLoteDistDFe;
}
export type TSegCodBarra = string;
export type TSerie = string;
export type TServ = string;
export type TStat = string;
export type TString = string;
export type TTransp = string;
export type TUF = string;
export type TVerAplic = string;
export type TVerDFe = string;
export type Tano = string;
export type TtipoUnidCarga = string;
export type TtipoUnidTransp = string;
export type Base64Binary = string;
export type String = string;
export type UnsignedInt = string;
export interface RetDistMDFe {
    XMLName: string;
    Content: TRetDistDFe;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"RetDistMDFe":[["XMLName","http://www.portalfiscal.inf.br/mdfe retDistMDFe","string",false],["Content","","TRetDistDFe",false]],"TDistDFe":[["Versao","versao,attr","TVerDFe",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/mdfe verAplic","TVerAplic",false],["IndDFe","http://www.portalfiscal.inf.br/mdfe indDFe","string",false],["IndCompRet","http://www.portalfiscal.inf.br/mdfe indCompRet","string",false],["UltNSU","http://www.portalfiscal.inf.br/mdfe ultNSU","TNSU",false]],"TLoteDistDFe":[["Versao","versao,attr","TVerDFe",false],["Proc","http://www.portalfiscal.inf.br/mdfe proc,omitempty","TLoteDistDFeProc",true]],"TLoteDistDFeProc":[["Schema","schema,attr","String",false],["NSU","NSU,attr","TNSU",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["Any",",any","RawElement",true]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/mdfe Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/mdfe Exponent","Base64Binary",false]],"TRetDistDFe":[["Versao","versao,attr","TVerDFe",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/mdfe verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/mdfe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/mdfe xMotivo","TMotivo",false],["UltNSU","http://www.portalfiscal.inf.br/mdfe ultNSU,omitempty","TNSU",false],["LoteDistMDFeComp","http://www.portalfiscal.inf.br/mdfe loteDistMDFeComp,omitempty","Base64Binary",false],["LoteDistMDFe","http://www.portalfiscal.inf.br/mdfe loteDistMDFe,omitempty","TLoteDistDFe",false]]};
