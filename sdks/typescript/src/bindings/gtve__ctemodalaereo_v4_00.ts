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
export type TUFSemEX = string;
export type TUF = string;
export type TVerAplic = string;
export type Tano = string;
export type TtipoUnidCarga = string;
export type TtipoUnidTransp = string;
export type Base64Binary = string;
export type String = string;
export interface AereoContentNatCarga {
    XDime?: string;
    CInfManu: ReadonlyArray<string>;
}
export interface AereoContentTarifa {
    CL: string;
    CTar?: string;
    VTar: TDec1302;
}
export interface AereoContentPeriInfTotAP {
    QTotProd: TDec1104;
    UniAP: string;
}
export interface AereoContentPeri {
    NONU: string;
    QTotEmb: string;
    InfTotAP: AereoContentPeriInfTotAP;
}
export interface AereoContent {
    NMinu?: string;
    NOCA?: string;
    DPrevAereo: TData;
    NatCarga: AereoContentNatCarga;
    Tarifa: AereoContentTarifa;
    Peri: ReadonlyArray<AereoContentPeri>;
}
export interface Aereo {
    XMLName: string;
    Content: AereoContent;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"Aereo":[["XMLName","http://www.portalfiscal.inf.br/cte aereo","string",false],["Content","","AereoContent",false]],"AereoContent":[["NMinu","http://www.portalfiscal.inf.br/cte nMinu,omitempty","string",false],["NOCA","http://www.portalfiscal.inf.br/cte nOCA,omitempty","string",false],["DPrevAereo","http://www.portalfiscal.inf.br/cte dPrevAereo","TData",false],["NatCarga","http://www.portalfiscal.inf.br/cte natCarga","AereoContentNatCarga",false],["Tarifa","http://www.portalfiscal.inf.br/cte tarifa","AereoContentTarifa",false],["Peri","http://www.portalfiscal.inf.br/cte peri,omitempty","AereoContentPeri",true]],"AereoContentNatCarga":[["XDime","http://www.portalfiscal.inf.br/cte xDime,omitempty","string",false],["CInfManu","http://www.portalfiscal.inf.br/cte cInfManu,omitempty","string",true]],"AereoContentPeri":[["NONU","http://www.portalfiscal.inf.br/cte nONU","string",false],["QTotEmb","http://www.portalfiscal.inf.br/cte qTotEmb","string",false],["InfTotAP","http://www.portalfiscal.inf.br/cte infTotAP","AereoContentPeriInfTotAP",false]],"AereoContentPeriInfTotAP":[["QTotProd","http://www.portalfiscal.inf.br/cte qTotProd","TDec1104",false],["UniAP","http://www.portalfiscal.inf.br/cte uniAP","string",false]],"AereoContentTarifa":[["CL","http://www.portalfiscal.inf.br/cte CL","string",false],["CTar","http://www.portalfiscal.inf.br/cte cTar,omitempty","string",false],["VTar","http://www.portalfiscal.inf.br/cte vTar","TDec1302",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/cte Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/cte Exponent","Base64Binary",false]]};
