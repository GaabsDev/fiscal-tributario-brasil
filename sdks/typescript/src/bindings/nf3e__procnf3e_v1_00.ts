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
export interface TANEELGHistFatGGrandFat {
    CompetFat: TCompet;
    VFat: TDec13021304;
    UMed: TUMed;
    QtdDias: string;
}
export interface TANEELGHistFat {
    XGrandFat: string;
    GGrandFat: ReadonlyArray<TANEELGHistFatGGrandFat>;
}
export interface TANEEL {
    GHistFat: ReadonlyArray<TANEELGHistFat>;
}
export type TAcessante = string;
export interface TAjusteCompet {
    CompetApur: TCompetApur;
    VIBS: TDec1302RTC;
    VCBS: TDec1302RTC;
}
export type TAjusteNF3eAnt = string;
export type TAjusteNF3eAntV2 = string;
export type TAmb = string;
export type TAtoANEEL = string;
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
export type TFase = string;
export type TFinNF3e = string;
export type TFonteEnergia = string;
export type TGrContrat = string;
export type TGrMed = string;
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
export interface TImpICMS10 {
    CST: string;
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
    VICMSDeson?: TDec1302;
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
export interface TImpPISEfet {
    VBCPISEfet: TDec1302;
    PPISEfet: TDec0302a04;
    VPISEfet: TDec1302;
}
export interface TImpCOFINS {
    CST: string;
    VBC: TDec1302;
    PCOFINS: TDec0302a04;
    VCOFINS: TDec1302;
}
export interface TImpCOFINSEfet {
    VBCCOFINSEfet: TDec1302;
    PCOFINSEfet: TDec0302a04;
    VCOFINSEfet: TDec1302;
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
    ICMS10?: TImpICMS10;
    ICMS20?: TImpICMS20;
    ICMS40?: TImpICMS40;
    ICMS51?: TImpICMS51;
    ICMS60?: TImpICMS60;
    ICMS90?: TImpICMS90;
    GICMSPrevistoPagtoAntecip?: TImpGICMSPrevistoPagtoAntecip;
    IndSemCST?: string;
    PIS?: TImpPIS;
    PISEfet?: TImpPISEfet;
    COFINS?: TImpCOFINS;
    COFINSEfet?: TImpCOFINSEfet;
    RetTrib?: TImpRetTrib;
    IBSCBS?: TTribNF3e;
}
export type TIndDoacao = string;
export type TIndIEDest = string;
export type TJust = string;
export type TLatitude = string;
export type TLongitude = string;
export type TMed = string;
export interface TMedida {
    TpGrMed: TGrMed;
    CPosTarif: TPosTarifCompleto;
    UMed: TUMed;
    VMedAnt: TDec13021304;
    VMedAtu: TDec13021304;
    VConst: TDec13021306;
    VMed: TDec13021304;
    PPerdaTran?: TDec0302;
    VMedPerdaTran?: TDec13021304;
    VMedPerdaTec?: TDec13021304;
}
export type TModNF3e = string;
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
export type TMotAjuste = string;
export type TMotNaoLeitura = string;
export type TMotSub = string;
export type TMotivo = string;
export type TNF = string;
export interface TNF3eInfNF3eIde {
    CUF: TCodUFIBGE;
    TpAmb: TAmb;
    Mod: TModNF3e;
    Serie: TSerie;
    NNF: TNF;
    CNF: string;
    CDV: string;
    DhEmi: TDateTimeUTC;
    TpEmis: TtpEmis;
    NSiteAutoriz: string;
    CMunFG: TCodMunIBGE;
    FinNF3e: TFinNF3e;
    VerProc: string;
    DhCont?: TDateTimeUTC;
    XJust?: string;
    GCompraGov?: TCompraGovReduzido;
    TpPagAnt?: TPagAnt;
}
export interface TNF3eInfNF3eEmit {
    CNPJ: TCNPJ;
    IE: TIe;
    XNome: string;
    XFant?: string;
    EnderEmit: TEndeEmi;
    ISUFEmit?: string;
}
export interface TNF3eInfNF3eDest {
    XNome: string;
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    IDOutros?: string;
    IndIEDest: TIndIEDest;
    IE?: TIeDest;
    IM?: string;
    CNIS?: string;
    NB?: string;
    XNomeAdicional?: string;
    EnderDest: TEndeEmi;
}
export interface TNF3eInfNF3eAcessante {
    IDAcesso: string;
    IDCodCliente?: string;
    TpAcesso: TAcessante;
    XNomeUC?: string;
    TpClasse?: TClasse;
    TpSubClasse?: TSubClasse;
    TpFase: TFase;
    TpGrpTensao: TGrpTensao;
    TpModTar: TModTar;
    LatGPS: TLatitude;
    LongGPS: TLongitude;
    CodRoteiroLeitura?: string;
}
export interface TNF3eInfNF3eGSubGNF {
    CNPJ: TCNPJ;
    Serie: string;
    NNF: TNF;
    CompetEmis: TCompet;
    CompetApur: TCompet;
    Hash115?: string;
}
export interface TNF3eInfNF3eGSub {
    ChNF3e?: TChDFe;
    GNF?: TNF3eInfNF3eGSubGNF;
    MotSub: TMotSub;
}
export interface TNF3eInfNF3eGJudic {
    ChNF3e: TChDFe;
}
export interface TNF3eInfNF3eGGrContrat {
    NContrat: string;
    TpGrContrat: TGrContrat;
    TpPosTar: TPosTarSimples;
    QUnidContrat: TDec13021306;
}
export interface TNF3eInfNF3eGMed {
    NMed: string;
    IDMedidor: string;
    DMedAnt: TData;
    DMedAtu: TData;
}
export interface TNF3eInfNF3eGSCEEGConsumidor {
    InnerXML: string;
}
export interface TNF3eInfNF3eGSCEEGSaldoCred {
    TpPosTar: TPosTarSimples;
    VSaldAnt: TDec11001104;
    VCredExpirado: TDec11001104;
    VSaldAtual: TDec11001104;
    VCredExpirar?: TDec11001104;
    CompetExpirar?: TCompet;
}
export interface TNF3eInfNF3eGSCEEGTipoSaldoGSaldoCred {
    TpPosTar: TPosTarSimples;
    VSaldAnt: TDec11001104;
    VCredExpirado: TDec11001104;
    VSaldAtual: TDec11001104;
    VCredExpirar?: TDec11001104;
    CompetExpirar?: TCompet;
}
export interface TNF3eInfNF3eGSCEEGTipoSaldo {
    NTipoSaldo: string;
    GSaldoCred: ReadonlyArray<TNF3eInfNF3eGSCEEGTipoSaldoGSaldoCred>;
}
export interface TNF3eInfNF3eGSCEE {
    TpPartComp: TPartComp;
    GConsumidor: ReadonlyArray<TNF3eInfNF3eGSCEEGConsumidor>;
    GSaldoCred: ReadonlyArray<TNF3eInfNF3eGSCEEGSaldoCred>;
    GTipoSaldo: ReadonlyArray<TNF3eInfNF3eGSCEEGTipoSaldo>;
}
export interface TNF3eInfNF3eNFdetDetGAjusteNF3eAnt {
    TpAjuste: TAjusteNF3eAnt;
    MotAjuste: TMotAjuste;
}
export interface TNF3eInfNF3eNFdetDetDetItemAntRetTrib {
    VRetPIS: TDec13021308;
    VRetCOFINS: TDec13021308;
    VRetCSLL: TDec13021308;
    VBCIRRF: TDec13021308;
    VIRRF: TDec13021308;
}
export interface TNF3eInfNF3eNFdetDetDetItemAnt {
    NItemAnt: string;
    VItem: TDec13021310;
    QFaturada: TDec11001104;
    VProd: TDec13021310;
    CClass: string;
    VBC?: TDec1302;
    PICMS?: TDec0302;
    VICMS?: TDec1302;
    VFCP?: TDec1302;
    VBCST?: TDec1302;
    VICMSST?: TDec1302;
    VFCPST?: TDec1302;
    VPIS?: TDec1302;
    VPISEfet?: TDec1302;
    VCOFINS?: TDec1302;
    VCOFINSEfet?: TDec1302;
    RetTrib?: TNF3eInfNF3eNFdetDetDetItemAntRetTrib;
    IndDevolucao?: string;
}
export interface TNF3eInfNF3eNFdetDetDetItemGTarif {
    DIniTarif: TData;
    DFimTarif: TData;
    TpAto: TAtoANEEL;
    NAto: string;
    AnoAto: string;
    TpTarif: TTarifa;
    CPosTarif: TPosTarifCompleto;
    UMed: string;
    VTarifHom: string;
    VTarifAplic?: string;
    MotDifTarif?: string;
}
export interface TNF3eInfNF3eNFdetDetDetItemGAdBand {
    DIniAdBand: TData;
    DFimAdBand: TData;
    TpBand: TBand;
    VAdBand: TDec13021310;
    VAdBandAplic?: TDec13021310;
    MotDifBand?: string;
}
export interface TNF3eInfNF3eNFdetDetDetItemProdGMedicao {
    NMed: string;
    NContrat?: string;
    GMedida?: TMedida;
    TpMotNaoLeitura?: TMotNaoLeitura;
}
export interface TNF3eInfNF3eNFdetDetDetItemProdGPagAntecipado {
    ChDFePagAnt: TChDFe;
    NItemPagAnt?: string;
}
export interface TNF3eInfNF3eNFdetDetDetItemProd {
    IndOrigemQtd: TOrigemQtd;
    GMedicao?: TNF3eInfNF3eNFdetDetDetItemProdGMedicao;
    CProd: string;
    XProd: string;
    CClass: string;
    CFOP?: TCFOP;
    UMed: TUMedItem;
    QFaturada: TDec11001104;
    VItem: TDec13021310;
    VProd: TDec13021310;
    VItemLiq?: TDec13021310;
    VProdLiq?: TDec13021310;
    IndDevolucao?: string;
    IndPrecoACL?: string;
    GPagAntecipado?: TNF3eInfNF3eNFdetDetDetItemProdGPagAntecipado;
}
export interface TNF3eInfNF3eNFdetDetDetItemGProcRefGIBSCBS {
    VBC: TDec1302RTC;
    VIBSUF: TDec1302RTC;
    VIBSMun: TDec1302RTC;
    VCBS: TDec1302RTC;
}
export interface TNF3eInfNF3eNFdetDetDetItemGProcRefGProc {
    TpProc: TProcesso;
    NProcesso: string;
}
export interface TNF3eInfNF3eNFdetDetDetItemGProcRef {
    VItem: TDec13021310;
    QFaturada: TDec11001104;
    VProd: TDec13021310;
    IndDevolucao?: string;
    VBC?: TDec1302;
    PICMS?: TDec0302;
    VICMS?: TDec1302;
    PFCP?: TDec0302a04Opc;
    VFCP?: TDec1302;
    VBCST?: TDec1302;
    PICMSST?: TDec0302;
    VICMSST?: TDec1302;
    PFCPST?: TDec0302a04Opc;
    VFCPST?: TDec1302;
    VPIS?: TDec1302;
    VPISEfet?: TDec1302;
    VCOFINS?: TDec1302;
    VCOFINSEfet?: TDec1302;
    GIBSCBS?: TNF3eInfNF3eNFdetDetDetItemGProcRefGIBSCBS;
    GProc: ReadonlyArray<TNF3eInfNF3eNFdetDetDetItemGProcRefGProc>;
}
export interface TNF3eInfNF3eNFdetDetDetItemGContab {
    CContab: string;
    XContab: string;
    VContab: TDec1302;
    TpLanc: string;
}
export interface TNF3eInfNF3eNFdetDetDetItem {
    NItemAnt?: string;
    GTarif: ReadonlyArray<TNF3eInfNF3eNFdetDetDetItemGTarif>;
    GAdBand: ReadonlyArray<TNF3eInfNF3eNFdetDetDetItemGAdBand>;
    Prod: TNF3eInfNF3eNFdetDetDetItemProd;
    Imposto: TImp;
    GProcRef?: TNF3eInfNF3eNFdetDetDetItemGProcRef;
    GContab: ReadonlyArray<TNF3eInfNF3eNFdetDetDetItemGContab>;
    InfAdProd?: string;
}
export interface TNF3eInfNF3eNFdetDet {
    NItem: string;
    GAjusteNF3eAnt?: TNF3eInfNF3eNFdetDetGAjusteNF3eAnt;
    DetItemAnt?: TNF3eInfNF3eNFdetDetDetItemAnt;
    DetItem?: TNF3eInfNF3eNFdetDetDetItem;
}
export interface TNF3eInfNF3eNFdet {
    ChNF3eAnt?: TChDFe;
    Mod6HashAnt?: Base64Binary;
    Det: ReadonlyArray<TNF3eInfNF3eNFdetDet>;
}
export interface TNF3eInfNF3eTotalICMSTot {
    VBC: TDec1302;
    VICMS: TDec1302;
    VICMSDeson: TDec1302;
    VFCP: TDec1302;
    VBCST: TDec1302;
    VST: TDec1302;
    VFCPST: TDec1302;
}
export interface TNF3eInfNF3eTotalVRetTribTot {
    VRetPIS: TDec1302;
    VRetCOFINS: TDec1302;
    VRetCSLL: TDec1302;
    VIRRF: TDec1302;
}
export interface TNF3eInfNF3eTotal {
    VProd: TDec1302;
    VProdLiq?: TDec1302;
    ICMSTot: TNF3eInfNF3eTotalICMSTot;
    VRetTribTot: TNF3eInfNF3eTotalVRetTribTot;
    VCOFINS: TDec1302;
    VCOFINSEfet: TDec1302;
    VPIS: TDec1302;
    VPISEfet: TDec1302;
    VNF: TDec1302;
    IBSCBSTot?: TIBSCBSTot;
    VTotDFe?: TDec1302;
}
export interface TNF3eInfNF3ePgtoVinc {
    Pgto: ReadonlyArray<TPagamentoRTC>;
}
export interface TNF3eInfNF3eGFatGPIX {
    URLQRCodePIX: string;
}
export interface TNF3eInfNF3eGFat {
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
    GPIX?: TNF3eInfNF3eGFatGPIX;
}
export interface TNF3eInfNF3eAutXML {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
}
export interface TNF3eInfNF3eInfAdic {
    InfAdFisco?: string;
    InfCpl: ReadonlyArray<string>;
}
export interface TNF3eInfNF3e {
    Versao: TVerNF3e;
    ID: string;
    Ide: TNF3eInfNF3eIde;
    Emit: TNF3eInfNF3eEmit;
    Dest: TNF3eInfNF3eDest;
    Acessante: TNF3eInfNF3eAcessante;
    GSub?: TNF3eInfNF3eGSub;
    GJudic?: TNF3eInfNF3eGJudic;
    GGrContrat: ReadonlyArray<TNF3eInfNF3eGGrContrat>;
    GMed: ReadonlyArray<TNF3eInfNF3eGMed>;
    GSCEE?: TNF3eInfNF3eGSCEE;
    NFdet: ReadonlyArray<TNF3eInfNF3eNFdet>;
    Total: TNF3eInfNF3eTotal;
    PgtoVinc?: TNF3eInfNF3ePgtoVinc;
    GFat: TNF3eInfNF3eGFat;
    GANEEL: TANEEL;
    AutXML: ReadonlyArray<TNF3eInfNF3eAutXML>;
    InfAdic?: TNF3eInfNF3eInfAdic;
    GRespTec?: TRespTec;
}
export interface TNF3eInfNF3eSupl {
    QRCodNF3e: string;
}
export interface TNF3e {
    InfNF3e: TNF3eInfNF3e;
    InfNF3eSupl: TNF3eInfNF3eSupl;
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
export type TPartComp = string;
export type TPosTarSimples = string;
export type TPosTarifCompleto = string;
export type TProcEmi = string;
export type TProcesso = string;
export type TProt = string;
export interface TProtNF3eInfProt {
    ID?: ID;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    ChNF3e: TChDFe;
    DhRecbto: TDateTimeUTC;
    NProt?: TProt;
    DigVal?: DigestValueType;
    CStat: string;
    XMotivo: TMotivo;
}
export interface TProtNF3eInfFisco {
    CMsg: string;
    XMsg: TMotivo;
}
export interface TProtNF3e {
    Versao: TVerNF3e;
    InfProt: TProtNF3eInfProt;
    InfFisco?: TProtNF3eInfFisco;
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
export interface TRetEnviNF3eInfRec {
    NRec: TRec;
    DhRecbto: TDateTimeUTC;
    TMed: string;
}
export interface TRetEnviNF3e {
    Versao: TVerNF3e;
    TpAmb: TAmb;
    CUF: TCodUFIBGE;
    VerAplic: TVerAplic;
    CStat: TStat;
    XMotivo: TMotivo;
    InfRec?: TRetEnviNF3eInfRec;
}
export interface TRetNF3e {
    Versao: TVerNF3e;
    TpAmb: TAmb;
    CUF: TCodUFIBGE;
    VerAplic: TVerAplic;
    CStat: TStat;
    XMotivo: TMotivo;
    ProtNF3e?: TProtNF3e;
}
export type TSegCodBarra = string;
export type TSerie = string;
export type TServ = string;
export type TStat = string;
export type TString = string;
export type TStringRTC = string;
export type TSubClasse = string;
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
export type TVerNF3e = string;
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
export interface NF3eProcContent {
    Versao: TVerNF3e;
    IpTransmissor?: TIPv4;
    NPortaCon?: string;
    DhConexao?: TDateTimeUTC;
    NF3e: TNF3e;
    ProtNF3e: TProtNF3e;
}
export interface NF3eProc {
    XMLName: string;
    Content: NF3eProcContent;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"NF3eProc":[["XMLName","http://www.portalfiscal.inf.br/nf3e nf3eProc","string",false],["Content","","NF3eProcContent",false]],"NF3eProcContent":[["Versao","versao,attr","TVerNF3e",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","TDateTimeUTC",false],["NF3e","http://www.portalfiscal.inf.br/nf3e NF3e","TNF3e",false],["ProtNF3e","http://www.portalfiscal.inf.br/nf3e protNF3e","TProtNF3e",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TALCZFMCBS":[["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nf3e pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nf3e vTribRegCBS","TDec1302RTC",false]],"TALCZFMCBSNFe":[["TpALCZFMCBS","http://www.portalfiscal.inf.br/nf3e tpALCZFMCBS","string",false],["NProcSuframa","http://www.portalfiscal.inf.br/nf3e nProcSuframa,omitempty","string",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nf3e pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nf3e vTribRegCBS","TDec1302RTC",false]],"TANEEL":[["GHistFat","http://www.portalfiscal.inf.br/nf3e gHistFat,omitempty","TANEELGHistFat",true]],"TANEELGHistFat":[["XGrandFat","http://www.portalfiscal.inf.br/nf3e xGrandFat","string",false],["GGrandFat","http://www.portalfiscal.inf.br/nf3e gGrandFat,omitempty","TANEELGHistFatGGrandFat",true]],"TANEELGHistFatGGrandFat":[["CompetFat","http://www.portalfiscal.inf.br/nf3e CompetFat","TCompet",false],["VFat","http://www.portalfiscal.inf.br/nf3e vFat","TDec13021304",false],["UMed","http://www.portalfiscal.inf.br/nf3e uMed","TUMed",false],["QtdDias","http://www.portalfiscal.inf.br/nf3e qtdDias","string",false]],"TAjusteCompet":[["CompetApur","http://www.portalfiscal.inf.br/nf3e competApur","TCompetApur",false],["VIBS","http://www.portalfiscal.inf.br/nf3e vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nf3e vCBS","TDec1302RTC",false]],"TCIBS":[["VBC","http://www.portalfiscal.inf.br/nf3e vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nf3e gIBSUF","TCIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nf3e gIBSMun","TCIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nf3e vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nf3e gCBS","TCIBSGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nf3e gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nf3e gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSGCBS":[["PCBS","http://www.portalfiscal.inf.br/nf3e pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nf3e gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nf3e gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nf3e gALCZFMCBS,omitempty","TALCZFMCBS",false],["VCBS","http://www.portalfiscal.inf.br/nf3e vCBS","TDec1302RTC",false]],"TCIBSGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nf3e pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nf3e gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nf3e gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nf3e vIBSMun","TDec1302RTC",false]],"TCIBSGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nf3e pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nf3e gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nf3e gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nf3e vIBSUF","TDec1302RTC",false]],"TCIBSNFe":[["VBC","http://www.portalfiscal.inf.br/nf3e vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nf3e gIBSUF","TCIBSNFeGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nf3e gIBSMun","TCIBSNFeGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nf3e vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nf3e gCBS","TCIBSNFeGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nf3e gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nf3e gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSNFeGCBS":[["PCBS","http://www.portalfiscal.inf.br/nf3e pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nf3e gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nf3e gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nf3e gALCZFMCBS,omitempty","TALCZFMCBSNFe",false],["VCBS","http://www.portalfiscal.inf.br/nf3e vCBS","TDec1302RTC",false]],"TCIBSNFeGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nf3e pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nf3e gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nf3e gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nf3e vIBSMun","TDec1302RTC",false]],"TCIBSNFeGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nf3e pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nf3e gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nf3e gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nf3e vIBSUF","TDec1302RTC",false]],"TCompraGov":[["TpEnteGov","http://www.portalfiscal.inf.br/nf3e tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nf3e pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nf3e tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nf3e refDFeAnt,omitempty","TChDFeRTC",true]],"TCompraGovReduzido":[["TpEnteGov","http://www.portalfiscal.inf.br/nf3e tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nf3e pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nf3e tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nf3e refDFeAnt,omitempty","TChDFeRTC",true]],"TCredPres":[["PCredPres","http://www.portalfiscal.inf.br/nf3e pCredPres","TDec030204RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nf3e vCredPres,omitempty","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nf3e vCredPresCondSus,omitempty","TDec1302RTC",false]],"TCredPresIBSZFM":[["CompetApur","http://www.portalfiscal.inf.br/nf3e competApur","TCompetApur",false],["TpCredPresIBSZFM","http://www.portalfiscal.inf.br/nf3e tpCredPresIBSZFM","TTpCredPresIBSZFM",false],["VCredPresIBSZFM","http://www.portalfiscal.inf.br/nf3e vCredPresIBSZFM","TDec1302RTC",false]],"TCredPresOper":[["VBCCredPres","http://www.portalfiscal.inf.br/nf3e vBCCredPres","TDec1302RTC",false],["CCredPres","http://www.portalfiscal.inf.br/nf3e cCredPres","TcCredPres",false],["GIBSCredPres","http://www.portalfiscal.inf.br/nf3e gIBSCredPres,omitempty","TCredPres",false],["GCBSCredPres","http://www.portalfiscal.inf.br/nf3e gCBSCredPres,omitempty","TCredPres",false]],"TDevTrib":[["PDevTrib","http://www.portalfiscal.inf.br/nf3e pDevTrib,omitempty","TDec030204RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nf3e vDevTrib","TDec1302RTC",false]],"TDif":[["PDif","http://www.portalfiscal.inf.br/nf3e pDif","TDec030204RTC",false],["VDif","http://www.portalfiscal.inf.br/nf3e vDif","TDec1302RTC",false]],"TEmpresaSoft":[["CNPJ","http://www.portalfiscal.inf.br/nf3e CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nf3e CPF,omitempty","TCPF",false],["XContato","http://www.portalfiscal.inf.br/nf3e xContato","string",false],["Email","http://www.portalfiscal.inf.br/nf3e email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/nf3e fone","string",false]],"TEndeEmi":[["XLgr","http://www.portalfiscal.inf.br/nf3e xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nf3e nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nf3e xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nf3e xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nf3e cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nf3e xMun","string",false],["CEP","http://www.portalfiscal.inf.br/nf3e CEP","string",false],["UF","http://www.portalfiscal.inf.br/nf3e UF","TUFSemEX",false],["Fone","http://www.portalfiscal.inf.br/nf3e fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nf3e email,omitempty","TEmail",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/nf3e xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nf3e nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nf3e xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nf3e xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nf3e cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nf3e xMun","string",false],["CEP","http://www.portalfiscal.inf.br/nf3e CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/nf3e UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/nf3e cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/nf3e xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/nf3e fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nf3e email,omitempty","TEmail",false]],"TEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nf3e vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nf3e vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nf3e vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nf3e gIBS,omitempty","TIBSCBSMonoTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nf3e gCBS,omitempty","TIBSCBSMonoTotGCBS",false],["GMono","http://www.portalfiscal.inf.br/nf3e gMono,omitempty","TIBSCBSMonoTotGMono",false],["GEstornoCred","http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty","TIBSCBSMonoTotGEstornoCred",false]],"TIBSCBSMonoTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nf3e vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nf3e vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nf3e vCBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nf3e vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nf3e vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nf3e vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nf3e vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nf3e gIBSUF","TIBSCBSMonoTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nf3e gIBSMun","TIBSCBSMonoTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nf3e vIBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nf3e vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nf3e vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nf3e vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nf3e vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nf3e vIBSMun","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nf3e vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nf3e vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nf3e vIBSUF","TDec1302RTC",false]],"TIBSCBSMonoTotGMono":[["VIBSMono","http://www.portalfiscal.inf.br/nf3e vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nf3e vCBSMono","TDec1302RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nf3e vIBSMonoReten","TDec1302RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nf3e vCBSMonoReten","TDec1302RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/nf3e vIBSMonoRet","TDec1302RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/nf3e vCBSMonoRet","TDec1302RTC",false]],"TIBSCBSTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nf3e vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nf3e gIBS","TIBSCBSTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nf3e gCBS","TIBSCBSTotGCBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty","TIBSCBSTotGEstornoCred",false]],"TIBSCBSTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nf3e vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nf3e vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nf3e vCBS","TDec1302RTC",false]],"TIBSCBSTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nf3e vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nf3e vCBSEstCred","TDec1302RTC",false]],"TIBSCBSTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nf3e gIBSUF","TIBSCBSTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nf3e gIBSMun","TIBSCBSTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nf3e vIBS","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nf3e vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nf3e vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nf3e vIBSMun","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nf3e vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nf3e vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nf3e vIBSUF","TDec1302RTC",false]],"TIS":[["CSTIS","http://www.portalfiscal.inf.br/nf3e CSTIS","TCST",false],["CClassTribIS","http://www.portalfiscal.inf.br/nf3e cClassTribIS","TcClassTrib",false],["VBCIS","http://www.portalfiscal.inf.br/nf3e vBCIS,omitempty","TDec1302RTC",false],["PIS","http://www.portalfiscal.inf.br/nf3e pIS,omitempty","TDec030204RTC",false],["AdRemIS","http://www.portalfiscal.inf.br/nf3e adRemIS,omitempty","TDec030204RTC",false],["UTrib","http://www.portalfiscal.inf.br/nf3e uTrib,omitempty","string",false],["QTrib","http://www.portalfiscal.inf.br/nf3e qTrib,omitempty","TDec1104OpRTC",false],["VIS","http://www.portalfiscal.inf.br/nf3e vIS,omitempty","TDec1302RTC",false]],"TISTot":[["VIS","http://www.portalfiscal.inf.br/nf3e vIS","TDec1302RTC",false]],"TImp":[["ICMS00","http://www.portalfiscal.inf.br/nf3e ICMS00,omitempty","TImpICMS00",false],["ICMS10","http://www.portalfiscal.inf.br/nf3e ICMS10,omitempty","TImpICMS10",false],["ICMS20","http://www.portalfiscal.inf.br/nf3e ICMS20,omitempty","TImpICMS20",false],["ICMS40","http://www.portalfiscal.inf.br/nf3e ICMS40,omitempty","TImpICMS40",false],["ICMS51","http://www.portalfiscal.inf.br/nf3e ICMS51,omitempty","TImpICMS51",false],["ICMS60","http://www.portalfiscal.inf.br/nf3e ICMS60,omitempty","TImpICMS60",false],["ICMS90","http://www.portalfiscal.inf.br/nf3e ICMS90,omitempty","TImpICMS90",false],["GICMSPrevistoPagtoAntecip","http://www.portalfiscal.inf.br/nf3e gICMSPrevistoPagtoAntecip,omitempty","TImpGICMSPrevistoPagtoAntecip",false],["IndSemCST","http://www.portalfiscal.inf.br/nf3e indSemCST,omitempty","string",false],["PIS","http://www.portalfiscal.inf.br/nf3e PIS,omitempty","TImpPIS",false],["PISEfet","http://www.portalfiscal.inf.br/nf3e PISEfet,omitempty","TImpPISEfet",false],["COFINS","http://www.portalfiscal.inf.br/nf3e COFINS,omitempty","TImpCOFINS",false],["COFINSEfet","http://www.portalfiscal.inf.br/nf3e COFINSEfet,omitempty","TImpCOFINSEfet",false],["RetTrib","http://www.portalfiscal.inf.br/nf3e retTrib,omitempty","TImpRetTrib",false],["IBSCBS","http://www.portalfiscal.inf.br/nf3e IBSCBS,omitempty","TTribNF3e",false]],"TImpCOFINS":[["CST","http://www.portalfiscal.inf.br/nf3e CST","string",false],["VBC","http://www.portalfiscal.inf.br/nf3e vBC","TDec1302",false],["PCOFINS","http://www.portalfiscal.inf.br/nf3e pCOFINS","TDec0302a04",false],["VCOFINS","http://www.portalfiscal.inf.br/nf3e vCOFINS","TDec1302",false]],"TImpCOFINSEfet":[["VBCCOFINSEfet","http://www.portalfiscal.inf.br/nf3e vBCCOFINSEfet","TDec1302",false],["PCOFINSEfet","http://www.portalfiscal.inf.br/nf3e pCOFINSEfet","TDec0302a04",false],["VCOFINSEfet","http://www.portalfiscal.inf.br/nf3e vCOFINSEfet","TDec1302",false]],"TImpGICMSPrevistoPagtoAntecip":[["VICMSPrevisto","http://www.portalfiscal.inf.br/nf3e vICMSPrevisto","TDec1302",false]],"TImpICMS00":[["CST","http://www.portalfiscal.inf.br/nf3e CST","string",false],["VBC","http://www.portalfiscal.inf.br/nf3e vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nf3e pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nf3e vICMS","TDec1302",false],["PFCP","http://www.portalfiscal.inf.br/nf3e pFCP,omitempty","TDec0302a04Opc",false],["VFCP","http://www.portalfiscal.inf.br/nf3e vFCP,omitempty","TDec1302",false]],"TImpICMS10":[["CST","http://www.portalfiscal.inf.br/nf3e CST","string",false],["VBCST","http://www.portalfiscal.inf.br/nf3e vBCST","TDec1302",false],["PICMSST","http://www.portalfiscal.inf.br/nf3e pICMSST","TDec0302",false],["VICMSST","http://www.portalfiscal.inf.br/nf3e vICMSST","TDec1302",false],["PFCPST","http://www.portalfiscal.inf.br/nf3e pFCPST,omitempty","TDec0302a04Opc",false],["VFCPST","http://www.portalfiscal.inf.br/nf3e vFCPST,omitempty","TDec1302",false]],"TImpICMS20":[["CST","http://www.portalfiscal.inf.br/nf3e CST","string",false],["PRedBC","http://www.portalfiscal.inf.br/nf3e pRedBC","TDec0302Opc",false],["VBC","http://www.portalfiscal.inf.br/nf3e vBC","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nf3e pICMS","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nf3e vICMS","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nf3e cBenef,omitempty","string",false],["PFCP","http://www.portalfiscal.inf.br/nf3e pFCP,omitempty","TDec0302a04Opc",false],["VFCP","http://www.portalfiscal.inf.br/nf3e vFCP,omitempty","TDec1302",false]],"TImpICMS40":[["CST","http://www.portalfiscal.inf.br/nf3e CST","string",false],["VICMSDeson","http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nf3e cBenef,omitempty","string",false]],"TImpICMS51":[["CST","http://www.portalfiscal.inf.br/nf3e CST","string",false],["VICMSDeson","http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nf3e cBenef,omitempty","string",false]],"TImpICMS60":[["CST","http://www.portalfiscal.inf.br/nf3e CST","string",false],["VBCSTRet","http://www.portalfiscal.inf.br/nf3e vBCSTRet,omitempty","TDec1302",false],["PICMSSTRet","http://www.portalfiscal.inf.br/nf3e pICMSSTRet,omitempty","TDec0302a04Opc",false],["VICMSSubstituto","http://www.portalfiscal.inf.br/nf3e vICMSSubstituto,omitempty","TDec1302",false],["VICMSSTRet","http://www.portalfiscal.inf.br/nf3e vICMSSTRet,omitempty","TDec1302",false],["VBCFCPSTRet","http://www.portalfiscal.inf.br/nf3e vBCFCPSTRet,omitempty","TDec1302",false],["PFCPSTRet","http://www.portalfiscal.inf.br/nf3e pFCPSTRet,omitempty","TDec0302a04Opc",false],["VFCPSTRet","http://www.portalfiscal.inf.br/nf3e vFCPSTRet,omitempty","TDec1302",false],["PRedBCEfet","http://www.portalfiscal.inf.br/nf3e pRedBCEfet,omitempty","TDec0302a04Opc",false],["VBCEfet","http://www.portalfiscal.inf.br/nf3e vBCEfet,omitempty","TDec1302",false],["PICMSEfet","http://www.portalfiscal.inf.br/nf3e pICMSEfet,omitempty","TDec0302a04Opc",false],["VICMSEfet","http://www.portalfiscal.inf.br/nf3e vICMSEfet,omitempty","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nf3e cBenef,omitempty","string",false]],"TImpICMS90":[["CST","http://www.portalfiscal.inf.br/nf3e CST","string",false],["VBC","http://www.portalfiscal.inf.br/nf3e vBC,omitempty","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nf3e pICMS,omitempty","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nf3e vICMS,omitempty","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty","TDec1302",false],["CBenef","http://www.portalfiscal.inf.br/nf3e cBenef,omitempty","string",false],["PFCP","http://www.portalfiscal.inf.br/nf3e pFCP,omitempty","TDec0302a04Opc",false],["VFCP","http://www.portalfiscal.inf.br/nf3e vFCP,omitempty","TDec1302",false]],"TImpPIS":[["CST","http://www.portalfiscal.inf.br/nf3e CST","string",false],["VBC","http://www.portalfiscal.inf.br/nf3e vBC","TDec1302",false],["PPIS","http://www.portalfiscal.inf.br/nf3e pPIS","TDec0302a04",false],["VPIS","http://www.portalfiscal.inf.br/nf3e vPIS","TDec1302",false]],"TImpPISEfet":[["VBCPISEfet","http://www.portalfiscal.inf.br/nf3e vBCPISEfet","TDec1302",false],["PPISEfet","http://www.portalfiscal.inf.br/nf3e pPISEfet","TDec0302a04",false],["VPISEfet","http://www.portalfiscal.inf.br/nf3e vPISEfet","TDec1302",false]],"TImpRetTrib":[["VRetPIS","http://www.portalfiscal.inf.br/nf3e vRetPIS","TDec13021308",false],["VRetCOFINS","http://www.portalfiscal.inf.br/nf3e vRetCofins","TDec13021308",false],["VRetCSLL","http://www.portalfiscal.inf.br/nf3e vRetCSLL","TDec13021308",false],["VBCIRRF","http://www.portalfiscal.inf.br/nf3e vBCIRRF","TDec13021308",false],["VIRRF","http://www.portalfiscal.inf.br/nf3e vIRRF","TDec13021308",false]],"TMedida":[["TpGrMed","http://www.portalfiscal.inf.br/nf3e tpGrMed","TGrMed",false],["CPosTarif","http://www.portalfiscal.inf.br/nf3e cPosTarif","TPosTarifCompleto",false],["UMed","http://www.portalfiscal.inf.br/nf3e uMed","TUMed",false],["VMedAnt","http://www.portalfiscal.inf.br/nf3e vMedAnt","TDec13021304",false],["VMedAtu","http://www.portalfiscal.inf.br/nf3e vMedAtu","TDec13021304",false],["VConst","http://www.portalfiscal.inf.br/nf3e vConst","TDec13021306",false],["VMed","http://www.portalfiscal.inf.br/nf3e vMed","TDec13021304",false],["PPerdaTran","http://www.portalfiscal.inf.br/nf3e pPerdaTran,omitempty","TDec0302",false],["VMedPerdaTran","http://www.portalfiscal.inf.br/nf3e vMedPerdaTran,omitempty","TDec13021304",false],["VMedPerdaTec","http://www.portalfiscal.inf.br/nf3e vMedPerdaTec,omitempty","TDec13021304",false]],"TMonofasia":[["GMonoPadrao","http://www.portalfiscal.inf.br/nf3e gMonoPadrao,omitempty","TMonofasiaGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/nf3e gMonoReten,omitempty","TMonofasiaGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/nf3e gMonoRet,omitempty","TMonofasiaGMonoRet",false],["GMonoDif","http://www.portalfiscal.inf.br/nf3e gMonoDif,omitempty","TMonofasiaGMonoDif",false],["VTotIBSMonoItem","http://www.portalfiscal.inf.br/nf3e vTotIBSMonoItem","TDec1302RTC",false],["VTotCBSMonoItem","http://www.portalfiscal.inf.br/nf3e vTotCBSMonoItem","TDec1302RTC",false]],"TMonofasiaGMonoDif":[["PDifIBS","http://www.portalfiscal.inf.br/nf3e pDifIBS","TDec030204RTC",false],["VIBSMonoDif","http://www.portalfiscal.inf.br/nf3e vIBSMonoDif","TDec1302RTC",false],["PDifCBS","http://www.portalfiscal.inf.br/nf3e pDifCBS","TDec030204RTC",false],["VCBSMonoDif","http://www.portalfiscal.inf.br/nf3e vCBSMonoDif","TDec1302RTC",false]],"TMonofasiaGMonoPadrao":[["QBCMono","http://www.portalfiscal.inf.br/nf3e qBCMono","TDec1104RTC",false],["AdRemIBS","http://www.portalfiscal.inf.br/nf3e adRemIBS","TDec030204RTC",false],["AdRemCBS","http://www.portalfiscal.inf.br/nf3e adRemCBS","TDec030204RTC",false],["VIBSMono","http://www.portalfiscal.inf.br/nf3e vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nf3e vCBSMono","TDec1302RTC",false]],"TMonofasiaGMonoRet":[["QBCMonoRet","http://www.portalfiscal.inf.br/nf3e qBCMonoRet","TDec1104RTC",false],["AdRemIBSRet","http://www.portalfiscal.inf.br/nf3e adRemIBSRet","TDec030204RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/nf3e vIBSMonoRet","TDec1302RTC",false],["AdRemCBSRet","http://www.portalfiscal.inf.br/nf3e adRemCBSRet","TDec030204RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/nf3e vCBSMonoRet","TDec1302RTC",false]],"TMonofasiaGMonoReten":[["QBCMonoReten","http://www.portalfiscal.inf.br/nf3e qBCMonoReten","TDec1104RTC",false],["AdRemIBSReten","http://www.portalfiscal.inf.br/nf3e adRemIBSReten","TDec030204RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nf3e vIBSMonoReten","TDec1302RTC",false],["AdRemCBSReten","http://www.portalfiscal.inf.br/nf3e adRemCBSReten","TDec030204RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nf3e vCBSMonoReten","TDec1302RTC",false]],"TNF3e":[["InfNF3e","http://www.portalfiscal.inf.br/nf3e infNF3e","TNF3eInfNF3e",false],["InfNF3eSupl","http://www.portalfiscal.inf.br/nf3e infNF3eSupl","TNF3eInfNF3eSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TNF3eInfNF3e":[["Versao","versao,attr","TVerNF3e",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/nf3e ide","TNF3eInfNF3eIde",false],["Emit","http://www.portalfiscal.inf.br/nf3e emit","TNF3eInfNF3eEmit",false],["Dest","http://www.portalfiscal.inf.br/nf3e dest","TNF3eInfNF3eDest",false],["Acessante","http://www.portalfiscal.inf.br/nf3e acessante","TNF3eInfNF3eAcessante",false],["GSub","http://www.portalfiscal.inf.br/nf3e gSub,omitempty","TNF3eInfNF3eGSub",false],["GJudic","http://www.portalfiscal.inf.br/nf3e gJudic,omitempty","TNF3eInfNF3eGJudic",false],["GGrContrat","http://www.portalfiscal.inf.br/nf3e gGrContrat,omitempty","TNF3eInfNF3eGGrContrat",true],["GMed","http://www.portalfiscal.inf.br/nf3e gMed,omitempty","TNF3eInfNF3eGMed",true],["GSCEE","http://www.portalfiscal.inf.br/nf3e gSCEE,omitempty","TNF3eInfNF3eGSCEE",false],["NFdet","http://www.portalfiscal.inf.br/nf3e NFdet,omitempty","TNF3eInfNF3eNFdet",true],["Total","http://www.portalfiscal.inf.br/nf3e total","TNF3eInfNF3eTotal",false],["PgtoVinc","http://www.portalfiscal.inf.br/nf3e pgtoVinc,omitempty","TNF3eInfNF3ePgtoVinc",false],["GFat","http://www.portalfiscal.inf.br/nf3e gFat","TNF3eInfNF3eGFat",false],["GANEEL","http://www.portalfiscal.inf.br/nf3e gANEEL","TANEEL",false],["AutXML","http://www.portalfiscal.inf.br/nf3e autXML,omitempty","TNF3eInfNF3eAutXML",true],["InfAdic","http://www.portalfiscal.inf.br/nf3e infAdic,omitempty","TNF3eInfNF3eInfAdic",false],["GRespTec","http://www.portalfiscal.inf.br/nf3e gRespTec,omitempty","TRespTec",false]],"TNF3eInfNF3eAcessante":[["IDAcesso","http://www.portalfiscal.inf.br/nf3e idAcesso","string",false],["IDCodCliente","http://www.portalfiscal.inf.br/nf3e idCodCliente,omitempty","string",false],["TpAcesso","http://www.portalfiscal.inf.br/nf3e tpAcesso","TAcessante",false],["XNomeUC","http://www.portalfiscal.inf.br/nf3e xNomeUC,omitempty","string",false],["TpClasse","http://www.portalfiscal.inf.br/nf3e tpClasse,omitempty","TClasse",false],["TpSubClasse","http://www.portalfiscal.inf.br/nf3e tpSubClasse,omitempty","TSubClasse",false],["TpFase","http://www.portalfiscal.inf.br/nf3e tpFase","TFase",false],["TpGrpTensao","http://www.portalfiscal.inf.br/nf3e tpGrpTensao","TGrpTensao",false],["TpModTar","http://www.portalfiscal.inf.br/nf3e tpModTar","TModTar",false],["LatGPS","http://www.portalfiscal.inf.br/nf3e latGPS","TLatitude",false],["LongGPS","http://www.portalfiscal.inf.br/nf3e longGPS","TLongitude",false],["CodRoteiroLeitura","http://www.portalfiscal.inf.br/nf3e codRoteiroLeitura,omitempty","string",false]],"TNF3eInfNF3eAutXML":[["CNPJ","http://www.portalfiscal.inf.br/nf3e CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nf3e CPF,omitempty","TCPF",false]],"TNF3eInfNF3eDest":[["XNome","http://www.portalfiscal.inf.br/nf3e xNome","string",false],["CNPJ","http://www.portalfiscal.inf.br/nf3e CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/nf3e CPF,omitempty","TCPF",false],["IDOutros","http://www.portalfiscal.inf.br/nf3e idOutros,omitempty","string",false],["IndIEDest","http://www.portalfiscal.inf.br/nf3e indIEDest","TIndIEDest",false],["IE","http://www.portalfiscal.inf.br/nf3e IE,omitempty","TIeDest",false],["IM","http://www.portalfiscal.inf.br/nf3e IM,omitempty","string",false],["CNIS","http://www.portalfiscal.inf.br/nf3e cNIS,omitempty","string",false],["NB","http://www.portalfiscal.inf.br/nf3e NB,omitempty","string",false],["XNomeAdicional","http://www.portalfiscal.inf.br/nf3e xNomeAdicional,omitempty","string",false],["EnderDest","http://www.portalfiscal.inf.br/nf3e enderDest","TEndeEmi",false]],"TNF3eInfNF3eEmit":[["CNPJ","http://www.portalfiscal.inf.br/nf3e CNPJ","TCNPJ",false],["IE","http://www.portalfiscal.inf.br/nf3e IE","TIe",false],["XNome","http://www.portalfiscal.inf.br/nf3e xNome","string",false],["XFant","http://www.portalfiscal.inf.br/nf3e xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/nf3e enderEmit","TEndeEmi",false],["ISUFEmit","http://www.portalfiscal.inf.br/nf3e ISUFEmit,omitempty","string",false]],"TNF3eInfNF3eGFat":[["CompetFat","http://www.portalfiscal.inf.br/nf3e CompetFat","TCompet",false],["DVencFat","http://www.portalfiscal.inf.br/nf3e dVencFat","TData",false],["DApresFat","http://www.portalfiscal.inf.br/nf3e dApresFat,omitempty","TData",false],["DProxLeitura","http://www.portalfiscal.inf.br/nf3e dProxLeitura","TData",false],["NFat","http://www.portalfiscal.inf.br/nf3e nFat,omitempty","string",false],["CodBarras","http://www.portalfiscal.inf.br/nf3e codBarras","string",false],["CodDebAuto","http://www.portalfiscal.inf.br/nf3e codDebAuto,omitempty","string",false],["CodBanco","http://www.portalfiscal.inf.br/nf3e codBanco,omitempty","string",false],["CodAgencia","http://www.portalfiscal.inf.br/nf3e codAgencia,omitempty","string",false],["EnderCorresp","http://www.portalfiscal.inf.br/nf3e enderCorresp,omitempty","TEndeEmi",false],["GPIX","http://www.portalfiscal.inf.br/nf3e gPIX,omitempty","TNF3eInfNF3eGFatGPIX",false]],"TNF3eInfNF3eGFatGPIX":[["URLQRCodePIX","http://www.portalfiscal.inf.br/nf3e urlQRCodePIX","string",false]],"TNF3eInfNF3eGGrContrat":[["NContrat","nContrat,attr","string",false],["TpGrContrat","http://www.portalfiscal.inf.br/nf3e tpGrContrat","TGrContrat",false],["TpPosTar","http://www.portalfiscal.inf.br/nf3e tpPosTar","TPosTarSimples",false],["QUnidContrat","http://www.portalfiscal.inf.br/nf3e qUnidContrat","TDec13021306",false]],"TNF3eInfNF3eGJudic":[["ChNF3e","http://www.portalfiscal.inf.br/nf3e chNF3e","TChDFe",false]],"TNF3eInfNF3eGMed":[["NMed","nMed,attr","string",false],["IDMedidor","http://www.portalfiscal.inf.br/nf3e idMedidor","string",false],["DMedAnt","http://www.portalfiscal.inf.br/nf3e dMedAnt","TData",false],["DMedAtu","http://www.portalfiscal.inf.br/nf3e dMedAtu","TData",false]],"TNF3eInfNF3eGSCEE":[["TpPartComp","http://www.portalfiscal.inf.br/nf3e tpPartComp","TPartComp",false],["GConsumidor","http://www.portalfiscal.inf.br/nf3e gConsumidor,omitempty","TNF3eInfNF3eGSCEEGConsumidor",true],["GSaldoCred","http://www.portalfiscal.inf.br/nf3e gSaldoCred,omitempty","TNF3eInfNF3eGSCEEGSaldoCred",true],["GTipoSaldo","http://www.portalfiscal.inf.br/nf3e gTipoSaldo,omitempty","TNF3eInfNF3eGSCEEGTipoSaldo",true]],"TNF3eInfNF3eGSCEEGConsumidor":[["InnerXML",",innerxml","string",false]],"TNF3eInfNF3eGSCEEGSaldoCred":[["TpPosTar","http://www.portalfiscal.inf.br/nf3e tpPosTar","TPosTarSimples",false],["VSaldAnt","http://www.portalfiscal.inf.br/nf3e vSaldAnt","TDec11001104",false],["VCredExpirado","http://www.portalfiscal.inf.br/nf3e vCredExpirado","TDec11001104",false],["VSaldAtual","http://www.portalfiscal.inf.br/nf3e vSaldAtual","TDec11001104",false],["VCredExpirar","http://www.portalfiscal.inf.br/nf3e vCredExpirar,omitempty","TDec11001104",false],["CompetExpirar","http://www.portalfiscal.inf.br/nf3e CompetExpirar,omitempty","TCompet",false]],"TNF3eInfNF3eGSCEEGTipoSaldo":[["NTipoSaldo","nTipoSaldo,attr","string",false],["GSaldoCred","http://www.portalfiscal.inf.br/nf3e gSaldoCred,omitempty","TNF3eInfNF3eGSCEEGTipoSaldoGSaldoCred",true]],"TNF3eInfNF3eGSCEEGTipoSaldoGSaldoCred":[["TpPosTar","http://www.portalfiscal.inf.br/nf3e tpPosTar","TPosTarSimples",false],["VSaldAnt","http://www.portalfiscal.inf.br/nf3e vSaldAnt","TDec11001104",false],["VCredExpirado","http://www.portalfiscal.inf.br/nf3e vCredExpirado","TDec11001104",false],["VSaldAtual","http://www.portalfiscal.inf.br/nf3e vSaldAtual","TDec11001104",false],["VCredExpirar","http://www.portalfiscal.inf.br/nf3e vCredExpirar,omitempty","TDec11001104",false],["CompetExpirar","http://www.portalfiscal.inf.br/nf3e CompetExpirar,omitempty","TCompet",false]],"TNF3eInfNF3eGSub":[["ChNF3e","http://www.portalfiscal.inf.br/nf3e chNF3e,omitempty","TChDFe",false],["GNF","http://www.portalfiscal.inf.br/nf3e gNF,omitempty","TNF3eInfNF3eGSubGNF",false],["MotSub","http://www.portalfiscal.inf.br/nf3e motSub","TMotSub",false]],"TNF3eInfNF3eGSubGNF":[["CNPJ","http://www.portalfiscal.inf.br/nf3e CNPJ","TCNPJ",false],["Serie","http://www.portalfiscal.inf.br/nf3e serie","string",false],["NNF","http://www.portalfiscal.inf.br/nf3e nNF","TNF",false],["CompetEmis","http://www.portalfiscal.inf.br/nf3e CompetEmis","TCompet",false],["CompetApur","http://www.portalfiscal.inf.br/nf3e CompetApur","TCompet",false],["Hash115","http://www.portalfiscal.inf.br/nf3e hash115,omitempty","string",false]],"TNF3eInfNF3eIde":[["CUF","http://www.portalfiscal.inf.br/nf3e cUF","TCodUFIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/nf3e tpAmb","TAmb",false],["Mod","http://www.portalfiscal.inf.br/nf3e mod","TModNF3e",false],["Serie","http://www.portalfiscal.inf.br/nf3e serie","TSerie",false],["NNF","http://www.portalfiscal.inf.br/nf3e nNF","TNF",false],["CNF","http://www.portalfiscal.inf.br/nf3e cNF","string",false],["CDV","http://www.portalfiscal.inf.br/nf3e cDV","string",false],["DhEmi","http://www.portalfiscal.inf.br/nf3e dhEmi","TDateTimeUTC",false],["TpEmis","http://www.portalfiscal.inf.br/nf3e tpEmis","TtpEmis",false],["NSiteAutoriz","http://www.portalfiscal.inf.br/nf3e nSiteAutoriz","string",false],["CMunFG","http://www.portalfiscal.inf.br/nf3e cMunFG","TCodMunIBGE",false],["FinNF3e","http://www.portalfiscal.inf.br/nf3e finNF3e","TFinNF3e",false],["VerProc","http://www.portalfiscal.inf.br/nf3e verProc","string",false],["DhCont","http://www.portalfiscal.inf.br/nf3e dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/nf3e xJust,omitempty","string",false],["GCompraGov","http://www.portalfiscal.inf.br/nf3e gCompraGov,omitempty","TCompraGovReduzido",false],["TpPagAnt","http://www.portalfiscal.inf.br/nf3e tpPagAnt,omitempty","TPagAnt",false]],"TNF3eInfNF3eInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/nf3e infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/nf3e infCpl,omitempty","string",true]],"TNF3eInfNF3eNFdet":[["ChNF3eAnt","chNF3eAnt,attr,omitempty","TChDFe",false],["Mod6HashAnt","mod6HashAnt,attr,omitempty","Base64Binary",false],["Det","http://www.portalfiscal.inf.br/nf3e det,omitempty","TNF3eInfNF3eNFdetDet",true]],"TNF3eInfNF3eNFdetDet":[["NItem","nItem,attr","string",false],["GAjusteNF3eAnt","http://www.portalfiscal.inf.br/nf3e gAjusteNF3eAnt,omitempty","TNF3eInfNF3eNFdetDetGAjusteNF3eAnt",false],["DetItemAnt","http://www.portalfiscal.inf.br/nf3e detItemAnt,omitempty","TNF3eInfNF3eNFdetDetDetItemAnt",false],["DetItem","http://www.portalfiscal.inf.br/nf3e detItem,omitempty","TNF3eInfNF3eNFdetDetDetItem",false]],"TNF3eInfNF3eNFdetDetDetItem":[["NItemAnt","nItemAnt,attr,omitempty","string",false],["GTarif","http://www.portalfiscal.inf.br/nf3e gTarif,omitempty","TNF3eInfNF3eNFdetDetDetItemGTarif",true],["GAdBand","http://www.portalfiscal.inf.br/nf3e gAdBand,omitempty","TNF3eInfNF3eNFdetDetDetItemGAdBand",true],["Prod","http://www.portalfiscal.inf.br/nf3e prod","TNF3eInfNF3eNFdetDetDetItemProd",false],["Imposto","http://www.portalfiscal.inf.br/nf3e imposto","TImp",false],["GProcRef","http://www.portalfiscal.inf.br/nf3e gProcRef,omitempty","TNF3eInfNF3eNFdetDetDetItemGProcRef",false],["GContab","http://www.portalfiscal.inf.br/nf3e gContab,omitempty","TNF3eInfNF3eNFdetDetDetItemGContab",true],["InfAdProd","http://www.portalfiscal.inf.br/nf3e infAdProd,omitempty","string",false]],"TNF3eInfNF3eNFdetDetDetItemAnt":[["NItemAnt","nItemAnt,attr","string",false],["VItem","http://www.portalfiscal.inf.br/nf3e vItem","TDec13021310",false],["QFaturada","http://www.portalfiscal.inf.br/nf3e qFaturada","TDec11001104",false],["VProd","http://www.portalfiscal.inf.br/nf3e vProd","TDec13021310",false],["CClass","http://www.portalfiscal.inf.br/nf3e cClass","string",false],["VBC","http://www.portalfiscal.inf.br/nf3e vBC,omitempty","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nf3e pICMS,omitempty","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nf3e vICMS,omitempty","TDec1302",false],["VFCP","http://www.portalfiscal.inf.br/nf3e vFCP,omitempty","TDec1302",false],["VBCST","http://www.portalfiscal.inf.br/nf3e vBCST,omitempty","TDec1302",false],["VICMSST","http://www.portalfiscal.inf.br/nf3e vICMSST,omitempty","TDec1302",false],["VFCPST","http://www.portalfiscal.inf.br/nf3e vFCPST,omitempty","TDec1302",false],["VPIS","http://www.portalfiscal.inf.br/nf3e vPIS,omitempty","TDec1302",false],["VPISEfet","http://www.portalfiscal.inf.br/nf3e vPISEfet,omitempty","TDec1302",false],["VCOFINS","http://www.portalfiscal.inf.br/nf3e vCOFINS,omitempty","TDec1302",false],["VCOFINSEfet","http://www.portalfiscal.inf.br/nf3e vCOFINSEfet,omitempty","TDec1302",false],["RetTrib","http://www.portalfiscal.inf.br/nf3e retTrib,omitempty","TNF3eInfNF3eNFdetDetDetItemAntRetTrib",false],["IndDevolucao","http://www.portalfiscal.inf.br/nf3e indDevolucao,omitempty","string",false]],"TNF3eInfNF3eNFdetDetDetItemAntRetTrib":[["VRetPIS","http://www.portalfiscal.inf.br/nf3e vRetPIS","TDec13021308",false],["VRetCOFINS","http://www.portalfiscal.inf.br/nf3e vRetCofins","TDec13021308",false],["VRetCSLL","http://www.portalfiscal.inf.br/nf3e vRetCSLL","TDec13021308",false],["VBCIRRF","http://www.portalfiscal.inf.br/nf3e vBCIRRF","TDec13021308",false],["VIRRF","http://www.portalfiscal.inf.br/nf3e vIRRF","TDec13021308",false]],"TNF3eInfNF3eNFdetDetDetItemGAdBand":[["DIniAdBand","http://www.portalfiscal.inf.br/nf3e dIniAdBand","TData",false],["DFimAdBand","http://www.portalfiscal.inf.br/nf3e dFimAdBand","TData",false],["TpBand","http://www.portalfiscal.inf.br/nf3e tpBand","TBand",false],["VAdBand","http://www.portalfiscal.inf.br/nf3e vAdBand","TDec13021310",false],["VAdBandAplic","http://www.portalfiscal.inf.br/nf3e vAdBandAplic,omitempty","TDec13021310",false],["MotDifBand","http://www.portalfiscal.inf.br/nf3e motDifBand,omitempty","string",false]],"TNF3eInfNF3eNFdetDetDetItemGContab":[["CContab","http://www.portalfiscal.inf.br/nf3e cContab","string",false],["XContab","http://www.portalfiscal.inf.br/nf3e xContab","string",false],["VContab","http://www.portalfiscal.inf.br/nf3e vContab","TDec1302",false],["TpLanc","http://www.portalfiscal.inf.br/nf3e tpLanc","string",false]],"TNF3eInfNF3eNFdetDetDetItemGProcRef":[["VItem","http://www.portalfiscal.inf.br/nf3e vItem","TDec13021310",false],["QFaturada","http://www.portalfiscal.inf.br/nf3e qFaturada","TDec11001104",false],["VProd","http://www.portalfiscal.inf.br/nf3e vProd","TDec13021310",false],["IndDevolucao","http://www.portalfiscal.inf.br/nf3e indDevolucao,omitempty","string",false],["VBC","http://www.portalfiscal.inf.br/nf3e vBC,omitempty","TDec1302",false],["PICMS","http://www.portalfiscal.inf.br/nf3e pICMS,omitempty","TDec0302",false],["VICMS","http://www.portalfiscal.inf.br/nf3e vICMS,omitempty","TDec1302",false],["PFCP","http://www.portalfiscal.inf.br/nf3e pFCP,omitempty","TDec0302a04Opc",false],["VFCP","http://www.portalfiscal.inf.br/nf3e vFCP,omitempty","TDec1302",false],["VBCST","http://www.portalfiscal.inf.br/nf3e vBCST,omitempty","TDec1302",false],["PICMSST","http://www.portalfiscal.inf.br/nf3e pICMSST,omitempty","TDec0302",false],["VICMSST","http://www.portalfiscal.inf.br/nf3e vICMSST,omitempty","TDec1302",false],["PFCPST","http://www.portalfiscal.inf.br/nf3e pFCPST,omitempty","TDec0302a04Opc",false],["VFCPST","http://www.portalfiscal.inf.br/nf3e vFCPST,omitempty","TDec1302",false],["VPIS","http://www.portalfiscal.inf.br/nf3e vPIS,omitempty","TDec1302",false],["VPISEfet","http://www.portalfiscal.inf.br/nf3e vPISEfet,omitempty","TDec1302",false],["VCOFINS","http://www.portalfiscal.inf.br/nf3e vCOFINS,omitempty","TDec1302",false],["VCOFINSEfet","http://www.portalfiscal.inf.br/nf3e vCOFINSEfet,omitempty","TDec1302",false],["GIBSCBS","http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty","TNF3eInfNF3eNFdetDetDetItemGProcRefGIBSCBS",false],["GProc","http://www.portalfiscal.inf.br/nf3e gProc,omitempty","TNF3eInfNF3eNFdetDetDetItemGProcRefGProc",true]],"TNF3eInfNF3eNFdetDetDetItemGProcRefGIBSCBS":[["VBC","http://www.portalfiscal.inf.br/nf3e vBC","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nf3e vIBSUF","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nf3e vIBSMun","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nf3e vCBS","TDec1302RTC",false]],"TNF3eInfNF3eNFdetDetDetItemGProcRefGProc":[["TpProc","http://www.portalfiscal.inf.br/nf3e tpProc","TProcesso",false],["NProcesso","http://www.portalfiscal.inf.br/nf3e nProcesso","string",false]],"TNF3eInfNF3eNFdetDetDetItemGTarif":[["DIniTarif","http://www.portalfiscal.inf.br/nf3e dIniTarif","TData",false],["DFimTarif","http://www.portalfiscal.inf.br/nf3e dFimTarif","TData",false],["TpAto","http://www.portalfiscal.inf.br/nf3e tpAto","TAtoANEEL",false],["NAto","http://www.portalfiscal.inf.br/nf3e nAto","string",false],["AnoAto","http://www.portalfiscal.inf.br/nf3e anoAto","string",false],["TpTarif","http://www.portalfiscal.inf.br/nf3e tpTarif","TTarifa",false],["CPosTarif","http://www.portalfiscal.inf.br/nf3e cPosTarif","TPosTarifCompleto",false],["UMed","http://www.portalfiscal.inf.br/nf3e uMed","string",false],["VTarifHom","http://www.portalfiscal.inf.br/nf3e vTarifHom","string",false],["VTarifAplic","http://www.portalfiscal.inf.br/nf3e vTarifAplic,omitempty","string",false],["MotDifTarif","http://www.portalfiscal.inf.br/nf3e motDifTarif,omitempty","string",false]],"TNF3eInfNF3eNFdetDetDetItemProd":[["IndOrigemQtd","http://www.portalfiscal.inf.br/nf3e indOrigemQtd","TOrigemQtd",false],["GMedicao","http://www.portalfiscal.inf.br/nf3e gMedicao,omitempty","TNF3eInfNF3eNFdetDetDetItemProdGMedicao",false],["CProd","http://www.portalfiscal.inf.br/nf3e cProd","string",false],["XProd","http://www.portalfiscal.inf.br/nf3e xProd","string",false],["CClass","http://www.portalfiscal.inf.br/nf3e cClass","string",false],["CFOP","http://www.portalfiscal.inf.br/nf3e CFOP,omitempty","TCFOP",false],["UMed","http://www.portalfiscal.inf.br/nf3e uMed","TUMedItem",false],["QFaturada","http://www.portalfiscal.inf.br/nf3e qFaturada","TDec11001104",false],["VItem","http://www.portalfiscal.inf.br/nf3e vItem","TDec13021310",false],["VProd","http://www.portalfiscal.inf.br/nf3e vProd","TDec13021310",false],["VItemLiq","http://www.portalfiscal.inf.br/nf3e vItemLiq,omitempty","TDec13021310",false],["VProdLiq","http://www.portalfiscal.inf.br/nf3e vProdLiq,omitempty","TDec13021310",false],["IndDevolucao","http://www.portalfiscal.inf.br/nf3e indDevolucao,omitempty","string",false],["IndPrecoACL","http://www.portalfiscal.inf.br/nf3e indPrecoACL,omitempty","string",false],["GPagAntecipado","http://www.portalfiscal.inf.br/nf3e gPagAntecipado,omitempty","TNF3eInfNF3eNFdetDetDetItemProdGPagAntecipado",false]],"TNF3eInfNF3eNFdetDetDetItemProdGMedicao":[["NMed","http://www.portalfiscal.inf.br/nf3e nMed","string",false],["NContrat","http://www.portalfiscal.inf.br/nf3e nContrat,omitempty","string",false],["GMedida","http://www.portalfiscal.inf.br/nf3e gMedida,omitempty","TMedida",false],["TpMotNaoLeitura","http://www.portalfiscal.inf.br/nf3e tpMotNaoLeitura,omitempty","TMotNaoLeitura",false]],"TNF3eInfNF3eNFdetDetDetItemProdGPagAntecipado":[["ChDFePagAnt","http://www.portalfiscal.inf.br/nf3e chDFePagAnt","TChDFe",false],["NItemPagAnt","http://www.portalfiscal.inf.br/nf3e nItemPagAnt,omitempty","string",false]],"TNF3eInfNF3eNFdetDetGAjusteNF3eAnt":[["TpAjuste","http://www.portalfiscal.inf.br/nf3e tpAjuste","TAjusteNF3eAnt",false],["MotAjuste","http://www.portalfiscal.inf.br/nf3e motAjuste","TMotAjuste",false]],"TNF3eInfNF3ePgtoVinc":[["Pgto","http://www.portalfiscal.inf.br/nf3e pgto,omitempty","TPagamentoRTC",true]],"TNF3eInfNF3eSupl":[["QRCodNF3e","http://www.portalfiscal.inf.br/nf3e qrCodNF3e","string",false]],"TNF3eInfNF3eTotal":[["VProd","http://www.portalfiscal.inf.br/nf3e vProd","TDec1302",false],["VProdLiq","http://www.portalfiscal.inf.br/nf3e vProdLiq,omitempty","TDec1302",false],["ICMSTot","http://www.portalfiscal.inf.br/nf3e ICMSTot","TNF3eInfNF3eTotalICMSTot",false],["VRetTribTot","http://www.portalfiscal.inf.br/nf3e vRetTribTot","TNF3eInfNF3eTotalVRetTribTot",false],["VCOFINS","http://www.portalfiscal.inf.br/nf3e vCOFINS","TDec1302",false],["VCOFINSEfet","http://www.portalfiscal.inf.br/nf3e vCOFINSEfet","TDec1302",false],["VPIS","http://www.portalfiscal.inf.br/nf3e vPIS","TDec1302",false],["VPISEfet","http://www.portalfiscal.inf.br/nf3e vPISEfet","TDec1302",false],["VNF","http://www.portalfiscal.inf.br/nf3e vNF","TDec1302",false],["IBSCBSTot","http://www.portalfiscal.inf.br/nf3e IBSCBSTot,omitempty","TIBSCBSTot",false],["VTotDFe","http://www.portalfiscal.inf.br/nf3e vTotDFe,omitempty","TDec1302",false]],"TNF3eInfNF3eTotalICMSTot":[["VBC","http://www.portalfiscal.inf.br/nf3e vBC","TDec1302",false],["VICMS","http://www.portalfiscal.inf.br/nf3e vICMS","TDec1302",false],["VICMSDeson","http://www.portalfiscal.inf.br/nf3e vICMSDeson","TDec1302",false],["VFCP","http://www.portalfiscal.inf.br/nf3e vFCP","TDec1302",false],["VBCST","http://www.portalfiscal.inf.br/nf3e vBCST","TDec1302",false],["VST","http://www.portalfiscal.inf.br/nf3e vST","TDec1302",false],["VFCPST","http://www.portalfiscal.inf.br/nf3e vFCPST","TDec1302",false]],"TNF3eInfNF3eTotalVRetTribTot":[["VRetPIS","http://www.portalfiscal.inf.br/nf3e vRetPIS","TDec1302",false],["VRetCOFINS","http://www.portalfiscal.inf.br/nf3e vRetCofins","TDec1302",false],["VRetCSLL","http://www.portalfiscal.inf.br/nf3e vRetCSLL","TDec1302",false],["VIRRF","http://www.portalfiscal.inf.br/nf3e vIRRF","TDec1302",false]],"TPagRef":[["RefDFe","http://www.portalfiscal.inf.br/nf3e refDFe,omitempty","TChDFeRTC",true]],"TPagamentoRTC":[["NPag","nPag,attr","string",false],["IDTransacao","idTransacao,attr","string",false],["TpMeioPgto","http://www.portalfiscal.inf.br/nf3e tpMeioPgto","string",false],["CNPJReceb","http://www.portalfiscal.inf.br/nf3e CNPJReceb","TCNPJRTC",false],["CNPJBasePSP","http://www.portalfiscal.inf.br/nf3e CNPJBasePSP","TCNPJBaseRTC",false]],"TProtNF3e":[["Versao","versao,attr","TVerNF3e",false],["InfProt","http://www.portalfiscal.inf.br/nf3e infProt","TProtNF3eInfProt",false],["InfFisco","http://www.portalfiscal.inf.br/nf3e infFisco,omitempty","TProtNF3eInfFisco",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtNF3eInfFisco":[["CMsg","http://www.portalfiscal.inf.br/nf3e cMsg","string",false],["XMsg","http://www.portalfiscal.inf.br/nf3e xMsg","TMotivo",false]],"TProtNF3eInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/nf3e tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nf3e verAplic","TVerAplic",false],["ChNF3e","http://www.portalfiscal.inf.br/nf3e chNF3e","TChDFe",false],["DhRecbto","http://www.portalfiscal.inf.br/nf3e dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/nf3e nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/nf3e digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/nf3e cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/nf3e xMotivo","TMotivo",false]],"TRed":[["PRedAliq","http://www.portalfiscal.inf.br/nf3e pRedAliq","TDec030204RTC",false],["PAliqEfet","http://www.portalfiscal.inf.br/nf3e pAliqEfet","TDec030204RTC",false]],"TRespTec":[["CNPJ","http://www.portalfiscal.inf.br/nf3e CNPJ","TCNPJ",false],["XContato","http://www.portalfiscal.inf.br/nf3e xContato","string",false],["Email","http://www.portalfiscal.inf.br/nf3e email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/nf3e fone","string",false],["IDCSRT","http://www.portalfiscal.inf.br/nf3e idCSRT,omitempty","string",false],["HashCSRT","http://www.portalfiscal.inf.br/nf3e hashCSRT,omitempty","string",false]],"TRetEnviNF3e":[["Versao","versao,attr","TVerNF3e",false],["TpAmb","http://www.portalfiscal.inf.br/nf3e tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/nf3e cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/nf3e verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/nf3e cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/nf3e xMotivo","TMotivo",false],["InfRec","http://www.portalfiscal.inf.br/nf3e infRec,omitempty","TRetEnviNF3eInfRec",false]],"TRetEnviNF3eInfRec":[["NRec","http://www.portalfiscal.inf.br/nf3e nRec","TRec",false],["DhRecbto","http://www.portalfiscal.inf.br/nf3e dhRecbto","TDateTimeUTC",false],["TMed","http://www.portalfiscal.inf.br/nf3e tMed","string",false]],"TRetNF3e":[["Versao","versao,attr","TVerNF3e",false],["TpAmb","http://www.portalfiscal.inf.br/nf3e tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/nf3e cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/nf3e verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/nf3e cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/nf3e xMotivo","TMotivo",false],["ProtNF3e","http://www.portalfiscal.inf.br/nf3e protNF3e,omitempty","TProtNF3e",false]],"TTotalSN":[["VRBSNTot","http://www.portalfiscal.inf.br/nf3e vRBSNTot","TDec1302RTC",false],["VIBSSNTot","http://www.portalfiscal.inf.br/nf3e vIBSSNTot,omitempty","TDec1302RTC",false],["VIBSSNtotPendSusp","http://www.portalfiscal.inf.br/nf3e vIBSSNtotPendSusp,omitempty","TDec1302RTC",false],["VCBSSNTot","http://www.portalfiscal.inf.br/nf3e vCBSSNTot,omitempty","TDec1302RTC",false],["VCBSSNtotPendSusp","http://www.portalfiscal.inf.br/nf3e vCBSSNtotPendSusp,omitempty","TDec1302RTC",false]],"TTransfCred":[["VIBS","http://www.portalfiscal.inf.br/nf3e vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nf3e vCBS","TDec1302RTC",false]],"TTribBPe":[["CST","http://www.portalfiscal.inf.br/nf3e CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nf3e cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty","TEstornoCred",false]],"TTribCTe":[["CST","http://www.portalfiscal.inf.br/nf3e CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nf3e cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty","TEstornoCred",false]],"TTribCompraGov":[["PAliqIBSUF","http://www.portalfiscal.inf.br/nf3e pAliqIBSUF","TDec030204RTC",false],["VTribIBSUF","http://www.portalfiscal.inf.br/nf3e vTribIBSUF","TDec1302RTC",false],["PAliqIBSMun","http://www.portalfiscal.inf.br/nf3e pAliqIBSMun","TDec030204RTC",false],["VTribIBSMun","http://www.portalfiscal.inf.br/nf3e vTribIBSMun","TDec1302RTC",false],["PAliqCBS","http://www.portalfiscal.inf.br/nf3e pAliqCBS","TDec030204RTC",false],["VTribCBS","http://www.portalfiscal.inf.br/nf3e vTribCBS","TDec1302RTC",false]],"TTribItemSN":[["NItem","nItem,attr","string",false],["VRBSNItem","http://www.portalfiscal.inf.br/nf3e vRBSNItem","TDec1302RTC",false],["TpRBSN","http://www.portalfiscal.inf.br/nf3e tpRBSN","TRBSN",false],["PIBSSN","http://www.portalfiscal.inf.br/nf3e pIBSSN,omitempty","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/nf3e vIBSSN,omitempty","TDec1302RTC",false],["PCBSSN","http://www.portalfiscal.inf.br/nf3e pCBSSN,omitempty","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/nf3e vCBSSN,omitempty","TDec1302RTC",false],["VIBSPendSusp","http://www.portalfiscal.inf.br/nf3e vIBSPendSusp,omitempty","TDec1302RTC",false],["VCBSPendSusp","http://www.portalfiscal.inf.br/nf3e vCBSPendSusp,omitempty","TDec1302RTC",false]],"TTribNF3e":[["CST","http://www.portalfiscal.inf.br/nf3e CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nf3e cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFAg":[["CST","http://www.portalfiscal.inf.br/nf3e CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nf3e cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFCe":[["CST","http://www.portalfiscal.inf.br/nf3e CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nf3e cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/nf3e gIBSCBSMono,omitempty","TMonofasia",false]],"TTribNFCom":[["CST","http://www.portalfiscal.inf.br/nf3e CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nf3e cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFGas":[["CST","http://www.portalfiscal.inf.br/nf3e CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nf3e cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFe":[["CST","http://www.portalfiscal.inf.br/nf3e CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nf3e cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/nf3e gIBSCBSMono,omitempty","TMonofasia",false],["GTransfCred","http://www.portalfiscal.inf.br/nf3e gTransfCred,omitempty","TTransfCred",false],["GAjusteCompet","http://www.portalfiscal.inf.br/nf3e gAjusteCompet,omitempty","TAjusteCompet",false],["GEstornoCred","http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty","TEstornoCred",false],["GCredPresOper","http://www.portalfiscal.inf.br/nf3e gCredPresOper,omitempty","TCredPresOper",false],["GCredPresIBSZFM","http://www.portalfiscal.inf.br/nf3e gCredPresIBSZFM,omitempty","TCredPresIBSZFM",false]],"TTribRegular":[["CSTReg","http://www.portalfiscal.inf.br/nf3e CSTReg","TCST",false],["CClassTribReg","http://www.portalfiscal.inf.br/nf3e cClassTribReg","TcClassTrib",false],["PAliqEfetRegIBSUF","http://www.portalfiscal.inf.br/nf3e pAliqEfetRegIBSUF","TDec030204RTC",false],["VTribRegIBSUF","http://www.portalfiscal.inf.br/nf3e vTribRegIBSUF","TDec1302RTC",false],["PAliqEfetRegIBSMun","http://www.portalfiscal.inf.br/nf3e pAliqEfetRegIBSMun","TDec030204RTC",false],["VTribRegIBSMun","http://www.portalfiscal.inf.br/nf3e vTribRegIBSMun","TDec1302RTC",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nf3e pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nf3e vTribRegCBS","TDec1302RTC",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
