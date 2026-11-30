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
export type TAcessante = string;
export interface TAjusteCompet {
    CompetApur: TCompetApur;
    VIBS: TDec1302RTC;
    VCBS: TDec1302RTC;
}
export type TAmb = string;
export type TBand = string;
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
export type TCateg = string;
export type TCFOP = string;
export type TChDFe = string;
export type TChDFeRTC = string;
export type TClasse = string;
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
export type TDec13021310 = string;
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
export interface TEndeEmi {
    XLgr: string;
    Nro: string;
    XCpl?: string;
    XBairro: string;
    CMun: TCodMunIBGE;
    XMun: string;
    CEP: string;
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
export interface TEstornoCred {
    VIBSEstCred: TDec1302RTC;
    VCBSEstCred: TDec1302RTC;
}
export type TFaixa = string;
export type TFase = string;
export type TFat = string;
export type TFatNF = string;
export type TFinNF = string;
export type TGrContrat = string;
export type TGrMed = string;
export type TGrMedGas = string;
export type TGrpTensao = string;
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
export interface TImpICMS10 {
    CST: string;
    ModBC: string;
    VBC: TDec1302;
    PICMS: TDec0302;
    VICMS: TDec1302;
    PFCP?: TDec0302a04Opc;
    VFCP?: TDec1302;
    ModBCST: string;
    PMVAST?: TDec0302a04Opc;
    VBCST: TDec1302;
    PICMSST: TDec0302;
    VICMSST: TDec1302;
    PFCPST?: TDec0302a04Opc;
    VFCPST?: TDec1302;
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
    VBC: TDec1302;
    PICMS: TDec0302;
    VICMS: TDec1302;
    PDif: TDec0302;
    VICMSOp: TDec1302;
    VICMSDif: TDec1302;
    CBenef?: string;
}
export interface TImpICMS60 {
    CST: string;
    VBCSTRet?: TDec1302;
    PICMSSTRet?: TDec0302a04Opc;
    VICMSSubstituto?: TDec1302;
    VICMSSTRet?: TDec1302;
    VBCFCPSTRet?: TDec1302;
    PFCPSTRet?: TDec0302a04Opc;
    VFCPSTRet?: TDec1302;
    PRedBCEfet?: TDec0302a04Opc;
    VBCEfet?: TDec1302;
    PICMSEfet?: TDec0302a04Opc;
    VICMSEfet?: TDec1302;
    VICMSDeson?: TDec1302;
    CBenef?: string;
}
export interface TImpICMS70 {
    CST: string;
    ModBC: string;
    PRedBC: TDec0302a04;
    VBC: TDec1302;
    PICMS: TDec0302a04;
    VICMS: TDec1302;
    VBCFCP?: TDec1302;
    PFCP?: TDec0302a04Opc;
    VFCP?: TDec1302;
    ModBCST: string;
    PMVAST?: TDec0302a04Opc;
    PRedBCST?: TDec0302a04Opc;
    VBCST: TDec1302;
    PICMSST: TDec0302a04;
    VICMSST: TDec1302;
    VBCFCPST?: TDec1302;
    PFCPST?: TDec0302a04Opc;
    VFCPST?: TDec1302;
    VICMSDeson?: TDec1302;
    MotDesICMS?: string;
    IndDeduzDeson?: string;
    VICMSSTDeson?: TDec1302;
    MotDesICMSST?: string;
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
export interface TImpGICMSPrevistoPagtoAntecip {
    VICMSPrevisto: TDec1302;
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
export interface TImpRetTrib {
    VRetPIS: TDec13021308;
    VRetCOFINS: TDec13021308;
    VRetCSLL: TDec13021308;
    VIRRF: TDec13021308;
}
export interface TImpTxReg {
    VBC: TDec1302;
    PTaxa: TDec0302a04;
    VTaxa: TDec1302;
}
export interface TImp {
    Orig?: string;
    ICMS00?: TImpICMS00;
    ICMS10?: TImpICMS10;
    ICMS20?: TImpICMS20;
    ICMS40?: TImpICMS40;
    ICMS51?: TImpICMS51;
    ICMS60?: TImpICMS60;
    ICMS70?: TImpICMS70;
    ICMS90?: TImpICMS90;
    GICMSPrevistoPagtoAntecip?: TImpGICMSPrevistoPagtoAntecip;
    IndSemCST?: string;
    IBSCBS: TTribNFGas;
    PIS?: TImpPIS;
    COFINS?: TImpCOFINS;
    RetTrib?: TImpRetTrib;
    TxReg?: TImpTxReg;
}
export type TIndDoacao = string;
export type TIndIEDest = string;
export type TJust = string;
export type TLatitude = string;
export type TLigacao = string;
export type TLongitude = string;
export type TMed = string;
export interface TMedida {
    UMed: TUMed;
    VMed: TDec13021304;
}
export type TModNF = string;
export type TModTar = string;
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
export type TMotNaoLeitura = string;
export type TMotSub = string;
export type TMotivo = string;
export type TNF = string;
export interface TNFGasInfNFGasIde {
    CUF: TCodUFIBGE;
    TpAmb: TAmb;
    Mod: TModNF;
    Serie: TSerie;
    NNF: TNF;
    CNF: string;
    CDV: string;
    DhEmi: TDateTimeUTC;
    TpEmis: TtpEmis;
    NSiteAutoriz: string;
    CMunFG: TCodMunIBGE;
    FinNFGas: TFinNF;
    TpFat: TFatNF;
    VerProc: string;
    DhCont?: TDateTimeUTC;
    XJust?: string;
    GCompraGov?: TCompraGovReduzido;
    TpPagAnt?: TPagAnt;
}
export interface TNFGasInfNFGasEmit {
    CNPJ: TCNPJ;
    IE: TIe;
    XNome: string;
    XFant?: string;
    EnderEmit: TEndeEmi;
    ISUFEmit?: string;
}
export interface TNFGasInfNFGasDest {
    XNome: string;
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IDOutros?: string;
    IE?: TIeDest;
    IM?: string;
    CNIS?: string;
    NB?: string;
    XNomeAdicional?: string;
    EnderDest: TEndeEmi;
}
export interface TNFGasInfNFGasInstalacao {
    IDInstalacao: string;
    IDCodCliente?: string;
    TpInstalacao: TLigacao;
    NContrato?: string;
    TpClasse: TClasse;
    XClasse?: string;
    LatGPS?: TLatitude;
    LongGPS?: TLongitude;
    CodRoteiroLeitura?: string;
}
export interface TNFGasInfNFGasGSubGNF {
    CNPJ: TCNPJ;
    Serie: string;
    NNF: TNF;
    CompetEmis: TCompet;
    CompetApur: TCompet;
    Hash115?: string;
}
export interface TNFGasInfNFGasGSub {
    ChNFGas?: TChDFe;
    GNF?: TNFGasInfNFGasGSubGNF;
    MotSub: TMotSub;
}
export interface TNFGasInfNFGasGVolContrat {
    NContrat: string;
    TpVolContrat: TGrContrat;
    QUnidContrat: TDec13021306;
}
export interface TNFGasInfNFGasGMed {
    NMed: string;
    IDEqp: string;
    DMedAnt: TData;
    VMedAnt: TDec13021304;
    DMedAtu: TData;
    VMedAtu: TDec13021304;
    DMedProx?: TData;
    TpEqp: string;
    TpMedidor?: string;
    DescPontoCons?: string;
}
export interface TNFGasInfNFGasDetGNormalGTarif {
    DIniTarif: TData;
    DFimTarif?: TData;
    NAto: string;
    AnoAto: string;
    TpFaixaCons: TFaixa;
    VTarifAplic: string;
}
export interface TNFGasInfNFGasDetGNormalProdGMedicao {
    NMed: string;
    NContrat?: string;
    GMedida?: TMedida;
    TpMotNaoLeitura?: TMotNaoLeitura;
    XMotNaoLeitura?: string;
}
export interface TNFGasInfNFGasDetGNormalProdGPagAntecipado {
    ChDFePagAnt: TChDFe;
    NItemPagAnt?: string;
}
export interface TNFGasInfNFGasDetGNormalProd {
    IndOrigemQtd: TOrigemQtd;
    GMedicao?: TNFGasInfNFGasDetGNormalProdGMedicao;
    CProd: string;
    XProd: string;
    CClass: string;
    CFOP?: TCFOP;
    UMed: TUMedItem;
    QFaturada: TDec11001104;
    VItem: TDec13021310;
    FatorPCS?: TDec11001104;
    FatorPTZ?: TDec11001104;
    FatorP?: TDec11001104;
    FatorT?: TDec11001104;
    VProd: TDec13021310;
    VItemLiq?: TDec13021310;
    VProdLiq?: TDec13021310;
    IndDevolucao?: string;
    GPagAntecipado?: TNFGasInfNFGasDetGNormalProdGPagAntecipado;
}
export interface TNFGasInfNFGasDetGNormalGProcRefGIBSCBS {
    VBC: TDec1302RTC;
    VIBSUF: TDec1302RTC;
    VIBSMun: TDec1302RTC;
    VCBS: TDec1302RTC;
}
export interface TNFGasInfNFGasDetGNormalGProcRefGProc {
    TpProc: TProcesso;
    NProcesso: string;
}
export interface TNFGasInfNFGasDetGNormalGProcRef {
    VItem: TDec13021310;
    QFaturada: TDec11001104;
    VProd: TDec13021310;
    IndDevolucao?: string;
    GIBSCBS?: TNFGasInfNFGasDetGNormalGProcRefGIBSCBS;
    GProc: ReadonlyArray<TNFGasInfNFGasDetGNormalGProcRefGProc>;
}
export interface TNFGasInfNFGasDetGNormal {
    GTarif: ReadonlyArray<TNFGasInfNFGasDetGNormalGTarif>;
    Prod: TNFGasInfNFGasDetGNormalProd;
    Imposto: TImp;
    GProcRef?: TNFGasInfNFGasDetGNormalGProcRef;
    InfAdProd?: string;
}
export interface TNFGasInfNFGasDetGAgregadora {
    CClass: string;
    VTotDFe: TDec1302;
}
export interface TNFGasInfNFGasDet {
    NItem: string;
    ChNFGasAnt?: TChDFe;
    NItemAnt?: string;
    GNormal?: TNFGasInfNFGasDetGNormal;
    GAgregadora?: TNFGasInfNFGasDetGAgregadora;
}
export interface TNFGasInfNFGasTotalICMSTot {
    VBC: TDec1302;
    VICMS: TDec1302;
    VICMSDeson: TDec1302;
    VFCP: TDec1302;
    VBCST: TDec1302;
    VST: TDec1302;
    VFCPST: TDec1302;
}
export interface TNFGasInfNFGasTotalVRetTribTot {
    VRetPIS: TDec1302;
    VRetCOFINS: TDec1302;
    VRetCSLL: TDec1302;
    VIRRF: TDec1302;
}
export interface TNFGasInfNFGasTotal {
    VProd: TDec1302;
    VProdLiq?: TDec1302;
    ICMSTot: TNFGasInfNFGasTotalICMSTot;
    VRetTribTot: TNFGasInfNFGasTotalVRetTribTot;
    VCOFINS: TDec1302;
    VPIS: TDec1302;
    VTxReg: TDec1302;
    VNF: TDec1302;
    IBSCBSTot: TIBSCBSTot;
    VTotDFe: TDec1302;
}
export interface TNFGasInfNFGasPgtoVinc {
    Pgto: ReadonlyArray<TPagamentoRTC>;
}
export interface TNFGasInfNFGasGFatGPIX {
    URLQRCodePIX: string;
}
export interface TNFGasInfNFGasGFat {
    CompetFat: TCompet;
    DVencFat: TData;
    DApresFat?: TData;
    DProxLeitura: TData;
    NFat?: string;
    CodBarras: string;
    CodDebAuto?: string;
    CodBanco?: string;
    CodAgencia?: string;
    EnderCorresp?: TEndeEmi;
    GPIX?: TNFGasInfNFGasGFatGPIX;
    InfAdFat?: string;
}
export interface TNFGasInfNFGasGAgenciaGHistConsGCons {
    CompetFat: TCompet;
    UMed: TUMed;
    QtdDias: string;
    MedDiaria?: TDec13021304;
    Consumo?: TDec13021304;
    VFat: TDec13021304;
}
export interface TNFGasInfNFGasGAgenciaGHistCons {
    XHistorico: string;
    GCons: ReadonlyArray<TNFGasInfNFGasGAgenciaGHistConsGCons>;
    MedMensal: TDec13021304;
}
export interface TNFGasInfNFGasGAgencia {
    NomeAgenciaAtend?: string;
    EnderAgenciaAtend?: string;
    SitioAgenciaAtend?: string;
    GHistCons: ReadonlyArray<TNFGasInfNFGasGAgenciaGHistCons>;
    InfAdReg?: string;
}
export interface TNFGasInfNFGasAutXML {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
}
export interface TNFGasInfNFGasInfAdic {
    InfAdFisco?: string;
    InfCpl: ReadonlyArray<string>;
}
export interface TNFGasInfNFGas {
    Versao: TVerNFGas;
    ID: string;
    Ide: TNFGasInfNFGasIde;
    Emit: TNFGasInfNFGasEmit;
    Dest: TNFGasInfNFGasDest;
    Instalacao?: TNFGasInfNFGasInstalacao;
    GSub?: TNFGasInfNFGasGSub;
    GVolContrat: ReadonlyArray<TNFGasInfNFGasGVolContrat>;
    GMed: ReadonlyArray<TNFGasInfNFGasGMed>;
    Det: ReadonlyArray<TNFGasInfNFGasDet>;
    Total: TNFGasInfNFGasTotal;
    PgtoVinc?: TNFGasInfNFGasPgtoVinc;
    GFat?: TNFGasInfNFGasGFat;
    GAgencia?: TNFGasInfNFGasGAgencia;
    AutXML: ReadonlyArray<TNFGasInfNFGasAutXML>;
    InfAdic?: TNFGasInfNFGasInfAdic;
    GRespTec?: TRespTec;
}
export interface TNFGasInfNFGasSupl {
    QRCodNFGas: string;
}
export interface TNFGas {
    InfNFGas: TNFGasInfNFGas;
    InfNFGasSupl: TNFGasInfNFGasSupl;
    Signature: SignatureType;
}
export type TNSU = string;
export type TOperCompraGov = string;
export type TOrigemQtd = string;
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
export type TPosTarSimples = string;
export type TPosTarifCompleto = string;
export type TProcEmi = string;
export type TProcesso = string;
export type TProt = string;
export interface TProtNFGasInfProt {
    ID?: ID;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    ChNFGas: TChDFe;
    DhRecbto: TDateTimeUTC;
    NProt?: TProt;
    DigVal?: DigestValueType;
    CStat: string;
    XMotivo: TMotivo;
}
export interface TProtNFGasInfFisco {
    CMsg: string;
    XMsg: TMotivo;
}
export interface TProtNFGas {
    Versao: TVerNFGas;
    InfProt: TProtNFGasInfProt;
    InfFisco?: TProtNFGasInfFisco;
    Signature?: SignatureType;
}
export type TRBSN = string;
export type TRec = string;
export interface TRed {
    PRedAliq: TDec030204RTC;
    PAliqEfet: TDec030204RTC;
}
export interface TRespTec {
    CNPJ: TCNPJ;
    XContato: string;
    Email: TEmail;
    Fone: string;
    IDCSRT?: string;
    HashCSRT?: string;
}
export interface TRetNFGas {
    Versao: TVerNFGas;
    TpAmb: TAmb;
    CUF: TCodUFIBGE;
    VerAplic: TVerAplic;
    CStat: TStat;
    XMotivo: TMotivo;
    ProtNFGas?: TProtNFGas;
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
export type TUMed = string;
export type TUMedItem = string;
export type TUF = string;
export type TUFSemEX = string;
export type TVerAplic = string;
export type TVerNFGas = string;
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
export type String = string;
export interface NFGasProcContent {
    Versao: TVerNFGas;
    IpTransmissor?: TIPv4;
    NPortaCon?: string;
    DhConexao?: TDateTimeUTC;
    NFGas: TNFGas;
    ProtNFGas: TProtNFGas;
}
export interface NFGasProc {
    XMLName: string;
    Content: NFGasProcContent;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"NFGasProc":[["XMLName","http://www.portalfiscal.inf.br/nfgas nfgasProc","string",false],["Content","","NFGasProcContent",false]],"NFGasProcContent":[["Versao","versao,attr","TVerNFGas",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","TDateTimeUTC",false],["NFGas","http://www.portalfiscal.inf.br/nfgas NFGas","TNFGas",false],["ProtNFGas","http://www.portalfiscal.inf.br/nfgas protNFGas","TProtNFGas",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TALCZFMCBS":[["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfgas pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfgas vTribRegCBS","TDec1302RTC",false]],"TALCZFMCBSNFe":[["TpALCZFMCBS","http://www.portalfiscal.inf.br/nfgas tpALCZFMCBS","string",false],["NProcSuframa","http://www.portalfiscal.inf.br/nfgas nProcSuframa,omitempty","string",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfgas pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfgas vTribRegCBS","TDec1302RTC",false]],"TAjusteCompet":[["CompetApur","http://www.portalfiscal.inf.br/nfgas competApur","TCompetApur",false],["VIBS","http://www.portalfiscal.inf.br/nfgas vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfgas vCBS","TDec1302RTC",false]],"TCIBS":[["VBC","http://www.portalfiscal.inf.br/nfgas vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nfgas gIBSUF","TCIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfgas gIBSMun","TCIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfgas vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nfgas gCBS","TCIBSGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nfgas gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfgas gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfgas pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfgas gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfgas gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfgas gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nfgas gALCZFMCBS,omitempty","TALCZFMCBS",false],["VCBS","http://www.portalfiscal.inf.br/nfgas vCBS","TDec1302RTC",false]],"TCIBSGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfgas pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfgas gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfgas gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfgas gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfgas vIBSMun","TDec1302RTC",false]],"TCIBSGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfgas pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfgas gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfgas gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfgas gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfgas vIBSUF","TDec1302RTC",false]],"TCIBSNFe":[["VBC","http://www.portalfiscal.inf.br/nfgas vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nfgas gIBSUF","TCIBSNFeGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfgas gIBSMun","TCIBSNFeGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfgas vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nfgas gCBS","TCIBSNFeGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nfgas gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfgas gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSNFeGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfgas pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfgas gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfgas gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfgas gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nfgas gALCZFMCBS,omitempty","TALCZFMCBSNFe",false],["VCBS","http://www.portalfiscal.inf.br/nfgas vCBS","TDec1302RTC",false]],"TCIBSNFeGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfgas pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfgas gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfgas gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfgas gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfgas vIBSMun","TDec1302RTC",false]],"TCIBSNFeGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfgas pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfgas gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfgas gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfgas gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfgas vIBSUF","TDec1302RTC",false]],"TCompraGov":[["TpEnteGov","http://www.portalfiscal.inf.br/nfgas tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nfgas pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nfgas tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nfgas refDFeAnt,omitempty","TChDFeRTC",true]],"TCompraGovReduzido":[["TpEnteGov","http://www.portalfiscal.inf.br/nfgas tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nfgas pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nfgas tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nfgas refDFeAnt,omitempty","TChDFeRTC",true]],"TCredPres":[["PCredPres","http://www.portalfiscal.inf.br/nfgas pCredPres","TDec030204RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfgas vCredPres,omitempty","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfgas vCredPresCondSus,omitempty","TDec1302RTC",false]],"TCredPresIBSZFM":[["CompetApur","http://www.portalfiscal.inf.br/nfgas competApur","TCompetApur",false],["TpCredPresIBSZFM","http://www.portalfiscal.inf.br/nfgas tpCredPresIBSZFM","TTpCredPresIBSZFM",false],["VCredPresIBSZFM","http://www.portalfiscal.inf.br/nfgas vCredPresIBSZFM","TDec1302RTC",false]],"TCredPresOper":[["VBCCredPres","http://www.portalfiscal.inf.br/nfgas vBCCredPres","TDec1302RTC",false],["CCredPres","http://www.portalfiscal.inf.br/nfgas cCredPres","TcCredPres",false],["GIBSCredPres","http://www.portalfiscal.inf.br/nfgas gIBSCredPres,omitempty","TCredPres",false],["GCBSCredPres","http://www.portalfiscal.inf.br/nfgas gCBSCredPres,omitempty","TCredPres",false]],"TDevTrib":[["PDevTrib","http://www.portalfiscal.inf.br/nfgas pDevTrib,omitempty","TDec030204RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfgas vDevTrib","TDec1302RTC",false]],"TDif":[["PDif","http://www.portalfiscal.inf.br/nfgas pDif","TDec030204RTC",false],["VDif","http://www.portalfiscal.inf.br/nfgas vDif","TDec1302RTC",false]],"TEmpresaSoft":[["CNPJ","http://www.portalfiscal.inf.br/nfgas CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfgas CPF,omitempty","TCPF",false],["XContato","http://www.portalfiscal.inf.br/nfgas xContato","string",false],["Email","http://www.portalfiscal.inf.br/nfgas email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/nfgas fone","string",false]],"TEndeEmi":[["XLgr","http://www.portalfiscal.inf.br/nfgas xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfgas nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfgas xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfgas xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nfgas cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nfgas xMun","string",false],["CEP","http://www.portalfiscal.inf.br/nfgas CEP","string",false],["UF","http://www.portalfiscal.inf.br/nfgas UF","TUFSemEX",false],["Fone","http://www.portalfiscal.inf.br/nfgas fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nfgas email,omitempty","TEmail",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/nfgas xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfgas nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfgas xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfgas xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nfgas cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nfgas xMun","string",false],["CEP","http://www.portalfiscal.inf.br/nfgas CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/nfgas UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/nfgas cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/nfgas xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/nfgas fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nfgas email,omitempty","TEmail",false]],"TEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfgas vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfgas vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nfgas vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nfgas gIBS,omitempty","TIBSCBSMonoTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nfgas gCBS,omitempty","TIBSCBSMonoTotGCBS",false],["GMono","http://www.portalfiscal.inf.br/nfgas gMono,omitempty","TIBSCBSMonoTotGMono",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty","TIBSCBSMonoTotGEstornoCred",false]],"TIBSCBSMonoTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nfgas vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfgas vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfgas vCBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfgas vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfgas vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfgas vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfgas vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nfgas gIBSUF","TIBSCBSMonoTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfgas gIBSMun","TIBSCBSMonoTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfgas vIBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfgas vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfgas vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nfgas vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfgas vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfgas vIBSMun","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nfgas vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfgas vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfgas vIBSUF","TDec1302RTC",false]],"TIBSCBSMonoTotGMono":[["VIBSMono","http://www.portalfiscal.inf.br/nfgas vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nfgas vCBSMono","TDec1302RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nfgas vIBSMonoReten","TDec1302RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nfgas vCBSMonoReten","TDec1302RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/nfgas vIBSMonoRet","TDec1302RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/nfgas vCBSMonoRet","TDec1302RTC",false]],"TIBSCBSTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nfgas vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nfgas gIBS","TIBSCBSTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nfgas gCBS","TIBSCBSTotGCBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty","TIBSCBSTotGEstornoCred",false]],"TIBSCBSTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nfgas vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfgas vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfgas vCBS","TDec1302RTC",false]],"TIBSCBSTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfgas vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfgas vCBSEstCred","TDec1302RTC",false]],"TIBSCBSTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nfgas gIBSUF","TIBSCBSTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfgas gIBSMun","TIBSCBSTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfgas vIBS","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nfgas vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfgas vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfgas vIBSMun","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nfgas vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfgas vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfgas vIBSUF","TDec1302RTC",false]],"TIS":[["CSTIS","http://www.portalfiscal.inf.br/nfgas CSTIS","TCST",false],["CClassTribIS","http://www.portalfiscal.inf.br/nfgas cClassTribIS","TcClassTrib",false],["VBCIS","http://www.portalfiscal.inf.br/nfgas vBCIS,omitempty","TDec1302RTC",false],["PIS","http://www.portalfiscal.inf.br/nfgas pIS,omitempty","TDec030204RTC",false],["AdRemIS","http://www.portalfiscal.inf.br/nfgas adRemIS,omitempty","TDec030204RTC",false],["UTrib","http://www.portalfiscal.inf.br/nfgas uTrib,omitempty","string",false],["QTrib","http://www.portalfiscal.inf.br/nfgas qTrib,omitempty","TDec1104OpRTC",false],["VIS","http://www.portalfiscal.inf.br/nfgas vIS,omitempty","TDec1302RTC",false]],"TISTot":[["VIS","http://www.portalfiscal.inf.br/nfgas vIS","TDec1302RTC",false]],"TImp":[["Orig","http://www.portalfiscal.inf.br/nfgas orig,omitempty","string",false],["ICMS00","http://www.portalfiscal.inf.br/nfgas ICMS00,omitempty","TImpICMS00",false],["ICMS10","http://www.portalfiscal.inf.br/nfgas ICMS10,omitempty","TImpICMS10",false],["ICMS20","http://www.portalfiscal.inf.br/nfgas ICMS20,omitempty","TImpICMS20",false],["ICMS40","http://www.portalfiscal.inf.br/nfgas ICMS40,omitempty","TImpICMS40",false],["ICMS51","http://www.portalfiscal.inf.br/nfgas ICMS51,omitempty","TImpICMS51",false],["ICMS60","http://www.portalfiscal.inf.br/nfgas ICMS60,omitempty","TImpICMS60",false],["ICMS70","http://www.portalfiscal.inf.br/nfgas ICMS70,omitempty","TImpICMS70",false],["ICMS90","http://www.portalfiscal.inf.br/nfgas ICMS90,omitempty","TImpICMS90",false],["GICMSPrevistoPagtoAntecip","http://www.portalfiscal.inf.br/nfgas gICMSPrevistoPagtoAntecip,omitempty","TImpGICMSPrevistoPagtoAntecip",false],["IndSemCST","http://www.portalfiscal.inf.br/nfgas indSemCST,omitempty","string",false],["IBSCBS","http://www.portalfiscal.inf.br/nfgas IBSCBS","TTribNFGas",false],["PIS","http://www.portalfiscal.inf.br/nfgas PIS,omitempty","TImpPIS",false],["COFINS","http://www.portalfiscal.inf.br/nfgas COFINS,omitempty","TImpCOFINS",false],["RetTrib","http://www.portalfiscal.inf.br/nfgas retTrib,omitempty","TImpRetTrib",false],["TxReg","http://www.portalfiscal.inf.br/nfgas TxReg,omitempty","TImpTxReg",false]],"TImpCOFINS":[["CST","http://www.portalfiscal.inf.br/nfgas CST","string",false],["VBC","http://www.portalfiscal.inf.br/nfgas vBC","TDec1302",false],["PCOFINS","http://www.portalfiscal.inf.br/nfgas pCOFINS","TDec0302a04",false],["VCOFINS","http://www.portalfiscal.inf.br/nfgas vCOFINS","TDec1302",false]],"TImpGICMSPrevistoPagtoAntecip":[["VICMSPrevisto","http://www.portalfiscal.inf.br/nfgas vICMSPrevisto","TDec1302",false]],"TImpICMS00":[["CST","http://www.portalfiscal.inf.br/nfgas CST","string",false],["VBC","http://www.portalfiscal.inf.br/nfgas vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nfgas pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nfgas vICMS","TDec1302",false],["PFCP","http://www.portalfiscal.inf.br/nfgas pFCP,omitempty","TDec0302a04Opc",false],["VFCP","http://www.portalfiscal.inf.br/nfgas vFCP,omitempty","TDec1302",false]],"TImpICMS10":[["CST","http://www.portalfiscal.inf.br/nfgas CST","string",false],["ModBC","http://www.portalfiscal.inf.br/nfgas modBC","string",false],["VBC","http://www.portalfiscal.inf.br/nfgas vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nfgas pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nfgas vICMS","TDec1302",false],["PFCP","http://www.portalfiscal.inf.br/nfgas pFCP,omitempty","TDec0302a04Opc",false],["VFCP","http://www.portalfiscal.inf.br/nfgas vFCP,omitempty","TDec1302",false],["ModBCST","http://www.portalfiscal.inf.br/nfgas modBCST","string",false],["PMVAST","http://www.portalfiscal.inf.br/nfgas pMVAST,omitempty","TDec0302a04Opc",false],["VBCST","http://www.portalfiscal.inf.br/nfgas vBCST","TDec1302",false],["PICMSST","http://www.portalfiscal.inf.br/nfgas pICMSST","TDec0302",false],["VICMSST","http://www.portalfiscal.inf.br/nfgas vICMSST","TDec1302",false],["PFCPST","http://www.portalfiscal.inf.br/nfgas pFCPST,omitempty","TDec0302a04Opc",false],["VFCPST","http://www.portalfiscal.inf.br/nfgas vFCPST,omitempty","TDec1302",false]],"TImpICMS20":[["CST","http://www.portalfiscal.inf.br/nfgas CST","string",false],["PRedBC","http://www.portalfiscal.inf.br/nfgas pRedBC","TDec0302Opc",false],["VBC","http://www.portalfiscal.inf.br/nfgas vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nfgas pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nfgas vICMS","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nfgas vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nfgas cBenef,omitempty","string",false],["PFCP","http://www.portalfiscal.inf.br/nfgas pFCP,omitempty","TDec0302a04Opc",false],["VFCP","http://www.portalfiscal.inf.br/nfgas vFCP,omitempty","TDec1302",false]],"TImpICMS40":[["CST","http://www.portalfiscal.inf.br/nfgas CST","string",false],["VICMSDeson","http://www.portalfiscal.inf.br/nfgas vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nfgas cBenef,omitempty","string",false]],"TImpICMS51":[["CST","http://www.portalfiscal.inf.br/nfgas CST","string",false],["VBC","http://www.portalfiscal.inf.br/nfgas vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nfgas pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nfgas vICMS","TDec1302",false],["PDif","http://www.portalfiscal.inf.br/nfgas pDif","TDec0302",false],["VICMSOp","http://www.portalfiscal.inf.br/nfgas vICMSOp","TDec1302",false],["VICMSDif","http://www.portalfiscal.inf.br/nfgas vICMSDif","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nfgas cBenef,omitempty","string",false]],"TImpICMS60":[["CST","http://www.portalfiscal.inf.br/nfgas CST","string",false],["VBCSTRet","http://www.portalfiscal.inf.br/nfgas vBCSTRet,omitempty","TDec1302",false],["PICMSSTRet","http://www.portalfiscal.inf.br/nfgas pICMSSTRet,omitempty","TDec0302a04Opc",false],["VICMSSubstituto","http://www.portalfiscal.inf.br/nfgas vICMSSubstituto,omitempty","TDec1302",false],["VICMSSTRet","http://www.portalfiscal.inf.br/nfgas vICMSSTRet,omitempty","TDec1302",false],["VBCFCPSTRet","http://www.portalfiscal.inf.br/nfgas vBCFCPSTRet,omitempty","TDec1302",false],["PFCPSTRet","http://www.portalfiscal.inf.br/nfgas pFCPSTRet,omitempty","TDec0302a04Opc",false],["VFCPSTRet","http://www.portalfiscal.inf.br/nfgas vFCPSTRet,omitempty","TDec1302",false],["PRedBCEfet","http://www.portalfiscal.inf.br/nfgas pRedBCEfet,omitempty","TDec0302a04Opc",false],["VBCEfet","http://www.portalfiscal.inf.br/nfgas vBCEfet,omitempty","TDec1302",false],["PICMSEfet","http://www.portalfiscal.inf.br/nfgas pICMSEfet,omitempty","TDec0302a04Opc",false],["VICMSEfet","http://www.portalfiscal.inf.br/nfgas vICMSEfet,omitempty","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nfgas vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nfgas cBenef,omitempty","string",false]],"TImpICMS70":[["CST","http://www.portalfiscal.inf.br/nfgas CST","string",false],["ModBC","http://www.portalfiscal.inf.br/nfgas modBC","string",false],["PRedBC","http://www.portalfiscal.inf.br/nfgas pRedBC","TDec0302a04",false],["VBC","http://www.portalfiscal.inf.br/nfgas vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nfgas pICMS","TDec0302a04",false],["VICMS","http://www.portalfiscal.inf.br/nfgas vICMS","TDec1302",false],["VBCFCP","http://www.portalfiscal.inf.br/nfgas vBCFCP,omitempty","TDec1302",false],["PFCP","http://www.portalfiscal.inf.br/nfgas pFCP,omitempty","TDec0302a04Opc",false],["VFCP","http://www.portalfiscal.inf.br/nfgas vFCP,omitempty","TDec1302",false],["ModBCST","http://www.portalfiscal.inf.br/nfgas modBCST","string",false],["PMVAST","http://www.portalfiscal.inf.br/nfgas pMVAST,omitempty","TDec0302a04Opc",false],["PRedBCST","http://www.portalfiscal.inf.br/nfgas pRedBCST,omitempty","TDec0302a04Opc",false],["VBCST","http://www.portalfiscal.inf.br/nfgas vBCST","TDec1302",false],["PICMSST","http://www.portalfiscal.inf.br/nfgas pICMSST","TDec0302a04",false],["VICMSST","http://www.portalfiscal.inf.br/nfgas vICMSST","TDec1302",false],["VBCFCPST","http://www.portalfiscal.inf.br/nfgas vBCFCPST,omitempty","TDec1302",false],["PFCPST","http://www.portalfiscal.inf.br/nfgas pFCPST,omitempty","TDec0302a04Opc",false],["VFCPST","http://www.portalfiscal.inf.br/nfgas vFCPST,omitempty","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nfgas vICMSDeson,omitempty","TDec1302",false],["MotDesICMS","http://www.portalfiscal.inf.br/nfgas motDesICMS,omitempty","string",false],["IndDeduzDeson","http://www.portalfiscal.inf.br/nfgas indDeduzDeson,omitempty","string",false],["VICMSSTDeson","http://www.portalfiscal.inf.br/nfgas vICMSSTDeson,omitempty","TDec1302",false],["MotDesICMSST","http://www.portalfiscal.inf.br/nfgas motDesICMSST,omitempty","string",false]],"TImpICMS90":[["CST","http://www.portalfiscal.inf.br/nfgas CST","string",false],["VBC","http://www.portalfiscal.inf.br/nfgas vBC,omitempty","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nfgas pICMS,omitempty","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nfgas vICMS,omitempty","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nfgas vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nfgas cBenef,omitempty","string",false],["PFCP","http://www.portalfiscal.inf.br/nfgas pFCP,omitempty","TDec0302a04Opc",false],["VFCP","http://www.portalfiscal.inf.br/nfgas vFCP,omitempty","TDec1302",false]],"TImpPIS":[["CST","http://www.portalfiscal.inf.br/nfgas CST","string",false],["VBC","http://www.portalfiscal.inf.br/nfgas vBC","TDec1302",false],["PPIS","http://www.portalfiscal.inf.br/nfgas pPIS","TDec0302a04",false],["VPIS","http://www.portalfiscal.inf.br/nfgas vPIS","TDec1302",false]],"TImpRetTrib":[["VRetPIS","http://www.portalfiscal.inf.br/nfgas vRetPIS","TDec13021308",false],["VRetCOFINS","http://www.portalfiscal.inf.br/nfgas vRetCofins","TDec13021308",false],["VRetCSLL","http://www.portalfiscal.inf.br/nfgas vRetCSLL","TDec13021308",false],["VIRRF","http://www.portalfiscal.inf.br/nfgas vIRRF","TDec13021308",false]],"TImpTxReg":[["VBC","http://www.portalfiscal.inf.br/nfgas vBC","TDec1302",false],["PTaxa","http://www.portalfiscal.inf.br/nfgas pTaxa","TDec0302a04",false],["VTaxa","http://www.portalfiscal.inf.br/nfgas vTaxa","TDec1302",false]],"TMedida":[["UMed","http://www.portalfiscal.inf.br/nfgas uMed","TUMed",false],["VMed","http://www.portalfiscal.inf.br/nfgas vMed","TDec13021304",false]],"TMonofasia":[["GMonoPadrao","http://www.portalfiscal.inf.br/nfgas gMonoPadrao,omitempty","TMonofasiaGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/nfgas gMonoReten,omitempty","TMonofasiaGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/nfgas gMonoRet,omitempty","TMonofasiaGMonoRet",false],["GMonoDif","http://www.portalfiscal.inf.br/nfgas gMonoDif,omitempty","TMonofasiaGMonoDif",false],["VTotIBSMonoItem","http://www.portalfiscal.inf.br/nfgas vTotIBSMonoItem","TDec1302RTC",false],["VTotCBSMonoItem","http://www.portalfiscal.inf.br/nfgas vTotCBSMonoItem","TDec1302RTC",false]],"TMonofasiaGMonoDif":[["PDifIBS","http://www.portalfiscal.inf.br/nfgas pDifIBS","TDec030204RTC",false],["VIBSMonoDif","http://www.portalfiscal.inf.br/nfgas vIBSMonoDif","TDec1302RTC",false],["PDifCBS","http://www.portalfiscal.inf.br/nfgas pDifCBS","TDec030204RTC",false],["VCBSMonoDif","http://www.portalfiscal.inf.br/nfgas vCBSMonoDif","TDec1302RTC",false]],"TMonofasiaGMonoPadrao":[["QBCMono","http://www.portalfiscal.inf.br/nfgas qBCMono","TDec1104RTC",false],["AdRemIBS","http://www.portalfiscal.inf.br/nfgas adRemIBS","TDec030204RTC",false],["AdRemCBS","http://www.portalfiscal.inf.br/nfgas adRemCBS","TDec030204RTC",false],["VIBSMono","http://www.portalfiscal.inf.br/nfgas vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nfgas vCBSMono","TDec1302RTC",false]],"TMonofasiaGMonoRet":[["QBCMonoRet","http://www.portalfiscal.inf.br/nfgas qBCMonoRet","TDec1104RTC",false],["AdRemIBSRet","http://www.portalfiscal.inf.br/nfgas adRemIBSRet","TDec030204RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/nfgas vIBSMonoRet","TDec1302RTC",false],["AdRemCBSRet","http://www.portalfiscal.inf.br/nfgas adRemCBSRet","TDec030204RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/nfgas vCBSMonoRet","TDec1302RTC",false]],"TMonofasiaGMonoReten":[["QBCMonoReten","http://www.portalfiscal.inf.br/nfgas qBCMonoReten","TDec1104RTC",false],["AdRemIBSReten","http://www.portalfiscal.inf.br/nfgas adRemIBSReten","TDec030204RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nfgas vIBSMonoReten","TDec1302RTC",false],["AdRemCBSReten","http://www.portalfiscal.inf.br/nfgas adRemCBSReten","TDec030204RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nfgas vCBSMonoReten","TDec1302RTC",false]],"TNFGas":[["InfNFGas","http://www.portalfiscal.inf.br/nfgas infNFGas","TNFGasInfNFGas",false],["InfNFGasSupl","http://www.portalfiscal.inf.br/nfgas infNFGasSupl","TNFGasInfNFGasSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TNFGasInfNFGas":[["Versao","versao,attr","TVerNFGas",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/nfgas ide","TNFGasInfNFGasIde",false],["Emit","http://www.portalfiscal.inf.br/nfgas emit","TNFGasInfNFGasEmit",false],["Dest","http://www.portalfiscal.inf.br/nfgas dest","TNFGasInfNFGasDest",false],["Instalacao","http://www.portalfiscal.inf.br/nfgas instalacao,omitempty","TNFGasInfNFGasInstalacao",false],["GSub","http://www.portalfiscal.inf.br/nfgas gSub,omitempty","TNFGasInfNFGasGSub",false],["GVolContrat","http://www.portalfiscal.inf.br/nfgas gVolContrat,omitempty","TNFGasInfNFGasGVolContrat",true],["GMed","http://www.portalfiscal.inf.br/nfgas gMed,omitempty","TNFGasInfNFGasGMed",true],["Det","http://www.portalfiscal.inf.br/nfgas det,omitempty","TNFGasInfNFGasDet",true],["Total","http://www.portalfiscal.inf.br/nfgas total","TNFGasInfNFGasTotal",false],["PgtoVinc","http://www.portalfiscal.inf.br/nfgas pgtoVinc,omitempty","TNFGasInfNFGasPgtoVinc",false],["GFat","http://www.portalfiscal.inf.br/nfgas gFat,omitempty","TNFGasInfNFGasGFat",false],["GAgencia","http://www.portalfiscal.inf.br/nfgas gAgencia,omitempty","TNFGasInfNFGasGAgencia",false],["AutXML","http://www.portalfiscal.inf.br/nfgas autXML,omitempty","TNFGasInfNFGasAutXML",true],["InfAdic","http://www.portalfiscal.inf.br/nfgas infAdic,omitempty","TNFGasInfNFGasInfAdic",false],["GRespTec","http://www.portalfiscal.inf.br/nfgas gRespTec,omitempty","TRespTec",false]],"TNFGasInfNFGasAutXML":[["CNPJ","http://www.portalfiscal.inf.br/nfgas CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfgas CPF,omitempty","TCPF",false]],"TNFGasInfNFGasDest":[["XNome","http://www.portalfiscal.inf.br/nfgas xNome","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfgas CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/nfgas CPF,omitempty","TCPF",false],["IDOutros","http://www.portalfiscal.inf.br/nfgas idOutros,omitempty","string",false],["IE","http://www.portalfiscal.inf.br/nfgas IE,omitempty","TIeDest",false],["IM","http://www.portalfiscal.inf.br/nfgas IM,omitempty","string",false],["CNIS","http://www.portalfiscal.inf.br/nfgas cNIS,omitempty","string",false],["NB","http://www.portalfiscal.inf.br/nfgas NB,omitempty","string",false],["XNomeAdicional","http://www.portalfiscal.inf.br/nfgas xNomeAdicional,omitempty","string",false],["EnderDest","http://www.portalfiscal.inf.br/nfgas enderDest","TEndeEmi",false]],"TNFGasInfNFGasDet":[["NItem","nItem,attr","string",false],["ChNFGasAnt","chNFGasAnt,attr,omitempty","TChDFe",false],["NItemAnt","nItemAnt,attr,omitempty","string",false],["GNormal","http://www.portalfiscal.inf.br/nfgas gNormal,omitempty","TNFGasInfNFGasDetGNormal",false],["GAgregadora","http://www.portalfiscal.inf.br/nfgas gAgregadora,omitempty","TNFGasInfNFGasDetGAgregadora",false]],"TNFGasInfNFGasDetGAgregadora":[["CClass","http://www.portalfiscal.inf.br/nfgas cClass","string",false],["VTotDFe","http://www.portalfiscal.inf.br/nfgas vTotDFe","TDec1302",false]],"TNFGasInfNFGasDetGNormal":[["GTarif","http://www.portalfiscal.inf.br/nfgas gTarif,omitempty","TNFGasInfNFGasDetGNormalGTarif",true],["Prod","http://www.portalfiscal.inf.br/nfgas prod","TNFGasInfNFGasDetGNormalProd",false],["Imposto","http://www.portalfiscal.inf.br/nfgas imposto","TImp",false],["GProcRef","http://www.portalfiscal.inf.br/nfgas gProcRef,omitempty","TNFGasInfNFGasDetGNormalGProcRef",false],["InfAdProd","http://www.portalfiscal.inf.br/nfgas infAdProd,omitempty","string",false]],"TNFGasInfNFGasDetGNormalGProcRef":[["VItem","http://www.portalfiscal.inf.br/nfgas vItem","TDec13021310",false],["QFaturada","http://www.portalfiscal.inf.br/nfgas qFaturada","TDec11001104",false],["VProd","http://www.portalfiscal.inf.br/nfgas vProd","TDec13021310",false],["IndDevolucao","http://www.portalfiscal.inf.br/nfgas indDevolucao,omitempty","string",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty","TNFGasInfNFGasDetGNormalGProcRefGIBSCBS",false],["GProc","http://www.portalfiscal.inf.br/nfgas gProc,omitempty","TNFGasInfNFGasDetGNormalGProcRefGProc",true]],"TNFGasInfNFGasDetGNormalGProcRefGIBSCBS":[["VBC","http://www.portalfiscal.inf.br/nfgas vBC","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfgas vIBSUF","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfgas vIBSMun","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfgas vCBS","TDec1302RTC",false]],"TNFGasInfNFGasDetGNormalGProcRefGProc":[["TpProc","http://www.portalfiscal.inf.br/nfgas tpProc","TProcesso",false],["NProcesso","http://www.portalfiscal.inf.br/nfgas nProcesso","string",false]],"TNFGasInfNFGasDetGNormalGTarif":[["DIniTarif","http://www.portalfiscal.inf.br/nfgas dIniTarif","TData",false],["DFimTarif","http://www.portalfiscal.inf.br/nfgas dFimTarif,omitempty","TData",false],["NAto","http://www.portalfiscal.inf.br/nfgas nAto","string",false],["AnoAto","http://www.portalfiscal.inf.br/nfgas anoAto","string",false],["TpFaixaCons","http://www.portalfiscal.inf.br/nfgas tpFaixaCons","TFaixa",false],["VTarifAplic","http://www.portalfiscal.inf.br/nfgas vTarifAplic","string",false]],"TNFGasInfNFGasDetGNormalProd":[["IndOrigemQtd","http://www.portalfiscal.inf.br/nfgas indOrigemQtd","TOrigemQtd",false],["GMedicao","http://www.portalfiscal.inf.br/nfgas gMedicao,omitempty","TNFGasInfNFGasDetGNormalProdGMedicao",false],["CProd","http://www.portalfiscal.inf.br/nfgas cProd","string",false],["XProd","http://www.portalfiscal.inf.br/nfgas xProd","string",false],["CClass","http://www.portalfiscal.inf.br/nfgas cClass","string",false],["CFOP","http://www.portalfiscal.inf.br/nfgas CFOP,omitempty","TCFOP",false],["UMed","http://www.portalfiscal.inf.br/nfgas uMed","TUMedItem",false],["QFaturada","http://www.portalfiscal.inf.br/nfgas qFaturada","TDec11001104",false],["VItem","http://www.portalfiscal.inf.br/nfgas vItem","TDec13021310",false],["FatorPCS","http://www.portalfiscal.inf.br/nfgas fatorPCS,omitempty","TDec11001104",false],["FatorPTZ","http://www.portalfiscal.inf.br/nfgas fatorPTZ,omitempty","TDec11001104",false],["FatorP","http://www.portalfiscal.inf.br/nfgas fatorP,omitempty","TDec11001104",false],["FatorT","http://www.portalfiscal.inf.br/nfgas fatorT,omitempty","TDec11001104",false],["VProd","http://www.portalfiscal.inf.br/nfgas vProd","TDec13021310",false],["VItemLiq","http://www.portalfiscal.inf.br/nfgas vItemLiq,omitempty","TDec13021310",false],["VProdLiq","http://www.portalfiscal.inf.br/nfgas vProdLiq,omitempty","TDec13021310",false],["IndDevolucao","http://www.portalfiscal.inf.br/nfgas indDevolucao,omitempty","string",false],["GPagAntecipado","http://www.portalfiscal.inf.br/nfgas gPagAntecipado,omitempty","TNFGasInfNFGasDetGNormalProdGPagAntecipado",false]],"TNFGasInfNFGasDetGNormalProdGMedicao":[["NMed","http://www.portalfiscal.inf.br/nfgas nMed","string",false],["NContrat","http://www.portalfiscal.inf.br/nfgas nContrat,omitempty","string",false],["GMedida","http://www.portalfiscal.inf.br/nfgas gMedida,omitempty","TMedida",false],["TpMotNaoLeitura","http://www.portalfiscal.inf.br/nfgas tpMotNaoLeitura,omitempty","TMotNaoLeitura",false],["XMotNaoLeitura","http://www.portalfiscal.inf.br/nfgas xMotNaoLeitura,omitempty","string",false]],"TNFGasInfNFGasDetGNormalProdGPagAntecipado":[["ChDFePagAnt","http://www.portalfiscal.inf.br/nfgas chDFePagAnt","TChDFe",false],["NItemPagAnt","http://www.portalfiscal.inf.br/nfgas nItemPagAnt,omitempty","string",false]],"TNFGasInfNFGasEmit":[["CNPJ","http://www.portalfiscal.inf.br/nfgas CNPJ","TCNPJ",false],["IE","http://www.portalfiscal.inf.br/nfgas IE","TIe",false],["XNome","http://www.portalfiscal.inf.br/nfgas xNome","string",false],["XFant","http://www.portalfiscal.inf.br/nfgas xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/nfgas enderEmit","TEndeEmi",false],["ISUFEmit","http://www.portalfiscal.inf.br/nfgas ISUFEmit,omitempty","string",false]],"TNFGasInfNFGasGAgencia":[["NomeAgenciaAtend","http://www.portalfiscal.inf.br/nfgas nomeAgenciaAtend,omitempty","string",false],["EnderAgenciaAtend","http://www.portalfiscal.inf.br/nfgas enderAgenciaAtend,omitempty","string",false],["SitioAgenciaAtend","http://www.portalfiscal.inf.br/nfgas sitioAgenciaAtend,omitempty","string",false],["GHistCons","http://www.portalfiscal.inf.br/nfgas gHistCons,omitempty","TNFGasInfNFGasGAgenciaGHistCons",true],["InfAdReg","http://www.portalfiscal.inf.br/nfgas infAdReg,omitempty","string",false]],"TNFGasInfNFGasGAgenciaGHistCons":[["XHistorico","http://www.portalfiscal.inf.br/nfgas xHistorico","string",false],["GCons","http://www.portalfiscal.inf.br/nfgas gCons,omitempty","TNFGasInfNFGasGAgenciaGHistConsGCons",true],["MedMensal","http://www.portalfiscal.inf.br/nfgas medMensal","TDec13021304",false]],"TNFGasInfNFGasGAgenciaGHistConsGCons":[["CompetFat","http://www.portalfiscal.inf.br/nfgas CompetFat","TCompet",false],["UMed","http://www.portalfiscal.inf.br/nfgas uMed","TUMed",false],["QtdDias","http://www.portalfiscal.inf.br/nfgas qtdDias","string",false],["MedDiaria","http://www.portalfiscal.inf.br/nfgas medDiaria,omitempty","TDec13021304",false],["Consumo","http://www.portalfiscal.inf.br/nfgas consumo,omitempty","TDec13021304",false],["VFat","http://www.portalfiscal.inf.br/nfgas vFat","TDec13021304",false]],"TNFGasInfNFGasGFat":[["CompetFat","http://www.portalfiscal.inf.br/nfgas CompetFat","TCompet",false],["DVencFat","http://www.portalfiscal.inf.br/nfgas dVencFat","TData",false],["DApresFat","http://www.portalfiscal.inf.br/nfgas dApresFat,omitempty","TData",false],["DProxLeitura","http://www.portalfiscal.inf.br/nfgas dProxLeitura","TData",false],["NFat","http://www.portalfiscal.inf.br/nfgas nFat,omitempty","string",false],["CodBarras","http://www.portalfiscal.inf.br/nfgas codBarras","string",false],["CodDebAuto","http://www.portalfiscal.inf.br/nfgas codDebAuto,omitempty","string",false],["CodBanco","http://www.portalfiscal.inf.br/nfgas codBanco,omitempty","string",false],["CodAgencia","http://www.portalfiscal.inf.br/nfgas codAgencia,omitempty","string",false],["EnderCorresp","http://www.portalfiscal.inf.br/nfgas enderCorresp,omitempty","TEndeEmi",false],["GPIX","http://www.portalfiscal.inf.br/nfgas gPIX,omitempty","TNFGasInfNFGasGFatGPIX",false],["InfAdFat","http://www.portalfiscal.inf.br/nfgas infAdFat,omitempty","string",false]],"TNFGasInfNFGasGFatGPIX":[["URLQRCodePIX","http://www.portalfiscal.inf.br/nfgas urlQRCodePIX","string",false]],"TNFGasInfNFGasGMed":[["NMed","nMed,attr","string",false],["IDEqp","http://www.portalfiscal.inf.br/nfgas idEqp","string",false],["DMedAnt","http://www.portalfiscal.inf.br/nfgas dMedAnt","TData",false],["VMedAnt","http://www.portalfiscal.inf.br/nfgas vMedAnt","TDec13021304",false],["DMedAtu","http://www.portalfiscal.inf.br/nfgas dMedAtu","TData",false],["VMedAtu","http://www.portalfiscal.inf.br/nfgas vMedAtu","TDec13021304",false],["DMedProx","http://www.portalfiscal.inf.br/nfgas dMedProx,omitempty","TData",false],["TpEqp","http://www.portalfiscal.inf.br/nfgas tpEqp","string",false],["TpMedidor","http://www.portalfiscal.inf.br/nfgas tpMedidor,omitempty","string",false],["DescPontoCons","http://www.portalfiscal.inf.br/nfgas descPontoCons,omitempty","string",false]],"TNFGasInfNFGasGSub":[["ChNFGas","http://www.portalfiscal.inf.br/nfgas chNFGas,omitempty","TChDFe",false],["GNF","http://www.portalfiscal.inf.br/nfgas gNF,omitempty","TNFGasInfNFGasGSubGNF",false],["MotSub","http://www.portalfiscal.inf.br/nfgas motSub","TMotSub",false]],"TNFGasInfNFGasGSubGNF":[["CNPJ","http://www.portalfiscal.inf.br/nfgas CNPJ","TCNPJ",false],["Serie","http://www.portalfiscal.inf.br/nfgas serie","string",false],["NNF","http://www.portalfiscal.inf.br/nfgas nNF","TNF",false],["CompetEmis","http://www.portalfiscal.inf.br/nfgas CompetEmis","TCompet",false],["CompetApur","http://www.portalfiscal.inf.br/nfgas CompetApur","TCompet",false],["Hash115","http://www.portalfiscal.inf.br/nfgas hash115,omitempty","string",false]],"TNFGasInfNFGasGVolContrat":[["NContrat","nContrat,attr","string",false],["TpVolContrat","http://www.portalfiscal.inf.br/nfgas tpVolContrat","TGrContrat",false],["QUnidContrat","http://www.portalfiscal.inf.br/nfgas qUnidContrat","TDec13021306",false]],"TNFGasInfNFGasIde":[["CUF","http://www.portalfiscal.inf.br/nfgas cUF","TCodUFIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/nfgas tpAmb","TAmb",false],["Mod","http://www.portalfiscal.inf.br/nfgas mod","TModNF",false],["Serie","http://www.portalfiscal.inf.br/nfgas serie","TSerie",false],["NNF","http://www.portalfiscal.inf.br/nfgas nNF","TNF",false],["CNF","http://www.portalfiscal.inf.br/nfgas cNF","string",false],["CDV","http://www.portalfiscal.inf.br/nfgas cDV","string",false],["DhEmi","http://www.portalfiscal.inf.br/nfgas dhEmi","TDateTimeUTC",false],["TpEmis","http://www.portalfiscal.inf.br/nfgas tpEmis","TtpEmis",false],["NSiteAutoriz","http://www.portalfiscal.inf.br/nfgas nSiteAutoriz","string",false],["CMunFG","http://www.portalfiscal.inf.br/nfgas cMunFG","TCodMunIBGE",false],["FinNFGas","http://www.portalfiscal.inf.br/nfgas finNFGas","TFinNF",false],["TpFat","http://www.portalfiscal.inf.br/nfgas tpFat","TFatNF",false],["VerProc","http://www.portalfiscal.inf.br/nfgas verProc","string",false],["DhCont","http://www.portalfiscal.inf.br/nfgas dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/nfgas xJust,omitempty","string",false],["GCompraGov","http://www.portalfiscal.inf.br/nfgas gCompraGov,omitempty","TCompraGovReduzido",false],["TpPagAnt","http://www.portalfiscal.inf.br/nfgas tpPagAnt,omitempty","TPagAnt",false]],"TNFGasInfNFGasInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/nfgas infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/nfgas infCpl,omitempty","string",true]],"TNFGasInfNFGasInstalacao":[["IDInstalacao","http://www.portalfiscal.inf.br/nfgas idInstalacao","string",false],["IDCodCliente","http://www.portalfiscal.inf.br/nfgas idCodCliente,omitempty","string",false],["TpInstalacao","http://www.portalfiscal.inf.br/nfgas tpInstalacao","TLigacao",false],["NContrato","http://www.portalfiscal.inf.br/nfgas nContrato,omitempty","string",false],["TpClasse","http://www.portalfiscal.inf.br/nfgas tpClasse","TClasse",false],["XClasse","http://www.portalfiscal.inf.br/nfgas xClasse,omitempty","string",false],["LatGPS","http://www.portalfiscal.inf.br/nfgas latGPS,omitempty","TLatitude",false],["LongGPS","http://www.portalfiscal.inf.br/nfgas longGPS,omitempty","TLongitude",false],["CodRoteiroLeitura","http://www.portalfiscal.inf.br/nfgas codRoteiroLeitura,omitempty","string",false]],"TNFGasInfNFGasPgtoVinc":[["Pgto","http://www.portalfiscal.inf.br/nfgas pgto,omitempty","TPagamentoRTC",true]],"TNFGasInfNFGasSupl":[["QRCodNFGas","http://www.portalfiscal.inf.br/nfgas qrCodNFGas","string",false]],"TNFGasInfNFGasTotal":[["VProd","http://www.portalfiscal.inf.br/nfgas vProd","TDec1302",false],["VProdLiq","http://www.portalfiscal.inf.br/nfgas vProdLiq,omitempty","TDec1302",false],["ICMSTot","http://www.portalfiscal.inf.br/nfgas ICMSTot","TNFGasInfNFGasTotalICMSTot",false],["VRetTribTot","http://www.portalfiscal.inf.br/nfgas vRetTribTot","TNFGasInfNFGasTotalVRetTribTot",false],["VCOFINS","http://www.portalfiscal.inf.br/nfgas vCOFINS","TDec1302",false],["VPIS","http://www.portalfiscal.inf.br/nfgas vPIS","TDec1302",false],["VTxReg","http://www.portalfiscal.inf.br/nfgas vTxReg","TDec1302",false],["VNF","http://www.portalfiscal.inf.br/nfgas vNF","TDec1302",false],["IBSCBSTot","http://www.portalfiscal.inf.br/nfgas IBSCBSTot","TIBSCBSTot",false],["VTotDFe","http://www.portalfiscal.inf.br/nfgas vTotDFe","TDec1302",false]],"TNFGasInfNFGasTotalICMSTot":[["VBC","http://www.portalfiscal.inf.br/nfgas vBC","TDec1302",false],["VICMS","http://www.portalfiscal.inf.br/nfgas vICMS","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nfgas vICMSDeson","TDec1302",false],["VFCP","http://www.portalfiscal.inf.br/nfgas vFCP","TDec1302",false],["VBCST","http://www.portalfiscal.inf.br/nfgas vBCST","TDec1302",false],["VST","http://www.portalfiscal.inf.br/nfgas vST","TDec1302",false],["VFCPST","http://www.portalfiscal.inf.br/nfgas vFCPST","TDec1302",false]],"TNFGasInfNFGasTotalVRetTribTot":[["VRetPIS","http://www.portalfiscal.inf.br/nfgas vRetPIS","TDec1302",false],["VRetCOFINS","http://www.portalfiscal.inf.br/nfgas vRetCofins","TDec1302",false],["VRetCSLL","http://www.portalfiscal.inf.br/nfgas vRetCSLL","TDec1302",false],["VIRRF","http://www.portalfiscal.inf.br/nfgas vIRRF","TDec1302",false]],"TPagRef":[["RefDFe","http://www.portalfiscal.inf.br/nfgas refDFe,omitempty","TChDFeRTC",true]],"TPagamentoRTC":[["NPag","nPag,attr","string",false],["IDTransacao","idTransacao,attr","string",false],["TpMeioPgto","http://www.portalfiscal.inf.br/nfgas tpMeioPgto","string",false],["CNPJReceb","http://www.portalfiscal.inf.br/nfgas CNPJReceb","TCNPJRTC",false],["CNPJBasePSP","http://www.portalfiscal.inf.br/nfgas CNPJBasePSP","TCNPJBaseRTC",false]],"TProtNFGas":[["Versao","versao,attr","TVerNFGas",false],["InfProt","http://www.portalfiscal.inf.br/nfgas infProt","TProtNFGasInfProt",false],["InfFisco","http://www.portalfiscal.inf.br/nfgas infFisco,omitempty","TProtNFGasInfFisco",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtNFGasInfFisco":[["CMsg","http://www.portalfiscal.inf.br/nfgas cMsg","string",false],["XMsg","http://www.portalfiscal.inf.br/nfgas xMsg","TMotivo",false]],"TProtNFGasInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/nfgas tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nfgas verAplic","TVerAplic",false],["ChNFGas","http://www.portalfiscal.inf.br/nfgas chNFGas","TChDFe",false],["DhRecbto","http://www.portalfiscal.inf.br/nfgas dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/nfgas nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/nfgas digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/nfgas cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/nfgas xMotivo","TMotivo",false]],"TRed":[["PRedAliq","http://www.portalfiscal.inf.br/nfgas pRedAliq","TDec030204RTC",false],["PAliqEfet","http://www.portalfiscal.inf.br/nfgas pAliqEfet","TDec030204RTC",false]],"TRespTec":[["CNPJ","http://www.portalfiscal.inf.br/nfgas CNPJ","TCNPJ",false],["XContato","http://www.portalfiscal.inf.br/nfgas xContato","string",false],["Email","http://www.portalfiscal.inf.br/nfgas email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/nfgas fone","string",false],["IDCSRT","http://www.portalfiscal.inf.br/nfgas idCSRT,omitempty","string",false],["HashCSRT","http://www.portalfiscal.inf.br/nfgas hashCSRT,omitempty","string",false]],"TRetNFGas":[["Versao","versao,attr","TVerNFGas",false],["TpAmb","http://www.portalfiscal.inf.br/nfgas tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/nfgas cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/nfgas verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/nfgas cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/nfgas xMotivo","TMotivo",false],["ProtNFGas","http://www.portalfiscal.inf.br/nfgas protNFGas,omitempty","TProtNFGas",false]],"TTotalSN":[["VRBSNTot","http://www.portalfiscal.inf.br/nfgas vRBSNTot","TDec1302RTC",false],["VIBSSNTot","http://www.portalfiscal.inf.br/nfgas vIBSSNTot,omitempty","TDec1302RTC",false],["VIBSSNtotPendSusp","http://www.portalfiscal.inf.br/nfgas vIBSSNtotPendSusp,omitempty","TDec1302RTC",false],["VCBSSNTot","http://www.portalfiscal.inf.br/nfgas vCBSSNTot,omitempty","TDec1302RTC",false],["VCBSSNtotPendSusp","http://www.portalfiscal.inf.br/nfgas vCBSSNtotPendSusp,omitempty","TDec1302RTC",false]],"TTransfCred":[["VIBS","http://www.portalfiscal.inf.br/nfgas vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfgas vCBS","TDec1302RTC",false]],"TTribBPe":[["CST","http://www.portalfiscal.inf.br/nfgas CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfgas cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty","TEstornoCred",false]],"TTribCTe":[["CST","http://www.portalfiscal.inf.br/nfgas CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfgas cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty","TEstornoCred",false]],"TTribCompraGov":[["PAliqIBSUF","http://www.portalfiscal.inf.br/nfgas pAliqIBSUF","TDec030204RTC",false],["VTribIBSUF","http://www.portalfiscal.inf.br/nfgas vTribIBSUF","TDec1302RTC",false],["PAliqIBSMun","http://www.portalfiscal.inf.br/nfgas pAliqIBSMun","TDec030204RTC",false],["VTribIBSMun","http://www.portalfiscal.inf.br/nfgas vTribIBSMun","TDec1302RTC",false],["PAliqCBS","http://www.portalfiscal.inf.br/nfgas pAliqCBS","TDec030204RTC",false],["VTribCBS","http://www.portalfiscal.inf.br/nfgas vTribCBS","TDec1302RTC",false]],"TTribItemSN":[["NItem","nItem,attr","string",false],["VRBSNItem","http://www.portalfiscal.inf.br/nfgas vRBSNItem","TDec1302RTC",false],["TpRBSN","http://www.portalfiscal.inf.br/nfgas tpRBSN","TRBSN",false],["PIBSSN","http://www.portalfiscal.inf.br/nfgas pIBSSN,omitempty","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/nfgas vIBSSN,omitempty","TDec1302RTC",false],["PCBSSN","http://www.portalfiscal.inf.br/nfgas pCBSSN,omitempty","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/nfgas vCBSSN,omitempty","TDec1302RTC",false],["VIBSPendSusp","http://www.portalfiscal.inf.br/nfgas vIBSPendSusp,omitempty","TDec1302RTC",false],["VCBSPendSusp","http://www.portalfiscal.inf.br/nfgas vCBSPendSusp,omitempty","TDec1302RTC",false]],"TTribNF3e":[["CST","http://www.portalfiscal.inf.br/nfgas CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfgas cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFAg":[["CST","http://www.portalfiscal.inf.br/nfgas CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfgas cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFCe":[["CST","http://www.portalfiscal.inf.br/nfgas CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfgas cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/nfgas gIBSCBSMono,omitempty","TMonofasia",false]],"TTribNFCom":[["CST","http://www.portalfiscal.inf.br/nfgas CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfgas cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFGas":[["CST","http://www.portalfiscal.inf.br/nfgas CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfgas cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFe":[["CST","http://www.portalfiscal.inf.br/nfgas CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfgas cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/nfgas gIBSCBSMono,omitempty","TMonofasia",false],["GTransfCred","http://www.portalfiscal.inf.br/nfgas gTransfCred,omitempty","TTransfCred",false],["GAjusteCompet","http://www.portalfiscal.inf.br/nfgas gAjusteCompet,omitempty","TAjusteCompet",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty","TEstornoCred",false],["GCredPresOper","http://www.portalfiscal.inf.br/nfgas gCredPresOper,omitempty","TCredPresOper",false],["GCredPresIBSZFM","http://www.portalfiscal.inf.br/nfgas gCredPresIBSZFM,omitempty","TCredPresIBSZFM",false]],"TTribRegular":[["CSTReg","http://www.portalfiscal.inf.br/nfgas CSTReg","TCST",false],["CClassTribReg","http://www.portalfiscal.inf.br/nfgas cClassTribReg","TcClassTrib",false],["PAliqEfetRegIBSUF","http://www.portalfiscal.inf.br/nfgas pAliqEfetRegIBSUF","TDec030204RTC",false],["VTribRegIBSUF","http://www.portalfiscal.inf.br/nfgas vTribRegIBSUF","TDec1302RTC",false],["PAliqEfetRegIBSMun","http://www.portalfiscal.inf.br/nfgas pAliqEfetRegIBSMun","TDec030204RTC",false],["VTribRegIBSMun","http://www.portalfiscal.inf.br/nfgas vTribRegIBSMun","TDec1302RTC",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfgas pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfgas vTribRegCBS","TDec1302RTC",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
