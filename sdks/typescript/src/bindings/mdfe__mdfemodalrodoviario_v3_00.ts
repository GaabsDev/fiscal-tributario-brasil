export interface RawElement { XmlName: string; Attrs: ReadonlyArray<XmlAttribute>; InnerXML: string }
export interface XmlAttribute { Name: string; Value: string }
export type TAmb = string;
export type TCIOT = string;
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
export type TRNTRC = string;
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
export interface RodoContentInfANTTInfCIOT {
    CIOT?: string;
    CPF?: TCPF;
    CNPJ?: TCNPJOpc;
}
export interface RodoContentInfANTTValePedDisp {
    CNPJForn: string;
    CNPJPg?: TCNPJOpc;
    CPFPg?: TCPF;
    NCompra?: string;
    VValePed: TDec1302;
    TpValePed?: string;
}
export interface RodoContentInfANTTValePed {
    Disp: ReadonlyArray<RodoContentInfANTTValePedDisp>;
    CategCombVeic?: string;
}
export interface RodoContentInfANTTInfContratanteInfContrato {
    NroContrato: string;
    VContratoGlobal: TDec1302Opc;
}
export interface RodoContentInfANTTInfContratante {
    XNome?: string;
    CPF?: TCPF;
    CNPJ?: TCNPJ;
    IDEstrangeiro?: string;
    InfContrato?: RodoContentInfANTTInfContratanteInfContrato;
}
export interface RodoContentInfANTTInfPagComp {
    TpComp: string;
    VComp: TDec1302;
    XComp?: string;
}
export interface RodoContentInfANTTInfPagInfPrazo {
    NParcela: string;
    DVenc: TData;
    VParcela: TDec1302Opc;
}
export interface RodoContentInfANTTInfPagInfBanc {
    CodBanco?: string;
    CodAgencia?: string;
    CNPJIPEF?: TCNPJOpc;
    PIX?: string;
}
export interface RodoContentInfANTTInfPag {
    XNome?: string;
    CPF?: TCPF;
    CNPJ?: TCNPJOpc;
    IDEstrangeiro?: string;
    Comp: ReadonlyArray<RodoContentInfANTTInfPagComp>;
    VContrato: TDec1302;
    IndAltoDesemp?: string;
    IndPag: string;
    VAdiant?: TDec1302;
    IndAntecipaAdiant?: string;
    InfPrazo: ReadonlyArray<RodoContentInfANTTInfPagInfPrazo>;
    TpAntecip?: string;
    InfBanc: RodoContentInfANTTInfPagInfBanc;
}
export interface RodoContentInfANTT {
    RNTRC?: TRNTRC;
    InfCIOT: ReadonlyArray<RodoContentInfANTTInfCIOT>;
    ValePed?: RodoContentInfANTTValePed;
    InfContratante: ReadonlyArray<RodoContentInfANTTInfContratante>;
    InfPag: ReadonlyArray<RodoContentInfANTTInfPag>;
}
export interface RodoContentVeicTracaoProp {
    CPF?: TCPF;
    CNPJ?: TCNPJOpc;
    RNTRC: TRNTRC;
    XNome: string;
    IE?: string;
    UF?: TUF;
    TpProp: string;
}
export interface RodoContentVeicTracaoCondutor {
    XNome: string;
    CPF: TCPF;
}
export interface RodoContentVeicTracao {
    CInt?: string;
    Placa: string;
    RENAVAM?: string;
    Tara: string;
    CapKG?: string;
    CapM3?: string;
    Prop?: RodoContentVeicTracaoProp;
    Condutor: ReadonlyArray<RodoContentVeicTracaoCondutor>;
    TpRod: string;
    TpCar: string;
    UF?: TUF;
}
export interface RodoContentVeicReboqueProp {
    CPF?: TCPF;
    CNPJ?: TCNPJOpc;
    RNTRC: TRNTRC;
    XNome: string;
    IE?: string;
    UF?: TUF;
    TpProp: string;
}
export interface RodoContentVeicReboque {
    CInt?: string;
    Placa: string;
    RENAVAM?: string;
    Tara: string;
    CapKG: string;
    CapM3?: string;
    Prop?: RodoContentVeicReboqueProp;
    TpCar: string;
    UF?: TUF;
}
export interface RodoContentLacRodo {
    NLacre: string;
}
export interface RodoContent {
    InfANTT?: RodoContentInfANTT;
    VeicTracao: RodoContentVeicTracao;
    VeicReboque: ReadonlyArray<RodoContentVeicReboque>;
    CodAgPorto?: string;
    LacRodo: ReadonlyArray<RodoContentLacRodo>;
}
export interface Rodo {
    XMLName: string;
    Content: RodoContent;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"Rodo":[["XMLName","http://www.portalfiscal.inf.br/mdfe rodo","string",false],["Content","","RodoContent",false]],"RodoContent":[["InfANTT","http://www.portalfiscal.inf.br/mdfe infANTT,omitempty","RodoContentInfANTT",false],["VeicTracao","http://www.portalfiscal.inf.br/mdfe veicTracao","RodoContentVeicTracao",false],["VeicReboque","http://www.portalfiscal.inf.br/mdfe veicReboque,omitempty","RodoContentVeicReboque",true],["CodAgPorto","http://www.portalfiscal.inf.br/mdfe codAgPorto,omitempty","string",false],["LacRodo","http://www.portalfiscal.inf.br/mdfe lacRodo,omitempty","RodoContentLacRodo",true]],"RodoContentInfANTT":[["RNTRC","http://www.portalfiscal.inf.br/mdfe RNTRC,omitempty","TRNTRC",false],["InfCIOT","http://www.portalfiscal.inf.br/mdfe infCIOT,omitempty","RodoContentInfANTTInfCIOT",true],["ValePed","http://www.portalfiscal.inf.br/mdfe valePed,omitempty","RodoContentInfANTTValePed",false],["InfContratante","http://www.portalfiscal.inf.br/mdfe infContratante,omitempty","RodoContentInfANTTInfContratante",true],["InfPag","http://www.portalfiscal.inf.br/mdfe infPag,omitempty","RodoContentInfANTTInfPag",true]],"RodoContentInfANTTInfCIOT":[["CIOT","http://www.portalfiscal.inf.br/mdfe CIOT,omitempty","string",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false],["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJOpc",false]],"RodoContentInfANTTInfContratante":[["XNome","http://www.portalfiscal.inf.br/mdfe xNome,omitempty","string",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false],["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJ",false],["IDEstrangeiro","http://www.portalfiscal.inf.br/mdfe idEstrangeiro,omitempty","string",false],["InfContrato","http://www.portalfiscal.inf.br/mdfe infContrato,omitempty","RodoContentInfANTTInfContratanteInfContrato",false]],"RodoContentInfANTTInfContratanteInfContrato":[["NroContrato","http://www.portalfiscal.inf.br/mdfe NroContrato","string",false],["VContratoGlobal","http://www.portalfiscal.inf.br/mdfe vContratoGlobal","TDec1302Opc",false]],"RodoContentInfANTTInfPag":[["XNome","http://www.portalfiscal.inf.br/mdfe xNome,omitempty","string",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false],["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJOpc",false],["IDEstrangeiro","http://www.portalfiscal.inf.br/mdfe idEstrangeiro,omitempty","string",false],["Comp","http://www.portalfiscal.inf.br/mdfe Comp,omitempty","RodoContentInfANTTInfPagComp",true],["VContrato","http://www.portalfiscal.inf.br/mdfe vContrato","TDec1302",false],["IndAltoDesemp","http://www.portalfiscal.inf.br/mdfe indAltoDesemp,omitempty","string",false],["IndPag","http://www.portalfiscal.inf.br/mdfe indPag","string",false],["VAdiant","http://www.portalfiscal.inf.br/mdfe vAdiant,omitempty","TDec1302",false],["IndAntecipaAdiant","http://www.portalfiscal.inf.br/mdfe indAntecipaAdiant,omitempty","string",false],["InfPrazo","http://www.portalfiscal.inf.br/mdfe infPrazo,omitempty","RodoContentInfANTTInfPagInfPrazo",true],["TpAntecip","http://www.portalfiscal.inf.br/mdfe tpAntecip,omitempty","string",false],["InfBanc","http://www.portalfiscal.inf.br/mdfe infBanc","RodoContentInfANTTInfPagInfBanc",false]],"RodoContentInfANTTInfPagComp":[["TpComp","http://www.portalfiscal.inf.br/mdfe tpComp","string",false],["VComp","http://www.portalfiscal.inf.br/mdfe vComp","TDec1302",false],["XComp","http://www.portalfiscal.inf.br/mdfe xComp,omitempty","string",false]],"RodoContentInfANTTInfPagInfBanc":[["CodBanco","http://www.portalfiscal.inf.br/mdfe codBanco,omitempty","string",false],["CodAgencia","http://www.portalfiscal.inf.br/mdfe codAgencia,omitempty","string",false],["CNPJIPEF","http://www.portalfiscal.inf.br/mdfe CNPJIPEF,omitempty","TCNPJOpc",false],["PIX","http://www.portalfiscal.inf.br/mdfe PIX,omitempty","string",false]],"RodoContentInfANTTInfPagInfPrazo":[["NParcela","http://www.portalfiscal.inf.br/mdfe nParcela","string",false],["DVenc","http://www.portalfiscal.inf.br/mdfe dVenc","TData",false],["VParcela","http://www.portalfiscal.inf.br/mdfe vParcela","TDec1302Opc",false]],"RodoContentInfANTTValePed":[["Disp","http://www.portalfiscal.inf.br/mdfe disp,omitempty","RodoContentInfANTTValePedDisp",true],["CategCombVeic","http://www.portalfiscal.inf.br/mdfe categCombVeic,omitempty","string",false]],"RodoContentInfANTTValePedDisp":[["CNPJForn","http://www.portalfiscal.inf.br/mdfe CNPJForn","string",false],["CNPJPg","http://www.portalfiscal.inf.br/mdfe CNPJPg,omitempty","TCNPJOpc",false],["CPFPg","http://www.portalfiscal.inf.br/mdfe CPFPg,omitempty","TCPF",false],["NCompra","http://www.portalfiscal.inf.br/mdfe nCompra,omitempty","string",false],["VValePed","http://www.portalfiscal.inf.br/mdfe vValePed","TDec1302",false],["TpValePed","http://www.portalfiscal.inf.br/mdfe tpValePed,omitempty","string",false]],"RodoContentLacRodo":[["NLacre","http://www.portalfiscal.inf.br/mdfe nLacre","string",false]],"RodoContentVeicReboque":[["CInt","http://www.portalfiscal.inf.br/mdfe cInt,omitempty","string",false],["Placa","http://www.portalfiscal.inf.br/mdfe placa","string",false],["RENAVAM","http://www.portalfiscal.inf.br/mdfe RENAVAM,omitempty","string",false],["Tara","http://www.portalfiscal.inf.br/mdfe tara","string",false],["CapKG","http://www.portalfiscal.inf.br/mdfe capKG","string",false],["CapM3","http://www.portalfiscal.inf.br/mdfe capM3,omitempty","string",false],["Prop","http://www.portalfiscal.inf.br/mdfe prop,omitempty","RodoContentVeicReboqueProp",false],["TpCar","http://www.portalfiscal.inf.br/mdfe tpCar","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF,omitempty","TUF",false]],"RodoContentVeicReboqueProp":[["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false],["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJOpc",false],["RNTRC","http://www.portalfiscal.inf.br/mdfe RNTRC","TRNTRC",false],["XNome","http://www.portalfiscal.inf.br/mdfe xNome","string",false],["IE","http://www.portalfiscal.inf.br/mdfe IE,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF,omitempty","TUF",false],["TpProp","http://www.portalfiscal.inf.br/mdfe tpProp","string",false]],"RodoContentVeicTracao":[["CInt","http://www.portalfiscal.inf.br/mdfe cInt,omitempty","string",false],["Placa","http://www.portalfiscal.inf.br/mdfe placa","string",false],["RENAVAM","http://www.portalfiscal.inf.br/mdfe RENAVAM,omitempty","string",false],["Tara","http://www.portalfiscal.inf.br/mdfe tara","string",false],["CapKG","http://www.portalfiscal.inf.br/mdfe capKG,omitempty","string",false],["CapM3","http://www.portalfiscal.inf.br/mdfe capM3,omitempty","string",false],["Prop","http://www.portalfiscal.inf.br/mdfe prop,omitempty","RodoContentVeicTracaoProp",false],["Condutor","http://www.portalfiscal.inf.br/mdfe condutor,omitempty","RodoContentVeicTracaoCondutor",true],["TpRod","http://www.portalfiscal.inf.br/mdfe tpRod","string",false],["TpCar","http://www.portalfiscal.inf.br/mdfe tpCar","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF,omitempty","TUF",false]],"RodoContentVeicTracaoCondutor":[["XNome","http://www.portalfiscal.inf.br/mdfe xNome","string",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF","TCPF",false]],"RodoContentVeicTracaoProp":[["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false],["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJOpc",false],["RNTRC","http://www.portalfiscal.inf.br/mdfe RNTRC","TRNTRC",false],["XNome","http://www.portalfiscal.inf.br/mdfe xNome","string",false],["IE","http://www.portalfiscal.inf.br/mdfe IE,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF,omitempty","TUF",false],["TpProp","http://www.portalfiscal.inf.br/mdfe tpProp","string",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/mdfe Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/mdfe Exponent","Base64Binary",false]]};
