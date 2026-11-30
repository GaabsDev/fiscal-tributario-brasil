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
export type TCategAG = string;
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
export type TFatNFAg = string;
export type TFinNFAg = string;
export type TGrContrat = string;
export type TGrMed = string;
export type TGrMedAG = string;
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
export type TIndDoacao = string;
export type TIndIEDest = string;
export type TJust = string;
export type TLatitude = string;
export type TLigacao = string;
export type TLongitude = string;
export type TMed = string;
export interface TMedidaAG {
    TpGrMed: string;
    NUnidConsumo?: string;
    VUnidConsumo?: TDec13021304;
    UMed: TUMedItemAG;
    VMedAnt: TDec13021304;
    VMedAtu: TDec13021304;
    VConst?: TDec13021306;
    VMed: TDec13021304;
}
export type TModNFAg = string;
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
export type TMotSubAG = string;
export type TMotivo = string;
export type TNF = string;
export interface TNFAgInfNFAgIde {
    CUF: TCodUFIBGE;
    TpAmb: TAmb;
    Mod: TModNFAg;
    Serie: TSerie;
    NNF: TNF;
    CNF: string;
    CDV: string;
    DhEmi: TDateTimeUTC;
    TpEmis: TtpEmis;
    NSiteAutoriz: string;
    CMunFG: TCodMunIBGE;
    FinNFAg: TFinNFAg;
    TpFat: TFatNFAg;
    VerProc: string;
    DhCont?: TDateTimeUTC;
    XJust?: string;
    GCompraGov?: TCompraGovReduzido;
    TpPagAnt?: TPagAnt;
}
export interface TNFAgInfNFAgEmit {
    CNPJ: TCNPJ;
    IE?: TIe;
    XNome: string;
    XFant?: string;
    EnderEmit: TEndeEmi;
    ISUFEmit?: string;
}
export interface TNFAgInfNFAgDest {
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
export interface TNFAgInfNFAgLigacao {
    IDLigacao: string;
    IDCodCliente?: string;
    TpLigacao: TLigacao;
    LatGPS: TLatitude;
    LongGPS: TLongitude;
    CodRoteiroLeitura?: string;
}
export interface TNFAgInfNFAgGSub {
    ChNFAg: TChDFe;
    MotSub: TMotSubAG;
}
export interface TNFAgInfNFAgGMed {
    NMed: string;
    IDMedidor: string;
    DMedAnt: TData;
    DMedAtu: TData;
}
export interface TNFAgInfNFAgGFatConjunto {
    ChNFAgFat: TChDFe;
}
export interface TNFAgInfNFAgDetGTarif {
    DIniTarif: TData;
    DFimTarif?: TData;
    NAto: string;
    AnoAto: string;
    TpFaixaCons?: TFaixa;
}
export interface TNFAgInfNFAgDetProdGMedicao {
    NMed: string;
    GMedida?: TMedidaAG;
    TpMotNaoLeitura?: TMotNaoLeitura;
}
export interface TNFAgInfNFAgDetProdGPagAntecipado {
    ChDFePagAnt: TChDFe;
    NItemPagAnt?: string;
}
export interface TNFAgInfNFAgDetProd {
    IndOrigemQtd: TOrigemQtdAG;
    GMedicao?: TNFAgInfNFAgDetProdGMedicao;
    CProd: string;
    XProd: string;
    CClass: string;
    TpCategoria?: TCategAG;
    XCategoria?: string;
    QEconomias?: string;
    UMed: string;
    QFaturada: TDec11001104;
    VItem: TDec13021310;
    FatorPoluicao?: TDec11001104;
    VProd: TDec13021310;
    VItemLiq?: TDec13021310;
    VProdLiq?: TDec13021310;
    IndDevolucao?: string;
    GPagAntecipado?: TNFAgInfNFAgDetProdGPagAntecipado;
}
export interface TNFAgInfNFAgDetImpostoPIS {
    CST: string;
    VBC: TDec1302;
    PPIS: TDec0302a04;
    VPIS: TDec1302;
}
export interface TNFAgInfNFAgDetImpostoCOFINS {
    CST: string;
    VBC: TDec1302;
    PCOFINS: TDec0302a04;
    VCOFINS: TDec1302;
}
export interface TNFAgInfNFAgDetImpostoRetTrib {
    VRetPIS: TDec13021308;
    VRetCOFINS: TDec13021308;
    VRetCSLL: TDec13021308;
    VIRRF: TDec13021308;
}
export interface TNFAgInfNFAgDetImpostoTFS {
    VBCTFS: TDec1302;
    PTFS: TDec0302a04;
    VTFS: TDec1302;
}
export interface TNFAgInfNFAgDetImpostoTFU {
    VBCTFU: TDec1302;
    PTFU: TDec0302a04;
    VTFU: TDec1302;
}
export interface TNFAgInfNFAgDetImposto {
    IBSCBS: TTribNFAg;
    PIS?: TNFAgInfNFAgDetImpostoPIS;
    COFINS?: TNFAgInfNFAgDetImpostoCOFINS;
    RetTrib?: TNFAgInfNFAgDetImpostoRetTrib;
    TFS?: TNFAgInfNFAgDetImpostoTFS;
    TFU?: TNFAgInfNFAgDetImpostoTFU;
}
export interface TNFAgInfNFAgDetGProcRefGIBSCBS {
    VBC: TDec1302RTC;
    VIBSUF: TDec1302RTC;
    VIBSMun: TDec1302RTC;
    VCBS: TDec1302RTC;
}
export interface TNFAgInfNFAgDetGProcRefGProc {
    TpProc: TProcessoAG;
    NProcesso: string;
}
export interface TNFAgInfNFAgDetGProcRef {
    VItem: TDec13021310;
    QFaturada: TDec11001104;
    VProd: TDec13021310;
    IndDevolucao?: string;
    GIBSCBS?: TNFAgInfNFAgDetGProcRefGIBSCBS;
    GProc: ReadonlyArray<TNFAgInfNFAgDetGProcRefGProc>;
}
export interface TNFAgInfNFAgDetGAgregadora {
    CClass: string;
    VTotDFe: TDec1302;
}
export interface TNFAgInfNFAgDet {
    NItem: string;
    ChNFAgAnt?: TChDFe;
    NItemAnt?: string;
    GTarif: ReadonlyArray<TNFAgInfNFAgDetGTarif>;
    Prod?: TNFAgInfNFAgDetProd;
    Imposto?: TNFAgInfNFAgDetImposto;
    GProcRef?: TNFAgInfNFAgDetGProcRef;
    InfAdProd?: string;
    GAgregadora?: TNFAgInfNFAgDetGAgregadora;
}
export interface TNFAgInfNFAgTotalVRetTribTot {
    VRetPIS: TDec1302;
    VRetCOFINS: TDec1302;
    VRetCSLL: TDec1302;
    VIRRF: TDec1302;
}
export interface TNFAgInfNFAgTotal {
    VProd: TDec1302;
    VProdLiq?: TDec1302;
    VRetTribTot: TNFAgInfNFAgTotalVRetTribTot;
    VCOFINS: TDec1302;
    VPIS: TDec1302;
    VTFS: TDec1302;
    VTFU: TDec1302;
    VNF: TDec1302;
    IBSCBSTot: TIBSCBSTot;
    VTotDFe: TDec1302;
}
export interface TNFAgInfNFAgPgtoVinc {
    Pgto: ReadonlyArray<TPagamentoRTC>;
}
export interface TNFAgInfNFAgGFatGPIX {
    URLQRCodePIX: string;
}
export interface TNFAgInfNFAgGFat {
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
    GPIX?: TNFAgInfNFAgGFatGPIX;
}
export interface TNFAgInfNFAgGAgenciaGHistConsGCons {
    CompetFat: TCompet;
    UMed: TUMedAG;
    QtdDias: string;
    MedDiaria?: TDec13021304;
    Consumo?: TDec1302;
    VolFat: TDec1302;
}
export interface TNFAgInfNFAgGAgenciaGHistCons {
    XHistorico: string;
    GCons: ReadonlyArray<TNFAgInfNFAgGAgenciaGHistConsGCons>;
    MedMensal: TDec13021304;
}
export interface TNFAgInfNFAgGAgencia {
    Econ?: string;
    EconAcumulada?: string;
    SPrestador?: string;
    DEmissSelo?: TData;
    SRegulador?: string;
    NAgenciaAtend: string;
    EnderAgenciaAtend: string;
    GHistCons: ReadonlyArray<TNFAgInfNFAgGAgenciaGHistCons>;
}
export interface TNFAgInfNFAgGQualiAguaGAnalise {
    XItemAnalisado: string;
    NAmostraMinima?: string;
    NAmostraAnalisada?: string;
    NAmostraFPadrao?: string;
    NAmostraDPadrao?: string;
    NMediaMensal?: string;
    XValorReferencia?: string;
}
export interface TNFAgInfNFAgGQualiAgua {
    CompetAnalise: TCompet;
    GAnalise: ReadonlyArray<TNFAgInfNFAgGQualiAguaGAnalise>;
    Conclusao?: string;
    CProcesso?: string;
    SistemaAbast?: string;
}
export interface TNFAgInfNFAgAutXML {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
}
export interface TNFAgInfNFAgInfAdic {
    InfAdFisco?: string;
    InfCpl: ReadonlyArray<string>;
}
export interface TNFAgInfNFAgInfPAA {
    CNPJPAA: TCNPJ;
}
export interface TNFAgInfNFAg {
    Versao: TVerNFAg;
    ID: string;
    Ide: TNFAgInfNFAgIde;
    Emit: TNFAgInfNFAgEmit;
    Dest: TNFAgInfNFAgDest;
    Ligacao?: TNFAgInfNFAgLigacao;
    GSub?: TNFAgInfNFAgGSub;
    GMed: ReadonlyArray<TNFAgInfNFAgGMed>;
    GFatConjunto?: TNFAgInfNFAgGFatConjunto;
    Det: ReadonlyArray<TNFAgInfNFAgDet>;
    Total: TNFAgInfNFAgTotal;
    PgtoVinc?: TNFAgInfNFAgPgtoVinc;
    GFat?: TNFAgInfNFAgGFat;
    GAgencia?: TNFAgInfNFAgGAgencia;
    GQualiAgua?: TNFAgInfNFAgGQualiAgua;
    AutXML: ReadonlyArray<TNFAgInfNFAgAutXML>;
    InfAdic?: TNFAgInfNFAgInfAdic;
    InfPAA?: TNFAgInfNFAgInfPAA;
    GRespTec?: TRespTec;
}
export interface TNFAgInfNFAgSupl {
    QRCodNFAg: string;
}
export interface TNFAg {
    InfNFAg: TNFAgInfNFAg;
    InfNFAgSupl: TNFAgInfNFAgSupl;
    Signature: SignatureType;
}
export type TNSU = string;
export type TOperCompraGov = string;
export type TOrigemQtdAG = string;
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
export type TProcessoAG = string;
export type TProt = string;
export interface TProtNFAgInfProt {
    ID?: ID;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    ChNFAg: TChDFe;
    DhRecbto: TDateTimeUTC;
    NProt?: TProt;
    DigVal?: DigestValueType;
    CStat: string;
    XMotivo: TMotivo;
}
export interface TProtNFAgInfFisco {
    CMsg: string;
    XMsg: TMotivo;
}
export interface TProtNFAg {
    Versao: TVerNFAg;
    InfProt: TProtNFAgInfProt;
    InfFisco?: TProtNFAgInfFisco;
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
export interface TRetNFAg {
    Versao: TVerNFAg;
    TpAmb: TAmb;
    CUF: TCodUFIBGE;
    VerAplic: TVerAplic;
    CStat: TStat;
    XMotivo: TMotivo;
    ProtNFAg?: TProtNFAg;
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
export type TUMedAG = string;
export type TUMedItemAG = string;
export type TUF = string;
export type TUFSemEX = string;
export type TVerAplic = string;
export type TVerNFAg = string;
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
export interface NFAgProcContent {
    Versao: TVerNFAg;
    IpTransmissor?: TIPv4;
    NPortaCon?: string;
    DhConexao?: TDateTimeUTC;
    NFAg: TNFAg;
    ProtNFAg: TProtNFAg;
}
export interface NFAgProc {
    XMLName: string;
    Content: NFAgProcContent;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"NFAgProc":[["XMLName","http://www.portalfiscal.inf.br/nfag nfagProc","string",false],["Content","","NFAgProcContent",false]],"NFAgProcContent":[["Versao","versao,attr","TVerNFAg",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","TDateTimeUTC",false],["NFAg","http://www.portalfiscal.inf.br/nfag NFAg","TNFAg",false],["ProtNFAg","http://www.portalfiscal.inf.br/nfag protNFAg","TProtNFAg",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TALCZFMCBS":[["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfag pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfag vTribRegCBS","TDec1302RTC",false]],"TALCZFMCBSNFe":[["TpALCZFMCBS","http://www.portalfiscal.inf.br/nfag tpALCZFMCBS","string",false],["NProcSuframa","http://www.portalfiscal.inf.br/nfag nProcSuframa,omitempty","string",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfag pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfag vTribRegCBS","TDec1302RTC",false]],"TAjusteCompet":[["CompetApur","http://www.portalfiscal.inf.br/nfag competApur","TCompetApur",false],["VIBS","http://www.portalfiscal.inf.br/nfag vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfag vCBS","TDec1302RTC",false]],"TCIBS":[["VBC","http://www.portalfiscal.inf.br/nfag vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nfag gIBSUF","TCIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfag gIBSMun","TCIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfag vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nfag gCBS","TCIBSGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nfag gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfag gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfag pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfag gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfag gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nfag gALCZFMCBS,omitempty","TALCZFMCBS",false],["VCBS","http://www.portalfiscal.inf.br/nfag vCBS","TDec1302RTC",false]],"TCIBSGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfag pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfag gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfag gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfag vIBSMun","TDec1302RTC",false]],"TCIBSGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfag pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfag gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfag gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfag vIBSUF","TDec1302RTC",false]],"TCIBSNFe":[["VBC","http://www.portalfiscal.inf.br/nfag vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nfag gIBSUF","TCIBSNFeGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfag gIBSMun","TCIBSNFeGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfag vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nfag gCBS","TCIBSNFeGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nfag gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfag gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSNFeGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfag pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfag gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfag gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nfag gALCZFMCBS,omitempty","TALCZFMCBSNFe",false],["VCBS","http://www.portalfiscal.inf.br/nfag vCBS","TDec1302RTC",false]],"TCIBSNFeGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfag pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfag gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfag gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfag vIBSMun","TDec1302RTC",false]],"TCIBSNFeGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfag pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfag gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfag gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfag vIBSUF","TDec1302RTC",false]],"TCompraGov":[["TpEnteGov","http://www.portalfiscal.inf.br/nfag tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nfag pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nfag tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nfag refDFeAnt,omitempty","TChDFeRTC",true]],"TCompraGovReduzido":[["TpEnteGov","http://www.portalfiscal.inf.br/nfag tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nfag pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nfag tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nfag refDFeAnt,omitempty","TChDFeRTC",true]],"TCredPres":[["PCredPres","http://www.portalfiscal.inf.br/nfag pCredPres","TDec030204RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfag vCredPres,omitempty","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfag vCredPresCondSus,omitempty","TDec1302RTC",false]],"TCredPresIBSZFM":[["CompetApur","http://www.portalfiscal.inf.br/nfag competApur","TCompetApur",false],["TpCredPresIBSZFM","http://www.portalfiscal.inf.br/nfag tpCredPresIBSZFM","TTpCredPresIBSZFM",false],["VCredPresIBSZFM","http://www.portalfiscal.inf.br/nfag vCredPresIBSZFM","TDec1302RTC",false]],"TCredPresOper":[["VBCCredPres","http://www.portalfiscal.inf.br/nfag vBCCredPres","TDec1302RTC",false],["CCredPres","http://www.portalfiscal.inf.br/nfag cCredPres","TcCredPres",false],["GIBSCredPres","http://www.portalfiscal.inf.br/nfag gIBSCredPres,omitempty","TCredPres",false],["GCBSCredPres","http://www.portalfiscal.inf.br/nfag gCBSCredPres,omitempty","TCredPres",false]],"TDevTrib":[["PDevTrib","http://www.portalfiscal.inf.br/nfag pDevTrib,omitempty","TDec030204RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfag vDevTrib","TDec1302RTC",false]],"TDif":[["PDif","http://www.portalfiscal.inf.br/nfag pDif","TDec030204RTC",false],["VDif","http://www.portalfiscal.inf.br/nfag vDif","TDec1302RTC",false]],"TEmpresaSoft":[["CNPJ","http://www.portalfiscal.inf.br/nfag CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfag CPF,omitempty","TCPF",false],["XContato","http://www.portalfiscal.inf.br/nfag xContato","string",false],["Email","http://www.portalfiscal.inf.br/nfag email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/nfag fone","string",false]],"TEndeEmi":[["XLgr","http://www.portalfiscal.inf.br/nfag xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfag nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfag xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfag xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nfag cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nfag xMun","string",false],["CEP","http://www.portalfiscal.inf.br/nfag CEP","string",false],["UF","http://www.portalfiscal.inf.br/nfag UF","TUFSemEX",false],["Fone","http://www.portalfiscal.inf.br/nfag fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nfag email,omitempty","TEmail",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/nfag xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfag nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfag xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfag xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/nfag cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/nfag xMun","string",false],["CEP","http://www.portalfiscal.inf.br/nfag CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/nfag UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/nfag cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/nfag xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/nfag fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/nfag email,omitempty","TEmail",false]],"TEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfag vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfag vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nfag vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nfag gIBS,omitempty","TIBSCBSMonoTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nfag gCBS,omitempty","TIBSCBSMonoTotGCBS",false],["GMono","http://www.portalfiscal.inf.br/nfag gMono,omitempty","TIBSCBSMonoTotGMono",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty","TIBSCBSMonoTotGEstornoCred",false]],"TIBSCBSMonoTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nfag vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfag vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfag vCBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfag vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfag vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfag vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfag vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nfag gIBSUF","TIBSCBSMonoTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfag gIBSMun","TIBSCBSMonoTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfag vIBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfag vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfag vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nfag vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfag vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfag vIBSMun","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nfag vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfag vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfag vIBSUF","TDec1302RTC",false]],"TIBSCBSMonoTotGMono":[["VIBSMono","http://www.portalfiscal.inf.br/nfag vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nfag vCBSMono","TDec1302RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nfag vIBSMonoReten","TDec1302RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nfag vCBSMonoReten","TDec1302RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/nfag vIBSMonoRet","TDec1302RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/nfag vCBSMonoRet","TDec1302RTC",false]],"TIBSCBSTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nfag vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nfag gIBS","TIBSCBSTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nfag gCBS","TIBSCBSTotGCBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty","TIBSCBSTotGEstornoCred",false]],"TIBSCBSTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nfag vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfag vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfag vCBS","TDec1302RTC",false]],"TIBSCBSTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfag vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfag vCBSEstCred","TDec1302RTC",false]],"TIBSCBSTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nfag gIBSUF","TIBSCBSTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfag gIBSMun","TIBSCBSTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfag vIBS","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nfag vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfag vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfag vIBSMun","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nfag vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfag vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfag vIBSUF","TDec1302RTC",false]],"TIS":[["CSTIS","http://www.portalfiscal.inf.br/nfag CSTIS","TCST",false],["CClassTribIS","http://www.portalfiscal.inf.br/nfag cClassTribIS","TcClassTrib",false],["VBCIS","http://www.portalfiscal.inf.br/nfag vBCIS,omitempty","TDec1302RTC",false],["PIS","http://www.portalfiscal.inf.br/nfag pIS,omitempty","TDec030204RTC",false],["AdRemIS","http://www.portalfiscal.inf.br/nfag adRemIS,omitempty","TDec030204RTC",false],["UTrib","http://www.portalfiscal.inf.br/nfag uTrib,omitempty","string",false],["QTrib","http://www.portalfiscal.inf.br/nfag qTrib,omitempty","TDec1104OpRTC",false],["VIS","http://www.portalfiscal.inf.br/nfag vIS,omitempty","TDec1302RTC",false]],"TISTot":[["VIS","http://www.portalfiscal.inf.br/nfag vIS","TDec1302RTC",false]],"TMedidaAG":[["TpGrMed","http://www.portalfiscal.inf.br/nfag tpGrMed","string",false],["NUnidConsumo","http://www.portalfiscal.inf.br/nfag nUnidConsumo,omitempty","string",false],["VUnidConsumo","http://www.portalfiscal.inf.br/nfag vUnidConsumo,omitempty","TDec13021304",false],["UMed","http://www.portalfiscal.inf.br/nfag uMed","TUMedItemAG",false],["VMedAnt","http://www.portalfiscal.inf.br/nfag vMedAnt","TDec13021304",false],["VMedAtu","http://www.portalfiscal.inf.br/nfag vMedAtu","TDec13021304",false],["VConst","http://www.portalfiscal.inf.br/nfag vConst,omitempty","TDec13021306",false],["VMed","http://www.portalfiscal.inf.br/nfag vMed","TDec13021304",false]],"TMonofasia":[["GMonoPadrao","http://www.portalfiscal.inf.br/nfag gMonoPadrao,omitempty","TMonofasiaGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/nfag gMonoReten,omitempty","TMonofasiaGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/nfag gMonoRet,omitempty","TMonofasiaGMonoRet",false],["GMonoDif","http://www.portalfiscal.inf.br/nfag gMonoDif,omitempty","TMonofasiaGMonoDif",false],["VTotIBSMonoItem","http://www.portalfiscal.inf.br/nfag vTotIBSMonoItem","TDec1302RTC",false],["VTotCBSMonoItem","http://www.portalfiscal.inf.br/nfag vTotCBSMonoItem","TDec1302RTC",false]],"TMonofasiaGMonoDif":[["PDifIBS","http://www.portalfiscal.inf.br/nfag pDifIBS","TDec030204RTC",false],["VIBSMonoDif","http://www.portalfiscal.inf.br/nfag vIBSMonoDif","TDec1302RTC",false],["PDifCBS","http://www.portalfiscal.inf.br/nfag pDifCBS","TDec030204RTC",false],["VCBSMonoDif","http://www.portalfiscal.inf.br/nfag vCBSMonoDif","TDec1302RTC",false]],"TMonofasiaGMonoPadrao":[["QBCMono","http://www.portalfiscal.inf.br/nfag qBCMono","TDec1104RTC",false],["AdRemIBS","http://www.portalfiscal.inf.br/nfag adRemIBS","TDec030204RTC",false],["AdRemCBS","http://www.portalfiscal.inf.br/nfag adRemCBS","TDec030204RTC",false],["VIBSMono","http://www.portalfiscal.inf.br/nfag vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nfag vCBSMono","TDec1302RTC",false]],"TMonofasiaGMonoRet":[["QBCMonoRet","http://www.portalfiscal.inf.br/nfag qBCMonoRet","TDec1104RTC",false],["AdRemIBSRet","http://www.portalfiscal.inf.br/nfag adRemIBSRet","TDec030204RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/nfag vIBSMonoRet","TDec1302RTC",false],["AdRemCBSRet","http://www.portalfiscal.inf.br/nfag adRemCBSRet","TDec030204RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/nfag vCBSMonoRet","TDec1302RTC",false]],"TMonofasiaGMonoReten":[["QBCMonoReten","http://www.portalfiscal.inf.br/nfag qBCMonoReten","TDec1104RTC",false],["AdRemIBSReten","http://www.portalfiscal.inf.br/nfag adRemIBSReten","TDec030204RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nfag vIBSMonoReten","TDec1302RTC",false],["AdRemCBSReten","http://www.portalfiscal.inf.br/nfag adRemCBSReten","TDec030204RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nfag vCBSMonoReten","TDec1302RTC",false]],"TNFAg":[["InfNFAg","http://www.portalfiscal.inf.br/nfag infNFAg","TNFAgInfNFAg",false],["InfNFAgSupl","http://www.portalfiscal.inf.br/nfag infNFAgSupl","TNFAgInfNFAgSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TNFAgInfNFAg":[["Versao","versao,attr","TVerNFAg",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/nfag ide","TNFAgInfNFAgIde",false],["Emit","http://www.portalfiscal.inf.br/nfag emit","TNFAgInfNFAgEmit",false],["Dest","http://www.portalfiscal.inf.br/nfag dest","TNFAgInfNFAgDest",false],["Ligacao","http://www.portalfiscal.inf.br/nfag ligacao,omitempty","TNFAgInfNFAgLigacao",false],["GSub","http://www.portalfiscal.inf.br/nfag gSub,omitempty","TNFAgInfNFAgGSub",false],["GMed","http://www.portalfiscal.inf.br/nfag gMed,omitempty","TNFAgInfNFAgGMed",true],["GFatConjunto","http://www.portalfiscal.inf.br/nfag gFatConjunto,omitempty","TNFAgInfNFAgGFatConjunto",false],["Det","http://www.portalfiscal.inf.br/nfag det,omitempty","TNFAgInfNFAgDet",true],["Total","http://www.portalfiscal.inf.br/nfag total","TNFAgInfNFAgTotal",false],["PgtoVinc","http://www.portalfiscal.inf.br/nfag pgtoVinc,omitempty","TNFAgInfNFAgPgtoVinc",false],["GFat","http://www.portalfiscal.inf.br/nfag gFat,omitempty","TNFAgInfNFAgGFat",false],["GAgencia","http://www.portalfiscal.inf.br/nfag gAgencia,omitempty","TNFAgInfNFAgGAgencia",false],["GQualiAgua","http://www.portalfiscal.inf.br/nfag gQualiAgua,omitempty","TNFAgInfNFAgGQualiAgua",false],["AutXML","http://www.portalfiscal.inf.br/nfag autXML,omitempty","TNFAgInfNFAgAutXML",true],["InfAdic","http://www.portalfiscal.inf.br/nfag infAdic,omitempty","TNFAgInfNFAgInfAdic",false],["InfPAA","http://www.portalfiscal.inf.br/nfag infPAA,omitempty","TNFAgInfNFAgInfPAA",false],["GRespTec","http://www.portalfiscal.inf.br/nfag gRespTec,omitempty","TRespTec",false]],"TNFAgInfNFAgAutXML":[["CNPJ","http://www.portalfiscal.inf.br/nfag CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfag CPF,omitempty","TCPF",false]],"TNFAgInfNFAgDest":[["XNome","http://www.portalfiscal.inf.br/nfag xNome","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfag CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/nfag CPF,omitempty","TCPF",false],["IDOutros","http://www.portalfiscal.inf.br/nfag idOutros,omitempty","string",false],["IE","http://www.portalfiscal.inf.br/nfag IE,omitempty","TIeDest",false],["IM","http://www.portalfiscal.inf.br/nfag IM,omitempty","string",false],["CNIS","http://www.portalfiscal.inf.br/nfag cNIS,omitempty","string",false],["NB","http://www.portalfiscal.inf.br/nfag NB,omitempty","string",false],["XNomeAdicional","http://www.portalfiscal.inf.br/nfag xNomeAdicional,omitempty","string",false],["EnderDest","http://www.portalfiscal.inf.br/nfag enderDest","TEndeEmi",false]],"TNFAgInfNFAgDet":[["NItem","nItem,attr","string",false],["ChNFAgAnt","chNFAgAnt,attr,omitempty","TChDFe",false],["NItemAnt","nItemAnt,attr,omitempty","string",false],["GTarif","http://www.portalfiscal.inf.br/nfag gTarif,omitempty","TNFAgInfNFAgDetGTarif",true],["Prod","http://www.portalfiscal.inf.br/nfag prod,omitempty","TNFAgInfNFAgDetProd",false],["Imposto","http://www.portalfiscal.inf.br/nfag imposto,omitempty","TNFAgInfNFAgDetImposto",false],["GProcRef","http://www.portalfiscal.inf.br/nfag gProcRef,omitempty","TNFAgInfNFAgDetGProcRef",false],["InfAdProd","http://www.portalfiscal.inf.br/nfag infAdProd,omitempty","string",false],["GAgregadora","http://www.portalfiscal.inf.br/nfag gAgregadora,omitempty","TNFAgInfNFAgDetGAgregadora",false]],"TNFAgInfNFAgDetGAgregadora":[["CClass","http://www.portalfiscal.inf.br/nfag cClass","string",false],["VTotDFe","http://www.portalfiscal.inf.br/nfag vTotDFe","TDec1302",false]],"TNFAgInfNFAgDetGProcRef":[["VItem","http://www.portalfiscal.inf.br/nfag vItem","TDec13021310",false],["QFaturada","http://www.portalfiscal.inf.br/nfag qFaturada","TDec11001104",false],["VProd","http://www.portalfiscal.inf.br/nfag vProd","TDec13021310",false],["IndDevolucao","http://www.portalfiscal.inf.br/nfag indDevolucao,omitempty","string",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty","TNFAgInfNFAgDetGProcRefGIBSCBS",false],["GProc","http://www.portalfiscal.inf.br/nfag gProc,omitempty","TNFAgInfNFAgDetGProcRefGProc",true]],"TNFAgInfNFAgDetGProcRefGIBSCBS":[["VBC","http://www.portalfiscal.inf.br/nfag vBC","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfag vIBSUF","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfag vIBSMun","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfag vCBS","TDec1302RTC",false]],"TNFAgInfNFAgDetGProcRefGProc":[["TpProc","http://www.portalfiscal.inf.br/nfag tpProc","TProcessoAG",false],["NProcesso","http://www.portalfiscal.inf.br/nfag nProcesso","string",false]],"TNFAgInfNFAgDetGTarif":[["DIniTarif","http://www.portalfiscal.inf.br/nfag dIniTarif","TData",false],["DFimTarif","http://www.portalfiscal.inf.br/nfag dFimTarif,omitempty","TData",false],["NAto","http://www.portalfiscal.inf.br/nfag nAto","string",false],["AnoAto","http://www.portalfiscal.inf.br/nfag anoAto","string",false],["TpFaixaCons","http://www.portalfiscal.inf.br/nfag tpFaixaCons,omitempty","TFaixa",false]],"TNFAgInfNFAgDetImposto":[["IBSCBS","http://www.portalfiscal.inf.br/nfag IBSCBS","TTribNFAg",false],["PIS","http://www.portalfiscal.inf.br/nfag PIS,omitempty","TNFAgInfNFAgDetImpostoPIS",false],["COFINS","http://www.portalfiscal.inf.br/nfag COFINS,omitempty","TNFAgInfNFAgDetImpostoCOFINS",false],["RetTrib","http://www.portalfiscal.inf.br/nfag retTrib,omitempty","TNFAgInfNFAgDetImpostoRetTrib",false],["TFS","http://www.portalfiscal.inf.br/nfag TFS,omitempty","TNFAgInfNFAgDetImpostoTFS",false],["TFU","http://www.portalfiscal.inf.br/nfag TFU,omitempty","TNFAgInfNFAgDetImpostoTFU",false]],"TNFAgInfNFAgDetImpostoCOFINS":[["CST","http://www.portalfiscal.inf.br/nfag CST","string",false],["VBC","http://www.portalfiscal.inf.br/nfag vBC","TDec1302",false],["PCOFINS","http://www.portalfiscal.inf.br/nfag pCOFINS","TDec0302a04",false],["VCOFINS","http://www.portalfiscal.inf.br/nfag vCOFINS","TDec1302",false]],"TNFAgInfNFAgDetImpostoPIS":[["CST","http://www.portalfiscal.inf.br/nfag CST","string",false],["VBC","http://www.portalfiscal.inf.br/nfag vBC","TDec1302",false],["PPIS","http://www.portalfiscal.inf.br/nfag pPIS","TDec0302a04",false],["VPIS","http://www.portalfiscal.inf.br/nfag vPIS","TDec1302",false]],"TNFAgInfNFAgDetImpostoRetTrib":[["VRetPIS","http://www.portalfiscal.inf.br/nfag vRetPIS","TDec13021308",false],["VRetCOFINS","http://www.portalfiscal.inf.br/nfag vRetCofins","TDec13021308",false],["VRetCSLL","http://www.portalfiscal.inf.br/nfag vRetCSLL","TDec13021308",false],["VIRRF","http://www.portalfiscal.inf.br/nfag vIRRF","TDec13021308",false]],"TNFAgInfNFAgDetImpostoTFS":[["VBCTFS","http://www.portalfiscal.inf.br/nfag vBCTFS","TDec1302",false],["PTFS","http://www.portalfiscal.inf.br/nfag pTFS","TDec0302a04",false],["VTFS","http://www.portalfiscal.inf.br/nfag vTFS","TDec1302",false]],"TNFAgInfNFAgDetImpostoTFU":[["VBCTFU","http://www.portalfiscal.inf.br/nfag vBCTFU","TDec1302",false],["PTFU","http://www.portalfiscal.inf.br/nfag pTFU","TDec0302a04",false],["VTFU","http://www.portalfiscal.inf.br/nfag vTFU","TDec1302",false]],"TNFAgInfNFAgDetProd":[["IndOrigemQtd","http://www.portalfiscal.inf.br/nfag indOrigemQtd","TOrigemQtdAG",false],["GMedicao","http://www.portalfiscal.inf.br/nfag gMedicao,omitempty","TNFAgInfNFAgDetProdGMedicao",false],["CProd","http://www.portalfiscal.inf.br/nfag cProd","string",false],["XProd","http://www.portalfiscal.inf.br/nfag xProd","string",false],["CClass","http://www.portalfiscal.inf.br/nfag cClass","string",false],["TpCategoria","http://www.portalfiscal.inf.br/nfag tpCategoria,omitempty","TCategAG",false],["XCategoria","http://www.portalfiscal.inf.br/nfag xCategoria,omitempty","string",false],["QEconomias","http://www.portalfiscal.inf.br/nfag qEconomias,omitempty","string",false],["UMed","http://www.portalfiscal.inf.br/nfag uMed","string",false],["QFaturada","http://www.portalfiscal.inf.br/nfag qFaturada","TDec11001104",false],["VItem","http://www.portalfiscal.inf.br/nfag vItem","TDec13021310",false],["FatorPoluicao","http://www.portalfiscal.inf.br/nfag fatorPoluicao,omitempty","TDec11001104",false],["VProd","http://www.portalfiscal.inf.br/nfag vProd","TDec13021310",false],["VItemLiq","http://www.portalfiscal.inf.br/nfag vItemLiq,omitempty","TDec13021310",false],["VProdLiq","http://www.portalfiscal.inf.br/nfag vProdLiq,omitempty","TDec13021310",false],["IndDevolucao","http://www.portalfiscal.inf.br/nfag indDevolucao,omitempty","string",false],["GPagAntecipado","http://www.portalfiscal.inf.br/nfag gPagAntecipado,omitempty","TNFAgInfNFAgDetProdGPagAntecipado",false]],"TNFAgInfNFAgDetProdGMedicao":[["NMed","http://www.portalfiscal.inf.br/nfag nMed","string",false],["GMedida","http://www.portalfiscal.inf.br/nfag gMedida,omitempty","TMedidaAG",false],["TpMotNaoLeitura","http://www.portalfiscal.inf.br/nfag tpMotNaoLeitura,omitempty","TMotNaoLeitura",false]],"TNFAgInfNFAgDetProdGPagAntecipado":[["ChDFePagAnt","http://www.portalfiscal.inf.br/nfag chDFePagAnt","TChDFe",false],["NItemPagAnt","http://www.portalfiscal.inf.br/nfag nItemPagAnt,omitempty","string",false]],"TNFAgInfNFAgEmit":[["CNPJ","http://www.portalfiscal.inf.br/nfag CNPJ","TCNPJ",false],["IE","http://www.portalfiscal.inf.br/nfag IE,omitempty","TIe",false],["XNome","http://www.portalfiscal.inf.br/nfag xNome","string",false],["XFant","http://www.portalfiscal.inf.br/nfag xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/nfag enderEmit","TEndeEmi",false],["ISUFEmit","http://www.portalfiscal.inf.br/nfag ISUFEmit,omitempty","string",false]],"TNFAgInfNFAgGAgencia":[["Econ","http://www.portalfiscal.inf.br/nfag econ,omitempty","string",false],["EconAcumulada","http://www.portalfiscal.inf.br/nfag econAcumulada,omitempty","string",false],["SPrestador","http://www.portalfiscal.inf.br/nfag sPrestador,omitempty","string",false],["DEmissSelo","http://www.portalfiscal.inf.br/nfag dEmissSelo,omitempty","TData",false],["SRegulador","http://www.portalfiscal.inf.br/nfag sRegulador,omitempty","string",false],["NAgenciaAtend","http://www.portalfiscal.inf.br/nfag nAgenciaAtend","string",false],["EnderAgenciaAtend","http://www.portalfiscal.inf.br/nfag enderAgenciaAtend","string",false],["GHistCons","http://www.portalfiscal.inf.br/nfag gHistCons,omitempty","TNFAgInfNFAgGAgenciaGHistCons",true]],"TNFAgInfNFAgGAgenciaGHistCons":[["XHistorico","http://www.portalfiscal.inf.br/nfag xHistorico","string",false],["GCons","http://www.portalfiscal.inf.br/nfag gCons,omitempty","TNFAgInfNFAgGAgenciaGHistConsGCons",true],["MedMensal","http://www.portalfiscal.inf.br/nfag medMensal","TDec13021304",false]],"TNFAgInfNFAgGAgenciaGHistConsGCons":[["CompetFat","http://www.portalfiscal.inf.br/nfag CompetFat","TCompet",false],["UMed","http://www.portalfiscal.inf.br/nfag uMed","TUMedAG",false],["QtdDias","http://www.portalfiscal.inf.br/nfag qtdDias","string",false],["MedDiaria","http://www.portalfiscal.inf.br/nfag medDiaria,omitempty","TDec13021304",false],["Consumo","http://www.portalfiscal.inf.br/nfag consumo,omitempty","TDec1302",false],["VolFat","http://www.portalfiscal.inf.br/nfag volFat","TDec1302",false]],"TNFAgInfNFAgGFat":[["CompetFat","http://www.portalfiscal.inf.br/nfag CompetFat","TCompet",false],["DVencFat","http://www.portalfiscal.inf.br/nfag dVencFat","TData",false],["DApresFat","http://www.portalfiscal.inf.br/nfag dApresFat,omitempty","TData",false],["DProxLeitura","http://www.portalfiscal.inf.br/nfag dProxLeitura","TData",false],["NFat","http://www.portalfiscal.inf.br/nfag nFat,omitempty","string",false],["CodBarras","http://www.portalfiscal.inf.br/nfag codBarras","string",false],["CodDebAuto","http://www.portalfiscal.inf.br/nfag codDebAuto,omitempty","string",false],["CodBanco","http://www.portalfiscal.inf.br/nfag codBanco,omitempty","string",false],["CodAgencia","http://www.portalfiscal.inf.br/nfag codAgencia,omitempty","string",false],["EnderCorresp","http://www.portalfiscal.inf.br/nfag enderCorresp,omitempty","TEndeEmi",false],["GPIX","http://www.portalfiscal.inf.br/nfag gPIX,omitempty","TNFAgInfNFAgGFatGPIX",false]],"TNFAgInfNFAgGFatConjunto":[["ChNFAgFat","http://www.portalfiscal.inf.br/nfag chNFAgFat","TChDFe",false]],"TNFAgInfNFAgGFatGPIX":[["URLQRCodePIX","http://www.portalfiscal.inf.br/nfag urlQRCodePIX","string",false]],"TNFAgInfNFAgGMed":[["NMed","nMed,attr","string",false],["IDMedidor","http://www.portalfiscal.inf.br/nfag idMedidor","string",false],["DMedAnt","http://www.portalfiscal.inf.br/nfag dMedAnt","TData",false],["DMedAtu","http://www.portalfiscal.inf.br/nfag dMedAtu","TData",false]],"TNFAgInfNFAgGQualiAgua":[["CompetAnalise","http://www.portalfiscal.inf.br/nfag CompetAnalise","TCompet",false],["GAnalise","http://www.portalfiscal.inf.br/nfag gAnalise,omitempty","TNFAgInfNFAgGQualiAguaGAnalise",true],["Conclusao","http://www.portalfiscal.inf.br/nfag Conclusao,omitempty","string",false],["CProcesso","http://www.portalfiscal.inf.br/nfag cProcesso,omitempty","string",false],["SistemaAbast","http://www.portalfiscal.inf.br/nfag SistemaAbast,omitempty","string",false]],"TNFAgInfNFAgGQualiAguaGAnalise":[["XItemAnalisado","http://www.portalfiscal.inf.br/nfag xItemAnalisado","string",false],["NAmostraMinima","http://www.portalfiscal.inf.br/nfag nAmostraMinima,omitempty","string",false],["NAmostraAnalisada","http://www.portalfiscal.inf.br/nfag nAmostraAnalisada,omitempty","string",false],["NAmostraFPadrao","http://www.portalfiscal.inf.br/nfag nAmostraFPadrao,omitempty","string",false],["NAmostraDPadrao","http://www.portalfiscal.inf.br/nfag nAmostraDPadrao,omitempty","string",false],["NMediaMensal","http://www.portalfiscal.inf.br/nfag nMediaMensal,omitempty","string",false],["XValorReferencia","http://www.portalfiscal.inf.br/nfag xValorReferencia,omitempty","string",false]],"TNFAgInfNFAgGSub":[["ChNFAg","http://www.portalfiscal.inf.br/nfag chNFAg","TChDFe",false],["MotSub","http://www.portalfiscal.inf.br/nfag motSub","TMotSubAG",false]],"TNFAgInfNFAgIde":[["CUF","http://www.portalfiscal.inf.br/nfag cUF","TCodUFIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/nfag tpAmb","TAmb",false],["Mod","http://www.portalfiscal.inf.br/nfag mod","TModNFAg",false],["Serie","http://www.portalfiscal.inf.br/nfag serie","TSerie",false],["NNF","http://www.portalfiscal.inf.br/nfag nNF","TNF",false],["CNF","http://www.portalfiscal.inf.br/nfag cNF","string",false],["CDV","http://www.portalfiscal.inf.br/nfag cDV","string",false],["DhEmi","http://www.portalfiscal.inf.br/nfag dhEmi","TDateTimeUTC",false],["TpEmis","http://www.portalfiscal.inf.br/nfag tpEmis","TtpEmis",false],["NSiteAutoriz","http://www.portalfiscal.inf.br/nfag nSiteAutoriz","string",false],["CMunFG","http://www.portalfiscal.inf.br/nfag cMunFG","TCodMunIBGE",false],["FinNFAg","http://www.portalfiscal.inf.br/nfag finNFAg","TFinNFAg",false],["TpFat","http://www.portalfiscal.inf.br/nfag tpFat","TFatNFAg",false],["VerProc","http://www.portalfiscal.inf.br/nfag verProc","string",false],["DhCont","http://www.portalfiscal.inf.br/nfag dhCont,omitempty","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/nfag xJust,omitempty","string",false],["GCompraGov","http://www.portalfiscal.inf.br/nfag gCompraGov,omitempty","TCompraGovReduzido",false],["TpPagAnt","http://www.portalfiscal.inf.br/nfag tpPagAnt,omitempty","TPagAnt",false]],"TNFAgInfNFAgInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/nfag infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/nfag infCpl,omitempty","string",true]],"TNFAgInfNFAgInfPAA":[["CNPJPAA","http://www.portalfiscal.inf.br/nfag CNPJPAA","TCNPJ",false]],"TNFAgInfNFAgLigacao":[["IDLigacao","http://www.portalfiscal.inf.br/nfag idLigacao","string",false],["IDCodCliente","http://www.portalfiscal.inf.br/nfag idCodCliente,omitempty","string",false],["TpLigacao","http://www.portalfiscal.inf.br/nfag tpLigacao","TLigacao",false],["LatGPS","http://www.portalfiscal.inf.br/nfag latGPS","TLatitude",false],["LongGPS","http://www.portalfiscal.inf.br/nfag longGPS","TLongitude",false],["CodRoteiroLeitura","http://www.portalfiscal.inf.br/nfag codRoteiroLeitura,omitempty","string",false]],"TNFAgInfNFAgPgtoVinc":[["Pgto","http://www.portalfiscal.inf.br/nfag pgto,omitempty","TPagamentoRTC",true]],"TNFAgInfNFAgSupl":[["QRCodNFAg","http://www.portalfiscal.inf.br/nfag qrCodNFAg","string",false]],"TNFAgInfNFAgTotal":[["VProd","http://www.portalfiscal.inf.br/nfag vProd","TDec1302",false],["VProdLiq","http://www.portalfiscal.inf.br/nfag vProdLiq,omitempty","TDec1302",false],["VRetTribTot","http://www.portalfiscal.inf.br/nfag vRetTribTot","TNFAgInfNFAgTotalVRetTribTot",false],["VCOFINS","http://www.portalfiscal.inf.br/nfag vCOFINS","TDec1302",false],["VPIS","http://www.portalfiscal.inf.br/nfag vPIS","TDec1302",false],["VTFS","http://www.portalfiscal.inf.br/nfag vTFS","TDec1302",false],["VTFU","http://www.portalfiscal.inf.br/nfag vTFU","TDec1302",false],["VNF","http://www.portalfiscal.inf.br/nfag vNF","TDec1302",false],["IBSCBSTot","http://www.portalfiscal.inf.br/nfag IBSCBSTot","TIBSCBSTot",false],["VTotDFe","http://www.portalfiscal.inf.br/nfag vTotDFe","TDec1302",false]],"TNFAgInfNFAgTotalVRetTribTot":[["VRetPIS","http://www.portalfiscal.inf.br/nfag vRetPIS","TDec1302",false],["VRetCOFINS","http://www.portalfiscal.inf.br/nfag vRetCofins","TDec1302",false],["VRetCSLL","http://www.portalfiscal.inf.br/nfag vRetCSLL","TDec1302",false],["VIRRF","http://www.portalfiscal.inf.br/nfag vIRRF","TDec1302",false]],"TPagRef":[["RefDFe","http://www.portalfiscal.inf.br/nfag refDFe,omitempty","TChDFeRTC",true]],"TPagamentoRTC":[["NPag","nPag,attr","string",false],["IDTransacao","idTransacao,attr","string",false],["TpMeioPgto","http://www.portalfiscal.inf.br/nfag tpMeioPgto","string",false],["CNPJReceb","http://www.portalfiscal.inf.br/nfag CNPJReceb","TCNPJRTC",false],["CNPJBasePSP","http://www.portalfiscal.inf.br/nfag CNPJBasePSP","TCNPJBaseRTC",false]],"TProtNFAg":[["Versao","versao,attr","TVerNFAg",false],["InfProt","http://www.portalfiscal.inf.br/nfag infProt","TProtNFAgInfProt",false],["InfFisco","http://www.portalfiscal.inf.br/nfag infFisco,omitempty","TProtNFAgInfFisco",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtNFAgInfFisco":[["CMsg","http://www.portalfiscal.inf.br/nfag cMsg","string",false],["XMsg","http://www.portalfiscal.inf.br/nfag xMsg","TMotivo",false]],"TProtNFAgInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/nfag tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nfag verAplic","TVerAplic",false],["ChNFAg","http://www.portalfiscal.inf.br/nfag chNFAg","TChDFe",false],["DhRecbto","http://www.portalfiscal.inf.br/nfag dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/nfag nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/nfag digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/nfag cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/nfag xMotivo","TMotivo",false]],"TRed":[["PRedAliq","http://www.portalfiscal.inf.br/nfag pRedAliq","TDec030204RTC",false],["PAliqEfet","http://www.portalfiscal.inf.br/nfag pAliqEfet","TDec030204RTC",false]],"TRespTec":[["CNPJ","http://www.portalfiscal.inf.br/nfag CNPJ","TCNPJ",false],["XContato","http://www.portalfiscal.inf.br/nfag xContato","string",false],["Email","http://www.portalfiscal.inf.br/nfag email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/nfag fone","string",false],["IDCSRT","http://www.portalfiscal.inf.br/nfag idCSRT,omitempty","string",false],["HashCSRT","http://www.portalfiscal.inf.br/nfag hashCSRT,omitempty","string",false]],"TRetNFAg":[["Versao","versao,attr","TVerNFAg",false],["TpAmb","http://www.portalfiscal.inf.br/nfag tpAmb","TAmb",false],["CUF","http://www.portalfiscal.inf.br/nfag cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/nfag verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/nfag cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/nfag xMotivo","TMotivo",false],["ProtNFAg","http://www.portalfiscal.inf.br/nfag protNFAg,omitempty","TProtNFAg",false]],"TTotalSN":[["VRBSNTot","http://www.portalfiscal.inf.br/nfag vRBSNTot","TDec1302RTC",false],["VIBSSNTot","http://www.portalfiscal.inf.br/nfag vIBSSNTot,omitempty","TDec1302RTC",false],["VIBSSNtotPendSusp","http://www.portalfiscal.inf.br/nfag vIBSSNtotPendSusp,omitempty","TDec1302RTC",false],["VCBSSNTot","http://www.portalfiscal.inf.br/nfag vCBSSNTot,omitempty","TDec1302RTC",false],["VCBSSNtotPendSusp","http://www.portalfiscal.inf.br/nfag vCBSSNtotPendSusp,omitempty","TDec1302RTC",false]],"TTransfCred":[["VIBS","http://www.portalfiscal.inf.br/nfag vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfag vCBS","TDec1302RTC",false]],"TTribBPe":[["CST","http://www.portalfiscal.inf.br/nfag CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfag cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfag indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty","TEstornoCred",false]],"TTribCTe":[["CST","http://www.portalfiscal.inf.br/nfag CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfag cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfag indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty","TEstornoCred",false]],"TTribCompraGov":[["PAliqIBSUF","http://www.portalfiscal.inf.br/nfag pAliqIBSUF","TDec030204RTC",false],["VTribIBSUF","http://www.portalfiscal.inf.br/nfag vTribIBSUF","TDec1302RTC",false],["PAliqIBSMun","http://www.portalfiscal.inf.br/nfag pAliqIBSMun","TDec030204RTC",false],["VTribIBSMun","http://www.portalfiscal.inf.br/nfag vTribIBSMun","TDec1302RTC",false],["PAliqCBS","http://www.portalfiscal.inf.br/nfag pAliqCBS","TDec030204RTC",false],["VTribCBS","http://www.portalfiscal.inf.br/nfag vTribCBS","TDec1302RTC",false]],"TTribItemSN":[["NItem","nItem,attr","string",false],["VRBSNItem","http://www.portalfiscal.inf.br/nfag vRBSNItem","TDec1302RTC",false],["TpRBSN","http://www.portalfiscal.inf.br/nfag tpRBSN","TRBSN",false],["PIBSSN","http://www.portalfiscal.inf.br/nfag pIBSSN,omitempty","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/nfag vIBSSN,omitempty","TDec1302RTC",false],["PCBSSN","http://www.portalfiscal.inf.br/nfag pCBSSN,omitempty","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/nfag vCBSSN,omitempty","TDec1302RTC",false],["VIBSPendSusp","http://www.portalfiscal.inf.br/nfag vIBSPendSusp,omitempty","TDec1302RTC",false],["VCBSPendSusp","http://www.portalfiscal.inf.br/nfag vCBSPendSusp,omitempty","TDec1302RTC",false]],"TTribNF3e":[["CST","http://www.portalfiscal.inf.br/nfag CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfag cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfag indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFAg":[["CST","http://www.portalfiscal.inf.br/nfag CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfag cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfag indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFCe":[["CST","http://www.portalfiscal.inf.br/nfag CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfag cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfag indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/nfag gIBSCBSMono,omitempty","TMonofasia",false]],"TTribNFCom":[["CST","http://www.portalfiscal.inf.br/nfag CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfag cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfag indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFGas":[["CST","http://www.portalfiscal.inf.br/nfag CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfag cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfag indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFe":[["CST","http://www.portalfiscal.inf.br/nfag CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfag cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfag indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/nfag gIBSCBSMono,omitempty","TMonofasia",false],["GTransfCred","http://www.portalfiscal.inf.br/nfag gTransfCred,omitempty","TTransfCred",false],["GAjusteCompet","http://www.portalfiscal.inf.br/nfag gAjusteCompet,omitempty","TAjusteCompet",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty","TEstornoCred",false],["GCredPresOper","http://www.portalfiscal.inf.br/nfag gCredPresOper,omitempty","TCredPresOper",false],["GCredPresIBSZFM","http://www.portalfiscal.inf.br/nfag gCredPresIBSZFM,omitempty","TCredPresIBSZFM",false]],"TTribRegular":[["CSTReg","http://www.portalfiscal.inf.br/nfag CSTReg","TCST",false],["CClassTribReg","http://www.portalfiscal.inf.br/nfag cClassTribReg","TcClassTrib",false],["PAliqEfetRegIBSUF","http://www.portalfiscal.inf.br/nfag pAliqEfetRegIBSUF","TDec030204RTC",false],["VTribRegIBSUF","http://www.portalfiscal.inf.br/nfag vTribRegIBSUF","TDec1302RTC",false],["PAliqEfetRegIBSMun","http://www.portalfiscal.inf.br/nfag pAliqEfetRegIBSMun","TDec030204RTC",false],["VTribRegIBSMun","http://www.portalfiscal.inf.br/nfag vTribRegIBSMun","TDec1302RTC",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfag pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfag vTribRegCBS","TDec1302RTC",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
