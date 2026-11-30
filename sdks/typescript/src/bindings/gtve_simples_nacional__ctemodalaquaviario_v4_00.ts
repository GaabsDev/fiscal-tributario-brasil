export interface RawElement { XmlName: string; Attrs: ReadonlyArray<XmlAttribute>; InnerXML: string }
export interface XmlAttribute { Name: string; Value: string }
export interface TALCZFMCBS {
    PAliqEfetRegCBS: TDec030204RTC;
    VTribRegCBS: TDec1302RTC;
}
export interface TALCZFMCBSNFe {
    TpALCZFMCBS: string;
    NProcSuframa?: string;
    PAliqEfetRegCBS: TDec030204RTC;
    VTribRegCBS: TDec1302RTC;
}
export interface TAjusteCompet {
    CompetApur: TCompetApur;
    VIBS: TDec1302RTC;
    VCBS: TDec1302RTC;
}
export type TAmb = string;
export interface TCIBSGIBSUF {
    PIBSUF: TDec030204RTC;
    GDif?: TDif;
    GDevTrib?: TDevTrib;
    GRed?: TRed;
    VIBSUF: TDec1302RTC;
}
export interface TCIBSGIBSMun {
    PIBSMun: TDec030204RTC;
    GDif?: TDif;
    GDevTrib?: TDevTrib;
    GRed?: TRed;
    VIBSMun: TDec1302RTC;
}
export interface TCIBSGCBS {
    PCBS: TDec030204RTC;
    GDif?: TDif;
    GDevTrib?: TDevTrib;
    GRed?: TRed;
    GALCZFMCBS?: TALCZFMCBS;
    VCBS: TDec1302RTC;
}
export interface TCIBS {
    VBC: TDec1302RTC;
    GIBSUF: TCIBSGIBSUF;
    GIBSMun: TCIBSGIBSMun;
    VIBS: TDec1302RTC;
    GCBS: TCIBSGCBS;
    GTribRegular?: TTribRegular;
    GTribCompraGov?: TTribCompraGov;
}
export interface TCIBSNFeGIBSUF {
    PIBSUF: TDec030204RTC;
    GDif?: TDif;
    GDevTrib?: TDevTrib;
    GRed?: TRed;
    VIBSUF: TDec1302RTC;
}
export interface TCIBSNFeGIBSMun {
    PIBSMun: TDec030204RTC;
    GDif?: TDif;
    GDevTrib?: TDevTrib;
    GRed?: TRed;
    VIBSMun: TDec1302RTC;
}
export interface TCIBSNFeGCBS {
    PCBS: TDec030204RTC;
    GDif?: TDif;
    GDevTrib?: TDevTrib;
    GRed?: TRed;
    GALCZFMCBS?: TALCZFMCBSNFe;
    VCBS: TDec1302RTC;
}
export interface TCIBSNFe {
    VBC: TDec1302RTC;
    GIBSUF: TCIBSNFeGIBSUF;
    GIBSMun: TCIBSNFeGIBSMun;
    VIBS: TDec1302RTC;
    GCBS: TCIBSNFeGCBS;
    GTribRegular?: TTribRegular;
    GTribCompraGov?: TTribCompraGov;
}
export type TCIOT = string;
export type TCListServ = string;
export type TCOrgaoIBGE = string;
export type TCRT = string;
export type TCST = string;
export interface TCTeInfCTeIdeToma3 {
    Toma: string;
}
export interface TCTeInfCTeIdeToma4 {
    Toma: string;
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IE?: string;
    XNome: string;
    XFant?: string;
    Fone?: TFone;
    EnderToma: TEndereco;
    Email?: TEmail;
}
export interface TCTeInfCTeIdeGPagAntecipado {
    ChDFePagAnt: ReadonlyArray<TChDFe>;
}
export interface TCTeInfCTeIdeGMultaJuros {
    ChCTeRef: TChDFe;
}
export interface TCTeInfCTeIde {
    CUF: TCodUFIBGE;
    CCT: string;
    CFOP: TCFOP;
    NatOp: string;
    Mod: TModCT;
    Serie: string;
    NCT: TNF;
    DhEmi: string;
    TpImp: string;
    TpEmis: string;
    CDV: string;
    TpAmb: TAmb;
    TpCTe: TFinCTe;
    ProcEmi: TProcEmiCTe;
    VerProc: string;
    IndGlobalizado?: string;
    CMunEnv: TCodMunIBGE;
    XMunEnv: string;
    UFEnv: TUF;
    Modal: TModTransp;
    TpServ: string;
    CMunIni: TCodMunIBGE;
    XMunIni: string;
    UFIni: TUF;
    CMunFim: TCodMunIBGE;
    XMunFim: string;
    UFFim: TUF;
    Retira: string;
    XDetRetira?: string;
    IndIEToma: string;
    Toma3?: TCTeInfCTeIdeToma3;
    Toma4?: TCTeInfCTeIdeToma4;
    DhCont?: TDateTimeUTC;
    XJust?: string;
    GCompraGov?: TCompraGovReduzido;
    TpPagAnt?: TPagAnt;
    GPagAntecipado?: TCTeInfCTeIdeGPagAntecipado;
    GMultaJuros?: TCTeInfCTeIdeGMultaJuros;
}
export interface TCTeInfCTeComplFluxoPass {
    XPass?: string;
}
export interface TCTeInfCTeComplFluxo {
    XOrig?: string;
    Pass: ReadonlyArray<TCTeInfCTeComplFluxoPass>;
    XDest?: string;
    XRota?: string;
}
export interface TCTeInfCTeComplEntregaSemData {
    TpPer: string;
}
export interface TCTeInfCTeComplEntregaComData {
    TpPer: string;
    DProg: TData;
}
export interface TCTeInfCTeComplEntregaNoPeriodo {
    TpPer: string;
    DIni: TData;
    DFim: TData;
}
export interface TCTeInfCTeComplEntregaSemHora {
    TpHor: string;
}
export interface TCTeInfCTeComplEntregaComHora {
    TpHor: string;
    HProg: TTime;
}
export interface TCTeInfCTeComplEntregaNoInter {
    TpHor: string;
    HIni: TTime;
    HFim: TTime;
}
export interface TCTeInfCTeComplEntrega {
    SemData?: TCTeInfCTeComplEntregaSemData;
    ComData?: TCTeInfCTeComplEntregaComData;
    NoPeriodo?: TCTeInfCTeComplEntregaNoPeriodo;
    SemHora?: TCTeInfCTeComplEntregaSemHora;
    ComHora?: TCTeInfCTeComplEntregaComHora;
    NoInter?: TCTeInfCTeComplEntregaNoInter;
}
export interface TCTeInfCTeComplObsCont {
    XCampo: string;
    XTexto: string;
}
export interface TCTeInfCTeComplObsFisco {
    XCampo: string;
    XTexto: string;
}
export interface TCTeInfCTeCompl {
    XCaracAd?: string;
    XCaracSer?: string;
    XEmi?: string;
    Fluxo?: TCTeInfCTeComplFluxo;
    Entrega?: TCTeInfCTeComplEntrega;
    OrigCalc?: string;
    DestCalc?: string;
    XObs?: string;
    ObsCont: ReadonlyArray<TCTeInfCTeComplObsCont>;
    ObsFisco: ReadonlyArray<TCTeInfCTeComplObsFisco>;
}
export interface TCTeInfCTeEmit {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
    IE?: string;
    IEST?: string;
    XNome: string;
    XFant?: string;
    EnderEmit: TEndeEmi;
    CRT: TCRT;
    ISUFEmit?: string;
    TpRegimeIBSCBS?: TRegimeIBSCBS;
}
export interface TCTeInfCTeRem {
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IE?: string;
    XNome: string;
    XFant?: string;
    Fone?: TFone;
    EnderReme: TEndereco;
    Email?: string;
}
export interface TCTeInfCTeExped {
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IE?: string;
    XNome: string;
    Fone?: TFone;
    EnderExped: TEndereco;
    Email?: TEmail;
}
export interface TCTeInfCTeReceb {
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IE?: string;
    XNome: string;
    Fone?: TFone;
    EnderReceb: TEndereco;
    Email?: TEmail;
}
export interface TCTeInfCTeDest {
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IE?: string;
    XNome: string;
    Fone?: TFone;
    ISUF?: string;
    EnderDest: TEndereco;
    Email?: TEmail;
}
export interface TCTeInfCTeVPrestComp {
    XNome: string;
    VComp: TDec1302;
}
export interface TCTeInfCTeVPrest {
    VTPrest: TDec1302;
    VTPrestLiq?: TDec1302;
    VRec: TDec1302;
    Comp: ReadonlyArray<TCTeInfCTeVPrestComp>;
}
export interface TCTeInfCTeImpICMSUFFim {
    VBCUFFim: TDec1302;
    PFCPUFFim: TDec0302;
    PICMSUFFim: TDec0302;
    PICMSInter: TDec0302;
    VFCPUFFim: TDec1302;
    VICMSUFFim: TDec1302;
    VICMSUFIni: TDec1302;
}
export interface TCTeInfCTeImp {
    ICMS: TImp;
    VTotTrib?: TDec1302;
    InfAdFisco?: string;
    ICMSUFFim?: TCTeInfCTeImpICMSUFFim;
    IBSCBS?: TTribCTe;
    VTotDFe?: TDec1302;
}
export interface TCTeInfCTePgtoVinc {
    Pgto: ReadonlyArray<TPagamentoRTC>;
}
export interface TCTeInfCTeInfCTeNormInfCargaInfQ {
    CUnid: string;
    TpMed: string;
    QCarga: TDec1104;
}
export interface TCTeInfCTeInfCTeNormInfCarga {
    VCarga?: TDec1302;
    ProPred: string;
    XOutCat?: string;
    InfQ: ReadonlyArray<TCTeInfCTeInfCTeNormInfCargaInfQ>;
    VCargaAverb?: TDec1302Opc;
}
export interface TCTeInfCTeInfCTeNormInfDocInfNF {
    NRoma?: string;
    NPed?: string;
    Mod: TModNF;
    Serie: string;
    NDoc: string;
    DEmi: TData;
    VBC: TDec1302;
    VICMS: TDec1302;
    VBCST: TDec1302;
    VST: TDec1302;
    VProd: TDec1302;
    VNF: TDec1302;
    NCFOP: TCFOP;
    NPeso?: TDec1203Opc;
    PIN?: string;
    DPrev?: TData;
    InfUnidCarga: ReadonlyArray<TUnidCarga>;
    InfUnidTransp: ReadonlyArray<TUnidadeTransp>;
}
export interface TCTeInfCTeInfCTeNormInfDocInfNFe {
    Chave: TChDFe;
    PIN?: string;
    DPrev?: TData;
    InfUnidCarga: ReadonlyArray<TUnidCarga>;
    InfUnidTransp: ReadonlyArray<TUnidadeTransp>;
}
export interface TCTeInfCTeInfCTeNormInfDocInfOutros {
    TpDoc: string;
    DescOutros?: string;
    NDoc?: string;
    DEmi?: TData;
    VDocFisc?: TDec1302Opc;
    DPrev?: TData;
    InfUnidCarga: ReadonlyArray<TUnidCarga>;
    InfUnidTransp: ReadonlyArray<TUnidadeTransp>;
}
export interface TCTeInfCTeInfCTeNormInfDocInfDCe {
    Chave: TChDFe;
}
export interface TCTeInfCTeInfCTeNormInfDoc {
    InfNF: ReadonlyArray<TCTeInfCTeInfCTeNormInfDocInfNF>;
    InfNFe: ReadonlyArray<TCTeInfCTeInfCTeNormInfDocInfNFe>;
    InfOutros: ReadonlyArray<TCTeInfCTeInfCTeNormInfDocInfOutros>;
    InfDCe: ReadonlyArray<TCTeInfCTeInfCTeNormInfDocInfDCe>;
}
export interface TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntPap {
    TpDoc: string;
    Serie: string;
    Subser?: string;
    NDoc: string;
    DEmi: TData;
}
export interface TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntEle {
    ChCTe: TChDFe;
}
export interface TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAnt {
    IDDocAntPap: ReadonlyArray<TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntPap>;
    IDDocAntEle: ReadonlyArray<TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntEle>;
}
export interface TCTeInfCTeInfCTeNormDocAntEmiDocAnt {
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IE?: TIe;
    UF?: TUF;
    XNome: string;
    IDDocAnt: ReadonlyArray<TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAnt>;
}
export interface TCTeInfCTeInfCTeNormDocAnt {
    EmiDocAnt: ReadonlyArray<TCTeInfCTeInfCTeNormDocAntEmiDocAnt>;
}
export interface TCTeInfCTeInfCTeNormInfModal {
    VersaoModal: string;
    Any: ReadonlyArray<RawElement>;
}
export interface TCTeInfCTeInfCTeNormVeicNovos {
    Chassi: string;
    CCor: string;
    XCor: string;
    CMod: string;
    VUnit: TDec1302;
    VFrete: TDec1302;
}
export interface TCTeInfCTeInfCTeNormCobrFat {
    NFat?: string;
    VOrig?: TDec1302Opc;
    VDesc?: TDec1302Opc;
    VLiq?: TDec1302Opc;
}
export interface TCTeInfCTeInfCTeNormCobrDup {
    NDup?: string;
    DVenc?: TData;
    VDup?: TDec1302Opc;
}
export interface TCTeInfCTeInfCTeNormCobr {
    Fat?: TCTeInfCTeInfCTeNormCobrFat;
    Dup: ReadonlyArray<TCTeInfCTeInfCTeNormCobrDup>;
}
export interface TCTeInfCTeInfCTeNormInfCTeSub {
    ChCTe: TChDFe;
    IndAlteraToma?: string;
}
export interface TCTeInfCTeInfCTeNormInfGlobalizado {
    XObs: string;
}
export interface TCTeInfCTeInfCTeNormInfServVincInfCTeMultimodal {
    ChCTeMultimodal: TChDFe;
}
export interface TCTeInfCTeInfCTeNormInfServVinc {
    InfCTeMultimodal: ReadonlyArray<TCTeInfCTeInfCTeNormInfServVincInfCTeMultimodal>;
}
export interface TCTeInfCTeInfCTeNorm {
    InfCarga: TCTeInfCTeInfCTeNormInfCarga;
    InfDoc?: TCTeInfCTeInfCTeNormInfDoc;
    DocAnt?: TCTeInfCTeInfCTeNormDocAnt;
    InfModal: TCTeInfCTeInfCTeNormInfModal;
    VeicNovos: ReadonlyArray<TCTeInfCTeInfCTeNormVeicNovos>;
    Cobr?: TCTeInfCTeInfCTeNormCobr;
    InfCTeSub?: TCTeInfCTeInfCTeNormInfCTeSub;
    InfGlobalizado?: TCTeInfCTeInfCTeNormInfGlobalizado;
    InfServVinc?: TCTeInfCTeInfCTeNormInfServVinc;
}
export interface TCTeInfCTeInfCTeComp {
    ChCTe: TChDFe;
}
export interface TCTeInfCTeAutXML {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
}
export interface TCTeInfCTeInfSolicNFF {
    XSolic: string;
}
export interface TCTeInfCTeInfPAAPAASignature {
    SignatureValue: Base64Binary;
    RSAKeyValue: TRSAKeyValueType;
}
export interface TCTeInfCTeInfPAA {
    CNPJPAA: TCNPJ;
    PAASignature: TCTeInfCTeInfPAAPAASignature;
}
export interface TCTeInfCTe {
    Versao: string;
    ID: string;
    Ide: TCTeInfCTeIde;
    Compl?: TCTeInfCTeCompl;
    Emit: TCTeInfCTeEmit;
    Rem?: TCTeInfCTeRem;
    Exped?: TCTeInfCTeExped;
    Receb?: TCTeInfCTeReceb;
    Dest?: TCTeInfCTeDest;
    VPrest: TCTeInfCTeVPrest;
    Imp: TCTeInfCTeImp;
    PgtoVinc?: TCTeInfCTePgtoVinc;
    InfCTeNorm?: TCTeInfCTeInfCTeNorm;
    InfCTeComp: ReadonlyArray<TCTeInfCTeInfCTeComp>;
    AutXML: ReadonlyArray<TCTeInfCTeAutXML>;
    InfRespTec?: TRespTec;
    InfSolicNFF?: TCTeInfCTeInfSolicNFF;
    InfPAA?: TCTeInfCTeInfPAA;
}
export interface TCTeInfCTeSupl {
    QRCodCTe: string;
}
export interface TCTe {
    InfCTe: TCTeInfCTe;
    InfCTeSupl?: TCTeInfCTeSupl;
    Signature: SignatureType;
}
export interface TCTeOSInfCTeIdeInfPercurso {
    UFPer: TUF;
}
export interface TCTeOSInfCTeIdeGPagAntecipado {
    ChDFePagAnt: ReadonlyArray<TChDFe>;
}
export interface TCTeOSInfCTeIdeGMultaJuros {
    ChCTeRef: TChDFe;
}
export interface TCTeOSInfCTeIde {
    CUF: TCodUFIBGE;
    CCT: string;
    CFOP: TCFOP;
    NatOp: string;
    Mod: TModCTOS;
    Serie: string;
    NCT: TNF;
    DhEmi: string;
    TpImp: string;
    TpEmis: string;
    CDV: string;
    TpAmb: TAmb;
    TpCTe: TFinCTe;
    ProcEmi: TProcEmi;
    VerProc: string;
    CMunEnv: TCodMunIBGE;
    XMunEnv: string;
    UFEnv: TUF;
    Modal: TModTranspOS;
    TpServ: string;
    IndIEToma: string;
    CMunIni?: TCodMunIBGE;
    XMunIni?: string;
    UFIni?: TUF;
    CMunFim?: TCodMunIBGE;
    XMunFim?: string;
    UFFim?: TUF;
    InfPercurso: ReadonlyArray<TCTeOSInfCTeIdeInfPercurso>;
    DhCont?: TDateTimeUTC;
    XJust?: string;
    GCompraGov?: TCompraGovReduzido;
    TpPagAnt?: TPagAnt;
    GPagAntecipado?: TCTeOSInfCTeIdeGPagAntecipado;
    GMultaJuros?: TCTeOSInfCTeIdeGMultaJuros;
}
export interface TCTeOSInfCTeComplObsCont {
    XCampo: string;
    XTexto: string;
}
export interface TCTeOSInfCTeComplObsFisco {
    XCampo: string;
    XTexto: string;
}
export interface TCTeOSInfCTeCompl {
    XCaracAd?: string;
    XCaracSer?: string;
    XEmi?: string;
    XObs?: string;
    ObsCont: ReadonlyArray<TCTeOSInfCTeComplObsCont>;
    ObsFisco: ReadonlyArray<TCTeOSInfCTeComplObsFisco>;
}
export interface TCTeOSInfCTeEmit {
    CNPJ: TCNPJ;
    IE: string;
    IEST?: string;
    XNome: string;
    XFant?: string;
    EnderEmit: TEndeEmi;
    CRT: TCRT;
    ISUFEmit?: string;
    TpRegimeIBSCBS?: TRegimeIBSCBS;
}
export interface TCTeOSInfCTeToma {
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IE?: string;
    XNome: string;
    XFant?: string;
    Fone?: TFone;
    EnderToma: TEndereco;
    Email?: string;
}
export interface TCTeOSInfCTeVPrestComp {
    XNome: string;
    VComp: TDec1302;
}
export interface TCTeOSInfCTeVPrest {
    VTPrest: TDec1302;
    VTPrestLiq?: TDec1302;
    VRec: TDec1302;
    Comp: ReadonlyArray<TCTeOSInfCTeVPrestComp>;
}
export interface TCTeOSInfCTeImpICMSUFFim {
    VBCUFFim: TDec1302;
    PFCPUFFim: TDec0302;
    PICMSUFFim: TDec0302;
    PICMSInter: TDec0302;
    VFCPUFFim: TDec1302;
    VICMSUFFim: TDec1302;
    VICMSUFIni: TDec1302;
}
export interface TCTeOSInfCTeImpInfTribFed {
    VPIS?: TDec1302;
    VCOFINS?: TDec1302;
    VIR?: TDec1302;
    VINSS?: TDec1302;
    VCSLL?: TDec1302;
}
export interface TCTeOSInfCTeImp {
    ICMS: TImpOS;
    VTotTrib?: TDec1302;
    InfAdFisco?: string;
    ICMSUFFim?: TCTeOSInfCTeImpICMSUFFim;
    InfTribFed?: TCTeOSInfCTeImpInfTribFed;
    IBSCBS?: TTribCTe;
    VTotDFe?: TDec1302;
}
export interface TCTeOSInfCTePgtoVinc {
    Pgto: ReadonlyArray<TPagamentoRTC>;
}
export interface TCTeOSInfCTeInfCTeNormInfServicoInfQ {
    QCarga: TDec1104;
}
export interface TCTeOSInfCTeInfCTeNormInfServico {
    XDescServ: string;
    InfQ?: TCTeOSInfCTeInfCTeNormInfServicoInfQ;
}
export interface TCTeOSInfCTeInfCTeNormInfDocRef {
    NDoc?: string;
    Serie?: string;
    Subserie?: string;
    DEmi?: TData;
    VDoc?: TDec1302;
    ChBPe?: string;
}
export interface TCTeOSInfCTeInfCTeNormSeg {
    RespSeg: string;
    XSeg?: string;
    NApol?: string;
}
export interface TCTeOSInfCTeInfCTeNormInfModal {
    VersaoModal: string;
    Any: ReadonlyArray<RawElement>;
}
export interface TCTeOSInfCTeInfCTeNormInfCTeSub {
    ChCTe: TChDFe;
}
export interface TCTeOSInfCTeInfCTeNormCobrFat {
    NFat?: string;
    VOrig?: TDec1302Opc;
    VDesc?: TDec1302Opc;
    VLiq?: TDec1302Opc;
}
export interface TCTeOSInfCTeInfCTeNormCobrDup {
    NDup?: string;
    DVenc?: TData;
    VDup?: TDec1302Opc;
}
export interface TCTeOSInfCTeInfCTeNormCobr {
    Fat?: TCTeOSInfCTeInfCTeNormCobrFat;
    Dup: ReadonlyArray<TCTeOSInfCTeInfCTeNormCobrDup>;
}
export interface TCTeOSInfCTeInfCTeNormInfGTVeComp {
    TpComp: string;
    VComp: TDec1302;
    XComp?: string;
}
export interface TCTeOSInfCTeInfCTeNormInfGTVe {
    ChCTe: TChDFe;
    Comp: ReadonlyArray<TCTeOSInfCTeInfCTeNormInfGTVeComp>;
}
export interface TCTeOSInfCTeInfCTeNorm {
    InfServico: TCTeOSInfCTeInfCTeNormInfServico;
    InfDocRef: ReadonlyArray<TCTeOSInfCTeInfCTeNormInfDocRef>;
    Seg: ReadonlyArray<TCTeOSInfCTeInfCTeNormSeg>;
    InfModal?: TCTeOSInfCTeInfCTeNormInfModal;
    InfCTeSub?: TCTeOSInfCTeInfCTeNormInfCTeSub;
    RefCTeCanc?: string;
    Cobr?: TCTeOSInfCTeInfCTeNormCobr;
    InfGTVe: ReadonlyArray<TCTeOSInfCTeInfCTeNormInfGTVe>;
}
export interface TCTeOSInfCTeInfCTeComp {
    ChCTe: TChDFe;
}
export interface TCTeOSInfCTeAutXML {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
}
export interface TCTeOSInfCTe {
    Versao: string;
    ID: string;
    Ide: TCTeOSInfCTeIde;
    Compl?: TCTeOSInfCTeCompl;
    Emit: TCTeOSInfCTeEmit;
    Toma?: TCTeOSInfCTeToma;
    VPrest: TCTeOSInfCTeVPrest;
    Imp: TCTeOSInfCTeImp;
    PgtoVinc?: TCTeOSInfCTePgtoVinc;
    InfCTeNorm?: TCTeOSInfCTeInfCTeNorm;
    InfCTeComp: ReadonlyArray<TCTeOSInfCTeInfCTeComp>;
    AutXML: ReadonlyArray<TCTeOSInfCTeAutXML>;
    InfRespTec?: TRespTec;
}
export interface TCTeOSInfCTeSupl {
    QRCodCTe: string;
}
export interface TCTeOS {
    Versao: string;
    InfCTe: TCTeOSInfCTe;
    InfCTeSupl?: TCTeOSInfCTeSupl;
    Signature: SignatureType;
}
export interface TCTeSimpInfCTeIdeGPagAntecipado {
    ChDFePagAnt: ReadonlyArray<TChDFe>;
}
export interface TCTeSimpInfCTeIdeGMultaJuros {
    ChCTeRef: TChDFe;
}
export interface TCTeSimpInfCTeIde {
    CUF: TCodUFIBGE;
    CCT: string;
    CFOP: TCFOP;
    NatOp: string;
    Mod: TModCT;
    Serie: string;
    NCT: TNF;
    DhEmi: string;
    TpImp: string;
    TpEmis: string;
    CDV: string;
    TpAmb: TAmb;
    TpCTe: TFinCTeSimp;
    ProcEmi: TProcEmiCTe;
    VerProc: string;
    CMunEnv: TCodMunIBGE;
    XMunEnv: string;
    UFEnv: TUF;
    Modal: TModTranspSimp;
    TpServ: string;
    UFIni: TUF;
    UFFim: TUF;
    Retira: string;
    XDetRetira?: string;
    DhCont?: TDateTimeUTC;
    XJust?: string;
    GCompraGov?: TCompraGovReduzido;
    TpPagAnt?: TPagAnt;
    GPagAntecipado?: TCTeSimpInfCTeIdeGPagAntecipado;
    GMultaJuros?: TCTeSimpInfCTeIdeGMultaJuros;
}
export interface TCTeSimpInfCTeComplFluxoPass {
    XPass?: string;
}
export interface TCTeSimpInfCTeComplFluxo {
    XOrig?: string;
    Pass: ReadonlyArray<TCTeSimpInfCTeComplFluxoPass>;
    XDest?: string;
    XRota?: string;
}
export interface TCTeSimpInfCTeComplObsCont {
    XCampo: string;
    XTexto: string;
}
export interface TCTeSimpInfCTeComplObsFisco {
    XCampo: string;
    XTexto: string;
}
export interface TCTeSimpInfCTeCompl {
    XCaracAd?: string;
    XCaracSer?: string;
    Fluxo?: TCTeSimpInfCTeComplFluxo;
    XObs?: string;
    ObsCont: ReadonlyArray<TCTeSimpInfCTeComplObsCont>;
    ObsFisco: ReadonlyArray<TCTeSimpInfCTeComplObsFisco>;
}
export interface TCTeSimpInfCTeEmit {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
    IE?: string;
    IEST?: string;
    XNome: string;
    XFant?: string;
    EnderEmit: TEndeEmi;
    CRT: TCRT;
    ISUFEmit?: string;
    TpRegimeIBSCBS?: TRegimeIBSCBS;
}
export interface TCTeSimpInfCTeToma {
    Toma: string;
    IndIEToma: string;
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IE?: string;
    XNome: string;
    ISUF?: string;
    Fone?: TFone;
    EnderToma: TEndereco;
    Email?: TEmail;
}
export interface TCTeSimpInfCTeInfCargaInfQ {
    CUnid: string;
    TpMed: string;
    QCarga: TDec1104;
}
export interface TCTeSimpInfCTeInfCarga {
    VCarga: TDec1302;
    ProPred: string;
    XOutCat?: string;
    InfQ: ReadonlyArray<TCTeSimpInfCTeInfCargaInfQ>;
    VCargaAverb?: TDec1302Opc;
}
export interface TCTeSimpInfCTeDetComp {
    XNome: string;
    VComp: TDec1302;
}
export interface TCTeSimpInfCTeDetInfNFe {
    ChNFe: string;
    PIN?: string;
    DPrev?: TData;
    InfUnidCarga: ReadonlyArray<TUnidCarga>;
    InfUnidTransp: ReadonlyArray<TUnidadeTransp>;
}
export interface TCTeSimpInfCTeDetInfDocAntInfNFeTranspParcial {
    ChNFe: TChDFe;
}
export interface TCTeSimpInfCTeDetInfDocAnt {
    ChCTe: TChDFe;
    TpPrest: string;
    InfNFeTranspParcial: ReadonlyArray<TCTeSimpInfCTeDetInfDocAntInfNFeTranspParcial>;
}
export interface TCTeSimpInfCTeDet {
    NItem: string;
    CMunIni: TCodMunIBGE;
    XMunIni: string;
    CMunFim: TCodMunIBGE;
    XMunFim: string;
    VPrest: TDec1302;
    VPrestLiq?: TDec1302;
    VRec: TDec1302;
    Comp: ReadonlyArray<TCTeSimpInfCTeDetComp>;
    IBSCBS?: TTribCTe;
    InfNFe: ReadonlyArray<TCTeSimpInfCTeDetInfNFe>;
    InfDocAnt: ReadonlyArray<TCTeSimpInfCTeDetInfDocAnt>;
}
export interface TCTeSimpInfCTeInfModal {
    VersaoModal: string;
    Any: ReadonlyArray<RawElement>;
}
export interface TCTeSimpInfCTeCobrFat {
    NFat?: string;
    VOrig?: TDec1302Opc;
    VDesc?: TDec1302Opc;
    VLiq?: TDec1302Opc;
}
export interface TCTeSimpInfCTeCobrDup {
    NDup?: string;
    DVenc?: TData;
    VDup?: TDec1302Opc;
}
export interface TCTeSimpInfCTeCobr {
    Fat?: TCTeSimpInfCTeCobrFat;
    Dup: ReadonlyArray<TCTeSimpInfCTeCobrDup>;
}
export interface TCTeSimpInfCTeInfCTeSub {
    ChCTe: TChDFe;
    IndAlteraToma?: string;
}
export interface TCTeSimpInfCTeImpICMSUFFim {
    VBCUFFim: TDec1302;
    PFCPUFFim: TDec0302;
    PICMSUFFim: TDec0302;
    PICMSInter: TDec0302;
    VFCPUFFim: TDec1302;
    VICMSUFFim: TDec1302;
    VICMSUFIni: TDec1302;
}
export interface TCTeSimpInfCTeImp {
    ICMS: TImp;
    VTotTrib?: TDec1302;
    InfAdFisco?: string;
    ICMSUFFim?: TCTeSimpInfCTeImpICMSUFFim;
}
export interface TCTeSimpInfCTePgtoVinc {
    Pgto: ReadonlyArray<TPagamentoRTC>;
}
export interface TCTeSimpInfCTeTotal {
    VTPrest: TDec1302;
    VTPrestLiq?: TDec1302;
    VTRec: TDec1302;
    IBSCBSTot?: TIBSCBSTot;
    VTotDFe?: TDec1302;
}
export interface TCTeSimpInfCTeAutXML {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
}
export interface TCTeSimpInfCTeInfSolicNFF {
    XSolic: string;
}
export interface TCTeSimpInfCTeInfPAAPAASignature {
    SignatureValue: Base64Binary;
    RSAKeyValue: TRSAKeyValueType;
}
export interface TCTeSimpInfCTeInfPAA {
    CNPJPAA: TCNPJ;
    PAASignature: TCTeSimpInfCTeInfPAAPAASignature;
}
export interface TCTeSimpInfCTe {
    Versao: string;
    ID: string;
    Ide: TCTeSimpInfCTeIde;
    Compl?: TCTeSimpInfCTeCompl;
    Emit: TCTeSimpInfCTeEmit;
    Toma: TCTeSimpInfCTeToma;
    InfCarga: TCTeSimpInfCTeInfCarga;
    Det: ReadonlyArray<TCTeSimpInfCTeDet>;
    InfModal: TCTeSimpInfCTeInfModal;
    Cobr?: TCTeSimpInfCTeCobr;
    InfCTeSub?: TCTeSimpInfCTeInfCTeSub;
    Imp: TCTeSimpInfCTeImp;
    PgtoVinc?: TCTeSimpInfCTePgtoVinc;
    Total: TCTeSimpInfCTeTotal;
    AutXML: ReadonlyArray<TCTeSimpInfCTeAutXML>;
    InfRespTec?: TRespTec;
    InfSolicNFF?: TCTeSimpInfCTeInfSolicNFF;
    InfPAA?: TCTeSimpInfCTeInfPAA;
}
export interface TCTeSimpInfCTeSupl {
    QRCodCTe: string;
}
export interface TCTeSimp {
    InfCTe: TCTeSimpInfCTe;
    InfCTeSupl?: TCTeSimpInfCTeSupl;
    Signature: SignatureType;
}
export type TCFOP = string;
export type TChDFe = string;
export type TChDFeRTC = string;
export type TCNPJ = string;
export type TCNPJBaseRTC = string;
export type TCNPJOpc = string;
export type TCNPJRTC = string;
export type TCodMunIBGE = string;
export type TCodUFIBGE = string;
export type TCompetApur = string;
export interface TCompraGov {
    TpEnteGov: TEnteGov;
    PRedutor: TDec030204RTC;
    TpOperGov: TOperCompraGov;
    RefDFeAnt: ReadonlyArray<TChDFeRTC>;
}
export interface TCompraGovReduzido {
    TpEnteGov: TEnteGov;
    PRedutor: TDec030204RTC;
    TpOperGov: TOperCompraGov;
    RefDFeAnt: ReadonlyArray<TChDFeRTC>;
}
export type TContainer = string;
export type TCPF = string;
export type TCPFVar = string;
export interface TCredPres {
    PCredPres: TDec030204RTC;
    VCredPres?: TDec1302RTC;
    VCredPresCondSus?: TDec1302RTC;
}
export interface TCredPresIBSZFM {
    CompetApur: TCompetApur;
    TpCredPresIBSZFM: TTpCredPresIBSZFM;
    VCredPresIBSZFM: TDec1302RTC;
}
export interface TCredPresOper {
    VBCCredPres: TDec1302RTC;
    CCredPres: TcCredPres;
    GIBSCredPres?: TCredPres;
    GCBSCredPres?: TCredPres;
}
export type TData = string;
export type TDateTimeUTC = string;
export type TDec1104RTC = string;
export type TDec1302RTC = string;
export type TDec0302 = string;
export type TDec0302Opc = string;
export type TDec03020303 = string;
export type TDec030204RTC = string;
export type TDec0303 = string;
export type TDec0803 = string;
export type TDec0803Opc = string;
export type TDec0804 = string;
export type TDec0804Opc = string;
export type TDec0906Opc = string;
export type TDec1104 = string;
export type TDec1104OpRTC = string;
export type TDec1104Opc = string;
export type TDec1203 = string;
export type TDec1203Opc = string;
export type TDec1204 = string;
export type TDec1204Opc = string;
export type TDec1302 = string;
export type TDec1302Opc = string;
export interface TDevTrib {
    PDevTrib?: TDec030204RTC;
    VDevTrib: TDec1302RTC;
}
export interface TDif {
    PDif: TDec030204RTC;
    VDif: TDec1302RTC;
}
export type TDocAssoc = string;
export type TEmail = string;
export interface TEndOrg {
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
    Fone?: TFone;
}
export interface TEndReEnt {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
    XNome: string;
    XLgr: string;
    Nro: string;
    XCpl?: string;
    XBairro: string;
    CMun: TCodMunIBGE;
    XMun: string;
    UF: TUF;
}
export interface TEndeEmi {
    XLgr: string;
    Nro: string;
    XCpl?: string;
    XBairro: string;
    CMun: TCodMunIBGE;
    XMun: string;
    CEP?: string;
    UF: TUFSemEX;
    Fone?: TFone;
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
}
export interface TEndernac {
    XLgr: string;
    Nro: string;
    XCpl?: string;
    XBairro: string;
    CMun: TCodMunIBGE;
    XMun: string;
    CEP?: string;
    UF: TUF;
}
export type TEnteGov = string;
export interface TEstornoCred {
    VIBSEstCred: TDec1302RTC;
    VCBSEstCred: TDec1302RTC;
}
export type TFinCTe = string;
export type TFinCTeSimp = string;
export type TFinGTVe = string;
export type TFone = string;
export interface TGTVeInfCTeIdeToma {
    Toma: string;
}
export interface TGTVeInfCTeIdeTomaTerceiro {
    Toma: string;
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IE?: string;
    XNome: string;
    XFant?: string;
    Fone?: TFone;
    EnderToma: TEndereco;
    Email?: TEmail;
}
export interface TGTVeInfCTeIde {
    CUF: TCodUFIBGE;
    CCT: string;
    CFOP: TCFOP;
    NatOp: string;
    Mod: TModGTVe;
    Serie: string;
    NCT: TNF;
    DhEmi: string;
    TpImp: string;
    TpEmis: string;
    CDV: string;
    TpAmb: TAmb;
    TpCTe: string;
    VerProc: string;
    CMunEnv: TCodMunIBGE;
    XMunEnv: string;
    UFEnv: TUF;
    Modal: string;
    TpServ: string;
    IndIEToma: string;
    DhSaidaOrig: string;
    DhChegadaDest: string;
    Toma?: TGTVeInfCTeIdeToma;
    TomaTerceiro?: TGTVeInfCTeIdeTomaTerceiro;
    DhCont?: TDateTimeUTC;
    XJust?: string;
}
export interface TGTVeInfCTeComplObsCont {
    XCampo: string;
    XTexto: string;
}
export interface TGTVeInfCTeComplObsFisco {
    XCampo: string;
    XTexto: string;
}
export interface TGTVeInfCTeCompl {
    XCaracAd?: string;
    XCaracSer?: string;
    XEmi?: string;
    XObs?: string;
    ObsCont: ReadonlyArray<TGTVeInfCTeComplObsCont>;
    ObsFisco: ReadonlyArray<TGTVeInfCTeComplObsFisco>;
}
export interface TGTVeInfCTeEmit {
    CNPJ: TCNPJ;
    IE: string;
    IEST?: string;
    XNome: string;
    XFant?: string;
    EnderEmit: TEndeEmi;
    ISUFEmit?: string;
}
export interface TGTVeInfCTeRem {
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IE?: string;
    XNome: string;
    XFant?: string;
    Fone?: TFone;
    EnderReme: TEndereco;
    Email?: string;
}
export interface TGTVeInfCTeDest {
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IE?: string;
    XNome: string;
    Fone?: TFone;
    ISUF?: string;
    EnderDest: TEndereco;
    Email?: TEmail;
}
export interface TGTVeInfCTeDetGTVInfEspecie {
    TpEspecie: string;
    VEspecie: TDec1302;
    TpNumerario: string;
    XMoedaEstr?: string;
}
export interface TGTVeInfCTeDetGTVInfVeiculo {
    Placa: TPlaca;
    UF?: TUF;
    RNTRC?: string;
}
export interface TGTVeInfCTeDetGTV {
    InfEspecie: ReadonlyArray<TGTVeInfCTeDetGTVInfEspecie>;
    QCarga: TDec1104;
    InfVeiculo: ReadonlyArray<TGTVeInfCTeDetGTVInfVeiculo>;
}
export interface TGTVeInfCTeAutXML {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
}
export interface TGTVeInfCTe {
    Versao: string;
    ID: string;
    Ide: TGTVeInfCTeIde;
    Compl?: TGTVeInfCTeCompl;
    Emit: TGTVeInfCTeEmit;
    Rem: TGTVeInfCTeRem;
    Dest: TGTVeInfCTeDest;
    Origem?: TEndeEmi;
    Destino?: TEndeEmi;
    DetGTV: TGTVeInfCTeDetGTV;
    AutXML: ReadonlyArray<TGTVeInfCTeAutXML>;
    InfRespTec?: TRespTec;
}
export interface TGTVeInfCTeSupl {
    QRCodCTe: string;
}
export interface TGTVe {
    Versao: string;
    InfCTe: TGTVeInfCTe;
    InfCTeSupl?: TGTVeInfCTeSupl;
    Signature: SignatureType;
}
export interface TIBSCBSMonoTotGIBSGIBSUF {
    VDif: TDec1302RTC;
    VDevTrib: TDec1302RTC;
    VIBSUF: TDec1302RTC;
}
export interface TIBSCBSMonoTotGIBSGIBSMun {
    VDif: TDec1302RTC;
    VDevTrib: TDec1302RTC;
    VIBSMun: TDec1302RTC;
}
export interface TIBSCBSMonoTotGIBS {
    GIBSUF: TIBSCBSMonoTotGIBSGIBSUF;
    GIBSMun: TIBSCBSMonoTotGIBSGIBSMun;
    VIBS: TDec1302RTC;
    VCredPres: TDec1302RTC;
    VCredPresCondSus: TDec1302RTC;
}
export interface TIBSCBSMonoTotGCBS {
    VDif: TDec1302RTC;
    VDevTrib: TDec1302RTC;
    VCBS: TDec1302RTC;
    VCredPres: TDec1302RTC;
    VCredPresCondSus: TDec1302RTC;
}
export interface TIBSCBSMonoTotGMono {
    VIBSMono: TDec1302RTC;
    VCBSMono: TDec1302RTC;
    VIBSMonoReten: TDec1302RTC;
    VCBSMonoReten: TDec1302RTC;
    VIBSMonoRet: TDec1302RTC;
    VCBSMonoRet: TDec1302RTC;
}
export interface TIBSCBSMonoTotGEstornoCred {
    VIBSEstCred: TDec1302RTC;
    VCBSEstCred: TDec1302RTC;
}
export interface TIBSCBSMonoTot {
    VBCIBSCBS: TDec1302RTC;
    GIBS?: TIBSCBSMonoTotGIBS;
    GCBS?: TIBSCBSMonoTotGCBS;
    GMono?: TIBSCBSMonoTotGMono;
    GEstornoCred?: TIBSCBSMonoTotGEstornoCred;
}
export interface TIBSCBSTotGIBSGIBSUF {
    VDif: TDec1302RTC;
    VDevTrib: TDec1302RTC;
    VIBSUF: TDec1302RTC;
}
export interface TIBSCBSTotGIBSGIBSMun {
    VDif: TDec1302RTC;
    VDevTrib: TDec1302RTC;
    VIBSMun: TDec1302RTC;
}
export interface TIBSCBSTotGIBS {
    GIBSUF: TIBSCBSTotGIBSGIBSUF;
    GIBSMun: TIBSCBSTotGIBSGIBSMun;
    VIBS: TDec1302RTC;
}
export interface TIBSCBSTotGCBS {
    VDif: TDec1302RTC;
    VDevTrib: TDec1302RTC;
    VCBS: TDec1302RTC;
}
export interface TIBSCBSTotGTribSN {
    VIBSSN: TDec1302RTC;
    VCBSSN: TDec1302RTC;
}
export interface TIBSCBSTotGEstornoCred {
    VIBSEstCred: TDec1302RTC;
    VCBSEstCred: TDec1302RTC;
}
export interface TIBSCBSTot {
    VBCIBSCBS: TDec1302RTC;
    GIBS: TIBSCBSTotGIBS;
    GCBS: TIBSCBSTotGCBS;
    GTribSN?: TIBSCBSTotGTribSN;
    GEstornoCred?: TIBSCBSTotGEstornoCred;
}
export type TIPv4 = string;
export interface TIS {
    CSTIS: TCST;
    CClassTribIS: TcClassTrib;
    VBCIS?: TDec1302RTC;
    PIS?: TDec030204RTC;
    AdRemIS?: TDec030204RTC;
    UTrib?: string;
    QTrib?: TDec1104OpRTC;
    VIS?: TDec1302RTC;
}
export interface TISTot {
    VIS: TDec1302RTC;
}
export type TIDLote = string;
export type TIe = string;
export type TIeDest = string;
export interface TImpICMS00 {
    CST: string;
    VBC: TDec1302;
    PICMS: TDec0302;
    VICMS: TDec1302;
}
export interface TImpICMS20 {
    CST: string;
    PRedBC: TDec0302Opc;
    VBC: TDec1302;
    PICMS: TDec0302;
    VICMS: TDec1302;
    VICMSDeson?: TDec1302;
    CBenef?: string;
}
export interface TImpICMS45 {
    CST: string;
    VICMSDeson?: TDec1302;
    CBenef?: string;
}
export interface TImpICMS60 {
    CST: string;
    VBCSTRet: TDec1302;
    VICMSSTRet: TDec1302;
    PICMSSTRet: TDec0302;
    VCred?: TDec1302;
    VICMSDeson?: TDec1302;
    CBenef?: string;
}
export interface TImpICMS90 {
    CST: string;
    PRedBC?: TDec0302Opc;
    VBC: TDec1302;
    PICMS: TDec0302;
    VICMS: TDec1302;
    VCred?: TDec1302;
    VICMSDeson?: TDec1302;
    CBenef?: string;
}
export interface TImpICMSOutraUF {
    CST: string;
    PRedBCOutraUF?: TDec0302Opc;
    VBCOutraUF: TDec1302;
    PICMSOutraUF: TDec0302;
    VICMSOutraUF: TDec1302;
    VICMSDeson?: TDec1302;
    CBenef?: string;
}
export interface TImpICMSSN {
    CST: string;
    IndSN: string;
}
export interface TImpGICMSPrevistoPagtoAntecip {
    VICMSPrevisto: TDec1302;
}
export interface TImp {
    ICMS00?: TImpICMS00;
    ICMS20?: TImpICMS20;
    ICMS45?: TImpICMS45;
    ICMS60?: TImpICMS60;
    ICMS90?: TImpICMS90;
    ICMSOutraUF?: TImpICMSOutraUF;
    ICMSSN?: TImpICMSSN;
    GICMSPrevistoPagtoAntecip?: TImpGICMSPrevistoPagtoAntecip;
}
export interface TImpOSICMS00 {
    CST: string;
    VBC: TDec1302;
    PICMS: TDec0302;
    VICMS: TDec1302;
}
export interface TImpOSICMS20 {
    CST: string;
    PRedBC: TDec0302Opc;
    VBC: TDec1302;
    PICMS: TDec0302;
    VICMS: TDec1302;
    VICMSDeson?: TDec1302;
    CBenef?: string;
}
export interface TImpOSICMS45 {
    CST: string;
    VICMSDeson?: TDec1302;
    CBenef?: string;
}
export interface TImpOSICMS90 {
    CST: string;
    PRedBC?: TDec0302Opc;
    VBC: TDec1302;
    PICMS: TDec0302;
    VICMS: TDec1302;
    VCred?: TDec1302;
    VICMSDeson?: TDec1302;
    CBenef?: string;
}
export interface TImpOSICMSOutraUF {
    CST: string;
    PRedBCOutraUF?: TDec0302Opc;
    VBCOutraUF: TDec1302;
    PICMSOutraUF: TDec0302;
    VICMSOutraUF: TDec1302;
    VICMSDeson?: TDec1302;
    CBenef?: string;
}
export interface TImpOSICMSSN {
    CST: string;
    IndSN: string;
}
export interface TImpOSGICMSPrevistoPagtoAntecip {
    VICMSPrevisto: TDec1302;
}
export interface TImpOS {
    ICMS00?: TImpOSICMS00;
    ICMS20?: TImpOSICMS20;
    ICMS45?: TImpOSICMS45;
    ICMS90?: TImpOSICMS90;
    ICMSOutraUF?: TImpOSICMSOutraUF;
    ICMSSN?: TImpOSICMSSN;
    GICMSPrevistoPagtoAntecip?: TImpOSGICMSPrevistoPagtoAntecip;
}
export type TIndDoacao = string;
export type TJust = string;
export type TLatitude = string;
export interface TLocal {
    CMun: TCodMunIBGE;
    XMun: string;
    UF: TUF;
}
export type TLongitude = string;
export type TMed = string;
export type TModCT = string;
export type TModCTOS = string;
export type TModCTCargaOS = string;
export type TModDoc = string;
export type TModGTVe = string;
export type TModNF = string;
export type TModTransp = string;
export type TModTranspGTVe = string;
export type TModTranspOS = string;
export type TModTranspSimp = string;
export interface TMonofasiaGMonoPadrao {
    QBCMono: TDec1104RTC;
    AdRemIBS: TDec030204RTC;
    AdRemCBS: TDec030204RTC;
    VIBSMono: TDec1302RTC;
    VCBSMono: TDec1302RTC;
}
export interface TMonofasiaGMonoReten {
    QBCMonoReten: TDec1104RTC;
    AdRemIBSReten: TDec030204RTC;
    VIBSMonoReten: TDec1302RTC;
    AdRemCBSReten: TDec030204RTC;
    VCBSMonoReten: TDec1302RTC;
}
export interface TMonofasiaGMonoRet {
    QBCMonoRet: TDec1104RTC;
    AdRemIBSRet: TDec030204RTC;
    VIBSMonoRet: TDec1302RTC;
    AdRemCBSRet: TDec030204RTC;
    VCBSMonoRet: TDec1302RTC;
}
export interface TMonofasiaGMonoDif {
    PDifIBS: TDec030204RTC;
    VIBSMonoDif: TDec1302RTC;
    PDifCBS: TDec030204RTC;
    VCBSMonoDif: TDec1302RTC;
}
export interface TMonofasia {
    GMonoPadrao?: TMonofasiaGMonoPadrao;
    GMonoReten?: TMonofasiaGMonoReten;
    GMonoRet?: TMonofasiaGMonoRet;
    GMonoDif?: TMonofasiaGMonoDif;
    VTotIBSMonoItem: TDec1302RTC;
    VTotCBSMonoItem: TDec1302RTC;
}
export type TMotivo = string;
export type TNF = string;
export type TOperCompraGov = string;
export type TPagAnt = string;
export interface TPagRef {
    RefDFe: ReadonlyArray<TChDFeRTC>;
}
export interface TPagamentoRTC {
    NPag: string;
    IDTransacao: string;
    TpMeioPgto: string;
    CNPJReceb: TCNPJRTC;
    CNPJBasePSP: TCNPJBaseRTC;
}
export type TPlaca = string;
export type TProcEmi = string;
export type TProcEmiCTe = string;
export type TProt = string;
export interface TProtCTeInfProt {
    ID?: ID;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    ChCTe: TChDFe;
    DhRecbto: TDateTimeUTC;
    NProt?: TProt;
    DigVal?: DigestValueType;
    CStat: TStat;
    XMotivo: TMotivo;
}
export interface TProtCTeInfFisco {
    CMsg: TStat;
    XMsg: TMotivo;
}
export interface TProtCTe {
    Versao: string;
    InfProt: TProtCTeInfProt;
    InfFisco?: TProtCTeInfFisco;
    Signature?: SignatureType;
}
export interface TProtCTeOSInfProt {
    ID?: ID;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    ChCTe: TChDFe;
    DhRecbto: TDateTimeUTC;
    NProt?: TProt;
    DigVal?: DigestValueType;
    CStat: TStat;
    XMotivo: TMotivo;
}
export interface TProtCTeOSInfFisco {
    CMsg: TStat;
    XMsg: TMotivo;
}
export interface TProtCTeOS {
    Versao: string;
    InfProt: TProtCTeOSInfProt;
    InfFisco?: TProtCTeOSInfFisco;
    Signature?: SignatureType;
}
export interface TProtGTVeInfProt {
    ID?: ID;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    ChCTe: TChDFe;
    DhRecbto: TDateTimeUTC;
    NProt?: TProt;
    DigVal?: DigestValueType;
    CStat: TStat;
    XMotivo: TMotivo;
}
export interface TProtGTVeInfFisco {
    CMsg: TStat;
    XMsg: TMotivo;
}
export interface TProtGTVe {
    Versao: string;
    InfProt: TProtGTVeInfProt;
    InfFisco?: TProtGTVeInfFisco;
    Signature?: SignatureType;
}
export type TRBSN = string;
export type TRNTRC = string;
export interface TRSAKeyValueType {
    Modulus: Base64Binary;
    Exponent: Base64Binary;
}
export type TRec = string;
export interface TRed {
    PRedAliq: TDec030204RTC;
    PAliqEfet: TDec030204RTC;
}
export type TRegimeIBSCBS = string;
export interface TRespTec {
    CNPJ: TCNPJ;
    XContato: string;
    Email: TEmail;
    Fone: string;
    IDCSRT?: string;
    HashCSRT?: string;
}
export interface TRetCTe {
    Versao: TVerCTe;
    TpAmb: TAmb;
    CUF: TCodUFIBGE;
    VerAplic: TVerAplic;
    CStat: TStat;
    XMotivo: TMotivo;
    ProtCTe?: TProtCTe;
}
export interface TRetCTeOS {
    Versao: TVerCTe;
    TpAmb: TAmb;
    CUF: TCodUFIBGE;
    VerAplic: TVerAplic;
    CStat: TStat;
    XMotivo: TMotivo;
    ProtCTe?: TProtCTeOS;
}
export interface TRetCTeSimp {
    Versao: TVerCTe;
    TpAmb: TAmb;
    CUF: TCodUFIBGE;
    VerAplic: TVerAplic;
    CStat: TStat;
    XMotivo: TMotivo;
    ProtCTe?: TProtCTe;
}
export interface TRetGTVe {
    Versao: TVerCTe;
    TpAmb: TAmb;
    CUF: TCodUFIBGE;
    VerAplic: TVerAplic;
    CStat: TStat;
    XMotivo: TMotivo;
    ProtCTe?: TProtGTVe;
}
export type TSerie = string;
export type TServ = string;
export type TStat = string;
export type TString = string;
export type TStringRTC = string;
export type TTime = string;
export interface TTotalSN {
    VRBSNTot: TDec1302RTC;
    VIBSSNTot?: TDec1302RTC;
    VIBSSNtotPendSusp?: TDec1302RTC;
    VCBSSNTot?: TDec1302RTC;
    VCBSSNtotPendSusp?: TDec1302RTC;
}
export type TTpCredPresIBSZFM = string;
export interface TTransfCred {
    VIBS: TDec1302RTC;
    VCBS: TDec1302RTC;
}
export interface TTribBPe {
    CST: TCST;
    CClassTrib: TcClassTrib;
    IndDoacao?: TIndDoacao;
    GIBSCBS?: TCIBS;
    GTribSN?: TTribSN;
    GEstornoCred?: TEstornoCred;
}
export interface TTribCTe {
    CST: TCST;
    CClassTrib: TcClassTrib;
    IndDoacao?: TIndDoacao;
    GIBSCBS?: TCIBS;
    GTribSN?: TTribSN;
    GEstornoCred?: TEstornoCred;
}
export interface TTribCompraGov {
    PAliqIBSUF: TDec030204RTC;
    VTribIBSUF: TDec1302RTC;
    PAliqIBSMun: TDec030204RTC;
    VTribIBSMun: TDec1302RTC;
    PAliqCBS: TDec030204RTC;
    VTribCBS: TDec1302RTC;
}
export interface TTribItemSN {
    NItem: string;
    VRBSNItem: TDec1302RTC;
    TpRBSN: TRBSN;
    PIBSSN?: TDec030204RTC;
    VIBSSN?: TDec1302RTC;
    PCBSSN?: TDec030204RTC;
    VCBSSN?: TDec1302RTC;
    VIBSPendSusp?: TDec1302RTC;
    VCBSPendSusp?: TDec1302RTC;
}
export interface TTribNF3e {
    CST: TCST;
    CClassTrib: TcClassTrib;
    IndDoacao?: TIndDoacao;
    GIBSCBS?: TCIBS;
    GEstornoCred?: TEstornoCred;
}
export interface TTribNFAg {
    CST: TCST;
    CClassTrib: TcClassTrib;
    IndDoacao?: TIndDoacao;
    GIBSCBS?: TCIBS;
    GTribSN?: TTribSN;
    GEstornoCred?: TEstornoCred;
}
export interface TTribNFCe {
    CST: TCST;
    CClassTrib: TcClassTrib;
    IndDoacao?: TIndDoacao;
    GIBSCBS?: TCIBSNFe;
    GIBSCBSMono?: TMonofasia;
}
export interface TTribNFCom {
    CST: TCST;
    CClassTrib: TcClassTrib;
    IndDoacao?: TIndDoacao;
    GIBSCBS?: TCIBS;
    GTribSN?: TTribSN;
    GEstornoCred?: TEstornoCred;
}
export interface TTribNFGas {
    CST: TCST;
    CClassTrib: TcClassTrib;
    IndDoacao?: TIndDoacao;
    GIBSCBS?: TCIBS;
    GEstornoCred?: TEstornoCred;
}
export interface TTribNFe {
    CST: TCST;
    CClassTrib: TcClassTrib;
    IndDoacao?: TIndDoacao;
    GIBSCBS?: TCIBSNFe;
    GIBSCBSMono?: TMonofasia;
    GTransfCred?: TTransfCred;
    GAjusteCompet?: TAjusteCompet;
    GEstornoCred?: TEstornoCred;
    GCredPresOper?: TCredPresOper;
    GCredPresIBSZFM?: TCredPresIBSZFM;
}
export interface TTribRegular {
    CSTReg: TCST;
    CClassTribReg: TcClassTrib;
    PAliqEfetRegIBSUF: TDec030204RTC;
    VTribRegIBSUF: TDec1302RTC;
    PAliqEfetRegIBSMun: TDec030204RTC;
    VTribRegIBSMun: TDec1302RTC;
    PAliqEfetRegCBS: TDec030204RTC;
    VTribRegCBS: TDec1302RTC;
}
export interface TTribSNGIBSSN {
    PIBSSN: TDec030204RTC;
    VIBSSN: TDec1302RTC;
}
export interface TTribSNGCBSSN {
    PCBSSN: TDec030204RTC;
    VCBSSN: TDec1302RTC;
}
export interface TTribSN {
    GIBSSN?: TTribSNGIBSSN;
    GCBSSN?: TTribSNGCBSSN;
}
export type TUFSemEX = string;
export type TUF = string;
export interface TUnidCargaLacUnidCarga {
    NLacre: string;
}
export interface TUnidCarga {
    TpUnidCarga: TtipoUnidCarga;
    IDUnidCarga: TContainer;
    LacUnidCarga: ReadonlyArray<TUnidCargaLacUnidCarga>;
    QtdRat?: TDec03020303;
}
export interface TUnidadeTranspLacUnidTransp {
    NLacre: string;
}
export interface TUnidadeTransp {
    TpUnidTransp: TtipoUnidTransp;
    IDUnidTransp: TContainer;
    LacUnidTransp: ReadonlyArray<TUnidadeTranspLacUnidTransp>;
    InfUnidCarga: ReadonlyArray<TUnidCarga>;
    QtdRat?: TDec03020303;
}
export type TVerAplic = string;
export type TVerCTe = string;
export type Tano = string;
export type TcClassTrib = string;
export type TcCredPres = string;
export type TtipoUnidCarga = string;
export type TtipoUnidTransp = string;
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
export type GYearMonth = string;
export type String = string;
export interface AquavContentBalsa {
    XBalsa: string;
}
export interface AquavContentDetContLacre {
    NLacre: string;
}
export interface AquavContentDetContInfDocInfNF {
    Serie: string;
    NDoc: string;
    UnidRat?: TDec03020303;
}
export interface AquavContentDetContInfDocInfNFe {
    Chave: TChDFe;
    UnidRat?: TDec03020303;
}
export interface AquavContentDetContInfDoc {
    InfNF: ReadonlyArray<AquavContentDetContInfDocInfNF>;
    InfNFe: ReadonlyArray<AquavContentDetContInfDocInfNFe>;
}
export interface AquavContentDetCont {
    NCont: TContainer;
    Lacre: ReadonlyArray<AquavContentDetContLacre>;
    InfDoc?: AquavContentDetContInfDoc;
}
export interface AquavContent {
    VPrest: TDec1302;
    VAFRMM: TDec1302;
    XNavio: string;
    Balsa: ReadonlyArray<AquavContentBalsa>;
    NViag?: string;
    Direc: string;
    Irin: string;
    DetCont: ReadonlyArray<AquavContentDetCont>;
    TpNav?: string;
}
export interface Aquav {
    XMLName: string;
    Content: AquavContent;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"Aquav":[["XMLName","http://www.portalfiscal.inf.br/cte aquav","string",false],["Content","","AquavContent",false]],"AquavContent":[["VPrest","http://www.portalfiscal.inf.br/cte vPrest","TDec1302",false],["VAFRMM","http://www.portalfiscal.inf.br/cte vAFRMM","TDec1302",false],["XNavio","http://www.portalfiscal.inf.br/cte xNavio","string",false],["Balsa","http://www.portalfiscal.inf.br/cte balsa,omitempty","AquavContentBalsa",true],["NViag","http://www.portalfiscal.inf.br/cte nViag,omitempty","string",false],["Direc","http://www.portalfiscal.inf.br/cte direc","string",false],["Irin","http://www.portalfiscal.inf.br/cte irin","string",false],["DetCont","http://www.portalfiscal.inf.br/cte detCont,omitempty","AquavContentDetCont",true],["TpNav","http://www.portalfiscal.inf.br/cte tpNav,omitempty","string",false]],"AquavContentBalsa":[["XBalsa","http://www.portalfiscal.inf.br/cte xBalsa","string",false]],"AquavContentDetCont":[["NCont","http://www.portalfiscal.inf.br/cte nCont","TContainer",false],["Lacre","http://www.portalfiscal.inf.br/cte lacre,omitempty","AquavContentDetContLacre",true],["InfDoc","http://www.portalfiscal.inf.br/cte infDoc,omitempty","AquavContentDetContInfDoc",false]],"AquavContentDetContInfDoc":[["InfNF","http://www.portalfiscal.inf.br/cte infNF,omitempty","AquavContentDetContInfDocInfNF",true],["InfNFe","http://www.portalfiscal.inf.br/cte infNFe,omitempty","AquavContentDetContInfDocInfNFe",true]],"AquavContentDetContInfDocInfNF":[["Serie","http://www.portalfiscal.inf.br/cte serie","string",false],["NDoc","http://www.portalfiscal.inf.br/cte nDoc","string",false],["UnidRat","http://www.portalfiscal.inf.br/cte unidRat,omitempty","TDec03020303",false]],"AquavContentDetContInfDocInfNFe":[["Chave","http://www.portalfiscal.inf.br/cte chave","TChDFe",false],["UnidRat","http://www.portalfiscal.inf.br/cte unidRat,omitempty","TDec03020303",false]],"AquavContentDetContLacre":[["NLacre","http://www.portalfiscal.inf.br/cte nLacre","string",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TALCZFMCBS":[["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/cte pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/cte vTribRegCBS","TDec1302RTC",false]],"TALCZFMCBSNFe":[["TpALCZFMCBS","http://www.portalfiscal.inf.br/cte tpALCZFMCBS","string",false],["NProcSuframa","http://www.portalfiscal.inf.br/cte nProcSuframa,omitempty","string",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/cte pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/cte vTribRegCBS","TDec1302RTC",false]],"TAjusteCompet":[["CompetApur","http://www.portalfiscal.inf.br/cte competApur","TCompetApur",false],["VIBS","http://www.portalfiscal.inf.br/cte vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/cte vCBS","TDec1302RTC",false]],"TCIBS":[["VBC","http://www.portalfiscal.inf.br/cte vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/cte gIBSUF","TCIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/cte gIBSMun","TCIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/cte vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/cte gCBS","TCIBSGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/cte gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/cte gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSGCBS":[["PCBS","http://www.portalfiscal.inf.br/cte pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/cte gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/cte gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/cte gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/cte gALCZFMCBS,omitempty","TALCZFMCBS",false],["VCBS","http://www.portalfiscal.inf.br/cte vCBS","TDec1302RTC",false]],"TCIBSGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/cte pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/cte gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/cte gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/cte gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/cte vIBSMun","TDec1302RTC",false]],"TCIBSGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/cte pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/cte gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/cte gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/cte gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/cte vIBSUF","TDec1302RTC",false]],"TCIBSNFe":[["VBC","http://www.portalfiscal.inf.br/cte vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/cte gIBSUF","TCIBSNFeGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/cte gIBSMun","TCIBSNFeGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/cte vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/cte gCBS","TCIBSNFeGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/cte gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/cte gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSNFeGCBS":[["PCBS","http://www.portalfiscal.inf.br/cte pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/cte gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/cte gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/cte gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/cte gALCZFMCBS,omitempty","TALCZFMCBSNFe",false],["VCBS","http://www.portalfiscal.inf.br/cte vCBS","TDec1302RTC",false]],"TCIBSNFeGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/cte pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/cte gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/cte gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/cte gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/cte vIBSMun","TDec1302RTC",false]],"TCIBSNFeGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/cte pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/cte gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/cte gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/cte gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/cte vIBSUF","TDec1302RTC",false]],"TCTe":[["InfCTe","http://www.portalfiscal.inf.br/cte infCte","TCTeInfCTe",false],["InfCTeSupl","http://www.portalfiscal.inf.br/cte infCTeSupl,omitempty","TCTeInfCTeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TCTeInfCTe":[["Versao","versao,attr","string",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/cte ide","TCTeInfCTeIde",false],["Compl","http://www.portalfiscal.inf.br/cte compl,omitempty","TCTeInfCTeCompl",false],["Emit","http://www.portalfiscal.inf.br/cte emit","TCTeInfCTeEmit",false],["Rem","http://www.portalfiscal.inf.br/cte rem,omitempty","TCTeInfCTeRem",false],["Exped","http://www.portalfiscal.inf.br/cte exped,omitempty","TCTeInfCTeExped",false],["Receb","http://www.portalfiscal.inf.br/cte receb,omitempty","TCTeInfCTeReceb",false],["Dest","http://www.portalfiscal.inf.br/cte dest,omitempty","TCTeInfCTeDest",false],["VPrest","http://www.portalfiscal.inf.br/cte vPrest","TCTeInfCTeVPrest",false],["Imp","http://www.portalfiscal.inf.br/cte imp","TCTeInfCTeImp",false],["PgtoVinc","http://www.portalfiscal.inf.br/cte pgtoVinc,omitempty","TCTeInfCTePgtoVinc",false],["InfCTeNorm","http://www.portalfiscal.inf.br/cte infCTeNorm,omitempty","TCTeInfCTeInfCTeNorm",false],["InfCTeComp","http://www.portalfiscal.inf.br/cte infCteComp,omitempty","TCTeInfCTeInfCTeComp",true],["AutXML","http://www.portalfiscal.inf.br/cte autXML,omitempty","TCTeInfCTeAutXML",true],["InfRespTec","http://www.portalfiscal.inf.br/cte infRespTec,omitempty","TRespTec",false],["InfSolicNFF","http://www.portalfiscal.inf.br/cte infSolicNFF,omitempty","TCTeInfCTeInfSolicNFF",false],["InfPAA","http://www.portalfiscal.inf.br/cte infPAA,omitempty","TCTeInfCTeInfPAA",false]],"TCTeInfCTeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false]],"TCTeInfCTeCompl":[["XCaracAd","http://www.portalfiscal.inf.br/cte xCaracAd,omitempty","string",false],["XCaracSer","http://www.portalfiscal.inf.br/cte xCaracSer,omitempty","string",false],["XEmi","http://www.portalfiscal.inf.br/cte xEmi,omitempty","string",false],["Fluxo","http://www.portalfiscal.inf.br/cte fluxo,omitempty","TCTeInfCTeComplFluxo",false],["Entrega","http://www.portalfiscal.inf.br/cte Entrega,omitempty","TCTeInfCTeComplEntrega",false],["OrigCalc","http://www.portalfiscal.inf.br/cte origCalc,omitempty","string",false],["DestCalc","http://www.portalfiscal.inf.br/cte destCalc,omitempty","string",false],["XObs","http://www.portalfiscal.inf.br/cte xObs,omitempty","string",false],["ObsCont","http://www.portalfiscal.inf.br/cte ObsCont,omitempty","TCTeInfCTeComplObsCont",true],["ObsFisco","http://www.portalfiscal.inf.br/cte ObsFisco,omitempty","TCTeInfCTeComplObsFisco",true]],"TCTeInfCTeComplEntrega":[["SemData","http://www.portalfiscal.inf.br/cte semData,omitempty","TCTeInfCTeComplEntregaSemData",false],["ComData","http://www.portalfiscal.inf.br/cte comData,omitempty","TCTeInfCTeComplEntregaComData",false],["NoPeriodo","http://www.portalfiscal.inf.br/cte noPeriodo,omitempty","TCTeInfCTeComplEntregaNoPeriodo",false],["SemHora","http://www.portalfiscal.inf.br/cte semHora,omitempty","TCTeInfCTeComplEntregaSemHora",false],["ComHora","http://www.portalfiscal.inf.br/cte comHora,omitempty","TCTeInfCTeComplEntregaComHora",false],["NoInter","http://www.portalfiscal.inf.br/cte noInter,omitempty","TCTeInfCTeComplEntregaNoInter",false]],"TCTeInfCTeComplEntregaComData":[["TpPer","http://www.portalfiscal.inf.br/cte tpPer","string",false],["DProg","http://www.portalfiscal.inf.br/cte dProg","TData",false]],"TCTeInfCTeComplEntregaComHora":[["TpHor","http://www.portalfiscal.inf.br/cte tpHor","string",false],["HProg","http://www.portalfiscal.inf.br/cte hProg","TTime",false]],"TCTeInfCTeComplEntregaNoInter":[["TpHor","http://www.portalfiscal.inf.br/cte tpHor","string",false],["HIni","http://www.portalfiscal.inf.br/cte hIni","TTime",false],["HFim","http://www.portalfiscal.inf.br/cte hFim","TTime",false]],"TCTeInfCTeComplEntregaNoPeriodo":[["TpPer","http://www.portalfiscal.inf.br/cte tpPer","string",false],["DIni","http://www.portalfiscal.inf.br/cte dIni","TData",false],["DFim","http://www.portalfiscal.inf.br/cte dFim","TData",false]],"TCTeInfCTeComplEntregaSemData":[["TpPer","http://www.portalfiscal.inf.br/cte tpPer","string",false]],"TCTeInfCTeComplEntregaSemHora":[["TpHor","http://www.portalfiscal.inf.br/cte tpHor","string",false]],"TCTeInfCTeComplFluxo":[["XOrig","http://www.portalfiscal.inf.br/cte xOrig,omitempty","string",false],["Pass","http://www.portalfiscal.inf.br/cte pass,omitempty","TCTeInfCTeComplFluxoPass",true],["XDest","http://www.portalfiscal.inf.br/cte xDest,omitempty","string",false],["XRota","http://www.portalfiscal.inf.br/cte xRota,omitempty","string",false]],"TCTeInfCTeComplFluxoPass":[["XPass","http://www.portalfiscal.inf.br/cte xPass,omitempty","string",false]],"TCTeInfCTeComplObsCont":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/cte xTexto","string",false]],"TCTeInfCTeComplObsFisco":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/cte xTexto","string",false]],"TCTeInfCTeDest":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["ISUF","http://www.portalfiscal.inf.br/cte ISUF,omitempty","string",false],["EnderDest","http://www.portalfiscal.inf.br/cte enderDest","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","TEmail",false]],"TCTeInfCTeEmit":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["IEST","http://www.portalfiscal.inf.br/cte IEST,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XFant","http://www.portalfiscal.inf.br/cte xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/cte enderEmit","TEndeEmi",false],["CRT","http://www.portalfiscal.inf.br/cte CRT","TCRT",false],["ISUFEmit","http://www.portalfiscal.inf.br/cte ISUFEmit,omitempty","string",false],["TpRegimeIBSCBS","http://www.portalfiscal.inf.br/cte tpRegimeIBSCBS,omitempty","TRegimeIBSCBS",false]],"TCTeInfCTeExped":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["EnderExped","http://www.portalfiscal.inf.br/cte enderExped","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","TEmail",false]],"TCTeInfCTeIde":[["CUF","http://www.portalfiscal.inf.br/cte cUF","TCodUFIBGE",false],["CCT","http://www.portalfiscal.inf.br/cte cCT","string",false],["CFOP","http://www.portalfiscal.inf.br/cte CFOP","TCFOP",false],["NatOp","http://www.portalfiscal.inf.br/cte natOp","string",false],["Mod","http://www.portalfiscal.inf.br/cte mod","TModCT",false],["Serie","http://www.portalfiscal.inf.br/cte serie","string",false],["NCT","http://www.portalfiscal.inf.br/cte nCT","TNF",false],["DhEmi","http://www.portalfiscal.inf.br/cte dhEmi","string",false],["TpImp","http://www.portalfiscal.inf.br/cte tpImp","string",false],["TpEmis","http://www.portalfiscal.inf.br/cte tpEmis","string",false],["CDV","http://www.portalfiscal.inf.br/cte cDV","string",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["TpCTe","http://www.portalfiscal.inf.br/cte tpCTe","TFinCTe",false],["ProcEmi","http://www.portalfiscal.inf.br/cte procEmi","TProcEmiCTe",false],["VerProc","http://www.portalfiscal.inf.br/cte verProc","string",false],["IndGlobalizado","http://www.portalfiscal.inf.br/cte indGlobalizado,omitempty","string",false],["CMunEnv","http://www.portalfiscal.inf.br/cte cMunEnv","TCodMunIBGE",false],["XMunEnv","http://www.portalfiscal.inf.br/cte xMunEnv","string",false],["UFEnv","http://www.portalfiscal.inf.br/cte UFEnv","TUF",false],["Modal","http://www.portalfiscal.inf.br/cte modal","TModTransp",false],["TpServ","http://www.portalfiscal.inf.br/cte tpServ","string",false],["CMunIni","http://www.portalfiscal.inf.br/cte cMunIni","TCodMunIBGE",false],["XMunIni","http://www.portalfiscal.inf.br/cte xMunIni","string",false],["UFIni","http://www.portalfiscal.inf.br/cte UFIni","TUF",false],["CMunFim","http://www.portalfiscal.inf.br/cte cMunFim","TCodMunIBGE",false],["XMunFim","http://www.portalfiscal.inf.br/cte xMunFim","string",false],["UFFim","http://www.portalfiscal.inf.br/cte UFFim","TUF",false],["Retira","http://www.portalfiscal.inf.br/cte retira","string",false],["XDetRetira","http://www.portalfiscal.inf.br/cte xDetRetira,omitempty","string",false],["IndIEToma","http://www.portalfiscal.inf.br/cte indIEToma","string",false],["Toma3","http://www.portalfiscal.inf.br/cte toma3,omitempty","TCTeInfCTeIdeToma3",false],["Toma4","http://www.portalfiscal.inf.br/cte toma4,omitempty","TCTeInfCTeIdeToma4",false],["DhCont","http://www.portalfiscal.inf.br/cte dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/cte xJust,omitempty","string",false],["GCompraGov","http://www.portalfiscal.inf.br/cte gCompraGov,omitempty","TCompraGovReduzido",false],["TpPagAnt","http://www.portalfiscal.inf.br/cte tpPagAnt,omitempty","TPagAnt",false],["GPagAntecipado","http://www.portalfiscal.inf.br/cte gPagAntecipado,omitempty","TCTeInfCTeIdeGPagAntecipado",false],["GMultaJuros","http://www.portalfiscal.inf.br/cte gMultaJuros,omitempty","TCTeInfCTeIdeGMultaJuros",false]],"TCTeInfCTeIdeGMultaJuros":[["ChCTeRef","http://www.portalfiscal.inf.br/cte chCTeRef","TChDFe",false]],"TCTeInfCTeIdeGPagAntecipado":[["ChDFePagAnt","http://www.portalfiscal.inf.br/cte chDFePagAnt,omitempty","TChDFe",true]],"TCTeInfCTeIdeToma3":[["Toma","http://www.portalfiscal.inf.br/cte toma","string",false]],"TCTeInfCTeIdeToma4":[["Toma","http://www.portalfiscal.inf.br/cte toma","string",false],["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XFant","http://www.portalfiscal.inf.br/cte xFant,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["EnderToma","http://www.portalfiscal.inf.br/cte enderToma","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","TEmail",false]],"TCTeInfCTeImp":[["ICMS","http://www.portalfiscal.inf.br/cte ICMS","TImp",false],["VTotTrib","http://www.portalfiscal.inf.br/cte vTotTrib,omitempty","TDec1302",false],["InfAdFisco","http://www.portalfiscal.inf.br/cte infAdFisco,omitempty","string",false],["ICMSUFFim","http://www.portalfiscal.inf.br/cte ICMSUFFim,omitempty","TCTeInfCTeImpICMSUFFim",false],["IBSCBS","http://www.portalfiscal.inf.br/cte IBSCBS,omitempty","TTribCTe",false],["VTotDFe","http://www.portalfiscal.inf.br/cte vTotDFe,omitempty","TDec1302",false]],"TCTeInfCTeImpICMSUFFim":[["VBCUFFim","http://www.portalfiscal.inf.br/cte vBCUFFim","TDec1302",false],["PFCPUFFim","http://www.portalfiscal.inf.br/cte pFCPUFFim","TDec0302",false],["PICMSUFFim","http://www.portalfiscal.inf.br/cte pICMSUFFim","TDec0302",false],["PICMSInter","http://www.portalfiscal.inf.br/cte pICMSInter","TDec0302",false],["VFCPUFFim","http://www.portalfiscal.inf.br/cte vFCPUFFim","TDec1302",false],["VICMSUFFim","http://www.portalfiscal.inf.br/cte vICMSUFFim","TDec1302",false],["VICMSUFIni","http://www.portalfiscal.inf.br/cte vICMSUFIni","TDec1302",false]],"TCTeInfCTeInfCTeComp":[["ChCTe","http://www.portalfiscal.inf.br/cte chCTe","TChDFe",false]],"TCTeInfCTeInfCTeNorm":[["InfCarga","http://www.portalfiscal.inf.br/cte infCarga","TCTeInfCTeInfCTeNormInfCarga",false],["InfDoc","http://www.portalfiscal.inf.br/cte infDoc,omitempty","TCTeInfCTeInfCTeNormInfDoc",false],["DocAnt","http://www.portalfiscal.inf.br/cte docAnt,omitempty","TCTeInfCTeInfCTeNormDocAnt",false],["InfModal","http://www.portalfiscal.inf.br/cte infModal","TCTeInfCTeInfCTeNormInfModal",false],["VeicNovos","http://www.portalfiscal.inf.br/cte veicNovos,omitempty","TCTeInfCTeInfCTeNormVeicNovos",true],["Cobr","http://www.portalfiscal.inf.br/cte cobr,omitempty","TCTeInfCTeInfCTeNormCobr",false],["InfCTeSub","http://www.portalfiscal.inf.br/cte infCteSub,omitempty","TCTeInfCTeInfCTeNormInfCTeSub",false],["InfGlobalizado","http://www.portalfiscal.inf.br/cte infGlobalizado,omitempty","TCTeInfCTeInfCTeNormInfGlobalizado",false],["InfServVinc","http://www.portalfiscal.inf.br/cte infServVinc,omitempty","TCTeInfCTeInfCTeNormInfServVinc",false]],"TCTeInfCTeInfCTeNormCobr":[["Fat","http://www.portalfiscal.inf.br/cte fat,omitempty","TCTeInfCTeInfCTeNormCobrFat",false],["Dup","http://www.portalfiscal.inf.br/cte dup,omitempty","TCTeInfCTeInfCTeNormCobrDup",true]],"TCTeInfCTeInfCTeNormCobrDup":[["NDup","http://www.portalfiscal.inf.br/cte nDup,omitempty","string",false],["DVenc","http://www.portalfiscal.inf.br/cte dVenc,omitempty","TData",false],["VDup","http://www.portalfiscal.inf.br/cte vDup,omitempty","TDec1302Opc",false]],"TCTeInfCTeInfCTeNormCobrFat":[["NFat","http://www.portalfiscal.inf.br/cte nFat,omitempty","string",false],["VOrig","http://www.portalfiscal.inf.br/cte vOrig,omitempty","TDec1302Opc",false],["VDesc","http://www.portalfiscal.inf.br/cte vDesc,omitempty","TDec1302Opc",false],["VLiq","http://www.portalfiscal.inf.br/cte vLiq,omitempty","TDec1302Opc",false]],"TCTeInfCTeInfCTeNormDocAnt":[["EmiDocAnt","http://www.portalfiscal.inf.br/cte emiDocAnt,omitempty","TCTeInfCTeInfCTeNormDocAntEmiDocAnt",true]],"TCTeInfCTeInfCTeNormDocAntEmiDocAnt":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","TIe",false],["UF","http://www.portalfiscal.inf.br/cte UF,omitempty","TUF",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["IDDocAnt","http://www.portalfiscal.inf.br/cte idDocAnt,omitempty","TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAnt",true]],"TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAnt":[["IDDocAntPap","http://www.portalfiscal.inf.br/cte idDocAntPap,omitempty","TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntPap",true],["IDDocAntEle","http://www.portalfiscal.inf.br/cte idDocAntEle,omitempty","TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntEle",true]],"TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntEle":[["ChCTe","http://www.portalfiscal.inf.br/cte chCTe","TChDFe",false]],"TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntPap":[["TpDoc","http://www.portalfiscal.inf.br/cte tpDoc","string",false],["Serie","http://www.portalfiscal.inf.br/cte serie","string",false],["Subser","http://www.portalfiscal.inf.br/cte subser,omitempty","string",false],["NDoc","http://www.portalfiscal.inf.br/cte nDoc","string",false],["DEmi","http://www.portalfiscal.inf.br/cte dEmi","TData",false]],"TCTeInfCTeInfCTeNormInfCTeSub":[["ChCTe","http://www.portalfiscal.inf.br/cte chCte","TChDFe",false],["IndAlteraToma","http://www.portalfiscal.inf.br/cte indAlteraToma,omitempty","string",false]],"TCTeInfCTeInfCTeNormInfCarga":[["VCarga","http://www.portalfiscal.inf.br/cte vCarga,omitempty","TDec1302",false],["ProPred","http://www.portalfiscal.inf.br/cte proPred","string",false],["XOutCat","http://www.portalfiscal.inf.br/cte xOutCat,omitempty","string",false],["InfQ","http://www.portalfiscal.inf.br/cte infQ,omitempty","TCTeInfCTeInfCTeNormInfCargaInfQ",true],["VCargaAverb","http://www.portalfiscal.inf.br/cte vCargaAverb,omitempty","TDec1302Opc",false]],"TCTeInfCTeInfCTeNormInfCargaInfQ":[["CUnid","http://www.portalfiscal.inf.br/cte cUnid","string",false],["TpMed","http://www.portalfiscal.inf.br/cte tpMed","string",false],["QCarga","http://www.portalfiscal.inf.br/cte qCarga","TDec1104",false]],"TCTeInfCTeInfCTeNormInfDoc":[["InfNF","http://www.portalfiscal.inf.br/cte infNF,omitempty","TCTeInfCTeInfCTeNormInfDocInfNF",true],["InfNFe","http://www.portalfiscal.inf.br/cte infNFe,omitempty","TCTeInfCTeInfCTeNormInfDocInfNFe",true],["InfOutros","http://www.portalfiscal.inf.br/cte infOutros,omitempty","TCTeInfCTeInfCTeNormInfDocInfOutros",true],["InfDCe","http://www.portalfiscal.inf.br/cte infDCe,omitempty","TCTeInfCTeInfCTeNormInfDocInfDCe",true]],"TCTeInfCTeInfCTeNormInfDocInfDCe":[["Chave","http://www.portalfiscal.inf.br/cte chave","TChDFe",false]],"TCTeInfCTeInfCTeNormInfDocInfNF":[["NRoma","http://www.portalfiscal.inf.br/cte nRoma,omitempty","string",false],["NPed","http://www.portalfiscal.inf.br/cte nPed,omitempty","string",false],["Mod","http://www.portalfiscal.inf.br/cte mod","TModNF",false],["Serie","http://www.portalfiscal.inf.br/cte serie","string",false],["NDoc","http://www.portalfiscal.inf.br/cte nDoc","string",false],["DEmi","http://www.portalfiscal.inf.br/cte dEmi","TData",false],["VBC","http://www.portalfiscal.inf.br/cte vBC","TDec1302",false],["VICMS","http://www.portalfiscal.inf.br/cte vICMS","TDec1302",false],["VBCST","http://www.portalfiscal.inf.br/cte vBCST","TDec1302",false],["VST","http://www.portalfiscal.inf.br/cte vST","TDec1302",false],["VProd","http://www.portalfiscal.inf.br/cte vProd","TDec1302",false],["VNF","http://www.portalfiscal.inf.br/cte vNF","TDec1302",false],["NCFOP","http://www.portalfiscal.inf.br/cte nCFOP","TCFOP",false],["NPeso","http://www.portalfiscal.inf.br/cte nPeso,omitempty","TDec1203Opc",false],["PIN","http://www.portalfiscal.inf.br/cte PIN,omitempty","string",false],["DPrev","http://www.portalfiscal.inf.br/cte dPrev,omitempty","TData",false],["InfUnidCarga","http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty","TUnidCarga",true],["InfUnidTransp","http://www.portalfiscal.inf.br/cte infUnidTransp,omitempty","TUnidadeTransp",true]],"TCTeInfCTeInfCTeNormInfDocInfNFe":[["Chave","http://www.portalfiscal.inf.br/cte chave","TChDFe",false],["PIN","http://www.portalfiscal.inf.br/cte PIN,omitempty","string",false],["DPrev","http://www.portalfiscal.inf.br/cte dPrev,omitempty","TData",false],["InfUnidCarga","http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty","TUnidCarga",true],["InfUnidTransp","http://www.portalfiscal.inf.br/cte infUnidTransp,omitempty","TUnidadeTransp",true]],"TCTeInfCTeInfCTeNormInfDocInfOutros":[["TpDoc","http://www.portalfiscal.inf.br/cte tpDoc","string",false],["DescOutros","http://www.portalfiscal.inf.br/cte descOutros,omitempty","string",false],["NDoc","http://www.portalfiscal.inf.br/cte nDoc,omitempty","string",false],["DEmi","http://www.portalfiscal.inf.br/cte dEmi,omitempty","TData",false],["VDocFisc","http://www.portalfiscal.inf.br/cte vDocFisc,omitempty","TDec1302Opc",false],["DPrev","http://www.portalfiscal.inf.br/cte dPrev,omitempty","TData",false],["InfUnidCarga","http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty","TUnidCarga",true],["InfUnidTransp","http://www.portalfiscal.inf.br/cte infUnidTransp,omitempty","TUnidadeTransp",true]],"TCTeInfCTeInfCTeNormInfGlobalizado":[["XObs","http://www.portalfiscal.inf.br/cte xObs","string",false]],"TCTeInfCTeInfCTeNormInfModal":[["VersaoModal","versaoModal,attr","string",false],["Any",",any","RawElement",true]],"TCTeInfCTeInfCTeNormInfServVinc":[["InfCTeMultimodal","http://www.portalfiscal.inf.br/cte infCTeMultimodal,omitempty","TCTeInfCTeInfCTeNormInfServVincInfCTeMultimodal",true]],"TCTeInfCTeInfCTeNormInfServVincInfCTeMultimodal":[["ChCTeMultimodal","http://www.portalfiscal.inf.br/cte chCTeMultimodal","TChDFe",false]],"TCTeInfCTeInfCTeNormVeicNovos":[["Chassi","http://www.portalfiscal.inf.br/cte chassi","string",false],["CCor","http://www.portalfiscal.inf.br/cte cCor","string",false],["XCor","http://www.portalfiscal.inf.br/cte xCor","string",false],["CMod","http://www.portalfiscal.inf.br/cte cMod","string",false],["VUnit","http://www.portalfiscal.inf.br/cte vUnit","TDec1302",false],["VFrete","http://www.portalfiscal.inf.br/cte vFrete","TDec1302",false]],"TCTeInfCTeInfPAA":[["CNPJPAA","http://www.portalfiscal.inf.br/cte CNPJPAA","TCNPJ",false],["PAASignature","http://www.portalfiscal.inf.br/cte PAASignature","TCTeInfCTeInfPAAPAASignature",false]],"TCTeInfCTeInfPAAPAASignature":[["SignatureValue","http://www.portalfiscal.inf.br/cte SignatureValue","Base64Binary",false],["RSAKeyValue","http://www.portalfiscal.inf.br/cte RSAKeyValue","TRSAKeyValueType",false]],"TCTeInfCTeInfSolicNFF":[["XSolic","http://www.portalfiscal.inf.br/cte xSolic","string",false]],"TCTeInfCTePgtoVinc":[["Pgto","http://www.portalfiscal.inf.br/cte pgto,omitempty","TPagamentoRTC",true]],"TCTeInfCTeReceb":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["EnderReceb","http://www.portalfiscal.inf.br/cte enderReceb","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","TEmail",false]],"TCTeInfCTeRem":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XFant","http://www.portalfiscal.inf.br/cte xFant,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["EnderReme","http://www.portalfiscal.inf.br/cte enderReme","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","string",false]],"TCTeInfCTeSupl":[["QRCodCTe","http://www.portalfiscal.inf.br/cte qrCodCTe","string",false]],"TCTeInfCTeVPrest":[["VTPrest","http://www.portalfiscal.inf.br/cte vTPrest","TDec1302",false],["VTPrestLiq","http://www.portalfiscal.inf.br/cte vTPrestLiq,omitempty","TDec1302",false],["VRec","http://www.portalfiscal.inf.br/cte vRec","TDec1302",false],["Comp","http://www.portalfiscal.inf.br/cte Comp,omitempty","TCTeInfCTeVPrestComp",true]],"TCTeInfCTeVPrestComp":[["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["VComp","http://www.portalfiscal.inf.br/cte vComp","TDec1302",false]],"TCTeOS":[["Versao","versao,attr","string",false],["InfCTe","http://www.portalfiscal.inf.br/cte infCte","TCTeOSInfCTe",false],["InfCTeSupl","http://www.portalfiscal.inf.br/cte infCTeSupl,omitempty","TCTeOSInfCTeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TCTeOSInfCTe":[["Versao","versao,attr","string",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/cte ide","TCTeOSInfCTeIde",false],["Compl","http://www.portalfiscal.inf.br/cte compl,omitempty","TCTeOSInfCTeCompl",false],["Emit","http://www.portalfiscal.inf.br/cte emit","TCTeOSInfCTeEmit",false],["Toma","http://www.portalfiscal.inf.br/cte toma,omitempty","TCTeOSInfCTeToma",false],["VPrest","http://www.portalfiscal.inf.br/cte vPrest","TCTeOSInfCTeVPrest",false],["Imp","http://www.portalfiscal.inf.br/cte imp","TCTeOSInfCTeImp",false],["PgtoVinc","http://www.portalfiscal.inf.br/cte pgtoVinc,omitempty","TCTeOSInfCTePgtoVinc",false],["InfCTeNorm","http://www.portalfiscal.inf.br/cte infCTeNorm,omitempty","TCTeOSInfCTeInfCTeNorm",false],["InfCTeComp","http://www.portalfiscal.inf.br/cte infCteComp,omitempty","TCTeOSInfCTeInfCTeComp",true],["AutXML","http://www.portalfiscal.inf.br/cte autXML,omitempty","TCTeOSInfCTeAutXML",true],["InfRespTec","http://www.portalfiscal.inf.br/cte infRespTec,omitempty","TRespTec",false]],"TCTeOSInfCTeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false]],"TCTeOSInfCTeCompl":[["XCaracAd","http://www.portalfiscal.inf.br/cte xCaracAd,omitempty","string",false],["XCaracSer","http://www.portalfiscal.inf.br/cte xCaracSer,omitempty","string",false],["XEmi","http://www.portalfiscal.inf.br/cte xEmi,omitempty","string",false],["XObs","http://www.portalfiscal.inf.br/cte xObs,omitempty","string",false],["ObsCont","http://www.portalfiscal.inf.br/cte ObsCont,omitempty","TCTeOSInfCTeComplObsCont",true],["ObsFisco","http://www.portalfiscal.inf.br/cte ObsFisco,omitempty","TCTeOSInfCTeComplObsFisco",true]],"TCTeOSInfCTeComplObsCont":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/cte xTexto","string",false]],"TCTeOSInfCTeComplObsFisco":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/cte xTexto","string",false]],"TCTeOSInfCTeEmit":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ","TCNPJ",false],["IE","http://www.portalfiscal.inf.br/cte IE","string",false],["IEST","http://www.portalfiscal.inf.br/cte IEST,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XFant","http://www.portalfiscal.inf.br/cte xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/cte enderEmit","TEndeEmi",false],["CRT","http://www.portalfiscal.inf.br/cte CRT","TCRT",false],["ISUFEmit","http://www.portalfiscal.inf.br/cte ISUFEmit,omitempty","string",false],["TpRegimeIBSCBS","http://www.portalfiscal.inf.br/cte tpRegimeIBSCBS,omitempty","TRegimeIBSCBS",false]],"TCTeOSInfCTeIde":[["CUF","http://www.portalfiscal.inf.br/cte cUF","TCodUFIBGE",false],["CCT","http://www.portalfiscal.inf.br/cte cCT","string",false],["CFOP","http://www.portalfiscal.inf.br/cte CFOP","TCFOP",false],["NatOp","http://www.portalfiscal.inf.br/cte natOp","string",false],["Mod","http://www.portalfiscal.inf.br/cte mod","TModCTOS",false],["Serie","http://www.portalfiscal.inf.br/cte serie","string",false],["NCT","http://www.portalfiscal.inf.br/cte nCT","TNF",false],["DhEmi","http://www.portalfiscal.inf.br/cte dhEmi","string",false],["TpImp","http://www.portalfiscal.inf.br/cte tpImp","string",false],["TpEmis","http://www.portalfiscal.inf.br/cte tpEmis","string",false],["CDV","http://www.portalfiscal.inf.br/cte cDV","string",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["TpCTe","http://www.portalfiscal.inf.br/cte tpCTe","TFinCTe",false],["ProcEmi","http://www.portalfiscal.inf.br/cte procEmi","TProcEmi",false],["VerProc","http://www.portalfiscal.inf.br/cte verProc","string",false],["CMunEnv","http://www.portalfiscal.inf.br/cte cMunEnv","TCodMunIBGE",false],["XMunEnv","http://www.portalfiscal.inf.br/cte xMunEnv","string",false],["UFEnv","http://www.portalfiscal.inf.br/cte UFEnv","TUF",false],["Modal","http://www.portalfiscal.inf.br/cte modal","TModTranspOS",false],["TpServ","http://www.portalfiscal.inf.br/cte tpServ","string",false],["IndIEToma","http://www.portalfiscal.inf.br/cte indIEToma","string",false],["CMunIni","http://www.portalfiscal.inf.br/cte cMunIni,omitempty","TCodMunIBGE",false],["XMunIni","http://www.portalfiscal.inf.br/cte xMunIni,omitempty","string",false],["UFIni","http://www.portalfiscal.inf.br/cte UFIni,omitempty","TUF",false],["CMunFim","http://www.portalfiscal.inf.br/cte cMunFim,omitempty","TCodMunIBGE",false],["XMunFim","http://www.portalfiscal.inf.br/cte xMunFim,omitempty","string",false],["UFFim","http://www.portalfiscal.inf.br/cte UFFim,omitempty","TUF",false],["InfPercurso","http://www.portalfiscal.inf.br/cte infPercurso,omitempty","TCTeOSInfCTeIdeInfPercurso",true],["DhCont","http://www.portalfiscal.inf.br/cte dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/cte xJust,omitempty","string",false],["GCompraGov","http://www.portalfiscal.inf.br/cte gCompraGov,omitempty","TCompraGovReduzido",false],["TpPagAnt","http://www.portalfiscal.inf.br/cte tpPagAnt,omitempty","TPagAnt",false],["GPagAntecipado","http://www.portalfiscal.inf.br/cte gPagAntecipado,omitempty","TCTeOSInfCTeIdeGPagAntecipado",false],["GMultaJuros","http://www.portalfiscal.inf.br/cte gMultaJuros,omitempty","TCTeOSInfCTeIdeGMultaJuros",false]],"TCTeOSInfCTeIdeGMultaJuros":[["ChCTeRef","http://www.portalfiscal.inf.br/cte chCTeRef","TChDFe",false]],"TCTeOSInfCTeIdeGPagAntecipado":[["ChDFePagAnt","http://www.portalfiscal.inf.br/cte chDFePagAnt,omitempty","TChDFe",true]],"TCTeOSInfCTeIdeInfPercurso":[["UFPer","http://www.portalfiscal.inf.br/cte UFPer","TUF",false]],"TCTeOSInfCTeImp":[["ICMS","http://www.portalfiscal.inf.br/cte ICMS","TImpOS",false],["VTotTrib","http://www.portalfiscal.inf.br/cte vTotTrib,omitempty","TDec1302",false],["InfAdFisco","http://www.portalfiscal.inf.br/cte infAdFisco,omitempty","string",false],["ICMSUFFim","http://www.portalfiscal.inf.br/cte ICMSUFFim,omitempty","TCTeOSInfCTeImpICMSUFFim",false],["InfTribFed","http://www.portalfiscal.inf.br/cte infTribFed,omitempty","TCTeOSInfCTeImpInfTribFed",false],["IBSCBS","http://www.portalfiscal.inf.br/cte IBSCBS,omitempty","TTribCTe",false],["VTotDFe","http://www.portalfiscal.inf.br/cte vTotDFe,omitempty","TDec1302",false]],"TCTeOSInfCTeImpICMSUFFim":[["VBCUFFim","http://www.portalfiscal.inf.br/cte vBCUFFim","TDec1302",false],["PFCPUFFim","http://www.portalfiscal.inf.br/cte pFCPUFFim","TDec0302",false],["PICMSUFFim","http://www.portalfiscal.inf.br/cte pICMSUFFim","TDec0302",false],["PICMSInter","http://www.portalfiscal.inf.br/cte pICMSInter","TDec0302",false],["VFCPUFFim","http://www.portalfiscal.inf.br/cte vFCPUFFim","TDec1302",false],["VICMSUFFim","http://www.portalfiscal.inf.br/cte vICMSUFFim","TDec1302",false],["VICMSUFIni","http://www.portalfiscal.inf.br/cte vICMSUFIni","TDec1302",false]],"TCTeOSInfCTeImpInfTribFed":[["VPIS","http://www.portalfiscal.inf.br/cte vPIS,omitempty","TDec1302",false],["VCOFINS","http://www.portalfiscal.inf.br/cte vCOFINS,omitempty","TDec1302",false],["VIR","http://www.portalfiscal.inf.br/cte vIR,omitempty","TDec1302",false],["VINSS","http://www.portalfiscal.inf.br/cte vINSS,omitempty","TDec1302",false],["VCSLL","http://www.portalfiscal.inf.br/cte vCSLL,omitempty","TDec1302",false]],"TCTeOSInfCTeInfCTeComp":[["ChCTe","http://www.portalfiscal.inf.br/cte chCTe","TChDFe",false]],"TCTeOSInfCTeInfCTeNorm":[["InfServico","http://www.portalfiscal.inf.br/cte infServico","TCTeOSInfCTeInfCTeNormInfServico",false],["InfDocRef","http://www.portalfiscal.inf.br/cte infDocRef,omitempty","TCTeOSInfCTeInfCTeNormInfDocRef",true],["Seg","http://www.portalfiscal.inf.br/cte seg,omitempty","TCTeOSInfCTeInfCTeNormSeg",true],["InfModal","http://www.portalfiscal.inf.br/cte infModal,omitempty","TCTeOSInfCTeInfCTeNormInfModal",false],["InfCTeSub","http://www.portalfiscal.inf.br/cte infCteSub,omitempty","TCTeOSInfCTeInfCTeNormInfCTeSub",false],["RefCTeCanc","http://www.portalfiscal.inf.br/cte refCTeCanc,omitempty","string",false],["Cobr","http://www.portalfiscal.inf.br/cte cobr,omitempty","TCTeOSInfCTeInfCTeNormCobr",false],["InfGTVe","http://www.portalfiscal.inf.br/cte infGTVe,omitempty","TCTeOSInfCTeInfCTeNormInfGTVe",true]],"TCTeOSInfCTeInfCTeNormCobr":[["Fat","http://www.portalfiscal.inf.br/cte fat,omitempty","TCTeOSInfCTeInfCTeNormCobrFat",false],["Dup","http://www.portalfiscal.inf.br/cte dup,omitempty","TCTeOSInfCTeInfCTeNormCobrDup",true]],"TCTeOSInfCTeInfCTeNormCobrDup":[["NDup","http://www.portalfiscal.inf.br/cte nDup,omitempty","string",false],["DVenc","http://www.portalfiscal.inf.br/cte dVenc,omitempty","TData",false],["VDup","http://www.portalfiscal.inf.br/cte vDup,omitempty","TDec1302Opc",false]],"TCTeOSInfCTeInfCTeNormCobrFat":[["NFat","http://www.portalfiscal.inf.br/cte nFat,omitempty","string",false],["VOrig","http://www.portalfiscal.inf.br/cte vOrig,omitempty","TDec1302Opc",false],["VDesc","http://www.portalfiscal.inf.br/cte vDesc,omitempty","TDec1302Opc",false],["VLiq","http://www.portalfiscal.inf.br/cte vLiq,omitempty","TDec1302Opc",false]],"TCTeOSInfCTeInfCTeNormInfCTeSub":[["ChCTe","http://www.portalfiscal.inf.br/cte chCte","TChDFe",false]],"TCTeOSInfCTeInfCTeNormInfDocRef":[["NDoc","http://www.portalfiscal.inf.br/cte nDoc,omitempty","string",false],["Serie","http://www.portalfiscal.inf.br/cte serie,omitempty","string",false],["Subserie","http://www.portalfiscal.inf.br/cte subserie,omitempty","string",false],["DEmi","http://www.portalfiscal.inf.br/cte dEmi,omitempty","TData",false],["VDoc","http://www.portalfiscal.inf.br/cte vDoc,omitempty","TDec1302",false],["ChBPe","http://www.portalfiscal.inf.br/cte chBPe,omitempty","string",false]],"TCTeOSInfCTeInfCTeNormInfGTVe":[["ChCTe","http://www.portalfiscal.inf.br/cte chCTe","TChDFe",false],["Comp","http://www.portalfiscal.inf.br/cte Comp,omitempty","TCTeOSInfCTeInfCTeNormInfGTVeComp",true]],"TCTeOSInfCTeInfCTeNormInfGTVeComp":[["TpComp","http://www.portalfiscal.inf.br/cte tpComp","string",false],["VComp","http://www.portalfiscal.inf.br/cte vComp","TDec1302",false],["XComp","http://www.portalfiscal.inf.br/cte xComp,omitempty","string",false]],"TCTeOSInfCTeInfCTeNormInfModal":[["VersaoModal","versaoModal,attr","string",false],["Any",",any","RawElement",true]],"TCTeOSInfCTeInfCTeNormInfServico":[["XDescServ","http://www.portalfiscal.inf.br/cte xDescServ","string",false],["InfQ","http://www.portalfiscal.inf.br/cte infQ,omitempty","TCTeOSInfCTeInfCTeNormInfServicoInfQ",false]],"TCTeOSInfCTeInfCTeNormInfServicoInfQ":[["QCarga","http://www.portalfiscal.inf.br/cte qCarga","TDec1104",false]],"TCTeOSInfCTeInfCTeNormSeg":[["RespSeg","http://www.portalfiscal.inf.br/cte respSeg","string",false],["XSeg","http://www.portalfiscal.inf.br/cte xSeg,omitempty","string",false],["NApol","http://www.portalfiscal.inf.br/cte nApol,omitempty","string",false]],"TCTeOSInfCTePgtoVinc":[["Pgto","http://www.portalfiscal.inf.br/cte pgto,omitempty","TPagamentoRTC",true]],"TCTeOSInfCTeSupl":[["QRCodCTe","http://www.portalfiscal.inf.br/cte qrCodCTe","string",false]],"TCTeOSInfCTeToma":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XFant","http://www.portalfiscal.inf.br/cte xFant,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["EnderToma","http://www.portalfiscal.inf.br/cte enderToma","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","string",false]],"TCTeOSInfCTeVPrest":[["VTPrest","http://www.portalfiscal.inf.br/cte vTPrest","TDec1302",false],["VTPrestLiq","http://www.portalfiscal.inf.br/cte vTPrestLiq,omitempty","TDec1302",false],["VRec","http://www.portalfiscal.inf.br/cte vRec","TDec1302",false],["Comp","http://www.portalfiscal.inf.br/cte Comp,omitempty","TCTeOSInfCTeVPrestComp",true]],"TCTeOSInfCTeVPrestComp":[["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["VComp","http://www.portalfiscal.inf.br/cte vComp","TDec1302",false]],"TCTeSimp":[["InfCTe","http://www.portalfiscal.inf.br/cte infCte","TCTeSimpInfCTe",false],["InfCTeSupl","http://www.portalfiscal.inf.br/cte infCTeSupl,omitempty","TCTeSimpInfCTeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TCTeSimpInfCTe":[["Versao","versao,attr","string",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/cte ide","TCTeSimpInfCTeIde",false],["Compl","http://www.portalfiscal.inf.br/cte compl,omitempty","TCTeSimpInfCTeCompl",false],["Emit","http://www.portalfiscal.inf.br/cte emit","TCTeSimpInfCTeEmit",false],["Toma","http://www.portalfiscal.inf.br/cte toma","TCTeSimpInfCTeToma",false],["InfCarga","http://www.portalfiscal.inf.br/cte infCarga","TCTeSimpInfCTeInfCarga",false],["Det","http://www.portalfiscal.inf.br/cte det,omitempty","TCTeSimpInfCTeDet",true],["InfModal","http://www.portalfiscal.inf.br/cte infModal","TCTeSimpInfCTeInfModal",false],["Cobr","http://www.portalfiscal.inf.br/cte cobr,omitempty","TCTeSimpInfCTeCobr",false],["InfCTeSub","http://www.portalfiscal.inf.br/cte infCteSub,omitempty","TCTeSimpInfCTeInfCTeSub",false],["Imp","http://www.portalfiscal.inf.br/cte imp","TCTeSimpInfCTeImp",false],["PgtoVinc","http://www.portalfiscal.inf.br/cte pgtoVinc,omitempty","TCTeSimpInfCTePgtoVinc",false],["Total","http://www.portalfiscal.inf.br/cte total","TCTeSimpInfCTeTotal",false],["AutXML","http://www.portalfiscal.inf.br/cte autXML,omitempty","TCTeSimpInfCTeAutXML",true],["InfRespTec","http://www.portalfiscal.inf.br/cte infRespTec,omitempty","TRespTec",false],["InfSolicNFF","http://www.portalfiscal.inf.br/cte infSolicNFF,omitempty","TCTeSimpInfCTeInfSolicNFF",false],["InfPAA","http://www.portalfiscal.inf.br/cte infPAA,omitempty","TCTeSimpInfCTeInfPAA",false]],"TCTeSimpInfCTeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false]],"TCTeSimpInfCTeCobr":[["Fat","http://www.portalfiscal.inf.br/cte fat,omitempty","TCTeSimpInfCTeCobrFat",false],["Dup","http://www.portalfiscal.inf.br/cte dup,omitempty","TCTeSimpInfCTeCobrDup",true]],"TCTeSimpInfCTeCobrDup":[["NDup","http://www.portalfiscal.inf.br/cte nDup,omitempty","string",false],["DVenc","http://www.portalfiscal.inf.br/cte dVenc,omitempty","TData",false],["VDup","http://www.portalfiscal.inf.br/cte vDup,omitempty","TDec1302Opc",false]],"TCTeSimpInfCTeCobrFat":[["NFat","http://www.portalfiscal.inf.br/cte nFat,omitempty","string",false],["VOrig","http://www.portalfiscal.inf.br/cte vOrig,omitempty","TDec1302Opc",false],["VDesc","http://www.portalfiscal.inf.br/cte vDesc,omitempty","TDec1302Opc",false],["VLiq","http://www.portalfiscal.inf.br/cte vLiq,omitempty","TDec1302Opc",false]],"TCTeSimpInfCTeCompl":[["XCaracAd","http://www.portalfiscal.inf.br/cte xCaracAd,omitempty","string",false],["XCaracSer","http://www.portalfiscal.inf.br/cte xCaracSer,omitempty","string",false],["Fluxo","http://www.portalfiscal.inf.br/cte fluxo,omitempty","TCTeSimpInfCTeComplFluxo",false],["XObs","http://www.portalfiscal.inf.br/cte xObs,omitempty","string",false],["ObsCont","http://www.portalfiscal.inf.br/cte ObsCont,omitempty","TCTeSimpInfCTeComplObsCont",true],["ObsFisco","http://www.portalfiscal.inf.br/cte ObsFisco,omitempty","TCTeSimpInfCTeComplObsFisco",true]],"TCTeSimpInfCTeComplFluxo":[["XOrig","http://www.portalfiscal.inf.br/cte xOrig,omitempty","string",false],["Pass","http://www.portalfiscal.inf.br/cte pass,omitempty","TCTeSimpInfCTeComplFluxoPass",true],["XDest","http://www.portalfiscal.inf.br/cte xDest,omitempty","string",false],["XRota","http://www.portalfiscal.inf.br/cte xRota,omitempty","string",false]],"TCTeSimpInfCTeComplFluxoPass":[["XPass","http://www.portalfiscal.inf.br/cte xPass,omitempty","string",false]],"TCTeSimpInfCTeComplObsCont":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/cte xTexto","string",false]],"TCTeSimpInfCTeComplObsFisco":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/cte xTexto","string",false]],"TCTeSimpInfCTeDet":[["NItem","nItem,attr","string",false],["CMunIni","http://www.portalfiscal.inf.br/cte cMunIni","TCodMunIBGE",false],["XMunIni","http://www.portalfiscal.inf.br/cte xMunIni","string",false],["CMunFim","http://www.portalfiscal.inf.br/cte cMunFim","TCodMunIBGE",false],["XMunFim","http://www.portalfiscal.inf.br/cte xMunFim","string",false],["VPrest","http://www.portalfiscal.inf.br/cte vPrest","TDec1302",false],["VPrestLiq","http://www.portalfiscal.inf.br/cte vPrestLiq,omitempty","TDec1302",false],["VRec","http://www.portalfiscal.inf.br/cte vRec","TDec1302",false],["Comp","http://www.portalfiscal.inf.br/cte Comp,omitempty","TCTeSimpInfCTeDetComp",true],["IBSCBS","http://www.portalfiscal.inf.br/cte IBSCBS,omitempty","TTribCTe",false],["InfNFe","http://www.portalfiscal.inf.br/cte infNFe,omitempty","TCTeSimpInfCTeDetInfNFe",true],["InfDocAnt","http://www.portalfiscal.inf.br/cte infDocAnt,omitempty","TCTeSimpInfCTeDetInfDocAnt",true]],"TCTeSimpInfCTeDetComp":[["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["VComp","http://www.portalfiscal.inf.br/cte vComp","TDec1302",false]],"TCTeSimpInfCTeDetInfDocAnt":[["ChCTe","http://www.portalfiscal.inf.br/cte chCTe","TChDFe",false],["TpPrest","http://www.portalfiscal.inf.br/cte tpPrest","string",false],["InfNFeTranspParcial","http://www.portalfiscal.inf.br/cte infNFeTranspParcial,omitempty","TCTeSimpInfCTeDetInfDocAntInfNFeTranspParcial",true]],"TCTeSimpInfCTeDetInfDocAntInfNFeTranspParcial":[["ChNFe","http://www.portalfiscal.inf.br/cte chNFe","TChDFe",false]],"TCTeSimpInfCTeDetInfNFe":[["ChNFe","http://www.portalfiscal.inf.br/cte chNFe","string",false],["PIN","http://www.portalfiscal.inf.br/cte PIN,omitempty","string",false],["DPrev","http://www.portalfiscal.inf.br/cte dPrev,omitempty","TData",false],["InfUnidCarga","http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty","TUnidCarga",true],["InfUnidTransp","http://www.portalfiscal.inf.br/cte infUnidTransp,omitempty","TUnidadeTransp",true]],"TCTeSimpInfCTeEmit":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["IEST","http://www.portalfiscal.inf.br/cte IEST,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XFant","http://www.portalfiscal.inf.br/cte xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/cte enderEmit","TEndeEmi",false],["CRT","http://www.portalfiscal.inf.br/cte CRT","TCRT",false],["ISUFEmit","http://www.portalfiscal.inf.br/cte ISUFEmit,omitempty","string",false],["TpRegimeIBSCBS","http://www.portalfiscal.inf.br/cte tpRegimeIBSCBS,omitempty","TRegimeIBSCBS",false]],"TCTeSimpInfCTeIde":[["CUF","http://www.portalfiscal.inf.br/cte cUF","TCodUFIBGE",false],["CCT","http://www.portalfiscal.inf.br/cte cCT","string",false],["CFOP","http://www.portalfiscal.inf.br/cte CFOP","TCFOP",false],["NatOp","http://www.portalfiscal.inf.br/cte natOp","string",false],["Mod","http://www.portalfiscal.inf.br/cte mod","TModCT",false],["Serie","http://www.portalfiscal.inf.br/cte serie","string",false],["NCT","http://www.portalfiscal.inf.br/cte nCT","TNF",false],["DhEmi","http://www.portalfiscal.inf.br/cte dhEmi","string",false],["TpImp","http://www.portalfiscal.inf.br/cte tpImp","string",false],["TpEmis","http://www.portalfiscal.inf.br/cte tpEmis","string",false],["CDV","http://www.portalfiscal.inf.br/cte cDV","string",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["TpCTe","http://www.portalfiscal.inf.br/cte tpCTe","TFinCTeSimp",false],["ProcEmi","http://www.portalfiscal.inf.br/cte procEmi","TProcEmiCTe",false],["VerProc","http://www.portalfiscal.inf.br/cte verProc","string",false],["CMunEnv","http://www.portalfiscal.inf.br/cte cMunEnv","TCodMunIBGE",false],["XMunEnv","http://www.portalfiscal.inf.br/cte xMunEnv","string",false],["UFEnv","http://www.portalfiscal.inf.br/cte UFEnv","TUF",false],["Modal","http://www.portalfiscal.inf.br/cte modal","TModTranspSimp",false],["TpServ","http://www.portalfiscal.inf.br/cte tpServ","string",false],["UFIni","http://www.portalfiscal.inf.br/cte UFIni","TUF",false],["UFFim","http://www.portalfiscal.inf.br/cte UFFim","TUF",false],["Retira","http://www.portalfiscal.inf.br/cte retira","string",false],["XDetRetira","http://www.portalfiscal.inf.br/cte xDetRetira,omitempty","string",false],["DhCont","http://www.portalfiscal.inf.br/cte dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/cte xJust,omitempty","string",false],["GCompraGov","http://www.portalfiscal.inf.br/cte gCompraGov,omitempty","TCompraGovReduzido",false],["TpPagAnt","http://www.portalfiscal.inf.br/cte tpPagAnt,omitempty","TPagAnt",false],["GPagAntecipado","http://www.portalfiscal.inf.br/cte gPagAntecipado,omitempty","TCTeSimpInfCTeIdeGPagAntecipado",false],["GMultaJuros","http://www.portalfiscal.inf.br/cte gMultaJuros,omitempty","TCTeSimpInfCTeIdeGMultaJuros",false]],"TCTeSimpInfCTeIdeGMultaJuros":[["ChCTeRef","http://www.portalfiscal.inf.br/cte chCTeRef","TChDFe",false]],"TCTeSimpInfCTeIdeGPagAntecipado":[["ChDFePagAnt","http://www.portalfiscal.inf.br/cte chDFePagAnt,omitempty","TChDFe",true]],"TCTeSimpInfCTeImp":[["ICMS","http://www.portalfiscal.inf.br/cte ICMS","TImp",false],["VTotTrib","http://www.portalfiscal.inf.br/cte vTotTrib,omitempty","TDec1302",false],["InfAdFisco","http://www.portalfiscal.inf.br/cte infAdFisco,omitempty","string",false],["ICMSUFFim","http://www.portalfiscal.inf.br/cte ICMSUFFim,omitempty","TCTeSimpInfCTeImpICMSUFFim",false]],"TCTeSimpInfCTeImpICMSUFFim":[["VBCUFFim","http://www.portalfiscal.inf.br/cte vBCUFFim","TDec1302",false],["PFCPUFFim","http://www.portalfiscal.inf.br/cte pFCPUFFim","TDec0302",false],["PICMSUFFim","http://www.portalfiscal.inf.br/cte pICMSUFFim","TDec0302",false],["PICMSInter","http://www.portalfiscal.inf.br/cte pICMSInter","TDec0302",false],["VFCPUFFim","http://www.portalfiscal.inf.br/cte vFCPUFFim","TDec1302",false],["VICMSUFFim","http://www.portalfiscal.inf.br/cte vICMSUFFim","TDec1302",false],["VICMSUFIni","http://www.portalfiscal.inf.br/cte vICMSUFIni","TDec1302",false]],"TCTeSimpInfCTeInfCTeSub":[["ChCTe","http://www.portalfiscal.inf.br/cte chCte","TChDFe",false],["IndAlteraToma","http://www.portalfiscal.inf.br/cte indAlteraToma,omitempty","string",false]],"TCTeSimpInfCTeInfCarga":[["VCarga","http://www.portalfiscal.inf.br/cte vCarga","TDec1302",false],["ProPred","http://www.portalfiscal.inf.br/cte proPred","string",false],["XOutCat","http://www.portalfiscal.inf.br/cte xOutCat,omitempty","string",false],["InfQ","http://www.portalfiscal.inf.br/cte infQ,omitempty","TCTeSimpInfCTeInfCargaInfQ",true],["VCargaAverb","http://www.portalfiscal.inf.br/cte vCargaAverb,omitempty","TDec1302Opc",false]],"TCTeSimpInfCTeInfCargaInfQ":[["CUnid","http://www.portalfiscal.inf.br/cte cUnid","string",false],["TpMed","http://www.portalfiscal.inf.br/cte tpMed","string",false],["QCarga","http://www.portalfiscal.inf.br/cte qCarga","TDec1104",false]],"TCTeSimpInfCTeInfModal":[["VersaoModal","versaoModal,attr","string",false],["Any",",any","RawElement",true]],"TCTeSimpInfCTeInfPAA":[["CNPJPAA","http://www.portalfiscal.inf.br/cte CNPJPAA","TCNPJ",false],["PAASignature","http://www.portalfiscal.inf.br/cte PAASignature","TCTeSimpInfCTeInfPAAPAASignature",false]],"TCTeSimpInfCTeInfPAAPAASignature":[["SignatureValue","http://www.portalfiscal.inf.br/cte SignatureValue","Base64Binary",false],["RSAKeyValue","http://www.portalfiscal.inf.br/cte RSAKeyValue","TRSAKeyValueType",false]],"TCTeSimpInfCTeInfSolicNFF":[["XSolic","http://www.portalfiscal.inf.br/cte xSolic","string",false]],"TCTeSimpInfCTePgtoVinc":[["Pgto","http://www.portalfiscal.inf.br/cte pgto,omitempty","TPagamentoRTC",true]],"TCTeSimpInfCTeSupl":[["QRCodCTe","http://www.portalfiscal.inf.br/cte qrCodCTe","string",false]],"TCTeSimpInfCTeToma":[["Toma","http://www.portalfiscal.inf.br/cte toma","string",false],["IndIEToma","http://www.portalfiscal.inf.br/cte indIEToma","string",false],["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["ISUF","http://www.portalfiscal.inf.br/cte ISUF,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["EnderToma","http://www.portalfiscal.inf.br/cte enderToma","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","TEmail",false]],"TCTeSimpInfCTeTotal":[["VTPrest","http://www.portalfiscal.inf.br/cte vTPrest","TDec1302",false],["VTPrestLiq","http://www.portalfiscal.inf.br/cte vTPrestLiq,omitempty","TDec1302",false],["VTRec","http://www.portalfiscal.inf.br/cte vTRec","TDec1302",false],["IBSCBSTot","http://www.portalfiscal.inf.br/cte IBSCBSTot,omitempty","TIBSCBSTot",false],["VTotDFe","http://www.portalfiscal.inf.br/cte vTotDFe,omitempty","TDec1302",false]],"TCompraGov":[["TpEnteGov","http://www.portalfiscal.inf.br/cte tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/cte pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/cte tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/cte refDFeAnt,omitempty","TChDFeRTC",true]],"TCompraGovReduzido":[["TpEnteGov","http://www.portalfiscal.inf.br/cte tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/cte pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/cte tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/cte refDFeAnt,omitempty","TChDFeRTC",true]],"TCredPres":[["PCredPres","http://www.portalfiscal.inf.br/cte pCredPres","TDec030204RTC",false],["VCredPres","http://www.portalfiscal.inf.br/cte vCredPres,omitempty","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/cte vCredPresCondSus,omitempty","TDec1302RTC",false]],"TCredPresIBSZFM":[["CompetApur","http://www.portalfiscal.inf.br/cte competApur","TCompetApur",false],["TpCredPresIBSZFM","http://www.portalfiscal.inf.br/cte tpCredPresIBSZFM","TTpCredPresIBSZFM",false],["VCredPresIBSZFM","http://www.portalfiscal.inf.br/cte vCredPresIBSZFM","TDec1302RTC",false]],"TCredPresOper":[["VBCCredPres","http://www.portalfiscal.inf.br/cte vBCCredPres","TDec1302RTC",false],["CCredPres","http://www.portalfiscal.inf.br/cte cCredPres","TcCredPres",false],["GIBSCredPres","http://www.portalfiscal.inf.br/cte gIBSCredPres,omitempty","TCredPres",false],["GCBSCredPres","http://www.portalfiscal.inf.br/cte gCBSCredPres,omitempty","TCredPres",false]],"TDevTrib":[["PDevTrib","http://www.portalfiscal.inf.br/cte pDevTrib,omitempty","TDec030204RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/cte vDevTrib","TDec1302RTC",false]],"TDif":[["PDif","http://www.portalfiscal.inf.br/cte pDif","TDec030204RTC",false],["VDif","http://www.portalfiscal.inf.br/cte vDif","TDec1302RTC",false]],"TEndOrg":[["XLgr","http://www.portalfiscal.inf.br/cte xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/cte nro","string",false],["XCpl","http://www.portalfiscal.inf.br/cte xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/cte xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/cte cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/cte xMun","string",false],["CEP","http://www.portalfiscal.inf.br/cte CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/cte UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/cte cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/cte xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false]],"TEndReEnt":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XLgr","http://www.portalfiscal.inf.br/cte xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/cte nro","string",false],["XCpl","http://www.portalfiscal.inf.br/cte xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/cte xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/cte cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/cte xMun","string",false],["UF","http://www.portalfiscal.inf.br/cte UF","TUF",false]],"TEndeEmi":[["XLgr","http://www.portalfiscal.inf.br/cte xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/cte nro","string",false],["XCpl","http://www.portalfiscal.inf.br/cte xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/cte xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/cte cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/cte xMun","string",false],["CEP","http://www.portalfiscal.inf.br/cte CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/cte UF","TUFSemEX",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/cte xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/cte nro","string",false],["XCpl","http://www.portalfiscal.inf.br/cte xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/cte xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/cte cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/cte xMun","string",false],["CEP","http://www.portalfiscal.inf.br/cte CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/cte UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/cte cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/cte xPais,omitempty","string",false]],"TEndernac":[["XLgr","http://www.portalfiscal.inf.br/cte xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/cte nro","string",false],["XCpl","http://www.portalfiscal.inf.br/cte xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/cte xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/cte cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/cte xMun","string",false],["CEP","http://www.portalfiscal.inf.br/cte CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/cte UF","TUF",false]],"TEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/cte vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/cte vCBSEstCred","TDec1302RTC",false]],"TGTVe":[["Versao","versao,attr","string",false],["InfCTe","http://www.portalfiscal.inf.br/cte infCte","TGTVeInfCTe",false],["InfCTeSupl","http://www.portalfiscal.inf.br/cte infCTeSupl,omitempty","TGTVeInfCTeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TGTVeInfCTe":[["Versao","versao,attr","string",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/cte ide","TGTVeInfCTeIde",false],["Compl","http://www.portalfiscal.inf.br/cte compl,omitempty","TGTVeInfCTeCompl",false],["Emit","http://www.portalfiscal.inf.br/cte emit","TGTVeInfCTeEmit",false],["Rem","http://www.portalfiscal.inf.br/cte rem","TGTVeInfCTeRem",false],["Dest","http://www.portalfiscal.inf.br/cte dest","TGTVeInfCTeDest",false],["Origem","http://www.portalfiscal.inf.br/cte origem,omitempty","TEndeEmi",false],["Destino","http://www.portalfiscal.inf.br/cte destino,omitempty","TEndeEmi",false],["DetGTV","http://www.portalfiscal.inf.br/cte detGTV","TGTVeInfCTeDetGTV",false],["AutXML","http://www.portalfiscal.inf.br/cte autXML,omitempty","TGTVeInfCTeAutXML",true],["InfRespTec","http://www.portalfiscal.inf.br/cte infRespTec,omitempty","TRespTec",false]],"TGTVeInfCTeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false]],"TGTVeInfCTeCompl":[["XCaracAd","http://www.portalfiscal.inf.br/cte xCaracAd,omitempty","string",false],["XCaracSer","http://www.portalfiscal.inf.br/cte xCaracSer,omitempty","string",false],["XEmi","http://www.portalfiscal.inf.br/cte xEmi,omitempty","string",false],["XObs","http://www.portalfiscal.inf.br/cte xObs,omitempty","string",false],["ObsCont","http://www.portalfiscal.inf.br/cte ObsCont,omitempty","TGTVeInfCTeComplObsCont",true],["ObsFisco","http://www.portalfiscal.inf.br/cte ObsFisco,omitempty","TGTVeInfCTeComplObsFisco",true]],"TGTVeInfCTeComplObsCont":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/cte xTexto","string",false]],"TGTVeInfCTeComplObsFisco":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/cte xTexto","string",false]],"TGTVeInfCTeDest":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["ISUF","http://www.portalfiscal.inf.br/cte ISUF,omitempty","string",false],["EnderDest","http://www.portalfiscal.inf.br/cte enderDest","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","TEmail",false]],"TGTVeInfCTeDetGTV":[["InfEspecie","http://www.portalfiscal.inf.br/cte infEspecie,omitempty","TGTVeInfCTeDetGTVInfEspecie",true],["QCarga","http://www.portalfiscal.inf.br/cte qCarga","TDec1104",false],["InfVeiculo","http://www.portalfiscal.inf.br/cte infVeiculo,omitempty","TGTVeInfCTeDetGTVInfVeiculo",true]],"TGTVeInfCTeDetGTVInfEspecie":[["TpEspecie","http://www.portalfiscal.inf.br/cte tpEspecie","string",false],["VEspecie","http://www.portalfiscal.inf.br/cte vEspecie","TDec1302",false],["TpNumerario","http://www.portalfiscal.inf.br/cte tpNumerario","string",false],["XMoedaEstr","http://www.portalfiscal.inf.br/cte xMoedaEstr,omitempty","string",false]],"TGTVeInfCTeDetGTVInfVeiculo":[["Placa","http://www.portalfiscal.inf.br/cte placa","TPlaca",false],["UF","http://www.portalfiscal.inf.br/cte UF,omitempty","TUF",false],["RNTRC","http://www.portalfiscal.inf.br/cte RNTRC,omitempty","string",false]],"TGTVeInfCTeEmit":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ","TCNPJ",false],["IE","http://www.portalfiscal.inf.br/cte IE","string",false],["IEST","http://www.portalfiscal.inf.br/cte IEST,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XFant","http://www.portalfiscal.inf.br/cte xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/cte enderEmit","TEndeEmi",false],["ISUFEmit","http://www.portalfiscal.inf.br/cte ISUFEmit,omitempty","string",false]],"TGTVeInfCTeIde":[["CUF","http://www.portalfiscal.inf.br/cte cUF","TCodUFIBGE",false],["CCT","http://www.portalfiscal.inf.br/cte cCT","string",false],["CFOP","http://www.portalfiscal.inf.br/cte CFOP","TCFOP",false],["NatOp","http://www.portalfiscal.inf.br/cte natOp","string",false],["Mod","http://www.portalfiscal.inf.br/cte mod","TModGTVe",false],["Serie","http://www.portalfiscal.inf.br/cte serie","string",false],["NCT","http://www.portalfiscal.inf.br/cte nCT","TNF",false],["DhEmi","http://www.portalfiscal.inf.br/cte dhEmi","string",false],["TpImp","http://www.portalfiscal.inf.br/cte tpImp","string",false],["TpEmis","http://www.portalfiscal.inf.br/cte tpEmis","string",false],["CDV","http://www.portalfiscal.inf.br/cte cDV","string",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["TpCTe","http://www.portalfiscal.inf.br/cte tpCTe","string",false],["VerProc","http://www.portalfiscal.inf.br/cte verProc","string",false],["CMunEnv","http://www.portalfiscal.inf.br/cte cMunEnv","TCodMunIBGE",false],["XMunEnv","http://www.portalfiscal.inf.br/cte xMunEnv","string",false],["UFEnv","http://www.portalfiscal.inf.br/cte UFEnv","TUF",false],["Modal","http://www.portalfiscal.inf.br/cte modal","string",false],["TpServ","http://www.portalfiscal.inf.br/cte tpServ","string",false],["IndIEToma","http://www.portalfiscal.inf.br/cte indIEToma","string",false],["DhSaidaOrig","http://www.portalfiscal.inf.br/cte dhSaidaOrig","string",false],["DhChegadaDest","http://www.portalfiscal.inf.br/cte dhChegadaDest","string",false],["Toma","http://www.portalfiscal.inf.br/cte toma,omitempty","TGTVeInfCTeIdeToma",false],["TomaTerceiro","http://www.portalfiscal.inf.br/cte tomaTerceiro,omitempty","TGTVeInfCTeIdeTomaTerceiro",false],["DhCont","http://www.portalfiscal.inf.br/cte dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/cte xJust,omitempty","string",false]],"TGTVeInfCTeIdeToma":[["Toma","http://www.portalfiscal.inf.br/cte toma","string",false]],"TGTVeInfCTeIdeTomaTerceiro":[["Toma","http://www.portalfiscal.inf.br/cte toma","string",false],["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XFant","http://www.portalfiscal.inf.br/cte xFant,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["EnderToma","http://www.portalfiscal.inf.br/cte enderToma","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","TEmail",false]],"TGTVeInfCTeRem":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/cte CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/cte IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/cte xNome","string",false],["XFant","http://www.portalfiscal.inf.br/cte xFant,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/cte fone,omitempty","TFone",false],["EnderReme","http://www.portalfiscal.inf.br/cte enderReme","TEndereco",false],["Email","http://www.portalfiscal.inf.br/cte email,omitempty","string",false]],"TGTVeInfCTeSupl":[["QRCodCTe","http://www.portalfiscal.inf.br/cte qrCodCTe","string",false]],"TIBSCBSMonoTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/cte vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/cte gIBS,omitempty","TIBSCBSMonoTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/cte gCBS,omitempty","TIBSCBSMonoTotGCBS",false],["GMono","http://www.portalfiscal.inf.br/cte gMono,omitempty","TIBSCBSMonoTotGMono",false],["GEstornoCred","http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty","TIBSCBSMonoTotGEstornoCred",false]],"TIBSCBSMonoTotGCBS":[["VDif","http://www.portalfiscal.inf.br/cte vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/cte vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/cte vCBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/cte vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/cte vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/cte vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/cte vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/cte gIBSUF","TIBSCBSMonoTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/cte gIBSMun","TIBSCBSMonoTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/cte vIBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/cte vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/cte vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/cte vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/cte vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/cte vIBSMun","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/cte vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/cte vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/cte vIBSUF","TDec1302RTC",false]],"TIBSCBSMonoTotGMono":[["VIBSMono","http://www.portalfiscal.inf.br/cte vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/cte vCBSMono","TDec1302RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/cte vIBSMonoReten","TDec1302RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/cte vCBSMonoReten","TDec1302RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/cte vIBSMonoRet","TDec1302RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/cte vCBSMonoRet","TDec1302RTC",false]],"TIBSCBSTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/cte vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/cte gIBS","TIBSCBSTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/cte gCBS","TIBSCBSTotGCBS",false],["GTribSN","http://www.portalfiscal.inf.br/cte gTribSN,omitempty","TIBSCBSTotGTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty","TIBSCBSTotGEstornoCred",false]],"TIBSCBSTotGCBS":[["VDif","http://www.portalfiscal.inf.br/cte vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/cte vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/cte vCBS","TDec1302RTC",false]],"TIBSCBSTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/cte vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/cte vCBSEstCred","TDec1302RTC",false]],"TIBSCBSTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/cte gIBSUF","TIBSCBSTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/cte gIBSMun","TIBSCBSTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/cte vIBS","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/cte vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/cte vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/cte vIBSMun","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/cte vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/cte vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/cte vIBSUF","TDec1302RTC",false]],"TIBSCBSTotGTribSN":[["VIBSSN","http://www.portalfiscal.inf.br/cte vIBSSN","TDec1302RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/cte vCBSSN","TDec1302RTC",false]],"TIS":[["CSTIS","http://www.portalfiscal.inf.br/cte CSTIS","TCST",false],["CClassTribIS","http://www.portalfiscal.inf.br/cte cClassTribIS","TcClassTrib",false],["VBCIS","http://www.portalfiscal.inf.br/cte vBCIS,omitempty","TDec1302RTC",false],["PIS","http://www.portalfiscal.inf.br/cte pIS,omitempty","TDec030204RTC",false],["AdRemIS","http://www.portalfiscal.inf.br/cte adRemIS,omitempty","TDec030204RTC",false],["UTrib","http://www.portalfiscal.inf.br/cte uTrib,omitempty","string",false],["QTrib","http://www.portalfiscal.inf.br/cte qTrib,omitempty","TDec1104OpRTC",false],["VIS","http://www.portalfiscal.inf.br/cte vIS,omitempty","TDec1302RTC",false]],"TISTot":[["VIS","http://www.portalfiscal.inf.br/cte vIS","TDec1302RTC",false]],"TImp":[["ICMS00","http://www.portalfiscal.inf.br/cte ICMS00,omitempty","TImpICMS00",false],["ICMS20","http://www.portalfiscal.inf.br/cte ICMS20,omitempty","TImpICMS20",false],["ICMS45","http://www.portalfiscal.inf.br/cte ICMS45,omitempty","TImpICMS45",false],["ICMS60","http://www.portalfiscal.inf.br/cte ICMS60,omitempty","TImpICMS60",false],["ICMS90","http://www.portalfiscal.inf.br/cte ICMS90,omitempty","TImpICMS90",false],["ICMSOutraUF","http://www.portalfiscal.inf.br/cte ICMSOutraUF,omitempty","TImpICMSOutraUF",false],["ICMSSN","http://www.portalfiscal.inf.br/cte ICMSSN,omitempty","TImpICMSSN",false],["GICMSPrevistoPagtoAntecip","http://www.portalfiscal.inf.br/cte gICMSPrevistoPagtoAntecip,omitempty","TImpGICMSPrevistoPagtoAntecip",false]],"TImpGICMSPrevistoPagtoAntecip":[["VICMSPrevisto","http://www.portalfiscal.inf.br/cte vICMSPrevisto","TDec1302",false]],"TImpICMS00":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["VBC","http://www.portalfiscal.inf.br/cte vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/cte pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/cte vICMS","TDec1302",false]],"TImpICMS20":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["PRedBC","http://www.portalfiscal.inf.br/cte pRedBC","TDec0302Opc",false],["VBC","http://www.portalfiscal.inf.br/cte vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/cte pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/cte vICMS","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/cte cBenef,omitempty","string",false]],"TImpICMS45":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["VICMSDeson","http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/cte cBenef,omitempty","string",false]],"TImpICMS60":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["VBCSTRet","http://www.portalfiscal.inf.br/cte vBCSTRet","TDec1302",false],["VICMSSTRet","http://www.portalfiscal.inf.br/cte vICMSSTRet","TDec1302",false],["PICMSSTRet","http://www.portalfiscal.inf.br/cte pICMSSTRet","TDec0302",false],["VCred","http://www.portalfiscal.inf.br/cte vCred,omitempty","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/cte cBenef,omitempty","string",false]],"TImpICMS90":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["PRedBC","http://www.portalfiscal.inf.br/cte pRedBC,omitempty","TDec0302Opc",false],["VBC","http://www.portalfiscal.inf.br/cte vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/cte pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/cte vICMS","TDec1302",false],["VCred","http://www.portalfiscal.inf.br/cte vCred,omitempty","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/cte cBenef,omitempty","string",false]],"TImpICMSOutraUF":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["PRedBCOutraUF","http://www.portalfiscal.inf.br/cte pRedBCOutraUF,omitempty","TDec0302Opc",false],["VBCOutraUF","http://www.portalfiscal.inf.br/cte vBCOutraUF","TDec1302",false],["PICMSOutraUF","http://www.portalfiscal.inf.br/cte pICMSOutraUF","TDec0302",false],["VICMSOutraUF","http://www.portalfiscal.inf.br/cte vICMSOutraUF","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/cte cBenef,omitempty","string",false]],"TImpICMSSN":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["IndSN","http://www.portalfiscal.inf.br/cte indSN","string",false]],"TImpOS":[["ICMS00","http://www.portalfiscal.inf.br/cte ICMS00,omitempty","TImpOSICMS00",false],["ICMS20","http://www.portalfiscal.inf.br/cte ICMS20,omitempty","TImpOSICMS20",false],["ICMS45","http://www.portalfiscal.inf.br/cte ICMS45,omitempty","TImpOSICMS45",false],["ICMS90","http://www.portalfiscal.inf.br/cte ICMS90,omitempty","TImpOSICMS90",false],["ICMSOutraUF","http://www.portalfiscal.inf.br/cte ICMSOutraUF,omitempty","TImpOSICMSOutraUF",false],["ICMSSN","http://www.portalfiscal.inf.br/cte ICMSSN,omitempty","TImpOSICMSSN",false],["GICMSPrevistoPagtoAntecip","http://www.portalfiscal.inf.br/cte gICMSPrevistoPagtoAntecip,omitempty","TImpOSGICMSPrevistoPagtoAntecip",false]],"TImpOSGICMSPrevistoPagtoAntecip":[["VICMSPrevisto","http://www.portalfiscal.inf.br/cte vICMSPrevisto","TDec1302",false]],"TImpOSICMS00":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["VBC","http://www.portalfiscal.inf.br/cte vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/cte pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/cte vICMS","TDec1302",false]],"TImpOSICMS20":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["PRedBC","http://www.portalfiscal.inf.br/cte pRedBC","TDec0302Opc",false],["VBC","http://www.portalfiscal.inf.br/cte vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/cte pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/cte vICMS","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/cte cBenef,omitempty","string",false]],"TImpOSICMS45":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["VICMSDeson","http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/cte cBenef,omitempty","string",false]],"TImpOSICMS90":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["PRedBC","http://www.portalfiscal.inf.br/cte pRedBC,omitempty","TDec0302Opc",false],["VBC","http://www.portalfiscal.inf.br/cte vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/cte pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/cte vICMS","TDec1302",false],["VCred","http://www.portalfiscal.inf.br/cte vCred,omitempty","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/cte cBenef,omitempty","string",false]],"TImpOSICMSOutraUF":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["PRedBCOutraUF","http://www.portalfiscal.inf.br/cte pRedBCOutraUF,omitempty","TDec0302Opc",false],["VBCOutraUF","http://www.portalfiscal.inf.br/cte vBCOutraUF","TDec1302",false],["PICMSOutraUF","http://www.portalfiscal.inf.br/cte pICMSOutraUF","TDec0302",false],["VICMSOutraUF","http://www.portalfiscal.inf.br/cte vICMSOutraUF","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/cte cBenef,omitempty","string",false]],"TImpOSICMSSN":[["CST","http://www.portalfiscal.inf.br/cte CST","string",false],["IndSN","http://www.portalfiscal.inf.br/cte indSN","string",false]],"TLocal":[["CMun","http://www.portalfiscal.inf.br/cte cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/cte xMun","string",false],["UF","http://www.portalfiscal.inf.br/cte UF","TUF",false]],"TMonofasia":[["GMonoPadrao","http://www.portalfiscal.inf.br/cte gMonoPadrao,omitempty","TMonofasiaGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/cte gMonoReten,omitempty","TMonofasiaGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/cte gMonoRet,omitempty","TMonofasiaGMonoRet",false],["GMonoDif","http://www.portalfiscal.inf.br/cte gMonoDif,omitempty","TMonofasiaGMonoDif",false],["VTotIBSMonoItem","http://www.portalfiscal.inf.br/cte vTotIBSMonoItem","TDec1302RTC",false],["VTotCBSMonoItem","http://www.portalfiscal.inf.br/cte vTotCBSMonoItem","TDec1302RTC",false]],"TMonofasiaGMonoDif":[["PDifIBS","http://www.portalfiscal.inf.br/cte pDifIBS","TDec030204RTC",false],["VIBSMonoDif","http://www.portalfiscal.inf.br/cte vIBSMonoDif","TDec1302RTC",false],["PDifCBS","http://www.portalfiscal.inf.br/cte pDifCBS","TDec030204RTC",false],["VCBSMonoDif","http://www.portalfiscal.inf.br/cte vCBSMonoDif","TDec1302RTC",false]],"TMonofasiaGMonoPadrao":[["QBCMono","http://www.portalfiscal.inf.br/cte qBCMono","TDec1104RTC",false],["AdRemIBS","http://www.portalfiscal.inf.br/cte adRemIBS","TDec030204RTC",false],["AdRemCBS","http://www.portalfiscal.inf.br/cte adRemCBS","TDec030204RTC",false],["VIBSMono","http://www.portalfiscal.inf.br/cte vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/cte vCBSMono","TDec1302RTC",false]],"TMonofasiaGMonoRet":[["QBCMonoRet","http://www.portalfiscal.inf.br/cte qBCMonoRet","TDec1104RTC",false],["AdRemIBSRet","http://www.portalfiscal.inf.br/cte adRemIBSRet","TDec030204RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/cte vIBSMonoRet","TDec1302RTC",false],["AdRemCBSRet","http://www.portalfiscal.inf.br/cte adRemCBSRet","TDec030204RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/cte vCBSMonoRet","TDec1302RTC",false]],"TMonofasiaGMonoReten":[["QBCMonoReten","http://www.portalfiscal.inf.br/cte qBCMonoReten","TDec1104RTC",false],["AdRemIBSReten","http://www.portalfiscal.inf.br/cte adRemIBSReten","TDec030204RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/cte vIBSMonoReten","TDec1302RTC",false],["AdRemCBSReten","http://www.portalfiscal.inf.br/cte adRemCBSReten","TDec030204RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/cte vCBSMonoReten","TDec1302RTC",false]],"TPagRef":[["RefDFe","http://www.portalfiscal.inf.br/cte refDFe,omitempty","TChDFeRTC",true]],"TPagamentoRTC":[["NPag","nPag,attr","string",false],["IDTransacao","idTransacao,attr","string",false],["TpMeioPgto","http://www.portalfiscal.inf.br/cte tpMeioPgto","string",false],["CNPJReceb","http://www.portalfiscal.inf.br/cte CNPJReceb","TCNPJRTC",false],["CNPJBasePSP","http://www.portalfiscal.inf.br/cte CNPJBasePSP","TCNPJBaseRTC",false]],"TProtCTe":[["Versao","versao,attr","string",false],["InfProt","http://www.portalfiscal.inf.br/cte infProt","TProtCTeInfProt",false],["InfFisco","http://www.portalfiscal.inf.br/cte infFisco,omitempty","TProtCTeInfFisco",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtCTeInfFisco":[["CMsg","http://www.portalfiscal.inf.br/cte cMsg","TStat",false],["XMsg","http://www.portalfiscal.inf.br/cte xMsg","TMotivo",false]],"TProtCTeInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/cte verAplic","TVerAplic",false],["ChCTe","http://www.portalfiscal.inf.br/cte chCTe","TChDFe",false],["DhRecbto","http://www.portalfiscal.inf.br/cte dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/cte nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/cte digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/cte cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/cte xMotivo","TMotivo",false]],"TProtCTeOS":[["Versao","versao,attr","string",false],["InfProt","http://www.portalfiscal.inf.br/cte infProt","TProtCTeOSInfProt",false],["InfFisco","http://www.portalfiscal.inf.br/cte infFisco,omitempty","TProtCTeOSInfFisco",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtCTeOSInfFisco":[["CMsg","http://www.portalfiscal.inf.br/cte cMsg","TStat",false],["XMsg","http://www.portalfiscal.inf.br/cte xMsg","TMotivo",false]],"TProtCTeOSInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/cte verAplic","TVerAplic",false],["ChCTe","http://www.portalfiscal.inf.br/cte chCTe","TChDFe",false],["DhRecbto","http://www.portalfiscal.inf.br/cte dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/cte nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/cte digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/cte cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/cte xMotivo","TMotivo",false]],"TProtGTVe":[["Versao","versao,attr","string",false],["InfProt","http://www.portalfiscal.inf.br/cte infProt","TProtGTVeInfProt",false],["InfFisco","http://www.portalfiscal.inf.br/cte infFisco,omitempty","TProtGTVeInfFisco",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtGTVeInfFisco":[["CMsg","http://www.portalfiscal.inf.br/cte cMsg","TStat",false],["XMsg","http://www.portalfiscal.inf.br/cte xMsg","TMotivo",false]],"TProtGTVeInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/cte verAplic","TVerAplic",false],["ChCTe","http://www.portalfiscal.inf.br/cte chCTe","TChDFe",false],["DhRecbto","http://www.portalfiscal.inf.br/cte dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/cte nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/cte digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/cte cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/cte xMotivo","TMotivo",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/cte Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/cte Exponent","Base64Binary",false]],"TRed":[["PRedAliq","http://www.portalfiscal.inf.br/cte pRedAliq","TDec030204RTC",false],["PAliqEfet","http://www.portalfiscal.inf.br/cte pAliqEfet","TDec030204RTC",false]],"TRespTec":[["CNPJ","http://www.portalfiscal.inf.br/cte CNPJ","TCNPJ",false],["XContato","http://www.portalfiscal.inf.br/cte xContato","string",false],["Email","http://www.portalfiscal.inf.br/cte email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/cte fone","string",false],["IDCSRT","http://www.portalfiscal.inf.br/cte idCSRT,omitempty","string",false],["HashCSRT","http://www.portalfiscal.inf.br/cte hashCSRT,omitempty","string",false]],"TRetCTe":[["Versao","versao,attr","TVerCTe",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/cte cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/cte verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/cte cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/cte xMotivo","TMotivo",false],["ProtCTe","http://www.portalfiscal.inf.br/cte protCTe,omitempty","TProtCTe",false]],"TRetCTeOS":[["Versao","versao,attr","TVerCTe",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/cte cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/cte verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/cte cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/cte xMotivo","TMotivo",false],["ProtCTe","http://www.portalfiscal.inf.br/cte protCTe,omitempty","TProtCTeOS",false]],"TRetCTeSimp":[["Versao","versao,attr","TVerCTe",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/cte cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/cte verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/cte cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/cte xMotivo","TMotivo",false],["ProtCTe","http://www.portalfiscal.inf.br/cte protCTe,omitempty","TProtCTe",false]],"TRetGTVe":[["Versao","versao,attr","TVerCTe",false],["TpAmb","http://www.portalfiscal.inf.br/cte tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/cte cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/cte verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/cte cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/cte xMotivo","TMotivo",false],["ProtCTe","http://www.portalfiscal.inf.br/cte protCTe,omitempty","TProtGTVe",false]],"TTotalSN":[["VRBSNTot","http://www.portalfiscal.inf.br/cte vRBSNTot","TDec1302RTC",false],["VIBSSNTot","http://www.portalfiscal.inf.br/cte vIBSSNTot,omitempty","TDec1302RTC",false],["VIBSSNtotPendSusp","http://www.portalfiscal.inf.br/cte vIBSSNtotPendSusp,omitempty","TDec1302RTC",false],["VCBSSNTot","http://www.portalfiscal.inf.br/cte vCBSSNTot,omitempty","TDec1302RTC",false],["VCBSSNtotPendSusp","http://www.portalfiscal.inf.br/cte vCBSSNtotPendSusp,omitempty","TDec1302RTC",false]],"TTransfCred":[["VIBS","http://www.portalfiscal.inf.br/cte vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/cte vCBS","TDec1302RTC",false]],"TTribBPe":[["CST","http://www.portalfiscal.inf.br/cte CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/cte cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/cte indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/cte gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty","TEstornoCred",false]],"TTribCTe":[["CST","http://www.portalfiscal.inf.br/cte CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/cte cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/cte indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/cte gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty","TEstornoCred",false]],"TTribCompraGov":[["PAliqIBSUF","http://www.portalfiscal.inf.br/cte pAliqIBSUF","TDec030204RTC",false],["VTribIBSUF","http://www.portalfiscal.inf.br/cte vTribIBSUF","TDec1302RTC",false],["PAliqIBSMun","http://www.portalfiscal.inf.br/cte pAliqIBSMun","TDec030204RTC",false],["VTribIBSMun","http://www.portalfiscal.inf.br/cte vTribIBSMun","TDec1302RTC",false],["PAliqCBS","http://www.portalfiscal.inf.br/cte pAliqCBS","TDec030204RTC",false],["VTribCBS","http://www.portalfiscal.inf.br/cte vTribCBS","TDec1302RTC",false]],"TTribItemSN":[["NItem","nItem,attr","string",false],["VRBSNItem","http://www.portalfiscal.inf.br/cte vRBSNItem","TDec1302RTC",false],["TpRBSN","http://www.portalfiscal.inf.br/cte tpRBSN","TRBSN",false],["PIBSSN","http://www.portalfiscal.inf.br/cte pIBSSN,omitempty","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/cte vIBSSN,omitempty","TDec1302RTC",false],["PCBSSN","http://www.portalfiscal.inf.br/cte pCBSSN,omitempty","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/cte vCBSSN,omitempty","TDec1302RTC",false],["VIBSPendSusp","http://www.portalfiscal.inf.br/cte vIBSPendSusp,omitempty","TDec1302RTC",false],["VCBSPendSusp","http://www.portalfiscal.inf.br/cte vCBSPendSusp,omitempty","TDec1302RTC",false]],"TTribNF3e":[["CST","http://www.portalfiscal.inf.br/cte CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/cte cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/cte indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFAg":[["CST","http://www.portalfiscal.inf.br/cte CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/cte cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/cte indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/cte gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFCe":[["CST","http://www.portalfiscal.inf.br/cte CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/cte cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/cte indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/cte gIBSCBSMono,omitempty","TMonofasia",false]],"TTribNFCom":[["CST","http://www.portalfiscal.inf.br/cte CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/cte cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/cte indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/cte gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFGas":[["CST","http://www.portalfiscal.inf.br/cte CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/cte cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/cte indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFe":[["CST","http://www.portalfiscal.inf.br/cte CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/cte cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/cte indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/cte gIBSCBSMono,omitempty","TMonofasia",false],["GTransfCred","http://www.portalfiscal.inf.br/cte gTransfCred,omitempty","TTransfCred",false],["GAjusteCompet","http://www.portalfiscal.inf.br/cte gAjusteCompet,omitempty","TAjusteCompet",false],["GEstornoCred","http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty","TEstornoCred",false],["GCredPresOper","http://www.portalfiscal.inf.br/cte gCredPresOper,omitempty","TCredPresOper",false],["GCredPresIBSZFM","http://www.portalfiscal.inf.br/cte gCredPresIBSZFM,omitempty","TCredPresIBSZFM",false]],"TTribRegular":[["CSTReg","http://www.portalfiscal.inf.br/cte CSTReg","TCST",false],["CClassTribReg","http://www.portalfiscal.inf.br/cte cClassTribReg","TcClassTrib",false],["PAliqEfetRegIBSUF","http://www.portalfiscal.inf.br/cte pAliqEfetRegIBSUF","TDec030204RTC",false],["VTribRegIBSUF","http://www.portalfiscal.inf.br/cte vTribRegIBSUF","TDec1302RTC",false],["PAliqEfetRegIBSMun","http://www.portalfiscal.inf.br/cte pAliqEfetRegIBSMun","TDec030204RTC",false],["VTribRegIBSMun","http://www.portalfiscal.inf.br/cte vTribRegIBSMun","TDec1302RTC",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/cte pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/cte vTribRegCBS","TDec1302RTC",false]],"TTribSN":[["GIBSSN","http://www.portalfiscal.inf.br/cte gIBSSN,omitempty","TTribSNGIBSSN",false],["GCBSSN","http://www.portalfiscal.inf.br/cte gCBSSN,omitempty","TTribSNGCBSSN",false]],"TTribSNGCBSSN":[["PCBSSN","http://www.portalfiscal.inf.br/cte pCBSSN","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/cte vCBSSN","TDec1302RTC",false]],"TTribSNGIBSSN":[["PIBSSN","http://www.portalfiscal.inf.br/cte pIBSSN","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/cte vIBSSN","TDec1302RTC",false]],"TUnidCarga":[["TpUnidCarga","http://www.portalfiscal.inf.br/cte tpUnidCarga","TtipoUnidCarga",false],["IDUnidCarga","http://www.portalfiscal.inf.br/cte idUnidCarga","TContainer",false],["LacUnidCarga","http://www.portalfiscal.inf.br/cte lacUnidCarga,omitempty","TUnidCargaLacUnidCarga",true],["QtdRat","http://www.portalfiscal.inf.br/cte qtdRat,omitempty","TDec03020303",false]],"TUnidCargaLacUnidCarga":[["NLacre","http://www.portalfiscal.inf.br/cte nLacre","string",false]],"TUnidadeTransp":[["TpUnidTransp","http://www.portalfiscal.inf.br/cte tpUnidTransp","TtipoUnidTransp",false],["IDUnidTransp","http://www.portalfiscal.inf.br/cte idUnidTransp","TContainer",false],["LacUnidTransp","http://www.portalfiscal.inf.br/cte lacUnidTransp,omitempty","TUnidadeTranspLacUnidTransp",true],["InfUnidCarga","http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty","TUnidCarga",true],["QtdRat","http://www.portalfiscal.inf.br/cte qtdRat,omitempty","TDec03020303",false]],"TUnidadeTranspLacUnidTransp":[["NLacre","http://www.portalfiscal.inf.br/cte nLacre","string",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
