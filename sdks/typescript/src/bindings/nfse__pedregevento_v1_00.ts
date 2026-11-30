export interface RawElement { XmlName: string; Attrs: ReadonlyArray<XmlAttribute>; InnerXML: string }
export interface XmlAttribute { Name: string; Value: string }
export interface TCAtvEvento {
    Desc: TSDesc255;
    DtIni: Date;
    DtFim: Date;
    ID?: TSIdeEvento;
    End?: TCEnderecoSimples;
}
export interface TCBeneficioMunicipal {
    TpBM: TSOpTipoBM;
    NBM: TSNumBeneficioMunicipal;
    VRedBCBM?: TSDec15V2;
    PRedBCBM?: TSDec3V2;
}
export interface TCCServ {
    CTribNac: TSCodTribNac;
    CTribMun?: TCCodTribMun;
    XDescServ: TSDesc2000;
    CNBS?: TSCodNBS;
    CIntContrib?: TSCodigoInternoContribuinte;
}
export type TCCodTribMun = string;
export interface TCComExterior {
    MdPrestacao: TSModoPrestacao;
    VincPrest: TSVincPrest;
    TpMoeda: TSCodMoeda;
    VServMoeda: TSDec15V2;
    MecAFComexP: TSMecAFComExPrest;
    MecAFComexT: TSMecAFComExToma;
    MovTempBens: TSMovTempBens;
    NDI?: TSNumDocImport;
    NRE?: TSNumRegExport;
    Mdic: TSEnvMDIC;
}
export interface TCDPS {
    Versao: TVerNFSe;
    InfDPS: TCInfDPS;
    Signature?: SignatureType;
}
export interface TCDocDedRed {
    ChNFSe?: TSChaveNFSe;
    ChNFe?: TSChaveNFe;
    NFSeMun?: TCDocOutNFSe;
    NFNFS?: TCDocNFNFS;
    NDocFisc?: TSDesc255;
    NDoc?: TSDesc255;
    TpDedRed: TSIdeDedRed;
    XDescOutDed?: TSDescOutDedRed;
    DtEmiDoc: Date;
    VDedutivelRedutivel: TSDec15V2;
    VDeducaoReducao: TSDec15V2;
    Fornec?: TCInfoPessoa;
}
export interface TCDocNFNFS {
    NNFS: TSNum7Dig;
    ModNFS: TSNum15Dig;
    SerieNFS: TSSerieNFNFS;
}
export interface TCDocOutNFSe {
    CMunNFSeMun: TSCodMunIBGE;
    NNFSeMun: TSNum15Dig;
    CVerifNFSeMun: TSCodVerificacao;
}
export interface TCEmitente {
    CNPJ?: TSCNPJ;
    CPF?: TSCPF;
    IM?: TSInscMun;
    XNome: TSNomeRazaoSocial;
    XFant?: TSNomeFantasia;
    EnderNac: TCEnderecoEmitente;
    Fone?: TSTelefone;
    Email?: TSEmail;
}
export interface TCEnderExt {
    CPais: TSCodPaisISO;
    CEndPost: TSCodigoEndPostal;
    XCidade: TSCidade;
    XEstProvReg: TSEstadoProvRegiao;
}
export interface TCEnderExtSimples {
    CEndPost: TSCodigoEndPostal;
    XCidade: TSCidade;
    XEstProvReg: TSEstadoProvRegiao;
}
export interface TCEnderNac {
    CMun: TSCodMunIBGE;
    CEP: TSCEP;
}
export interface TCEnderObraEvento {
    CEndPost: TSCodigoEndPostal;
    XLgr: TSLogradouro;
    Nro: TSNumeroEndereco;
    XCpl?: TSComplementoEndereco;
    XBairro: TSBairro;
    XCidade: TSCidade;
    XEstProvReg: TSEstadoProvRegiao;
}
export interface TCEndereco {
    EndNac?: TCEnderNac;
    EndExt?: TCEnderExt;
    XLgr: TSLogradouro;
    Nro: TSNumeroEndereco;
    XCpl?: TSComplementoEndereco;
    XBairro: TSBairro;
}
export interface TCEnderecoEmitente {
    XLgr: TSLogradouro;
    Nro: TSNumeroEndereco;
    XCpl?: TSComplementoEndereco;
    XBairro: TSBairro;
    CMun: TSCodMunIBGE;
    UF: TSUF;
    CEP: TSCEP;
}
export interface TCEnderecoSimples {
    CEP?: TSCEP;
    EndExt?: TCEnderExtSimples;
    XLgr: TSLogradouro;
    Nro: TSNumeroEndereco;
    XCpl?: TSComplementoEndereco;
    XBairro: TSBairro;
}
export interface TCEvento {
    Versao: TVerNFSe;
    InfEvento: TCInfEvento;
    Signature: SignatureType;
}
export interface TCExigSuspensa {
    TpSusp: TSOpExigSuspensa;
    NProcesso: TSNumProcExigSuspensa;
}
export interface TCExploracaoRodoviaria {
    CategVeic: TSCategVeic;
    NEixos: TSNumEixos;
    Rodagem: TSRodagem;
    Sentido: TSSentido;
    Placa: TSPlaca;
    CodAcessoPed: TSCodAcessoPed;
    CodContrato: TSCodContrato;
}
export interface TCInfDPS {
    ID: TSIDDPS;
    TpAmb: TSTipoAmbiente;
    DhEmi: TSDateTimeUTC;
    VerAplic: TSVerAplic;
    Serie: TSSerieDPS;
    NDPS: TSNumDPS;
    DCompet: TSData;
    TpEmit: TSEmitenteDPS;
    CLocEmi: TSCodMunIBGE;
    Subst?: TCSubstituicao;
    Prest: TCInfoPrestador;
    Toma?: TCInfoPessoa;
    Interm?: TCInfoPessoa;
    Serv: TCServ;
    Valores: TCInfoValores;
}
export interface TCInfEvento {
    ID: TSIDEvento;
    VerAplic?: TSVerAplic;
    AmbGer: TSAmbGeradorEvt;
    NSeqEvento: TSNum3Dig;
    DhProc: TSDateTimeUTC;
    NDFSe: TSNumDFe;
    PedRegEvento: TCPedRegEvt;
}
export interface TCInfNFSe {
    ID: TSIDNFSe;
    XLocEmi: TSDesc150;
    XLocPrestacao: TSDesc150;
    NNFSe: TSNNFSe;
    CLocIncid?: TSCodMunIBGE;
    XLocIncid?: TSDesc150;
    XTribNac: TSDesc600;
    XTribMun?: TSDesc600;
    XNBS?: TSDesc600;
    VerAplic: TSVerAplic;
    AmbGer: TSAmbGeradorNFSe;
    TpEmis: TSTipoEmissao;
    ProcEmi?: TSProcEmissao;
    CStat: TStat;
    DhProc: TSDateTimeUTC;
    NDFSe: TSNDFSe;
    Emit: TCEmitente;
    Valores: TCValoresNFSe;
    DPS: TCDPS;
}
export interface TCInfPedReg {
    ID: TSIDPedRefEvt;
    TpAmb: TSTipoAmbiente;
    VerAplic: TSVerAplic;
    DhEvento: TSDateTimeUTC;
    CNPJAutor?: TSCNPJ;
    CPFAutor?: TSCPF;
    ChNFSe: TSChaveNFSe;
    E101101?: TE101101;
    E105102?: TE105102;
    E101103?: TE101103;
    E105104?: TE105104;
    E105105?: TE105105;
    E202201?: TE202201;
    E203202?: TE203202;
    E204203?: TE204203;
    E205204?: TE205204;
    E202205?: TE202205;
    E203206?: TE203206;
    E204207?: TE204207;
    E205208?: TE205208;
    E305101?: TE305101;
    E305102?: TE305102;
    E305103?: TE305103;
}
export interface TCInfoCompl {
    IDDocTec?: TSDRT;
    DocRef?: TSDesc255;
    XInfComp?: TSDescInfCompl;
}
export interface TCInfoDedRed {
    PDR?: TSDec3V2;
    VDR?: TSDec15V2;
    Documentos?: TCListaDocDedRed;
}
export interface TCInfoEventoAnulacaoRejeicao {
    CPFAgTrib: TSCPF;
    IDEvManifRej: TSIDNumEvento;
    XMotivo: TSMotivo;
}
export interface TCInfoEventoRejeicao {
    CMotivo: TSCodMotivoRejeicao;
    XMotivo?: TSMotivo;
}
export interface TCInfoObra {
    CObra?: TSCodObra;
    InscImobFisc?: TSInscImobFisc;
    End?: TCEnderecoSimples;
}
export interface TCInfoPessoa {
    CNPJ?: TSCNPJ;
    CPF?: TSCPF;
    NIF?: TSNIF;
    CNaoNIF?: TSCodNaoNIF;
    CAEPF?: TSCAEPF;
    IM?: TSInscMun;
    XNome: TSNomeRazaoSocial;
    End?: TCEndereco;
    Fone?: TSTelefone;
    Email?: TSEmail;
}
export interface TCInfoPrestador {
    CNPJ?: TSCNPJ;
    CPF?: TSCPF;
    NIF?: TSNIF;
    CNaoNIF?: TSCodNaoNIF;
    CAEPF?: TSCAEPF;
    IM?: TSInscMun;
    XNome?: TSNomeRazaoSocial;
    End?: TCEndereco;
    Fone?: TSTelefone;
    Email?: TSEmail;
    RegTrib: TCRegTrib;
}
export interface TCInfoTributacao {
    TribMun: TCTribMunicipal;
    TribFed?: TCTribFederal;
    TotTrib: TCTribTotal;
}
export interface TCInfoValores {
    VServPrest: TCVServPrest;
    VDescCondIncond?: TCVDescCondIncond;
    VDedRed?: TCInfoDedRed;
    Trib: TCInfoTributacao;
}
export interface TCListaDocDedRed {
    DocDedRed: ReadonlyArray<TCDocDedRed>;
}
export interface TCListaEventos {
    CodEvento: ReadonlyArray<TSCodigoEventoNFSe>;
}
export interface TCLocPrest {
    CLocPrestacao?: TSCodMunIBGE;
    CPaisPrestacao?: TSCodPaisISO;
}
export interface TCLocacaoSublocacao {
    Categ: TSCategoriaServico;
    Objeto: TCObjetoLocacao;
    Extensao: TSExtensaoTotal;
    NPostes: TSNumeroPostes;
}
export interface TCNFSe {
    Versao: TVerNFSe;
    InfNFSe: TCInfNFSe;
    Signature: SignatureType;
}
export type TCObjetoLocacao = string;
export interface TCPedRegEvt {
    Versao: TVerNFSe;
    InfPedReg: TCInfPedReg;
    Signature?: SignatureType;
}
export interface TCRegTrib {
    OpSimpNac: TSOpSimpNac;
    RegApTribSN?: TSRegimeApuracaoSimpNac;
    RegEspTrib: TSRegEspTrib;
}
export interface TCServ {
    LocPrest: TCLocPrest;
    CServ: TCCServ;
    ComExt?: TCComExterior;
    Lsadppu?: TCLocacaoSublocacao;
    Obra?: TCInfoObra;
    AtvEvento?: TCAtvEvento;
    ExplRod?: TCExploracaoRodoviaria;
    InfoCompl?: TCInfoCompl;
}
export interface TCSubstituicao {
    ChSubstda: TSChaveNFSe;
    CMotivo: TSCodJustSubst;
    XMotivo?: TSMotivo;
}
export interface TCTribFederal {
    Piscofins?: TCTribOutrosPISCOFINS;
    VRetCP?: TSDec15V2;
    VRetIRRF?: TSDec15V2;
    VRetCSLL?: TSDec15V2;
}
export interface TCTribMunicipal {
    TribISSQN: TSTribISSQN;
    CPaisResult?: TSCodPaisISO;
    BM?: TCBeneficioMunicipal;
    ExigSusp?: TCExigSuspensa;
    TpImunidade?: TSTipoImunidadeISSQN;
    PAliq?: TSDec1V2;
    TpRetISSQN: TSTipoRetISSQN;
}
export interface TCTribOutrosPISCOFINS {
    CST: TSTipoCST;
    VBCPISCOFINS?: TSDec15V2;
    PAliqPIS?: TSDec2V2;
    PAliqCOFINS?: TSDec2V2;
    VPIS?: TSDec15V2;
    VCOFINS?: TSDec15V2;
    TpRetPISCOFINS?: TSTipoRetPISCOFINS;
}
export interface TCTribTotal {
    VTotTrib?: TCTribTotalMonet;
    PTotTrib?: TCTribTotalPercent;
    IndTotTrib?: TSTipoIndTotTrib;
    PTotTribSN?: TSDec2V2;
}
export interface TCTribTotalMonet {
    VTotTribFed: TSDec15V2;
    VTotTribEst: TSDec15V2;
    VTotTribMun: TSDec15V2;
}
export interface TCTribTotalPercent {
    PTotTribFed: TSDec3V2;
    PTotTribEst: TSDec3V2;
    PTotTribMun: TSDec3V2;
}
export interface TCVDescCondIncond {
    VDescIncond?: TSDec15V2;
    VDescCond?: TSDec15V2;
}
export interface TCVServPrest {
    VReceb?: TSDec15V2;
    VServ: TSDec15V2;
}
export interface TCValoresNFSe {
    VCalcDR?: TSDec15V2;
    TpBM?: TSDesc40;
    VCalcBM?: TSDec15V2;
    VBC?: TSDec15V2;
    PAliqAplic?: TSDec1V2;
    VISSQN?: TSDec15V2;
    VTotalRet?: TSDec15V2;
    VLiq: TSDec15V2;
    XOutInf?: TSDesc2000;
}
export interface TE101101 {
    XDesc: string;
    CMotivo: TSCodJustCanc;
    XMotivo: TSMotivo;
}
export interface TE101103 {
    XDesc: string;
    CMotivo: TSCodJustAnaliseFiscalCanc;
    XMotivo: TSMotivo;
}
export interface TE105102 {
    XDesc: string;
    CMotivo: TSCodJustSubst;
    XMotivo?: TSMotivo;
    ChSubstituta: TSChaveNFSe;
}
export interface TE105104 {
    XDesc: string;
    CPFAgTrib: TSCPF;
    NProcAdm?: TSNumProcAdmAnaliseFiscalCanc;
    CMotivo: TSCodJustAnaliseFiscalCancDef;
    XMotivo: TSMotivo;
}
export interface TE105105 {
    XDesc: string;
    CPFAgTrib: TSCPF;
    NProcAdm?: TSNumProcAdmAnaliseFiscalCanc;
    CMotivo: TSCodJustAnaliseFiscalCancIndef;
    XMotivo: TSMotivo;
}
export interface TE202201 {
    XDesc: string;
}
export interface TE202205 {
    XDesc: string;
    InfRej: TCInfoEventoRejeicao;
}
export interface TE203202 {
    XDesc: string;
}
export interface TE203206 {
    XDesc: string;
    InfRej: TCInfoEventoRejeicao;
}
export interface TE204203 {
    XDesc: string;
}
export interface TE204207 {
    XDesc: string;
    InfRej: TCInfoEventoRejeicao;
}
export interface TE205204 {
    XDesc: string;
}
export interface TE205208 {
    XDesc: string;
    InfAnRej: TCInfoEventoAnulacaoRejeicao;
}
export interface TE305101 {
    XDesc: string;
    CPFAgTrib: TSCPF;
    NProcAdm: TSNumProcAdmAnaliseFiscalCanc;
    XProcAdm: TSMotivo;
}
export interface TE305102 {
    XDesc: string;
    CPFAgTrib: TSCPF;
    XMotivo: TSMotivo;
    CodEvento: TSCodigoEventoNFSe;
}
export interface TE305103 {
    XDesc: string;
    CPFAgTrib: TSCPF;
    IDBloqOfic: TSIDNumEvento;
}
export type TSAmbGeradorEvt = string;
export type TSAmbGeradorNFSe = string;
export type TSBairro = string;
export type TSCAEPF = string;
export type TSCEP = string;
export type TSCNPJ = string;
export type TSCPF = string;
export type TSCategVeic = string;
export type TSCategoriaServico = string;
export type TSChaveNFSe = string;
export type TSChaveNFe = string;
export type TSCidade = string;
export type TSCodAcessoPed = string;
export type TSCodAutorManifestacao = string;
export type TSCodContrato = string;
export type TSCodJustAnaliseFiscalCanc = string;
export type TSCodJustAnaliseFiscalCancDef = string;
export type TSCodJustAnaliseFiscalCancIndef = string;
export type TSCodJustCanc = string;
export type TSCodJustSubst = string;
export type TSCodMoeda = string;
export type TSCodMotivoRejeicao = string;
export type TSCodMunIBGE = string;
export type TSCodNBS = string;
export type TSCodNaoNIF = string;
export type TSCodObra = string;
export type TSCodPaisISO = string;
export type TSCodTribNac = string;
export type TSCodVerificacao = string;
export type TSCodigoEndPostal = string;
export type TSCodigoEventoNFSe = string;
export type TSCodigoInternoContribuinte = string;
export type TSComplementoEndereco = string;
export type TSDRT = string;
export type TSData = string;
export type TSDataCNC = string;
export type TSDateTimeUTC = string;
export type TSDec15V2 = string;
export type TSDec1V2 = string;
export type TSDec2V2 = string;
export type TSDec3V2 = string;
export type TSDesc1000 = string;
export type TSDesc150 = string;
export type TSDesc2000 = string;
export type TSDesc255 = string;
export type TSDesc40 = string;
export type TSDesc600 = string;
export type TSDescInfCompl = string;
export type TSDescOutDedRed = string;
export type TSEmail = string;
export type TSEmitenteDPS = string;
export type TSEnderCompletoExt = string;
export type TSEnvMDIC = string;
export type TSEstadoProvRegiao = string;
export type TSExtensaoTotal = string;
export type TSIDCNC = string;
export type TSIDDPS = string;
export type TSIDEvento = string;
export type TSIDNFSe = string;
export type TSIDNumEvento = string;
export type TSIDPedRefEvt = string;
export type TSIdeDedRed = string;
export type TSIdeEvento = string;
export type TSInscImobFisc = string;
export type TSInscMun = string;
export type TSLogradouro = string;
export type TSMecAFComExPrest = string;
export type TSMecAFComExToma = string;
export type TSModoPrestacao = string;
export type TSMotivo = string;
export type TSMotivoSituacaoCadastroContribuinte = string;
export type TSMovTempBens = string;
export type TSNDFSe = string;
export type TSNIF = string;
export type TSNNFSe = string;
export type TSNomeFantasia = string;
export type TSNomeRazaoSocial = string;
export type TSNum14Dig = string;
export type TSNum15Dig = string;
export type TSNum3Dig = string;
export type TSNum7Dig = string;
export type TSNumBeneficioMunicipal = string;
export type TSNumDFe = string;
export type TSNumDPS = string;
export type TSNumDocImport = string;
export type TSNumEixos = string;
export type TSNumProcAdmAnaliseFiscalCanc = string;
export type TSNumProcExigSuspensa = string;
export type TSNumProcesso = string;
export type TSNumRegExport = string;
export type TSNumeroEndereco = string;
export type TSNumeroPostes = string;
export type TSOpConsumServ = string;
export type TSOpExigSuspensa = string;
export type TSOpSNLimUltrap = string;
export type TSOpSimpNac = string;
export type TSOpTipoBM = string;
export type TSPlaca = string;
export type TSProcEmissao = string;
export type TSRegEspTrib = string;
export type TSRegimeApuracaoSimpNac = string;
export type TSRodagem = string;
export type TSSentido = string;
export type TSSerieDPS = string;
export type TSSerieNFNFS = string;
export type TSSituacaoCadastroContribuinte = string;
export type TSSituacaoCadastroContribuinteCNC = string;
export type TSSituacaoEmissaoNFSe = string;
export type TSString = string;
export type TSStringComQuebraDeLinha = string;
export type TSTelefone = string;
export type TSTipoAmbiente = string;
export type TSTipoCST = string;
export type TSTipoEmissao = string;
export type TSTipoImunidadeISSQN = string;
export type TSTipoIndTotTrib = string;
export type TSTipoRetISSQN = string;
export type TSTipoRetPISCOFINS = string;
export type TSTribISSQN = string;
export type TSUF = string;
export type TSVerAplic = string;
export type TSVincPrest = string;
export type TStat = string;
export type TVerNFSe = string;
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
export type Date = string;
export type String = string;
export interface PedRegEvento {
    XMLName: string;
    Content: TCPedRegEvt;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"PedRegEvento":[["XMLName","http://www.sped.fazenda.gov.br/nfse pedRegEvento","string",false],["Content","","TCPedRegEvt",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TCAtvEvento":[["Desc","http://www.sped.fazenda.gov.br/nfse desc","TSDesc255",false],["DtIni","http://www.sped.fazenda.gov.br/nfse dtIni","Date",false],["DtFim","http://www.sped.fazenda.gov.br/nfse dtFim","Date",false],["ID","http://www.sped.fazenda.gov.br/nfse id,omitempty","TSIdeEvento",false],["End","http://www.sped.fazenda.gov.br/nfse end,omitempty","TCEnderecoSimples",false]],"TCBeneficioMunicipal":[["TpBM","http://www.sped.fazenda.gov.br/nfse tpBM","TSOpTipoBM",false],["NBM","http://www.sped.fazenda.gov.br/nfse nBM","TSNumBeneficioMunicipal",false],["VRedBCBM","http://www.sped.fazenda.gov.br/nfse vRedBCBM,omitempty","TSDec15V2",false],["PRedBCBM","http://www.sped.fazenda.gov.br/nfse pRedBCBM,omitempty","TSDec3V2",false]],"TCCServ":[["CTribNac","http://www.sped.fazenda.gov.br/nfse cTribNac","TSCodTribNac",false],["CTribMun","http://www.sped.fazenda.gov.br/nfse cTribMun,omitempty","TCCodTribMun",false],["XDescServ","http://www.sped.fazenda.gov.br/nfse xDescServ","TSDesc2000",false],["CNBS","http://www.sped.fazenda.gov.br/nfse cNBS,omitempty","TSCodNBS",false],["CIntContrib","http://www.sped.fazenda.gov.br/nfse cIntContrib,omitempty","TSCodigoInternoContribuinte",false]],"TCComExterior":[["MdPrestacao","http://www.sped.fazenda.gov.br/nfse mdPrestacao","TSModoPrestacao",false],["VincPrest","http://www.sped.fazenda.gov.br/nfse vincPrest","TSVincPrest",false],["TpMoeda","http://www.sped.fazenda.gov.br/nfse tpMoeda","TSCodMoeda",false],["VServMoeda","http://www.sped.fazenda.gov.br/nfse vServMoeda","TSDec15V2",false],["MecAFComexP","http://www.sped.fazenda.gov.br/nfse mecAFComexP","TSMecAFComExPrest",false],["MecAFComexT","http://www.sped.fazenda.gov.br/nfse mecAFComexT","TSMecAFComExToma",false],["MovTempBens","http://www.sped.fazenda.gov.br/nfse movTempBens","TSMovTempBens",false],["NDI","http://www.sped.fazenda.gov.br/nfse nDI,omitempty","TSNumDocImport",false],["NRE","http://www.sped.fazenda.gov.br/nfse nRE,omitempty","TSNumRegExport",false],["Mdic","http://www.sped.fazenda.gov.br/nfse mdic","TSEnvMDIC",false]],"TCDPS":[["Versao","versao,attr","TVerNFSe",false],["InfDPS","http://www.sped.fazenda.gov.br/nfse infDPS","TCInfDPS",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TCDocDedRed":[["ChNFSe","http://www.sped.fazenda.gov.br/nfse chNFSe,omitempty","TSChaveNFSe",false],["ChNFe","http://www.sped.fazenda.gov.br/nfse chNFe,omitempty","TSChaveNFe",false],["NFSeMun","http://www.sped.fazenda.gov.br/nfse NFSeMun,omitempty","TCDocOutNFSe",false],["NFNFS","http://www.sped.fazenda.gov.br/nfse NFNFS,omitempty","TCDocNFNFS",false],["NDocFisc","http://www.sped.fazenda.gov.br/nfse nDocFisc,omitempty","TSDesc255",false],["NDoc","http://www.sped.fazenda.gov.br/nfse nDoc,omitempty","TSDesc255",false],["TpDedRed","http://www.sped.fazenda.gov.br/nfse tpDedRed","TSIdeDedRed",false],["XDescOutDed","http://www.sped.fazenda.gov.br/nfse xDescOutDed,omitempty","TSDescOutDedRed",false],["DtEmiDoc","http://www.sped.fazenda.gov.br/nfse dtEmiDoc","Date",false],["VDedutivelRedutivel","http://www.sped.fazenda.gov.br/nfse vDedutivelRedutivel","TSDec15V2",false],["VDeducaoReducao","http://www.sped.fazenda.gov.br/nfse vDeducaoReducao","TSDec15V2",false],["Fornec","http://www.sped.fazenda.gov.br/nfse fornec,omitempty","TCInfoPessoa",false]],"TCDocNFNFS":[["NNFS","http://www.sped.fazenda.gov.br/nfse nNFS","TSNum7Dig",false],["ModNFS","http://www.sped.fazenda.gov.br/nfse modNFS","TSNum15Dig",false],["SerieNFS","http://www.sped.fazenda.gov.br/nfse serieNFS","TSSerieNFNFS",false]],"TCDocOutNFSe":[["CMunNFSeMun","http://www.sped.fazenda.gov.br/nfse cMunNFSeMun","TSCodMunIBGE",false],["NNFSeMun","http://www.sped.fazenda.gov.br/nfse nNFSeMun","TSNum15Dig",false],["CVerifNFSeMun","http://www.sped.fazenda.gov.br/nfse cVerifNFSeMun","TSCodVerificacao",false]],"TCEmitente":[["CNPJ","http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty","TSCNPJ",false],["CPF","http://www.sped.fazenda.gov.br/nfse CPF,omitempty","TSCPF",false],["IM","http://www.sped.fazenda.gov.br/nfse IM,omitempty","TSInscMun",false],["XNome","http://www.sped.fazenda.gov.br/nfse xNome","TSNomeRazaoSocial",false],["XFant","http://www.sped.fazenda.gov.br/nfse xFant,omitempty","TSNomeFantasia",false],["EnderNac","http://www.sped.fazenda.gov.br/nfse enderNac","TCEnderecoEmitente",false],["Fone","http://www.sped.fazenda.gov.br/nfse fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfse email,omitempty","TSEmail",false]],"TCEnderExt":[["CPais","http://www.sped.fazenda.gov.br/nfse cPais","TSCodPaisISO",false],["CEndPost","http://www.sped.fazenda.gov.br/nfse cEndPost","TSCodigoEndPostal",false],["XCidade","http://www.sped.fazenda.gov.br/nfse xCidade","TSCidade",false],["XEstProvReg","http://www.sped.fazenda.gov.br/nfse xEstProvReg","TSEstadoProvRegiao",false]],"TCEnderExtSimples":[["CEndPost","http://www.sped.fazenda.gov.br/nfse cEndPost","TSCodigoEndPostal",false],["XCidade","http://www.sped.fazenda.gov.br/nfse xCidade","TSCidade",false],["XEstProvReg","http://www.sped.fazenda.gov.br/nfse xEstProvReg","TSEstadoProvRegiao",false]],"TCEnderNac":[["CMun","http://www.sped.fazenda.gov.br/nfse cMun","TSCodMunIBGE",false],["CEP","http://www.sped.fazenda.gov.br/nfse CEP","TSCEP",false]],"TCEnderObraEvento":[["CEndPost","http://www.sped.fazenda.gov.br/nfse cEndPost","TSCodigoEndPostal",false],["XLgr","http://www.sped.fazenda.gov.br/nfse xLgr","TSLogradouro",false],["Nro","http://www.sped.fazenda.gov.br/nfse nro","TSNumeroEndereco",false],["XCpl","http://www.sped.fazenda.gov.br/nfse xCpl,omitempty","TSComplementoEndereco",false],["XBairro","http://www.sped.fazenda.gov.br/nfse xBairro","TSBairro",false],["XCidade","http://www.sped.fazenda.gov.br/nfse xCidade","TSCidade",false],["XEstProvReg","http://www.sped.fazenda.gov.br/nfse xEstProvReg","TSEstadoProvRegiao",false]],"TCEndereco":[["EndNac","http://www.sped.fazenda.gov.br/nfse endNac,omitempty","TCEnderNac",false],["EndExt","http://www.sped.fazenda.gov.br/nfse endExt,omitempty","TCEnderExt",false],["XLgr","http://www.sped.fazenda.gov.br/nfse xLgr","TSLogradouro",false],["Nro","http://www.sped.fazenda.gov.br/nfse nro","TSNumeroEndereco",false],["XCpl","http://www.sped.fazenda.gov.br/nfse xCpl,omitempty","TSComplementoEndereco",false],["XBairro","http://www.sped.fazenda.gov.br/nfse xBairro","TSBairro",false]],"TCEnderecoEmitente":[["XLgr","http://www.sped.fazenda.gov.br/nfse xLgr","TSLogradouro",false],["Nro","http://www.sped.fazenda.gov.br/nfse nro","TSNumeroEndereco",false],["XCpl","http://www.sped.fazenda.gov.br/nfse xCpl,omitempty","TSComplementoEndereco",false],["XBairro","http://www.sped.fazenda.gov.br/nfse xBairro","TSBairro",false],["CMun","http://www.sped.fazenda.gov.br/nfse cMun","TSCodMunIBGE",false],["UF","http://www.sped.fazenda.gov.br/nfse UF","TSUF",false],["CEP","http://www.sped.fazenda.gov.br/nfse CEP","TSCEP",false]],"TCEnderecoSimples":[["CEP","http://www.sped.fazenda.gov.br/nfse CEP,omitempty","TSCEP",false],["EndExt","http://www.sped.fazenda.gov.br/nfse endExt,omitempty","TCEnderExtSimples",false],["XLgr","http://www.sped.fazenda.gov.br/nfse xLgr","TSLogradouro",false],["Nro","http://www.sped.fazenda.gov.br/nfse nro","TSNumeroEndereco",false],["XCpl","http://www.sped.fazenda.gov.br/nfse xCpl,omitempty","TSComplementoEndereco",false],["XBairro","http://www.sped.fazenda.gov.br/nfse xBairro","TSBairro",false]],"TCEvento":[["Versao","versao,attr","TVerNFSe",false],["InfEvento","http://www.sped.fazenda.gov.br/nfse infEvento","TCInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TCExigSuspensa":[["TpSusp","http://www.sped.fazenda.gov.br/nfse tpSusp","TSOpExigSuspensa",false],["NProcesso","http://www.sped.fazenda.gov.br/nfse nProcesso","TSNumProcExigSuspensa",false]],"TCExploracaoRodoviaria":[["CategVeic","http://www.sped.fazenda.gov.br/nfse categVeic","TSCategVeic",false],["NEixos","http://www.sped.fazenda.gov.br/nfse nEixos","TSNumEixos",false],["Rodagem","http://www.sped.fazenda.gov.br/nfse rodagem","TSRodagem",false],["Sentido","http://www.sped.fazenda.gov.br/nfse sentido","TSSentido",false],["Placa","http://www.sped.fazenda.gov.br/nfse placa","TSPlaca",false],["CodAcessoPed","http://www.sped.fazenda.gov.br/nfse codAcessoPed","TSCodAcessoPed",false],["CodContrato","http://www.sped.fazenda.gov.br/nfse codContrato","TSCodContrato",false]],"TCInfDPS":[["ID","Id,attr","TSIDDPS",false],["TpAmb","http://www.sped.fazenda.gov.br/nfse tpAmb","TSTipoAmbiente",false],["DhEmi","http://www.sped.fazenda.gov.br/nfse dhEmi","TSDateTimeUTC",false],["VerAplic","http://www.sped.fazenda.gov.br/nfse verAplic","TSVerAplic",false],["Serie","http://www.sped.fazenda.gov.br/nfse serie","TSSerieDPS",false],["NDPS","http://www.sped.fazenda.gov.br/nfse nDPS","TSNumDPS",false],["DCompet","http://www.sped.fazenda.gov.br/nfse dCompet","TSData",false],["TpEmit","http://www.sped.fazenda.gov.br/nfse tpEmit","TSEmitenteDPS",false],["CLocEmi","http://www.sped.fazenda.gov.br/nfse cLocEmi","TSCodMunIBGE",false],["Subst","http://www.sped.fazenda.gov.br/nfse subst,omitempty","TCSubstituicao",false],["Prest","http://www.sped.fazenda.gov.br/nfse prest","TCInfoPrestador",false],["Toma","http://www.sped.fazenda.gov.br/nfse toma,omitempty","TCInfoPessoa",false],["Interm","http://www.sped.fazenda.gov.br/nfse interm,omitempty","TCInfoPessoa",false],["Serv","http://www.sped.fazenda.gov.br/nfse serv","TCServ",false],["Valores","http://www.sped.fazenda.gov.br/nfse valores","TCInfoValores",false]],"TCInfEvento":[["ID","Id,attr","TSIDEvento",false],["VerAplic","http://www.sped.fazenda.gov.br/nfse verAplic,omitempty","TSVerAplic",false],["AmbGer","http://www.sped.fazenda.gov.br/nfse ambGer","TSAmbGeradorEvt",false],["NSeqEvento","http://www.sped.fazenda.gov.br/nfse nSeqEvento","TSNum3Dig",false],["DhProc","http://www.sped.fazenda.gov.br/nfse dhProc","TSDateTimeUTC",false],["NDFSe","http://www.sped.fazenda.gov.br/nfse nDFSe","TSNumDFe",false],["PedRegEvento","http://www.sped.fazenda.gov.br/nfse pedRegEvento","TCPedRegEvt",false]],"TCInfNFSe":[["ID","Id,attr","TSIDNFSe",false],["XLocEmi","http://www.sped.fazenda.gov.br/nfse xLocEmi","TSDesc150",false],["XLocPrestacao","http://www.sped.fazenda.gov.br/nfse xLocPrestacao","TSDesc150",false],["NNFSe","http://www.sped.fazenda.gov.br/nfse nNFSe","TSNNFSe",false],["CLocIncid","http://www.sped.fazenda.gov.br/nfse cLocIncid,omitempty","TSCodMunIBGE",false],["XLocIncid","http://www.sped.fazenda.gov.br/nfse xLocIncid,omitempty","TSDesc150",false],["XTribNac","http://www.sped.fazenda.gov.br/nfse xTribNac","TSDesc600",false],["XTribMun","http://www.sped.fazenda.gov.br/nfse xTribMun,omitempty","TSDesc600",false],["XNBS","http://www.sped.fazenda.gov.br/nfse xNBS,omitempty","TSDesc600",false],["VerAplic","http://www.sped.fazenda.gov.br/nfse verAplic","TSVerAplic",false],["AmbGer","http://www.sped.fazenda.gov.br/nfse ambGer","TSAmbGeradorNFSe",false],["TpEmis","http://www.sped.fazenda.gov.br/nfse tpEmis","TSTipoEmissao",false],["ProcEmi","http://www.sped.fazenda.gov.br/nfse procEmi,omitempty","TSProcEmissao",false],["CStat","http://www.sped.fazenda.gov.br/nfse cStat","TStat",false],["DhProc","http://www.sped.fazenda.gov.br/nfse dhProc","TSDateTimeUTC",false],["NDFSe","http://www.sped.fazenda.gov.br/nfse nDFSe","TSNDFSe",false],["Emit","http://www.sped.fazenda.gov.br/nfse emit","TCEmitente",false],["Valores","http://www.sped.fazenda.gov.br/nfse valores","TCValoresNFSe",false],["DPS","http://www.sped.fazenda.gov.br/nfse DPS","TCDPS",false]],"TCInfPedReg":[["ID","Id,attr","TSIDPedRefEvt",false],["TpAmb","http://www.sped.fazenda.gov.br/nfse tpAmb","TSTipoAmbiente",false],["VerAplic","http://www.sped.fazenda.gov.br/nfse verAplic","TSVerAplic",false],["DhEvento","http://www.sped.fazenda.gov.br/nfse dhEvento","TSDateTimeUTC",false],["CNPJAutor","http://www.sped.fazenda.gov.br/nfse CNPJAutor,omitempty","TSCNPJ",false],["CPFAutor","http://www.sped.fazenda.gov.br/nfse CPFAutor,omitempty","TSCPF",false],["ChNFSe","http://www.sped.fazenda.gov.br/nfse chNFSe","TSChaveNFSe",false],["E101101","http://www.sped.fazenda.gov.br/nfse e101101,omitempty","TE101101",false],["E105102","http://www.sped.fazenda.gov.br/nfse e105102,omitempty","TE105102",false],["E101103","http://www.sped.fazenda.gov.br/nfse e101103,omitempty","TE101103",false],["E105104","http://www.sped.fazenda.gov.br/nfse e105104,omitempty","TE105104",false],["E105105","http://www.sped.fazenda.gov.br/nfse e105105,omitempty","TE105105",false],["E202201","http://www.sped.fazenda.gov.br/nfse e202201,omitempty","TE202201",false],["E203202","http://www.sped.fazenda.gov.br/nfse e203202,omitempty","TE203202",false],["E204203","http://www.sped.fazenda.gov.br/nfse e204203,omitempty","TE204203",false],["E205204","http://www.sped.fazenda.gov.br/nfse e205204,omitempty","TE205204",false],["E202205","http://www.sped.fazenda.gov.br/nfse e202205,omitempty","TE202205",false],["E203206","http://www.sped.fazenda.gov.br/nfse e203206,omitempty","TE203206",false],["E204207","http://www.sped.fazenda.gov.br/nfse e204207,omitempty","TE204207",false],["E205208","http://www.sped.fazenda.gov.br/nfse e205208,omitempty","TE205208",false],["E305101","http://www.sped.fazenda.gov.br/nfse e305101,omitempty","TE305101",false],["E305102","http://www.sped.fazenda.gov.br/nfse e305102,omitempty","TE305102",false],["E305103","http://www.sped.fazenda.gov.br/nfse e305103,omitempty","TE305103",false]],"TCInfoCompl":[["IDDocTec","http://www.sped.fazenda.gov.br/nfse idDocTec,omitempty","TSDRT",false],["DocRef","http://www.sped.fazenda.gov.br/nfse docRef,omitempty","TSDesc255",false],["XInfComp","http://www.sped.fazenda.gov.br/nfse xInfComp,omitempty","TSDescInfCompl",false]],"TCInfoDedRed":[["PDR","http://www.sped.fazenda.gov.br/nfse pDR,omitempty","TSDec3V2",false],["VDR","http://www.sped.fazenda.gov.br/nfse vDR,omitempty","TSDec15V2",false],["Documentos","http://www.sped.fazenda.gov.br/nfse documentos,omitempty","TCListaDocDedRed",false]],"TCInfoEventoAnulacaoRejeicao":[["CPFAgTrib","http://www.sped.fazenda.gov.br/nfse CPFAgTrib","TSCPF",false],["IDEvManifRej","http://www.sped.fazenda.gov.br/nfse idEvManifRej","TSIDNumEvento",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo","TSMotivo",false]],"TCInfoEventoRejeicao":[["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodMotivoRejeicao",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty","TSMotivo",false]],"TCInfoObra":[["CObra","http://www.sped.fazenda.gov.br/nfse cObra,omitempty","TSCodObra",false],["InscImobFisc","http://www.sped.fazenda.gov.br/nfse inscImobFisc,omitempty","TSInscImobFisc",false],["End","http://www.sped.fazenda.gov.br/nfse end,omitempty","TCEnderecoSimples",false]],"TCInfoPessoa":[["CNPJ","http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty","TSCNPJ",false],["CPF","http://www.sped.fazenda.gov.br/nfse CPF,omitempty","TSCPF",false],["NIF","http://www.sped.fazenda.gov.br/nfse NIF,omitempty","TSNIF",false],["CNaoNIF","http://www.sped.fazenda.gov.br/nfse cNaoNIF,omitempty","TSCodNaoNIF",false],["CAEPF","http://www.sped.fazenda.gov.br/nfse CAEPF,omitempty","TSCAEPF",false],["IM","http://www.sped.fazenda.gov.br/nfse IM,omitempty","TSInscMun",false],["XNome","http://www.sped.fazenda.gov.br/nfse xNome","TSNomeRazaoSocial",false],["End","http://www.sped.fazenda.gov.br/nfse end,omitempty","TCEndereco",false],["Fone","http://www.sped.fazenda.gov.br/nfse fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfse email,omitempty","TSEmail",false]],"TCInfoPrestador":[["CNPJ","http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty","TSCNPJ",false],["CPF","http://www.sped.fazenda.gov.br/nfse CPF,omitempty","TSCPF",false],["NIF","http://www.sped.fazenda.gov.br/nfse NIF,omitempty","TSNIF",false],["CNaoNIF","http://www.sped.fazenda.gov.br/nfse cNaoNIF,omitempty","TSCodNaoNIF",false],["CAEPF","http://www.sped.fazenda.gov.br/nfse CAEPF,omitempty","TSCAEPF",false],["IM","http://www.sped.fazenda.gov.br/nfse IM,omitempty","TSInscMun",false],["XNome","http://www.sped.fazenda.gov.br/nfse xNome,omitempty","TSNomeRazaoSocial",false],["End","http://www.sped.fazenda.gov.br/nfse end,omitempty","TCEndereco",false],["Fone","http://www.sped.fazenda.gov.br/nfse fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfse email,omitempty","TSEmail",false],["RegTrib","http://www.sped.fazenda.gov.br/nfse regTrib","TCRegTrib",false]],"TCInfoTributacao":[["TribMun","http://www.sped.fazenda.gov.br/nfse tribMun","TCTribMunicipal",false],["TribFed","http://www.sped.fazenda.gov.br/nfse tribFed,omitempty","TCTribFederal",false],["TotTrib","http://www.sped.fazenda.gov.br/nfse totTrib","TCTribTotal",false]],"TCInfoValores":[["VServPrest","http://www.sped.fazenda.gov.br/nfse vServPrest","TCVServPrest",false],["VDescCondIncond","http://www.sped.fazenda.gov.br/nfse vDescCondIncond,omitempty","TCVDescCondIncond",false],["VDedRed","http://www.sped.fazenda.gov.br/nfse vDedRed,omitempty","TCInfoDedRed",false],["Trib","http://www.sped.fazenda.gov.br/nfse trib","TCInfoTributacao",false]],"TCListaDocDedRed":[["DocDedRed","http://www.sped.fazenda.gov.br/nfse docDedRed,omitempty","TCDocDedRed",true]],"TCListaEventos":[["CodEvento","http://www.sped.fazenda.gov.br/nfse codEvento,omitempty","TSCodigoEventoNFSe",true]],"TCLocPrest":[["CLocPrestacao","http://www.sped.fazenda.gov.br/nfse cLocPrestacao,omitempty","TSCodMunIBGE",false],["CPaisPrestacao","http://www.sped.fazenda.gov.br/nfse cPaisPrestacao,omitempty","TSCodPaisISO",false]],"TCLocacaoSublocacao":[["Categ","http://www.sped.fazenda.gov.br/nfse categ","TSCategoriaServico",false],["Objeto","http://www.sped.fazenda.gov.br/nfse objeto","TCObjetoLocacao",false],["Extensao","http://www.sped.fazenda.gov.br/nfse extensao","TSExtensaoTotal",false],["NPostes","http://www.sped.fazenda.gov.br/nfse nPostes","TSNumeroPostes",false]],"TCNFSe":[["Versao","versao,attr","TVerNFSe",false],["InfNFSe","http://www.sped.fazenda.gov.br/nfse infNFSe","TCInfNFSe",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TCPedRegEvt":[["Versao","versao,attr","TVerNFSe",false],["InfPedReg","http://www.sped.fazenda.gov.br/nfse infPedReg","TCInfPedReg",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TCRegTrib":[["OpSimpNac","http://www.sped.fazenda.gov.br/nfse opSimpNac","TSOpSimpNac",false],["RegApTribSN","http://www.sped.fazenda.gov.br/nfse regApTribSN,omitempty","TSRegimeApuracaoSimpNac",false],["RegEspTrib","http://www.sped.fazenda.gov.br/nfse regEspTrib","TSRegEspTrib",false]],"TCServ":[["LocPrest","http://www.sped.fazenda.gov.br/nfse locPrest","TCLocPrest",false],["CServ","http://www.sped.fazenda.gov.br/nfse cServ","TCCServ",false],["ComExt","http://www.sped.fazenda.gov.br/nfse comExt,omitempty","TCComExterior",false],["Lsadppu","http://www.sped.fazenda.gov.br/nfse lsadppu,omitempty","TCLocacaoSublocacao",false],["Obra","http://www.sped.fazenda.gov.br/nfse obra,omitempty","TCInfoObra",false],["AtvEvento","http://www.sped.fazenda.gov.br/nfse atvEvento,omitempty","TCAtvEvento",false],["ExplRod","http://www.sped.fazenda.gov.br/nfse explRod,omitempty","TCExploracaoRodoviaria",false],["InfoCompl","http://www.sped.fazenda.gov.br/nfse infoCompl,omitempty","TCInfoCompl",false]],"TCSubstituicao":[["ChSubstda","http://www.sped.fazenda.gov.br/nfse chSubstda","TSChaveNFSe",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodJustSubst",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty","TSMotivo",false]],"TCTribFederal":[["Piscofins","http://www.sped.fazenda.gov.br/nfse piscofins,omitempty","TCTribOutrosPISCOFINS",false],["VRetCP","http://www.sped.fazenda.gov.br/nfse vRetCP,omitempty","TSDec15V2",false],["VRetIRRF","http://www.sped.fazenda.gov.br/nfse vRetIRRF,omitempty","TSDec15V2",false],["VRetCSLL","http://www.sped.fazenda.gov.br/nfse vRetCSLL,omitempty","TSDec15V2",false]],"TCTribMunicipal":[["TribISSQN","http://www.sped.fazenda.gov.br/nfse tribISSQN","TSTribISSQN",false],["CPaisResult","http://www.sped.fazenda.gov.br/nfse cPaisResult,omitempty","TSCodPaisISO",false],["BM","http://www.sped.fazenda.gov.br/nfse BM,omitempty","TCBeneficioMunicipal",false],["ExigSusp","http://www.sped.fazenda.gov.br/nfse exigSusp,omitempty","TCExigSuspensa",false],["TpImunidade","http://www.sped.fazenda.gov.br/nfse tpImunidade,omitempty","TSTipoImunidadeISSQN",false],["PAliq","http://www.sped.fazenda.gov.br/nfse pAliq,omitempty","TSDec1V2",false],["TpRetISSQN","http://www.sped.fazenda.gov.br/nfse tpRetISSQN","TSTipoRetISSQN",false]],"TCTribOutrosPISCOFINS":[["CST","http://www.sped.fazenda.gov.br/nfse CST","TSTipoCST",false],["VBCPISCOFINS","http://www.sped.fazenda.gov.br/nfse vBCPisCofins,omitempty","TSDec15V2",false],["PAliqPIS","http://www.sped.fazenda.gov.br/nfse pAliqPis,omitempty","TSDec2V2",false],["PAliqCOFINS","http://www.sped.fazenda.gov.br/nfse pAliqCofins,omitempty","TSDec2V2",false],["VPIS","http://www.sped.fazenda.gov.br/nfse vPis,omitempty","TSDec15V2",false],["VCOFINS","http://www.sped.fazenda.gov.br/nfse vCofins,omitempty","TSDec15V2",false],["TpRetPISCOFINS","http://www.sped.fazenda.gov.br/nfse tpRetPisCofins,omitempty","TSTipoRetPISCOFINS",false]],"TCTribTotal":[["VTotTrib","http://www.sped.fazenda.gov.br/nfse vTotTrib,omitempty","TCTribTotalMonet",false],["PTotTrib","http://www.sped.fazenda.gov.br/nfse pTotTrib,omitempty","TCTribTotalPercent",false],["IndTotTrib","http://www.sped.fazenda.gov.br/nfse indTotTrib,omitempty","TSTipoIndTotTrib",false],["PTotTribSN","http://www.sped.fazenda.gov.br/nfse pTotTribSN,omitempty","TSDec2V2",false]],"TCTribTotalMonet":[["VTotTribFed","http://www.sped.fazenda.gov.br/nfse vTotTribFed","TSDec15V2",false],["VTotTribEst","http://www.sped.fazenda.gov.br/nfse vTotTribEst","TSDec15V2",false],["VTotTribMun","http://www.sped.fazenda.gov.br/nfse vTotTribMun","TSDec15V2",false]],"TCTribTotalPercent":[["PTotTribFed","http://www.sped.fazenda.gov.br/nfse pTotTribFed","TSDec3V2",false],["PTotTribEst","http://www.sped.fazenda.gov.br/nfse pTotTribEst","TSDec3V2",false],["PTotTribMun","http://www.sped.fazenda.gov.br/nfse pTotTribMun","TSDec3V2",false]],"TCVDescCondIncond":[["VDescIncond","http://www.sped.fazenda.gov.br/nfse vDescIncond,omitempty","TSDec15V2",false],["VDescCond","http://www.sped.fazenda.gov.br/nfse vDescCond,omitempty","TSDec15V2",false]],"TCVServPrest":[["VReceb","http://www.sped.fazenda.gov.br/nfse vReceb,omitempty","TSDec15V2",false],["VServ","http://www.sped.fazenda.gov.br/nfse vServ","TSDec15V2",false]],"TCValoresNFSe":[["VCalcDR","http://www.sped.fazenda.gov.br/nfse vCalcDR,omitempty","TSDec15V2",false],["TpBM","http://www.sped.fazenda.gov.br/nfse tpBM,omitempty","TSDesc40",false],["VCalcBM","http://www.sped.fazenda.gov.br/nfse vCalcBM,omitempty","TSDec15V2",false],["VBC","http://www.sped.fazenda.gov.br/nfse vBC,omitempty","TSDec15V2",false],["PAliqAplic","http://www.sped.fazenda.gov.br/nfse pAliqAplic,omitempty","TSDec1V2",false],["VISSQN","http://www.sped.fazenda.gov.br/nfse vISSQN,omitempty","TSDec15V2",false],["VTotalRet","http://www.sped.fazenda.gov.br/nfse vTotalRet,omitempty","TSDec15V2",false],["VLiq","http://www.sped.fazenda.gov.br/nfse vLiq","TSDec15V2",false],["XOutInf","http://www.sped.fazenda.gov.br/nfse xOutInf,omitempty","TSDesc2000",false]],"TE101101":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodJustCanc",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo","TSMotivo",false]],"TE101103":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodJustAnaliseFiscalCanc",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo","TSMotivo",false]],"TE105102":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodJustSubst",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty","TSMotivo",false],["ChSubstituta","http://www.sped.fazenda.gov.br/nfse chSubstituta","TSChaveNFSe",false]],"TE105104":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CPFAgTrib","http://www.sped.fazenda.gov.br/nfse CPFAgTrib","TSCPF",false],["NProcAdm","http://www.sped.fazenda.gov.br/nfse nProcAdm,omitempty","TSNumProcAdmAnaliseFiscalCanc",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodJustAnaliseFiscalCancDef",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo","TSMotivo",false]],"TE105105":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CPFAgTrib","http://www.sped.fazenda.gov.br/nfse CPFAgTrib","TSCPF",false],["NProcAdm","http://www.sped.fazenda.gov.br/nfse nProcAdm,omitempty","TSNumProcAdmAnaliseFiscalCanc",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodJustAnaliseFiscalCancIndef",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo","TSMotivo",false]],"TE202201":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false]],"TE202205":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["InfRej","http://www.sped.fazenda.gov.br/nfse infRej","TCInfoEventoRejeicao",false]],"TE203202":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false]],"TE203206":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["InfRej","http://www.sped.fazenda.gov.br/nfse infRej","TCInfoEventoRejeicao",false]],"TE204203":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false]],"TE204207":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["InfRej","http://www.sped.fazenda.gov.br/nfse infRej","TCInfoEventoRejeicao",false]],"TE205204":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false]],"TE205208":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["InfAnRej","http://www.sped.fazenda.gov.br/nfse infAnRej","TCInfoEventoAnulacaoRejeicao",false]],"TE305101":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CPFAgTrib","http://www.sped.fazenda.gov.br/nfse CPFAgTrib","TSCPF",false],["NProcAdm","http://www.sped.fazenda.gov.br/nfse nProcAdm","TSNumProcAdmAnaliseFiscalCanc",false],["XProcAdm","http://www.sped.fazenda.gov.br/nfse xProcAdm","TSMotivo",false]],"TE305102":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CPFAgTrib","http://www.sped.fazenda.gov.br/nfse CPFAgTrib","TSCPF",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo","TSMotivo",false],["CodEvento","http://www.sped.fazenda.gov.br/nfse codEvento","TSCodigoEventoNFSe",false]],"TE305103":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CPFAgTrib","http://www.sped.fazenda.gov.br/nfse CPFAgTrib","TSCPF",false],["IDBloqOfic","http://www.sped.fazenda.gov.br/nfse idBloqOfic","TSIDNumEvento",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
