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
export interface TBPeInfBPeIdeGMultaJuros {
    ChBPeRef: TChDFe;
}
export interface TBPeInfBPeIde {
    CUF: TCodUFIBGE;
    TpAmb: TAmb;
    Mod: TModBPe;
    Serie: string;
    NBP: TNF;
    CBP: string;
    CDV: string;
    Modal: string;
    DhEmi: TDateTimeUTC;
    TpEmis: string;
    VerProc: string;
    TpBPe: string;
    IndPres: TIndPres;
    UFIni: TUFSemEX;
    CMunIni: TCodMunIBGE;
    UFFim: TUF;
    CMunFim: TCodMunIBGE;
    DhCont?: TDateTimeUTC;
    XJust?: string;
    GCompraGov?: TCompraGovReduzido;
    GMultaJuros?: TBPeInfBPeIdeGMultaJuros;
}
export interface TBPeInfBPeEmit {
    CNPJ: TCNPJ;
    IE: string;
    IEST?: string;
    XNome: string;
    XFant?: string;
    IM?: string;
    CNAE?: string;
    CRT: string;
    EnderEmit: TEndeEmi;
    TAR?: string;
    ISUFEmit?: string;
    TpRegimeIBSCBS?: TRegimeIBSCBS;
}
export interface TBPeInfBPeComp {
    XNome: string;
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IDEstrangeiro?: string;
    IE?: string;
    EnderComp: TEndereco;
}
export interface TBPeInfBPeAgencia {
    XNome: string;
    CNPJ: TCNPJOpc;
    EnderAgencia: TEndereco;
}
export interface TBPeInfBPeInfBPeSub {
    ChBPe: TChDFe;
    TpSub: TTipoSubstituicao;
}
export interface TBPeInfBPeInfPassagemInfPassageiro {
    XNome: string;
    CPF?: TCPF;
    TpDoc: TDoc;
    NDoc: string;
    XDoc?: string;
    DNasc?: string;
    Fone?: string;
    Email?: TEmail;
}
export interface TBPeInfBPeInfPassagem {
    CLocOrig: string;
    XLocOrig: string;
    CLocDest: string;
    XLocDest: string;
    DhEmb: TDateTimeUTC;
    DhValidade: TDateTimeUTC;
    InfPassageiro?: TBPeInfBPeInfPassagemInfPassageiro;
}
export interface TBPeInfBPeInfViagemInfTravessia {
    TpVeiculo: string;
    SitVeiculo: string;
}
export interface TBPeInfBPeInfViagem {
    CPercurso: string;
    XPercurso: string;
    TpViagem: string;
    TpServ: string;
    TpAcomodacao: string;
    TpTrecho: string;
    DhViagem: TDateTimeUTC;
    DhConexao?: TDateTimeUTC;
    Prefixo?: string;
    Poltrona?: string;
    Plataforma?: string;
    InfTravessia?: TBPeInfBPeInfViagemInfTravessia;
}
export interface TBPeInfBPeInfValorBPeComp {
    TpComp: string;
    VComp: TDec1302;
}
export interface TBPeInfBPeInfValorBPe {
    VBP: TDec1302;
    VBPLiq?: TDec1302;
    VDesconto: TDec1302;
    VPgto: TDec1302;
    VTroco: TDec1302;
    TpDesconto?: string;
    XDesconto?: string;
    CDesconto?: string;
    Comp: ReadonlyArray<TBPeInfBPeInfValorBPeComp>;
}
export interface TBPeInfBPeImpICMSUFFim {
    VBCUFFim: TDec1302;
    PFCPUFFim: TDec0302;
    PICMSUFFim: TDec0302;
    PICMSInter: TDec0302;
    VFCPUFFim: TDec1302;
    VICMSUFFim: TDec1302;
    VICMSUFIni: TDec1302;
}
export interface TBPeInfBPeImp {
    ICMS: TImp;
    VTotTrib?: TDec1302;
    InfAdFisco?: string;
    ICMSUFFim?: TBPeInfBPeImpICMSUFFim;
    IBSCBS?: TTribBPe;
    VTotDFe?: TDec1302;
}
export interface TBPeInfBPePagCard {
    TpIntegra: string;
    CNPJ?: TCNPJ;
    TBand?: string;
    XBand?: string;
    CAut?: string;
    NsuTrans?: string;
    NsuHost?: string;
    NParcelas?: string;
    InfAdCard?: string;
}
export interface TBPeInfBPePag {
    TPag: string;
    XPag?: string;
    NDocPag?: string;
    VPag: TDec1302;
    Card?: TBPeInfBPePagCard;
}
export interface TBPeInfBPePgtoVinc {
    Pgto: ReadonlyArray<TPagamentoRTC>;
}
export interface TBPeInfBPeAutXML {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
}
export interface TBPeInfBPeInfAdic {
    InfAdFisco?: string;
    InfCpl?: string;
}
export interface TBPeInfBPe {
    Versao: TVerBPe;
    ID: string;
    Ide: TBPeInfBPeIde;
    Emit: TBPeInfBPeEmit;
    Comp?: TBPeInfBPeComp;
    Agencia?: TBPeInfBPeAgencia;
    InfBPeSub?: TBPeInfBPeInfBPeSub;
    InfPassagem: TBPeInfBPeInfPassagem;
    InfViagem: ReadonlyArray<TBPeInfBPeInfViagem>;
    InfValorBPe: TBPeInfBPeInfValorBPe;
    Imp: TBPeInfBPeImp;
    Pag: ReadonlyArray<TBPeInfBPePag>;
    PgtoVinc?: TBPeInfBPePgtoVinc;
    AutXML: ReadonlyArray<TBPeInfBPeAutXML>;
    InfAdic?: TBPeInfBPeInfAdic;
    InfRespTec?: TRespTec;
}
export interface TBPeInfBPeSupl {
    QRCodBPe: string;
    BoardPassBPe?: string;
}
export interface TBPe {
    InfBPe: TBPeInfBPe;
    InfBPeSupl: TBPeInfBPeSupl;
    Signature: SignatureType;
}
export interface TBPeTAInfBPeIdeGMultaJuros {
    ChBPeRef: TChDFe;
}
export interface TBPeTAInfBPeIde {
    CUF: TCodUFIBGE;
    TpAmb: TAmb;
    Mod: TModBPe;
    Serie: string;
    NBP: TNF;
    CBP: string;
    CDV: string;
    Modal: string;
    DhEmi: TDateTimeUTC;
    TpEmis: string;
    VerProc: string;
    TpBPe: string;
    TpCompra: string;
    IndPres: TIndPres;
    UFIni: TUFSemEX;
    CMunIni: TCodMunIBGE;
    UFFim: TUF;
    CMunFim: TCodMunIBGE;
    DhCont?: TDateTimeUTC;
    XJust?: string;
    NroBPIATA?: string;
    GCompraGov?: TCompraGovReduzido;
    GMultaJuros?: TBPeTAInfBPeIdeGMultaJuros;
}
export interface TBPeTAInfBPeEmit {
    CNPJ: TCNPJ;
    IE?: string;
    XNome: string;
    XFant?: string;
    CRT: string;
    EnderEmit: TEndeEmi;
    ISUFEmit?: string;
    TpRegimeIBSCBS?: TRegimeIBSCBS;
}
export interface TBPeTAInfBPeComp {
    XNome: string;
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IDEstrangeiro?: string;
    IE?: string;
    EnderComp?: TEndereco;
}
export interface TBPeTAInfBPeAgencia {
    XNome: string;
    CNPJ: TCNPJOpc;
    EnderAgencia: TEndereco;
}
export interface TBPeTAInfBPeInfBPeSub {
    ChBPe: TChDFe;
    TpSub: TTipoSubstituicaoTA;
}
export interface TBPeTAInfBPeInfPassagemInfPassageiro {
    XNome: string;
    CPF?: TCPF;
    TpDoc: TDoc;
    NDoc: string;
    XDoc?: string;
    DNasc?: string;
    Fone?: string;
    Email?: TEmail;
}
export interface TBPeTAInfBPeInfPassagem {
    DhEmb: TDateTimeUTC;
    DhValidade: TDateTimeUTC;
    InfPassageiro?: TBPeTAInfBPeInfPassagemInfPassageiro;
}
export interface TBPeTAInfBPeInfViagem {
    NroVoo: string;
    SiglaCiaOperVoo: string;
    TpViagem: string;
    CAeroOrig: string;
    CAeroDest: string;
    TpServ: string;
    TpAcomodacao: string;
    TpTrecho: string;
    DhViagem: TDateTimeUTC;
    DhConexao?: TDateTimeUTC;
}
export interface TBPeTAInfBPeInfValorBPeComp {
    TpComp: string;
    VComp: TDec1302;
}
export interface TBPeTAInfBPeInfValorBPe {
    VBP: TDec1302;
    VBPLiq?: TDec1302;
    VDesconto: TDec1302;
    VPgto: TDec1302;
    VTroco: TDec1302;
    TpDesconto?: string;
    XDesconto?: string;
    CDesconto?: string;
    Comp: ReadonlyArray<TBPeTAInfBPeInfValorBPeComp>;
}
export interface TBPeTAInfBPeImp {
    IBSCBS: TTribBPe;
    VINSSRet?: TDec1302;
    VTotTrib?: TDec1302;
    InfAdFisco?: string;
    VTotDFe: TDec1302;
}
export interface TBPeTAInfBPePagCard {
    TpIntegra: string;
    CNPJ?: TCNPJ;
    TBand?: string;
    XBand?: string;
    CAut?: string;
    NsuTrans?: string;
    NsuHost?: string;
    NParcelas?: string;
    InfAdCard?: string;
}
export interface TBPeTAInfBPePag {
    TPag: string;
    XPag?: string;
    NDocPag?: string;
    VPag: TDec1302;
    Card?: TBPeTAInfBPePagCard;
}
export interface TBPeTAInfBPePgtoVinc {
    Pgto: ReadonlyArray<TPagamentoRTC>;
}
export interface TBPeTAInfBPeInfBPeVinculado {
    ChBPeMultiplo: TChDFe;
}
export interface TBPeTAInfBPeAutXML {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
}
export interface TBPeTAInfBPeInfAdic {
    InfAdFisco?: string;
    InfCpl?: string;
}
export interface TBPeTAInfBPe {
    Versao: TVerBPe;
    ID: string;
    Ide: TBPeTAInfBPeIde;
    Emit: TBPeTAInfBPeEmit;
    Comp?: TBPeTAInfBPeComp;
    Agencia?: TBPeTAInfBPeAgencia;
    InfBPeSub?: TBPeTAInfBPeInfBPeSub;
    InfPassagem: TBPeTAInfBPeInfPassagem;
    InfViagem: ReadonlyArray<TBPeTAInfBPeInfViagem>;
    InfValorBPe?: TBPeTAInfBPeInfValorBPe;
    Imp?: TBPeTAInfBPeImp;
    Pag: ReadonlyArray<TBPeTAInfBPePag>;
    PgtoVinc?: TBPeTAInfBPePgtoVinc;
    InfBPeVinculado?: TBPeTAInfBPeInfBPeVinculado;
    AutXML: ReadonlyArray<TBPeTAInfBPeAutXML>;
    InfAdic?: TBPeTAInfBPeInfAdic;
    InfRespTec?: TRespTec;
}
export interface TBPeTAInfBPeSupl {
    QRCodBPe: string;
}
export interface TBPeTA {
    InfBPe: TBPeTAInfBPe;
    InfBPeSupl: TBPeTAInfBPeSupl;
    Signature: SignatureType;
}
export interface TBPeTMInfBPeIde {
    CUF: TCodUFIBGE;
    TpAmb: TAmb;
    Mod: TModBPe;
    Serie: string;
    NBP: TNF;
    CBP: string;
    CDV: string;
    Modal: string;
    DhEmi: TDateTimeUTC;
    DCompet: TData;
    TpEmis: string;
    VerProc: string;
    TpBPe: TTipoBPeTM;
    CFOP: TCFOP;
    DhCont?: TDateTimeUTC;
    XJust?: string;
    GCompraGov?: TCompraGovReduzido;
    IndFornecimento?: string;
}
export interface TBPeTMInfBPeEmit {
    CNPJ: TCNPJ;
    IE: string;
    IEST?: string;
    XNome: string;
    XFant?: string;
    IM?: string;
    CNAE?: string;
    CRT: string;
    EnderEmit: TEndeEmi;
    TAR?: string;
    ISUFEmit?: string;
    TpRegimeIBSCBS?: TRegimeIBSCBS;
}
export interface TBPeTMInfBPeDetBPeTMDetImp {
    ICMS: TImp;
    InfAdFisco?: string;
    IBSCBS?: TTribBPe;
}
export interface TBPeTMInfBPeDetBPeTMDetComp {
    XNome: string;
    QComp: string;
}
export interface TBPeTMInfBPeDetBPeTMDet {
    NViagem: string;
    CMunIni: TCodMunIBGE;
    CMunFim?: TCodMunIBGE;
    NContInicio?: string;
    NContFim?: string;
    QPass: string;
    VBP: TDec1302;
    VBPLiq?: TDec1302;
    Imp: TBPeTMInfBPeDetBPeTMDetImp;
    Comp: ReadonlyArray<TBPeTMInfBPeDetBPeTMDetComp>;
}
export interface TBPeTMInfBPeDetBPeTM {
    IDEqpCont: string;
    UFIniViagem: TUFSemEX;
    UFFimViagem?: TUFSemEX;
    Placa?: TPlaca;
    Prefixo?: string;
    Det: ReadonlyArray<TBPeTMInfBPeDetBPeTMDet>;
}
export interface TBPeTMInfBPeTotalICMSTot {
    VBC: TDec1302;
    VICMS: TDec1302;
}
export interface TBPeTMInfBPeTotal {
    QPass: string;
    VBP: TDec1302;
    VBPLiq?: TDec1302;
    ICMSTot: TBPeTMInfBPeTotalICMSTot;
    IBSCBSTot?: TIBSCBSTot;
    VTotDFe?: TDec1302;
}
export interface TBPeTMInfBPePgtoVinc {
    Pgto: ReadonlyArray<TPagamentoRTC>;
}
export interface TBPeTMInfBPeAutXML {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
}
export interface TBPeTMInfBPeInfAdic {
    InfAdFisco?: string;
    InfCpl?: string;
}
export interface TBPeTMInfBPe {
    Versao: TVerBPe;
    ID: string;
    Ide: TBPeTMInfBPeIde;
    Emit: TBPeTMInfBPeEmit;
    DetBPeTM: ReadonlyArray<TBPeTMInfBPeDetBPeTM>;
    Total: TBPeTMInfBPeTotal;
    PgtoVinc?: TBPeTMInfBPePgtoVinc;
    AutXML: ReadonlyArray<TBPeTMInfBPeAutXML>;
    InfAdic?: TBPeTMInfBPeInfAdic;
    InfRespTec?: TRespTec;
}
export interface TBPeTM {
    InfBPe: TBPeTMInfBPe;
    Signature: SignatureType;
}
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
export type TCOrgaoIBGE = string;
export type TCST = string;
export type TCFOP = string;
export type TChDFe = string;
export type TChDFeRTC = string;
export type TCNPJ = string;
export type TCNPJBaseRTC = string;
export type TCNPJOpc = string;
export type TCNPJRTC = string;
export type TCodMunIBGE = string;
export type TCodUFIBGE = string;
export type TCodUFIBGEEX = string;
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
export interface TConsSitBPe {
    Versao: TVerConsSitBPe;
    TpAmb: TAmb;
    XServ: TServ;
    ChBPe: TChDFe;
}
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
export type TDoc = string;
export type TEmail = string;
export interface TEndeEmi {
    XLgr: string;
    Nro: string;
    XCpl?: string;
    XBairro: string;
    CMun: TCodMunIBGE;
    XMun: string;
    CEP?: string;
    UF: TUFSemEX;
    Fone?: string;
    Email?: TEmail;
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
    Fone?: string;
    Email?: TEmail;
}
export type TEnteGov = string;
export interface TEnviBPe {
    Versao: TVerBPe;
    IDLote: TIDLote;
    BPe: TBPe;
}
export interface TEstornoCred {
    VIBSEstCred: TDec1302RTC;
    VCBSEstCred: TDec1302RTC;
}
export interface TEventoInfEventoDetEvento {
    VersaoEvento: string;
    Any: ReadonlyArray<RawElement>;
}
export interface TEventoInfEvento {
    ID: string;
    COrgao: TCOrgaoIBGE;
    TpAmb: TAmb;
    CNPJ: TCNPJ;
    ChBPe: TChDFe;
    DhEvento: TDateTimeUTC;
    TpEvento: string;
    NSeqEvento: string;
    DetEvento: TEventoInfEventoDetEvento;
}
export interface TEvento {
    Versao: TVerEvento;
    InfEvento: TEventoInfEvento;
    Signature: SignatureType;
}
export type TForPag = string;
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
export interface TImpICMSSN {
    CST: string;
    IndSN: string;
}
export interface TImp {
    ICMS00?: TImpICMS00;
    ICMS20?: TImpICMS20;
    ICMS45?: TImpICMS45;
    ICMS90?: TImpICMS90;
    ICMSSN?: TImpICMSSN;
}
export type TIndDoacao = string;
export type TIndPres = string;
export type TJust = string;
export type TLatitude = string;
export type TLongitude = string;
export type TMed = string;
export type TModBPe = string;
export type TModal = string;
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
export type TNSU = string;
export type TOperCompraGov = string;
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
export interface TProcEvento {
    Versao: TVerEvento;
    IpTransmissor?: TIPv4;
    NPortaCon?: string;
    DhConexao?: TDateTimeUTC;
    EventoBPe: TEvento;
    RetEventoBPe: TRetEvento;
}
export type TProt = string;
export interface TProtBPeInfProt {
    ID?: ID;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    ChBPe: TChDFe;
    DhRecbto: TDateTimeUTC;
    NProt?: TProt;
    DigVal?: DigestValueType;
    CStat: string;
    XMotivo: TMotivo;
}
export interface TProtBPeInfFisco {
    CMsg: string;
    XMsg: TMotivo;
}
export interface TProtBPe {
    Versao: TVerBPe;
    InfProt: TProtBPeInfProt;
    InfFisco?: TProtBPeInfFisco;
    Signature?: SignatureType;
}
export type TRBSN = string;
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
export interface TRetBPe {
    Versao: TVerBPe;
    TpAmb: TAmb;
    CUF: TCodUFIBGE;
    VerAplic: TVerAplic;
    CStat: TStat;
    XMotivo: TMotivo;
    ProtBPe?: TProtBPe;
}
export interface TRetConsSitBPe {
    Versao: TVerConsSitBPe;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    CStat: TStat;
    XMotivo: TMotivo;
    CUF: TCodUFIBGE;
    ProtBPe: ReadonlyArray<TProtBPe>;
    ProcEventoBPe: ReadonlyArray<TProcEvento>;
}
export interface TRetEventoInfEvento {
    ID?: string;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    COrgao: TCOrgaoIBGE;
    CStat: TStat;
    XMotivo: TMotivo;
    ChBPe?: TChDFe;
    TpEvento?: string;
    XEvento?: string;
    NSeqEvento?: string;
    DhRegEvento?: TDateTimeUTC;
    NProt?: TProt;
}
export interface TRetEvento {
    Versao: string;
    InfEvento: TRetEventoInfEvento;
    Signature?: SignatureType;
}
export type TSegCodBarra = string;
export type TSerie = string;
export type TServ = string;
export type TStat = string;
export type TString = string;
export type TStringRTC = string;
export type TTime = string;
export type TTipoBPe = string;
export type TTipoBPeTM = string;
export type TTipoOper = string;
export type TTipoServ = string;
export type TTipoSubstituicao = string;
export type TTipoSubstituicaoTA = string;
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
export type TUF = string;
export type TUFSemEX = string;
export type TVerAplic = string;
export type TVerBPe = string;
export type TVerConsSitBPe = string;
export type TVerEvento = string;
export type Tano = string;
export type TcClassTrib = string;
export type TcCredPres = string;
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
export interface RetConsSitBPe {
    XMLName: string;
    Content: TRetConsSitBPe;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"RetConsSitBPe":[["XMLName","http://www.portalfiscal.inf.br/bpe retConsSitBPe","string",false],["Content","","TRetConsSitBPe",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TALCZFMCBS":[["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/bpe pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/bpe vTribRegCBS","TDec1302RTC",false]],"TALCZFMCBSNFe":[["TpALCZFMCBS","http://www.portalfiscal.inf.br/bpe tpALCZFMCBS","string",false],["NProcSuframa","http://www.portalfiscal.inf.br/bpe nProcSuframa,omitempty","string",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/bpe pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/bpe vTribRegCBS","TDec1302RTC",false]],"TAjusteCompet":[["CompetApur","http://www.portalfiscal.inf.br/bpe competApur","TCompetApur",false],["VIBS","http://www.portalfiscal.inf.br/bpe vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/bpe vCBS","TDec1302RTC",false]],"TBPe":[["InfBPe","http://www.portalfiscal.inf.br/bpe infBPe","TBPeInfBPe",false],["InfBPeSupl","http://www.portalfiscal.inf.br/bpe infBPeSupl","TBPeInfBPeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TBPeInfBPe":[["Versao","versao,attr","TVerBPe",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/bpe ide","TBPeInfBPeIde",false],["Emit","http://www.portalfiscal.inf.br/bpe emit","TBPeInfBPeEmit",false],["Comp","http://www.portalfiscal.inf.br/bpe comp,omitempty","TBPeInfBPeComp",false],["Agencia","http://www.portalfiscal.inf.br/bpe agencia,omitempty","TBPeInfBPeAgencia",false],["InfBPeSub","http://www.portalfiscal.inf.br/bpe infBPeSub,omitempty","TBPeInfBPeInfBPeSub",false],["InfPassagem","http://www.portalfiscal.inf.br/bpe infPassagem","TBPeInfBPeInfPassagem",false],["InfViagem","http://www.portalfiscal.inf.br/bpe infViagem,omitempty","TBPeInfBPeInfViagem",true],["InfValorBPe","http://www.portalfiscal.inf.br/bpe infValorBPe","TBPeInfBPeInfValorBPe",false],["Imp","http://www.portalfiscal.inf.br/bpe imp","TBPeInfBPeImp",false],["Pag","http://www.portalfiscal.inf.br/bpe pag,omitempty","TBPeInfBPePag",true],["PgtoVinc","http://www.portalfiscal.inf.br/bpe pgtoVinc,omitempty","TBPeInfBPePgtoVinc",false],["AutXML","http://www.portalfiscal.inf.br/bpe autXML,omitempty","TBPeInfBPeAutXML",true],["InfAdic","http://www.portalfiscal.inf.br/bpe infAdic,omitempty","TBPeInfBPeInfAdic",false],["InfRespTec","http://www.portalfiscal.inf.br/bpe infRespTec,omitempty","TRespTec",false]],"TBPeInfBPeAgencia":[["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ","TCNPJOpc",false],["EnderAgencia","http://www.portalfiscal.inf.br/bpe enderAgencia","TEndereco",false]],"TBPeInfBPeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/bpe CPF,omitempty","TCPF",false]],"TBPeInfBPeComp":[["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/bpe CPF,omitempty","TCPF",false],["IDEstrangeiro","http://www.portalfiscal.inf.br/bpe idEstrangeiro,omitempty","string",false],["IE","http://www.portalfiscal.inf.br/bpe IE,omitempty","string",false],["EnderComp","http://www.portalfiscal.inf.br/bpe enderComp","TEndereco",false]],"TBPeInfBPeEmit":[["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ","TCNPJ",false],["IE","http://www.portalfiscal.inf.br/bpe IE","string",false],["IEST","http://www.portalfiscal.inf.br/bpe IEST,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["XFant","http://www.portalfiscal.inf.br/bpe xFant,omitempty","string",false],["IM","http://www.portalfiscal.inf.br/bpe IM,omitempty","string",false],["CNAE","http://www.portalfiscal.inf.br/bpe CNAE,omitempty","string",false],["CRT","http://www.portalfiscal.inf.br/bpe CRT","string",false],["EnderEmit","http://www.portalfiscal.inf.br/bpe enderEmit","TEndeEmi",false],["TAR","http://www.portalfiscal.inf.br/bpe TAR,omitempty","string",false],["ISUFEmit","http://www.portalfiscal.inf.br/bpe ISUFEmit,omitempty","string",false],["TpRegimeIBSCBS","http://www.portalfiscal.inf.br/bpe tpRegimeIBSCBS,omitempty","TRegimeIBSCBS",false]],"TBPeInfBPeIde":[["CUF","http://www.portalfiscal.inf.br/bpe cUF","TCodUFIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["Mod","http://www.portalfiscal.inf.br/bpe mod","TModBPe",false],["Serie","http://www.portalfiscal.inf.br/bpe serie","string",false],["NBP","http://www.portalfiscal.inf.br/bpe nBP","TNF",false],["CBP","http://www.portalfiscal.inf.br/bpe cBP","string",false],["CDV","http://www.portalfiscal.inf.br/bpe cDV","string",false],["Modal","http://www.portalfiscal.inf.br/bpe modal","string",false],["DhEmi","http://www.portalfiscal.inf.br/bpe dhEmi","TDateTimeUTC",false],["TpEmis","http://www.portalfiscal.inf.br/bpe tpEmis","string",false],["VerProc","http://www.portalfiscal.inf.br/bpe verProc","string",false],["TpBPe","http://www.portalfiscal.inf.br/bpe tpBPe","string",false],["IndPres","http://www.portalfiscal.inf.br/bpe indPres","TIndPres",false],["UFIni","http://www.portalfiscal.inf.br/bpe UFIni","TUFSemEX",false],["CMunIni","http://www.portalfiscal.inf.br/bpe cMunIni","TCodMunIBGE",false],["UFFim","http://www.portalfiscal.inf.br/bpe UFFim","TUF",false],["CMunFim","http://www.portalfiscal.inf.br/bpe cMunFim","TCodMunIBGE",false],["DhCont","http://www.portalfiscal.inf.br/bpe dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/bpe xJust,omitempty","string",false],["GCompraGov","http://www.portalfiscal.inf.br/bpe gCompraGov,omitempty","TCompraGovReduzido",false],["GMultaJuros","http://www.portalfiscal.inf.br/bpe gMultaJuros,omitempty","TBPeInfBPeIdeGMultaJuros",false]],"TBPeInfBPeIdeGMultaJuros":[["ChBPeRef","http://www.portalfiscal.inf.br/bpe chBPeRef","TChDFe",false]],"TBPeInfBPeImp":[["ICMS","http://www.portalfiscal.inf.br/bpe ICMS","TImp",false],["VTotTrib","http://www.portalfiscal.inf.br/bpe vTotTrib,omitempty","TDec1302",false],["InfAdFisco","http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty","string",false],["ICMSUFFim","http://www.portalfiscal.inf.br/bpe ICMSUFFim,omitempty","TBPeInfBPeImpICMSUFFim",false],["IBSCBS","http://www.portalfiscal.inf.br/bpe IBSCBS,omitempty","TTribBPe",false],["VTotDFe","http://www.portalfiscal.inf.br/bpe vTotDFe,omitempty","TDec1302",false]],"TBPeInfBPeImpICMSUFFim":[["VBCUFFim","http://www.portalfiscal.inf.br/bpe vBCUFFim","TDec1302",false],["PFCPUFFim","http://www.portalfiscal.inf.br/bpe pFCPUFFim","TDec0302",false],["PICMSUFFim","http://www.portalfiscal.inf.br/bpe pICMSUFFim","TDec0302",false],["PICMSInter","http://www.portalfiscal.inf.br/bpe pICMSInter","TDec0302",false],["VFCPUFFim","http://www.portalfiscal.inf.br/bpe vFCPUFFim","TDec1302",false],["VICMSUFFim","http://www.portalfiscal.inf.br/bpe vICMSUFFim","TDec1302",false],["VICMSUFIni","http://www.portalfiscal.inf.br/bpe vICMSUFIni","TDec1302",false]],"TBPeInfBPeInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/bpe infCpl,omitempty","string",false]],"TBPeInfBPeInfBPeSub":[["ChBPe","http://www.portalfiscal.inf.br/bpe chBPe","TChDFe",false],["TpSub","http://www.portalfiscal.inf.br/bpe tpSub","TTipoSubstituicao",false]],"TBPeInfBPeInfPassagem":[["CLocOrig","http://www.portalfiscal.inf.br/bpe cLocOrig","string",false],["XLocOrig","http://www.portalfiscal.inf.br/bpe xLocOrig","string",false],["CLocDest","http://www.portalfiscal.inf.br/bpe cLocDest","string",false],["XLocDest","http://www.portalfiscal.inf.br/bpe xLocDest","string",false],["DhEmb","http://www.portalfiscal.inf.br/bpe dhEmb","TDateTimeUTC",false],["DhValidade","http://www.portalfiscal.inf.br/bpe dhValidade","TDateTimeUTC",false],["InfPassageiro","http://www.portalfiscal.inf.br/bpe infPassageiro,omitempty","TBPeInfBPeInfPassagemInfPassageiro",false]],"TBPeInfBPeInfPassagemInfPassageiro":[["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["CPF","http://www.portalfiscal.inf.br/bpe CPF,omitempty","TCPF",false],["TpDoc","http://www.portalfiscal.inf.br/bpe tpDoc","TDoc",false],["NDoc","http://www.portalfiscal.inf.br/bpe nDoc","string",false],["XDoc","http://www.portalfiscal.inf.br/bpe xDoc,omitempty","string",false],["DNasc","http://www.portalfiscal.inf.br/bpe dNasc,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/bpe fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/bpe email,omitempty","TEmail",false]],"TBPeInfBPeInfValorBPe":[["VBP","http://www.portalfiscal.inf.br/bpe vBP","TDec1302",false],["VBPLiq","http://www.portalfiscal.inf.br/bpe vBPLiq,omitempty","TDec1302",false],["VDesconto","http://www.portalfiscal.inf.br/bpe vDesconto","TDec1302",false],["VPgto","http://www.portalfiscal.inf.br/bpe vPgto","TDec1302",false],["VTroco","http://www.portalfiscal.inf.br/bpe vTroco","TDec1302",false],["TpDesconto","http://www.portalfiscal.inf.br/bpe tpDesconto,omitempty","string",false],["XDesconto","http://www.portalfiscal.inf.br/bpe xDesconto,omitempty","string",false],["CDesconto","http://www.portalfiscal.inf.br/bpe cDesconto,omitempty","string",false],["Comp","http://www.portalfiscal.inf.br/bpe Comp,omitempty","TBPeInfBPeInfValorBPeComp",true]],"TBPeInfBPeInfValorBPeComp":[["TpComp","http://www.portalfiscal.inf.br/bpe tpComp","string",false],["VComp","http://www.portalfiscal.inf.br/bpe vComp","TDec1302",false]],"TBPeInfBPeInfViagem":[["CPercurso","http://www.portalfiscal.inf.br/bpe cPercurso","string",false],["XPercurso","http://www.portalfiscal.inf.br/bpe xPercurso","string",false],["TpViagem","http://www.portalfiscal.inf.br/bpe tpViagem","string",false],["TpServ","http://www.portalfiscal.inf.br/bpe tpServ","string",false],["TpAcomodacao","http://www.portalfiscal.inf.br/bpe tpAcomodacao","string",false],["TpTrecho","http://www.portalfiscal.inf.br/bpe tpTrecho","string",false],["DhViagem","http://www.portalfiscal.inf.br/bpe dhViagem","TDateTimeUTC",false],["DhConexao","http://www.portalfiscal.inf.br/bpe dhConexao,omitempty","TDateTimeUTC",false],["Prefixo","http://www.portalfiscal.inf.br/bpe prefixo,omitempty","string",false],["Poltrona","http://www.portalfiscal.inf.br/bpe poltrona,omitempty","string",false],["Plataforma","http://www.portalfiscal.inf.br/bpe plataforma,omitempty","string",false],["InfTravessia","http://www.portalfiscal.inf.br/bpe infTravessia,omitempty","TBPeInfBPeInfViagemInfTravessia",false]],"TBPeInfBPeInfViagemInfTravessia":[["TpVeiculo","http://www.portalfiscal.inf.br/bpe tpVeiculo","string",false],["SitVeiculo","http://www.portalfiscal.inf.br/bpe sitVeiculo","string",false]],"TBPeInfBPePag":[["TPag","http://www.portalfiscal.inf.br/bpe tPag","string",false],["XPag","http://www.portalfiscal.inf.br/bpe xPag,omitempty","string",false],["NDocPag","http://www.portalfiscal.inf.br/bpe nDocPag,omitempty","string",false],["VPag","http://www.portalfiscal.inf.br/bpe vPag","TDec1302",false],["Card","http://www.portalfiscal.inf.br/bpe card,omitempty","TBPeInfBPePagCard",false]],"TBPeInfBPePagCard":[["TpIntegra","http://www.portalfiscal.inf.br/bpe tpIntegra","string",false],["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ,omitempty","TCNPJ",false],["TBand","http://www.portalfiscal.inf.br/bpe tBand,omitempty","string",false],["XBand","http://www.portalfiscal.inf.br/bpe xBand,omitempty","string",false],["CAut","http://www.portalfiscal.inf.br/bpe cAut,omitempty","string",false],["NsuTrans","http://www.portalfiscal.inf.br/bpe nsuTrans,omitempty","string",false],["NsuHost","http://www.portalfiscal.inf.br/bpe nsuHost,omitempty","string",false],["NParcelas","http://www.portalfiscal.inf.br/bpe nParcelas,omitempty","string",false],["InfAdCard","http://www.portalfiscal.inf.br/bpe infAdCard,omitempty","string",false]],"TBPeInfBPePgtoVinc":[["Pgto","http://www.portalfiscal.inf.br/bpe pgto,omitempty","TPagamentoRTC",true]],"TBPeInfBPeSupl":[["QRCodBPe","http://www.portalfiscal.inf.br/bpe qrCodBPe","string",false],["BoardPassBPe","http://www.portalfiscal.inf.br/bpe boardPassBPe,omitempty","string",false]],"TBPeTA":[["InfBPe","http://www.portalfiscal.inf.br/bpe infBPe","TBPeTAInfBPe",false],["InfBPeSupl","http://www.portalfiscal.inf.br/bpe infBPeSupl","TBPeTAInfBPeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TBPeTAInfBPe":[["Versao","versao,attr","TVerBPe",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/bpe ide","TBPeTAInfBPeIde",false],["Emit","http://www.portalfiscal.inf.br/bpe emit","TBPeTAInfBPeEmit",false],["Comp","http://www.portalfiscal.inf.br/bpe comp,omitempty","TBPeTAInfBPeComp",false],["Agencia","http://www.portalfiscal.inf.br/bpe agencia,omitempty","TBPeTAInfBPeAgencia",false],["InfBPeSub","http://www.portalfiscal.inf.br/bpe infBPeSub,omitempty","TBPeTAInfBPeInfBPeSub",false],["InfPassagem","http://www.portalfiscal.inf.br/bpe infPassagem","TBPeTAInfBPeInfPassagem",false],["InfViagem","http://www.portalfiscal.inf.br/bpe infViagem,omitempty","TBPeTAInfBPeInfViagem",true],["InfValorBPe","http://www.portalfiscal.inf.br/bpe infValorBPe,omitempty","TBPeTAInfBPeInfValorBPe",false],["Imp","http://www.portalfiscal.inf.br/bpe imp,omitempty","TBPeTAInfBPeImp",false],["Pag","http://www.portalfiscal.inf.br/bpe pag,omitempty","TBPeTAInfBPePag",true],["PgtoVinc","http://www.portalfiscal.inf.br/bpe pgtoVinc,omitempty","TBPeTAInfBPePgtoVinc",false],["InfBPeVinculado","http://www.portalfiscal.inf.br/bpe infBPeVinculado,omitempty","TBPeTAInfBPeInfBPeVinculado",false],["AutXML","http://www.portalfiscal.inf.br/bpe autXML,omitempty","TBPeTAInfBPeAutXML",true],["InfAdic","http://www.portalfiscal.inf.br/bpe infAdic,omitempty","TBPeTAInfBPeInfAdic",false],["InfRespTec","http://www.portalfiscal.inf.br/bpe infRespTec,omitempty","TRespTec",false]],"TBPeTAInfBPeAgencia":[["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ","TCNPJOpc",false],["EnderAgencia","http://www.portalfiscal.inf.br/bpe enderAgencia","TEndereco",false]],"TBPeTAInfBPeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/bpe CPF,omitempty","TCPF",false]],"TBPeTAInfBPeComp":[["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/bpe CPF,omitempty","TCPF",false],["IDEstrangeiro","http://www.portalfiscal.inf.br/bpe idEstrangeiro,omitempty","string",false],["IE","http://www.portalfiscal.inf.br/bpe IE,omitempty","string",false],["EnderComp","http://www.portalfiscal.inf.br/bpe enderComp,omitempty","TEndereco",false]],"TBPeTAInfBPeEmit":[["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ","TCNPJ",false],["IE","http://www.portalfiscal.inf.br/bpe IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["XFant","http://www.portalfiscal.inf.br/bpe xFant,omitempty","string",false],["CRT","http://www.portalfiscal.inf.br/bpe CRT","string",false],["EnderEmit","http://www.portalfiscal.inf.br/bpe enderEmit","TEndeEmi",false],["ISUFEmit","http://www.portalfiscal.inf.br/bpe ISUFEmit,omitempty","string",false],["TpRegimeIBSCBS","http://www.portalfiscal.inf.br/bpe tpRegimeIBSCBS,omitempty","TRegimeIBSCBS",false]],"TBPeTAInfBPeIde":[["CUF","http://www.portalfiscal.inf.br/bpe cUF","TCodUFIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["Mod","http://www.portalfiscal.inf.br/bpe mod","TModBPe",false],["Serie","http://www.portalfiscal.inf.br/bpe serie","string",false],["NBP","http://www.portalfiscal.inf.br/bpe nBP","TNF",false],["CBP","http://www.portalfiscal.inf.br/bpe cBP","string",false],["CDV","http://www.portalfiscal.inf.br/bpe cDV","string",false],["Modal","http://www.portalfiscal.inf.br/bpe modal","string",false],["DhEmi","http://www.portalfiscal.inf.br/bpe dhEmi","TDateTimeUTC",false],["TpEmis","http://www.portalfiscal.inf.br/bpe tpEmis","string",false],["VerProc","http://www.portalfiscal.inf.br/bpe verProc","string",false],["TpBPe","http://www.portalfiscal.inf.br/bpe tpBPe","string",false],["TpCompra","http://www.portalfiscal.inf.br/bpe tpCompra","string",false],["IndPres","http://www.portalfiscal.inf.br/bpe indPres","TIndPres",false],["UFIni","http://www.portalfiscal.inf.br/bpe UFIni","TUFSemEX",false],["CMunIni","http://www.portalfiscal.inf.br/bpe cMunIni","TCodMunIBGE",false],["UFFim","http://www.portalfiscal.inf.br/bpe UFFim","TUF",false],["CMunFim","http://www.portalfiscal.inf.br/bpe cMunFim","TCodMunIBGE",false],["DhCont","http://www.portalfiscal.inf.br/bpe dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/bpe xJust,omitempty","string",false],["NroBPIATA","http://www.portalfiscal.inf.br/bpe nroBPIATA,omitempty","string",false],["GCompraGov","http://www.portalfiscal.inf.br/bpe gCompraGov,omitempty","TCompraGovReduzido",false],["GMultaJuros","http://www.portalfiscal.inf.br/bpe gMultaJuros,omitempty","TBPeTAInfBPeIdeGMultaJuros",false]],"TBPeTAInfBPeIdeGMultaJuros":[["ChBPeRef","http://www.portalfiscal.inf.br/bpe chBPeRef","TChDFe",false]],"TBPeTAInfBPeImp":[["IBSCBS","http://www.portalfiscal.inf.br/bpe IBSCBS","TTribBPe",false],["VINSSRet","http://www.portalfiscal.inf.br/bpe vINSSRet,omitempty","TDec1302",false],["VTotTrib","http://www.portalfiscal.inf.br/bpe vTotTrib,omitempty","TDec1302",false],["InfAdFisco","http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty","string",false],["VTotDFe","http://www.portalfiscal.inf.br/bpe vTotDFe","TDec1302",false]],"TBPeTAInfBPeInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/bpe infCpl,omitempty","string",false]],"TBPeTAInfBPeInfBPeSub":[["ChBPe","http://www.portalfiscal.inf.br/bpe chBPe","TChDFe",false],["TpSub","http://www.portalfiscal.inf.br/bpe tpSub","TTipoSubstituicaoTA",false]],"TBPeTAInfBPeInfBPeVinculado":[["ChBPeMultiplo","http://www.portalfiscal.inf.br/bpe chBPeMultiplo","TChDFe",false]],"TBPeTAInfBPeInfPassagem":[["DhEmb","http://www.portalfiscal.inf.br/bpe dhEmb","TDateTimeUTC",false],["DhValidade","http://www.portalfiscal.inf.br/bpe dhValidade","TDateTimeUTC",false],["InfPassageiro","http://www.portalfiscal.inf.br/bpe infPassageiro,omitempty","TBPeTAInfBPeInfPassagemInfPassageiro",false]],"TBPeTAInfBPeInfPassagemInfPassageiro":[["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["CPF","http://www.portalfiscal.inf.br/bpe CPF,omitempty","TCPF",false],["TpDoc","http://www.portalfiscal.inf.br/bpe tpDoc","TDoc",false],["NDoc","http://www.portalfiscal.inf.br/bpe nDoc","string",false],["XDoc","http://www.portalfiscal.inf.br/bpe xDoc,omitempty","string",false],["DNasc","http://www.portalfiscal.inf.br/bpe dNasc,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/bpe fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/bpe email,omitempty","TEmail",false]],"TBPeTAInfBPeInfValorBPe":[["VBP","http://www.portalfiscal.inf.br/bpe vBP","TDec1302",false],["VBPLiq","http://www.portalfiscal.inf.br/bpe vBPLiq,omitempty","TDec1302",false],["VDesconto","http://www.portalfiscal.inf.br/bpe vDesconto","TDec1302",false],["VPgto","http://www.portalfiscal.inf.br/bpe vPgto","TDec1302",false],["VTroco","http://www.portalfiscal.inf.br/bpe vTroco","TDec1302",false],["TpDesconto","http://www.portalfiscal.inf.br/bpe tpDesconto,omitempty","string",false],["XDesconto","http://www.portalfiscal.inf.br/bpe xDesconto,omitempty","string",false],["CDesconto","http://www.portalfiscal.inf.br/bpe cDesconto,omitempty","string",false],["Comp","http://www.portalfiscal.inf.br/bpe Comp,omitempty","TBPeTAInfBPeInfValorBPeComp",true]],"TBPeTAInfBPeInfValorBPeComp":[["TpComp","http://www.portalfiscal.inf.br/bpe tpComp","string",false],["VComp","http://www.portalfiscal.inf.br/bpe vComp","TDec1302",false]],"TBPeTAInfBPeInfViagem":[["NroVoo","http://www.portalfiscal.inf.br/bpe nroVoo","string",false],["SiglaCiaOperVoo","http://www.portalfiscal.inf.br/bpe SiglaCiaOperVoo","string",false],["TpViagem","http://www.portalfiscal.inf.br/bpe tpViagem","string",false],["CAeroOrig","http://www.portalfiscal.inf.br/bpe cAeroOrig","string",false],["CAeroDest","http://www.portalfiscal.inf.br/bpe cAeroDest","string",false],["TpServ","http://www.portalfiscal.inf.br/bpe tpServ","string",false],["TpAcomodacao","http://www.portalfiscal.inf.br/bpe tpAcomodacao","string",false],["TpTrecho","http://www.portalfiscal.inf.br/bpe tpTrecho","string",false],["DhViagem","http://www.portalfiscal.inf.br/bpe dhViagem","TDateTimeUTC",false],["DhConexao","http://www.portalfiscal.inf.br/bpe dhConexao,omitempty","TDateTimeUTC",false]],"TBPeTAInfBPePag":[["TPag","http://www.portalfiscal.inf.br/bpe tPag","string",false],["XPag","http://www.portalfiscal.inf.br/bpe xPag,omitempty","string",false],["NDocPag","http://www.portalfiscal.inf.br/bpe nDocPag,omitempty","string",false],["VPag","http://www.portalfiscal.inf.br/bpe vPag","TDec1302",false],["Card","http://www.portalfiscal.inf.br/bpe card,omitempty","TBPeTAInfBPePagCard",false]],"TBPeTAInfBPePagCard":[["TpIntegra","http://www.portalfiscal.inf.br/bpe tpIntegra","string",false],["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ,omitempty","TCNPJ",false],["TBand","http://www.portalfiscal.inf.br/bpe tBand,omitempty","string",false],["XBand","http://www.portalfiscal.inf.br/bpe xBand,omitempty","string",false],["CAut","http://www.portalfiscal.inf.br/bpe cAut,omitempty","string",false],["NsuTrans","http://www.portalfiscal.inf.br/bpe nsuTrans,omitempty","string",false],["NsuHost","http://www.portalfiscal.inf.br/bpe nsuHost,omitempty","string",false],["NParcelas","http://www.portalfiscal.inf.br/bpe nParcelas,omitempty","string",false],["InfAdCard","http://www.portalfiscal.inf.br/bpe infAdCard,omitempty","string",false]],"TBPeTAInfBPePgtoVinc":[["Pgto","http://www.portalfiscal.inf.br/bpe pgto,omitempty","TPagamentoRTC",true]],"TBPeTAInfBPeSupl":[["QRCodBPe","http://www.portalfiscal.inf.br/bpe qrCodBPe","string",false]],"TBPeTM":[["InfBPe","http://www.portalfiscal.inf.br/bpe infBPe","TBPeTMInfBPe",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TBPeTMInfBPe":[["Versao","versao,attr","TVerBPe",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/bpe ide","TBPeTMInfBPeIde",false],["Emit","http://www.portalfiscal.inf.br/bpe emit","TBPeTMInfBPeEmit",false],["DetBPeTM","http://www.portalfiscal.inf.br/bpe detBPeTM,omitempty","TBPeTMInfBPeDetBPeTM",true],["Total","http://www.portalfiscal.inf.br/bpe total","TBPeTMInfBPeTotal",false],["PgtoVinc","http://www.portalfiscal.inf.br/bpe pgtoVinc,omitempty","TBPeTMInfBPePgtoVinc",false],["AutXML","http://www.portalfiscal.inf.br/bpe autXML,omitempty","TBPeTMInfBPeAutXML",true],["InfAdic","http://www.portalfiscal.inf.br/bpe infAdic,omitempty","TBPeTMInfBPeInfAdic",false],["InfRespTec","http://www.portalfiscal.inf.br/bpe infRespTec,omitempty","TRespTec",false]],"TBPeTMInfBPeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/bpe CPF,omitempty","TCPF",false]],"TBPeTMInfBPeDetBPeTM":[["IDEqpCont","idEqpCont,attr","string",false],["UFIniViagem","http://www.portalfiscal.inf.br/bpe UFIniViagem","TUFSemEX",false],["UFFimViagem","http://www.portalfiscal.inf.br/bpe UFFimViagem,omitempty","TUFSemEX",false],["Placa","http://www.portalfiscal.inf.br/bpe placa,omitempty","TPlaca",false],["Prefixo","http://www.portalfiscal.inf.br/bpe prefixo,omitempty","string",false],["Det","http://www.portalfiscal.inf.br/bpe det,omitempty","TBPeTMInfBPeDetBPeTMDet",true]],"TBPeTMInfBPeDetBPeTMDet":[["NViagem","nViagem,attr","string",false],["CMunIni","http://www.portalfiscal.inf.br/bpe cMunIni","TCodMunIBGE",false],["CMunFim","http://www.portalfiscal.inf.br/bpe cMunFim,omitempty","TCodMunIBGE",false],["NContInicio","http://www.portalfiscal.inf.br/bpe nContInicio,omitempty","string",false],["NContFim","http://www.portalfiscal.inf.br/bpe nContFim,omitempty","string",false],["QPass","http://www.portalfiscal.inf.br/bpe qPass","string",false],["VBP","http://www.portalfiscal.inf.br/bpe vBP","TDec1302",false],["VBPLiq","http://www.portalfiscal.inf.br/bpe vBPLiq,omitempty","TDec1302",false],["Imp","http://www.portalfiscal.inf.br/bpe imp","TBPeTMInfBPeDetBPeTMDetImp",false],["Comp","http://www.portalfiscal.inf.br/bpe Comp,omitempty","TBPeTMInfBPeDetBPeTMDetComp",true]],"TBPeTMInfBPeDetBPeTMDetComp":[["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["QComp","http://www.portalfiscal.inf.br/bpe qComp","string",false]],"TBPeTMInfBPeDetBPeTMDetImp":[["ICMS","http://www.portalfiscal.inf.br/bpe ICMS","TImp",false],["InfAdFisco","http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty","string",false],["IBSCBS","http://www.portalfiscal.inf.br/bpe IBSCBS,omitempty","TTribBPe",false]],"TBPeTMInfBPeEmit":[["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ","TCNPJ",false],["IE","http://www.portalfiscal.inf.br/bpe IE","string",false],["IEST","http://www.portalfiscal.inf.br/bpe IEST,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/bpe xNome","string",false],["XFant","http://www.portalfiscal.inf.br/bpe xFant,omitempty","string",false],["IM","http://www.portalfiscal.inf.br/bpe IM,omitempty","string",false],["CNAE","http://www.portalfiscal.inf.br/bpe CNAE,omitempty","string",false],["CRT","http://www.portalfiscal.inf.br/bpe CRT","string",false],["EnderEmit","http://www.portalfiscal.inf.br/bpe enderEmit","TEndeEmi",false],["TAR","http://www.portalfiscal.inf.br/bpe TAR,omitempty","string",false],["ISUFEmit","http://www.portalfiscal.inf.br/bpe ISUFEmit,omitempty","string",false],["TpRegimeIBSCBS","http://www.portalfiscal.inf.br/bpe tpRegimeIBSCBS,omitempty","TRegimeIBSCBS",false]],"TBPeTMInfBPeIde":[["CUF","http://www.portalfiscal.inf.br/bpe cUF","TCodUFIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["Mod","http://www.portalfiscal.inf.br/bpe mod","TModBPe",false],["Serie","http://www.portalfiscal.inf.br/bpe serie","string",false],["NBP","http://www.portalfiscal.inf.br/bpe nBP","TNF",false],["CBP","http://www.portalfiscal.inf.br/bpe cBP","string",false],["CDV","http://www.portalfiscal.inf.br/bpe cDV","string",false],["Modal","http://www.portalfiscal.inf.br/bpe modal","string",false],["DhEmi","http://www.portalfiscal.inf.br/bpe dhEmi","TDateTimeUTC",false],["DCompet","http://www.portalfiscal.inf.br/bpe dCompet","TData",false],["TpEmis","http://www.portalfiscal.inf.br/bpe tpEmis","string",false],["VerProc","http://www.portalfiscal.inf.br/bpe verProc","string",false],["TpBPe","http://www.portalfiscal.inf.br/bpe tpBPe","TTipoBPeTM",false],["CFOP","http://www.portalfiscal.inf.br/bpe CFOP","TCFOP",false],["DhCont","http://www.portalfiscal.inf.br/bpe dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/bpe xJust,omitempty","string",false],["GCompraGov","http://www.portalfiscal.inf.br/bpe gCompraGov,omitempty","TCompraGovReduzido",false],["IndFornecimento","http://www.portalfiscal.inf.br/bpe indFornecimento,omitempty","string",false]],"TBPeTMInfBPeInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/bpe infCpl,omitempty","string",false]],"TBPeTMInfBPePgtoVinc":[["Pgto","http://www.portalfiscal.inf.br/bpe pgto,omitempty","TPagamentoRTC",true]],"TBPeTMInfBPeTotal":[["QPass","http://www.portalfiscal.inf.br/bpe qPass","string",false],["VBP","http://www.portalfiscal.inf.br/bpe vBP","TDec1302",false],["VBPLiq","http://www.portalfiscal.inf.br/bpe vBPLiq,omitempty","TDec1302",false],["ICMSTot","http://www.portalfiscal.inf.br/bpe ICMSTot","TBPeTMInfBPeTotalICMSTot",false],["IBSCBSTot","http://www.portalfiscal.inf.br/bpe IBSCBSTot,omitempty","TIBSCBSTot",false],["VTotDFe","http://www.portalfiscal.inf.br/bpe vTotDFe,omitempty","TDec1302",false]],"TBPeTMInfBPeTotalICMSTot":[["VBC","http://www.portalfiscal.inf.br/bpe vBC","TDec1302",false],["VICMS","http://www.portalfiscal.inf.br/bpe vICMS","TDec1302",false]],"TCIBS":[["VBC","http://www.portalfiscal.inf.br/bpe vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/bpe gIBSUF","TCIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/bpe gIBSMun","TCIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/bpe vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/bpe gCBS","TCIBSGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/bpe gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/bpe gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSGCBS":[["PCBS","http://www.portalfiscal.inf.br/bpe pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/bpe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/bpe gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/bpe gALCZFMCBS,omitempty","TALCZFMCBS",false],["VCBS","http://www.portalfiscal.inf.br/bpe vCBS","TDec1302RTC",false]],"TCIBSGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/bpe pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/bpe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/bpe gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/bpe vIBSMun","TDec1302RTC",false]],"TCIBSGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/bpe pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/bpe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/bpe gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/bpe vIBSUF","TDec1302RTC",false]],"TCIBSNFe":[["VBC","http://www.portalfiscal.inf.br/bpe vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/bpe gIBSUF","TCIBSNFeGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/bpe gIBSMun","TCIBSNFeGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/bpe vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/bpe gCBS","TCIBSNFeGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/bpe gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/bpe gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSNFeGCBS":[["PCBS","http://www.portalfiscal.inf.br/bpe pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/bpe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/bpe gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/bpe gALCZFMCBS,omitempty","TALCZFMCBSNFe",false],["VCBS","http://www.portalfiscal.inf.br/bpe vCBS","TDec1302RTC",false]],"TCIBSNFeGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/bpe pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/bpe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/bpe gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/bpe vIBSMun","TDec1302RTC",false]],"TCIBSNFeGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/bpe pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/bpe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/bpe gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/bpe vIBSUF","TDec1302RTC",false]],"TCompraGov":[["TpEnteGov","http://www.portalfiscal.inf.br/bpe tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/bpe pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/bpe tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/bpe refDFeAnt,omitempty","TChDFeRTC",true]],"TCompraGovReduzido":[["TpEnteGov","http://www.portalfiscal.inf.br/bpe tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/bpe pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/bpe tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/bpe refDFeAnt,omitempty","TChDFeRTC",true]],"TConsSitBPe":[["Versao","versao,attr","TVerConsSitBPe",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["XServ","http://www.portalfiscal.inf.br/bpe xServ","TServ",false],["ChBPe","http://www.portalfiscal.inf.br/bpe chBPe","TChDFe",false]],"TCredPres":[["PCredPres","http://www.portalfiscal.inf.br/bpe pCredPres","TDec030204RTC",false],["VCredPres","http://www.portalfiscal.inf.br/bpe vCredPres,omitempty","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/bpe vCredPresCondSus,omitempty","TDec1302RTC",false]],"TCredPresIBSZFM":[["CompetApur","http://www.portalfiscal.inf.br/bpe competApur","TCompetApur",false],["TpCredPresIBSZFM","http://www.portalfiscal.inf.br/bpe tpCredPresIBSZFM","TTpCredPresIBSZFM",false],["VCredPresIBSZFM","http://www.portalfiscal.inf.br/bpe vCredPresIBSZFM","TDec1302RTC",false]],"TCredPresOper":[["VBCCredPres","http://www.portalfiscal.inf.br/bpe vBCCredPres","TDec1302RTC",false],["CCredPres","http://www.portalfiscal.inf.br/bpe cCredPres","TcCredPres",false],["GIBSCredPres","http://www.portalfiscal.inf.br/bpe gIBSCredPres,omitempty","TCredPres",false],["GCBSCredPres","http://www.portalfiscal.inf.br/bpe gCBSCredPres,omitempty","TCredPres",false]],"TDevTrib":[["PDevTrib","http://www.portalfiscal.inf.br/bpe pDevTrib,omitempty","TDec030204RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/bpe vDevTrib","TDec1302RTC",false]],"TDif":[["PDif","http://www.portalfiscal.inf.br/bpe pDif","TDec030204RTC",false],["VDif","http://www.portalfiscal.inf.br/bpe vDif","TDec1302RTC",false]],"TEndeEmi":[["XLgr","http://www.portalfiscal.inf.br/bpe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/bpe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/bpe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/bpe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/bpe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/bpe xMun","string",false],["CEP","http://www.portalfiscal.inf.br/bpe CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/bpe UF","TUFSemEX",false],["Fone","http://www.portalfiscal.inf.br/bpe fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/bpe email,omitempty","TEmail",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/bpe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/bpe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/bpe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/bpe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/bpe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/bpe xMun","string",false],["CEP","http://www.portalfiscal.inf.br/bpe CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/bpe UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/bpe cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/bpe xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/bpe fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/bpe email,omitempty","TEmail",false]],"TEnviBPe":[["Versao","versao,attr","TVerBPe",false],["IDLote","http://www.portalfiscal.inf.br/bpe idLote","TIDLote",false],["BPe","http://www.portalfiscal.inf.br/bpe BPe","TBPe",false]],"TEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/bpe vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/bpe vCBSEstCred","TDec1302RTC",false]],"TEvento":[["Versao","versao,attr","TVerEvento",false],["InfEvento","http://www.portalfiscal.inf.br/bpe infEvento","TEventoInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TEventoInfEvento":[["ID","Id,attr","string",false],["COrgao","http://www.portalfiscal.inf.br/bpe cOrgao","TCOrgaoIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ","TCNPJ",false],["ChBPe","http://www.portalfiscal.inf.br/bpe chBPe","TChDFe",false],["DhEvento","http://www.portalfiscal.inf.br/bpe dhEvento","TDateTimeUTC",false],["TpEvento","http://www.portalfiscal.inf.br/bpe tpEvento","string",false],["NSeqEvento","http://www.portalfiscal.inf.br/bpe nSeqEvento","string",false],["DetEvento","http://www.portalfiscal.inf.br/bpe detEvento","TEventoInfEventoDetEvento",false]],"TEventoInfEventoDetEvento":[["VersaoEvento","versaoEvento,attr","string",false],["Any",",any","RawElement",true]],"TIBSCBSMonoTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/bpe vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/bpe gIBS,omitempty","TIBSCBSMonoTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/bpe gCBS,omitempty","TIBSCBSMonoTotGCBS",false],["GMono","http://www.portalfiscal.inf.br/bpe gMono,omitempty","TIBSCBSMonoTotGMono",false],["GEstornoCred","http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty","TIBSCBSMonoTotGEstornoCred",false]],"TIBSCBSMonoTotGCBS":[["VDif","http://www.portalfiscal.inf.br/bpe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/bpe vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/bpe vCBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/bpe vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/bpe vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/bpe vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/bpe vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/bpe gIBSUF","TIBSCBSMonoTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/bpe gIBSMun","TIBSCBSMonoTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/bpe vIBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/bpe vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/bpe vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/bpe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/bpe vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/bpe vIBSMun","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/bpe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/bpe vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/bpe vIBSUF","TDec1302RTC",false]],"TIBSCBSMonoTotGMono":[["VIBSMono","http://www.portalfiscal.inf.br/bpe vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/bpe vCBSMono","TDec1302RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/bpe vIBSMonoReten","TDec1302RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/bpe vCBSMonoReten","TDec1302RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/bpe vIBSMonoRet","TDec1302RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/bpe vCBSMonoRet","TDec1302RTC",false]],"TIBSCBSTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/bpe vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/bpe gIBS","TIBSCBSTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/bpe gCBS","TIBSCBSTotGCBS",false],["GTribSN","http://www.portalfiscal.inf.br/bpe gTribSN,omitempty","TIBSCBSTotGTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty","TIBSCBSTotGEstornoCred",false]],"TIBSCBSTotGCBS":[["VDif","http://www.portalfiscal.inf.br/bpe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/bpe vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/bpe vCBS","TDec1302RTC",false]],"TIBSCBSTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/bpe vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/bpe vCBSEstCred","TDec1302RTC",false]],"TIBSCBSTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/bpe gIBSUF","TIBSCBSTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/bpe gIBSMun","TIBSCBSTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/bpe vIBS","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/bpe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/bpe vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/bpe vIBSMun","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/bpe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/bpe vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/bpe vIBSUF","TDec1302RTC",false]],"TIBSCBSTotGTribSN":[["VIBSSN","http://www.portalfiscal.inf.br/bpe vIBSSN","TDec1302RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/bpe vCBSSN","TDec1302RTC",false]],"TIS":[["CSTIS","http://www.portalfiscal.inf.br/bpe CSTIS","TCST",false],["CClassTribIS","http://www.portalfiscal.inf.br/bpe cClassTribIS","TcClassTrib",false],["VBCIS","http://www.portalfiscal.inf.br/bpe vBCIS,omitempty","TDec1302RTC",false],["PIS","http://www.portalfiscal.inf.br/bpe pIS,omitempty","TDec030204RTC",false],["AdRemIS","http://www.portalfiscal.inf.br/bpe adRemIS,omitempty","TDec030204RTC",false],["UTrib","http://www.portalfiscal.inf.br/bpe uTrib,omitempty","string",false],["QTrib","http://www.portalfiscal.inf.br/bpe qTrib,omitempty","TDec1104OpRTC",false],["VIS","http://www.portalfiscal.inf.br/bpe vIS,omitempty","TDec1302RTC",false]],"TISTot":[["VIS","http://www.portalfiscal.inf.br/bpe vIS","TDec1302RTC",false]],"TImp":[["ICMS00","http://www.portalfiscal.inf.br/bpe ICMS00,omitempty","TImpICMS00",false],["ICMS20","http://www.portalfiscal.inf.br/bpe ICMS20,omitempty","TImpICMS20",false],["ICMS45","http://www.portalfiscal.inf.br/bpe ICMS45,omitempty","TImpICMS45",false],["ICMS90","http://www.portalfiscal.inf.br/bpe ICMS90,omitempty","TImpICMS90",false],["ICMSSN","http://www.portalfiscal.inf.br/bpe ICMSSN,omitempty","TImpICMSSN",false]],"TImpICMS00":[["CST","http://www.portalfiscal.inf.br/bpe CST","string",false],["VBC","http://www.portalfiscal.inf.br/bpe vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/bpe pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/bpe vICMS","TDec1302",false]],"TImpICMS20":[["CST","http://www.portalfiscal.inf.br/bpe CST","string",false],["PRedBC","http://www.portalfiscal.inf.br/bpe pRedBC","TDec0302Opc",false],["VBC","http://www.portalfiscal.inf.br/bpe vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/bpe pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/bpe vICMS","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/bpe vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/bpe cBenef,omitempty","string",false]],"TImpICMS45":[["CST","http://www.portalfiscal.inf.br/bpe CST","string",false],["VICMSDeson","http://www.portalfiscal.inf.br/bpe vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/bpe cBenef,omitempty","string",false]],"TImpICMS90":[["CST","http://www.portalfiscal.inf.br/bpe CST","string",false],["PRedBC","http://www.portalfiscal.inf.br/bpe pRedBC,omitempty","TDec0302Opc",false],["VBC","http://www.portalfiscal.inf.br/bpe vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/bpe pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/bpe vICMS","TDec1302",false],["VCred","http://www.portalfiscal.inf.br/bpe vCred,omitempty","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/bpe vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/bpe cBenef,omitempty","string",false]],"TImpICMSSN":[["CST","http://www.portalfiscal.inf.br/bpe CST","string",false],["IndSN","http://www.portalfiscal.inf.br/bpe indSN","string",false]],"TMonofasia":[["GMonoPadrao","http://www.portalfiscal.inf.br/bpe gMonoPadrao,omitempty","TMonofasiaGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/bpe gMonoReten,omitempty","TMonofasiaGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/bpe gMonoRet,omitempty","TMonofasiaGMonoRet",false],["GMonoDif","http://www.portalfiscal.inf.br/bpe gMonoDif,omitempty","TMonofasiaGMonoDif",false],["VTotIBSMonoItem","http://www.portalfiscal.inf.br/bpe vTotIBSMonoItem","TDec1302RTC",false],["VTotCBSMonoItem","http://www.portalfiscal.inf.br/bpe vTotCBSMonoItem","TDec1302RTC",false]],"TMonofasiaGMonoDif":[["PDifIBS","http://www.portalfiscal.inf.br/bpe pDifIBS","TDec030204RTC",false],["VIBSMonoDif","http://www.portalfiscal.inf.br/bpe vIBSMonoDif","TDec1302RTC",false],["PDifCBS","http://www.portalfiscal.inf.br/bpe pDifCBS","TDec030204RTC",false],["VCBSMonoDif","http://www.portalfiscal.inf.br/bpe vCBSMonoDif","TDec1302RTC",false]],"TMonofasiaGMonoPadrao":[["QBCMono","http://www.portalfiscal.inf.br/bpe qBCMono","TDec1104RTC",false],["AdRemIBS","http://www.portalfiscal.inf.br/bpe adRemIBS","TDec030204RTC",false],["AdRemCBS","http://www.portalfiscal.inf.br/bpe adRemCBS","TDec030204RTC",false],["VIBSMono","http://www.portalfiscal.inf.br/bpe vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/bpe vCBSMono","TDec1302RTC",false]],"TMonofasiaGMonoRet":[["QBCMonoRet","http://www.portalfiscal.inf.br/bpe qBCMonoRet","TDec1104RTC",false],["AdRemIBSRet","http://www.portalfiscal.inf.br/bpe adRemIBSRet","TDec030204RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/bpe vIBSMonoRet","TDec1302RTC",false],["AdRemCBSRet","http://www.portalfiscal.inf.br/bpe adRemCBSRet","TDec030204RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/bpe vCBSMonoRet","TDec1302RTC",false]],"TMonofasiaGMonoReten":[["QBCMonoReten","http://www.portalfiscal.inf.br/bpe qBCMonoReten","TDec1104RTC",false],["AdRemIBSReten","http://www.portalfiscal.inf.br/bpe adRemIBSReten","TDec030204RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/bpe vIBSMonoReten","TDec1302RTC",false],["AdRemCBSReten","http://www.portalfiscal.inf.br/bpe adRemCBSReten","TDec030204RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/bpe vCBSMonoReten","TDec1302RTC",false]],"TPagRef":[["RefDFe","http://www.portalfiscal.inf.br/bpe refDFe,omitempty","TChDFeRTC",true]],"TPagamentoRTC":[["NPag","nPag,attr","string",false],["IDTransacao","idTransacao,attr","string",false],["TpMeioPgto","http://www.portalfiscal.inf.br/bpe tpMeioPgto","string",false],["CNPJReceb","http://www.portalfiscal.inf.br/bpe CNPJReceb","TCNPJRTC",false],["CNPJBasePSP","http://www.portalfiscal.inf.br/bpe CNPJBasePSP","TCNPJBaseRTC",false]],"TProcEvento":[["Versao","versao,attr","TVerEvento",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","TDateTimeUTC",false],["EventoBPe","http://www.portalfiscal.inf.br/bpe eventoBPe","TEvento",false],["RetEventoBPe","http://www.portalfiscal.inf.br/bpe retEventoBPe","TRetEvento",false]],"TProtBPe":[["Versao","versao,attr","TVerBPe",false],["InfProt","http://www.portalfiscal.inf.br/bpe infProt","TProtBPeInfProt",false],["InfFisco","http://www.portalfiscal.inf.br/bpe infFisco,omitempty","TProtBPeInfFisco",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtBPeInfFisco":[["CMsg","http://www.portalfiscal.inf.br/bpe cMsg","string",false],["XMsg","http://www.portalfiscal.inf.br/bpe xMsg","TMotivo",false]],"TProtBPeInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/bpe verAplic","TVerAplic",false],["ChBPe","http://www.portalfiscal.inf.br/bpe chBPe","TChDFe",false],["DhRecbto","http://www.portalfiscal.inf.br/bpe dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/bpe nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/bpe digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/bpe cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/bpe xMotivo","TMotivo",false]],"TRed":[["PRedAliq","http://www.portalfiscal.inf.br/bpe pRedAliq","TDec030204RTC",false],["PAliqEfet","http://www.portalfiscal.inf.br/bpe pAliqEfet","TDec030204RTC",false]],"TRespTec":[["CNPJ","http://www.portalfiscal.inf.br/bpe CNPJ","TCNPJ",false],["XContato","http://www.portalfiscal.inf.br/bpe xContato","string",false],["Email","http://www.portalfiscal.inf.br/bpe email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/bpe fone","string",false],["IDCSRT","http://www.portalfiscal.inf.br/bpe idCSRT,omitempty","string",false],["HashCSRT","http://www.portalfiscal.inf.br/bpe hashCSRT,omitempty","string",false]],"TRetBPe":[["Versao","versao,attr","TVerBPe",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/bpe cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/bpe verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/bpe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/bpe xMotivo","TMotivo",false],["ProtBPe","http://www.portalfiscal.inf.br/bpe protBPe,omitempty","TProtBPe",false]],"TRetConsSitBPe":[["Versao","versao,attr","TVerConsSitBPe",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/bpe verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/bpe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/bpe xMotivo","TMotivo",false],["CUF","http://www.portalfiscal.inf.br/bpe cUF","TCodUFIBGE",false],["ProtBPe","http://www.portalfiscal.inf.br/bpe protBPe,omitempty","TProtBPe",true],["ProcEventoBPe","http://www.portalfiscal.inf.br/bpe procEventoBPe,omitempty","TProcEvento",true]],"TRetEvento":[["Versao","versao,attr","string",false],["InfEvento","http://www.portalfiscal.inf.br/bpe infEvento","TRetEventoInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TRetEventoInfEvento":[["ID","Id,attr,omitempty","string",false],["TpAmb","http://www.portalfiscal.inf.br/bpe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/bpe verAplic","TVerAplic",false],["COrgao","http://www.portalfiscal.inf.br/bpe cOrgao","TCOrgaoIBGE",false],["CStat","http://www.portalfiscal.inf.br/bpe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/bpe xMotivo","TMotivo",false],["ChBPe","http://www.portalfiscal.inf.br/bpe chBPe,omitempty","TChDFe",false],["TpEvento","http://www.portalfiscal.inf.br/bpe tpEvento,omitempty","string",false],["XEvento","http://www.portalfiscal.inf.br/bpe xEvento,omitempty","string",false],["NSeqEvento","http://www.portalfiscal.inf.br/bpe nSeqEvento,omitempty","string",false],["DhRegEvento","http://www.portalfiscal.inf.br/bpe dhRegEvento,omitempty","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/bpe nProt,omitempty","TProt",false]],"TTotalSN":[["VRBSNTot","http://www.portalfiscal.inf.br/bpe vRBSNTot","TDec1302RTC",false],["VIBSSNTot","http://www.portalfiscal.inf.br/bpe vIBSSNTot,omitempty","TDec1302RTC",false],["VIBSSNtotPendSusp","http://www.portalfiscal.inf.br/bpe vIBSSNtotPendSusp,omitempty","TDec1302RTC",false],["VCBSSNTot","http://www.portalfiscal.inf.br/bpe vCBSSNTot,omitempty","TDec1302RTC",false],["VCBSSNtotPendSusp","http://www.portalfiscal.inf.br/bpe vCBSSNtotPendSusp,omitempty","TDec1302RTC",false]],"TTransfCred":[["VIBS","http://www.portalfiscal.inf.br/bpe vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/bpe vCBS","TDec1302RTC",false]],"TTribBPe":[["CST","http://www.portalfiscal.inf.br/bpe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/bpe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/bpe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/bpe gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty","TEstornoCred",false]],"TTribCTe":[["CST","http://www.portalfiscal.inf.br/bpe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/bpe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/bpe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/bpe gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty","TEstornoCred",false]],"TTribCompraGov":[["PAliqIBSUF","http://www.portalfiscal.inf.br/bpe pAliqIBSUF","TDec030204RTC",false],["VTribIBSUF","http://www.portalfiscal.inf.br/bpe vTribIBSUF","TDec1302RTC",false],["PAliqIBSMun","http://www.portalfiscal.inf.br/bpe pAliqIBSMun","TDec030204RTC",false],["VTribIBSMun","http://www.portalfiscal.inf.br/bpe vTribIBSMun","TDec1302RTC",false],["PAliqCBS","http://www.portalfiscal.inf.br/bpe pAliqCBS","TDec030204RTC",false],["VTribCBS","http://www.portalfiscal.inf.br/bpe vTribCBS","TDec1302RTC",false]],"TTribItemSN":[["NItem","nItem,attr","string",false],["VRBSNItem","http://www.portalfiscal.inf.br/bpe vRBSNItem","TDec1302RTC",false],["TpRBSN","http://www.portalfiscal.inf.br/bpe tpRBSN","TRBSN",false],["PIBSSN","http://www.portalfiscal.inf.br/bpe pIBSSN,omitempty","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/bpe vIBSSN,omitempty","TDec1302RTC",false],["PCBSSN","http://www.portalfiscal.inf.br/bpe pCBSSN,omitempty","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/bpe vCBSSN,omitempty","TDec1302RTC",false],["VIBSPendSusp","http://www.portalfiscal.inf.br/bpe vIBSPendSusp,omitempty","TDec1302RTC",false],["VCBSPendSusp","http://www.portalfiscal.inf.br/bpe vCBSPendSusp,omitempty","TDec1302RTC",false]],"TTribNF3e":[["CST","http://www.portalfiscal.inf.br/bpe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/bpe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/bpe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFAg":[["CST","http://www.portalfiscal.inf.br/bpe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/bpe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/bpe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/bpe gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFCe":[["CST","http://www.portalfiscal.inf.br/bpe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/bpe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/bpe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/bpe gIBSCBSMono,omitempty","TMonofasia",false]],"TTribNFCom":[["CST","http://www.portalfiscal.inf.br/bpe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/bpe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/bpe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/bpe gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFGas":[["CST","http://www.portalfiscal.inf.br/bpe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/bpe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/bpe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFe":[["CST","http://www.portalfiscal.inf.br/bpe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/bpe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/bpe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/bpe gIBSCBSMono,omitempty","TMonofasia",false],["GTransfCred","http://www.portalfiscal.inf.br/bpe gTransfCred,omitempty","TTransfCred",false],["GAjusteCompet","http://www.portalfiscal.inf.br/bpe gAjusteCompet,omitempty","TAjusteCompet",false],["GEstornoCred","http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty","TEstornoCred",false],["GCredPresOper","http://www.portalfiscal.inf.br/bpe gCredPresOper,omitempty","TCredPresOper",false],["GCredPresIBSZFM","http://www.portalfiscal.inf.br/bpe gCredPresIBSZFM,omitempty","TCredPresIBSZFM",false]],"TTribRegular":[["CSTReg","http://www.portalfiscal.inf.br/bpe CSTReg","TCST",false],["CClassTribReg","http://www.portalfiscal.inf.br/bpe cClassTribReg","TcClassTrib",false],["PAliqEfetRegIBSUF","http://www.portalfiscal.inf.br/bpe pAliqEfetRegIBSUF","TDec030204RTC",false],["VTribRegIBSUF","http://www.portalfiscal.inf.br/bpe vTribRegIBSUF","TDec1302RTC",false],["PAliqEfetRegIBSMun","http://www.portalfiscal.inf.br/bpe pAliqEfetRegIBSMun","TDec030204RTC",false],["VTribRegIBSMun","http://www.portalfiscal.inf.br/bpe vTribRegIBSMun","TDec1302RTC",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/bpe pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/bpe vTribRegCBS","TDec1302RTC",false]],"TTribSN":[["GIBSSN","http://www.portalfiscal.inf.br/bpe gIBSSN,omitempty","TTribSNGIBSSN",false],["GCBSSN","http://www.portalfiscal.inf.br/bpe gCBSSN,omitempty","TTribSNGCBSSN",false]],"TTribSNGCBSSN":[["PCBSSN","http://www.portalfiscal.inf.br/bpe pCBSSN","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/bpe vCBSSN","TDec1302RTC",false]],"TTribSNGIBSSN":[["PIBSSN","http://www.portalfiscal.inf.br/bpe pIBSSN","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/bpe vIBSSN","TDec1302RTC",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
