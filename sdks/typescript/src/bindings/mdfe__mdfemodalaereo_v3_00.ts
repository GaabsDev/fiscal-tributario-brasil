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
export type TSegCodBarra = string;
export type TSerie = string;
export type TServ = string;
export type TStat = string;
export type TString = string;
export type TTransp = string;
export type TUF = string;
export type TVerAplic = string;
export type Tano = string;
export type TtipoUnidCarga = string;
export type TtipoUnidTransp = string;
export type Base64Binary = string;
export type String = string;
export interface AereoContent {
    Nac: string;
    Matr: string;
    NVoo: string;
    CAerEmb: string;
    CAerDes: string;
    DVoo: TData;
}
export interface Aereo {
    XMLName: string;
    Content: AereoContent;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"Aereo":[["XMLName","http://www.portalfiscal.inf.br/mdfe aereo","string",false],["Content","","AereoContent",false]],"AereoContent":[["Nac","http://www.portalfiscal.inf.br/mdfe nac","string",false],["Matr","http://www.portalfiscal.inf.br/mdfe matr","string",false],["NVoo","http://www.portalfiscal.inf.br/mdfe nVoo","string",false],["CAerEmb","http://www.portalfiscal.inf.br/mdfe cAerEmb","string",false],["CAerDes","http://www.portalfiscal.inf.br/mdfe cAerDes","string",false],["DVoo","http://www.portalfiscal.inf.br/mdfe dVoo","TData",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/mdfe Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/mdfe Exponent","Base64Binary",false]]};
