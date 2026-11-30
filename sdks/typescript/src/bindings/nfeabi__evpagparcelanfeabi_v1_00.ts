export interface RawElement { XmlName: string; Attrs: ReadonlyArray<XmlAttribute>; InnerXML: string }
export interface XmlAttribute { Name: string; Value: string }
export interface TAdquirApropCredInd {
    NAdquir: TSeq1a99;
    CNPJ?: TCNPJ;
    CPF?: TCPF;
    XNome: TNome;
    PParticip: TDec0304;
}
export type TAmb = string;
export type TCOrgaoIBGE = string;
export type TCSTIBSCBS = string;
export type TChDFe = string;
export type TChNFeABI = string;
export type TCNPJ = string;
export type TCNPJOpc = string;
export type TCNPJVar = string;
export type TCodMunIBGE = string;
export type TCodUFIBGE = string;
export type TCodUFIBGEEX = string;
export type TCPF = string;
export type TCPFVar = string;
export type TData = string;
export type TDate = string;
export type TDateTimeUTC = string;
export type TDec0302 = string;
export type TDec0302Opc = string;
export type TDec03020303 = string;
export type TDec030204 = string;
export type TDec0302a04 = string;
export type TDec0302a04Max100 = string;
export type TDec0302a04Opc = string;
export type TDec0303 = string;
export type TDec0303Opc = string;
export type TDec0304 = string;
export type TDec04020408 = string;
export type TDec0503 = string;
export type TDec0702 = string;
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
export type TEmail = string;
export interface TEndereco {
    XLgr: string;
    Nro: string;
    XCpl?: string;
    XBairro?: string;
    CMun: string;
    XMun: string;
    UF: string;
    CEP?: string;
    CPais?: string;
    XPais?: string;
    Fone?: string;
}
export interface TEventoInfEventoDetEvento {
    VersaoEvento: TVerEvento;
    Any: ReadonlyArray<RawElement>;
}
export interface TEventoInfEvento {
    ID: string;
    COrgao: string;
    TpAmb: string;
    CNPJ?: TCNPJ;
    CPF?: TCPF;
    ChNFeABI: string;
    DhEvento: string;
    TpEvento: string;
    NSeqEvento: string;
    VerEvento: TVerEvento;
    DetEvento: TEventoInfEventoDetEvento;
}
export interface TEvento {
    Versao: TVerEvento;
    InfEvento: TEventoInfEvento;
    Signature: SignatureType;
}
export interface TGCBS {
    PCBS: TDec0304;
    GRed: TGRed;
    VCBS: TDec1302;
}
export interface TGCBSTransic {
    PCBS: TDec0304;
    VCBS: TDec1302;
}
export interface TGCompraGov {
    TpEnteGov: string;
    PRedutor: TDec030204;
    TpOperGov: string;
}
export interface TGEstornoCred {
    VIBSEstCred: TDec1302;
    VCBSEstCred: TDec1302;
}
export interface TGExigSusp {
    TpSusp: string;
    NProcesso: string;
}
export interface TGIBSCBS {
    GInfPagAntecip?: TGInfPagAntecip;
    VOperacIndiv?: TDec1302;
    VTornaIndiv?: TDec1302;
    VRedAjusteIndiv?: TDec1302;
    VRedSocialIndiv?: TDec1302;
    VBC: TDec1302;
    GIBSUF: TGIBSUF;
    GIBSMun: TGIBSMun;
    GCBS: TGCBS;
    GTribCompraGov?: TGTribCompraGov;
}
export interface TGIBSCBSEventoPagParcela {
    VOperacIndiv?: TDec1302;
    VRedAjusteIndiv?: TDec1302;
    VRedSocialIndiv?: TDec1302;
    VBC: TDec1302;
    GIBSUF: TGIBSUF;
    GIBSMun: TGIBSMun;
    GCBS: TGCBS;
    GTribCompraGov?: TGTribCompraGov;
}
export interface TGIBSCBSTransic {
    CNPJIncImob: TCNPJ;
    DtRecUni?: TDate;
    VRecRecebRET: TDec1302;
    VRecFinRET: TDec1302;
    VRecTotal: TDec1302;
    VBC: TDec1302;
    GIBSUF: TGIBSUFTransic;
    GIBSMun: TGIBSMunTransic;
    GCBS: TGCBSTransic;
}
export interface TGIBSMun {
    PIBSMun: TDec0304;
    GRed: TGRed;
    VIBSMun: TDec1302;
}
export interface TGIBSMunTransic {
    PIBSMun: TDec0304;
    VIBSMun: TDec1302;
}
export interface TGIBSUF {
    PIBSUF: TDec0304;
    GRed: TGRed;
    VIBSUF: TDec1302;
}
export interface TGIBSUFTransic {
    PIBSUF: TDec0304;
    VIBSUF: TDec1302;
}
export interface TGInfPagAntecip {
    VPagAntecip: TDec1302;
    DtPagAntecip: TDate;
    IndCNPJempImob: string;
    CNPJempImob?: TCNPJ;
}
export interface TGIntermedCorret {
    NCorretagem: string;
    CNPJ?: TCNPJ;
    CPF?: TCPF;
    XNome: string;
    VCorretagem: TDec1302;
}
export interface TGRed {
    PRedAliq: TDec0304;
    PAliqEfet: TDec0304;
}
export interface TGTribCompraGov {
    PAliqIBSUF: TDec0304;
    VTribIBSUF: TDec1302;
    PAliqIBSMun: TDec0304;
    VTribIBSMun: TDec1302;
    PAliqCBS: TDec0304;
    VTribCBS: TDec1302;
}
export interface TIBSCBS {
    CST: string;
    CClassTrib: string;
    GIBSCBS?: TGIBSCBS;
    GEstornoCred?: TGEstornoCred;
}
export interface TIBSCBSTransic {
    CST: string;
    CClassTrib: string;
    GExigSusp?: TGExigSusp;
    GIBSCBSTransic: TGIBSCBSTransic;
}
export type TIPv4 = string;
export type TIe = string;
export type TIeDest = string;
export type TJust = string;
export type TLatitude = string;
export type TLongitude = string;
export type TMed = string;
export type TModNFeABI = string;
export type TMotivo = string;
export type TNF = string;
export type TNSU = string;
export type TNome = string;
export interface TProcEvento {
    Versao: TVerEvento;
    IpTransmissor?: string;
    NPortaCon?: string;
    DhConexao?: string;
    EventoNFeABI: TEvento;
    RetEventoNFeABI: TRetEvento;
}
export type TProt = string;
export interface TProtNFeABIInfProt {
    ID?: ID;
    TpAmb: TAmb;
    VerAplic: string;
    ChNFeABI: TChNFeABI;
    DhRecbto: TDateTimeUTC;
    NProt?: TProt;
    DigVal?: DigestValueType;
    CStat: string;
    XMotivo: string;
}
export interface TProtNFeABI {
    Versao: TVerNFeABI;
    InfProt: TProtNFeABIInfProt;
    Signature?: SignatureType;
}
export type TRec = string;
export interface TRetEventoInfEvento {
    ID?: string;
    TpAmb: string;
    VerAplic: string;
    COrgao: string;
    CStat: string;
    XMotivo: string;
    ChNFeABI?: string;
    TpEvento?: string;
    XEvento?: string;
    NSeqEvento?: string;
    DhRegEvento?: string;
    NProt?: TProt;
}
export interface TRetEvento {
    Versao: TVerEvento;
    InfEvento: TRetEventoInfEvento;
    Signature?: SignatureType;
}
export interface TRetNFeABI {
    Versao: TVerNFeABI;
    TpAmb: TAmb;
    VerAplic: string;
    CStat: string;
    XMotivo: string;
    CUF: TCodUFIBGE;
    DhRecbto: TDateTimeUTC;
    ProtNFeABI?: TProtNFeABI;
}
export type TSeq1a99 = string;
export type TSerie = string;
export type TServ = string;
export type TStat = string;
export type TString = string;
export type TUF = string;
export type TUFSemEX = string;
export type TVerAplic = string;
export type TVerEvento = string;
export type TVerNFeABI = string;
export type Tano = string;
export type TcClassTribIBSCBS = string;
export type TtpEventoPagParcela = string;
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
export type String = string;
export interface EvPagParcelaNFeABIContent {
    Versao: TVerEvento;
    DescEvento: string;
    CdEventoPag: string;
    VParcela?: TDec1302;
    VAcrescimos?: TDec1302;
    VTotalParcela?: TDec1302;
    VOrigParcela?: TDec1302;
    VAcrescParcela?: TDec1302;
    DataPag: TData;
    CST: TCSTIBSCBS;
    CClassTrib: TcClassTribIBSCBS;
    GIBSCBS: TGIBSCBSEventoPagParcela;
}
export interface EvPagParcelaNFeABI {
    XMLName: string;
    Content: EvPagParcelaNFeABIContent;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"EvPagParcelaNFeABI":[["XMLName","http://www.portalfiscal.inf.br/nfeabi evPagParcelaNFeABI","string",false],["Content","","EvPagParcelaNFeABIContent",false]],"EvPagParcelaNFeABIContent":[["Versao","versao,attr","TVerEvento",false],["DescEvento","http://www.portalfiscal.inf.br/nfeabi descEvento","string",false],["CdEventoPag","http://www.portalfiscal.inf.br/nfeabi cdEventoPag","string",false],["VParcela","http://www.portalfiscal.inf.br/nfeabi vParcela,omitempty","TDec1302",false],["VAcrescimos","http://www.portalfiscal.inf.br/nfeabi vAcrescimos,omitempty","TDec1302",false],["VTotalParcela","http://www.portalfiscal.inf.br/nfeabi vTotalParcela,omitempty","TDec1302",false],["VOrigParcela","http://www.portalfiscal.inf.br/nfeabi vOrigParcela,omitempty","TDec1302",false],["VAcrescParcela","http://www.portalfiscal.inf.br/nfeabi vAcrescParcela,omitempty","TDec1302",false],["DataPag","http://www.portalfiscal.inf.br/nfeabi dataPag","TData",false],["CST","http://www.portalfiscal.inf.br/nfeabi CST","TCSTIBSCBS",false],["CClassTrib","http://www.portalfiscal.inf.br/nfeabi cClassTrib","TcClassTribIBSCBS",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfeabi gIBSCBS","TGIBSCBSEventoPagParcela",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TAdquirApropCredInd":[["NAdquir","nAdquir,attr","TSeq1a99",false],["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfeabi CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfeabi xNome","TNome",false],["PParticip","http://www.portalfiscal.inf.br/nfeabi pParticip","TDec0304",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/nfeabi xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfeabi nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfeabi xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfeabi xBairro,omitempty","string",false],["CMun","http://www.portalfiscal.inf.br/nfeabi cMun","string",false],["XMun","http://www.portalfiscal.inf.br/nfeabi xMun","string",false],["UF","http://www.portalfiscal.inf.br/nfeabi UF","string",false],["CEP","http://www.portalfiscal.inf.br/nfeabi CEP,omitempty","string",false],["CPais","http://www.portalfiscal.inf.br/nfeabi cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/nfeabi xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/nfeabi fone,omitempty","string",false]],"TEvento":[["Versao","versao,attr","TVerEvento",false],["InfEvento","http://www.portalfiscal.inf.br/nfeabi infEvento","TEventoInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TEventoInfEvento":[["ID","Id,attr","string",false],["COrgao","http://www.portalfiscal.inf.br/nfeabi cOrgao","string",false],["TpAmb","http://www.portalfiscal.inf.br/nfeabi tpAmb","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfeabi CPF,omitempty","TCPF",false],["ChNFeABI","http://www.portalfiscal.inf.br/nfeabi chNFeABI","string",false],["DhEvento","http://www.portalfiscal.inf.br/nfeabi dhEvento","string",false],["TpEvento","http://www.portalfiscal.inf.br/nfeabi tpEvento","string",false],["NSeqEvento","http://www.portalfiscal.inf.br/nfeabi nSeqEvento","string",false],["VerEvento","http://www.portalfiscal.inf.br/nfeabi verEvento","TVerEvento",false],["DetEvento","http://www.portalfiscal.inf.br/nfeabi detEvento","TEventoInfEventoDetEvento",false]],"TEventoInfEventoDetEvento":[["VersaoEvento","versaoEvento,attr","TVerEvento",false],["Any",",any","RawElement",true]],"TGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfeabi pCBS","TDec0304",false],["GRed","http://www.portalfiscal.inf.br/nfeabi gRed","TGRed",false],["VCBS","http://www.portalfiscal.inf.br/nfeabi vCBS","TDec1302",false]],"TGCBSTransic":[["PCBS","http://www.portalfiscal.inf.br/nfeabi pCBS","TDec0304",false],["VCBS","http://www.portalfiscal.inf.br/nfeabi vCBS","TDec1302",false]],"TGCompraGov":[["TpEnteGov","http://www.portalfiscal.inf.br/nfeabi tpEnteGov","string",false],["PRedutor","http://www.portalfiscal.inf.br/nfeabi pRedutor","TDec030204",false],["TpOperGov","http://www.portalfiscal.inf.br/nfeabi tpOperGov","string",false]],"TGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfeabi vIBSEstCred","TDec1302",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfeabi vCBSEstCred","TDec1302",false]],"TGExigSusp":[["TpSusp","http://www.portalfiscal.inf.br/nfeabi tpSusp","string",false],["NProcesso","http://www.portalfiscal.inf.br/nfeabi nProcesso","string",false]],"TGIBSCBS":[["GInfPagAntecip","http://www.portalfiscal.inf.br/nfeabi gInfPagAntecip,omitempty","TGInfPagAntecip",false],["VOperacIndiv","http://www.portalfiscal.inf.br/nfeabi vOperacIndiv,omitempty","TDec1302",false],["VTornaIndiv","http://www.portalfiscal.inf.br/nfeabi vTornaIndiv,omitempty","TDec1302",false],["VRedAjusteIndiv","http://www.portalfiscal.inf.br/nfeabi vRedAjusteIndiv,omitempty","TDec1302",false],["VRedSocialIndiv","http://www.portalfiscal.inf.br/nfeabi vRedSocialIndiv,omitempty","TDec1302",false],["VBC","http://www.portalfiscal.inf.br/nfeabi vBC","TDec1302",false],["GIBSUF","http://www.portalfiscal.inf.br/nfeabi gIBSUF","TGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfeabi gIBSMun","TGIBSMun",false],["GCBS","http://www.portalfiscal.inf.br/nfeabi gCBS","TGCBS",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfeabi gTribCompraGov,omitempty","TGTribCompraGov",false]],"TGIBSCBSEventoPagParcela":[["VOperacIndiv","http://www.portalfiscal.inf.br/nfeabi vOperacIndiv,omitempty","TDec1302",false],["VRedAjusteIndiv","http://www.portalfiscal.inf.br/nfeabi vRedAjusteIndiv,omitempty","TDec1302",false],["VRedSocialIndiv","http://www.portalfiscal.inf.br/nfeabi vRedSocialIndiv,omitempty","TDec1302",false],["VBC","http://www.portalfiscal.inf.br/nfeabi vBC","TDec1302",false],["GIBSUF","http://www.portalfiscal.inf.br/nfeabi gIBSUF","TGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfeabi gIBSMun","TGIBSMun",false],["GCBS","http://www.portalfiscal.inf.br/nfeabi gCBS","TGCBS",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfeabi gTribCompraGov,omitempty","TGTribCompraGov",false]],"TGIBSCBSTransic":[["CNPJIncImob","http://www.portalfiscal.inf.br/nfeabi CNPJIncImob","TCNPJ",false],["DtRecUni","http://www.portalfiscal.inf.br/nfeabi dtRecUni,omitempty","TDate",false],["VRecRecebRET","http://www.portalfiscal.inf.br/nfeabi vRecRecebRET","TDec1302",false],["VRecFinRET","http://www.portalfiscal.inf.br/nfeabi vRecFinRET","TDec1302",false],["VRecTotal","http://www.portalfiscal.inf.br/nfeabi vRecTotal","TDec1302",false],["VBC","http://www.portalfiscal.inf.br/nfeabi vBC","TDec1302",false],["GIBSUF","http://www.portalfiscal.inf.br/nfeabi gIBSUF","TGIBSUFTransic",false],["GIBSMun","http://www.portalfiscal.inf.br/nfeabi gIBSMun","TGIBSMunTransic",false],["GCBS","http://www.portalfiscal.inf.br/nfeabi gCBS","TGCBSTransic",false]],"TGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfeabi pIBSMun","TDec0304",false],["GRed","http://www.portalfiscal.inf.br/nfeabi gRed","TGRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfeabi vIBSMun","TDec1302",false]],"TGIBSMunTransic":[["PIBSMun","http://www.portalfiscal.inf.br/nfeabi pIBSMun","TDec0304",false],["VIBSMun","http://www.portalfiscal.inf.br/nfeabi vIBSMun","TDec1302",false]],"TGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfeabi pIBSUF","TDec0304",false],["GRed","http://www.portalfiscal.inf.br/nfeabi gRed","TGRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfeabi vIBSUF","TDec1302",false]],"TGIBSUFTransic":[["PIBSUF","http://www.portalfiscal.inf.br/nfeabi pIBSUF","TDec0304",false],["VIBSUF","http://www.portalfiscal.inf.br/nfeabi vIBSUF","TDec1302",false]],"TGInfPagAntecip":[["VPagAntecip","http://www.portalfiscal.inf.br/nfeabi vPagAntecip","TDec1302",false],["DtPagAntecip","http://www.portalfiscal.inf.br/nfeabi dtPagAntecip","TDate",false],["IndCNPJempImob","http://www.portalfiscal.inf.br/nfeabi indCNPJempImob","string",false],["CNPJempImob","http://www.portalfiscal.inf.br/nfeabi CNPJempImob,omitempty","TCNPJ",false]],"TGIntermedCorret":[["NCorretagem","nCorretagem,attr","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfeabi CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfeabi xNome","string",false],["VCorretagem","http://www.portalfiscal.inf.br/nfeabi vCorretagem","TDec1302",false]],"TGRed":[["PRedAliq","http://www.portalfiscal.inf.br/nfeabi pRedAliq","TDec0304",false],["PAliqEfet","http://www.portalfiscal.inf.br/nfeabi pAliqEfet","TDec0304",false]],"TGTribCompraGov":[["PAliqIBSUF","http://www.portalfiscal.inf.br/nfeabi pAliqIBSUF","TDec0304",false],["VTribIBSUF","http://www.portalfiscal.inf.br/nfeabi vTribIBSUF","TDec1302",false],["PAliqIBSMun","http://www.portalfiscal.inf.br/nfeabi pAliqIBSMun","TDec0304",false],["VTribIBSMun","http://www.portalfiscal.inf.br/nfeabi vTribIBSMun","TDec1302",false],["PAliqCBS","http://www.portalfiscal.inf.br/nfeabi pAliqCBS","TDec0304",false],["VTribCBS","http://www.portalfiscal.inf.br/nfeabi vTribCBS","TDec1302",false]],"TIBSCBS":[["CST","http://www.portalfiscal.inf.br/nfeabi CST","string",false],["CClassTrib","http://www.portalfiscal.inf.br/nfeabi cClassTrib","string",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfeabi gIBSCBS,omitempty","TGIBSCBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfeabi gEstornoCred,omitempty","TGEstornoCred",false]],"TIBSCBSTransic":[["CST","http://www.portalfiscal.inf.br/nfeabi CST","string",false],["CClassTrib","http://www.portalfiscal.inf.br/nfeabi cClassTrib","string",false],["GExigSusp","http://www.portalfiscal.inf.br/nfeabi gExigSusp,omitempty","TGExigSusp",false],["GIBSCBSTransic","http://www.portalfiscal.inf.br/nfeabi gIBSCBSTransic","TGIBSCBSTransic",false]],"TProcEvento":[["Versao","versao,attr","TVerEvento",false],["IpTransmissor","ipTransmissor,attr,omitempty","string",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","string",false],["EventoNFeABI","http://www.portalfiscal.inf.br/nfeabi eventoNFeABI","TEvento",false],["RetEventoNFeABI","http://www.portalfiscal.inf.br/nfeabi retEventoNFeABI","TRetEvento",false]],"TProtNFeABI":[["Versao","versao,attr","TVerNFeABI",false],["InfProt","http://www.portalfiscal.inf.br/nfeabi infProt","TProtNFeABIInfProt",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtNFeABIInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/nfeabi tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nfeabi verAplic","string",false],["ChNFeABI","http://www.portalfiscal.inf.br/nfeabi chNFeABI","TChNFeABI",false],["DhRecbto","http://www.portalfiscal.inf.br/nfeabi dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/nfeabi nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/nfeabi digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/nfeabi cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/nfeabi xMotivo","string",false]],"TRetEvento":[["Versao","versao,attr","TVerEvento",false],["InfEvento","http://www.portalfiscal.inf.br/nfeabi infEvento","TRetEventoInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TRetEventoInfEvento":[["ID","http://www.portalfiscal.inf.br/nfeabi Id,omitempty","string",false],["TpAmb","http://www.portalfiscal.inf.br/nfeabi tpAmb","string",false],["VerAplic","http://www.portalfiscal.inf.br/nfeabi verAplic","string",false],["COrgao","http://www.portalfiscal.inf.br/nfeabi cOrgao","string",false],["CStat","http://www.portalfiscal.inf.br/nfeabi cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/nfeabi xMotivo","string",false],["ChNFeABI","http://www.portalfiscal.inf.br/nfeabi chNFeABI,omitempty","string",false],["TpEvento","http://www.portalfiscal.inf.br/nfeabi tpEvento,omitempty","string",false],["XEvento","http://www.portalfiscal.inf.br/nfeabi xEvento,omitempty","string",false],["NSeqEvento","http://www.portalfiscal.inf.br/nfeabi nSeqEvento,omitempty","string",false],["DhRegEvento","http://www.portalfiscal.inf.br/nfeabi dhRegEvento,omitempty","string",false],["NProt","http://www.portalfiscal.inf.br/nfeabi nProt,omitempty","TProt",false]],"TRetNFeABI":[["Versao","versao,attr","TVerNFeABI",false],["TpAmb","http://www.portalfiscal.inf.br/nfeabi tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nfeabi verAplic","string",false],["CStat","http://www.portalfiscal.inf.br/nfeabi cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/nfeabi xMotivo","string",false],["CUF","http://www.portalfiscal.inf.br/nfeabi cUF","TCodUFIBGE",false],["DhRecbto","http://www.portalfiscal.inf.br/nfeabi dhRecbto","TDateTimeUTC",false],["ProtNFeABI","http://www.portalfiscal.inf.br/nfeabi protNFeABI,omitempty","TProtNFeABI",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
