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
export type TRBSN = string;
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
export interface TTotalSN {
    VRBSNtot: TDec1302;
    VIBSSNtot?: TDec1302;
    VIBSSNtotPendSusp?: TDec1302;
    VCBSSNtot?: TDec1302;
    VCBSSNtotPendSusp?: TDec1302;
}
export interface TTribItemSN {
    NItem: string;
    VRBSNitem: TDec1302;
    TpRBSN: TRBSN;
    PIBSSN?: TDec030204;
    VIBSSN?: TDec1302;
    PCBSSN?: TDec030204;
    VCBSSN?: TDec1302;
    VIBSPendSusp?: TDec1302;
    VCBSPendSusp?: TDec1302;
}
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
    TpAutor: string;
    VerAplic: TVerAplic;
    GTribItemSN: ReadonlyArray<TTribItemSN>;
    GTotalSN: TTotalSN;
}
export interface DetEvento {
    XMLName: string;
    Content: DetEventoContent;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"DetEvento":[["XMLName","http://www.portalfiscal.inf.br/nfe detEvento","string",false],["Content","","DetEventoContent",false]],"DetEventoContent":[["Versao","versao,attr","string",false],["DescEvento","http://www.portalfiscal.inf.br/nfe descEvento","string",false],["COrgaoAutor","http://www.portalfiscal.inf.br/nfe cOrgaoAutor","TCodUFIBGE",false],["TpAutor","http://www.portalfiscal.inf.br/nfe tpAutor","string",false],["VerAplic","http://www.portalfiscal.inf.br/nfe verAplic","TVerAplic",false],["GTribItemSN","http://www.portalfiscal.inf.br/nfe gTribItemSN,omitempty","TTribItemSN",true],["GTotalSN","http://www.portalfiscal.inf.br/nfe gTotalSN","TTotalSN",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/nfe Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/nfe Exponent","Base64Binary",false]],"TTotalSN":[["VRBSNtot","http://www.portalfiscal.inf.br/nfe vRBSNtot","TDec1302",false],["VIBSSNtot","http://www.portalfiscal.inf.br/nfe vIBSSNtot,omitempty","TDec1302",false],["VIBSSNtotPendSusp","http://www.portalfiscal.inf.br/nfe vIBSSNtotPendSusp,omitempty","TDec1302",false],["VCBSSNtot","http://www.portalfiscal.inf.br/nfe vCBSSNtot,omitempty","TDec1302",false],["VCBSSNtotPendSusp","http://www.portalfiscal.inf.br/nfe vCBSSNtotPendSusp,omitempty","TDec1302",false]],"TTribItemSN":[["NItem","nItem,attr","string",false],["VRBSNitem","http://www.portalfiscal.inf.br/nfe vRBSNitem","TDec1302",false],["TpRBSN","http://www.portalfiscal.inf.br/nfe tpRBSN","TRBSN",false],["PIBSSN","http://www.portalfiscal.inf.br/nfe pIBSSN,omitempty","TDec030204",false],["VIBSSN","http://www.portalfiscal.inf.br/nfe vIBSSN,omitempty","TDec1302",false],["PCBSSN","http://www.portalfiscal.inf.br/nfe pCBSSN,omitempty","TDec030204",false],["VCBSSN","http://www.portalfiscal.inf.br/nfe vCBSSN,omitempty","TDec1302",false],["VIBSPendSusp","http://www.portalfiscal.inf.br/nfe vIBSPendSusp,omitempty","TDec1302",false],["VCBSPendSusp","http://www.portalfiscal.inf.br/nfe vCBSPendSusp,omitempty","TDec1302",false]]};
