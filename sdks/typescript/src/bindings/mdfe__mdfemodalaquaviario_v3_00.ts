export interface RawElement { XmlName: string; Attrs: ReadonlyArray<XmlAttribute>; InnerXML: string }
export interface XmlAttribute { Name: string; Value: string }
export type TAmb = string;
export type TCOrgaoIBGE = string;
export type TChCTe = string;
export type TChMDFe = string;
export type TChNFe = string;
export type TCNPJ = string;
export type TCNPJOpc = string;
export type TCodMunIBGE = string;
export type TCodUFIBGE = string;
export type TCodUFIBGEEX = string;
export type TContainer = string;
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
export type TEmail = string;
export type TEmit = string;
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
    Fone?: string;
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
    UF: TUF;
    Fone?: string;
    Email?: TEmail;
}
export interface TEnderFer {
    XLgr: string;
    Nro?: string;
    XCpl?: string;
    XBairro?: string;
    CMun: TCodMunIBGE;
    XMun: string;
    CEP: string;
    UF: TUF;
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
export interface TEnviMDFe {
    Versao: TVerMDe;
    IDLote: TIDLote;
    MDFe: TMDFe;
}
export type TIPv4 = string;
export type TIDLote = string;
export type TIe = string;
export type TIeDest = string;
export type TJust = string;
export type TLatitude = string;
export interface TLocal {
    CMun: TCodMunIBGE;
    XMun: string;
    UF: TUF;
}
export type TLongitude = string;
export interface TMDFeInfMDFeIdeInfMunCarrega {
    CMunCarrega: TCodMunIBGE;
    XMunCarrega: string;
}
export interface TMDFeInfMDFeIdeInfPercurso {
    UFPer: TUF;
}
export interface TMDFeInfMDFeIde {
    CUF: TCodUFIBGE;
    TpAmb: TAmb;
    TpEmit: TEmit;
    TpTransp?: TTransp;
    Mod: TModMD;
    Serie: TSerie;
    NMDF: TNF;
    CMDF: string;
    CDV: string;
    Modal: TModalMD;
    DhEmi: TDateTimeUTC;
    TpEmis: string;
    ProcEmi: string;
    VerProc: string;
    UFIni: TUF;
    UFFim: TUF;
    InfMunCarrega: ReadonlyArray<TMDFeInfMDFeIdeInfMunCarrega>;
    InfPercurso: ReadonlyArray<TMDFeInfMDFeIdeInfPercurso>;
    DhIniViagem?: TDateTimeUTC;
    IndCanalVerde?: string;
    IndCarregaPosterior?: string;
}
export interface TMDFeInfMDFeEmit {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
    IE?: string;
    XNome: string;
    XFant?: string;
    EnderEmit: TEndeEmi;
}
export interface TMDFeInfMDFeInfModal {
    VersaoModal: string;
    Any: ReadonlyArray<RawElement>;
}
export interface TMDFeInfMDFeInfDocInfMunDescargaInfCTePeri {
    NONU: string;
    XNomeAE?: string;
    XClaRisco?: string;
    GrEmb?: string;
    QTotProd: string;
    QVolTipo?: string;
}
export interface TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfEntregaParcial {
    QtdTotal: TDec1104;
    QtdParcial: TDec1104;
}
export interface TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfNFePrestParcial {
    ChNFe: TChCTe;
}
export interface TMDFeInfMDFeInfDocInfMunDescargaInfCTe {
    ChCTe: TChCTe;
    SegCodBarra?: TSegCodBarra;
    IndReentrega?: string;
    InfUnidTransp: ReadonlyArray<TUnidadeTransp>;
    Peri: ReadonlyArray<TMDFeInfMDFeInfDocInfMunDescargaInfCTePeri>;
    InfEntregaParcial?: TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfEntregaParcial;
    IndPrestacaoParcial?: string;
    InfNFePrestParcial: ReadonlyArray<TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfNFePrestParcial>;
}
export interface TMDFeInfMDFeInfDocInfMunDescargaInfNFePeri {
    NONU: string;
    XNomeAE?: string;
    XClaRisco?: string;
    GrEmb?: string;
    QTotProd: string;
    QVolTipo?: string;
}
export interface TMDFeInfMDFeInfDocInfMunDescargaInfNFe {
    ChNFe: TChNFe;
    SegCodBarra?: TSegCodBarra;
    IndReentrega?: string;
    InfUnidTransp: ReadonlyArray<TUnidadeTransp>;
    Peri: ReadonlyArray<TMDFeInfMDFeInfDocInfMunDescargaInfNFePeri>;
}
export interface TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTranspPeri {
    NONU: string;
    XNomeAE?: string;
    XClaRisco?: string;
    GrEmb?: string;
    QTotProd: string;
    QVolTipo?: string;
}
export interface TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTransp {
    ChMDFe: TChNFe;
    IndReentrega?: string;
    InfUnidTransp: ReadonlyArray<TUnidadeTransp>;
    Peri: ReadonlyArray<TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTranspPeri>;
}
export interface TMDFeInfMDFeInfDocInfMunDescarga {
    CMunDescarga: TCodMunIBGE;
    XMunDescarga: string;
    InfCTe: ReadonlyArray<TMDFeInfMDFeInfDocInfMunDescargaInfCTe>;
    InfNFe: ReadonlyArray<TMDFeInfMDFeInfDocInfMunDescargaInfNFe>;
    InfMDFeTransp: ReadonlyArray<TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTransp>;
}
export interface TMDFeInfMDFeInfDoc {
    InfMunDescarga: ReadonlyArray<TMDFeInfMDFeInfDocInfMunDescarga>;
}
export interface TMDFeInfMDFeSegInfResp {
    RespSeg: string;
    CNPJ?: TCNPJ;
    CPF?: TCPF;
}
export interface TMDFeInfMDFeSegInfSeg {
    XSeg: string;
    CNPJ: TCNPJOpc;
}
export interface TMDFeInfMDFeSeg {
    InfResp: TMDFeInfMDFeSegInfResp;
    InfSeg?: TMDFeInfMDFeSegInfSeg;
    NApol?: string;
    NAver: ReadonlyArray<string>;
}
export interface TMDFeInfMDFeProdPredInfLotacaoInfLocalCarrega {
    CEP?: string;
    Latitude?: TLatitude;
    Longitude?: TLongitude;
}
export interface TMDFeInfMDFeProdPredInfLotacaoInfLocalDescarrega {
    CEP?: string;
    Latitude?: TLatitude;
    Longitude?: TLongitude;
}
export interface TMDFeInfMDFeProdPredInfLotacao {
    InfLocalCarrega: TMDFeInfMDFeProdPredInfLotacaoInfLocalCarrega;
    InfLocalDescarrega: TMDFeInfMDFeProdPredInfLotacaoInfLocalDescarrega;
}
export interface TMDFeInfMDFeProdPred {
    TpCarga: string;
    XProd: string;
    CEAN?: string;
    NCM?: string;
    InfLotacao?: TMDFeInfMDFeProdPredInfLotacao;
}
export interface TMDFeInfMDFeTot {
    QCTe?: string;
    QNFe?: string;
    QMDFe?: string;
    VCarga: TDec1302;
    CUnid: string;
    QCarga: TDec1104;
}
export interface TMDFeInfMDFeLacres {
    NLacre: string;
}
export interface TMDFeInfMDFeAutXML {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
}
export interface TMDFeInfMDFeInfAdic {
    InfAdFisco?: string;
    InfCpl?: string;
}
export interface TMDFeInfMDFeInfSolicNFF {
    XSolic: string;
}
export interface TMDFeInfMDFeInfPAAPAASignature {
    SignatureValue: Base64Binary;
    RSAKeyValue: TRSAKeyValueType;
}
export interface TMDFeInfMDFeInfPAA {
    CNPJPAA: TCNPJ;
    PAASignature: TMDFeInfMDFeInfPAAPAASignature;
}
export interface TMDFeInfMDFe {
    Versao: TVerMDe;
    ID: string;
    Ide: TMDFeInfMDFeIde;
    Emit: TMDFeInfMDFeEmit;
    InfModal: TMDFeInfMDFeInfModal;
    InfDoc: TMDFeInfMDFeInfDoc;
    Seg: ReadonlyArray<TMDFeInfMDFeSeg>;
    ProdPred?: TMDFeInfMDFeProdPred;
    Tot: TMDFeInfMDFeTot;
    Lacres: ReadonlyArray<TMDFeInfMDFeLacres>;
    AutXML: ReadonlyArray<TMDFeInfMDFeAutXML>;
    InfAdic?: TMDFeInfMDFeInfAdic;
    InfRespTec?: TRespTec;
    InfSolicNFF?: TMDFeInfMDFeInfSolicNFF;
    InfPAA?: TMDFeInfMDFeInfPAA;
}
export interface TMDFeInfMDFeSupl {
    QRCodMDFe: string;
}
export interface TMDFe {
    InfMDFe: TMDFeInfMDFe;
    InfMDFeSupl?: TMDFeInfMDFeSupl;
    Signature: SignatureType;
}
export type TMed = string;
export type TModDoc = string;
export type TModMD = string;
export type TModalMD = string;
export type TMotivo = string;
export type TNF = string;
export interface TNFeNFInfNFe {
    ChNFe: TChNFe;
    PIN?: TPIN;
}
export interface TNFeNFInfNFEmi {
    CNPJ: TCNPJ;
    XNome: string;
    UF: TUF;
}
export interface TNFeNFInfNFDest {
    CNPJ?: TCNPJOpc;
    CPF?: TCPF;
    XNome: string;
    UF: TUF;
}
export interface TNFeNFInfNF {
    Emi: TNFeNFInfNFEmi;
    Dest: TNFeNFInfNFDest;
    Serie: string;
    NNF: string;
    DEmi: TData;
    VNF: TDec1302;
    PIN?: TPIN;
}
export interface TNFeNF {
    InfNFe?: TNFeNFInfNFe;
    InfNF?: TNFeNFInfNF;
}
export type TNSU = string;
export type TPIN = string;
export type TPlaca = string;
export type TProcEmi = string;
export type TProt = string;
export interface TProtMDFeInfProt {
    ID?: ID;
    TpAmb: TAmb;
    VerAplic: TVerAplic;
    ChMDFe: TChMDFe;
    DhRecbto: TDateTimeUTC;
    NProt?: TProt;
    DigVal?: DigestValueType;
    CStat: string;
    XMotivo: TMotivo;
}
export interface TProtMDFeInfFisco {
    CMsg: string;
    XMsg: TMotivo;
}
export interface TProtMDFe {
    Versao: TVerMDe;
    InfProt: TProtMDFeInfProt;
    InfFisco?: TProtMDFeInfFisco;
    Signature?: SignatureType;
}
export interface TRSAKeyValueType {
    Modulus: Base64Binary;
    Exponent: Base64Binary;
}
export type TRec = string;
export interface TRespTec {
    CNPJ: TCNPJ;
    XContato: string;
    Email: TEmail;
    Fone: string;
    IDCSRT?: string;
    HashCSRT?: string;
}
export interface TRetEnviMDFeInfRec {
    NRec: TRec;
    DhRecbto: DateTime;
    TMed: string;
}
export interface TRetEnviMDFe {
    Versao: TVerMDe;
    TpAmb: RawElement;
    CUF: TCodUFIBGE;
    VerAplic: TVerAplic;
    CStat: TStat;
    XMotivo: TMotivo;
    InfRec?: TRetEnviMDFeInfRec;
}
export interface TRetMDFe {
    Versao: TVerMDe;
    TpAmb: RawElement;
    CUF: TCodUFIBGE;
    VerAplic: TVerAplic;
    CStat: TStat;
    XMotivo: TMotivo;
    ProtMDFe?: TProtMDFe;
}
export type TSegCodBarra = string;
export type TSerie = string;
export type TServ = string;
export type TStat = string;
export type TString = string;
export type TTime = string;
export type TTransp = string;
export type TUF = string;
export interface TUnidCargaLacUnidCarga {
    NLacre: string;
}
export interface TUnidCarga {
    TpUnidCarga: TtipoUnidCarga;
    IDUnidCarga: TContainer;
    LacUnidCarga: ReadonlyArray<TUnidCargaLacUnidCarga>;
    QtdRat?: string;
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
export type TVerMDe = string;
export type Tano = string;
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
export type DateTime = string;
export type Integer = string;
export type String = string;
export interface AquavContentInfTermCarreg {
    CTermCarreg: string;
    XTermCarreg: string;
}
export interface AquavContentInfTermDescarreg {
    CTermDescarreg: string;
    XTermDescarreg: string;
}
export interface AquavContentInfEmbComb {
    CEmbComb: string;
    XBalsa: string;
}
export interface AquavContentInfUnidCargaVazia {
    IDUnidCargaVazia: TContainer;
    TpUnidCargaVazia: string;
}
export interface AquavContentInfUnidTranspVazia {
    IDUnidTranspVazia: TContainer;
    TpUnidTranspVazia: string;
}
export interface AquavContent {
    Irin: string;
    TpEmb: string;
    CEmbar: string;
    XEmbar: string;
    NViag: string;
    CPrtEmb: string;
    CPrtDest: string;
    PrtTrans?: string;
    TpNav?: string;
    InfTermCarreg: ReadonlyArray<AquavContentInfTermCarreg>;
    InfTermDescarreg: ReadonlyArray<AquavContentInfTermDescarreg>;
    InfEmbComb: ReadonlyArray<AquavContentInfEmbComb>;
    InfUnidCargaVazia: ReadonlyArray<AquavContentInfUnidCargaVazia>;
    InfUnidTranspVazia: ReadonlyArray<AquavContentInfUnidTranspVazia>;
    MMSI?: string;
}
export interface Aquav {
    XMLName: string;
    Content: AquavContent;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"Aquav":[["XMLName","http://www.portalfiscal.inf.br/mdfe aquav","string",false],["Content","","AquavContent",false]],"AquavContent":[["Irin","http://www.portalfiscal.inf.br/mdfe irin","string",false],["TpEmb","http://www.portalfiscal.inf.br/mdfe tpEmb","string",false],["CEmbar","http://www.portalfiscal.inf.br/mdfe cEmbar","string",false],["XEmbar","http://www.portalfiscal.inf.br/mdfe xEmbar","string",false],["NViag","http://www.portalfiscal.inf.br/mdfe nViag","string",false],["CPrtEmb","http://www.portalfiscal.inf.br/mdfe cPrtEmb","string",false],["CPrtDest","http://www.portalfiscal.inf.br/mdfe cPrtDest","string",false],["PrtTrans","http://www.portalfiscal.inf.br/mdfe prtTrans,omitempty","string",false],["TpNav","http://www.portalfiscal.inf.br/mdfe tpNav,omitempty","string",false],["InfTermCarreg","http://www.portalfiscal.inf.br/mdfe infTermCarreg,omitempty","AquavContentInfTermCarreg",true],["InfTermDescarreg","http://www.portalfiscal.inf.br/mdfe infTermDescarreg,omitempty","AquavContentInfTermDescarreg",true],["InfEmbComb","http://www.portalfiscal.inf.br/mdfe infEmbComb,omitempty","AquavContentInfEmbComb",true],["InfUnidCargaVazia","http://www.portalfiscal.inf.br/mdfe infUnidCargaVazia,omitempty","AquavContentInfUnidCargaVazia",true],["InfUnidTranspVazia","http://www.portalfiscal.inf.br/mdfe infUnidTranspVazia,omitempty","AquavContentInfUnidTranspVazia",true],["MMSI","http://www.portalfiscal.inf.br/mdfe MMSI,omitempty","string",false]],"AquavContentInfEmbComb":[["CEmbComb","http://www.portalfiscal.inf.br/mdfe cEmbComb","string",false],["XBalsa","http://www.portalfiscal.inf.br/mdfe xBalsa","string",false]],"AquavContentInfTermCarreg":[["CTermCarreg","http://www.portalfiscal.inf.br/mdfe cTermCarreg","string",false],["XTermCarreg","http://www.portalfiscal.inf.br/mdfe xTermCarreg","string",false]],"AquavContentInfTermDescarreg":[["CTermDescarreg","http://www.portalfiscal.inf.br/mdfe cTermDescarreg","string",false],["XTermDescarreg","http://www.portalfiscal.inf.br/mdfe xTermDescarreg","string",false]],"AquavContentInfUnidCargaVazia":[["IDUnidCargaVazia","http://www.portalfiscal.inf.br/mdfe idUnidCargaVazia","TContainer",false],["TpUnidCargaVazia","http://www.portalfiscal.inf.br/mdfe tpUnidCargaVazia","string",false]],"AquavContentInfUnidTranspVazia":[["IDUnidTranspVazia","http://www.portalfiscal.inf.br/mdfe idUnidTranspVazia","TContainer",false],["TpUnidTranspVazia","http://www.portalfiscal.inf.br/mdfe tpUnidTranspVazia","string",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TEndOrg":[["XLgr","http://www.portalfiscal.inf.br/mdfe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/mdfe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/mdfe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/mdfe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/mdfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/mdfe xMun","string",false],["CEP","http://www.portalfiscal.inf.br/mdfe CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/mdfe cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/mdfe xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/mdfe fone,omitempty","string",false]],"TEndReEnt":[["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/mdfe xNome","string",false],["XLgr","http://www.portalfiscal.inf.br/mdfe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/mdfe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/mdfe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/mdfe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/mdfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/mdfe xMun","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF","TUF",false]],"TEndeEmi":[["XLgr","http://www.portalfiscal.inf.br/mdfe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/mdfe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/mdfe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/mdfe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/mdfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/mdfe xMun","string",false],["CEP","http://www.portalfiscal.inf.br/mdfe CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF","TUF",false],["Fone","http://www.portalfiscal.inf.br/mdfe fone,omitempty","string",false],["Email","http://www.portalfiscal.inf.br/mdfe email,omitempty","TEmail",false]],"TEnderFer":[["XLgr","http://www.portalfiscal.inf.br/mdfe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/mdfe nro,omitempty","string",false],["XCpl","http://www.portalfiscal.inf.br/mdfe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/mdfe xBairro,omitempty","string",false],["CMun","http://www.portalfiscal.inf.br/mdfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/mdfe xMun","string",false],["CEP","http://www.portalfiscal.inf.br/mdfe CEP","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF","TUF",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/mdfe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/mdfe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/mdfe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/mdfe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/mdfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/mdfe xMun","string",false],["CEP","http://www.portalfiscal.inf.br/mdfe CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF","TUF",false],["CPais","http://www.portalfiscal.inf.br/mdfe cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/mdfe xPais,omitempty","string",false]],"TEndernac":[["XLgr","http://www.portalfiscal.inf.br/mdfe xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/mdfe nro","string",false],["XCpl","http://www.portalfiscal.inf.br/mdfe xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/mdfe xBairro","string",false],["CMun","http://www.portalfiscal.inf.br/mdfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/mdfe xMun","string",false],["CEP","http://www.portalfiscal.inf.br/mdfe CEP,omitempty","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF","TUF",false]],"TEnviMDFe":[["Versao","versao,attr","TVerMDe",false],["IDLote","http://www.portalfiscal.inf.br/mdfe idLote","TIDLote",false],["MDFe","http://www.portalfiscal.inf.br/mdfe MDFe","TMDFe",false]],"TLocal":[["CMun","http://www.portalfiscal.inf.br/mdfe cMun","TCodMunIBGE",false],["XMun","http://www.portalfiscal.inf.br/mdfe xMun","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF","TUF",false]],"TMDFe":[["InfMDFe","http://www.portalfiscal.inf.br/mdfe infMDFe","TMDFeInfMDFe",false],["InfMDFeSupl","http://www.portalfiscal.inf.br/mdfe infMDFeSupl,omitempty","TMDFeInfMDFeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TMDFeInfMDFe":[["Versao","versao,attr","TVerMDe",false],["ID","Id,attr","string",false],["Ide","http://www.portalfiscal.inf.br/mdfe ide","TMDFeInfMDFeIde",false],["Emit","http://www.portalfiscal.inf.br/mdfe emit","TMDFeInfMDFeEmit",false],["InfModal","http://www.portalfiscal.inf.br/mdfe infModal","TMDFeInfMDFeInfModal",false],["InfDoc","http://www.portalfiscal.inf.br/mdfe infDoc","TMDFeInfMDFeInfDoc",false],["Seg","http://www.portalfiscal.inf.br/mdfe seg,omitempty","TMDFeInfMDFeSeg",true],["ProdPred","http://www.portalfiscal.inf.br/mdfe prodPred,omitempty","TMDFeInfMDFeProdPred",false],["Tot","http://www.portalfiscal.inf.br/mdfe tot","TMDFeInfMDFeTot",false],["Lacres","http://www.portalfiscal.inf.br/mdfe lacres,omitempty","TMDFeInfMDFeLacres",true],["AutXML","http://www.portalfiscal.inf.br/mdfe autXML,omitempty","TMDFeInfMDFeAutXML",true],["InfAdic","http://www.portalfiscal.inf.br/mdfe infAdic,omitempty","TMDFeInfMDFeInfAdic",false],["InfRespTec","http://www.portalfiscal.inf.br/mdfe infRespTec,omitempty","TRespTec",false],["InfSolicNFF","http://www.portalfiscal.inf.br/mdfe infSolicNFF,omitempty","TMDFeInfMDFeInfSolicNFF",false],["InfPAA","http://www.portalfiscal.inf.br/mdfe infPAA,omitempty","TMDFeInfMDFeInfPAA",false]],"TMDFeInfMDFeAutXML":[["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false]],"TMDFeInfMDFeEmit":[["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false],["IE","http://www.portalfiscal.inf.br/mdfe IE,omitempty","string",false],["XNome","http://www.portalfiscal.inf.br/mdfe xNome","string",false],["XFant","http://www.portalfiscal.inf.br/mdfe xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/mdfe enderEmit","TEndeEmi",false]],"TMDFeInfMDFeIde":[["CUF","http://www.portalfiscal.inf.br/mdfe cUF","TCodUFIBGE",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","TAmb",false],["TpEmit","http://www.portalfiscal.inf.br/mdfe tpEmit","TEmit",false],["TpTransp","http://www.portalfiscal.inf.br/mdfe tpTransp,omitempty","TTransp",false],["Mod","http://www.portalfiscal.inf.br/mdfe mod","TModMD",false],["Serie","http://www.portalfiscal.inf.br/mdfe serie","TSerie",false],["NMDF","http://www.portalfiscal.inf.br/mdfe nMDF","TNF",false],["CMDF","http://www.portalfiscal.inf.br/mdfe cMDF","string",false],["CDV","http://www.portalfiscal.inf.br/mdfe cDV","string",false],["Modal","http://www.portalfiscal.inf.br/mdfe modal","TModalMD",false],["DhEmi","http://www.portalfiscal.inf.br/mdfe dhEmi","TDateTimeUTC",false],["TpEmis","http://www.portalfiscal.inf.br/mdfe tpEmis","string",false],["ProcEmi","http://www.portalfiscal.inf.br/mdfe procEmi","string",false],["VerProc","http://www.portalfiscal.inf.br/mdfe verProc","string",false],["UFIni","http://www.portalfiscal.inf.br/mdfe UFIni","TUF",false],["UFFim","http://www.portalfiscal.inf.br/mdfe UFFim","TUF",false],["InfMunCarrega","http://www.portalfiscal.inf.br/mdfe infMunCarrega,omitempty","TMDFeInfMDFeIdeInfMunCarrega",true],["InfPercurso","http://www.portalfiscal.inf.br/mdfe infPercurso,omitempty","TMDFeInfMDFeIdeInfPercurso",true],["DhIniViagem","http://www.portalfiscal.inf.br/mdfe dhIniViagem,omitempty","TDateTimeUTC",false],["IndCanalVerde","http://www.portalfiscal.inf.br/mdfe indCanalVerde,omitempty","string",false],["IndCarregaPosterior","http://www.portalfiscal.inf.br/mdfe indCarregaPosterior,omitempty","string",false]],"TMDFeInfMDFeIdeInfMunCarrega":[["CMunCarrega","http://www.portalfiscal.inf.br/mdfe cMunCarrega","TCodMunIBGE",false],["XMunCarrega","http://www.portalfiscal.inf.br/mdfe xMunCarrega","string",false]],"TMDFeInfMDFeIdeInfPercurso":[["UFPer","http://www.portalfiscal.inf.br/mdfe UFPer","TUF",false]],"TMDFeInfMDFeInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/mdfe infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/mdfe infCpl,omitempty","string",false]],"TMDFeInfMDFeInfDoc":[["InfMunDescarga","http://www.portalfiscal.inf.br/mdfe infMunDescarga,omitempty","TMDFeInfMDFeInfDocInfMunDescarga",true]],"TMDFeInfMDFeInfDocInfMunDescarga":[["CMunDescarga","http://www.portalfiscal.inf.br/mdfe cMunDescarga","TCodMunIBGE",false],["XMunDescarga","http://www.portalfiscal.inf.br/mdfe xMunDescarga","string",false],["InfCTe","http://www.portalfiscal.inf.br/mdfe infCTe,omitempty","TMDFeInfMDFeInfDocInfMunDescargaInfCTe",true],["InfNFe","http://www.portalfiscal.inf.br/mdfe infNFe,omitempty","TMDFeInfMDFeInfDocInfMunDescargaInfNFe",true],["InfMDFeTransp","http://www.portalfiscal.inf.br/mdfe infMDFeTransp,omitempty","TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTransp",true]],"TMDFeInfMDFeInfDocInfMunDescargaInfCTe":[["ChCTe","http://www.portalfiscal.inf.br/mdfe chCTe","TChCTe",false],["SegCodBarra","http://www.portalfiscal.inf.br/mdfe SegCodBarra,omitempty","TSegCodBarra",false],["IndReentrega","http://www.portalfiscal.inf.br/mdfe indReentrega,omitempty","string",false],["InfUnidTransp","http://www.portalfiscal.inf.br/mdfe infUnidTransp,omitempty","TUnidadeTransp",true],["Peri","http://www.portalfiscal.inf.br/mdfe peri,omitempty","TMDFeInfMDFeInfDocInfMunDescargaInfCTePeri",true],["InfEntregaParcial","http://www.portalfiscal.inf.br/mdfe infEntregaParcial,omitempty","TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfEntregaParcial",false],["IndPrestacaoParcial","http://www.portalfiscal.inf.br/mdfe indPrestacaoParcial,omitempty","string",false],["InfNFePrestParcial","http://www.portalfiscal.inf.br/mdfe infNFePrestParcial,omitempty","TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfNFePrestParcial",true]],"TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfEntregaParcial":[["QtdTotal","http://www.portalfiscal.inf.br/mdfe qtdTotal","TDec1104",false],["QtdParcial","http://www.portalfiscal.inf.br/mdfe qtdParcial","TDec1104",false]],"TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfNFePrestParcial":[["ChNFe","http://www.portalfiscal.inf.br/mdfe chNFe","TChCTe",false]],"TMDFeInfMDFeInfDocInfMunDescargaInfCTePeri":[["NONU","http://www.portalfiscal.inf.br/mdfe nONU","string",false],["XNomeAE","http://www.portalfiscal.inf.br/mdfe xNomeAE,omitempty","string",false],["XClaRisco","http://www.portalfiscal.inf.br/mdfe xClaRisco,omitempty","string",false],["GrEmb","http://www.portalfiscal.inf.br/mdfe grEmb,omitempty","string",false],["QTotProd","http://www.portalfiscal.inf.br/mdfe qTotProd","string",false],["QVolTipo","http://www.portalfiscal.inf.br/mdfe qVolTipo,omitempty","string",false]],"TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTransp":[["ChMDFe","http://www.portalfiscal.inf.br/mdfe chMDFe","TChNFe",false],["IndReentrega","http://www.portalfiscal.inf.br/mdfe indReentrega,omitempty","string",false],["InfUnidTransp","http://www.portalfiscal.inf.br/mdfe infUnidTransp,omitempty","TUnidadeTransp",true],["Peri","http://www.portalfiscal.inf.br/mdfe peri,omitempty","TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTranspPeri",true]],"TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTranspPeri":[["NONU","http://www.portalfiscal.inf.br/mdfe nONU","string",false],["XNomeAE","http://www.portalfiscal.inf.br/mdfe xNomeAE,omitempty","string",false],["XClaRisco","http://www.portalfiscal.inf.br/mdfe xClaRisco,omitempty","string",false],["GrEmb","http://www.portalfiscal.inf.br/mdfe grEmb,omitempty","string",false],["QTotProd","http://www.portalfiscal.inf.br/mdfe qTotProd","string",false],["QVolTipo","http://www.portalfiscal.inf.br/mdfe qVolTipo,omitempty","string",false]],"TMDFeInfMDFeInfDocInfMunDescargaInfNFe":[["ChNFe","http://www.portalfiscal.inf.br/mdfe chNFe","TChNFe",false],["SegCodBarra","http://www.portalfiscal.inf.br/mdfe SegCodBarra,omitempty","TSegCodBarra",false],["IndReentrega","http://www.portalfiscal.inf.br/mdfe indReentrega,omitempty","string",false],["InfUnidTransp","http://www.portalfiscal.inf.br/mdfe infUnidTransp,omitempty","TUnidadeTransp",true],["Peri","http://www.portalfiscal.inf.br/mdfe peri,omitempty","TMDFeInfMDFeInfDocInfMunDescargaInfNFePeri",true]],"TMDFeInfMDFeInfDocInfMunDescargaInfNFePeri":[["NONU","http://www.portalfiscal.inf.br/mdfe nONU","string",false],["XNomeAE","http://www.portalfiscal.inf.br/mdfe xNomeAE,omitempty","string",false],["XClaRisco","http://www.portalfiscal.inf.br/mdfe xClaRisco,omitempty","string",false],["GrEmb","http://www.portalfiscal.inf.br/mdfe grEmb,omitempty","string",false],["QTotProd","http://www.portalfiscal.inf.br/mdfe qTotProd","string",false],["QVolTipo","http://www.portalfiscal.inf.br/mdfe qVolTipo,omitempty","string",false]],"TMDFeInfMDFeInfModal":[["VersaoModal","versaoModal,attr","string",false],["Any",",any","RawElement",true]],"TMDFeInfMDFeInfPAA":[["CNPJPAA","http://www.portalfiscal.inf.br/mdfe CNPJPAA","TCNPJ",false],["PAASignature","http://www.portalfiscal.inf.br/mdfe PAASignature","TMDFeInfMDFeInfPAAPAASignature",false]],"TMDFeInfMDFeInfPAAPAASignature":[["SignatureValue","http://www.portalfiscal.inf.br/mdfe SignatureValue","Base64Binary",false],["RSAKeyValue","http://www.portalfiscal.inf.br/mdfe RSAKeyValue","TRSAKeyValueType",false]],"TMDFeInfMDFeInfSolicNFF":[["XSolic","http://www.portalfiscal.inf.br/mdfe xSolic","string",false]],"TMDFeInfMDFeLacres":[["NLacre","http://www.portalfiscal.inf.br/mdfe nLacre","string",false]],"TMDFeInfMDFeProdPred":[["TpCarga","http://www.portalfiscal.inf.br/mdfe tpCarga","string",false],["XProd","http://www.portalfiscal.inf.br/mdfe xProd","string",false],["CEAN","http://www.portalfiscal.inf.br/mdfe cEAN,omitempty","string",false],["NCM","http://www.portalfiscal.inf.br/mdfe NCM,omitempty","string",false],["InfLotacao","http://www.portalfiscal.inf.br/mdfe infLotacao,omitempty","TMDFeInfMDFeProdPredInfLotacao",false]],"TMDFeInfMDFeProdPredInfLotacao":[["InfLocalCarrega","http://www.portalfiscal.inf.br/mdfe infLocalCarrega","TMDFeInfMDFeProdPredInfLotacaoInfLocalCarrega",false],["InfLocalDescarrega","http://www.portalfiscal.inf.br/mdfe infLocalDescarrega","TMDFeInfMDFeProdPredInfLotacaoInfLocalDescarrega",false]],"TMDFeInfMDFeProdPredInfLotacaoInfLocalCarrega":[["CEP","http://www.portalfiscal.inf.br/mdfe CEP,omitempty","string",false],["Latitude","http://www.portalfiscal.inf.br/mdfe latitude,omitempty","TLatitude",false],["Longitude","http://www.portalfiscal.inf.br/mdfe longitude,omitempty","TLongitude",false]],"TMDFeInfMDFeProdPredInfLotacaoInfLocalDescarrega":[["CEP","http://www.portalfiscal.inf.br/mdfe CEP,omitempty","string",false],["Latitude","http://www.portalfiscal.inf.br/mdfe latitude,omitempty","TLatitude",false],["Longitude","http://www.portalfiscal.inf.br/mdfe longitude,omitempty","TLongitude",false]],"TMDFeInfMDFeSeg":[["InfResp","http://www.portalfiscal.inf.br/mdfe infResp","TMDFeInfMDFeSegInfResp",false],["InfSeg","http://www.portalfiscal.inf.br/mdfe infSeg,omitempty","TMDFeInfMDFeSegInfSeg",false],["NApol","http://www.portalfiscal.inf.br/mdfe nApol,omitempty","string",false],["NAver","http://www.portalfiscal.inf.br/mdfe nAver,omitempty","string",true]],"TMDFeInfMDFeSegInfResp":[["RespSeg","http://www.portalfiscal.inf.br/mdfe respSeg","string",false],["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false]],"TMDFeInfMDFeSegInfSeg":[["XSeg","http://www.portalfiscal.inf.br/mdfe xSeg","string",false],["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ","TCNPJOpc",false]],"TMDFeInfMDFeSupl":[["QRCodMDFe","http://www.portalfiscal.inf.br/mdfe qrCodMDFe","string",false]],"TMDFeInfMDFeTot":[["QCTe","http://www.portalfiscal.inf.br/mdfe qCTe,omitempty","string",false],["QNFe","http://www.portalfiscal.inf.br/mdfe qNFe,omitempty","string",false],["QMDFe","http://www.portalfiscal.inf.br/mdfe qMDFe,omitempty","string",false],["VCarga","http://www.portalfiscal.inf.br/mdfe vCarga","TDec1302",false],["CUnid","http://www.portalfiscal.inf.br/mdfe cUnid","string",false],["QCarga","http://www.portalfiscal.inf.br/mdfe qCarga","TDec1104",false]],"TNFeNF":[["InfNFe","http://www.portalfiscal.inf.br/mdfe infNFe,omitempty","TNFeNFInfNFe",false],["InfNF","http://www.portalfiscal.inf.br/mdfe infNF,omitempty","TNFeNFInfNF",false]],"TNFeNFInfNF":[["Emi","http://www.portalfiscal.inf.br/mdfe emi","TNFeNFInfNFEmi",false],["Dest","http://www.portalfiscal.inf.br/mdfe dest","TNFeNFInfNFDest",false],["Serie","http://www.portalfiscal.inf.br/mdfe serie","string",false],["NNF","http://www.portalfiscal.inf.br/mdfe nNF","string",false],["DEmi","http://www.portalfiscal.inf.br/mdfe dEmi","TData",false],["VNF","http://www.portalfiscal.inf.br/mdfe vNF","TDec1302",false],["PIN","http://www.portalfiscal.inf.br/mdfe PIN,omitempty","TPIN",false]],"TNFeNFInfNFDest":[["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty","TCNPJOpc",false],["CPF","http://www.portalfiscal.inf.br/mdfe CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/mdfe xNome","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF","TUF",false]],"TNFeNFInfNFEmi":[["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ","TCNPJ",false],["XNome","http://www.portalfiscal.inf.br/mdfe xNome","string",false],["UF","http://www.portalfiscal.inf.br/mdfe UF","TUF",false]],"TNFeNFInfNFe":[["ChNFe","http://www.portalfiscal.inf.br/mdfe chNFe","TChNFe",false],["PIN","http://www.portalfiscal.inf.br/mdfe PIN,omitempty","TPIN",false]],"TProtMDFe":[["Versao","versao,attr","TVerMDe",false],["InfProt","http://www.portalfiscal.inf.br/mdfe infProt","TProtMDFeInfProt",false],["InfFisco","http://www.portalfiscal.inf.br/mdfe infFisco,omitempty","TProtMDFeInfFisco",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtMDFeInfFisco":[["CMsg","http://www.portalfiscal.inf.br/mdfe cMsg","string",false],["XMsg","http://www.portalfiscal.inf.br/mdfe xMsg","TMotivo",false]],"TProtMDFeInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/mdfe verAplic","TVerAplic",false],["ChMDFe","http://www.portalfiscal.inf.br/mdfe chMDFe","TChMDFe",false],["DhRecbto","http://www.portalfiscal.inf.br/mdfe dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/mdfe nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/mdfe digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/mdfe cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/mdfe xMotivo","TMotivo",false]],"TRSAKeyValueType":[["Modulus","http://www.portalfiscal.inf.br/mdfe Modulus","Base64Binary",false],["Exponent","http://www.portalfiscal.inf.br/mdfe Exponent","Base64Binary",false]],"TRespTec":[["CNPJ","http://www.portalfiscal.inf.br/mdfe CNPJ","TCNPJ",false],["XContato","http://www.portalfiscal.inf.br/mdfe xContato","string",false],["Email","http://www.portalfiscal.inf.br/mdfe email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/mdfe fone","string",false],["IDCSRT","http://www.portalfiscal.inf.br/mdfe idCSRT,omitempty","string",false],["HashCSRT","http://www.portalfiscal.inf.br/mdfe hashCSRT,omitempty","string",false]],"TRetEnviMDFe":[["Versao","versao,attr","TVerMDe",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","RawElement",false],["CUF","http://www.portalfiscal.inf.br/mdfe cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/mdfe verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/mdfe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/mdfe xMotivo","TMotivo",false],["InfRec","http://www.portalfiscal.inf.br/mdfe infRec,omitempty","TRetEnviMDFeInfRec",false]],"TRetEnviMDFeInfRec":[["NRec","http://www.portalfiscal.inf.br/mdfe nRec","TRec",false],["DhRecbto","http://www.portalfiscal.inf.br/mdfe dhRecbto","DateTime",false],["TMed","http://www.portalfiscal.inf.br/mdfe tMed","string",false]],"TRetMDFe":[["Versao","versao,attr","TVerMDe",false],["TpAmb","http://www.portalfiscal.inf.br/mdfe tpAmb","RawElement",false],["CUF","http://www.portalfiscal.inf.br/mdfe cUF","TCodUFIBGE",false],["VerAplic","http://www.portalfiscal.inf.br/mdfe verAplic","TVerAplic",false],["CStat","http://www.portalfiscal.inf.br/mdfe cStat","TStat",false],["XMotivo","http://www.portalfiscal.inf.br/mdfe xMotivo","TMotivo",false],["ProtMDFe","http://www.portalfiscal.inf.br/mdfe protMDFe,omitempty","TProtMDFe",false]],"TUnidCarga":[["TpUnidCarga","http://www.portalfiscal.inf.br/mdfe tpUnidCarga","TtipoUnidCarga",false],["IDUnidCarga","http://www.portalfiscal.inf.br/mdfe idUnidCarga","TContainer",false],["LacUnidCarga","http://www.portalfiscal.inf.br/mdfe lacUnidCarga,omitempty","TUnidCargaLacUnidCarga",true],["QtdRat","http://www.portalfiscal.inf.br/mdfe qtdRat,omitempty","string",false]],"TUnidCargaLacUnidCarga":[["NLacre","http://www.portalfiscal.inf.br/mdfe nLacre","string",false]],"TUnidadeTransp":[["TpUnidTransp","http://www.portalfiscal.inf.br/mdfe tpUnidTransp","TtipoUnidTransp",false],["IDUnidTransp","http://www.portalfiscal.inf.br/mdfe idUnidTransp","TContainer",false],["LacUnidTransp","http://www.portalfiscal.inf.br/mdfe lacUnidTransp,omitempty","TUnidadeTranspLacUnidTransp",true],["InfUnidCarga","http://www.portalfiscal.inf.br/mdfe infUnidCarga,omitempty","TUnidCarga",true],["QtdRat","http://www.portalfiscal.inf.br/mdfe qtdRat,omitempty","TDec03020303",false]],"TUnidadeTranspLacUnidTransp":[["NLacre","http://www.portalfiscal.inf.br/mdfe nLacre","string",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
