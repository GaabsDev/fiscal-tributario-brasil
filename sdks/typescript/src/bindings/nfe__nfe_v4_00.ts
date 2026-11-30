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
export type TCListServ = string;
export type TCOrgaoIBGE = string;
export type TCST = string;
export type TChDFeRTC = string;
export type TChNFe = string;
export type TCNPJ = string;
export type TCNPJBaseRTC = string;
export type TCNPJOpc = string;
export type TCNPJRTC = string;
export type TCNPJVar = string;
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
export interface TConsReciNFe {
    Versao: TVerNFe;
    TpAmb: TAmb;
    NRec: TRec;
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
export type TDec0104v = string;
export type TDec0204v = string;
export type TDec0302Max100 = string;
export type TDec030204RTC = string;
export type TDec0302a04 = string;
export type TDec0302a04Max100 = string;
export type TDec0302a04Opc = string;
export type TDec0304Max100 = string;
export type TDec03v00a04Max100Opc = string;
export type TDec0803v = string;
export type TDec1104 = string;
export type TDec1104OpRTC = string;
export type TDec1104Opc = string;
export type TDec1104v = string;
export type TDec1110v = string;
export type TDec1203 = string;
export type TDec1204 = string;
export type TDec1204Opc = string;
export type TDec1204temperatura = string;
export type TDec1204v = string;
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
export interface TEnderEmi {
    XLgr: string;
    Nro: string;
    XCpl?: string;
    XBairro: string;
    CMun: TCodMunIBGE;
    XMun: string;
    UF: TUFEmi;
    CEP: string;
    CPais?: string;
    XPais?: string;
    Fone?: string;
}
export interface TEndereco {
    XLgr: string;
    Nro: string;
    XCpl?: string;
    XBairro: string;
    CMun: TCodMunIBGE;
    XMun: string;
    UF: TUF;
    CEP?: string;
    CPais?: string;
    XPais?: string;
    Fone?: string;
}
export type TEnteGov = string;
export interface TEnviNFe {
    Versao: TVerNFe;
    IDLote: TIDLote;
    IndSinc: string;
    NFe: ReadonlyArray<TNFe>;
}
export interface TEstornoCred {
    VIBSEstCred: TDec1302RTC;
    VCBSEstCred: TDec1302RTC;
}
export type TFinNFe = string;
export type TGuid = string;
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
export interface TIBSCBSMonoTotGTribSN {
    VIBSSN: TDec1302RTC;
    VCBSSN: TDec1302RTC;
}
export interface TIBSCBSMonoTot {
    VBCIBSCBS: TDec1302RTC;
    GIBS?: TIBSCBSMonoTotGIBS;
    GCBS?: TIBSCBSMonoTotGCBS;
    GMono?: TIBSCBSMonoTotGMono;
    GEstornoCred?: TIBSCBSMonoTotGEstornoCred;
    GTribSN?: TIBSCBSMonoTotGTribSN;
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
export interface TIBSCBSTotGEstornoCred {
    VIBSEstCred: TDec1302RTC;
    VCBSEstCred: TDec1302RTC;
}
export interface TIBSCBSTot {
    VBCIBSCBS: TDec1302RTC;
    GIBS: TIBSCBSTotGIBS;
    GCBS: TIBSCBSTotGCBS;
    GEstornoCred?: TIBSCBSTotGEstornoCred;
}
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
export type TIeDestNaoIsento = string;
export type TIeST = string;
export type TIndDoacao = string;
export interface TInfRespTec {
    CNPJ: TCNPJOpc;
    XContato: string;
    Email: string;
    Fone: string;
    IDCSRT?: string;
    HashCSRT?: string;
}
export interface TIPIIPITrib {
    CST: string;
    VBC?: TDec1302;
    PIPI?: TDec0302a04;
    QUnid?: TDec1204v;
    VUnid?: TDec1104;
    VIPI: TDec1302;
}
export interface TIPIIPINT {
    CST: string;
}
export interface TIPI {
    CNPJProd?: TCNPJ;
    CSelo?: string;
    QSelo?: string;
    CEnq: string;
    IPITrib?: TIPIIPITrib;
    IPINT?: TIPIIPINT;
}
export type TJust = string;
export interface TLocal {
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    XNome?: string;
    XLgr: string;
    Nro: string;
    XCpl?: string;
    XBairro: string;
    CMun: TCodMunIBGE;
    XMun: string;
    UF: TUF;
    CEP?: string;
    CPais?: string;
    XPais?: string;
    Fone?: string;
    Email?: string;
    IE?: TIe;
}
export type TMed = string;
export type TMod = string;
export interface TMonofasiaGIBSMonoAdRemGMonoPadrao {
    QBCMono: TDec1104RTC;
    AdRemIBS: TDec030204RTC;
    VIBSMono: TDec1302RTC;
}
export interface TMonofasiaGIBSMonoAdRemGMonoReten {
    QBCMonoReten: TDec1104RTC;
    AdRemIBSReten: TDec030204RTC;
    VIBSMonoReten: TDec1302RTC;
}
export interface TMonofasiaGIBSMonoAdRemGMonoRet {
    VIBSMonoRet: TDec1302RTC;
}
export interface TMonofasiaGIBSMonoAdRemGpBioDiferenca {
    QBCBioComb: TDec1104RTC;
    VIBSDiferenca: TDec1302RTC;
}
export interface TMonofasiaGIBSMonoAdRem {
    GMonoPadrao?: TMonofasiaGIBSMonoAdRemGMonoPadrao;
    GMonoReten?: TMonofasiaGIBSMonoAdRemGMonoReten;
    GMonoRet?: TMonofasiaGIBSMonoAdRemGMonoRet;
    GpBioDiferenca?: TMonofasiaGIBSMonoAdRemGpBioDiferenca;
}
export interface TMonofasiaGIBSMonoAdValoremGMonoPadrao {
    VBCMono: TDec1302RTC;
    PAliqMonoUF: TDec030204RTC;
    VIBSMonoUF: TDec1302RTC;
    PAliqMonoMun: TDec030204RTC;
    VIBSMonoMun: TDec1302RTC;
    VIBSMono: TDec1302RTC;
}
export interface TMonofasiaGIBSMonoAdValoremGMonoReten {
    VBCMonoReten: TDec1302RTC;
    PAliqMonoReten: TDec030204RTC;
    VIBSMonoReten: TDec1302RTC;
}
export interface TMonofasiaGIBSMonoAdValoremGMonoRet {
    VIBSMonoRet: TDec1302RTC;
}
export interface TMonofasiaGIBSMonoAdValoremGpBioDiferenca {
    QBCBioComb: TDec1104RTC;
    VIBSDiferenca: TDec1302RTC;
}
export interface TMonofasiaGIBSMonoAdValorem {
    GMonoPadrao?: TMonofasiaGIBSMonoAdValoremGMonoPadrao;
    GMonoReten?: TMonofasiaGIBSMonoAdValoremGMonoReten;
    GMonoRet?: TMonofasiaGIBSMonoAdValoremGMonoRet;
    GpBioDiferenca?: TMonofasiaGIBSMonoAdValoremGpBioDiferenca;
}
export interface TMonofasiaGCBSMonoAdRemGMonoPadrao {
    QBCMono: TDec1104RTC;
    AdRemCBS: TDec030204RTC;
    VCBSMono: TDec1302RTC;
}
export interface TMonofasiaGCBSMonoAdRemGMonoReten {
    QBCMonoReten: TDec1104RTC;
    AdRemCBSReten: TDec030204RTC;
    VCBSMonoReten: TDec1302RTC;
}
export interface TMonofasiaGCBSMonoAdRemGMonoRet {
    VCBSMonoRet: TDec1302RTC;
}
export interface TMonofasiaGCBSMonoAdRemGpBioDiferenca {
    QBCBioComb: TDec1104RTC;
    VCBSDiferenca: TDec1302RTC;
}
export interface TMonofasiaGCBSMonoAdRem {
    GMonoPadrao?: TMonofasiaGCBSMonoAdRemGMonoPadrao;
    GMonoReten?: TMonofasiaGCBSMonoAdRemGMonoReten;
    GMonoRet?: TMonofasiaGCBSMonoAdRemGMonoRet;
    GpBioDiferenca?: TMonofasiaGCBSMonoAdRemGpBioDiferenca;
}
export interface TMonofasiaGCBSMonoAdValoremGMonoPadrao {
    VBCMono: TDec1302RTC;
    PAliqMonoCBS: TDec030204RTC;
    VCBSMono: TDec1302RTC;
}
export interface TMonofasiaGCBSMonoAdValoremGMonoReten {
    VBCMonoReten: TDec1302RTC;
    PAliqMonoReten: TDec030204RTC;
    VCBSMonoReten: TDec1302RTC;
}
export interface TMonofasiaGCBSMonoAdValoremGMonoRet {
    VCBSMonoRet: TDec1302RTC;
}
export interface TMonofasiaGCBSMonoAdValoremGpBioDiferenca {
    QBCBioComb: TDec1104RTC;
    VCBSDiferenca: TDec1302RTC;
}
export interface TMonofasiaGCBSMonoAdValorem {
    GMonoPadrao?: TMonofasiaGCBSMonoAdValoremGMonoPadrao;
    GMonoReten?: TMonofasiaGCBSMonoAdValoremGMonoReten;
    GMonoRet?: TMonofasiaGCBSMonoAdValoremGMonoRet;
    GpBioDiferenca?: TMonofasiaGCBSMonoAdValoremGpBioDiferenca;
}
export interface TMonofasia {
    GIBSMonoAdRem?: TMonofasiaGIBSMonoAdRem;
    GIBSMonoAdValorem?: TMonofasiaGIBSMonoAdValorem;
    GCBSMonoAdRem?: TMonofasiaGCBSMonoAdRem;
    GCBSMonoAdValorem?: TMonofasiaGCBSMonoAdValorem;
    VTotIBSMonoItem: TDec1302RTC;
    VTotCBSMonoItem: TDec1302RTC;
}
export type TMotivo = string;
export type TNF = string;
export interface TNFeInfNFeIdeNFrefRefNF {
    CUF: TCodUFIBGE;
    AAMM: string;
    CNPJ: TCNPJ;
    Mod: string;
    Serie: TSerie;
    NNF: TNF;
}
export interface TNFeInfNFeIdeNFrefRefNFP {
    CUF: TCodUFIBGE;
    AAMM: string;
    CNPJ?: TCNPJ;
    CPF?: TCPF;
    IE: TIeDest;
    Mod: string;
    Serie: TSerie;
    NNF: TNF;
}
export interface TNFeInfNFeIdeNFrefRefECF {
    Mod: string;
    NECF: string;
    NCOO: string;
}
export interface TNFeInfNFeIdeNFref {
    RefNFe?: TChNFe;
    RefNFeSig?: TChNFe;
    RefNF?: TNFeInfNFeIdeNFrefRefNF;
    RefNFP?: TNFeInfNFeIdeNFrefRefNFP;
    RefCTe?: TChNFe;
    RefECF?: TNFeInfNFeIdeNFrefRefECF;
}
export interface TNFeInfNFeIdeGPagAntecipado {
    RefNFe: ReadonlyArray<TChNFe>;
}
export interface TNFeInfNFeIde {
    CUF: TCodUFIBGE;
    CNF: string;
    NatOp: string;
    Mod: TMod;
    Serie: TSerie;
    NNF: TNF;
    DhEmi: TDateTimeUTC;
    DhSaiEnt?: TDateTimeUTC;
    DPrevEntrega?: TData;
    TpNF: string;
    IDDest: string;
    CMunFG: TCodMunIBGE;
    CMunFGIBS?: TCodMunIBGE;
    TpImp: string;
    TpEmis: string;
    CDV: string;
    TpAmb: TAmb;
    FinNFe: TFinNFe;
    TpNFDebito?: TTpNFDebito;
    TpNFCredito?: TTpNFCredito;
    IndFinal: string;
    IndPres: string;
    IndIntermed?: string;
    CIndOp?: string;
    ProcEmi: TProcEmi;
    VerProc: string;
    DhCont?: TDateTimeUTC;
    XJust?: string;
    NFref: ReadonlyArray<TNFeInfNFeIdeNFref>;
    GCompraGov?: TCompraGov;
    GPagAntecipado?: TNFeInfNFeIdeGPagAntecipado;
}
export interface TNFeInfNFeEmit {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
    XNome: string;
    XFant?: string;
    EnderEmit: TEnderEmi;
    IE?: TIe;
    IEST?: TIeST;
    IM?: string;
    CNAE?: string;
    CRT: string;
    TpRegimeIBSCBS?: string;
    ISUFEmit?: string;
}
export interface TNFeInfNFeAvulsa {
    CNPJ: TCNPJ;
    XOrgao: string;
    Matr: string;
    XAgente: string;
    Fone?: string;
    UF: TUFEmi;
    NDAR?: string;
    DEmi?: TData;
    VDAR?: TDec1302;
    RepEmi: string;
    DPag?: TData;
}
export interface TNFeInfNFeDest {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
    IDEstrangeiro?: string;
    XNome?: string;
    EnderDest?: TEndereco;
    IndIEDest: string;
    IE?: TIeDestNaoIsento;
    ISUF?: string;
    IM?: string;
    Email?: string;
}
export interface TNFeInfNFeAutXML {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
}
export interface TNFeInfNFeDetProdGCred {
    CCredPresumido: string;
    PCredPresumido: TDec0302a04;
    VCredPresumido: TDec1302;
}
export interface TNFeInfNFeDetProdDIAdi {
    NAdicao?: string;
    NSeqAdic: string;
    CFabricante: string;
    VDescDI?: TDec1302Opc;
    NDraw?: string;
}
export interface TNFeInfNFeDetProdDI {
    NDI: string;
    DDI: TData;
    XLocDesemb: string;
    UFDesemb: TUFEmi;
    DDesemb: TData;
    TpViaTransp: string;
    VAFRMM?: TDec1302;
    TpIntermedio: string;
    CNPJ?: TCNPJ;
    CPF?: TCPF;
    UFTerceiro?: TUFEmi;
    CExportador: string;
    Adi: ReadonlyArray<TNFeInfNFeDetProdDIAdi>;
}
export interface TNFeInfNFeDetProdDetExportExportInd {
    NRE: string;
    ChNFe: TChNFe;
    QExport: TDec1104v;
}
export interface TNFeInfNFeDetProdDetExport {
    NDraw?: string;
    ExportInd?: TNFeInfNFeDetProdDetExportExportInd;
}
export interface TNFeInfNFeDetProdRastro {
    NLote: string;
    QLote: TDec0803v;
    DFab: TData;
    DVal: TData;
    CAgreg?: string;
}
export interface TNFeInfNFeDetProdInfProdNFF {
    CProdFisco: string;
    COperNFF: string;
}
export interface TNFeInfNFeDetProdInfProdEmb {
    XEmb: string;
    QVolEmb: TDec0803v;
    UEmb: string;
}
export interface TNFeInfNFeDetProdVeicProd {
    TpOp: string;
    Chassi: string;
    CCor: string;
    XCor: string;
    Pot: string;
    Cilin: string;
    PesoL: string;
    PesoB: string;
    NSerie: string;
    TpComb: string;
    NMotor: string;
    CMT: string;
    Dist: string;
    AnoMod: string;
    AnoFab: string;
    TpPint: string;
    TpVeic: string;
    EspVeic: string;
    VIN: string;
    CondVeic: string;
    CMod: string;
    CCorDENATRAN: string;
    Lota: string;
    TpRest: string;
}
export interface TNFeInfNFeDetProdMed {
    CProdANVISA: string;
    XMotivoIsencao?: string;
    VPMC: TDec1302;
}
export interface TNFeInfNFeDetProdArma {
    TpArma: string;
    NSerie: string;
    NCano: string;
    Descr: string;
}
export interface TNFeInfNFeDetProdCombCIDE {
    QBCProd: TDec1204v;
    VAliqProd: TDec1104;
    VCIDE: TDec1302;
}
export interface TNFeInfNFeDetProdCombEncerrante {
    NBico: string;
    NBomba?: string;
    NTanque: string;
    VEncIni: TDec1203;
    VEncFin: TDec1203;
}
export interface TNFeInfNFeDetProdCombOrigComb {
    IndImport: string;
    CUFOrig: TCodUFIBGE;
    POrig: TDec03v00a04Max100Opc;
}
export interface TNFeInfNFeDetProdComb {
    CProdANP: string;
    DescANP: string;
    PGLP?: TDec0302a04Max100;
    PGNn?: TDec0302a04Max100;
    PGNi?: TDec0302a04Max100;
    VPart?: TDec1302;
    CODIF?: string;
    QTemp?: TDec1204temperatura;
    UFCons: TUF;
    CIDE?: TNFeInfNFeDetProdCombCIDE;
    Encerrante?: TNFeInfNFeDetProdCombEncerrante;
    PBio?: TDec03v00a04Max100Opc;
    OrigComb: ReadonlyArray<TNFeInfNFeDetProdCombOrigComb>;
}
export interface TNFeInfNFeDetProd {
    CProd: string;
    CEAN: string;
    CBarra?: string;
    XProd: string;
    NCM: string;
    NVE: ReadonlyArray<string>;
    CEST?: string;
    IndEscala?: string;
    CNPJFab?: TCNPJ;
    CBenef?: string;
    GCred: ReadonlyArray<TNFeInfNFeDetProdGCred>;
    TpCredPresIBSZFM?: TTpCredPresIBSZFM;
    EXTIPI?: string;
    CFOP: string;
    UCom: string;
    QCom: TDec1104v;
    VUnCom: TDec1110v;
    VProd: TDec1302;
    VUnComLiq?: TDec1110v;
    VProdLiq?: TDec1302;
    CEANTrib: string;
    CBarraTrib?: string;
    UTrib: string;
    QTrib: TDec1104v;
    VUnTrib: TDec1110v;
    VFrete?: TDec1302Opc;
    VSeg?: TDec1302Opc;
    VDesc?: TDec1302Opc;
    VOutro?: TDec1302Opc;
    IndTot: string;
    IndBemMovelUsado?: string;
    CAtivSN?: string;
    DI: ReadonlyArray<TNFeInfNFeDetProdDI>;
    DetExport: ReadonlyArray<TNFeInfNFeDetProdDetExport>;
    XPed?: string;
    NItemPed?: string;
    NFCI?: TGuid;
    Rastro: ReadonlyArray<TNFeInfNFeDetProdRastro>;
    InfProdNFF?: TNFeInfNFeDetProdInfProdNFF;
    InfProdEmb?: TNFeInfNFeDetProdInfProdEmb;
    VeicProd?: TNFeInfNFeDetProdVeicProd;
    Med?: TNFeInfNFeDetProdMed;
    Arma: ReadonlyArray<TNFeInfNFeDetProdArma>;
    Comb?: TNFeInfNFeDetProdComb;
    NRECOPI?: string;
}
export interface TNFeInfNFeDetImposto {
    InnerXML: string;
}
export interface TNFeInfNFeDetImpostoDevolIPI {
    VIPIDevol: TDec1302;
}
export interface TNFeInfNFeDetImpostoDevol {
    PDevol: TDec0302Max100;
    IPI: TNFeInfNFeDetImpostoDevolIPI;
}
export interface TNFeInfNFeDetObsItemObsCont {
    XCampo: string;
    XTexto: string;
}
export interface TNFeInfNFeDetObsItemObsFisco {
    XCampo: string;
    XTexto: string;
}
export interface TNFeInfNFeDetObsItem {
    ObsCont?: TNFeInfNFeDetObsItemObsCont;
    ObsFisco?: TNFeInfNFeDetObsItemObsFisco;
}
export interface TNFeInfNFeDetDFeReferenciado {
    ChaveAcesso: TChNFe;
    NItem?: string;
}
export interface TNFeInfNFeDet {
    NItem: string;
    Prod: TNFeInfNFeDetProd;
    Imposto: TNFeInfNFeDetImposto;
    ImpostoDevol?: TNFeInfNFeDetImpostoDevol;
    InfAdProd?: string;
    ObsItem?: TNFeInfNFeDetObsItem;
    VItem?: TDec1302;
    DFeReferenciado?: TNFeInfNFeDetDFeReferenciado;
}
export interface TNFeInfNFeTotalICMSTot {
    VBC: TDec1302;
    VICMS: TDec1302;
    VICMSDeson: TDec1302;
    VFCPUFDest?: TDec1302;
    VICMSUFDest?: TDec1302;
    VICMSUFRemet?: TDec1302;
    VFCP: TDec1302;
    VBCST: TDec1302;
    VST: TDec1302;
    VFCPST: TDec1302;
    VFCPSTRet: TDec1302;
    QBCMono?: TDec1302;
    VICMSMono?: TDec1302;
    QBCMonoReten?: TDec1302;
    VICMSMonoReten?: TDec1302;
    QBCMonoRet?: TDec1302;
    VICMSMonoRet?: TDec1302;
    VProd: TDec1302;
    VFrete: TDec1302;
    VSeg: TDec1302;
    VDesc: TDec1302;
    VII: TDec1302;
    VIPI: TDec1302;
    VIPIDevol: TDec1302;
    VPIS: TDec1302;
    VCOFINS: TDec1302;
    VOutro: TDec1302;
    VNF: TDec1302;
    VTotTrib?: TDec1302;
}
export interface TNFeInfNFeTotalISSQNtot {
    VServ?: TDec1302Opc;
    VBC?: TDec1302Opc;
    VISS?: TDec1302Opc;
    VPIS?: TDec1302Opc;
    VCOFINS?: TDec1302Opc;
    DCompet: TData;
    VDeducao?: TDec1302Opc;
    VOutro?: TDec1302Opc;
    VDescIncond?: TDec1302Opc;
    VDescCond?: TDec1302Opc;
    VISSRet?: TDec1302Opc;
    CRegTrib?: string;
}
export interface TNFeInfNFeTotalRetTrib {
    VRetPIS?: TDec1302Opc;
    VRetCOFINS?: TDec1302Opc;
    VRetCSLL?: TDec1302Opc;
    VBCIRRF?: TDec1302Opc;
    VIRRF?: TDec1302Opc;
    VBCRetPrev?: TDec1302Opc;
    VRetPrev?: TDec1302Opc;
}
export interface TNFeInfNFeTotal {
    VProdLiqTot?: TDec1302;
    ICMSTot: TNFeInfNFeTotalICMSTot;
    ISSQNtot?: TNFeInfNFeTotalISSQNtot;
    RetTrib?: TNFeInfNFeTotalRetTrib;
    ISTot?: TISTot;
    IBSCBSTot?: TIBSCBSMonoTot;
    VNFTot?: TDec1302;
}
export interface TNFeInfNFeTranspTransporta {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
    XNome?: string;
    IE?: TIeDest;
    XEnder?: string;
    XMun?: string;
    UF?: TUF;
}
export interface TNFeInfNFeTranspRetTransp {
    VServ: TDec1302;
    VBCRet: TDec1302;
    PICMSRet: TDec0302a04;
    VICMSRet: TDec1302;
    CFOP: string;
    CMunFG: TCodMunIBGE;
}
export interface TNFeInfNFeTranspVolLacres {
    NLacre: string;
}
export interface TNFeInfNFeTranspVol {
    QVol?: string;
    Esp?: string;
    Marca?: string;
    NVol?: string;
    PesoL?: TDec1203;
    PesoB?: TDec1203;
    Lacres: ReadonlyArray<TNFeInfNFeTranspVolLacres>;
}
export interface TNFeInfNFeTransp {
    ModFrete: string;
    Transporta?: TNFeInfNFeTranspTransporta;
    RetTransp?: TNFeInfNFeTranspRetTransp;
    VeicTransp?: TVeiculo;
    Reboque: ReadonlyArray<TVeiculo>;
    Vagao?: string;
    Balsa?: string;
    Vol: ReadonlyArray<TNFeInfNFeTranspVol>;
}
export interface TNFeInfNFeCobrFat {
    NFat?: string;
    VOrig?: TDec1302;
    VDesc?: TDec1302;
    VLiq?: TDec1302;
}
export interface TNFeInfNFeCobrDup {
    NDup?: string;
    DVenc?: TData;
    VDup: TDec1302Opc;
}
export interface TNFeInfNFeCobr {
    Fat?: TNFeInfNFeCobrFat;
    Dup: ReadonlyArray<TNFeInfNFeCobrDup>;
}
export interface TNFeInfNFePagDetPagCard {
    TpIntegra: string;
    CNPJ?: TCNPJ;
    TBand?: string;
    CAut?: string;
    CNPJReceb?: TCNPJ;
    IDTermPag?: string;
}
export interface TNFeInfNFePagDetPag {
    IndPag?: string;
    TPag: string;
    XPag?: string;
    VPag: TDec1302;
    DPag?: TData;
    CNPJPag?: TCNPJ;
    UFPag?: TUFEmi;
    Card?: TNFeInfNFePagDetPagCard;
}
export interface TNFeInfNFePag {
    DetPag: ReadonlyArray<TNFeInfNFePagDetPag>;
    VTroco?: TDec1302;
}
export interface TNFeInfNFeInfIntermed {
    CNPJ: TCNPJ;
    IDCadIntTran: string;
}
export interface TNFeInfNFeInfAdicObsCont {
    XCampo: string;
    XTexto: string;
}
export interface TNFeInfNFeInfAdicObsFisco {
    XCampo: string;
    XTexto: string;
}
export interface TNFeInfNFeInfAdicProcRef {
    NProc: string;
    IndProc: string;
    TpAto?: string;
}
export interface TNFeInfNFeInfAdic {
    InfAdFisco?: string;
    InfCpl?: string;
    ObsCont: ReadonlyArray<TNFeInfNFeInfAdicObsCont>;
    ObsFisco: ReadonlyArray<TNFeInfNFeInfAdicObsFisco>;
    ProcRef: ReadonlyArray<TNFeInfNFeInfAdicProcRef>;
}
export interface TNFeInfNFeExporta {
    UFSaidaPais: TUFEmi;
    XLocExporta: string;
    XLocDespacho?: string;
}
export interface TNFeInfNFeCompra {
    XNEmp?: string;
    XPed?: string;
    XCont?: string;
}
export interface TNFeInfNFeCanaForDia {
    Dia: string;
    Qtde: TDec1110v;
}
export interface TNFeInfNFeCanaDeduc {
    XDed: string;
    VDed: TDec1302;
}
export interface TNFeInfNFeCana {
    Safra: string;
    Ref: string;
    ForDia: ReadonlyArray<TNFeInfNFeCanaForDia>;
    QTotMes: TDec1110v;
    QTotAnt: TDec1110v;
    QTotGer: TDec1110v;
    Deduc: ReadonlyArray<TNFeInfNFeCanaDeduc>;
    VFor: TDec1302;
    VTotDed: TDec1302;
    VLiqFor: TDec1302;
}
export interface TNFeInfNFeInfSolicNFF {
    XSolic: string;
}
export interface TNFeInfNFeAgropecuarioDefensivo {
    NReceituario: string;
    CPFRespTec: TCPF;
}
export interface TNFeInfNFeAgropecuarioGuiaTransito {
    TpGuia: string;
    UFGuia: TUFEmi;
    SerieGuia?: string;
    NGuia: string;
}
export interface TNFeInfNFeAgropecuario {
    Defensivo: ReadonlyArray<TNFeInfNFeAgropecuarioDefensivo>;
    GuiaTransito?: TNFeInfNFeAgropecuarioGuiaTransito;
}
export interface TNFeInfNFeInfPAAPAASignature {
    SignatureValue: Base64Binary;
    RSAKeyValue: TRSAKeyValueType;
}
export interface TNFeInfNFeInfPAA {
    CNPJPAA: TCNPJ;
    PAASignature: TNFeInfNFeInfPAAPAASignature;
}
export interface TNFeInfNFe {
    Versao: TVerNFe;
    ID: string;
    Ide: TNFeInfNFeIde;
    Emit: TNFeInfNFeEmit;
    Avulsa?: TNFeInfNFeAvulsa;
    Dest?: TNFeInfNFeDest;
    Retirada?: TLocal;
    Entrega?: TLocal;
    AutXML: ReadonlyArray<TNFeInfNFeAutXML>;
    Det: ReadonlyArray<TNFeInfNFeDet>;
    Total: TNFeInfNFeTotal;
    Transp: TNFeInfNFeTransp;
    Cobr?: TNFeInfNFeCobr;
    Pag: TNFeInfNFePag;
    InfIntermed?: TNFeInfNFeInfIntermed;
    GPgtoVinc?: TPgtoVinc;
    InfAdic?: TNFeInfNFeInfAdic;
    Exporta?: TNFeInfNFeExporta;
    Compra?: TNFeInfNFeCompra;
    Cana?: TNFeInfNFeCana;
    InfRespTec?: TInfRespTec;
    InfSolicNFF?: TNFeInfNFeInfSolicNFF;
    Agropecuario?: TNFeInfNFeAgropecuario;
    InfPAA?: TNFeInfNFeInfPAA;
}
export interface TNFeInfNFeSupl {
    QRCode: string;
    URLChave: string;
}
export interface TNFe {
    InfNFe: TNFeInfNFe;
    InfNFeSupl?: TNFeInfNFeSupl;
    Signature: SignatureType;
}
export interface TNFeProc {
    Versao: TVerNFe;
    NFe: TNFe;
    ProtNFe: TProtNFe;
}
export type TOperCompraGov = string;
export interface TPagRef {
    RefDFe: ReadonlyArray<TChDFeRTC>;
}
export interface TPgtoVincGPgto {
    NPag: string;
    IDTransacao: string;
    TpMeioPgto: string;
    CNPJReceb: TCNPJRTC;
    CNPJBasePSP: TCNPJBaseRTC;
}
export interface TPgtoVinc {
    GPgto: ReadonlyArray<TPgtoVincGPgto>;
}
export type TPlaca = string;
export type TProcEmi = string;
export type TProt = string;
export interface TProtNFeInfProt {
    ID?: ID;
    InnerXML: string;
}
export interface TProtNFe {
    Versao: TVerNFe;
    InfProt: TProtNFeInfProt;
    Signature?: SignatureType;
}
export interface TRSAKeyValueType {
    Modulus: Base64Binary;
    Exponent: Base64Binary;
}
export type TRec = string;
export interface TRed {
    PRedAliq: TDec030204RTC;
    PAliqEfet: TDec030204RTC;
}
export interface TRetConsReciNFe {
    Versao: TVerNFe;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    NRec: TRec;
    CStat: TStat;
    XMotivo: TMotivo;
    CUF: TCodUFIBGE;
    DhRecbto: TDateTimeUTC;
    CMsg?: string;
    XMsg?: string;
    ProtNFe: ReadonlyArray<TProtNFe>;
}
export interface TRetEnviNFeInfRec {
    NRec: TRec;
    TMed: TMed;
}
export interface TRetEnviNFe {
    Versao: TVerNFe;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    CStat: TStat;
    XMotivo: TMotivo;
    CUF: TCodUFIBGE;
    DhRecbto: TDateTimeUTC;
    InfRec?: TRetEnviNFeInfRec;
    ProtNFe?: TProtNFe;
}
export type TSerie = string;
export type TServ = string;
export type TStat = string;
export type TString = string;
export type TStringRTC = string;
export type TTime = string;
export type TTpCredPresIBSZFM = string;
export type TTpNFCredito = string;
export type TTpNFDebito = string;
export interface TTransfCred {
    VIBS: TDec1302RTC;
    VCBS: TDec1302RTC;
}
export interface TTribBPe {
    CST: TCST;
    CClassTrib: TcClassTrib;
    IndDoacao?: TIndDoacao;
    GIBSCBS?: TCIBS;
    GEstornoCred?: TEstornoCred;
}
export interface TTribCTe {
    CST: TCST;
    CClassTrib: TcClassTrib;
    IndDoacao?: TIndDoacao;
    GIBSCBS?: TCIBS;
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
    GEstornoCred?: TEstornoCred;
}
export interface TTribNFCe {
    CST: TCST;
    CClassTrib: TcClassTrib;
    IndDoacao?: TIndDoacao;
    GIBSCBS?: TCIBSNFe;
    GTribSN?: TTribSN;
}
export interface TTribNFCom {
    CST: TCST;
    CClassTrib: TcClassTrib;
    IndDoacao?: TIndDoacao;
    GIBSCBS?: TCIBS;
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
    GTribSN?: TTribSN;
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
    GCBSSN: TTribSNGCBSSN;
}
export type TUF = string;
export type TUFEmi = string;
export interface TVeiculo {
    Placa: string;
    UF?: TUF;
    RNTC?: string;
}
export type TVerAplic = string;
export type TVerNFe = string;
export type Tano = string;
export type TcClassTrib = string;
export type TcCredPres = string;
export type Torig = string;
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
export interface NFe {
    XMLName: string;
    Content: TNFe;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"NFe":[["XMLName","http://www.portalfiscal.inf.br/nfe NFe","string",false],["Content","","TNFe",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TALCZFMCBS":[["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfe pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfe vTribRegCBS","TDec1302RTC",false]],"TALCZFMCBSNFe":[["TpALCZFMCBS","http://www.portalfiscal.inf.br/nfe tpALCZFMCBS","string",false],["NProcSuframa","http://www.portalfiscal.inf.br/nfe nProcSuframa,omitempty","string",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfe pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfe vTribRegCBS","TDec1302RTC",false]],"TAjusteCompet":[["CompetApur","http://www.portalfiscal.inf.br/nfe competApur","TCompetApur",false],["VIBS","http://www.portalfiscal.inf.br/nfe vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfe vCBS","TDec1302RTC",false]],"TCIBS":[["VBC","http://www.portalfiscal.inf.br/nfe vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nfe gIBSUF","TCIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfe gIBSMun","TCIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfe vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nfe gCBS","TCIBSGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nfe gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfe gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfe pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfe gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nfe gALCZFMCBS,omitempty","TALCZFMCBS",false],["VCBS","http://www.portalfiscal.inf.br/nfe vCBS","TDec1302RTC",false]],"TCIBSGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfe pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfe gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfe vIBSMun","TDec1302RTC",false]],"TCIBSGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfe pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfe gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfe vIBSUF","TDec1302RTC",false]],"TCIBSNFe":[["VBC","http://www.portalfiscal.inf.br/nfe vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nfe gIBSUF","TCIBSNFeGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfe gIBSMun","TCIBSNFeGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfe vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nfe gCBS","TCIBSNFeGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nfe gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfe gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSNFeGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfe pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfe gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nfe gALCZFMCBS,omitempty","TALCZFMCBSNFe",false],["VCBS","http://www.portalfiscal.inf.br/nfe vCBS","TDec1302RTC",false]],"TCIBSNFeGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfe pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfe gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfe vIBSMun","TDec1302RTC",false]],"TCIBSNFeGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfe pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfe gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfe gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfe vIBSUF","TDec1302RTC",false]],"TCompraGov":[["TpEnteGov","http://www.portalfiscal.inf.br/nfe tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nfe pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nfe tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nfe refDFeAnt,omitempty","TChDFeRTC",true]],"TCompraGovReduzido":[["TpEnteGov","http://www.portalfiscal.inf.br/nfe tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nfe pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nfe tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nfe refDFeAnt,omitempty","TChDFeRTC",true]],"TConsReciNFe":[["Versao","versao,attr","TVerNFe",false],["TpAmb","http://www.portalfiscal.inf.br/nfe tpAmb","TAmb",false],["NRec","http://www.portalfiscal.inf.br/nfe nRec","TRec",false]],"TCredPres":[["PCredPres","http://www.portalfiscal.inf.br/nfe pCredPres","TDec030204RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfe vCredPres,omitempty","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfe vCredPresCondSus,omitempty","TDec1302RTC",false]],"TCredPresIBSZFM":[["CompetApur","http://www.portalfiscal.inf.br/nfe competApur","TCompetApur",false],["TpCredPresIBSZFM","http://www.portalfiscal.inf.br/nfe tpCredPresIBSZFM","TTpCredPresIBSZFM",false],["VCredPresIBSZFM","http://www.portalfiscal.inf.br/nfe vCredPresIBSZFM","TDec1302RTC",false]],"TCredPresOper":[["VBCCredPres","http://www.portalfiscal.inf.br/nfe vBCCredPres","TDec1302RTC",false],["CCredPres","http://www.portalfiscal.inf.br/nfe cCredPres","TcCredPres",false],["GIBSCredPres","http://www.portalfiscal.inf.br/nfe gIBSCredPres,omitempty","TCredPres",false],["GCBSCredPres","http://www.portalfiscal.inf.br/nfe gCBSCredPres,omitempty","TCredPres",false]],"TDevTrib":[["PDevTrib","http://www.portalfiscal.inf.br/nfe pDevTrib,omitempty","TDec030204RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfe vDevTrib","TDec1302RTC",false]],"TDif":[["PDif","http://www.portalfiscal.inf.br/nfe pDif","TDec030204RTC",false],["VDif","http://www.portalfiscal.inf.br/nfe vDif","TDec1302RTC",false]],"TEnderEmi":[["XLgr","http://www.portalfiscal.inf.br/nfe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nfe xMun","string",false],["UF","http://www.portalfiscal.inf.br/nfe UF","TUFEmi",false],["CEP","http://www.portalfiscal.inf.br/nfe CEP","string",false],["CPais","http://www.portalfiscal.inf.br/nfe cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/nfe xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/nfe fone,omitempty","string",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/nfe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nfe xMun","string",false],["UF","http://www.portalfiscal.inf.br/nfe UF","TUF",false],["CEP","http://www.portalfiscal.inf.br/nfe CEP,omitempty","string",false],["CPais","http://www.portalfiscal.inf.br/nfe cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/nfe xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/nfe fone,omitempty","string",false]],"TEnviNFe":[["Versao","versao,attr","TVerNFe",false],["IDLote","http://www.portalfiscal.inf.br/nfe idLote","TIDLote",false],["IndSinc","http://www.portalfiscal.inf.br/nfe indSinc","string",false],["NFe","http://www.portalfiscal.inf.br/nfe NFe,omitempty","TNFe",true]],"TEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfe vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfe vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nfe vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nfe gIBS,omitempty","TIBSCBSMonoTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nfe gCBS,omitempty","TIBSCBSMonoTotGCBS",false],["GMono","http://www.portalfiscal.inf.br/nfe gMono,omitempty","TIBSCBSMonoTotGMono",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty","TIBSCBSMonoTotGEstornoCred",false],["GTribSN","http://www.portalfiscal.inf.br/nfe gTribSN,omitempty","TIBSCBSMonoTotGTribSN",false]],"TIBSCBSMonoTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nfe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfe vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfe vCBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfe vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfe vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfe vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfe vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nfe gIBSUF","TIBSCBSMonoTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfe gIBSMun","TIBSCBSMonoTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfe vIBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfe vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfe vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nfe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfe vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfe vIBSMun","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nfe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfe vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfe vIBSUF","TDec1302RTC",false]],"TIBSCBSMonoTotGMono":[["VIBSMono","http://www.portalfiscal.inf.br/nfe vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nfe vCBSMono","TDec1302RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nfe vIBSMonoReten","TDec1302RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nfe vCBSMonoReten","TDec1302RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/nfe vIBSMonoRet","TDec1302RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/nfe vCBSMonoRet","TDec1302RTC",false]],"TIBSCBSMonoTotGTribSN":[["VIBSSN","http://www.portalfiscal.inf.br/nfe vIBSSN","TDec1302RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/nfe vCBSSN","TDec1302RTC",false]],"TIBSCBSTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nfe vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nfe gIBS","TIBSCBSTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nfe gCBS","TIBSCBSTotGCBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty","TIBSCBSTotGEstornoCred",false]],"TIBSCBSTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nfe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfe vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfe vCBS","TDec1302RTC",false]],"TIBSCBSTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfe vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfe vCBSEstCred","TDec1302RTC",false]],"TIBSCBSTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nfe gIBSUF","TIBSCBSTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfe gIBSMun","TIBSCBSTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfe vIBS","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nfe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfe vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfe vIBSMun","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nfe vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfe vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfe vIBSUF","TDec1302RTC",false]],"TIPI":[["CNPJProd","http://www.portalfiscal.inf.br/nfe CNPJProd,omitempty","TCNPJ",false],["CSelo","http://www.portalfiscal.inf.br/nfe cSelo,omitempty","string",false],["QSelo","http://www.portalfiscal.inf.br/nfe qSelo,omitempty","string",false],["CEnq","http://www.portalfiscal.inf.br/nfe cEnq","string",false],["IPITrib","http://www.portalfiscal.inf.br/nfe IPITrib,omitempty","TIPIIPITrib",false],["IPINT","http://www.portalfiscal.inf.br/nfe IPINT,omitempty","TIPIIPINT",false]],"TIPIIPINT":[["CST","http://www.portalfiscal.inf.br/nfe CST","string",false]],"TIPIIPITrib":[["CST","http://www.portalfiscal.inf.br/nfe CST","string",false],["VBC","http://www.portalfiscal.inf.br/nfe vBC,omitempty","TDec1302",false],["PIPI","http://www.portalfiscal.inf.br/nfe pIPI,omitempty","TDec0302a04",false],["QUnid","http://www.portalfiscal.inf.br/nfe qUnid,omitempty","TDec1204v",false],["VUnid","http://www.portalfiscal.inf.br/nfe vUnid,omitempty","TDec1104",false],["VIPI","http://www.portalfiscal.inf.br/nfe vIPI","TDec1302",false]],"TIS":[["CSTIS","http://www.portalfiscal.inf.br/nfe CSTIS","TCST",false],["CClassTribIS","http://www.portalfiscal.inf.br/nfe cClassTribIS","TcClassTrib",false],["VBCIS","http://www.portalfiscal.inf.br/nfe vBCIS,omitempty","TDec1302RTC",false],["PIS","http://www.portalfiscal.inf.br/nfe pIS,omitempty","TDec030204RTC",false],["AdRemIS","http://www.portalfiscal.inf.br/nfe adRemIS,omitempty","TDec030204RTC",false],["UTrib","http://www.portalfiscal.inf.br/nfe uTrib,omitempty","string",false],["QTrib","http://www.portalfiscal.inf.br/nfe qTrib,omitempty","TDec1104OpRTC",false],["VIS","http://www.portalfiscal.inf.br/nfe vIS,omitempty","TDec1302RTC",false]],"TISTot":[["VIS","http://www.portalfiscal.inf.br/nfe vIS","TDec1302RTC",false]],"TInfRespTec":[["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ","TCNPJOpc",false],["XContato","http://www.portalfiscal.inf.br/nfe xContato","string",false],["Email","http://www.portalfiscal.inf.br/nfe email","string",false],["Fone","http://www.portalfiscal.inf.br/nfe fone","string",false],["IDCSRT","http://www.portalfiscal.inf.br/nfe idCSRT,omitempty","string",false],["HashCSRT","http://www.portalfiscal.inf.br/nfe hashCSRT,omitempty","string",false]],"TLocal":[["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/nfe CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfe xNome,omitempty","string",false],["XLgr","http://www.portalfiscal.inf.br/nfe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nfe xMun","string",false],["UF","http://www.portalfiscal.inf.br/nfe UF","TUF",false],["CEP","http://www.portalfiscal.inf.br/nfe CEP,omitempty","string",false],["CPais","http://www.portalfiscal.inf.br/nfe cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/nfe xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/nfe fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nfe email,omitempty","string",false],["IE","http://www.portalfiscal.inf.br/nfe IE,omitempty","TIe",false]],"TMonofasia":[["GIBSMonoAdRem","http://www.portalfiscal.inf.br/nfe gIBSMonoAdRem,omitempty","TMonofasiaGIBSMonoAdRem",false],["GIBSMonoAdValorem","http://www.portalfiscal.inf.br/nfe gIBSMonoAdValorem,omitempty","TMonofasiaGIBSMonoAdValorem",false],["GCBSMonoAdRem","http://www.portalfiscal.inf.br/nfe gCBSMonoAdRem,omitempty","TMonofasiaGCBSMonoAdRem",false],["GCBSMonoAdValorem","http://www.portalfiscal.inf.br/nfe gCBSMonoAdValorem,omitempty","TMonofasiaGCBSMonoAdValorem",false],["VTotIBSMonoItem","http://www.portalfiscal.inf.br/nfe vTotIBSMonoItem","TDec1302RTC",false],["VTotCBSMonoItem","http://www.portalfiscal.inf.br/nfe vTotCBSMonoItem","TDec1302RTC",false]],"TMonofasiaGCBSMonoAdRem":[["GMonoPadrao","http://www.portalfiscal.inf.br/nfe gMonoPadrao,omitempty","TMonofasiaGCBSMonoAdRemGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/nfe gMonoReten,omitempty","TMonofasiaGCBSMonoAdRemGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/nfe gMonoRet,omitempty","TMonofasiaGCBSMonoAdRemGMonoRet",false],["GpBioDiferenca","http://www.portalfiscal.inf.br/nfe gpBioDiferenca,omitempty","TMonofasiaGCBSMonoAdRemGpBioDiferenca",false]],"TMonofasiaGCBSMonoAdRemGMonoPadrao":[["QBCMono","http://www.portalfiscal.inf.br/nfe qBCMono","TDec1104RTC",false],["AdRemCBS","http://www.portalfiscal.inf.br/nfe adRemCBS","TDec030204RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nfe vCBSMono","TDec1302RTC",false]],"TMonofasiaGCBSMonoAdRemGMonoRet":[["VCBSMonoRet","http://www.portalfiscal.inf.br/nfe vCBSMonoRet","TDec1302RTC",false]],"TMonofasiaGCBSMonoAdRemGMonoReten":[["QBCMonoReten","http://www.portalfiscal.inf.br/nfe qBCMonoReten","TDec1104RTC",false],["AdRemCBSReten","http://www.portalfiscal.inf.br/nfe adRemCBSReten","TDec030204RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nfe vCBSMonoReten","TDec1302RTC",false]],"TMonofasiaGCBSMonoAdRemGpBioDiferenca":[["QBCBioComb","http://www.portalfiscal.inf.br/nfe qBCBioComb","TDec1104RTC",false],["VCBSDiferenca","http://www.portalfiscal.inf.br/nfe vCBSDiferenca","TDec1302RTC",false]],"TMonofasiaGCBSMonoAdValorem":[["GMonoPadrao","http://www.portalfiscal.inf.br/nfe gMonoPadrao,omitempty","TMonofasiaGCBSMonoAdValoremGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/nfe gMonoReten,omitempty","TMonofasiaGCBSMonoAdValoremGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/nfe gMonoRet,omitempty","TMonofasiaGCBSMonoAdValoremGMonoRet",false],["GpBioDiferenca","http://www.portalfiscal.inf.br/nfe gpBioDiferenca,omitempty","TMonofasiaGCBSMonoAdValoremGpBioDiferenca",false]],"TMonofasiaGCBSMonoAdValoremGMonoPadrao":[["VBCMono","http://www.portalfiscal.inf.br/nfe vBCMono","TDec1302RTC",false],["PAliqMonoCBS","http://www.portalfiscal.inf.br/nfe pAliqMonoCBS","TDec030204RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nfe vCBSMono","TDec1302RTC",false]],"TMonofasiaGCBSMonoAdValoremGMonoRet":[["VCBSMonoRet","http://www.portalfiscal.inf.br/nfe vCBSMonoRet","TDec1302RTC",false]],"TMonofasiaGCBSMonoAdValoremGMonoReten":[["VBCMonoReten","http://www.portalfiscal.inf.br/nfe vBCMonoReten","TDec1302RTC",false],["PAliqMonoReten","http://www.portalfiscal.inf.br/nfe pAliqMonoReten","TDec030204RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nfe vCBSMonoReten","TDec1302RTC",false]],"TMonofasiaGCBSMonoAdValoremGpBioDiferenca":[["QBCBioComb","http://www.portalfiscal.inf.br/nfe qBCBioComb","TDec1104RTC",false],["VCBSDiferenca","http://www.portalfiscal.inf.br/nfe vCBSDiferenca","TDec1302RTC",false]],"TMonofasiaGIBSMonoAdRem":[["GMonoPadrao","http://www.portalfiscal.inf.br/nfe gMonoPadrao,omitempty","TMonofasiaGIBSMonoAdRemGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/nfe gMonoReten,omitempty","TMonofasiaGIBSMonoAdRemGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/nfe gMonoRet,omitempty","TMonofasiaGIBSMonoAdRemGMonoRet",false],["GpBioDiferenca","http://www.portalfiscal.inf.br/nfe gpBioDiferenca,omitempty","TMonofasiaGIBSMonoAdRemGpBioDiferenca",false]],"TMonofasiaGIBSMonoAdRemGMonoPadrao":[["QBCMono","http://www.portalfiscal.inf.br/nfe qBCMono","TDec1104RTC",false],["AdRemIBS","http://www.portalfiscal.inf.br/nfe adRemIBS","TDec030204RTC",false],["VIBSMono","http://www.portalfiscal.inf.br/nfe vIBSMono","TDec1302RTC",false]],"TMonofasiaGIBSMonoAdRemGMonoRet":[["VIBSMonoRet","http://www.portalfiscal.inf.br/nfe vIBSMonoRet","TDec1302RTC",false]],"TMonofasiaGIBSMonoAdRemGMonoReten":[["QBCMonoReten","http://www.portalfiscal.inf.br/nfe qBCMonoReten","TDec1104RTC",false],["AdRemIBSReten","http://www.portalfiscal.inf.br/nfe adRemIBSReten","TDec030204RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nfe vIBSMonoReten","TDec1302RTC",false]],"TMonofasiaGIBSMonoAdRemGpBioDiferenca":[["QBCBioComb","http://www.portalfiscal.inf.br/nfe qBCBioComb","TDec1104RTC",false],["VIBSDiferenca","http://www.portalfiscal.inf.br/nfe vIBSDiferenca","TDec1302RTC",false]],"TMonofasiaGIBSMonoAdValorem":[["GMonoPadrao","http://www.portalfiscal.inf.br/nfe gMonoPadrao,omitempty","TMonofasiaGIBSMonoAdValoremGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/nfe gMonoReten,omitempty","TMonofasiaGIBSMonoAdValoremGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/nfe gMonoRet,omitempty","TMonofasiaGIBSMonoAdValoremGMonoRet",false],["GpBioDiferenca","http://www.portalfiscal.inf.br/nfe gpBioDiferenca,omitempty","TMonofasiaGIBSMonoAdValoremGpBioDiferenca",false]],"TMonofasiaGIBSMonoAdValoremGMonoPadrao":[["VBCMono","http://www.portalfiscal.inf.br/nfe vBCMono","TDec1302RTC",false],["PAliqMonoUF","http://www.portalfiscal.inf.br/nfe pAliqMonoUF","TDec030204RTC",false],["VIBSMonoUF","http://www.portalfiscal.inf.br/nfe vIBSMonoUF","TDec1302RTC",false],["PAliqMonoMun","http://www.portalfiscal.inf.br/nfe pAliqMonoMun","TDec030204RTC",false],["VIBSMonoMun","http://www.portalfiscal.inf.br/nfe vIBSMonoMun","TDec1302RTC",false],["VIBSMono","http://www.portalfiscal.inf.br/nfe vIBSMono","TDec1302RTC",false]],"TMonofasiaGIBSMonoAdValoremGMonoRet":[["VIBSMonoRet","http://www.portalfiscal.inf.br/nfe vIBSMonoRet","TDec1302RTC",false]],"TMonofasiaGIBSMonoAdValoremGMonoReten":[["VBCMonoReten","http://www.portalfiscal.inf.br/nfe vBCMonoReten","TDec1302RTC",false],["PAliqMonoReten","http://www.portalfiscal.inf.br/nfe pAliqMonoReten","TDec030204RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nfe vIBSMonoReten","TDec1302RTC",false]],"TMonofasiaGIBSMonoAdValoremGpBioDiferenca":[["QBCBioComb","http://www.portalfiscal.inf.br/nfe qBCBioComb","TDec1104RTC",false],["VIBSDiferenca","http://www.portalfiscal.inf.br/nfe vIBSDiferenca","TDec1302RTC",false]],"TNFe":[["InfNFe","http://www.portalfiscal.inf.br/nfe infNFe","TNFeInfNFe",false],["InfNFeSupl","http://www.portalfiscal.inf.br/nfe infNFeSupl,omitempty","TNFeInfNFeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TNFeInfNFe":[["Versao","versao,attr","TVerNFe",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/nfe ide","TNFeInfNFeIde",false],["Emit","http://www.portalfiscal.inf.br/nfe emit","TNFeInfNFeEmit",false],["Avulsa","http://www.portalfiscal.inf.br/nfe avulsa,omitempty","TNFeInfNFeAvulsa",false],["Dest","http://www.portalfiscal.inf.br/nfe dest,omitempty","TNFeInfNFeDest",false],["Retirada","http://www.portalfiscal.inf.br/nfe retirada,omitempty","TLocal",false],["Entrega","http://www.portalfiscal.inf.br/nfe entrega,omitempty","TLocal",false],["AutXML","http://www.portalfiscal.inf.br/nfe autXML,omitempty","TNFeInfNFeAutXML",true],["Det","http://www.portalfiscal.inf.br/nfe det,omitempty","TNFeInfNFeDet",true],["Total","http://www.portalfiscal.inf.br/nfe total","TNFeInfNFeTotal",false],["Transp","http://www.portalfiscal.inf.br/nfe transp","TNFeInfNFeTransp",false],["Cobr","http://www.portalfiscal.inf.br/nfe cobr,omitempty","TNFeInfNFeCobr",false],["Pag","http://www.portalfiscal.inf.br/nfe pag","TNFeInfNFePag",false],["InfIntermed","http://www.portalfiscal.inf.br/nfe infIntermed,omitempty","TNFeInfNFeInfIntermed",false],["GPgtoVinc","http://www.portalfiscal.inf.br/nfe gPgtoVinc,omitempty","TPgtoVinc",false],["InfAdic","http://www.portalfiscal.inf.br/nfe infAdic,omitempty","TNFeInfNFeInfAdic",false],["Exporta","http://www.portalfiscal.inf.br/nfe exporta,omitempty","TNFeInfNFeExporta",false],["Compra","http://www.portalfiscal.inf.br/nfe compra,omitempty","TNFeInfNFeCompra",false],["Cana","http://www.portalfiscal.inf.br/nfe cana,omitempty","TNFeInfNFeCana",false],["InfRespTec","http://www.portalfiscal.inf.br/nfe infRespTec,omitempty","TInfRespTec",false],["InfSolicNFF","http://www.portalfiscal.inf.br/nfe infSolicNFF,omitempty","TNFeInfNFeInfSolicNFF",false],["Agropecuario","http://www.portalfiscal.inf.br/nfe agropecuario,omitempty","TNFeInfNFeAgropecuario",false],["InfPAA","http://www.portalfiscal.inf.br/nfe infPAA,omitempty","TNFeInfNFeInfPAA",false]],"TNFeInfNFeAgropecuario":[["Defensivo","http://www.portalfiscal.inf.br/nfe defensivo,omitempty","TNFeInfNFeAgropecuarioDefensivo",true],["GuiaTransito","http://www.portalfiscal.inf.br/nfe guiaTransito,omitempty","TNFeInfNFeAgropecuarioGuiaTransito",false]],"TNFeInfNFeAgropecuarioDefensivo":[["NReceituario","http://www.portalfiscal.inf.br/nfe nReceituario","string",false],["CPFRespTec","http://www.portalfiscal.inf.br/nfe CPFRespTec","TCPF",false]],"TNFeInfNFeAgropecuarioGuiaTransito":[["TpGuia","http://www.portalfiscal.inf.br/nfe tpGuia","string",false],["UFGuia","http://www.portalfiscal.inf.br/nfe UFGuia","TUFEmi",false],["SerieGuia","http://www.portalfiscal.inf.br/nfe serieGuia,omitempty","string",false],["NGuia","http://www.portalfiscal.inf.br/nfe nGuia","string",false]],"TNFeInfNFeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfe CPF,omitempty","TCPF",false]],"TNFeInfNFeAvulsa":[["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ","TCNPJ",false],["XOrgao","http://www.portalfiscal.inf.br/nfe xOrgao","string",false],["Matr","http://www.portalfiscal.inf.br/nfe matr","string",false],["XAgente","http://www.portalfiscal.inf.br/nfe xAgente","string",false],["Fone","http://www.portalfiscal.inf.br/nfe fone,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/nfe UF","TUFEmi",false],["NDAR","http://www.portalfiscal.inf.br/nfe nDAR,omitempty","string",false],["DEmi","http://www.portalfiscal.inf.br/nfe dEmi,omitempty","TData",false],["VDAR","http://www.portalfiscal.inf.br/nfe vDAR,omitempty","TDec1302",false],["RepEmi","http://www.portalfiscal.inf.br/nfe repEmi","string",false],["DPag","http://www.portalfiscal.inf.br/nfe dPag,omitempty","TData",false]],"TNFeInfNFeCana":[["Safra","http://www.portalfiscal.inf.br/nfe safra","string",false],["Ref","http://www.portalfiscal.inf.br/nfe ref","string",false],["ForDia","http://www.portalfiscal.inf.br/nfe forDia,omitempty","TNFeInfNFeCanaForDia",true],["QTotMes","http://www.portalfiscal.inf.br/nfe qTotMes","TDec1110v",false],["QTotAnt","http://www.portalfiscal.inf.br/nfe qTotAnt","TDec1110v",false],["QTotGer","http://www.portalfiscal.inf.br/nfe qTotGer","TDec1110v",false],["Deduc","http://www.portalfiscal.inf.br/nfe deduc,omitempty","TNFeInfNFeCanaDeduc",true],["VFor","http://www.portalfiscal.inf.br/nfe vFor","TDec1302",false],["VTotDed","http://www.portalfiscal.inf.br/nfe vTotDed","TDec1302",false],["VLiqFor","http://www.portalfiscal.inf.br/nfe vLiqFor","TDec1302",false]],"TNFeInfNFeCanaDeduc":[["XDed","http://www.portalfiscal.inf.br/nfe xDed","string",false],["VDed","http://www.portalfiscal.inf.br/nfe vDed","TDec1302",false]],"TNFeInfNFeCanaForDia":[["Dia","dia,attr","string",false],["Qtde","http://www.portalfiscal.inf.br/nfe qtde","TDec1110v",false]],"TNFeInfNFeCobr":[["Fat","http://www.portalfiscal.inf.br/nfe fat,omitempty","TNFeInfNFeCobrFat",false],["Dup","http://www.portalfiscal.inf.br/nfe dup,omitempty","TNFeInfNFeCobrDup",true]],"TNFeInfNFeCobrDup":[["NDup","http://www.portalfiscal.inf.br/nfe nDup,omitempty","string",false],["DVenc","http://www.portalfiscal.inf.br/nfe dVenc,omitempty","TData",false],["VDup","http://www.portalfiscal.inf.br/nfe vDup","TDec1302Opc",false]],"TNFeInfNFeCobrFat":[["NFat","http://www.portalfiscal.inf.br/nfe nFat,omitempty","string",false],["VOrig","http://www.portalfiscal.inf.br/nfe vOrig,omitempty","TDec1302",false],["VDesc","http://www.portalfiscal.inf.br/nfe vDesc,omitempty","TDec1302",false],["VLiq","http://www.portalfiscal.inf.br/nfe vLiq,omitempty","TDec1302",false]],"TNFeInfNFeCompra":[["XNEmp","http://www.portalfiscal.inf.br/nfe xNEmp,omitempty","string",false],["XPed","http://www.portalfiscal.inf.br/nfe xPed,omitempty","string",false],["XCont","http://www.portalfiscal.inf.br/nfe xCont,omitempty","string",false]],"TNFeInfNFeDest":[["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfe CPF,omitempty","TCPF",false],["IDEstrangeiro","http://www.portalfiscal.inf.br/nfe idEstrangeiro,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/nfe xNome,omitempty","string",false],["EnderDest","http://www.portalfiscal.inf.br/nfe enderDest,omitempty","TEndereco",false],["IndIEDest","http://www.portalfiscal.inf.br/nfe indIEDest","string",false],["IE","http://www.portalfiscal.inf.br/nfe IE,omitempty","TIeDestNaoIsento",false],["ISUF","http://www.portalfiscal.inf.br/nfe ISUF,omitempty","string",false],["IM","http://www.portalfiscal.inf.br/nfe IM,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nfe email,omitempty","string",false]],"TNFeInfNFeDet":[["NItem","nItem,attr","string",false],["Prod","http://www.portalfiscal.inf.br/nfe prod","TNFeInfNFeDetProd",false],["Imposto","http://www.portalfiscal.inf.br/nfe imposto","TNFeInfNFeDetImposto",false],["ImpostoDevol","http://www.portalfiscal.inf.br/nfe impostoDevol,omitempty","TNFeInfNFeDetImpostoDevol",false],["InfAdProd","http://www.portalfiscal.inf.br/nfe infAdProd,omitempty","string",false],["ObsItem","http://www.portalfiscal.inf.br/nfe obsItem,omitempty","TNFeInfNFeDetObsItem",false],["VItem","http://www.portalfiscal.inf.br/nfe vItem,omitempty","TDec1302",false],["DFeReferenciado","http://www.portalfiscal.inf.br/nfe DFeReferenciado,omitempty","TNFeInfNFeDetDFeReferenciado",false]],"TNFeInfNFeDetDFeReferenciado":[["ChaveAcesso","http://www.portalfiscal.inf.br/nfe chaveAcesso","TChNFe",false],["NItem","http://www.portalfiscal.inf.br/nfe nItem,omitempty","string",false]],"TNFeInfNFeDetImposto":[["InnerXML",",innerxml","string",false]],"TNFeInfNFeDetImpostoDevol":[["PDevol","http://www.portalfiscal.inf.br/nfe pDevol","TDec0302Max100",false],["IPI","http://www.portalfiscal.inf.br/nfe IPI","TNFeInfNFeDetImpostoDevolIPI",false]],"TNFeInfNFeDetImpostoDevolIPI":[["VIPIDevol","http://www.portalfiscal.inf.br/nfe vIPIDevol","TDec1302",false]],"TNFeInfNFeDetObsItem":[["ObsCont","http://www.portalfiscal.inf.br/nfe obsCont,omitempty","TNFeInfNFeDetObsItemObsCont",false],["ObsFisco","http://www.portalfiscal.inf.br/nfe obsFisco,omitempty","TNFeInfNFeDetObsItemObsFisco",false]],"TNFeInfNFeDetObsItemObsCont":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/nfe xTexto","string",false]],"TNFeInfNFeDetObsItemObsFisco":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/nfe xTexto","string",false]],"TNFeInfNFeDetProd":[["CProd","http://www.portalfiscal.inf.br/nfe cProd","string",false],["CEAN","http://www.portalfiscal.inf.br/nfe cEAN","string",false],["CBarra","http://www.portalfiscal.inf.br/nfe cBarra,omitempty","string",false],["XProd","http://www.portalfiscal.inf.br/nfe xProd","string",false],["NCM","http://www.portalfiscal.inf.br/nfe NCM","string",false],["NVE","http://www.portalfiscal.inf.br/nfe NVE,omitempty","string",true],["CEST","http://www.portalfiscal.inf.br/nfe CEST,omitempty","string",false],["IndEscala","http://www.portalfiscal.inf.br/nfe indEscala,omitempty","string",false],["CNPJFab","http://www.portalfiscal.inf.br/nfe CNPJFab,omitempty","TCNPJ",false],["CBenef","http://www.portalfiscal.inf.br/nfe cBenef,omitempty","string",false],["GCred","http://www.portalfiscal.inf.br/nfe gCred,omitempty","TNFeInfNFeDetProdGCred",true],["TpCredPresIBSZFM","http://www.portalfiscal.inf.br/nfe tpCredPresIBSZFM,omitempty","TTpCredPresIBSZFM",false],["EXTIPI","http://www.portalfiscal.inf.br/nfe EXTIPI,omitempty","string",false],["CFOP","http://www.portalfiscal.inf.br/nfe CFOP","string",false],["UCom","http://www.portalfiscal.inf.br/nfe uCom","string",false],["QCom","http://www.portalfiscal.inf.br/nfe qCom","TDec1104v",false],["VUnCom","http://www.portalfiscal.inf.br/nfe vUnCom","TDec1110v",false],["VProd","http://www.portalfiscal.inf.br/nfe vProd","TDec1302",false],["VUnComLiq","http://www.portalfiscal.inf.br/nfe vUnComLiq,omitempty","TDec1110v",false],["VProdLiq","http://www.portalfiscal.inf.br/nfe vProdLiq,omitempty","TDec1302",false],["CEANTrib","http://www.portalfiscal.inf.br/nfe cEANTrib","string",false],["CBarraTrib","http://www.portalfiscal.inf.br/nfe cBarraTrib,omitempty","string",false],["UTrib","http://www.portalfiscal.inf.br/nfe uTrib","string",false],["QTrib","http://www.portalfiscal.inf.br/nfe qTrib","TDec1104v",false],["VUnTrib","http://www.portalfiscal.inf.br/nfe vUnTrib","TDec1110v",false],["VFrete","http://www.portalfiscal.inf.br/nfe vFrete,omitempty","TDec1302Opc",false],["VSeg","http://www.portalfiscal.inf.br/nfe vSeg,omitempty","TDec1302Opc",false],["VDesc","http://www.portalfiscal.inf.br/nfe vDesc,omitempty","TDec1302Opc",false],["VOutro","http://www.portalfiscal.inf.br/nfe vOutro,omitempty","TDec1302Opc",false],["IndTot","http://www.portalfiscal.inf.br/nfe indTot","string",false],["IndBemMovelUsado","http://www.portalfiscal.inf.br/nfe indBemMovelUsado,omitempty","string",false],["CAtivSN","http://www.portalfiscal.inf.br/nfe cAtivSN,omitempty","string",false],["DI","http://www.portalfiscal.inf.br/nfe DI,omitempty","TNFeInfNFeDetProdDI",true],["DetExport","http://www.portalfiscal.inf.br/nfe detExport,omitempty","TNFeInfNFeDetProdDetExport",true],["XPed","http://www.portalfiscal.inf.br/nfe xPed,omitempty","string",false],["NItemPed","http://www.portalfiscal.inf.br/nfe nItemPed,omitempty","string",false],["NFCI","http://www.portalfiscal.inf.br/nfe nFCI,omitempty","TGuid",false],["Rastro","http://www.portalfiscal.inf.br/nfe rastro,omitempty","TNFeInfNFeDetProdRastro",true],["InfProdNFF","http://www.portalfiscal.inf.br/nfe infProdNFF,omitempty","TNFeInfNFeDetProdInfProdNFF",false],["InfProdEmb","http://www.portalfiscal.inf.br/nfe infProdEmb,omitempty","TNFeInfNFeDetProdInfProdEmb",false],["VeicProd","http://www.portalfiscal.inf.br/nfe veicProd,omitempty","TNFeInfNFeDetProdVeicProd",false],["Med","http://www.portalfiscal.inf.br/nfe med,omitempty","TNFeInfNFeDetProdMed",false],["Arma","http://www.portalfiscal.inf.br/nfe arma,omitempty","TNFeInfNFeDetProdArma",true],["Comb","http://www.portalfiscal.inf.br/nfe comb,omitempty","TNFeInfNFeDetProdComb",false],["NRECOPI","http://www.portalfiscal.inf.br/nfe nRECOPI,omitempty","string",false]],"TNFeInfNFeDetProdArma":[["TpArma","http://www.portalfiscal.inf.br/nfe tpArma","string",false],["NSerie","http://www.portalfiscal.inf.br/nfe nSerie","string",false],["NCano","http://www.portalfiscal.inf.br/nfe nCano","string",false],["Descr","http://www.portalfiscal.inf.br/nfe descr","string",false]],"TNFeInfNFeDetProdComb":[["CProdANP","http://www.portalfiscal.inf.br/nfe cProdANP","string",false],["DescANP","http://www.portalfiscal.inf.br/nfe descANP","string",false],["PGLP","http://www.portalfiscal.inf.br/nfe pGLP,omitempty","TDec0302a04Max100",false],["PGNn","http://www.portalfiscal.inf.br/nfe pGNn,omitempty","TDec0302a04Max100",false],["PGNi","http://www.portalfiscal.inf.br/nfe pGNi,omitempty","TDec0302a04Max100",false],["VPart","http://www.portalfiscal.inf.br/nfe vPart,omitempty","TDec1302",false],["CODIF","http://www.portalfiscal.inf.br/nfe CODIF,omitempty","string",false],["QTemp","http://www.portalfiscal.inf.br/nfe qTemp,omitempty","TDec1204temperatura",false],["UFCons","http://www.portalfiscal.inf.br/nfe UFCons","TUF",false],["CIDE","http://www.portalfiscal.inf.br/nfe CIDE,omitempty","TNFeInfNFeDetProdCombCIDE",false],["Encerrante","http://www.portalfiscal.inf.br/nfe encerrante,omitempty","TNFeInfNFeDetProdCombEncerrante",false],["PBio","http://www.portalfiscal.inf.br/nfe pBio,omitempty","TDec03v00a04Max100Opc",false],["OrigComb","http://www.portalfiscal.inf.br/nfe origComb,omitempty","TNFeInfNFeDetProdCombOrigComb",true]],"TNFeInfNFeDetProdCombCIDE":[["QBCProd","http://www.portalfiscal.inf.br/nfe qBCProd","TDec1204v",false],["VAliqProd","http://www.portalfiscal.inf.br/nfe vAliqProd","TDec1104",false],["VCIDE","http://www.portalfiscal.inf.br/nfe vCIDE","TDec1302",false]],"TNFeInfNFeDetProdCombEncerrante":[["NBico","http://www.portalfiscal.inf.br/nfe nBico","string",false],["NBomba","http://www.portalfiscal.inf.br/nfe nBomba,omitempty","string",false],["NTanque","http://www.portalfiscal.inf.br/nfe nTanque","string",false],["VEncIni","http://www.portalfiscal.inf.br/nfe vEncIni","TDec1203",false],["VEncFin","http://www.portalfiscal.inf.br/nfe vEncFin","TDec1203",false]],"TNFeInfNFeDetProdCombOrigComb":[["IndImport","http://www.portalfiscal.inf.br/nfe indImport","string",false],["CUFOrig","http://www.portalfiscal.inf.br/nfe cUFOrig","TCodUFIBGE",false],["POrig","http://www.portalfiscal.inf.br/nfe pOrig","TDec03v00a04Max100Opc",false]],"TNFeInfNFeDetProdDI":[["NDI","http://www.portalfiscal.inf.br/nfe nDI","string",false],["DDI","http://www.portalfiscal.inf.br/nfe dDI","TData",false],["XLocDesemb","http://www.portalfiscal.inf.br/nfe xLocDesemb","string",false],["UFDesemb","http://www.portalfiscal.inf.br/nfe UFDesemb","TUFEmi",false],["DDesemb","http://www.portalfiscal.inf.br/nfe dDesemb","TData",false],["TpViaTransp","http://www.portalfiscal.inf.br/nfe tpViaTransp","string",false],["VAFRMM","http://www.portalfiscal.inf.br/nfe vAFRMM,omitempty","TDec1302",false],["TpIntermedio","http://www.portalfiscal.inf.br/nfe tpIntermedio","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfe CPF,omitempty","TCPF",false],["UFTerceiro","http://www.portalfiscal.inf.br/nfe UFTerceiro,omitempty","TUFEmi",false],["CExportador","http://www.portalfiscal.inf.br/nfe cExportador","string",false],["Adi","http://www.portalfiscal.inf.br/nfe adi,omitempty","TNFeInfNFeDetProdDIAdi",true]],"TNFeInfNFeDetProdDIAdi":[["NAdicao","http://www.portalfiscal.inf.br/nfe nAdicao,omitempty","string",false],["NSeqAdic","http://www.portalfiscal.inf.br/nfe nSeqAdic","string",false],["CFabricante","http://www.portalfiscal.inf.br/nfe cFabricante","string",false],["VDescDI","http://www.portalfiscal.inf.br/nfe vDescDI,omitempty","TDec1302Opc",false],["NDraw","http://www.portalfiscal.inf.br/nfe nDraw,omitempty","string",false]],"TNFeInfNFeDetProdDetExport":[["NDraw","http://www.portalfiscal.inf.br/nfe nDraw,omitempty","string",false],["ExportInd","http://www.portalfiscal.inf.br/nfe exportInd,omitempty","TNFeInfNFeDetProdDetExportExportInd",false]],"TNFeInfNFeDetProdDetExportExportInd":[["NRE","http://www.portalfiscal.inf.br/nfe nRE","string",false],["ChNFe","http://www.portalfiscal.inf.br/nfe chNFe","TChNFe",false],["QExport","http://www.portalfiscal.inf.br/nfe qExport","TDec1104v",false]],"TNFeInfNFeDetProdGCred":[["CCredPresumido","http://www.portalfiscal.inf.br/nfe cCredPresumido","string",false],["PCredPresumido","http://www.portalfiscal.inf.br/nfe pCredPresumido","TDec0302a04",false],["VCredPresumido","http://www.portalfiscal.inf.br/nfe vCredPresumido","TDec1302",false]],"TNFeInfNFeDetProdInfProdEmb":[["XEmb","http://www.portalfiscal.inf.br/nfe xEmb","string",false],["QVolEmb","http://www.portalfiscal.inf.br/nfe qVolEmb","TDec0803v",false],["UEmb","http://www.portalfiscal.inf.br/nfe uEmb","string",false]],"TNFeInfNFeDetProdInfProdNFF":[["CProdFisco","http://www.portalfiscal.inf.br/nfe cProdFisco","string",false],["COperNFF","http://www.portalfiscal.inf.br/nfe cOperNFF","string",false]],"TNFeInfNFeDetProdMed":[["CProdANVISA","http://www.portalfiscal.inf.br/nfe cProdANVISA","string",false],["XMotivoIsencao","http://www.portalfiscal.inf.br/nfe xMotivoIsencao,omitempty","string",false],["VPMC","http://www.portalfiscal.inf.br/nfe vPMC","TDec1302",false]],"TNFeInfNFeDetProdRastro":[["NLote","http://www.portalfiscal.inf.br/nfe nLote","string",false],["QLote","http://www.portalfiscal.inf.br/nfe qLote","TDec0803v",false],["DFab","http://www.portalfiscal.inf.br/nfe dFab","TData",false],["DVal","http://www.portalfiscal.inf.br/nfe dVal","TData",false],["CAgreg","http://www.portalfiscal.inf.br/nfe cAgreg,omitempty","string",false]],"TNFeInfNFeDetProdVeicProd":[["TpOp","http://www.portalfiscal.inf.br/nfe tpOp","string",false],["Chassi","http://www.portalfiscal.inf.br/nfe chassi","string",false],["CCor","http://www.portalfiscal.inf.br/nfe cCor","string",false],["XCor","http://www.portalfiscal.inf.br/nfe xCor","string",false],["Pot","http://www.portalfiscal.inf.br/nfe pot","string",false],["Cilin","http://www.portalfiscal.inf.br/nfe cilin","string",false],["PesoL","http://www.portalfiscal.inf.br/nfe pesoL","string",false],["PesoB","http://www.portalfiscal.inf.br/nfe pesoB","string",false],["NSerie","http://www.portalfiscal.inf.br/nfe nSerie","string",false],["TpComb","http://www.portalfiscal.inf.br/nfe tpComb","string",false],["NMotor","http://www.portalfiscal.inf.br/nfe nMotor","string",false],["CMT","http://www.portalfiscal.inf.br/nfe CMT","string",false],["Dist","http://www.portalfiscal.inf.br/nfe dist","string",false],["AnoMod","http://www.portalfiscal.inf.br/nfe anoMod","string",false],["AnoFab","http://www.portalfiscal.inf.br/nfe anoFab","string",false],["TpPint","http://www.portalfiscal.inf.br/nfe tpPint","string",false],["TpVeic","http://www.portalfiscal.inf.br/nfe tpVeic","string",false],["EspVeic","http://www.portalfiscal.inf.br/nfe espVeic","string",false],["VIN","http://www.portalfiscal.inf.br/nfe VIN","string",false],["CondVeic","http://www.portalfiscal.inf.br/nfe condVeic","string",false],["CMod","http://www.portalfiscal.inf.br/nfe cMod","string",false],["CCorDENATRAN","http://www.portalfiscal.inf.br/nfe cCorDENATRAN","string",false],["Lota","http://www.portalfiscal.inf.br/nfe lota","string",false],["TpRest","http://www.portalfiscal.inf.br/nfe tpRest","string",false]],"TNFeInfNFeEmit":[["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfe CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfe xNome","string",false],["XFant","http://www.portalfiscal.inf.br/nfe xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/nfe enderEmit","TEnderEmi",false],["IE","http://www.portalfiscal.inf.br/nfe IE,omitempty","TIe",false],["IEST","http://www.portalfiscal.inf.br/nfe IEST,omitempty","TIeST",false],["IM","http://www.portalfiscal.inf.br/nfe IM,omitempty","string",false],["CNAE","http://www.portalfiscal.inf.br/nfe CNAE,omitempty","string",false],["CRT","http://www.portalfiscal.inf.br/nfe CRT","string",false],["TpRegimeIBSCBS","http://www.portalfiscal.inf.br/nfe tpRegimeIBSCBS,omitempty","string",false],["ISUFEmit","http://www.portalfiscal.inf.br/nfe ISUFEmit,omitempty","string",false]],"TNFeInfNFeExporta":[["UFSaidaPais","http://www.portalfiscal.inf.br/nfe UFSaidaPais","TUFEmi",false],["XLocExporta","http://www.portalfiscal.inf.br/nfe xLocExporta","string",false],["XLocDespacho","http://www.portalfiscal.inf.br/nfe xLocDespacho,omitempty","string",false]],"TNFeInfNFeIde":[["CUF","http://www.portalfiscal.inf.br/nfe cUF","TCodUFIBGE",false],["CNF","http://www.portalfiscal.inf.br/nfe cNF","string",false],["NatOp","http://www.portalfiscal.inf.br/nfe natOp","string",false],["Mod","http://www.portalfiscal.inf.br/nfe mod","TMod",false],["Serie","http://www.portalfiscal.inf.br/nfe serie","TSerie",false],["NNF","http://www.portalfiscal.inf.br/nfe nNF","TNF",false],["DhEmi","http://www.portalfiscal.inf.br/nfe dhEmi","TDateTimeUTC",false],["DhSaiEnt","http://www.portalfiscal.inf.br/nfe dhSaiEnt,omitempty","TDateTimeUTC",false],["DPrevEntrega","http://www.portalfiscal.inf.br/nfe dPrevEntrega,omitempty","TData",false],["TpNF","http://www.portalfiscal.inf.br/nfe tpNF","string",false],["IDDest","http://www.portalfiscal.inf.br/nfe idDest","string",false],["CMunFG","http://www.portalfiscal.inf.br/nfe cMunFG","TCodMunIBGE",false],["CMunFGIBS","http://www.portalfiscal.inf.br/nfe cMunFGIBS,omitempty","TCodMunIBGE",false],["TpImp","http://www.portalfiscal.inf.br/nfe tpImp","string",false],["TpEmis","http://www.portalfiscal.inf.br/nfe tpEmis","string",false],["CDV","http://www.portalfiscal.inf.br/nfe cDV","string",false],["TpAmb","http://www.portalfiscal.inf.br/nfe tpAmb","TAmb",false],["FinNFe","http://www.portalfiscal.inf.br/nfe finNFe","TFinNFe",false],["TpNFDebito","http://www.portalfiscal.inf.br/nfe tpNFDebito,omitempty","TTpNFDebito",false],["TpNFCredito","http://www.portalfiscal.inf.br/nfe tpNFCredito,omitempty","TTpNFCredito",false],["IndFinal","http://www.portalfiscal.inf.br/nfe indFinal","string",false],["IndPres","http://www.portalfiscal.inf.br/nfe indPres","string",false],["IndIntermed","http://www.portalfiscal.inf.br/nfe indIntermed,omitempty","string",false],["CIndOp","http://www.portalfiscal.inf.br/nfe cIndOp,omitempty","string",false],["ProcEmi","http://www.portalfiscal.inf.br/nfe procEmi","TProcEmi",false],["VerProc","http://www.portalfiscal.inf.br/nfe verProc","string",false],["DhCont","http://www.portalfiscal.inf.br/nfe dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/nfe xJust,omitempty","string",false],["NFref","http://www.portalfiscal.inf.br/nfe NFref,omitempty","TNFeInfNFeIdeNFref",true],["GCompraGov","http://www.portalfiscal.inf.br/nfe gCompraGov,omitempty","TCompraGov",false],["GPagAntecipado","http://www.portalfiscal.inf.br/nfe gPagAntecipado,omitempty","TNFeInfNFeIdeGPagAntecipado",false]],"TNFeInfNFeIdeGPagAntecipado":[["RefNFe","http://www.portalfiscal.inf.br/nfe refNFe,omitempty","TChNFe",true]],"TNFeInfNFeIdeNFref":[["RefNFe","http://www.portalfiscal.inf.br/nfe refNFe,omitempty","TChNFe",false],["RefNFeSig","http://www.portalfiscal.inf.br/nfe refNFeSig,omitempty","TChNFe",false],["RefNF","http://www.portalfiscal.inf.br/nfe refNF,omitempty","TNFeInfNFeIdeNFrefRefNF",false],["RefNFP","http://www.portalfiscal.inf.br/nfe refNFP,omitempty","TNFeInfNFeIdeNFrefRefNFP",false],["RefCTe","http://www.portalfiscal.inf.br/nfe refCTe,omitempty","TChNFe",false],["RefECF","http://www.portalfiscal.inf.br/nfe refECF,omitempty","TNFeInfNFeIdeNFrefRefECF",false]],"TNFeInfNFeIdeNFrefRefECF":[["Mod","http://www.portalfiscal.inf.br/nfe mod","string",false],["NECF","http://www.portalfiscal.inf.br/nfe nECF","string",false],["NCOO","http://www.portalfiscal.inf.br/nfe nCOO","string",false]],"TNFeInfNFeIdeNFrefRefNF":[["CUF","http://www.portalfiscal.inf.br/nfe cUF","TCodUFIBGE",false],["AAMM","http://www.portalfiscal.inf.br/nfe AAMM","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ","TCNPJ",false],["Mod","http://www.portalfiscal.inf.br/nfe mod","string",false],["Serie","http://www.portalfiscal.inf.br/nfe serie","TSerie",false],["NNF","http://www.portalfiscal.inf.br/nfe nNF","TNF",false]],"TNFeInfNFeIdeNFrefRefNFP":[["CUF","http://www.portalfiscal.inf.br/nfe cUF","TCodUFIBGE",false],["AAMM","http://www.portalfiscal.inf.br/nfe AAMM","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfe CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/nfe IE","TIeDest",false],["Mod","http://www.portalfiscal.inf.br/nfe mod","string",false],["Serie","http://www.portalfiscal.inf.br/nfe serie","TSerie",false],["NNF","http://www.portalfiscal.inf.br/nfe nNF","TNF",false]],"TNFeInfNFeInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/nfe infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/nfe infCpl,omitempty","string",false],["ObsCont","http://www.portalfiscal.inf.br/nfe obsCont,omitempty","TNFeInfNFeInfAdicObsCont",true],["ObsFisco","http://www.portalfiscal.inf.br/nfe obsFisco,omitempty","TNFeInfNFeInfAdicObsFisco",true],["ProcRef","http://www.portalfiscal.inf.br/nfe procRef,omitempty","TNFeInfNFeInfAdicProcRef",true]],"TNFeInfNFeInfAdicObsCont":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/nfe xTexto","string",false]],"TNFeInfNFeInfAdicObsFisco":[["XCampo","xCampo,attr","string",false],["XTexto","http://www.portalfiscal.inf.br/nfe xTexto","string",false]],"TNFeInfNFeInfAdicProcRef":[["NProc","http://www.portalfiscal.inf.br/nfe nProc","string",false],["IndProc","http://www.portalfiscal.inf.br/nfe indProc","string",false],["TpAto","http://www.portalfiscal.inf.br/nfe tpAto,omitempty","string",false]],"TNFeInfNFeInfIntermed":[["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ","TCNPJ",false],["IDCadIntTran","http://www.portalfiscal.inf.br/nfe idCadIntTran","string",false]],"TNFeInfNFeInfPAA":[["CNPJPAA","http://www.portalfiscal.inf.br/nfe CNPJPAA","TCNPJ",false],["PAASignature","http://www.portalfiscal.inf.br/nfe PAASignature","TNFeInfNFeInfPAAPAASignature",false]],"TNFeInfNFeInfPAAPAASignature":[["SignatureValue","http://www.portalfiscal.inf.br/nfe SignatureValue","Base64Binary",false],["RSAKeyValue","http://www.portalfiscal.inf.br/nfe RSAKeyValue","TRSAKeyValueType",false]],"TNFeInfNFeInfSolicNFF":[["XSolic","http://www.portalfiscal.inf.br/nfe xSolic","string",false]],"TNFeInfNFePag":[["DetPag","http://www.portalfiscal.inf.br/nfe detPag,omitempty","TNFeInfNFePagDetPag",true],["VTroco","http://www.portalfiscal.inf.br/nfe vTroco,omitempty","TDec1302",false]],"TNFeInfNFePagDetPag":[["IndPag","http://www.portalfiscal.inf.br/nfe indPag,omitempty","string",false],["TPag","http://www.portalfiscal.inf.br/nfe tPag","string",false],["XPag","http://www.portalfiscal.inf.br/nfe xPag,omitempty","string",false],["VPag","http://www.portalfiscal.inf.br/nfe vPag","TDec1302",false],["DPag","http://www.portalfiscal.inf.br/nfe dPag,omitempty","TData",false],["CNPJPag","http://www.portalfiscal.inf.br/nfe CNPJPag,omitempty","TCNPJ",false],["UFPag","http://www.portalfiscal.inf.br/nfe UFPag,omitempty","TUFEmi",false],["Card","http://www.portalfiscal.inf.br/nfe card,omitempty","TNFeInfNFePagDetPagCard",false]],"TNFeInfNFePagDetPagCard":[["TpIntegra","http://www.portalfiscal.inf.br/nfe tpIntegra","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ,omitempty","TCNPJ",false],["TBand","http://www.portalfiscal.inf.br/nfe tBand,omitempty","string",false],["CAut","http://www.portalfiscal.inf.br/nfe cAut,omitempty","string",false],["CNPJReceb","http://www.portalfiscal.inf.br/nfe CNPJReceb,omitempty","TCNPJ",false],["IDTermPag","http://www.portalfiscal.inf.br/nfe idTermPag,omitempty","string",false]],"TNFeInfNFeSupl":[["QRCode","http://www.portalfiscal.inf.br/nfe qrCode","string",false],["URLChave","http://www.portalfiscal.inf.br/nfe urlChave","string",false]],"TNFeInfNFeTotal":[["VProdLiqTot","http://www.portalfiscal.inf.br/nfe vProdLiqTot,omitempty","TDec1302",false],["ICMSTot","http://www.portalfiscal.inf.br/nfe ICMSTot","TNFeInfNFeTotalICMSTot",false],["ISSQNtot","http://www.portalfiscal.inf.br/nfe ISSQNtot,omitempty","TNFeInfNFeTotalISSQNtot",false],["RetTrib","http://www.portalfiscal.inf.br/nfe retTrib,omitempty","TNFeInfNFeTotalRetTrib",false],["ISTot","http://www.portalfiscal.inf.br/nfe ISTot,omitempty","TISTot",false],["IBSCBSTot","http://www.portalfiscal.inf.br/nfe IBSCBSTot,omitempty","TIBSCBSMonoTot",false],["VNFTot","http://www.portalfiscal.inf.br/nfe vNFTot,omitempty","TDec1302",false]],"TNFeInfNFeTotalICMSTot":[["VBC","http://www.portalfiscal.inf.br/nfe vBC","TDec1302",false],["VICMS","http://www.portalfiscal.inf.br/nfe vICMS","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nfe vICMSDeson","TDec1302",false],["VFCPUFDest","http://www.portalfiscal.inf.br/nfe vFCPUFDest,omitempty","TDec1302",false],["VICMSUFDest","http://www.portalfiscal.inf.br/nfe vICMSUFDest,omitempty","TDec1302",false],["VICMSUFRemet","http://www.portalfiscal.inf.br/nfe vICMSUFRemet,omitempty","TDec1302",false],["VFCP","http://www.portalfiscal.inf.br/nfe vFCP","TDec1302",false],["VBCST","http://www.portalfiscal.inf.br/nfe vBCST","TDec1302",false],["VST","http://www.portalfiscal.inf.br/nfe vST","TDec1302",false],["VFCPST","http://www.portalfiscal.inf.br/nfe vFCPST","TDec1302",false],["VFCPSTRet","http://www.portalfiscal.inf.br/nfe vFCPSTRet","TDec1302",false],["QBCMono","http://www.portalfiscal.inf.br/nfe qBCMono,omitempty","TDec1302",false],["VICMSMono","http://www.portalfiscal.inf.br/nfe vICMSMono,omitempty","TDec1302",false],["QBCMonoReten","http://www.portalfiscal.inf.br/nfe qBCMonoReten,omitempty","TDec1302",false],["VICMSMonoReten","http://www.portalfiscal.inf.br/nfe vICMSMonoReten,omitempty","TDec1302",false],["QBCMonoRet","http://www.portalfiscal.inf.br/nfe qBCMonoRet,omitempty","TDec1302",false],["VICMSMonoRet","http://www.portalfiscal.inf.br/nfe vICMSMonoRet,omitempty","TDec1302",false],["VProd","http://www.portalfiscal.inf.br/nfe vProd","TDec1302",false],["VFrete","http://www.portalfiscal.inf.br/nfe vFrete","TDec1302",false],["VSeg","http://www.portalfiscal.inf.br/nfe vSeg","TDec1302",false],["VDesc","http://www.portalfiscal.inf.br/nfe vDesc","TDec1302",false],["VII","http://www.portalfiscal.inf.br/nfe vII","TDec1302",false],["VIPI","http://www.portalfiscal.inf.br/nfe vIPI","TDec1302",false],["VIPIDevol","http://www.portalfiscal.inf.br/nfe vIPIDevol","TDec1302",false],["VPIS","http://www.portalfiscal.inf.br/nfe vPIS","TDec1302",false],["VCOFINS","http://www.portalfiscal.inf.br/nfe vCOFINS","TDec1302",false],["VOutro","http://www.portalfiscal.inf.br/nfe vOutro","TDec1302",false],["VNF","http://www.portalfiscal.inf.br/nfe vNF","TDec1302",false],["VTotTrib","http://www.portalfiscal.inf.br/nfe vTotTrib,omitempty","TDec1302",false]],"TNFeInfNFeTotalISSQNtot":[["VServ","http://www.portalfiscal.inf.br/nfe vServ,omitempty","TDec1302Opc",false],["VBC","http://www.portalfiscal.inf.br/nfe vBC,omitempty","TDec1302Opc",false],["VISS","http://www.portalfiscal.inf.br/nfe vISS,omitempty","TDec1302Opc",false],["VPIS","http://www.portalfiscal.inf.br/nfe vPIS,omitempty","TDec1302Opc",false],["VCOFINS","http://www.portalfiscal.inf.br/nfe vCOFINS,omitempty","TDec1302Opc",false],["DCompet","http://www.portalfiscal.inf.br/nfe dCompet","TData",false],["VDeducao","http://www.portalfiscal.inf.br/nfe vDeducao,omitempty","TDec1302Opc",false],["VOutro","http://www.portalfiscal.inf.br/nfe vOutro,omitempty","TDec1302Opc",false],["VDescIncond","http://www.portalfiscal.inf.br/nfe vDescIncond,omitempty","TDec1302Opc",false],["VDescCond","http://www.portalfiscal.inf.br/nfe vDescCond,omitempty","TDec1302Opc",false],["VISSRet","http://www.portalfiscal.inf.br/nfe vISSRet,omitempty","TDec1302Opc",false],["CRegTrib","http://www.portalfiscal.inf.br/nfe cRegTrib,omitempty","string",false]],"TNFeInfNFeTotalRetTrib":[["VRetPIS","http://www.portalfiscal.inf.br/nfe vRetPIS,omitempty","TDec1302Opc",false],["VRetCOFINS","http://www.portalfiscal.inf.br/nfe vRetCOFINS,omitempty","TDec1302Opc",false],["VRetCSLL","http://www.portalfiscal.inf.br/nfe vRetCSLL,omitempty","TDec1302Opc",false],["VBCIRRF","http://www.portalfiscal.inf.br/nfe vBCIRRF,omitempty","TDec1302Opc",false],["VIRRF","http://www.portalfiscal.inf.br/nfe vIRRF,omitempty","TDec1302Opc",false],["VBCRetPrev","http://www.portalfiscal.inf.br/nfe vBCRetPrev,omitempty","TDec1302Opc",false],["VRetPrev","http://www.portalfiscal.inf.br/nfe vRetPrev,omitempty","TDec1302Opc",false]],"TNFeInfNFeTransp":[["ModFrete","http://www.portalfiscal.inf.br/nfe modFrete","string",false],["Transporta","http://www.portalfiscal.inf.br/nfe transporta,omitempty","TNFeInfNFeTranspTransporta",false],["RetTransp","http://www.portalfiscal.inf.br/nfe retTransp,omitempty","TNFeInfNFeTranspRetTransp",false],["VeicTransp","http://www.portalfiscal.inf.br/nfe veicTransp,omitempty","TVeiculo",false],["Reboque","http://www.portalfiscal.inf.br/nfe reboque,omitempty","TVeiculo",true],["Vagao","http://www.portalfiscal.inf.br/nfe vagao,omitempty","string",false],["Balsa","http://www.portalfiscal.inf.br/nfe balsa,omitempty","string",false],["Vol","http://www.portalfiscal.inf.br/nfe vol,omitempty","TNFeInfNFeTranspVol",true]],"TNFeInfNFeTranspRetTransp":[["VServ","http://www.portalfiscal.inf.br/nfe vServ","TDec1302",false],["VBCRet","http://www.portalfiscal.inf.br/nfe vBCRet","TDec1302",false],["PICMSRet","http://www.portalfiscal.inf.br/nfe pICMSRet","TDec0302a04",false],["VICMSRet","http://www.portalfiscal.inf.br/nfe vICMSRet","TDec1302",false],["CFOP","http://www.portalfiscal.inf.br/nfe CFOP","string",false],["CMunFG","http://www.portalfiscal.inf.br/nfe cMunFG","TCodMunIBGE",false]],"TNFeInfNFeTranspTransporta":[["CNPJ","http://www.portalfiscal.inf.br/nfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfe CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfe xNome,omitempty","string",false],["IE","http://www.portalfiscal.inf.br/nfe IE,omitempty","TIeDest",false],["XEnder","http://www.portalfiscal.inf.br/nfe xEnder,omitempty","string",false],["XMun","http://www.portalfiscal.inf.br/nfe xMun,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/nfe UF,omitempty","TUF",false]],"TNFeInfNFeTranspVol":[["QVol","http://www.portalfiscal.inf.br/nfe qVol,omitempty","string",false],["Esp","http://www.portalfiscal.inf.br/nfe esp,omitempty","string",false],["Marca","http://www.portalfiscal.inf.br/nfe marca,omitempty","string",false],["NVol","http://www.portalfiscal.inf.br/nfe nVol,omitempty","string",false],["PesoL","http://www.portalfiscal.inf.br/nfe pesoL,omitempty","TDec1203",false],["PesoB","http://www.portalfiscal.inf.br/nfe pesoB,omitempty","TDec1203",false],["Lacres","http://www.portalfiscal.inf.br/nfe lacres,omitempty","TNFeInfNFeTranspVolLacres",true]],"TNFeInfNFeTranspVolLacres":[["NLacre","http://www.portalfiscal.inf.br/nfe nLacre","string",false]],"TNFeProc":[["Versao","versao,attr","TVerNFe",false],["NFe","http://www.portalfiscal.inf.br/nfe NFe","TNFe",false],["ProtNFe","http://www.portalfiscal.inf.br/nfe protNFe","TProtNFe",false]],"TPagRef":[["RefDFe","http://www.portalfiscal.inf.br/nfe refDFe,omitempty","TChDFeRTC",true]],"TPgtoVinc":[["GPgto","http://www.portalfiscal.inf.br/nfe gPgto,omitempty","TPgtoVincGPgto",true]],"TPgtoVincGPgto":[["NPag","nPag,attr","string",false],["IDTransacao","idTransacao,attr","string",false],["TpMeioPgto","http://www.portalfiscal.inf.br/nfe tpMeioPgto","string",false],["CNPJReceb","http://www.portalfiscal.inf.br/nfe CNPJReceb","TCNPJRTC",false],["CNPJBasePSP","http://www.portalfiscal.inf.br/nfe CNPJBasePSP","TCNPJBaseRTC",false]],"TProtNFe":[["Versao","versao,attr","TVerNFe",false],["InfProt","http://www.portalfiscal.inf.br/nfe infProt","TProtNFeInfProt",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtNFeInfProt":[["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/nfe Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/nfe Exponent","Base64Binary",false]],"TRed":[["PRedAliq","http://www.portalfiscal.inf.br/nfe pRedAliq","TDec030204RTC",false],["PAliqEfet","http://www.portalfiscal.inf.br/nfe pAliqEfet","TDec030204RTC",false]],"TRetConsReciNFe":[["Versao","versao,attr","TVerNFe",false],["TpAmb","http://www.portalfiscal.inf.br/nfe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nfe verAplic","TVerAplic",false],["NRec","http://www.portalfiscal.inf.br/nfe nRec","TRec",false],["CStat","http://www.portalfiscal.inf.br/nfe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/nfe xMotivo","TMotivo",false],["CUF","http://www.portalfiscal.inf.br/nfe cUF","TCodUFIBGE",false],["DhRecbto","http://www.portalfiscal.inf.br/nfe dhRecbto","TDateTimeUTC",false],["CMsg","http://www.portalfiscal.inf.br/nfe cMsg,omitempty","string",false],["XMsg","http://www.portalfiscal.inf.br/nfe xMsg,omitempty","string",false],["ProtNFe","http://www.portalfiscal.inf.br/nfe protNFe,omitempty","TProtNFe",true]],"TRetEnviNFe":[["Versao","versao,attr","TVerNFe",false],["TpAmb","http://www.portalfiscal.inf.br/nfe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nfe verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/nfe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/nfe xMotivo","TMotivo",false],["CUF","http://www.portalfiscal.inf.br/nfe cUF","TCodUFIBGE",false],["DhRecbto","http://www.portalfiscal.inf.br/nfe dhRecbto","TDateTimeUTC",false],["InfRec","http://www.portalfiscal.inf.br/nfe infRec,omitempty","TRetEnviNFeInfRec",false],["ProtNFe","http://www.portalfiscal.inf.br/nfe protNFe,omitempty","TProtNFe",false]],"TRetEnviNFeInfRec":[["NRec","http://www.portalfiscal.inf.br/nfe nRec","TRec",false],["TMed","http://www.portalfiscal.inf.br/nfe tMed","TMed",false]],"TTransfCred":[["VIBS","http://www.portalfiscal.inf.br/nfe vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfe vCBS","TDec1302RTC",false]],"TTribBPe":[["CST","http://www.portalfiscal.inf.br/nfe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty","TEstornoCred",false]],"TTribCTe":[["CST","http://www.portalfiscal.inf.br/nfe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty","TEstornoCred",false]],"TTribCompraGov":[["PAliqIBSUF","http://www.portalfiscal.inf.br/nfe pAliqIBSUF","TDec030204RTC",false],["VTribIBSUF","http://www.portalfiscal.inf.br/nfe vTribIBSUF","TDec1302RTC",false],["PAliqIBSMun","http://www.portalfiscal.inf.br/nfe pAliqIBSMun","TDec030204RTC",false],["VTribIBSMun","http://www.portalfiscal.inf.br/nfe vTribIBSMun","TDec1302RTC",false],["PAliqCBS","http://www.portalfiscal.inf.br/nfe pAliqCBS","TDec030204RTC",false],["VTribCBS","http://www.portalfiscal.inf.br/nfe vTribCBS","TDec1302RTC",false]],"TTribNF3e":[["CST","http://www.portalfiscal.inf.br/nfe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFAg":[["CST","http://www.portalfiscal.inf.br/nfe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFCe":[["CST","http://www.portalfiscal.inf.br/nfe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty","TCIBSNFe",false],["GTribSN","http://www.portalfiscal.inf.br/nfe gTribSN,omitempty","TTribSN",false]],"TTribNFCom":[["CST","http://www.portalfiscal.inf.br/nfe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFGas":[["CST","http://www.portalfiscal.inf.br/nfe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFe":[["CST","http://www.portalfiscal.inf.br/nfe CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfe cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfe indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/nfe gIBSCBSMono,omitempty","TMonofasia",false],["GTransfCred","http://www.portalfiscal.inf.br/nfe gTransfCred,omitempty","TTransfCred",false],["GAjusteCompet","http://www.portalfiscal.inf.br/nfe gAjusteCompet,omitempty","TAjusteCompet",false],["GTribSN","http://www.portalfiscal.inf.br/nfe gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty","TEstornoCred",false],["GCredPresOper","http://www.portalfiscal.inf.br/nfe gCredPresOper,omitempty","TCredPresOper",false],["GCredPresIBSZFM","http://www.portalfiscal.inf.br/nfe gCredPresIBSZFM,omitempty","TCredPresIBSZFM",false]],"TTribRegular":[["CSTReg","http://www.portalfiscal.inf.br/nfe CSTReg","TCST",false],["CClassTribReg","http://www.portalfiscal.inf.br/nfe cClassTribReg","TcClassTrib",false],["PAliqEfetRegIBSUF","http://www.portalfiscal.inf.br/nfe pAliqEfetRegIBSUF","TDec030204RTC",false],["VTribRegIBSUF","http://www.portalfiscal.inf.br/nfe vTribRegIBSUF","TDec1302RTC",false],["PAliqEfetRegIBSMun","http://www.portalfiscal.inf.br/nfe pAliqEfetRegIBSMun","TDec030204RTC",false],["VTribRegIBSMun","http://www.portalfiscal.inf.br/nfe vTribRegIBSMun","TDec1302RTC",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfe pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfe vTribRegCBS","TDec1302RTC",false]],"TTribSN":[["GIBSSN","http://www.portalfiscal.inf.br/nfe gIBSSN,omitempty","TTribSNGIBSSN",false],["GCBSSN","http://www.portalfiscal.inf.br/nfe gCBSSN","TTribSNGCBSSN",false]],"TTribSNGCBSSN":[["PCBSSN","http://www.portalfiscal.inf.br/nfe pCBSSN","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/nfe vCBSSN","TDec1302RTC",false]],"TTribSNGIBSSN":[["PIBSSN","http://www.portalfiscal.inf.br/nfe pIBSSN","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/nfe vIBSSN","TDec1302RTC",false]],"TVeiculo":[["Placa","http://www.portalfiscal.inf.br/nfe placa","string",false],["UF","http://www.portalfiscal.inf.br/nfe UF,omitempty","TUF",false],["RNTC","http://www.portalfiscal.inf.br/nfe RNTC,omitempty","string",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
