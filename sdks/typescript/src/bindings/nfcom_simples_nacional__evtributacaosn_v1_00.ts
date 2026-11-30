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
export type TCOrgaoIBGE = string;
export type TCST = string;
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
export type TEnteGov = string;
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
    ChNFCom: TChDFe;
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
export type TIe = string;
export type TIeDest = string;
export type TIndDoacao = string;
export type TJust = string;
export type TLatitude = string;
export type TLongitude = string;
export type TMed = string;
export type TModNFCom = string;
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
export interface TProcEvento {
    Versao: TVerEvento;
    IpTransmissor?: TIPv4;
    NPortaCon?: string;
    DhConexao?: TDateTimeUTC;
    EventoNFCom: TEvento;
    RetEventoNFCom: TRetEvento;
}
export type TProt = string;
export type TRBSN = string;
export type TRec = string;
export interface TRed {
    PRedAliq: TDec030204RTC;
    PAliqEfet: TDec030204RTC;
}
export type TRegimeIBSCBS = string;
export interface TRetEventoInfEvento {
    ID?: string;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    COrgao: TCOrgaoIBGE;
    CStat: TStat;
    XMotivo: TMotivo;
    ChNFCom?: TChDFe;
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
export interface EvTributacaoSNContent {
    DescEvento: string;
    NProt: TProt;
    GTribItemSN: ReadonlyArray<TTribItemSN>;
    GTotalSN: TTotalSN;
}
export interface EvTributacaoSN {
    XMLName: string;
    Content: EvTributacaoSNContent;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"EvTributacaoSN":[["XMLName","http://www.portalfiscal.inf.br/nfcom evTributacaoSN","string",false],["Content","","EvTributacaoSNContent",false]],"EvTributacaoSNContent":[["DescEvento","http://www.portalfiscal.inf.br/nfcom descEvento","string",false],["NProt","http://www.portalfiscal.inf.br/nfcom nProt","TProt",false],["GTribItemSN","http://www.portalfiscal.inf.br/nfcom gTribItemSN,omitempty","TTribItemSN",true],["GTotalSN","http://www.portalfiscal.inf.br/nfcom gTotalSN","TTotalSN",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TALCZFMCBS":[["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfcom pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfcom vTribRegCBS","TDec1302RTC",false]],"TALCZFMCBSNFe":[["TpALCZFMCBS","http://www.portalfiscal.inf.br/nfcom tpALCZFMCBS","string",false],["NProcSuframa","http://www.portalfiscal.inf.br/nfcom nProcSuframa,omitempty","string",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfcom pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfcom vTribRegCBS","TDec1302RTC",false]],"TAjusteCompet":[["CompetApur","http://www.portalfiscal.inf.br/nfcom competApur","TCompetApur",false],["VIBS","http://www.portalfiscal.inf.br/nfcom vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false]],"TCIBS":[["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nfcom gIBSUF","TCIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfcom gIBSMun","TCIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfcom vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nfcom gCBS","TCIBSGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nfcom gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfcom gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfcom pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfcom gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfcom gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nfcom gALCZFMCBS,omitempty","TALCZFMCBS",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false]],"TCIBSGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfcom pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfcom gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfcom gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfcom vIBSMun","TDec1302RTC",false]],"TCIBSGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfcom pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfcom gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfcom gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfcom vIBSUF","TDec1302RTC",false]],"TCIBSNFe":[["VBC","http://www.portalfiscal.inf.br/nfcom vBC","TDec1302RTC",false],["GIBSUF","http://www.portalfiscal.inf.br/nfcom gIBSUF","TCIBSNFeGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfcom gIBSMun","TCIBSNFeGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfcom vIBS","TDec1302RTC",false],["GCBS","http://www.portalfiscal.inf.br/nfcom gCBS","TCIBSNFeGCBS",false],["GTribRegular","http://www.portalfiscal.inf.br/nfcom gTribRegular,omitempty","TTribRegular",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfcom gTribCompraGov,omitempty","TTribCompraGov",false]],"TCIBSNFeGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfcom pCBS","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfcom gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfcom gRed,omitempty","TRed",false],["GALCZFMCBS","http://www.portalfiscal.inf.br/nfcom gALCZFMCBS,omitempty","TALCZFMCBSNFe",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false]],"TCIBSNFeGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfcom pIBSMun","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfcom gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfcom gRed,omitempty","TRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfcom vIBSMun","TDec1302RTC",false]],"TCIBSNFeGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfcom pIBSUF","TDec030204RTC",false],["GDif","http://www.portalfiscal.inf.br/nfcom gDif,omitempty","TDif",false],["GDevTrib","http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty","TDevTrib",false],["GRed","http://www.portalfiscal.inf.br/nfcom gRed,omitempty","TRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfcom vIBSUF","TDec1302RTC",false]],"TCompraGov":[["TpEnteGov","http://www.portalfiscal.inf.br/nfcom tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nfcom pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nfcom tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nfcom refDFeAnt,omitempty","TChDFeRTC",true]],"TCompraGovReduzido":[["TpEnteGov","http://www.portalfiscal.inf.br/nfcom tpEnteGov","TEnteGov",false],["PRedutor","http://www.portalfiscal.inf.br/nfcom pRedutor","TDec030204RTC",false],["TpOperGov","http://www.portalfiscal.inf.br/nfcom tpOperGov","TOperCompraGov",false],["RefDFeAnt","http://www.portalfiscal.inf.br/nfcom refDFeAnt,omitempty","TChDFeRTC",true]],"TCredPres":[["PCredPres","http://www.portalfiscal.inf.br/nfcom pCredPres","TDec030204RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfcom vCredPres,omitempty","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfcom vCredPresCondSus,omitempty","TDec1302RTC",false]],"TCredPresIBSZFM":[["CompetApur","http://www.portalfiscal.inf.br/nfcom competApur","TCompetApur",false],["TpCredPresIBSZFM","http://www.portalfiscal.inf.br/nfcom tpCredPresIBSZFM","TTpCredPresIBSZFM",false],["VCredPresIBSZFM","http://www.portalfiscal.inf.br/nfcom vCredPresIBSZFM","TDec1302RTC",false]],"TCredPresOper":[["VBCCredPres","http://www.portalfiscal.inf.br/nfcom vBCCredPres","TDec1302RTC",false],["CCredPres","http://www.portalfiscal.inf.br/nfcom cCredPres","TcCredPres",false],["GIBSCredPres","http://www.portalfiscal.inf.br/nfcom gIBSCredPres,omitempty","TCredPres",false],["GCBSCredPres","http://www.portalfiscal.inf.br/nfcom gCBSCredPres,omitempty","TCredPres",false]],"TDevTrib":[["PDevTrib","http://www.portalfiscal.inf.br/nfcom pDevTrib,omitempty","TDec030204RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false]],"TDif":[["PDif","http://www.portalfiscal.inf.br/nfcom pDif","TDec030204RTC",false],["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false]],"TEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfcom vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfcom vCBSEstCred","TDec1302RTC",false]],"TEvento":[["Versao","versao,attr","TVerEvento",false],["InfEvento","http://www.portalfiscal.inf.br/nfcom infEvento","TEventoInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TEventoInfEvento":[["ID","Id,attr","string",false],["COrgao","http://www.portalfiscal.inf.br/nfcom cOrgao","TCOrgaoIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/nfcom tpAmb","TAmb",false],["CNPJ","http://www.portalfiscal.inf.br/nfcom CNPJ","TCNPJ",false],["ChNFCom","http://www.portalfiscal.inf.br/nfcom chNFCom","TChDFe",false],["DhEvento","http://www.portalfiscal.inf.br/nfcom dhEvento","TDateTimeUTC",false],["TpEvento","http://www.portalfiscal.inf.br/nfcom tpEvento","string",false],["NSeqEvento","http://www.portalfiscal.inf.br/nfcom nSeqEvento","string",false],["DetEvento","http://www.portalfiscal.inf.br/nfcom detEvento","TEventoInfEventoDetEvento",false]],"TEventoInfEventoDetEvento":[["VersaoEvento","versaoEvento,attr","string",false],["Any",",any","RawElement",true]],"TIBSCBSMonoTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nfcom vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nfcom gIBS,omitempty","TIBSCBSMonoTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nfcom gCBS,omitempty","TIBSCBSMonoTotGCBS",false],["GMono","http://www.portalfiscal.inf.br/nfcom gMono,omitempty","TIBSCBSMonoTotGMono",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TIBSCBSMonoTotGEstornoCred",false]],"TIBSCBSMonoTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfcom vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfcom vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfcom vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfcom vCBSEstCred","TDec1302RTC",false]],"TIBSCBSMonoTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nfcom gIBSUF","TIBSCBSMonoTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfcom gIBSMun","TIBSCBSMonoTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfcom vIBS","TDec1302RTC",false],["VCredPres","http://www.portalfiscal.inf.br/nfcom vCredPres","TDec1302RTC",false],["VCredPresCondSus","http://www.portalfiscal.inf.br/nfcom vCredPresCondSus","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfcom vIBSMun","TDec1302RTC",false]],"TIBSCBSMonoTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfcom vIBSUF","TDec1302RTC",false]],"TIBSCBSMonoTotGMono":[["VIBSMono","http://www.portalfiscal.inf.br/nfcom vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nfcom vCBSMono","TDec1302RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nfcom vIBSMonoReten","TDec1302RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nfcom vCBSMonoReten","TDec1302RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/nfcom vIBSMonoRet","TDec1302RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/nfcom vCBSMonoRet","TDec1302RTC",false]],"TIBSCBSTot":[["VBCIBSCBS","http://www.portalfiscal.inf.br/nfcom vBCIBSCBS","TDec1302RTC",false],["GIBS","http://www.portalfiscal.inf.br/nfcom gIBS","TIBSCBSTotGIBS",false],["GCBS","http://www.portalfiscal.inf.br/nfcom gCBS","TIBSCBSTotGCBS",false],["GTribSN","http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty","TIBSCBSTotGTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TIBSCBSTotGEstornoCred",false]],"TIBSCBSTotGCBS":[["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false]],"TIBSCBSTotGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfcom vIBSEstCred","TDec1302RTC",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfcom vCBSEstCred","TDec1302RTC",false]],"TIBSCBSTotGIBS":[["GIBSUF","http://www.portalfiscal.inf.br/nfcom gIBSUF","TIBSCBSTotGIBSGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfcom gIBSMun","TIBSCBSTotGIBSGIBSMun",false],["VIBS","http://www.portalfiscal.inf.br/nfcom vIBS","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSMun":[["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false],["VIBSMun","http://www.portalfiscal.inf.br/nfcom vIBSMun","TDec1302RTC",false]],"TIBSCBSTotGIBSGIBSUF":[["VDif","http://www.portalfiscal.inf.br/nfcom vDif","TDec1302RTC",false],["VDevTrib","http://www.portalfiscal.inf.br/nfcom vDevTrib","TDec1302RTC",false],["VIBSUF","http://www.portalfiscal.inf.br/nfcom vIBSUF","TDec1302RTC",false]],"TIBSCBSTotGTribSN":[["VIBSSN","http://www.portalfiscal.inf.br/nfcom vIBSSN","TDec1302RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/nfcom vCBSSN","TDec1302RTC",false]],"TIS":[["CSTIS","http://www.portalfiscal.inf.br/nfcom CSTIS","TCST",false],["CClassTribIS","http://www.portalfiscal.inf.br/nfcom cClassTribIS","TcClassTrib",false],["VBCIS","http://www.portalfiscal.inf.br/nfcom vBCIS,omitempty","TDec1302RTC",false],["PIS","http://www.portalfiscal.inf.br/nfcom pIS,omitempty","TDec030204RTC",false],["AdRemIS","http://www.portalfiscal.inf.br/nfcom adRemIS,omitempty","TDec030204RTC",false],["UTrib","http://www.portalfiscal.inf.br/nfcom uTrib,omitempty","string",false],["QTrib","http://www.portalfiscal.inf.br/nfcom qTrib,omitempty","TDec1104OpRTC",false],["VIS","http://www.portalfiscal.inf.br/nfcom vIS,omitempty","TDec1302RTC",false]],"TISTot":[["VIS","http://www.portalfiscal.inf.br/nfcom vIS","TDec1302RTC",false]],"TMonofasia":[["GMonoPadrao","http://www.portalfiscal.inf.br/nfcom gMonoPadrao,omitempty","TMonofasiaGMonoPadrao",false],["GMonoReten","http://www.portalfiscal.inf.br/nfcom gMonoReten,omitempty","TMonofasiaGMonoReten",false],["GMonoRet","http://www.portalfiscal.inf.br/nfcom gMonoRet,omitempty","TMonofasiaGMonoRet",false],["GMonoDif","http://www.portalfiscal.inf.br/nfcom gMonoDif,omitempty","TMonofasiaGMonoDif",false],["VTotIBSMonoItem","http://www.portalfiscal.inf.br/nfcom vTotIBSMonoItem","TDec1302RTC",false],["VTotCBSMonoItem","http://www.portalfiscal.inf.br/nfcom vTotCBSMonoItem","TDec1302RTC",false]],"TMonofasiaGMonoDif":[["PDifIBS","http://www.portalfiscal.inf.br/nfcom pDifIBS","TDec030204RTC",false],["VIBSMonoDif","http://www.portalfiscal.inf.br/nfcom vIBSMonoDif","TDec1302RTC",false],["PDifCBS","http://www.portalfiscal.inf.br/nfcom pDifCBS","TDec030204RTC",false],["VCBSMonoDif","http://www.portalfiscal.inf.br/nfcom vCBSMonoDif","TDec1302RTC",false]],"TMonofasiaGMonoPadrao":[["QBCMono","http://www.portalfiscal.inf.br/nfcom qBCMono","TDec1104RTC",false],["AdRemIBS","http://www.portalfiscal.inf.br/nfcom adRemIBS","TDec030204RTC",false],["AdRemCBS","http://www.portalfiscal.inf.br/nfcom adRemCBS","TDec030204RTC",false],["VIBSMono","http://www.portalfiscal.inf.br/nfcom vIBSMono","TDec1302RTC",false],["VCBSMono","http://www.portalfiscal.inf.br/nfcom vCBSMono","TDec1302RTC",false]],"TMonofasiaGMonoRet":[["QBCMonoRet","http://www.portalfiscal.inf.br/nfcom qBCMonoRet","TDec1104RTC",false],["AdRemIBSRet","http://www.portalfiscal.inf.br/nfcom adRemIBSRet","TDec030204RTC",false],["VIBSMonoRet","http://www.portalfiscal.inf.br/nfcom vIBSMonoRet","TDec1302RTC",false],["AdRemCBSRet","http://www.portalfiscal.inf.br/nfcom adRemCBSRet","TDec030204RTC",false],["VCBSMonoRet","http://www.portalfiscal.inf.br/nfcom vCBSMonoRet","TDec1302RTC",false]],"TMonofasiaGMonoReten":[["QBCMonoReten","http://www.portalfiscal.inf.br/nfcom qBCMonoReten","TDec1104RTC",false],["AdRemIBSReten","http://www.portalfiscal.inf.br/nfcom adRemIBSReten","TDec030204RTC",false],["VIBSMonoReten","http://www.portalfiscal.inf.br/nfcom vIBSMonoReten","TDec1302RTC",false],["AdRemCBSReten","http://www.portalfiscal.inf.br/nfcom adRemCBSReten","TDec030204RTC",false],["VCBSMonoReten","http://www.portalfiscal.inf.br/nfcom vCBSMonoReten","TDec1302RTC",false]],"TPagRef":[["RefDFe","http://www.portalfiscal.inf.br/nfcom refDFe,omitempty","TChDFeRTC",true]],"TPagamentoRTC":[["NPag","nPag,attr","string",false],["IDTransacao","idTransacao,attr","string",false],["TpMeioPgto","http://www.portalfiscal.inf.br/nfcom tpMeioPgto","string",false],["CNPJReceb","http://www.portalfiscal.inf.br/nfcom CNPJReceb","TCNPJRTC",false],["CNPJBasePSP","http://www.portalfiscal.inf.br/nfcom CNPJBasePSP","TCNPJBaseRTC",false]],"TProcEvento":[["Versao","versao,attr","TVerEvento",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","TDateTimeUTC",false],["EventoNFCom","http://www.portalfiscal.inf.br/nfcom eventoNFCom","TEvento",false],["RetEventoNFCom","http://www.portalfiscal.inf.br/nfcom retEventoNFCom","TRetEvento",false]],"TRed":[["PRedAliq","http://www.portalfiscal.inf.br/nfcom pRedAliq","TDec030204RTC",false],["PAliqEfet","http://www.portalfiscal.inf.br/nfcom pAliqEfet","TDec030204RTC",false]],"TRetEvento":[["Versao","versao,attr","string",false],["InfEvento","http://www.portalfiscal.inf.br/nfcom infEvento","TRetEventoInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TRetEventoInfEvento":[["ID","Id,attr,omitempty","string",false],["TpAmb","http://www.portalfiscal.inf.br/nfcom tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nfcom verAplic","TVerAplic",false],["COrgao","http://www.portalfiscal.inf.br/nfcom cOrgao","TCOrgaoIBGE",false],["CStat","http://www.portalfiscal.inf.br/nfcom cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/nfcom xMotivo","TMotivo",false],["ChNFCom","http://www.portalfiscal.inf.br/nfcom chNFCom,omitempty","TChDFe",false],["TpEvento","http://www.portalfiscal.inf.br/nfcom tpEvento,omitempty","string",false],["XEvento","http://www.portalfiscal.inf.br/nfcom xEvento,omitempty","string",false],["NSeqEvento","http://www.portalfiscal.inf.br/nfcom nSeqEvento,omitempty","string",false],["DhRegEvento","http://www.portalfiscal.inf.br/nfcom dhRegEvento,omitempty","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/nfcom nProt,omitempty","TProt",false]],"TTotalSN":[["VRBSNTot","http://www.portalfiscal.inf.br/nfcom vRBSNTot","TDec1302RTC",false],["VIBSSNTot","http://www.portalfiscal.inf.br/nfcom vIBSSNTot,omitempty","TDec1302RTC",false],["VIBSSNtotPendSusp","http://www.portalfiscal.inf.br/nfcom vIBSSNtotPendSusp,omitempty","TDec1302RTC",false],["VCBSSNTot","http://www.portalfiscal.inf.br/nfcom vCBSSNTot,omitempty","TDec1302RTC",false],["VCBSSNtotPendSusp","http://www.portalfiscal.inf.br/nfcom vCBSSNtotPendSusp,omitempty","TDec1302RTC",false]],"TTransfCred":[["VIBS","http://www.portalfiscal.inf.br/nfcom vIBS","TDec1302RTC",false],["VCBS","http://www.portalfiscal.inf.br/nfcom vCBS","TDec1302RTC",false]],"TTribBPe":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false]],"TTribCTe":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false]],"TTribCompraGov":[["PAliqIBSUF","http://www.portalfiscal.inf.br/nfcom pAliqIBSUF","TDec030204RTC",false],["VTribIBSUF","http://www.portalfiscal.inf.br/nfcom vTribIBSUF","TDec1302RTC",false],["PAliqIBSMun","http://www.portalfiscal.inf.br/nfcom pAliqIBSMun","TDec030204RTC",false],["VTribIBSMun","http://www.portalfiscal.inf.br/nfcom vTribIBSMun","TDec1302RTC",false],["PAliqCBS","http://www.portalfiscal.inf.br/nfcom pAliqCBS","TDec030204RTC",false],["VTribCBS","http://www.portalfiscal.inf.br/nfcom vTribCBS","TDec1302RTC",false]],"TTribItemSN":[["NItem","nItem,attr","string",false],["VRBSNItem","http://www.portalfiscal.inf.br/nfcom vRBSNItem","TDec1302RTC",false],["TpRBSN","http://www.portalfiscal.inf.br/nfcom tpRBSN","TRBSN",false],["PIBSSN","http://www.portalfiscal.inf.br/nfcom pIBSSN,omitempty","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/nfcom vIBSSN,omitempty","TDec1302RTC",false],["PCBSSN","http://www.portalfiscal.inf.br/nfcom pCBSSN,omitempty","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/nfcom vCBSSN,omitempty","TDec1302RTC",false],["VIBSPendSusp","http://www.portalfiscal.inf.br/nfcom vIBSPendSusp,omitempty","TDec1302RTC",false],["VCBSPendSusp","http://www.portalfiscal.inf.br/nfcom vCBSPendSusp,omitempty","TDec1302RTC",false]],"TTribNF3e":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFAg":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFCe":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/nfcom gIBSCBSMono,omitempty","TMonofasia",false]],"TTribNFCom":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBS",false],["GTribSN","http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty","TTribSN",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFGas":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false]],"TTribNFe":[["CST","http://www.portalfiscal.inf.br/nfcom CST","TCST",false],["CClassTrib","http://www.portalfiscal.inf.br/nfcom cClassTrib","TcClassTrib",false],["IndDoacao","http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty","TIndDoacao",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty","TCIBSNFe",false],["GIBSCBSMono","http://www.portalfiscal.inf.br/nfcom gIBSCBSMono,omitempty","TMonofasia",false],["GTransfCred","http://www.portalfiscal.inf.br/nfcom gTransfCred,omitempty","TTransfCred",false],["GAjusteCompet","http://www.portalfiscal.inf.br/nfcom gAjusteCompet,omitempty","TAjusteCompet",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty","TEstornoCred",false],["GCredPresOper","http://www.portalfiscal.inf.br/nfcom gCredPresOper,omitempty","TCredPresOper",false],["GCredPresIBSZFM","http://www.portalfiscal.inf.br/nfcom gCredPresIBSZFM,omitempty","TCredPresIBSZFM",false]],"TTribRegular":[["CSTReg","http://www.portalfiscal.inf.br/nfcom CSTReg","TCST",false],["CClassTribReg","http://www.portalfiscal.inf.br/nfcom cClassTribReg","TcClassTrib",false],["PAliqEfetRegIBSUF","http://www.portalfiscal.inf.br/nfcom pAliqEfetRegIBSUF","TDec030204RTC",false],["VTribRegIBSUF","http://www.portalfiscal.inf.br/nfcom vTribRegIBSUF","TDec1302RTC",false],["PAliqEfetRegIBSMun","http://www.portalfiscal.inf.br/nfcom pAliqEfetRegIBSMun","TDec030204RTC",false],["VTribRegIBSMun","http://www.portalfiscal.inf.br/nfcom vTribRegIBSMun","TDec1302RTC",false],["PAliqEfetRegCBS","http://www.portalfiscal.inf.br/nfcom pAliqEfetRegCBS","TDec030204RTC",false],["VTribRegCBS","http://www.portalfiscal.inf.br/nfcom vTribRegCBS","TDec1302RTC",false]],"TTribSN":[["GIBSSN","http://www.portalfiscal.inf.br/nfcom gIBSSN,omitempty","TTribSNGIBSSN",false],["GCBSSN","http://www.portalfiscal.inf.br/nfcom gCBSSN,omitempty","TTribSNGCBSSN",false]],"TTribSNGCBSSN":[["PCBSSN","http://www.portalfiscal.inf.br/nfcom pCBSSN","TDec030204RTC",false],["VCBSSN","http://www.portalfiscal.inf.br/nfcom vCBSSN","TDec1302RTC",false]],"TTribSNGIBSSN":[["PIBSSN","http://www.portalfiscal.inf.br/nfcom pIBSSN","TDec030204RTC",false],["VIBSSN","http://www.portalfiscal.inf.br/nfcom vIBSSN","TDec1302RTC",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
