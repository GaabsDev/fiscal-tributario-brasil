export interface RawElement { XmlName: string; Attrs: ReadonlyArray<XmlAttribute>; InnerXML: string }
export interface XmlAttribute { Name: string; Value: string }
export type TAmb = string;
export type TCOrgaoIBGE = string;
export type TChNFe = string;
export type TCNPJ = string;
export type TCNPJBase = string;
export type TCNPJOpc = string;
export type TCNPJVar = string;
export type TCodMunIBGE = string;
export type TCodUFIBGE = string;
export type TCPF = string;
export type TCPFVar = string;
export type TData = string;
export type TDateTimeUTC = string;
export type TDec1302 = string;
export type TDec0302 = string;
export type TDec0302Opc = string;
export type TDec030204 = string;
export type TDec0803 = string;
export type TDec0803Opc = string;
export type TDec0804 = string;
export type TDec0804Opc = string;
export type TDec1104 = string;
export type TDec1104Neg = string;
export type TDec1104Opc = string;
export type TDec1104v = string;
export type TDec1110 = string;
export type TDec1203 = string;
export type TDec1203Opc = string;
export type TDec1204 = string;
export type TDec1204Opc = string;
export type TDec13022 = string;
export type TDec1302Opc = string;
export type TIe = string;
export type TIeDest = string;
export type TIeST = string;
export type TJust = string;
export type TLatitude = string;
export type TLongitude = string;
export type TMed = string;
export type TMod = string;
export type TMotivo = string;
export type TNF = string;
export type TPlaca = string;
export type TProt = string;
export interface TRSAKeyValueType {
    Modulus: Base64Binary;
    Exponent: Base64Binary;
}
export type TRec = string;
export type TSerie = string;
export type TServ = string;
export type TStat = string;
export type TString = string;
export type TTime = string;
export type TUF = string;
export type TUFEmi = string;
export type TVerAplic = string;
export type Tano = string;
export type TnItem = string;
export type Tpais = string;
export type Base64Binary = string;
export type String = string;
export interface DetEventoContent {
    Versao: string;
    DescEvento: string;
    COrgaoAutor: TCodUFIBGE;
    VerAplic: TVerAplic;
    TpEventoAut: string;
    NProtEvento: TProt;
}
export interface DetEvento {
    XMLName: string;
    Content: DetEventoContent;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"DetEvento":[["XMLName","http://www.portalfiscal.inf.br/nfe detEvento","string",false],["Content","","DetEventoContent",false]],"DetEventoContent":[["Versao","versao,attr","string",false],["DescEvento","http://www.portalfiscal.inf.br/nfe descEvento","string",false],["COrgaoAutor","http://www.portalfiscal.inf.br/nfe cOrgaoAutor","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/nfe verAplic","TVerAplic",false],["TpEventoAut","http://www.portalfiscal.inf.br/nfe tpEventoAut","string",false],["NProtEvento","http://www.portalfiscal.inf.br/nfe nProtEvento","TProt",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/nfe Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/nfe Exponent","Base64Binary",false]]};
