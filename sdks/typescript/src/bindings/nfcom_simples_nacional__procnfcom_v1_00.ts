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
export type TAjusteNFComAnt = string;
export type TAjusteNFComAntV2 = string;
export type TAmb = string;
export type TAssinante = string;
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
export type TCRT = string;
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
export type TCompFat = string;
export type TCompet = string;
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
export type TDec0302a04 = string;
export type TDec0302a04Max100 = string;
export type TDec0302a04Opc = string;
export type TDec0303 = string;
export type TDec0303Opc = string;
export type TDec04020408 = string;
export type TDec0503 = string;
export type TDec0803 = string;
export type TDec0803Opc = string;
export type TDec0804 = string;
export type TDec0804Opc = string;
export type TDec0906 = string;
export type TDec0906Opc = string;
export type TDec0908 = string;
export type TDec0908Opc = string;
export type TDec11001104 = string;
export type TDec1104 = string;
export type TDec1104OpRTC = string;
export type TDec1104Opc = string;
export type TDec1203 = string;
export type TDec1203Opc = string;
export type TDec1204 = string;
export type TDec1204Opc = string;
export type TDec1302 = string;
export type TDec1302Opc = string;
export type TDec13021304 = string;
export type TDec13021306 = string;
export type TDec13021308 = string;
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
export interface TEmpresaSoft {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
    XContato: string;
    Email: TEmail;
    Fone: string;
}
export interface TEndeDest {
    XLgr: string;
    Nro: string;
    XCpl?: string;
    XBairro: string;
    CMun: TCodMunIBGE;
    XMun: string;
    CEP: string;
    UF: TUF;
    CPais?: string;
    XPais?: string;
    Fone?: string;
    Email?: TEmail;
}
export interface TEndeEmi {
    XLgr: string;
    Nro: string;
    XCpl?: string;
    XBairro: string;
    CMun: TCodMunIBGE;
    XMun: string;
    CEP: string;
    UF: TUF;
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
export interface TEnviNFCom {
    Versao: TVerNFCom;
    IDLote: TIDLote;
    NFCom: ReadonlyArray<TNFCom>;
}
export interface TEstornoCred {
    VIBSEstCred: TDec1302RTC;
    VCBSEstCred: TDec1302RTC;
}
export type TFatNFCom = string;
export type TFinNFCom = string;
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
    PFCP?: TDec0302a04Opc;
    VFCP?: TDec1302;
}
export interface TImpICMS20 {
    CST: string;
    PRedBC: TDec0302Opc;
    VBC: TDec1302;
    PICMS: TDec0302;
    VICMS: TDec1302;
    VICMSDeson?: TDec1302;
    CBenef?: string;
    PFCP?: TDec0302a04Opc;
    VFCP?: TDec1302;
}
export interface TImpICMS40 {
    CST: string;
    VICMSDeson?: TDec1302;
    CBenef?: string;
}
export interface TImpICMS51 {
    CST: string;
    VICMSDeson?: TDec1302;
    CBenef?: string;
}
export interface TImpICMS90 {
    CST: string;
    VBC?: TDec1302;
    PICMS?: TDec0302;
    VICMS?: TDec1302;
    VICMSDeson?: TDec1302;
    CBenef?: string;
    PFCP?: TDec0302a04Opc;
    VFCP?: TDec1302;
}
export interface TImpICMSSN {
    CST: string;
    IndSN: string;
}
export interface TImpGICMSPrevistoPagtoAntecip {
    VICMSPrevisto: TDec1302;
}
export interface TImpICMSUFDest {
    CUFDest: TCodUFIBGE;
    VBCUFDest: TDec1302;
    PFCPUFDest: TDec0302;
    PICMSUFDest: TDec0302;
    VFCPUFDest: TDec1302;
    VICMSUFDest: TDec1302;
    VICMSUFEmi: TDec1302;
    CBenefUFDest?: string;
}
export interface TImpPIS {
    CST: string;
    VBC: TDec1302;
    PPIS: TDec0302a04;
    VPIS: TDec1302;
}
export interface TImpCOFINS {
    CST: string;
    VBC: TDec1302;
    PCOFINS: TDec0302a04;
    VCOFINS: TDec1302;
}
export interface TImpFUST {
    VBC: TDec1302;
    PFUST: TDec0302a04;
    VFUST: TDec1302;
}
export interface TImpFUNTTEL {
    VBC: TDec1302;
    PFUNTTEL: TDec0302a04;
    VFUNTTEL: TDec1302;
}
export interface TImpRetTrib {
    VRetPIS: TDec13021308;
    VRetCOFINS: TDec13021308;
    VRetCSLL: TDec13021308;
    VBCIRRF: TDec13021308;
    VIRRF: TDec13021308;
}
export interface TImp {
    ICMS00?: TImpICMS00;
    ICMS20?: TImpICMS20;
    ICMS40?: TImpICMS40;
    ICMS51?: TImpICMS51;
    ICMS90?: TImpICMS90;
    ICMSSN?: TImpICMSSN;
    GICMSPrevistoPagtoAntecip?: TImpGICMSPrevistoPagtoAntecip;
    ICMSUFDest: ReadonlyArray<TImpICMSUFDest>;
    IndSemCST?: string;
    PIS?: TImpPIS;
    COFINS?: TImpCOFINS;
    FUST?: TImpFUST;
    FUNTTEL?: TImpFUNTTEL;
    RetTrib?: TImpRetTrib;
    IBSCBS?: TTribNFCom;
}
export type TIndDoacao = string;
export type TIndIEDest = string;
export type TJust = string;
export type TLatitude = string;
export type TLongitude = string;
export type TMed = string;
export type TModNFCom = string;
export type TModNFPapel = string;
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
export type TMotAjuste = string;
export type TMotSub = string;
export type TMotivo = string;
export type TNF = string;
export interface TNFComInfNFComIde {
    CUF: TCodUFIBGE;
    TpAmb: TAmb;
    Mod: TModNFCom;
    Serie: TSerie;
    NNF: TNF;
    CNF: string;
    CDV: string;
    DhEmi: TDateTimeUTC;
    TpEmis: TtpEmis;
    NSiteAutoriz: string;
    CMunFG: TCodMunIBGE;
    FinNFCom: TFinNFCom;
    TpFat: TFatNFCom;
    VerProc: string;
    IndPrePago?: string;
    IndCessaoMeiosRede?: string;
    IndNotaEntrada?: string;
    DhCont?: TDateTimeUTC;
    XJust?: string;
    GCompraGov?: TCompraGovReduzido;
    TpPagAnt?: TPagAnt;
}
export interface TNFComInfNFComEmit {
    CNPJ: TCNPJ;
    IE: TIe;
    IEUFDest?: string;
    CRT: TCRT;
    XNome: string;
    XFant?: string;
    EnderEmit: TEndeEmi;
    ISUFEmit?: string;
    TpRegimeIBSCBS?: TRegimeIBSCBS;
}
export interface TNFComInfNFComDest {
    XNome: string;
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IDOutros?: string;
    IndIEDest: TIndIEDest;
    IE?: TIeDest;
    IM?: string;
    EnderDest: TEndeDest;
}
export interface TNFComInfNFComAssinante {
    InnerXML: string;
}
export interface TNFComInfNFComGSubGNF {
    CNPJ: TCNPJ;
    Mod: TModNFPapel;
    Serie: string;
    NNF: TNF;
    CompetEmis: TCompet;
    Hash115?: string;
}
export interface TNFComInfNFComGSub {
    ChNFCom?: TChDFe;
    GNF?: TNFComInfNFComGSubGNF;
    MotSub: TMotSub;
}
export interface TNFComInfNFComGCofatGNF {
    CNPJ: TCNPJ;
    Mod: TModNFPapel;
    Serie: string;
    NNF: TNF;
    CompetEmis: TCompet;
    Hash115?: string;
}
export interface TNFComInfNFComGCofat {
    ChNFComLocal?: TChDFe;
    GNF?: TNFComInfNFComGCofatGNF;
}
export interface TNFComInfNFComDetProdGPagAntecipado {
    ChDFePagAnt: TChDFe;
    NItemPagAnt?: string;
}
export interface TNFComInfNFComDetProd {
    CProd: string;
    XProd: string;
    CClass: string;
    CFOP?: TCFOP;
    CNPJLD?: TCNPJ;
    UMed: TUMedItem;
    QFaturada: TDec11001104;
    VItem: string;
    VDesc?: TDec1302Opc;
    VOutro?: TDec1302Opc;
    VProd: string;
    VItemLiq?: string;
    VProdLiq?: string;
    DExpiracao?: TData;
    IndDevolucao?: string;
    CNPJCobrTerc?: TCNPJ;
    GPagAntecipado?: TNFComInfNFComDetProdGPagAntecipado;
}
export interface TNFComInfNFComDetGProcRefGIBSCBS {
    VBC: TDec1302RTC;
    VIBSUF: TDec1302RTC;
    VIBSMun: TDec1302RTC;
    VCBS: TDec1302RTC;
}
export interface TNFComInfNFComDetGProcRefGProc {
    TpProc: TProcesso;
    NProcesso: string;
}
export interface TNFComInfNFComDetGProcRef {
    VItem: string;
    QFaturada: TDec11001104;
    VProd: string;
    VDesc?: TDec1302Opc;
    VOutro?: TDec1302Opc;
    IndDevolucao?: string;
    VBC?: TDec1302;
    PICMS?: TDec0302;
    VICMS?: TDec1302;
    VPIS?: TDec1302;
    VCOFINS?: TDec1302;
    VFCP?: TDec1302;
    GIBSCBS?: TNFComInfNFComDetGProcRefGIBSCBS;
    GProc: ReadonlyArray<TNFComInfNFComDetGProcRefGProc>;
}
export interface TNFComInfNFComDetGRessarc {
    TpRessarc: TRessarcimento;
    DRef: TData;
    NProcesso?: string;
    NProtReclama?: string;
    XObs?: string;
}
export interface TNFComInfNFComDet {
    NItem: string;
    ChNFComAnt?: TChDFe;
    NItemAnt?: string;
    IndNFComAntPapelFatCentral?: string;
    Prod: TNFComInfNFComDetProd;
    Imposto: TImp;
    GProcRef?: TNFComInfNFComDetGProcRef;
    GRessarc?: TNFComInfNFComDetGRessarc;
    InfAdProd?: string;
}
export interface TNFComInfNFComPgtoVinc {
    Pgto: ReadonlyArray<TPagamentoRTC>;
}
export interface TNFComInfNFComTotalICMSTot {
    VBC: TDec1302;
    VICMS: TDec1302;
    VICMSDeson: TDec1302;
    VFCP: TDec1302;
}
export interface TNFComInfNFComTotalVRetTribTot {
    VRetPIS: TDec1302;
    VRetCOFINS: TDec1302;
    VRetCSLL: TDec1302;
    VIRRF: TDec1302;
}
export interface TNFComInfNFComTotal {
    VProd: TDec1302;
    VProdLiq?: TDec1302;
    ICMSTot: TNFComInfNFComTotalICMSTot;
    VCOFINS: TDec1302;
    VPIS: TDec1302;
    VFUNTTEL: TDec1302;
    VFUST: TDec1302;
    VRetTribTot: TNFComInfNFComTotalVRetTribTot;
    VDesc: TDec1302;
    VOutro: TDec1302;
    VNF: TDec1302;
    IBSCBSTot?: TIBSCBSTot;
    VTotDFe?: TDec1302;
}
export interface TNFComInfNFComGFidelidade {
    QtdSaldoPts: string;
    DRefSaldoPts: TData;
    QtdPtsResg: string;
    DRefResgPts: TData;
}
export interface TNFComInfNFComGFatGPIX {
    URLQRCodePIX: string;
}
export interface TNFComInfNFComGFat {
    CompetFat: TCompet;
    DVencFat: TData;
    DPerUsoIni?: TData;
    DPerUsoFim?: TData;
    CodBarras: string;
    CodDebAuto?: string;
    CodBanco?: string;
    CodAgencia?: string;
    EnderCorresp?: TEndeEmi;
    GPIX?: TNFComInfNFComGFatGPIX;
}
export interface TNFComInfNFComGFatCentral {
    CNPJ: TCNPJ;
    CUF: TCodUFIBGE;
}
export interface TNFComInfNFComAutXML {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
}
export interface TNFComInfNFComInfAdic {
    InfAdFisco?: string;
    InfCpl: ReadonlyArray<string>;
}
export interface TNFComInfNFCom {
    Versao: TVerNFCom;
    ID: string;
    Ide: TNFComInfNFComIde;
    Emit: TNFComInfNFComEmit;
    Dest: TNFComInfNFComDest;
    Assinante: TNFComInfNFComAssinante;
    GSub?: TNFComInfNFComGSub;
    GCofat?: TNFComInfNFComGCofat;
    Det: ReadonlyArray<TNFComInfNFComDet>;
    PgtoVinc?: TNFComInfNFComPgtoVinc;
    Total: TNFComInfNFComTotal;
    GFidelidade?: TNFComInfNFComGFidelidade;
    GFat?: TNFComInfNFComGFat;
    GFatCentral?: TNFComInfNFComGFatCentral;
    AutXML: ReadonlyArray<TNFComInfNFComAutXML>;
    InfAdic?: TNFComInfNFComInfAdic;
    GRespTec?: TRespTec;
}
export interface TNFComInfNFComSupl {
    QRCodNFCom: string;
}
export interface TNFCom {
    InfNFCom: TNFComInfNFCom;
    InfNFComSupl: TNFComInfNFComSupl;
    Signature: SignatureType;
}
export type TNSU = string;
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
export type TProcEmi = string;
export type TProcesso = string;
export type TProt = string;
export interface TProtNFComInfProt {
    ID?: ID;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    ChNFCom: TChDFe;
    DhRecbto: TDateTimeUTC;
    NProt?: TProt;
    DigVal?: DigestValueType;
    CStat: string;
    XMotivo: TMotivo;
}
export interface TProtNFComInfFisco {
    CMsg: string;
    XMsg: TMotivo;
}
export interface TProtNFCom {
    Versao: TVerNFCom;
    InfProt: TProtNFComInfProt;
    InfFisco?: TProtNFComInfFisco;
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
export type TRessarcimento = string;
export interface TRetEnviNFComInfRec {
    NRec: TRec;
    DhRecbto: TDateTimeUTC;
    TMed: string;
}
export interface TRetEnviNFCom {
    Versao: TVerNFCom;
    TpAmb: TAmb;
    CUF: TCodUFIBGE;
    VerAplic: TVerAplic;
    CStat: TStat;
    XMotivo: TMotivo;
    InfRec?: TRetEnviNFComInfRec;
}
export interface TRetNFCom {
    Versao: TVerNFCom;
    TpAmb: TAmb;
    CUF: TCodUFIBGE;
    VerAplic: TVerAplic;
    CStat: TStat;
    XMotivo: TMotivo;
    ProtNFCom?: TProtNFCom;
}
export type TSegCodBarra = string;
export type TSerie = string;
export type TServ = string;
export type TStat = string;
export type TString = string;
export type TStringRTC = string;
export type TTarifa = string;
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
export type TUMedItem = string;
export type TUF = string;
export type TUFSemEX = string;
export type TUtilizacao = string;
export type TVerAplic = string;
export type TVerNFCom = string;
export type Tano = string;
export type TcClassTrib = string;
export type TcCredPres = string;
export type TtpEmis = string;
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
export type Integer = string;
export type String = string;
export interface NFComProcContent {
    Versao: TVerNFCom;
    IpTransmissor?: TIPv4;
    NPortaCon?: string;
    DhConexao?: TDateTimeUTC;
    NFCom: TNFCom;
    ProtNFCom: TProtNFCom;
}
export interface NFComProc {
    XMLName: string;
    Content: NFComProcContent;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"NFComProc":[["XMLName","http://www.portalfiscal.inf.br/nfcom nfcomProc","string",false],["Content","","NFComProcContent",false]],"NFComProcContent":[["Versao","versao,attr","TVerNFCom",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","TDateTimeUTC",false],["NFCom","http://www.portalfiscal.inf.br/nfcom NFCom","TNFCom",false],["ProtNFCom","http://www.portalfiscal.inf.br/nfcom protNFCom","TProtNFCom",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TALCZFMCBS":[["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfcom pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfcom vTribRegCBS","TDec1302RTC",false]],"TALCZFMCBSNFe":[["TpALCZFMCBS","http://www.portalfiscal.inf.br/nfcom tpALCZFMCBS","string",false],["NProcSuframa","http://www.portalfiscal.inf.br/nfcom nProcSuframa,omitempty","string",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfcom pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfcom vTribRegCBS","TDec1302RTC",false]],"TAjusteCompet":[["CompetApur","http://www.portalfiscal.inf.br/nfcom competApur","TCompetApur",false],["VIBS","http://www.portalfiscal.inf.br/nfcom vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false]],"TCIBS":[["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nfcom gIBSUF","TCIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfcom gIBSMun","TCIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfcom vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nfcom gCBS","TCIBSGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nfcom gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfcom gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfcom pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfcom gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfcom gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nfcom gALCZFMCBS,omitempty","TALCZFMCBS",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false]],"TCIBSGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfcom pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfcom gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfcom gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfcom vIBSMun","TDec1302RTC",false]],"TCIBSGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfcom pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfcom gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfcom gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfcom vIBSUF","TDec1302RTC",false]],"TCIBSNFe":[["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nfcom gIBSUF","TCIBSNFeGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfcom gIBSMun","TCIBSNFeGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfcom vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nfcom gCBS","TCIBSNFeGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nfcom gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfcom gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSNFeGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfcom pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfcom gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfcom gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nfcom gALCZFMCBS,omitempty","TALCZFMCBSNFe",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false]],"TCIBSNFeGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfcom pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfcom gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfcom gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfcom vIBSMun","TDec1302RTC",false]],"TCIBSNFeGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfcom pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfcom gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfcom gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfcom vIBSUF","TDec1302RTC",false]],"TCompraGov":[["TpEnteGov","http://www.portalfiscal.inf.br/nfcom tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nfcom pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nfcom tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nfcom refDFeAnt,omitempty","TChDFeRTC",true]],"TCompraGovReduzido":[["TpEnteGov","http://www.portalfiscal.inf.br/nfcom tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nfcom pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nfcom tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nfcom refDFeAnt,omitempty","TChDFeRTC",true]],"TCredPres":[["PCredPres","http://www.portalfiscal.inf.br/nfcom pCredPres","TDec030204RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfcom vCredPres,omitempty","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfcom vCredPresCondSus,omitempty","TDec1302RTC",false]],"TCredPresIBSZFM":[["CompetApur","http://www.portalfiscal.inf.br/nfcom competApur","TCompetApur",false],["TpCredPresIBSZFM","http://www.portalfiscal.inf.br/nfcom tpCredPresIBSZFM","TTpCredPresIBSZFM",false],["VCredPresIBSZFM","http://www.portalfiscal.inf.br/nfcom vCredPresIBSZFM","TDec1302RTC",false]],"TCredPresOper":[["VBCCredPres","http://www.portalfiscal.inf.br/nfcom vBCCredPres","TDec1302RTC",false],["CCredPres","http://www.portalfiscal.inf.br/nfcom cCredPres","TcCredPres",false],["GIBSCredPres","http://www.portalfiscal.inf.br/nfcom gIBSCredPres,omitempty","TCredPres",false],["GCBSCredPres","http://www.portalfiscal.inf.br/nfcom gCBSCredPres,omitempty","TCredPres",false]],"TDevTrib":[["PDevTrib","http://www.portalfiscal.inf.br/nfcom pDevTrib,omitempty","TDec030204RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false]],"TDif":[["PDif","http://www.portalfiscal.inf.br/nfcom pDif","TDec030204RTC",false],["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false]],"TEmpresaSoft":[["CNPJ","http://www.portalfiscal.inf.br/nfcom CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfcom CPF,omitempty","TCPF",false],["XContato","http://www.portalfiscal.inf.br/nfcom xContato","string",false],["Email","http://www.portalfiscal.inf.br/nfcom email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/nfcom fone","string",false]],"TEndeDest":[["XLgr","http://www.portalfiscal.inf.br/nfcom xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfcom nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfcom xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfcom xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nfcom cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nfcom xMun","string",false],["CEP","http://www.portalfiscal.inf.br/nfcom CEP","string",false],["UF","http://www.portalfiscal.inf.br/nfcom UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/nfcom cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/nfcom xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/nfcom fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nfcom email,omitempty","TEmail",false]],"TEndeEmi":[["XLgr","http://www.portalfiscal.inf.br/nfcom xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfcom nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfcom xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfcom xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nfcom cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nfcom xMun","string",false],["CEP","http://www.portalfiscal.inf.br/nfcom CEP","string",false],["UF","http://www.portalfiscal.inf.br/nfcom UF","TUF",false],["Fone","http://www.portalfiscal.inf.br/nfcom fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nfcom email,omitempty","TEmail",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/nfcom xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfcom nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfcom xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfcom xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nfcom cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nfcom xMun","string",false],["CEP","http://www.portalfiscal.inf.br/nfcom CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/nfcom UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/nfcom cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/nfcom xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/nfcom fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nfcom email,omitempty","TEmail",false]],"TEnviNFCom":[["Versao","versao,attr","TVerNFCom",false],["IDLote","http://www.portalfiscal.inf.br/nfcom idLote","TIDLote",false],["NFCom","http://www.portalfiscal.inf.br/nfcom NFCom,omitempty","TNFCom",true]],"TEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfcom vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfcom vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nfcom vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nfcom gIBS,omitempty","TIBSCBSMonoTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nfcom gCBS,omitempty","TIBSCBSMonoTotGCBS",false],["GMono","http://www.portalfiscal.inf.br/nfcom gMono,omitempty","TIBSCBSMonoTotGMono",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TIBSCBSMonoTotGEstornoCred",false]],"TIBSCBSMonoTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfcom vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfcom vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfcom vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfcom vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nfcom gIBSUF","TIBSCBSMonoTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfcom gIBSMun","TIBSCBSMonoTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfcom vIBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfcom vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfcom vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfcom vIBSMun","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfcom vIBSUF","TDec1302RTC",false]],"TIBSCBSMonoTotGMono":[["VIBSMono","http://www.portalfiscal.inf.br/nfcom vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nfcom vCBSMono","TDec1302RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nfcom vIBSMonoReten","TDec1302RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nfcom vCBSMonoReten","TDec1302RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/nfcom vIBSMonoRet","TDec1302RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/nfcom vCBSMonoRet","TDec1302RTC",false]],"TIBSCBSTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nfcom vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nfcom gIBS","TIBSCBSTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nfcom gCBS","TIBSCBSTotGCBS",false],["GTribSN","http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty","TIBSCBSTotGTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TIBSCBSTotGEstornoCred",false]],"TIBSCBSTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false]],"TIBSCBSTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfcom vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfcom vCBSEstCred","TDec1302RTC",false]],"TIBSCBSTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nfcom gIBSUF","TIBSCBSTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfcom gIBSMun","TIBSCBSTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfcom vIBS","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfcom vIBSMun","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfcom vIBSUF","TDec1302RTC",false]],"TIBSCBSTotGTribSN":[["VIBSSN","http://www.portalfiscal.inf.br/nfcom vIBSSN","TDec1302RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/nfcom vCBSSN","TDec1302RTC",false]],"TIS":[["CSTIS","http://www.portalfiscal.inf.br/nfcom CSTIS","TCST",false],["CClassTribIS","http://www.portalfiscal.inf.br/nfcom cClassTribIS","TcClassTrib",false],["VBCIS","http://www.portalfiscal.inf.br/nfcom vBCIS,omitempty","TDec1302RTC",false],["PIS","http://www.portalfiscal.inf.br/nfcom pIS,omitempty","TDec030204RTC",false],["AdRemIS","http://www.portalfiscal.inf.br/nfcom adRemIS,omitempty","TDec030204RTC",false],["UTrib","http://www.portalfiscal.inf.br/nfcom uTrib,omitempty","string",false],["QTrib","http://www.portalfiscal.inf.br/nfcom qTrib,omitempty","TDec1104OpRTC",false],["VIS","http://www.portalfiscal.inf.br/nfcom vIS,omitempty","TDec1302RTC",false]],"TISTot":[["VIS","http://www.portalfiscal.inf.br/nfcom vIS","TDec1302RTC",false]],"TImp":[["ICMS00","http://www.portalfiscal.inf.br/nfcom ICMS00,omitempty","TImpICMS00",false],["ICMS20","http://www.portalfiscal.inf.br/nfcom ICMS20,omitempty","TImpICMS20",false],["ICMS40","http://www.portalfiscal.inf.br/nfcom ICMS40,omitempty","TImpICMS40",false],["ICMS51","http://www.portalfiscal.inf.br/nfcom ICMS51,omitempty","TImpICMS51",false],["ICMS90","http://www.portalfiscal.inf.br/nfcom ICMS90,omitempty","TImpICMS90",false],["ICMSSN","http://www.portalfiscal.inf.br/nfcom ICMSSN,omitempty","TImpICMSSN",false],["GICMSPrevistoPagtoAntecip","http://www.portalfiscal.inf.br/nfcom gICMSPrevistoPagtoAntecip,omitempty","TImpGICMSPrevistoPagtoAntecip",false],["ICMSUFDest","http://www.portalfiscal.inf.br/nfcom ICMSUFDest,omitempty","TImpICMSUFDest",true],["IndSemCST","http://www.portalfiscal.inf.br/nfcom indSemCST,omitempty","string",false],["PIS","http://www.portalfiscal.inf.br/nfcom PIS,omitempty","TImpPIS",false],["COFINS","http://www.portalfiscal.inf.br/nfcom COFINS,omitempty","TImpCOFINS",false],["FUST","http://www.portalfiscal.inf.br/nfcom FUST,omitempty","TImpFUST",false],["FUNTTEL","http://www.portalfiscal.inf.br/nfcom FUNTTEL,omitempty","TImpFUNTTEL",false],["RetTrib","http://www.portalfiscal.inf.br/nfcom retTrib,omitempty","TImpRetTrib",false],["IBSCBS","http://www.portalfiscal.inf.br/nfcom IBSCBS,omitempty","TTribNFCom",false]],"TImpCOFINS":[["CST","http://www.portalfiscal.inf.br/nfcom CST","string",false],["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302",false],["PCOFINS","http://www.portalfiscal.inf.br/nfcom pCOFINS","TDec0302a04",false],["VCOFINS","http://www.portalfiscal.inf.br/nfcom vCOFINS","TDec1302",false]],"TImpFUNTTEL":[["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302",false],["PFUNTTEL","http://www.portalfiscal.inf.br/nfcom pFUNTTEL","TDec0302a04",false],["VFUNTTEL","http://www.portalfiscal.inf.br/nfcom vFUNTTEL","TDec1302",false]],"TImpFUST":[["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302",false],["PFUST","http://www.portalfiscal.inf.br/nfcom pFUST","TDec0302a04",false],["VFUST","http://www.portalfiscal.inf.br/nfcom vFUST","TDec1302",false]],"TImpGICMSPrevistoPagtoAntecip":[["VICMSPrevisto","http://www.portalfiscal.inf.br/nfcom vICMSPrevisto","TDec1302",false]],"TImpICMS00":[["CST","http://www.portalfiscal.inf.br/nfcom CST","string",false],["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nfcom pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nfcom vICMS","TDec1302",false],["PFCP","http://www.portalfiscal.inf.br/nfcom pFCP,omitempty","TDec0302a04Opc",false],["VFCP","http://www.portalfiscal.inf.br/nfcom vFCP,omitempty","TDec1302",false]],"TImpICMS20":[["CST","http://www.portalfiscal.inf.br/nfcom CST","string",false],["PRedBC","http://www.portalfiscal.inf.br/nfcom pRedBC","TDec0302Opc",false],["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nfcom pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nfcom vICMS","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nfcom vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nfcom cBenef,omitempty","string",false],["PFCP","http://www.portalfiscal.inf.br/nfcom pFCP,omitempty","TDec0302a04Opc",false],["VFCP","http://www.portalfiscal.inf.br/nfcom vFCP,omitempty","TDec1302",false]],"TImpICMS40":[["CST","http://www.portalfiscal.inf.br/nfcom CST","string",false],["VICMSDeson","http://www.portalfiscal.inf.br/nfcom vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nfcom cBenef,omitempty","string",false]],"TImpICMS51":[["CST","http://www.portalfiscal.inf.br/nfcom CST","string",false],["VICMSDeson","http://www.portalfiscal.inf.br/nfcom vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nfcom cBenef,omitempty","string",false]],"TImpICMS90":[["CST","http://www.portalfiscal.inf.br/nfcom CST","string",false],["VBC","http://www.portalfiscal.inf.br/nfcom vBC,omitempty","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nfcom pICMS,omitempty","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nfcom vICMS,omitempty","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nfcom vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nfcom cBenef,omitempty","string",false],["PFCP","http://www.portalfiscal.inf.br/nfcom pFCP,omitempty","TDec0302a04Opc",false],["VFCP","http://www.portalfiscal.inf.br/nfcom vFCP,omitempty","TDec1302",false]],"TImpICMSSN":[["CST","http://www.portalfiscal.inf.br/nfcom CST","string",false],["IndSN","http://www.portalfiscal.inf.br/nfcom indSN","string",false]],"TImpICMSUFDest":[["CUFDest","cUFDest,attr","TCodUFIBGE",false],["VBCUFDest","http://www.portalfiscal.inf.br/nfcom vBCUFDest","TDec1302",false],["PFCPUFDest","http://www.portalfiscal.inf.br/nfcom pFCPUFDest","TDec0302",false],["PICMSUFDest","http://www.portalfiscal.inf.br/nfcom pICMSUFDest","TDec0302",false],["VFCPUFDest","http://www.portalfiscal.inf.br/nfcom vFCPUFDest","TDec1302",false],["VICMSUFDest","http://www.portalfiscal.inf.br/nfcom vICMSUFDest","TDec1302",false],["VICMSUFEmi","http://www.portalfiscal.inf.br/nfcom vICMSUFEmi","TDec1302",false],["CBenefUFDest","http://www.portalfiscal.inf.br/nfcom cBenefUFDest,omitempty","string",false]],"TImpPIS":[["CST","http://www.portalfiscal.inf.br/nfcom CST","string",false],["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302",false],["PPIS","http://www.portalfiscal.inf.br/nfcom pPIS","TDec0302a04",false],["VPIS","http://www.portalfiscal.inf.br/nfcom vPIS","TDec1302",false]],"TImpRetTrib":[["VRetPIS","http://www.portalfiscal.inf.br/nfcom vRetPIS","TDec13021308",false],["VRetCOFINS","http://www.portalfiscal.inf.br/nfcom vRetCofins","TDec13021308",false],["VRetCSLL","http://www.portalfiscal.inf.br/nfcom vRetCSLL","TDec13021308",false],["VBCIRRF","http://www.portalfiscal.inf.br/nfcom vBCIRRF","TDec13021308",false],["VIRRF","http://www.portalfiscal.inf.br/nfcom vIRRF","TDec13021308",false]],"TMonofasia":[["GMonoPadrao","http://www.portalfiscal.inf.br/nfcom gMonoPadrao,omitempty","TMonofasiaGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/nfcom gMonoReten,omitempty","TMonofasiaGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/nfcom gMonoRet,omitempty","TMonofasiaGMonoRet",false],["GMonoDif","http://www.portalfiscal.inf.br/nfcom gMonoDif,omitempty","TMonofasiaGMonoDif",false],["VTotIBSMonoItem","http://www.portalfiscal.inf.br/nfcom vTotIBSMonoItem","TDec1302RTC",false],["VTotCBSMonoItem","http://www.portalfiscal.inf.br/nfcom vTotCBSMonoItem","TDec1302RTC",false]],"TMonofasiaGMonoDif":[["PDifIBS","http://www.portalfiscal.inf.br/nfcom pDifIBS","TDec030204RTC",false],["VIBSMonoDif","http://www.portalfiscal.inf.br/nfcom vIBSMonoDif","TDec1302RTC",false],["PDifCBS","http://www.portalfiscal.inf.br/nfcom pDifCBS","TDec030204RTC",false],["VCBSMonoDif","http://www.portalfiscal.inf.br/nfcom vCBSMonoDif","TDec1302RTC",false]],"TMonofasiaGMonoPadrao":[["QBCMono","http://www.portalfiscal.inf.br/nfcom qBCMono","TDec1104RTC",false],["AdRemIBS","http://www.portalfiscal.inf.br/nfcom adRemIBS","TDec030204RTC",false],["AdRemCBS","http://www.portalfiscal.inf.br/nfcom adRemCBS","TDec030204RTC",false],["VIBSMono","http://www.portalfiscal.inf.br/nfcom vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nfcom vCBSMono","TDec1302RTC",false]],"TMonofasiaGMonoRet":[["QBCMonoRet","http://www.portalfiscal.inf.br/nfcom qBCMonoRet","TDec1104RTC",false],["AdRemIBSRet","http://www.portalfiscal.inf.br/nfcom adRemIBSRet","TDec030204RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/nfcom vIBSMonoRet","TDec1302RTC",false],["AdRemCBSRet","http://www.portalfiscal.inf.br/nfcom adRemCBSRet","TDec030204RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/nfcom vCBSMonoRet","TDec1302RTC",false]],"TMonofasiaGMonoReten":[["QBCMonoReten","http://www.portalfiscal.inf.br/nfcom qBCMonoReten","TDec1104RTC",false],["AdRemIBSReten","http://www.portalfiscal.inf.br/nfcom adRemIBSReten","TDec030204RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nfcom vIBSMonoReten","TDec1302RTC",false],["AdRemCBSReten","http://www.portalfiscal.inf.br/nfcom adRemCBSReten","TDec030204RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nfcom vCBSMonoReten","TDec1302RTC",false]],"TNFCom":[["InfNFCom","http://www.portalfiscal.inf.br/nfcom infNFCom","TNFComInfNFCom",false],["InfNFComSupl","http://www.portalfiscal.inf.br/nfcom infNFComSupl","TNFComInfNFComSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TNFComInfNFCom":[["Versao","versao,attr","TVerNFCom",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/nfcom ide","TNFComInfNFComIde",false],["Emit","http://www.portalfiscal.inf.br/nfcom emit","TNFComInfNFComEmit",false],["Dest","http://www.portalfiscal.inf.br/nfcom dest","TNFComInfNFComDest",false],["Assinante","http://www.portalfiscal.inf.br/nfcom assinante","TNFComInfNFComAssinante",false],["GSub","http://www.portalfiscal.inf.br/nfcom gSub,omitempty","TNFComInfNFComGSub",false],["GCofat","http://www.portalfiscal.inf.br/nfcom gCofat,omitempty","TNFComInfNFComGCofat",false],["Det","http://www.portalfiscal.inf.br/nfcom det,omitempty","TNFComInfNFComDet",true],["PgtoVinc","http://www.portalfiscal.inf.br/nfcom pgtoVinc,omitempty","TNFComInfNFComPgtoVinc",false],["Total","http://www.portalfiscal.inf.br/nfcom total","TNFComInfNFComTotal",false],["GFidelidade","http://www.portalfiscal.inf.br/nfcom gFidelidade,omitempty","TNFComInfNFComGFidelidade",false],["GFat","http://www.portalfiscal.inf.br/nfcom gFat,omitempty","TNFComInfNFComGFat",false],["GFatCentral","http://www.portalfiscal.inf.br/nfcom gFatCentral,omitempty","TNFComInfNFComGFatCentral",false],["AutXML","http://www.portalfiscal.inf.br/nfcom autXML,omitempty","TNFComInfNFComAutXML",true],["InfAdic","http://www.portalfiscal.inf.br/nfcom infAdic,omitempty","TNFComInfNFComInfAdic",false],["GRespTec","http://www.portalfiscal.inf.br/nfcom gRespTec,omitempty","TRespTec",false]],"TNFComInfNFComAssinante":[["InnerXML",",innerxml","string",false]],"TNFComInfNFComAutXML":[["CNPJ","http://www.portalfiscal.inf.br/nfcom CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfcom CPF,omitempty","TCPF",false]],"TNFComInfNFComDest":[["XNome","http://www.portalfiscal.inf.br/nfcom xNome","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfcom CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/nfcom CPF,omitempty","TCPF",false],["IDOutros","http://www.portalfiscal.inf.br/nfcom idOutros,omitempty","string",false],["IndIEDest","http://www.portalfiscal.inf.br/nfcom indIEDest","TIndIEDest",false],["IE","http://www.portalfiscal.inf.br/nfcom IE,omitempty","TIeDest",false],["IM","http://www.portalfiscal.inf.br/nfcom IM,omitempty","string",false],["EnderDest","http://www.portalfiscal.inf.br/nfcom enderDest","TEndeDest",false]],"TNFComInfNFComDet":[["NItem","nItem,attr","string",false],["ChNFComAnt","chNFComAnt,attr,omitempty","TChDFe",false],["NItemAnt","nItemAnt,attr,omitempty","string",false],["IndNFComAntPapelFatCentral","indNFComAntPapelFatCentral,attr,omitempty","string",false],["Prod","http://www.portalfiscal.inf.br/nfcom prod","TNFComInfNFComDetProd",false],["Imposto","http://www.portalfiscal.inf.br/nfcom imposto","TImp",false],["GProcRef","http://www.portalfiscal.inf.br/nfcom gProcRef,omitempty","TNFComInfNFComDetGProcRef",false],["GRessarc","http://www.portalfiscal.inf.br/nfcom gRessarc,omitempty","TNFComInfNFComDetGRessarc",false],["InfAdProd","http://www.portalfiscal.inf.br/nfcom infAdProd,omitempty","string",false]],"TNFComInfNFComDetGProcRef":[["VItem","http://www.portalfiscal.inf.br/nfcom vItem","string",false],["QFaturada","http://www.portalfiscal.inf.br/nfcom qFaturada","TDec11001104",false],["VProd","http://www.portalfiscal.inf.br/nfcom vProd","string",false],["VDesc","http://www.portalfiscal.inf.br/nfcom vDesc,omitempty","TDec1302Opc",false],["VOutro","http://www.portalfiscal.inf.br/nfcom vOutro,omitempty","TDec1302Opc",false],["IndDevolucao","http://www.portalfiscal.inf.br/nfcom indDevolucao,omitempty","string",false],["VBC","http://www.portalfiscal.inf.br/nfcom vBC,omitempty","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nfcom pICMS,omitempty","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nfcom vICMS,omitempty","TDec1302",false],["VPIS","http://www.portalfiscal.inf.br/nfcom vPIS,omitempty","TDec1302",false],["VCOFINS","http://www.portalfiscal.inf.br/nfcom vCOFINS,omitempty","TDec1302",false],["VFCP","http://www.portalfiscal.inf.br/nfcom vFCP,omitempty","TDec1302",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TNFComInfNFComDetGProcRefGIBSCBS",false],["GProc","http://www.portalfiscal.inf.br/nfcom gProc,omitempty","TNFComInfNFComDetGProcRefGProc",true]],"TNFComInfNFComDetGProcRefGIBSCBS":[["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfcom vIBSUF","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfcom vIBSMun","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false]],"TNFComInfNFComDetGProcRefGProc":[["TpProc","http://www.portalfiscal.inf.br/nfcom tpProc","TProcesso",false],["NProcesso","http://www.portalfiscal.inf.br/nfcom nProcesso","string",false]],"TNFComInfNFComDetGRessarc":[["TpRessarc","http://www.portalfiscal.inf.br/nfcom tpRessarc","TRessarcimento",false],["DRef","http://www.portalfiscal.inf.br/nfcom dRef","TData",false],["NProcesso","http://www.portalfiscal.inf.br/nfcom nProcesso,omitempty","string",false],["NProtReclama","http://www.portalfiscal.inf.br/nfcom nProtReclama,omitempty","string",false],["XObs","http://www.portalfiscal.inf.br/nfcom xObs,omitempty","string",false]],"TNFComInfNFComDetProd":[["CProd","http://www.portalfiscal.inf.br/nfcom cProd","string",false],["XProd","http://www.portalfiscal.inf.br/nfcom xProd","string",false],["CClass","http://www.portalfiscal.inf.br/nfcom cClass","string",false],["CFOP","http://www.portalfiscal.inf.br/nfcom CFOP,omitempty","TCFOP",false],["CNPJLD","http://www.portalfiscal.inf.br/nfcom CNPJLD,omitempty","TCNPJ",false],["UMed","http://www.portalfiscal.inf.br/nfcom uMed","TUMedItem",false],["QFaturada","http://www.portalfiscal.inf.br/nfcom qFaturada","TDec11001104",false],["VItem","http://www.portalfiscal.inf.br/nfcom vItem","string",false],["VDesc","http://www.portalfiscal.inf.br/nfcom vDesc,omitempty","TDec1302Opc",false],["VOutro","http://www.portalfiscal.inf.br/nfcom vOutro,omitempty","TDec1302Opc",false],["VProd","http://www.portalfiscal.inf.br/nfcom vProd","string",false],["VItemLiq","http://www.portalfiscal.inf.br/nfcom vItemLiq,omitempty","string",false],["VProdLiq","http://www.portalfiscal.inf.br/nfcom vProdLiq,omitempty","string",false],["DExpiracao","http://www.portalfiscal.inf.br/nfcom dExpiracao,omitempty","TData",false],["IndDevolucao","http://www.portalfiscal.inf.br/nfcom indDevolucao,omitempty","string",false],["CNPJCobrTerc","http://www.portalfiscal.inf.br/nfcom CNPJCobrTerc,omitempty","TCNPJ",false],["GPagAntecipado","http://www.portalfiscal.inf.br/nfcom gPagAntecipado,omitempty","TNFComInfNFComDetProdGPagAntecipado",false]],"TNFComInfNFComDetProdGPagAntecipado":[["ChDFePagAnt","http://www.portalfiscal.inf.br/nfcom chDFePagAnt","TChDFe",false],["NItemPagAnt","http://www.portalfiscal.inf.br/nfcom nItemPagAnt,omitempty","string",false]],"TNFComInfNFComEmit":[["CNPJ","http://www.portalfiscal.inf.br/nfcom CNPJ","TCNPJ",false],["IE","http://www.portalfiscal.inf.br/nfcom IE","TIe",false],["IEUFDest","http://www.portalfiscal.inf.br/nfcom IEUFDest,omitempty","string",false],["CRT","http://www.portalfiscal.inf.br/nfcom CRT","TCRT",false],["XNome","http://www.portalfiscal.inf.br/nfcom xNome","string",false],["XFant","http://www.portalfiscal.inf.br/nfcom xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/nfcom enderEmit","TEndeEmi",false],["ISUFEmit","http://www.portalfiscal.inf.br/nfcom ISUFEmit,omitempty","string",false],["TpRegimeIBSCBS","http://www.portalfiscal.inf.br/nfcom tpRegimeIBSCBS,omitempty","TRegimeIBSCBS",false]],"TNFComInfNFComGCofat":[["ChNFComLocal","http://www.portalfiscal.inf.br/nfcom chNFComLocal,omitempty","TChDFe",false],["GNF","http://www.portalfiscal.inf.br/nfcom gNF,omitempty","TNFComInfNFComGCofatGNF",false]],"TNFComInfNFComGCofatGNF":[["CNPJ","http://www.portalfiscal.inf.br/nfcom CNPJ","TCNPJ",false],["Mod","http://www.portalfiscal.inf.br/nfcom mod","TModNFPapel",false],["Serie","http://www.portalfiscal.inf.br/nfcom serie","string",false],["NNF","http://www.portalfiscal.inf.br/nfcom nNF","TNF",false],["CompetEmis","http://www.portalfiscal.inf.br/nfcom CompetEmis","TCompet",false],["Hash115","http://www.portalfiscal.inf.br/nfcom hash115,omitempty","string",false]],"TNFComInfNFComGFat":[["CompetFat","http://www.portalfiscal.inf.br/nfcom CompetFat","TCompet",false],["DVencFat","http://www.portalfiscal.inf.br/nfcom dVencFat","TData",false],["DPerUsoIni","http://www.portalfiscal.inf.br/nfcom dPerUsoIni,omitempty","TData",false],["DPerUsoFim","http://www.portalfiscal.inf.br/nfcom dPerUsoFim,omitempty","TData",false],["CodBarras","http://www.portalfiscal.inf.br/nfcom codBarras","string",false],["CodDebAuto","http://www.portalfiscal.inf.br/nfcom codDebAuto,omitempty","string",false],["CodBanco","http://www.portalfiscal.inf.br/nfcom codBanco,omitempty","string",false],["CodAgencia","http://www.portalfiscal.inf.br/nfcom codAgencia,omitempty","string",false],["EnderCorresp","http://www.portalfiscal.inf.br/nfcom enderCorresp,omitempty","TEndeEmi",false],["GPIX","http://www.portalfiscal.inf.br/nfcom gPIX,omitempty","TNFComInfNFComGFatGPIX",false]],"TNFComInfNFComGFatCentral":[["CNPJ","http://www.portalfiscal.inf.br/nfcom CNPJ","TCNPJ",false],["CUF","http://www.portalfiscal.inf.br/nfcom cUF","TCodUFIBGE",false]],"TNFComInfNFComGFatGPIX":[["URLQRCodePIX","http://www.portalfiscal.inf.br/nfcom urlQRCodePIX","string",false]],"TNFComInfNFComGFidelidade":[["QtdSaldoPts","http://www.portalfiscal.inf.br/nfcom qtdSaldoPts","string",false],["DRefSaldoPts","http://www.portalfiscal.inf.br/nfcom dRefSaldoPts","TData",false],["QtdPtsResg","http://www.portalfiscal.inf.br/nfcom qtdPtsResg","string",false],["DRefResgPts","http://www.portalfiscal.inf.br/nfcom dRefResgPts","TData",false]],"TNFComInfNFComGSub":[["ChNFCom","http://www.portalfiscal.inf.br/nfcom chNFCom,omitempty","TChDFe",false],["GNF","http://www.portalfiscal.inf.br/nfcom gNF,omitempty","TNFComInfNFComGSubGNF",false],["MotSub","http://www.portalfiscal.inf.br/nfcom motSub","TMotSub",false]],"TNFComInfNFComGSubGNF":[["CNPJ","http://www.portalfiscal.inf.br/nfcom CNPJ","TCNPJ",false],["Mod","http://www.portalfiscal.inf.br/nfcom mod","TModNFPapel",false],["Serie","http://www.portalfiscal.inf.br/nfcom serie","string",false],["NNF","http://www.portalfiscal.inf.br/nfcom nNF","TNF",false],["CompetEmis","http://www.portalfiscal.inf.br/nfcom CompetEmis","TCompet",false],["Hash115","http://www.portalfiscal.inf.br/nfcom hash115,omitempty","string",false]],"TNFComInfNFComIde":[["CUF","http://www.portalfiscal.inf.br/nfcom cUF","TCodUFIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/nfcom tpAmb","TAmb",false],["Mod","http://www.portalfiscal.inf.br/nfcom mod","TModNFCom",false],["Serie","http://www.portalfiscal.inf.br/nfcom serie","TSerie",false],["NNF","http://www.portalfiscal.inf.br/nfcom nNF","TNF",false],["CNF","http://www.portalfiscal.inf.br/nfcom cNF","string",false],["CDV","http://www.portalfiscal.inf.br/nfcom cDV","string",false],["DhEmi","http://www.portalfiscal.inf.br/nfcom dhEmi","TDateTimeUTC",false],["TpEmis","http://www.portalfiscal.inf.br/nfcom tpEmis","TtpEmis",false],["NSiteAutoriz","http://www.portalfiscal.inf.br/nfcom nSiteAutoriz","string",false],["CMunFG","http://www.portalfiscal.inf.br/nfcom cMunFG","TCodMunIBGE",false],["FinNFCom","http://www.portalfiscal.inf.br/nfcom finNFCom","TFinNFCom",false],["TpFat","http://www.portalfiscal.inf.br/nfcom tpFat","TFatNFCom",false],["VerProc","http://www.portalfiscal.inf.br/nfcom verProc","string",false],["IndPrePago","http://www.portalfiscal.inf.br/nfcom indPrePago,omitempty","string",false],["IndCessaoMeiosRede","http://www.portalfiscal.inf.br/nfcom indCessaoMeiosRede,omitempty","string",false],["IndNotaEntrada","http://www.portalfiscal.inf.br/nfcom indNotaEntrada,omitempty","string",false],["DhCont","http://www.portalfiscal.inf.br/nfcom dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/nfcom xJust,omitempty","string",false],["GCompraGov","http://www.portalfiscal.inf.br/nfcom gCompraGov,omitempty","TCompraGovReduzido",false],["TpPagAnt","http://www.portalfiscal.inf.br/nfcom tpPagAnt,omitempty","TPagAnt",false]],"TNFComInfNFComInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/nfcom infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/nfcom infCpl,omitempty","string",true]],"TNFComInfNFComPgtoVinc":[["Pgto","http://www.portalfiscal.inf.br/nfcom pgto,omitempty","TPagamentoRTC",true]],"TNFComInfNFComSupl":[["QRCodNFCom","http://www.portalfiscal.inf.br/nfcom qrCodNFCom","string",false]],"TNFComInfNFComTotal":[["VProd","http://www.portalfiscal.inf.br/nfcom vProd","TDec1302",false],["VProdLiq","http://www.portalfiscal.inf.br/nfcom vProdLiq,omitempty","TDec1302",false],["ICMSTot","http://www.portalfiscal.inf.br/nfcom ICMSTot","TNFComInfNFComTotalICMSTot",false],["VCOFINS","http://www.portalfiscal.inf.br/nfcom vCOFINS","TDec1302",false],["VPIS","http://www.portalfiscal.inf.br/nfcom vPIS","TDec1302",false],["VFUNTTEL","http://www.portalfiscal.inf.br/nfcom vFUNTTEL","TDec1302",false],["VFUST","http://www.portalfiscal.inf.br/nfcom vFUST","TDec1302",false],["VRetTribTot","http://www.portalfiscal.inf.br/nfcom vRetTribTot","TNFComInfNFComTotalVRetTribTot",false],["VDesc","http://www.portalfiscal.inf.br/nfcom vDesc","TDec1302",false],["VOutro","http://www.portalfiscal.inf.br/nfcom vOutro","TDec1302",false],["VNF","http://www.portalfiscal.inf.br/nfcom vNF","TDec1302",false],["IBSCBSTot","http://www.portalfiscal.inf.br/nfcom IBSCBSTot,omitempty","TIBSCBSTot",false],["VTotDFe","http://www.portalfiscal.inf.br/nfcom vTotDFe,omitempty","TDec1302",false]],"TNFComInfNFComTotalICMSTot":[["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302",false],["VICMS","http://www.portalfiscal.inf.br/nfcom vICMS","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nfcom vICMSDeson","TDec1302",false],["VFCP","http://www.portalfiscal.inf.br/nfcom vFCP","TDec1302",false]],"TNFComInfNFComTotalVRetTribTot":[["VRetPIS","http://www.portalfiscal.inf.br/nfcom vRetPIS","TDec1302",false],["VRetCOFINS","http://www.portalfiscal.inf.br/nfcom vRetCofins","TDec1302",false],["VRetCSLL","http://www.portalfiscal.inf.br/nfcom vRetCSLL","TDec1302",false],["VIRRF","http://www.portalfiscal.inf.br/nfcom vIRRF","TDec1302",false]],"TPagRef":[["RefDFe","http://www.portalfiscal.inf.br/nfcom refDFe,omitempty","TChDFeRTC",true]],"TPagamentoRTC":[["NPag","nPag,attr","string",false],["IDTransacao","idTransacao,attr","string",false],["TpMeioPgto","http://www.portalfiscal.inf.br/nfcom tpMeioPgto","string",false],["CNPJReceb","http://www.portalfiscal.inf.br/nfcom CNPJReceb","TCNPJRTC",false],["CNPJBasePSP","http://www.portalfiscal.inf.br/nfcom CNPJBasePSP","TCNPJBaseRTC",false]],"TProtNFCom":[["Versao","versao,attr","TVerNFCom",false],["InfProt","http://www.portalfiscal.inf.br/nfcom infProt","TProtNFComInfProt",false],["InfFisco","http://www.portalfiscal.inf.br/nfcom infFisco,omitempty","TProtNFComInfFisco",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtNFComInfFisco":[["CMsg","http://www.portalfiscal.inf.br/nfcom cMsg","string",false],["XMsg","http://www.portalfiscal.inf.br/nfcom xMsg","TMotivo",false]],"TProtNFComInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/nfcom tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nfcom verAplic","TVerAplic",false],["ChNFCom","http://www.portalfiscal.inf.br/nfcom chNFCom","TChDFe",false],["DhRecbto","http://www.portalfiscal.inf.br/nfcom dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/nfcom nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/nfcom digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/nfcom cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/nfcom xMotivo","TMotivo",false]],"TRed":[["PRedAliq","http://www.portalfiscal.inf.br/nfcom pRedAliq","TDec030204RTC",false],["PAliqEfet","http://www.portalfiscal.inf.br/nfcom pAliqEfet","TDec030204RTC",false]],"TRespTec":[["CNPJ","http://www.portalfiscal.inf.br/nfcom CNPJ","TCNPJ",false],["XContato","http://www.portalfiscal.inf.br/nfcom xContato","string",false],["Email","http://www.portalfiscal.inf.br/nfcom email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/nfcom fone","string",false],["IDCSRT","http://www.portalfiscal.inf.br/nfcom idCSRT,omitempty","string",false],["HashCSRT","http://www.portalfiscal.inf.br/nfcom hashCSRT,omitempty","string",false]],"TRetEnviNFCom":[["Versao","versao,attr","TVerNFCom",false],["TpAmb","http://www.portalfiscal.inf.br/nfcom tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/nfcom cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/nfcom verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/nfcom cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/nfcom xMotivo","TMotivo",false],["InfRec","http://www.portalfiscal.inf.br/nfcom infRec,omitempty","TRetEnviNFComInfRec",false]],"TRetEnviNFComInfRec":[["NRec","http://www.portalfiscal.inf.br/nfcom nRec","TRec",false],["DhRecbto","http://www.portalfiscal.inf.br/nfcom dhRecbto","TDateTimeUTC",false],["TMed","http://www.portalfiscal.inf.br/nfcom tMed","string",false]],"TRetNFCom":[["Versao","versao,attr","TVerNFCom",false],["TpAmb","http://www.portalfiscal.inf.br/nfcom tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/nfcom cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/nfcom verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/nfcom cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/nfcom xMotivo","TMotivo",false],["ProtNFCom","http://www.portalfiscal.inf.br/nfcom protNFCom,omitempty","TProtNFCom",false]],"TTotalSN":[["VRBSNTot","http://www.portalfiscal.inf.br/nfcom vRBSNTot","TDec1302RTC",false],["VIBSSNTot","http://www.portalfiscal.inf.br/nfcom vIBSSNTot,omitempty","TDec1302RTC",false],["VIBSSNtotPendSusp","http://www.portalfiscal.inf.br/nfcom vIBSSNtotPendSusp,omitempty","TDec1302RTC",false],["VCBSSNTot","http://www.portalfiscal.inf.br/nfcom vCBSSNTot,omitempty","TDec1302RTC",false],["VCBSSNtotPendSusp","http://www.portalfiscal.inf.br/nfcom vCBSSNtotPendSusp,omitempty","TDec1302RTC",false]],"TTransfCred":[["VIBS","http://www.portalfiscal.inf.br/nfcom vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false]],"TTribBPe":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false]],"TTribCTe":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false]],"TTribCompraGov":[["PAliqIBSUF","http://www.portalfiscal.inf.br/nfcom pAliqIBSUF","TDec030204RTC",false],["VTribIBSUF","http://www.portalfiscal.inf.br/nfcom vTribIBSUF","TDec1302RTC",false],["PAliqIBSMun","http://www.portalfiscal.inf.br/nfcom pAliqIBSMun","TDec030204RTC",false],["VTribIBSMun","http://www.portalfiscal.inf.br/nfcom vTribIBSMun","TDec1302RTC",false],["PAliqCBS","http://www.portalfiscal.inf.br/nfcom pAliqCBS","TDec030204RTC",false],["VTribCBS","http://www.portalfiscal.inf.br/nfcom vTribCBS","TDec1302RTC",false]],"TTribItemSN":[["NItem","nItem,attr","string",false],["VRBSNItem","http://www.portalfiscal.inf.br/nfcom vRBSNItem","TDec1302RTC",false],["TpRBSN","http://www.portalfiscal.inf.br/nfcom tpRBSN","TRBSN",false],["PIBSSN","http://www.portalfiscal.inf.br/nfcom pIBSSN,omitempty","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/nfcom vIBSSN,omitempty","TDec1302RTC",false],["PCBSSN","http://www.portalfiscal.inf.br/nfcom pCBSSN,omitempty","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/nfcom vCBSSN,omitempty","TDec1302RTC",false],["VIBSPendSusp","http://www.portalfiscal.inf.br/nfcom vIBSPendSusp,omitempty","TDec1302RTC",false],["VCBSPendSusp","http://www.portalfiscal.inf.br/nfcom vCBSPendSusp,omitempty","TDec1302RTC",false]],"TTribNF3e":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFAg":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFCe":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/nfcom gIBSCBSMono,omitempty","TMonofasia",false]],"TTribNFCom":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFGas":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFe":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/nfcom gIBSCBSMono,omitempty","TMonofasia",false],["GTransfCred","http://www.portalfiscal.inf.br/nfcom gTransfCred,omitempty","TTransfCred",false],["GAjusteCompet","http://www.portalfiscal.inf.br/nfcom gAjusteCompet,omitempty","TAjusteCompet",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false],["GCredPresOper","http://www.portalfiscal.inf.br/nfcom gCredPresOper,omitempty","TCredPresOper",false],["GCredPresIBSZFM","http://www.portalfiscal.inf.br/nfcom gCredPresIBSZFM,omitempty","TCredPresIBSZFM",false]],"TTribRegular":[["CSTReg","http://www.portalfiscal.inf.br/nfcom CSTReg","TCST",false],["CClassTribReg","http://www.portalfiscal.inf.br/nfcom cClassTribReg","TcClassTrib",false],["PAliqEfetRegIBSUF","http://www.portalfiscal.inf.br/nfcom pAliqEfetRegIBSUF","TDec030204RTC",false],["VTribRegIBSUF","http://www.portalfiscal.inf.br/nfcom vTribRegIBSUF","TDec1302RTC",false],["PAliqEfetRegIBSMun","http://www.portalfiscal.inf.br/nfcom pAliqEfetRegIBSMun","TDec030204RTC",false],["VTribRegIBSMun","http://www.portalfiscal.inf.br/nfcom vTribRegIBSMun","TDec1302RTC",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfcom pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfcom vTribRegCBS","TDec1302RTC",false]],"TTribSN":[["GIBSSN","http://www.portalfiscal.inf.br/nfcom gIBSSN,omitempty","TTribSNGIBSSN",false],["GCBSSN","http://www.portalfiscal.inf.br/nfcom gCBSSN,omitempty","TTribSNGCBSSN",false]],"TTribSNGCBSSN":[["PCBSSN","http://www.portalfiscal.inf.br/nfcom pCBSSN","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/nfcom vCBSSN","TDec1302RTC",false]],"TTribSNGIBSSN":[["PIBSSN","http://www.portalfiscal.inf.br/nfcom pIBSSN","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/nfcom vIBSSN","TDec1302RTC",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
