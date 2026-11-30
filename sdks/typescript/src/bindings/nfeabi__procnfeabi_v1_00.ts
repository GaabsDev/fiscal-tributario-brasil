export interface RawElement { XmlName: string; Attrs: ReadonlyArray<XmlAttribute>; InnerXML: string }
export interface XmlAttribute { Name: string; Value: string }
export interface GTorna {
    VTorna: TDec1302;
    ImovelTorna: ReadonlyArray<TImovel>;
}
export interface TAdquirente {
    NAdquir: string;
    IndDeclarante?: string;
    CNPJ?: TCNPJ;
    CPF?: TCPF;
    XNome: string;
    EnderAdquirente: TEndereco;
    PAquisicao?: TDec0304;
    IndContrib?: string;
}
export type TAmb = string;
export interface TAutXML {
    NAutXML: String;
    CNPJ?: TCNPJ;
    CPF?: TCPF;
}
export type TCOrgaoIBGE = string;
export interface TCadastroImovel {
    CCIB?: string;
    IndIPTU?: string;
    NIPTU?: string;
    IndINCRA?: string;
    NINCRA?: string;
    IndRIP?: string;
    NRIP?: string;
}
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
export interface TDetPagImovel {
    NDetPag: string;
    TPag: string;
    XPag?: string;
    VPag: TDec1302;
}
export interface TDetPagIncorpLote {
    NDetPag: String;
    TParcela: string;
    NParcela: string;
    XParcela?: string;
}
export type TEmail = string;
export interface TEmit {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
    XNome: string;
    XFant?: string;
    EnderEmit: TEndereco;
    TpEmit: string;
}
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
export interface TGCont {
    DhCont: TDateTimeUTC;
    XJust: string;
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
export interface TGIncorpLote {
    IndIncorpLote: string;
    CNPJempImob?: TCNPJ;
    CCIBObra?: string;
    CNO?: string;
}
export interface TGInfPagAntecip {
    VPagAntecip: TDec1302;
    DtPagAntecip: TDate;
    IndCNPJempImob: string;
    CNPJempImob?: TCNPJ;
}
export interface TGInfTrib {
    GCompraGov?: TGCompraGov;
    IBSCBS: TIBSCBS;
}
export interface TGInfTribTransic {
    CNPJ?: TCNPJ;
    CPF?: TCPF;
    XNome: string;
    IBSCBS: TIBSCBSTransic;
}
export interface TGIntermedCorret {
    NCorretagem: string;
    CNPJ?: TCNPJ;
    CPF?: TCPF;
    XNome: string;
    VCorretagem: TDec1302;
}
export interface TGModNat {
    ModOper: string;
    NatOper: string;
    DetOper?: string;
}
export interface TGPagAntecipado {
    ChNFePagAnt: ReadonlyArray<TChNFeABI>;
}
export interface TGRed {
    PRedAliq: TDec0304;
    PAliqEfet: TDec0304;
}
export interface TGRedAjusteImovel {
    VInicial?: TDec1302;
    VITBI?: TDec1302;
    VLaudemio?: TDec1302;
    VContrap?: TDec1302;
    VRedAjusteImovel: TDec1302;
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
export interface TIde {
    CUF: TCodUFIBGE;
    CNF: string;
    Mod: TModNFeABI;
    Serie: TSerie;
    NNF: TNF;
    DhEmi: TDateTimeUTC;
    TpNF: string;
    TpImp: string;
    GModNat?: TGModNat;
    TpEmis: string;
    NSiteAutoriz: string;
    CDV: string;
    TpAmb: TAmb;
    FinNFe: string;
    TpPagAnt?: string;
    ProcEmi: string;
    VerProc: string;
    GCont?: TGCont;
}
export type TIe = string;
export type TIeDest = string;
export interface TImovel {
    Tipo: string;
    Cadastro: TCadastroImovel;
    EspImovel: string;
    XOutrosEspecies?: string;
    Enquadramento: string;
    EnderImovel: TEndereco;
    ObsLocalImovel?: string;
    AreaTotal?: TDec1302;
    UAreaTotal?: string;
    CartorioRegistro?: string;
    MatricTransc?: string;
}
export interface TInfAdic {
    InfAdFisco?: string;
    InfCpl?: string;
    ObsCont: ReadonlyArray<TObs>;
    ObsFisco: ReadonlyArray<TObs>;
}
export interface TInfNFeABI {
    Versao: TVerNFeABI;
    ID: ID;
    Ide: TIde;
    NFref: ReadonlyArray<TNFref>;
    GPagAntecipado?: TGPagAntecipado;
    Emit: TEmit;
    Transmit: ReadonlyArray<TTransmit>;
    Adquirente: ReadonlyArray<TAdquirente>;
    Imovel?: TImovel;
    AutXML: ReadonlyArray<TAutXML>;
    InfOper?: TInfOper;
    GInfTrib?: TGInfTrib;
    GInfTribTransic?: TGInfTribTransic;
    Pag?: TPag;
    Total?: TTotal;
    InfAdic?: TInfAdic;
    InfRespTec: TInfRespTec;
}
export interface TInfNFeSupl {
    QRCode: string;
    URLChave: string;
}
export interface TInfOper {
    PTransImovel?: TDec0304;
    VTotalOperacao: TDec1302;
    IndTorna?: string;
    GTorna?: GTorna;
    GIncorpLote?: TGIncorpLote;
    GRedAjusteImovel?: TGRedAjusteImovel;
    IndRedSocial?: string;
    VRedSocial?: TDec0702;
    Instrumento: TInstrumento;
    IndIntermedCorret?: string;
    GIntermedCorret: ReadonlyArray<TGIntermedCorret>;
}
export interface TInfRespTec {
    CNPJ: TCNPJ;
    XContato: string;
    Email: TEmail;
    Fone: string;
}
export interface TInstrumento {
    TpInstrumento: string;
    XOutrosInst?: string;
    DtInstrumento: TDate;
}
export type TJust = string;
export type TLatitude = string;
export type TLongitude = string;
export type TMed = string;
export type TModNFeABI = string;
export type TMotivo = string;
export type TNF = string;
export interface TNFeABI {
    InfNFeABI: TInfNFeABI;
    InfNFeSupl: TInfNFeSupl;
    Signature: SignatureType;
}
export interface TNFref {
    RefNFeABI: TChNFeABI;
}
export type TNSU = string;
export interface TObs {
    XCampo: String;
    XTexto: string;
}
export interface TPag {
    DetPagImovel: ReadonlyArray<TDetPagImovel>;
    DetPagIncorpLote: ReadonlyArray<TDetPagIncorpLote>;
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
export type TSerie = string;
export type TServ = string;
export type TStat = string;
export type TString = string;
export interface TTotal {
    VTotalOperacao?: TDec1302;
    VOperacIndiv?: TDec1302;
    TribTot: TTribTot;
    VNF: TDec1302;
}
export interface TTransmit {
    NTransmit: string;
    IndDeclarante?: string;
    CNPJ?: TCNPJ;
    CPF?: TCPF;
    XNome: string;
    EnderTransmit?: TEndereco;
    PTransIndiv?: TDec0304;
    IndContrib?: string;
}
export interface TTribTot {
    VRedAjusteIndiv: TDec1302;
    VRedSocialIndiv: TDec1302;
    VBC: TDec1302;
    VIBSUF: TDec1302;
    VIBSMun: TDec1302;
    VCBS: TDec1302;
}
export type TUF = string;
export type TUFSemEX = string;
export type TVerAplic = string;
export type TVerNFeABI = string;
export type Tano = string;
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
export interface NFeABI {
    XMLName: string;
    Content: TNFeABI;
}
export interface NFeABIProcContent {
    Versao: TVerNFeABI;
    IpTransmissor?: TIPv4;
    NPortaCon?: string;
    DhConexao?: TDateTimeUTC;
    NFeABI: TNFeABI;
    ProtNFeABI: TProtNFeABI;
}
export interface NFeABIProc {
    XMLName: string;
    Content: NFeABIProcContent;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"GTorna":[["VTorna","http://www.portalfiscal.inf.br/nfeabi vTorna","TDec1302",false],["ImovelTorna","http://www.portalfiscal.inf.br/nfeabi imovelTorna,omitempty","TImovel",true]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"NFeABI":[["XMLName","http://www.portalfiscal.inf.br/nfeabi NFeABI","string",false],["Content","","TNFeABI",false]],"NFeABIProc":[["XMLName","http://www.portalfiscal.inf.br/nfeabi nfeabiProc","string",false],["Content","","NFeABIProcContent",false]],"NFeABIProcContent":[["Versao","versao,attr","TVerNFeABI",false],["IpTransmissor","ipTransmissor,attr,omitempty","TIPv4",false],["NPortaCon","nPortaCon,attr,omitempty","string",false],["DhConexao","dhConexao,attr,omitempty","TDateTimeUTC",false],["NFeABI","http://www.portalfiscal.inf.br/nfeabi NFeABI","TNFeABI",false],["ProtNFeABI","http://www.portalfiscal.inf.br/nfeabi protNFeABI","TProtNFeABI",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TAdquirente":[["NAdquir","nAdquir,attr","string",false],["IndDeclarante","http://www.portalfiscal.inf.br/nfeabi indDeclarante,omitempty","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfeabi CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfeabi xNome","string",false],["EnderAdquirente","http://www.portalfiscal.inf.br/nfeabi enderAdquirente","TEndereco",false],["PAquisicao","http://www.portalfiscal.inf.br/nfeabi pAquisicao,omitempty","TDec0304",false],["IndContrib","http://www.portalfiscal.inf.br/nfeabi indContrib,omitempty","string",false]],"TAutXML":[["NAutXML","nAutXML,attr","String",false],["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfeabi CPF,omitempty","TCPF",false]],"TCadastroImovel":[["CCIB","http://www.portalfiscal.inf.br/nfeabi cCIB,omitempty","string",false],["IndIPTU","http://www.portalfiscal.inf.br/nfeabi indIPTU,omitempty","string",false],["NIPTU","http://www.portalfiscal.inf.br/nfeabi nIPTU,omitempty","string",false],["IndINCRA","http://www.portalfiscal.inf.br/nfeabi indINCRA,omitempty","string",false],["NINCRA","http://www.portalfiscal.inf.br/nfeabi nINCRA,omitempty","string",false],["IndRIP","http://www.portalfiscal.inf.br/nfeabi indRIP,omitempty","string",false],["NRIP","http://www.portalfiscal.inf.br/nfeabi nRIP,omitempty","string",false]],"TDetPagImovel":[["NDetPag","nDetPag,attr","string",false],["TPag","http://www.portalfiscal.inf.br/nfeabi tPag","string",false],["XPag","http://www.portalfiscal.inf.br/nfeabi xPag,omitempty","string",false],["VPag","http://www.portalfiscal.inf.br/nfeabi vPag","TDec1302",false]],"TDetPagIncorpLote":[["NDetPag","nDetPag,attr","String",false],["TParcela","http://www.portalfiscal.inf.br/nfeabi tParcela","string",false],["NParcela","http://www.portalfiscal.inf.br/nfeabi nParcela","string",false],["XParcela","http://www.portalfiscal.inf.br/nfeabi xParcela,omitempty","string",false]],"TEmit":[["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfeabi CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfeabi xNome","string",false],["XFant","http://www.portalfiscal.inf.br/nfeabi xFant,omitempty","string",false],["EnderEmit","http://www.portalfiscal.inf.br/nfeabi enderEmit","TEndereco",false],["TpEmit","http://www.portalfiscal.inf.br/nfeabi tpEmit","string",false]],"TEndereco":[["XLgr","http://www.portalfiscal.inf.br/nfeabi xLgr","string",false],["Nro","http://www.portalfiscal.inf.br/nfeabi nro","string",false],["XCpl","http://www.portalfiscal.inf.br/nfeabi xCpl,omitempty","string",false],["XBairro","http://www.portalfiscal.inf.br/nfeabi xBairro,omitempty","string",false],["CMun","http://www.portalfiscal.inf.br/nfeabi cMun","string",false],["XMun","http://www.portalfiscal.inf.br/nfeabi xMun","string",false],["UF","http://www.portalfiscal.inf.br/nfeabi UF","string",false],["CEP","http://www.portalfiscal.inf.br/nfeabi CEP,omitempty","string",false],["CPais","http://www.portalfiscal.inf.br/nfeabi cPais,omitempty","string",false],["XPais","http://www.portalfiscal.inf.br/nfeabi xPais,omitempty","string",false],["Fone","http://www.portalfiscal.inf.br/nfeabi fone,omitempty","string",false]],"TGCBS":[["PCBS","http://www.portalfiscal.inf.br/nfeabi pCBS","TDec0304",false],["GRed","http://www.portalfiscal.inf.br/nfeabi gRed","TGRed",false],["VCBS","http://www.portalfiscal.inf.br/nfeabi vCBS","TDec1302",false]],"TGCBSTransic":[["PCBS","http://www.portalfiscal.inf.br/nfeabi pCBS","TDec0304",false],["VCBS","http://www.portalfiscal.inf.br/nfeabi vCBS","TDec1302",false]],"TGCompraGov":[["TpEnteGov","http://www.portalfiscal.inf.br/nfeabi tpEnteGov","string",false],["PRedutor","http://www.portalfiscal.inf.br/nfeabi pRedutor","TDec030204",false],["TpOperGov","http://www.portalfiscal.inf.br/nfeabi tpOperGov","string",false]],"TGCont":[["DhCont","http://www.portalfiscal.inf.br/nfeabi dhCont","TDateTimeUTC",false],["XJust","http://www.portalfiscal.inf.br/nfeabi xJust","string",false]],"TGEstornoCred":[["VIBSEstCred","http://www.portalfiscal.inf.br/nfeabi vIBSEstCred","TDec1302",false],["VCBSEstCred","http://www.portalfiscal.inf.br/nfeabi vCBSEstCred","TDec1302",false]],"TGExigSusp":[["TpSusp","http://www.portalfiscal.inf.br/nfeabi tpSusp","string",false],["NProcesso","http://www.portalfiscal.inf.br/nfeabi nProcesso","string",false]],"TGIBSCBS":[["GInfPagAntecip","http://www.portalfiscal.inf.br/nfeabi gInfPagAntecip,omitempty","TGInfPagAntecip",false],["VOperacIndiv","http://www.portalfiscal.inf.br/nfeabi vOperacIndiv,omitempty","TDec1302",false],["VTornaIndiv","http://www.portalfiscal.inf.br/nfeabi vTornaIndiv,omitempty","TDec1302",false],["VRedAjusteIndiv","http://www.portalfiscal.inf.br/nfeabi vRedAjusteIndiv,omitempty","TDec1302",false],["VRedSocialIndiv","http://www.portalfiscal.inf.br/nfeabi vRedSocialIndiv,omitempty","TDec1302",false],["VBC","http://www.portalfiscal.inf.br/nfeabi vBC","TDec1302",false],["GIBSUF","http://www.portalfiscal.inf.br/nfeabi gIBSUF","TGIBSUF",false],["GIBSMun","http://www.portalfiscal.inf.br/nfeabi gIBSMun","TGIBSMun",false],["GCBS","http://www.portalfiscal.inf.br/nfeabi gCBS","TGCBS",false],["GTribCompraGov","http://www.portalfiscal.inf.br/nfeabi gTribCompraGov,omitempty","TGTribCompraGov",false]],"TGIBSCBSTransic":[["CNPJIncImob","http://www.portalfiscal.inf.br/nfeabi CNPJIncImob","TCNPJ",false],["DtRecUni","http://www.portalfiscal.inf.br/nfeabi dtRecUni,omitempty","TDate",false],["VRecRecebRET","http://www.portalfiscal.inf.br/nfeabi vRecRecebRET","TDec1302",false],["VRecFinRET","http://www.portalfiscal.inf.br/nfeabi vRecFinRET","TDec1302",false],["VRecTotal","http://www.portalfiscal.inf.br/nfeabi vRecTotal","TDec1302",false],["VBC","http://www.portalfiscal.inf.br/nfeabi vBC","TDec1302",false],["GIBSUF","http://www.portalfiscal.inf.br/nfeabi gIBSUF","TGIBSUFTransic",false],["GIBSMun","http://www.portalfiscal.inf.br/nfeabi gIBSMun","TGIBSMunTransic",false],["GCBS","http://www.portalfiscal.inf.br/nfeabi gCBS","TGCBSTransic",false]],"TGIBSMun":[["PIBSMun","http://www.portalfiscal.inf.br/nfeabi pIBSMun","TDec0304",false],["GRed","http://www.portalfiscal.inf.br/nfeabi gRed","TGRed",false],["VIBSMun","http://www.portalfiscal.inf.br/nfeabi vIBSMun","TDec1302",false]],"TGIBSMunTransic":[["PIBSMun","http://www.portalfiscal.inf.br/nfeabi pIBSMun","TDec0304",false],["VIBSMun","http://www.portalfiscal.inf.br/nfeabi vIBSMun","TDec1302",false]],"TGIBSUF":[["PIBSUF","http://www.portalfiscal.inf.br/nfeabi pIBSUF","TDec0304",false],["GRed","http://www.portalfiscal.inf.br/nfeabi gRed","TGRed",false],["VIBSUF","http://www.portalfiscal.inf.br/nfeabi vIBSUF","TDec1302",false]],"TGIBSUFTransic":[["PIBSUF","http://www.portalfiscal.inf.br/nfeabi pIBSUF","TDec0304",false],["VIBSUF","http://www.portalfiscal.inf.br/nfeabi vIBSUF","TDec1302",false]],"TGIncorpLote":[["IndIncorpLote","http://www.portalfiscal.inf.br/nfeabi indIncorpLote","string",false],["CNPJempImob","http://www.portalfiscal.inf.br/nfeabi CNPJempImob,omitempty","TCNPJ",false],["CCIBObra","http://www.portalfiscal.inf.br/nfeabi cCIBObra,omitempty","string",false],["CNO","http://www.portalfiscal.inf.br/nfeabi CNO,omitempty","string",false]],"TGInfPagAntecip":[["VPagAntecip","http://www.portalfiscal.inf.br/nfeabi vPagAntecip","TDec1302",false],["DtPagAntecip","http://www.portalfiscal.inf.br/nfeabi dtPagAntecip","TDate",false],["IndCNPJempImob","http://www.portalfiscal.inf.br/nfeabi indCNPJempImob","string",false],["CNPJempImob","http://www.portalfiscal.inf.br/nfeabi CNPJempImob,omitempty","TCNPJ",false]],"TGInfTrib":[["GCompraGov","http://www.portalfiscal.inf.br/nfeabi gCompraGov,omitempty","TGCompraGov",false],["IBSCBS","http://www.portalfiscal.inf.br/nfeabi IBSCBS","TIBSCBS",false]],"TGInfTribTransic":[["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfeabi CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfeabi xNome","string",false],["IBSCBS","http://www.portalfiscal.inf.br/nfeabi IBSCBS","TIBSCBSTransic",false]],"TGIntermedCorret":[["NCorretagem","nCorretagem,attr","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfeabi CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfeabi xNome","string",false],["VCorretagem","http://www.portalfiscal.inf.br/nfeabi vCorretagem","TDec1302",false]],"TGModNat":[["ModOper","http://www.portalfiscal.inf.br/nfeabi modOper","string",false],["NatOper","http://www.portalfiscal.inf.br/nfeabi natOper","string",false],["DetOper","http://www.portalfiscal.inf.br/nfeabi detOper,omitempty","string",false]],"TGPagAntecipado":[["ChNFePagAnt","http://www.portalfiscal.inf.br/nfeabi chNFePagAnt,omitempty","TChNFeABI",true]],"TGRed":[["PRedAliq","http://www.portalfiscal.inf.br/nfeabi pRedAliq","TDec0304",false],["PAliqEfet","http://www.portalfiscal.inf.br/nfeabi pAliqEfet","TDec0304",false]],"TGRedAjusteImovel":[["VInicial","http://www.portalfiscal.inf.br/nfeabi vInicial,omitempty","TDec1302",false],["VITBI","http://www.portalfiscal.inf.br/nfeabi vITBI,omitempty","TDec1302",false],["VLaudemio","http://www.portalfiscal.inf.br/nfeabi vLaudemio,omitempty","TDec1302",false],["VContrap","http://www.portalfiscal.inf.br/nfeabi vContrap,omitempty","TDec1302",false],["VRedAjusteImovel","http://www.portalfiscal.inf.br/nfeabi vRedAjusteImovel","TDec1302",false]],"TGTribCompraGov":[["PAliqIBSUF","http://www.portalfiscal.inf.br/nfeabi pAliqIBSUF","TDec0304",false],["VTribIBSUF","http://www.portalfiscal.inf.br/nfeabi vTribIBSUF","TDec1302",false],["PAliqIBSMun","http://www.portalfiscal.inf.br/nfeabi pAliqIBSMun","TDec0304",false],["VTribIBSMun","http://www.portalfiscal.inf.br/nfeabi vTribIBSMun","TDec1302",false],["PAliqCBS","http://www.portalfiscal.inf.br/nfeabi pAliqCBS","TDec0304",false],["VTribCBS","http://www.portalfiscal.inf.br/nfeabi vTribCBS","TDec1302",false]],"TIBSCBS":[["CST","http://www.portalfiscal.inf.br/nfeabi CST","string",false],["CClassTrib","http://www.portalfiscal.inf.br/nfeabi cClassTrib","string",false],["GIBSCBS","http://www.portalfiscal.inf.br/nfeabi gIBSCBS,omitempty","TGIBSCBS",false],["GEstornoCred","http://www.portalfiscal.inf.br/nfeabi gEstornoCred,omitempty","TGEstornoCred",false]],"TIBSCBSTransic":[["CST","http://www.portalfiscal.inf.br/nfeabi CST","string",false],["CClassTrib","http://www.portalfiscal.inf.br/nfeabi cClassTrib","string",false],["GExigSusp","http://www.portalfiscal.inf.br/nfeabi gExigSusp,omitempty","TGExigSusp",false],["GIBSCBSTransic","http://www.portalfiscal.inf.br/nfeabi gIBSCBSTransic","TGIBSCBSTransic",false]],"TIde":[["CUF","http://www.portalfiscal.inf.br/nfeabi cUF","TCodUFIBGE",false],["CNF","http://www.portalfiscal.inf.br/nfeabi cNF","string",false],["Mod","http://www.portalfiscal.inf.br/nfeabi mod","TModNFeABI",false],["Serie","http://www.portalfiscal.inf.br/nfeabi serie","TSerie",false],["NNF","http://www.portalfiscal.inf.br/nfeabi nNF","TNF",false],["DhEmi","http://www.portalfiscal.inf.br/nfeabi dhEmi","TDateTimeUTC",false],["TpNF","http://www.portalfiscal.inf.br/nfeabi tpNF","string",false],["TpImp","http://www.portalfiscal.inf.br/nfeabi tpImp","string",false],["GModNat","http://www.portalfiscal.inf.br/nfeabi gModNat,omitempty","TGModNat",false],["TpEmis","http://www.portalfiscal.inf.br/nfeabi tpEmis","string",false],["NSiteAutoriz","http://www.portalfiscal.inf.br/nfeabi nSiteAutoriz","string",false],["CDV","http://www.portalfiscal.inf.br/nfeabi cDV","string",false],["TpAmb","http://www.portalfiscal.inf.br/nfeabi tpAmb","TAmb",false],["FinNFe","http://www.portalfiscal.inf.br/nfeabi finNFe","string",false],["TpPagAnt","http://www.portalfiscal.inf.br/nfeabi tpPagAnt,omitempty","string",false],["ProcEmi","http://www.portalfiscal.inf.br/nfeabi procEmi","string",false],["VerProc","http://www.portalfiscal.inf.br/nfeabi verProc","string",false],["GCont","http://www.portalfiscal.inf.br/nfeabi gCont,omitempty","TGCont",false]],"TImovel":[["Tipo","http://www.portalfiscal.inf.br/nfeabi tipo","string",false],["Cadastro","http://www.portalfiscal.inf.br/nfeabi cadastro","TCadastroImovel",false],["EspImovel","http://www.portalfiscal.inf.br/nfeabi espImovel","string",false],["XOutrosEspecies","http://www.portalfiscal.inf.br/nfeabi xOutrosEspecies,omitempty","string",false],["Enquadramento","http://www.portalfiscal.inf.br/nfeabi enquadramento","string",false],["EnderImovel","http://www.portalfiscal.inf.br/nfeabi enderImovel","TEndereco",false],["ObsLocalImovel","http://www.portalfiscal.inf.br/nfeabi obsLocalImovel,omitempty","string",false],["AreaTotal","http://www.portalfiscal.inf.br/nfeabi areaTotal,omitempty","TDec1302",false],["UAreaTotal","http://www.portalfiscal.inf.br/nfeabi uAreaTotal,omitempty","string",false],["CartorioRegistro","http://www.portalfiscal.inf.br/nfeabi cartorioRegistro,omitempty","string",false],["MatricTransc","http://www.portalfiscal.inf.br/nfeabi matricTransc,omitempty","string",false]],"TInfAdic":[["InfAdFisco","http://www.portalfiscal.inf.br/nfeabi infAdFisco,omitempty","string",false],["InfCpl","http://www.portalfiscal.inf.br/nfeabi infCpl,omitempty","string",false],["ObsCont","http://www.portalfiscal.inf.br/nfeabi obsCont,omitempty","TObs",true],["ObsFisco","http://www.portalfiscal.inf.br/nfeabi obsFisco,omitempty","TObs",true]],"TInfNFeABI":[["Versao","versao,attr","TVerNFeABI",false],["ID","Id,attr","ID",false],["Ide","http://www.portalfiscal.inf.br/nfeabi ide","TIde",false],["NFref","http://www.portalfiscal.inf.br/nfeabi NFref,omitempty","TNFref",true],["GPagAntecipado","http://www.portalfiscal.inf.br/nfeabi gPagAntecipado,omitempty","TGPagAntecipado",false],["Emit","http://www.portalfiscal.inf.br/nfeabi emit","TEmit",false],["Transmit","http://www.portalfiscal.inf.br/nfeabi transmit,omitempty","TTransmit",true],["Adquirente","http://www.portalfiscal.inf.br/nfeabi adquirente,omitempty","TAdquirente",true],["Imovel","http://www.portalfiscal.inf.br/nfeabi imovel,omitempty","TImovel",false],["AutXML","http://www.portalfiscal.inf.br/nfeabi autXML,omitempty","TAutXML",true],["InfOper","http://www.portalfiscal.inf.br/nfeabi infOper,omitempty","TInfOper",false],["GInfTrib","http://www.portalfiscal.inf.br/nfeabi gInfTrib,omitempty","TGInfTrib",false],["GInfTribTransic","http://www.portalfiscal.inf.br/nfeabi gInfTribTransic,omitempty","TGInfTribTransic",false],["Pag","http://www.portalfiscal.inf.br/nfeabi pag,omitempty","TPag",false],["Total","http://www.portalfiscal.inf.br/nfeabi total,omitempty","TTotal",false],["InfAdic","http://www.portalfiscal.inf.br/nfeabi infAdic,omitempty","TInfAdic",false],["InfRespTec","http://www.portalfiscal.inf.br/nfeabi infRespTec","TInfRespTec",false]],"TInfNFeSupl":[["QRCode","http://www.portalfiscal.inf.br/nfeabi qrCode","string",false],["URLChave","http://www.portalfiscal.inf.br/nfeabi urlChave","string",false]],"TInfOper":[["PTransImovel","http://www.portalfiscal.inf.br/nfeabi pTransImovel,omitempty","TDec0304",false],["VTotalOperacao","http://www.portalfiscal.inf.br/nfeabi vTotalOperacao","TDec1302",false],["IndTorna","http://www.portalfiscal.inf.br/nfeabi indTorna,omitempty","string",false],["GTorna","http://www.portalfiscal.inf.br/nfeabi gTorna,omitempty","GTorna",false],["GIncorpLote","http://www.portalfiscal.inf.br/nfeabi gIncorpLote,omitempty","TGIncorpLote",false],["GRedAjusteImovel","http://www.portalfiscal.inf.br/nfeabi gRedAjusteImovel,omitempty","TGRedAjusteImovel",false],["IndRedSocial","http://www.portalfiscal.inf.br/nfeabi indRedSocial,omitempty","string",false],["VRedSocial","http://www.portalfiscal.inf.br/nfeabi vRedSocial,omitempty","TDec0702",false],["Instrumento","http://www.portalfiscal.inf.br/nfeabi instrumento","TInstrumento",false],["IndIntermedCorret","http://www.portalfiscal.inf.br/nfeabi indIntermedCorret,omitempty","string",false],["GIntermedCorret","http://www.portalfiscal.inf.br/nfeabi gIntermedCorret,omitempty","TGIntermedCorret",true]],"TInfRespTec":[["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ","TCNPJ",false],["XContato","http://www.portalfiscal.inf.br/nfeabi xContato","string",false],["Email","http://www.portalfiscal.inf.br/nfeabi email","TEmail",false],["Fone","http://www.portalfiscal.inf.br/nfeabi fone","string",false]],"TInstrumento":[["TpInstrumento","http://www.portalfiscal.inf.br/nfeabi tpInstrumento","string",false],["XOutrosInst","http://www.portalfiscal.inf.br/nfeabi xOutrosInst,omitempty","string",false],["DtInstrumento","http://www.portalfiscal.inf.br/nfeabi dtInstrumento","TDate",false]],"TNFeABI":[["InfNFeABI","http://www.portalfiscal.inf.br/nfeabi infNFeABI","TInfNFeABI",false],["InfNFeSupl","http://www.portalfiscal.inf.br/nfeabi infNFeSupl","TInfNFeSupl",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TNFref":[["RefNFeABI","http://www.portalfiscal.inf.br/nfeabi refNFeABI","TChNFeABI",false]],"TObs":[["XCampo","xCampo,attr","String",false],["XTexto","http://www.portalfiscal.inf.br/nfeabi xTexto","string",false]],"TPag":[["DetPagImovel","http://www.portalfiscal.inf.br/nfeabi detPagImovel,omitempty","TDetPagImovel",true],["DetPagIncorpLote","http://www.portalfiscal.inf.br/nfeabi detPagIncorpLote,omitempty","TDetPagIncorpLote",true]],"TProtNFeABI":[["Versao","versao,attr","TVerNFeABI",false],["InfProt","http://www.portalfiscal.inf.br/nfeabi infProt","TProtNFeABIInfProt",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TProtNFeABIInfProt":[["ID","Id,attr,omitempty","ID",false],["TpAmb","http://www.portalfiscal.inf.br/nfeabi tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nfeabi verAplic","string",false],["ChNFeABI","http://www.portalfiscal.inf.br/nfeabi chNFeABI","TChNFeABI",false],["DhRecbto","http://www.portalfiscal.inf.br/nfeabi dhRecbto","TDateTimeUTC",false],["NProt","http://www.portalfiscal.inf.br/nfeabi nProt,omitempty","TProt",false],["DigVal","http://www.portalfiscal.inf.br/nfeabi digVal,omitempty","DigestValueType",false],["CStat","http://www.portalfiscal.inf.br/nfeabi cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/nfeabi xMotivo","string",false]],"TRetNFeABI":[["Versao","versao,attr","TVerNFeABI",false],["TpAmb","http://www.portalfiscal.inf.br/nfeabi tpAmb","TAmb",false],["VerAplic","http://www.portalfiscal.inf.br/nfeabi verAplic","string",false],["CStat","http://www.portalfiscal.inf.br/nfeabi cStat","string",false],["XMotivo","http://www.portalfiscal.inf.br/nfeabi xMotivo","string",false],["CUF","http://www.portalfiscal.inf.br/nfeabi cUF","TCodUFIBGE",false],["DhRecbto","http://www.portalfiscal.inf.br/nfeabi dhRecbto","TDateTimeUTC",false],["ProtNFeABI","http://www.portalfiscal.inf.br/nfeabi protNFeABI,omitempty","TProtNFeABI",false]],"TTotal":[["VTotalOperacao","http://www.portalfiscal.inf.br/nfeabi vTotalOperacao,omitempty","TDec1302",false],["VOperacIndiv","http://www.portalfiscal.inf.br/nfeabi vOperacIndiv,omitempty","TDec1302",false],["TribTot","http://www.portalfiscal.inf.br/nfeabi tribTot","TTribTot",false],["VNF","http://www.portalfiscal.inf.br/nfeabi vNF","TDec1302",false]],"TTransmit":[["NTransmit","nTransmit,attr","string",false],["IndDeclarante","http://www.portalfiscal.inf.br/nfeabi indDeclarante,omitempty","string",false],["CNPJ","http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty","TCNPJ",false],["CPF","http://www.portalfiscal.inf.br/nfeabi CPF,omitempty","TCPF",false],["XNome","http://www.portalfiscal.inf.br/nfeabi xNome","string",false],["EnderTransmit","http://www.portalfiscal.inf.br/nfeabi enderTransmit,omitempty","TEndereco",false],["PTransIndiv","http://www.portalfiscal.inf.br/nfeabi pTransIndiv,omitempty","TDec0304",false],["IndContrib","http://www.portalfiscal.inf.br/nfeabi indContrib,omitempty","string",false]],"TTribTot":[["VRedAjusteIndiv","http://www.portalfiscal.inf.br/nfeabi vRedAjusteIndiv","TDec1302",false],["VRedSocialIndiv","http://www.portalfiscal.inf.br/nfeabi vRedSocialIndiv","TDec1302",false],["VBC","http://www.portalfiscal.inf.br/nfeabi vBC","TDec1302",false],["VIBSUF","http://www.portalfiscal.inf.br/nfeabi vIBSUF","TDec1302",false],["VIBSMun","http://www.portalfiscal.inf.br/nfeabi vIBSMun","TDec1302",false],["VCBS","http://www.portalfiscal.inf.br/nfeabi vCBS","TDec1302",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
