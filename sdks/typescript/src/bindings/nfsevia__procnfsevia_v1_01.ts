export interface RawElement { XmlName: string; Attrs: ReadonlyArray<XmlAttribute>; InnerXML: string }
export interface XmlAttribute { Name: string; Value: string }
export interface TCCBS {
    PAliq: TSPercCBSDesc2V2;
    VCBS: TSValorCBSDesc15V2;
}
export interface TCDescCondIncond {
    VDescIncond?: TSDescIncondDesc15V2;
    VDescCond?: TSDescCondDesc15V2;
}
export interface TCExigSusp {
    TpSusp: TSOpExigSuspensa;
    NProcesso: TSNumProcExigSuspensa;
}
export interface TCExplVia {
    CategVeic: TSCategoriaVeiculo;
    Sentido: TSSentido;
    Placa: TSPlaca;
    CodAcessoPed: TSCodAcessoPedagio;
    ModPassagem: TSModPassagem;
    CodContrato: TSCodContrato;
    XInfComp?: TSDesc2000;
}
export interface TCFornec {
    CNPJ: TSCNPJFornec;
    XNome?: TSNomeFornecDesc150;
    CMun: TSMunFornec;
}
export interface TCGIBS {
    VIBSTot: TSIBSTotDesc15V2;
    UF: TCIBSUF;
    Mun: TCIBSMun;
}
export interface TCIBSCBS {
    CST: TSCodCST;
    CClassTrib: TSCodClassTrib;
    CIndOp: TSIndOperacao;
    VBC: TSBCIBSCBSDesc15V2;
    VLiq: TSLiqIBSCBSDesc15V2;
    VTotNF: TSTotNFIBSCBSDesc15V2;
    GIBS: TCGIBS;
    GCBS: TCCBS;
}
export interface TCIBSMun {
    PAliqEfetMun: TSAliqEfetMunDesc2V2;
    VIBSMun: TSValorIBSMunDesc15V2;
}
export interface TCIBSUF {
    PAliqEfetUF: TSAliqEfetUFDesc2V2;
    VIBSUF: TSValorIBSUFDesc15V2;
}
export interface TCISSQN {
    VBC: TSBCDesc15V2;
    PAliq: TSAliqDesc2V2;
    VISSQN: TSISSQNDesc15V2;
}
export interface TCInfNFSeVia {
    ID: TSIDNFSeVia;
    TpAmb: TSTipoAmbiente;
    VerAplic: TSVersaoEmissor;
    CStat: TStat;
    DhEmi: TSEmissaoDateTimeUTC;
    DhCompet: TSCompetenciaDateTimeUTC;
    Subst?: TCSubst;
    Fornec: TCFornec;
    Serv: TCServ;
    Valores: TCValores;
}
export interface TCInfProtNFSeVia {
    InfProt: TCProtNFSeVia;
}
export interface TCNFSeVia {
    Versao: TSVerNFSeVia;
    InfNFSeVia: TCInfNFSeVia;
    Signature: SignatureType;
}
export interface TCNFSeViaProc {
    NFSeVia: TCNFSeVia;
    ProtNFSeVia: TCInfProtNFSeVia;
}
export interface TCPiscofins {
    CST: TSTipoCST;
    VBCPISCOFINS?: TSBCPISCOFINSDesc15V2;
    PAliqPIS?: TSAliqPISDesc2V2;
    PAliqCOFINS?: TSAliqCOFINSDesc2V2;
    VPIS?: TSPISDesc15V2;
    VCOFINS?: TSCOFINSDesc15V2;
}
export interface TCProtNFSeVia {
    TpAmb: TSTipoAmbiente;
    VerAplic: TSVersaoEmissor;
    ChNFSeVia: TSChaveNFSeVia;
    DhRecbto: TSDateTimeUTC;
    NProt: TSNumProtocolo;
}
export interface TCServ {
    CLocOper: TSLocOperCodMunIBGE;
    XLocOper: TSLocOperDesc150;
    CPracaEmi: TSPracaEmiCodigo;
    XPracaEmi: TSPracaEmiDesc150;
    KmPracaEmi: TSKmPracaEmi;
    CLocEmi: TSLocEmiCodMunIBGE;
    XLocEmi: TSLocEmiDesc150;
    NNFSeVia: TSNumNFSeVia;
    Serie: TSSerie;
    CTribNac: TSCodTribNac;
    CNBS: TSNBS;
    ExplVia: TCExplVia;
}
export interface TCSubst {
    ChSubstda: TSChaveNFSeVia;
    CMotivo: TSMotivoSubstituicao;
    XMotivo?: TSDescricaoMotivoSubstituicao;
}
export interface TCTrib {
    ISSQN: TCISSQN;
    TribFed?: TCTribFed;
    Ibscbs?: TCIBSCBS;
}
export interface TCTribFed {
    Piscofins?: TCPiscofins;
}
export interface TCValores {
    VServ: TSServDesc15V2;
    ModPagamento: TSModPagamento;
    VDescCondIncond?: TCDescCondIncond;
    Trib: TCTrib;
}
export type TSAliqCOFINSDesc2V2 = string;
export type TSAliqDesc2V2 = string;
export type TSAliqEfetMunDesc2V2 = string;
export type TSAliqEfetUFDesc2V2 = string;
export type TSAliqPISDesc2V2 = string;
export type TSBCDesc15V2 = string;
export type TSBCIBSCBSDesc15V2 = string;
export type TSBCPISCOFINSDesc15V2 = string;
export type TSCNPJ = string;
export type TSCNPJFornec = string;
export type TSCPF = string;
export type TSCategoriaVeiculo = string;
export type TSChaveNFSeVia = string;
export type TSCodAcessoPedagio = string;
export type TSCodCST = string;
export type TSCodClassTrib = string;
export type TSCodContrato = string;
export type TSCodJustCanc = string;
export type TSCodJustSubst = string;
export type TSCodMotivoRejeicaoManif = string;
export type TSCodMunIBGE = string;
export type TSCodNaoNIF = string;
export type TSCodTribNac = string;
export type TSCOFINSDesc15V2 = string;
export type TSCompetenciaDateTimeUTC = string;
export type TSData = string;
export type TSDateTimeUTC = string;
export type TSDec15V2 = string;
export type TSDec2V2 = string;
export type TSDec3V2 = string;
export type TSDec7V3 = string;
export type TSDec7V6 = string;
export type TSDesc150 = string;
export type TSDesc2000 = string;
export type TSDesc600 = string;
export type TSDescCondDesc15V2 = string;
export type TSDescIncondDesc15V2 = string;
export type TSDescricaoMotivoSubstituicao = string;
export type TSEmissaoDateTimeUTC = string;
export type TSIBSTotDesc15V2 = string;
export type TSISSQNDesc15V2 = string;
export type TSIDEvento = string;
export type TSIDNFSeVia = string;
export type TSIndOperacao = string;
export type TSKmPracaEmi = string;
export type TSLiqIBSCBSDesc15V2 = string;
export type TSLocEmiCodMunIBGE = string;
export type TSLocEmiDesc150 = string;
export type TSLocOperCodMunIBGE = string;
export type TSLocOperDesc150 = string;
export type TSModPagamento = string;
export type TSModPassagem = string;
export type TSMotivo = string;
export type TSMotivoSubstituicao = string;
export type TSMunFornec = string;
export type TSNBS = string;
export type TSNIF = string;
export type TSNomeFornecDesc150 = string;
export type TSNum3Dig = string;
export type TSNumNFSeVia = string;
export type TSNumProcExigSuspensa = string;
export type TSNumProtocolo = string;
export type TSOpExigSuspensa = string;
export type TSPercCBSDesc2V2 = string;
export type TSPISDesc15V2 = string;
export type TSPlaca = string;
export type TSPracaEmiCodigo = string;
export type TSPracaEmiDesc150 = string;
export type TSRetCPDesc15V2 = string;
export type TSRetCSLLDesc15V2 = string;
export type TSRetIRRFDesc15V2 = string;
export type TSRodagem = string;
export type TSSentido = string;
export type TSSerie = string;
export type TSServDesc15V2 = string;
export type TSString = string;
export type TSStringComQuebraDeLinha = string;
export type TSTipoAmbiente = string;
export type TSTipoCST = string;
export type TSTipoRetPISCOFINS = string;
export type TSTotNFIBSCBSDesc15V2 = string;
export type TSTribISSQN = string;
export type TSValorCBSDesc15V2 = string;
export type TSValorIBSMunDesc15V2 = string;
export type TSValorIBSUFDesc15V2 = string;
export type TSVerNFSeVia = string;
export type TSVersaoEmissor = string;
export type TStat = string;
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
export interface NFSeViaProc {
    XMLName: string;
    Content: TCNFSeViaProc;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"NFSeViaProc":[["XMLName","http://www.sped.fazenda.gov.br/nfsevia nfseViaProc","string",false],["Content","","TCNFSeViaProc",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TCCBS":[["PAliq","http://www.sped.fazenda.gov.br/nfsevia pAliq","TSPercCBSDesc2V2",false],["VCBS","http://www.sped.fazenda.gov.br/nfsevia vCBS","TSValorCBSDesc15V2",false]],"TCDescCondIncond":[["VDescIncond","http://www.sped.fazenda.gov.br/nfsevia vDescIncond,omitempty","TSDescIncondDesc15V2",false],["VDescCond","http://www.sped.fazenda.gov.br/nfsevia vDescCond,omitempty","TSDescCondDesc15V2",false]],"TCExigSusp":[["TpSusp","http://www.sped.fazenda.gov.br/nfsevia tpSusp","TSOpExigSuspensa",false],["NProcesso","http://www.sped.fazenda.gov.br/nfsevia nProcesso","TSNumProcExigSuspensa",false]],"TCExplVia":[["CategVeic","http://www.sped.fazenda.gov.br/nfsevia categVeic","TSCategoriaVeiculo",false],["Sentido","http://www.sped.fazenda.gov.br/nfsevia sentido","TSSentido",false],["Placa","http://www.sped.fazenda.gov.br/nfsevia placa","TSPlaca",false],["CodAcessoPed","http://www.sped.fazenda.gov.br/nfsevia codAcessoPed","TSCodAcessoPedagio",false],["ModPassagem","http://www.sped.fazenda.gov.br/nfsevia modPassagem","TSModPassagem",false],["CodContrato","http://www.sped.fazenda.gov.br/nfsevia codContrato","TSCodContrato",false],["XInfComp","http://www.sped.fazenda.gov.br/nfsevia xInfComp,omitempty","TSDesc2000",false]],"TCFornec":[["CNPJ","http://www.sped.fazenda.gov.br/nfsevia CNPJ","TSCNPJFornec",false],["XNome","http://www.sped.fazenda.gov.br/nfsevia xNome,omitempty","TSNomeFornecDesc150",false],["CMun","http://www.sped.fazenda.gov.br/nfsevia cMun","TSMunFornec",false]],"TCGIBS":[["VIBSTot","http://www.sped.fazenda.gov.br/nfsevia vIBSTot","TSIBSTotDesc15V2",false],["UF","http://www.sped.fazenda.gov.br/nfsevia uf","TCIBSUF",false],["Mun","http://www.sped.fazenda.gov.br/nfsevia mun","TCIBSMun",false]],"TCIBSCBS":[["CST","http://www.sped.fazenda.gov.br/nfsevia CST","TSCodCST",false],["CClassTrib","http://www.sped.fazenda.gov.br/nfsevia cClassTrib","TSCodClassTrib",false],["CIndOp","http://www.sped.fazenda.gov.br/nfsevia cIndOp","TSIndOperacao",false],["VBC","http://www.sped.fazenda.gov.br/nfsevia vBC","TSBCIBSCBSDesc15V2",false],["VLiq","http://www.sped.fazenda.gov.br/nfsevia vLiq","TSLiqIBSCBSDesc15V2",false],["VTotNF","http://www.sped.fazenda.gov.br/nfsevia vTotNF","TSTotNFIBSCBSDesc15V2",false],["GIBS","http://www.sped.fazenda.gov.br/nfsevia gIBS","TCGIBS",false],["GCBS","http://www.sped.fazenda.gov.br/nfsevia gCBS","TCCBS",false]],"TCIBSMun":[["PAliqEfetMun","http://www.sped.fazenda.gov.br/nfsevia pAliqEfetMun","TSAliqEfetMunDesc2V2",false],["VIBSMun","http://www.sped.fazenda.gov.br/nfsevia vIBSMun","TSValorIBSMunDesc15V2",false]],"TCIBSUF":[["PAliqEfetUF","http://www.sped.fazenda.gov.br/nfsevia pAliqEfetUF","TSAliqEfetUFDesc2V2",false],["VIBSUF","http://www.sped.fazenda.gov.br/nfsevia vIBSUF","TSValorIBSUFDesc15V2",false]],"TCISSQN":[["VBC","http://www.sped.fazenda.gov.br/nfsevia vBC","TSBCDesc15V2",false],["PAliq","http://www.sped.fazenda.gov.br/nfsevia pAliq","TSAliqDesc2V2",false],["VISSQN","http://www.sped.fazenda.gov.br/nfsevia vISSQN","TSISSQNDesc15V2",false]],"TCInfNFSeVia":[["ID","id,attr","TSIDNFSeVia",false],["TpAmb","http://www.sped.fazenda.gov.br/nfsevia tpAmb","TSTipoAmbiente",false],["VerAplic","http://www.sped.fazenda.gov.br/nfsevia verAplic","TSVersaoEmissor",false],["CStat","http://www.sped.fazenda.gov.br/nfsevia cStat","TStat",false],["DhEmi","http://www.sped.fazenda.gov.br/nfsevia dhEmi","TSEmissaoDateTimeUTC",false],["DhCompet","http://www.sped.fazenda.gov.br/nfsevia dhCompet","TSCompetenciaDateTimeUTC",false],["Subst","http://www.sped.fazenda.gov.br/nfsevia subst,omitempty","TCSubst",false],["Fornec","http://www.sped.fazenda.gov.br/nfsevia fornec","TCFornec",false],["Serv","http://www.sped.fazenda.gov.br/nfsevia serv","TCServ",false],["Valores","http://www.sped.fazenda.gov.br/nfsevia valores","TCValores",false]],"TCInfProtNFSeVia":[["InfProt","http://www.sped.fazenda.gov.br/nfsevia infProt","TCProtNFSeVia",false]],"TCNFSeVia":[["Versao","versao,attr","TSVerNFSeVia",false],["InfNFSeVia","http://www.sped.fazenda.gov.br/nfsevia infNFSeVia","TCInfNFSeVia",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TCNFSeViaProc":[["NFSeVia","http://www.sped.fazenda.gov.br/nfsevia NFSeVia","TCNFSeVia",false],["ProtNFSeVia","http://www.sped.fazenda.gov.br/nfsevia protNFSeVia","TCInfProtNFSeVia",false]],"TCPiscofins":[["CST","http://www.sped.fazenda.gov.br/nfsevia CST","TSTipoCST",false],["VBCPISCOFINS","http://www.sped.fazenda.gov.br/nfsevia vBCPisCofins,omitempty","TSBCPISCOFINSDesc15V2",false],["PAliqPIS","http://www.sped.fazenda.gov.br/nfsevia pAliqPis,omitempty","TSAliqPISDesc2V2",false],["PAliqCOFINS","http://www.sped.fazenda.gov.br/nfsevia pAliqCofins,omitempty","TSAliqCOFINSDesc2V2",false],["VPIS","http://www.sped.fazenda.gov.br/nfsevia vPis,omitempty","TSPISDesc15V2",false],["VCOFINS","http://www.sped.fazenda.gov.br/nfsevia vCofins,omitempty","TSCOFINSDesc15V2",false]],"TCProtNFSeVia":[["TpAmb","http://www.sped.fazenda.gov.br/nfsevia tpAmb","TSTipoAmbiente",false],["VerAplic","http://www.sped.fazenda.gov.br/nfsevia verAplic","TSVersaoEmissor",false],["ChNFSeVia","http://www.sped.fazenda.gov.br/nfsevia chNFSeVia","TSChaveNFSeVia",false],["DhRecbto","http://www.sped.fazenda.gov.br/nfsevia dhRecbto","TSDateTimeUTC",false],["NProt","http://www.sped.fazenda.gov.br/nfsevia nProt","TSNumProtocolo",false]],"TCServ":[["CLocOper","http://www.sped.fazenda.gov.br/nfsevia cLocOper","TSLocOperCodMunIBGE",false],["XLocOper","http://www.sped.fazenda.gov.br/nfsevia xLocOper","TSLocOperDesc150",false],["CPracaEmi","http://www.sped.fazenda.gov.br/nfsevia cPracaEmi","TSPracaEmiCodigo",false],["XPracaEmi","http://www.sped.fazenda.gov.br/nfsevia xPracaEmi","TSPracaEmiDesc150",false],["KmPracaEmi","http://www.sped.fazenda.gov.br/nfsevia kmPracaEmi","TSKmPracaEmi",false],["CLocEmi","http://www.sped.fazenda.gov.br/nfsevia cLocEmi","TSLocEmiCodMunIBGE",false],["XLocEmi","http://www.sped.fazenda.gov.br/nfsevia xLocEmi","TSLocEmiDesc150",false],["NNFSeVia","http://www.sped.fazenda.gov.br/nfsevia nNFSeVia","TSNumNFSeVia",false],["Serie","http://www.sped.fazenda.gov.br/nfsevia serie","TSSerie",false],["CTribNac","http://www.sped.fazenda.gov.br/nfsevia cTribNac","TSCodTribNac",false],["CNBS","http://www.sped.fazenda.gov.br/nfsevia cNBS","TSNBS",false],["ExplVia","http://www.sped.fazenda.gov.br/nfsevia explVia","TCExplVia",false]],"TCSubst":[["ChSubstda","http://www.sped.fazenda.gov.br/nfsevia chSubstda","TSChaveNFSeVia",false],["CMotivo","http://www.sped.fazenda.gov.br/nfsevia cMotivo","TSMotivoSubstituicao",false],["XMotivo","http://www.sped.fazenda.gov.br/nfsevia xMotivo,omitempty","TSDescricaoMotivoSubstituicao",false]],"TCTrib":[["ISSQN","http://www.sped.fazenda.gov.br/nfsevia issqn","TCISSQN",false],["TribFed","http://www.sped.fazenda.gov.br/nfsevia tribFed,omitempty","TCTribFed",false],["Ibscbs","http://www.sped.fazenda.gov.br/nfsevia ibscbs,omitempty","TCIBSCBS",false]],"TCTribFed":[["Piscofins","http://www.sped.fazenda.gov.br/nfsevia piscofins,omitempty","TCPiscofins",false]],"TCValores":[["VServ","http://www.sped.fazenda.gov.br/nfsevia vServ","TSServDesc15V2",false],["ModPagamento","http://www.sped.fazenda.gov.br/nfsevia modPagamento","TSModPagamento",false],["VDescCondIncond","http://www.sped.fazenda.gov.br/nfsevia vDescCondIncond,omitempty","TCDescCondIncond",false],["Trib","http://www.sped.fazenda.gov.br/nfsevia trib","TCTrib",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
