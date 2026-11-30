export interface RawElement { XmlName: string; Attrs: ReadonlyArray<XmlAttribute>; InnerXML: string }
export interface XmlAttribute { Name: string; Value: string }
export type TBMISSQN = string;
export interface TCAtvEvento {
    XNome: TSDesc255;
    DtIni: TSData;
    DtFim: TSData;
    IDAtvEvt?: TSIdeEvento;
    End?: TCEnderecoSimples;
}
export interface TCBeneficioMunicipal {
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
    CEP?: TSCEP;
    EndExt?: TCEnderExtSimples;
    XLgr: TSLogradouro;
    Nro: TSNumeroEndereco;
    XCpl?: TSComplementoEndereco;
    XBairro: TSBairro;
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
export interface TCInfDPS {
    ID: TSIDDPS;
    TpAmb: TSTipoAmbiente;
    DhEmi: TSDateTimeUTC;
    VerAplic: TSVerAplic;
    Serie: TSSerieDPS;
    NDPS: TSNumDPS;
    DCompet: TSData;
    TpEmit: TSEmitenteDPS;
    CMotivoEmisTI?: TSMotivoEmisTI;
    ChNFSeRej?: TSChaveNFSe;
    CLocEmi: TSCodMunIBGE;
    Subst?: TCSubstituicao;
    Prest: TCInfoPrestador;
    Toma?: TCInfoPessoa;
    Interm?: TCInfoPessoa;
    Serv: TCServ;
    Valores: TCInfoValores;
    IBSCBS?: TCRTCInfoIBSCBS;
}
export interface TCInfEvento {
    ID: TSIDEvento;
    VerAplic: TSVerAplic;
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
    XOutInf?: TSDesc2000;
    IBSCBS?: TCRTCIBSCBS;
    DPS: TCDPS;
}
export interface TCInfPedReg {
    ID: TSIDPedRegEvt;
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
    XPed?: TSNumeroEndereco;
    GItemPed?: TCInfoItemPed;
    XInfComp?: TSDescInfCompl;
}
export interface TCInfoDedRed {
    PDR?: TSDec3V2;
    VDR?: TSDec15V2;
    Documentos?: TCListaDocDedRed;
}
export interface TCInfoItemPed {
    XItemPed: ReadonlyArray<TSNumeroEndereco>;
}
export interface TCInfoObra {
    InscImobFisc?: TSInscImobFisc;
    CObra?: TSCodObra;
    CCIB?: TSCodCIB;
    End?: TCEnderObraEvento;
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
export interface TCInfoRefNFSe {
    RefNFSe: ReadonlyArray<TSChaveNFSe>;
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
export interface TCLocPrest {
    CLocPrestacao?: TSCodMunIBGE;
    CPaisPrestacao?: TSCodPaisISO;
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
export interface TCRTCIBSCBS {
    CLocalidadeIncid: TSCodMunIBGE;
    XLocalidadeIncid: TSDesc600;
    PRedutor?: TSDec2V2;
    Valores: TCRTCValoresIBSCBS;
    TotCIBS: TCRTCTotalCIBS;
}
export interface TCRTCInfoDest {
    CNPJ?: TSCNPJ;
    CPF?: TSCPF;
    NIF?: TSNIF;
    CNaoNIF?: TSCodNaoNIF;
    XNome: TSDesc150;
    End?: TCEndereco;
    Fone?: TSTelefone;
    Email?: TSEmail;
}
export interface TCRTCInfoIBSCBS {
    FinNFSe: TSRTCFinNFSe;
    IndFinal?: TSRTCIndFinal;
    CIndOp: TSRTCCodIndOp;
    TpOper?: TSRTCTpOper;
    GRefNFSe?: TCInfoRefNFSe;
    TpEnteGov?: TSRTCTpEnteGov;
    IndDest: TSRTCIndDest;
    Dest?: TCRTCInfoDest;
    Imovel?: TCRTCInfoImovel;
    Valores: TCRTCInfoValoresIBSCBS;
}
export interface TCRTCInfoImovel {
    InscImobFisc?: TSInscImobFisc;
    CCIB?: TSCodCIB;
    End?: TCEnderObraEvento;
}
export interface TCRTCInfoReeRepRes {
    Documentos: ReadonlyArray<TCRTCListaDoc>;
}
export interface TCRTCInfoTributosDif {
    PDifUF: TSDec3V2;
    PDifMun: TSDec3V2;
    PDifCBS: TSDec3V2;
}
export interface TCRTCInfoTributosIBSCBS {
    GIBSCBS: TCRTCInfoTributosSitClas;
}
export interface TCRTCInfoTributosSitClas {
    CST: TSRTCCodSitTrib;
    CClassTrib: TSRTCCodClassTrib;
    CCredPres?: TSRTCCodCredPres;
    GTribRegular?: TCRTCInfoTributosTribRegular;
    GDif?: TCRTCInfoTributosDif;
}
export interface TCRTCInfoTributosTribRegular {
    CSTReg: TSRTCCodSitTrib;
    CClassTribReg: TSRTCCodClassTrib;
}
export interface TCRTCInfoValoresIBSCBS {
    GReeRepRes?: TCRTCInfoReeRepRes;
    Trib: TCRTCInfoTributosIBSCBS;
}
export interface TCRTCListaDoc {
    DFeNacional?: TCRTCListaDocDFe;
    DocFiscalOutro?: TCRTCListaDocFiscalOutro;
    DocOutro?: TCRTCListaDocOutro;
    Fornec?: TCRTCListaDocFornec;
    DtEmiDoc: TSData;
    DtCompDoc: TSData;
    TpReeRepRes: TSRTCTpReeRepRes;
    XTpReeRepRes?: TSDesc150;
    VlrReeRepRes: TSDec15V2;
}
export interface TCRTCListaDocDFe {
    TipoChaveDFe: TSRTCTipoChaveDFe;
    XTipoChaveDFe?: TSDesc255;
    ChaveDFe: TSRTCChaveDFe;
}
export interface TCRTCListaDocFiscalOutro {
    CMunDocFiscal: TSNum7Dig;
    NDocFiscal: TSDesc255;
    XDocFiscal: TSDesc255;
}
export interface TCRTCListaDocFornec {
    CNPJ?: TSCNPJ;
    CPF?: TSCPF;
    NIF?: TSNIF;
    CNaoNIF?: TSCodNaoNIF;
    XNome: TSDesc150;
}
export interface TCRTCListaDocOutro {
    NDoc: TSDesc255;
    XDoc: TSDesc255;
}
export interface TCRTCTotalCBS {
    GCBSCredPres?: TCRTCTotalCBSCredPres;
    VDifCBS?: TSDec15V2;
    VCBS: TSDec15V2;
}
export interface TCRTCTotalCBSCredPres {
    PCredPresCBS: TSDec2V2;
    VCredPresCBS: TSDec15V2;
}
export interface TCRTCTotalCIBS {
    VTotNF: TSDec15V2;
    GIBS: TCRTCTotalIBS;
    GCBS: TCRTCTotalCBS;
    GTribRegular?: TCRTCTotalTribRegular;
    GTribCompraGov?: TCRTCTotalTribCompraGov;
}
export interface TCRTCTotalIBS {
    VIBSTot: TSDec15V2;
    GIBSCredPres?: TCRTCTotalIBSCredPres;
    GIBSUFTot: TCRTCTotalIBSUF;
    GIBSMunTot: TCRTCTotalIBSMun;
}
export interface TCRTCTotalIBSCredPres {
    PCredPresIBS: TSDec2V2;
    VCredPresIBS: TSDec15V2;
}
export interface TCRTCTotalIBSMun {
    VDifMun?: TSDec15V2;
    VIBSMun: TSDec15V2;
}
export interface TCRTCTotalIBSUF {
    VDifUF?: TSDec15V2;
    VIBSUF: TSDec15V2;
}
export interface TCRTCTotalTribCompraGov {
    PIBSUF: TSDec2V2;
    VIBSUF: TSDec15V2;
    PIBSMun: TSDec2V2;
    VIBSMun: TSDec15V2;
    PCBS: TSDec2V2;
    VCBS: TSDec15V2;
}
export interface TCRTCTotalTribRegular {
    PAliqEfeRegIBSUF: TSDec2V2;
    VTribRegIBSUF: TSDec15V2;
    PAliqEfeRegIBSMun: TSDec2V2;
    VTribRegIBSMun: TSDec15V2;
    PAliqEfeRegCBS: TSDec2V2;
    VTribRegCBS: TSDec15V2;
}
export interface TCRTCValoresIBSCBS {
    VBC: TSDec15V2;
    VCalcReeRepRes?: TSDec15V2;
    UF: TCRTCValoresIBSCBSUF;
    Mun: TCRTCValoresIBSCBSMun;
    Fed: TCRTCValoresIBSCBSFed;
}
export interface TCRTCValoresIBSCBSFed {
    PCBS: TSDec2V2;
    PRedAliqCBS?: TSDec3V2;
    PAliqEfetCBS: TSDec2V2;
}
export interface TCRTCValoresIBSCBSMun {
    PIBSMun: TSDec2V2;
    PRedAliqMun?: TSDec3V2;
    PAliqEfetMun: TSDec2V2;
}
export interface TCRTCValoresIBSCBSUF {
    PIBSUF: TSDec2V2;
    PRedAliqUF?: TSDec3V2;
    PAliqEfetUF: TSDec2V2;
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
    Obra?: TCInfoObra;
    AtvEvento?: TCAtvEvento;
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
    TpImunidade?: TSTipoImunidadeISSQN;
    ExigSusp?: TCExigSuspensa;
    BM?: TCBeneficioMunicipal;
    TpRetISSQN: TSTipoRetISSQN;
    PAliq?: TSDec1V2;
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
    TpBM?: TBMISSQN;
    VCalcBM?: TSDec15V2;
    VBC?: TSDec15V2;
    PAliqAplic?: TSDec1V2;
    VISSQN?: TSDec15V2;
    VTotalRet?: TSDec15V2;
    VLiq: TSDec15V2;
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
    CMotivo: TSCodMotivoRejeicao;
    XMotivo?: TSMotivo;
}
export interface TE203202 {
    XDesc: string;
}
export interface TE203206 {
    XDesc: string;
    CMotivo: TSCodMotivoRejeicao;
    XMotivo?: TSMotivo;
}
export interface TE204203 {
    XDesc: string;
}
export interface TE204207 {
    XDesc: string;
    CMotivo: TSCodMotivoRejeicao;
    XMotivo?: TSMotivo;
}
export interface TE205204 {
    XDesc: string;
}
export interface TE205208 {
    XDesc: string;
    CPFAgTrib: TSCPF;
    IDEvManifRej: TSIDNumEvento;
    XMotivo: TSMotivo;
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
    CodEvento: TSCodigoEventoNFSe;
    XMotivo: TSMotivo;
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
export type TSCodCIB = string;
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
export type TSDesc500 = string;
export type TSDesc600 = string;
export type TSDescInfCompl = string;
export type TSDescOutDedRed = string;
export type TSEmail = string;
export type TSEmitenteDPS = string;
export type TSEnderCompletoExt = string;
export type TSEnvMDIC = string;
export type TSEstadoProvRegiao = string;
export type TSExtensaoTotal = string;
export type TSIDDPS = string;
export type TSIDEvento = string;
export type TSIDNFSe = string;
export type TSIDNumEvento = string;
export type TSIDPedRegEvt = string;
export type TSIdeDedRed = string;
export type TSIdeEvento = string;
export type TSInscImobFisc = string;
export type TSInscMun = string;
export type TSLogradouro = string;
export type TSMecAFComExPrest = string;
export type TSMecAFComExToma = string;
export type TSModoPrestacao = string;
export type TSMotivo = string;
export type TSMotivoEmisTI = string;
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
export type TSPlaca = string;
export type TSProcEmissao = string;
export type TSRTCChaveDFe = string;
export type TSRTCCodClassTrib = string;
export type TSRTCCodCredPres = string;
export type TSRTCCodIndOp = string;
export type TSRTCCodSitTrib = string;
export type TSRTCFinNFSe = string;
export type TSRTCIndDest = string;
export type TSRTCIndFinal = string;
export type TSRTCTipoChaveDFe = string;
export type TSRTCTpEnteGov = string;
export type TSRTCTpOper = string;
export type TSRTCTpReeRepRes = string;
export type TSRegEspTrib = string;
export type TSRegimeApuracaoSimpNac = string;
export type TSRodagem = string;
export type TSSentido = string;
export type TSSerieDPS = string;
export type TSSerieNFNFS = string;
export type TSSituacaoCadastroContribuinte = string;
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
export interface CanonicalizationMethodType {
    Algorithm: AnyURI;
    InnerXML: string;
}
export type CryptoBinary = string;
export interface DSAKeyValueType {
    P?: CryptoBinary;
    Q?: CryptoBinary;
    G?: CryptoBinary;
    Y: CryptoBinary;
    J?: CryptoBinary;
    Seed?: CryptoBinary;
    PgenCounter?: CryptoBinary;
}
export interface DigestMethodType {
    Algorithm: AnyURI;
    InnerXML: string;
}
export type DigestValueType = string;
export type HMACOutputLengthType = string;
export interface KeyInfoType {
    ID?: ID;
    InnerXML: string;
}
export interface KeyValueType {
    InnerXML: string;
}
export interface ManifestType {
    ID?: ID;
    Reference: ReadonlyArray<ReferenceType>;
}
export interface ObjectType {
    ID?: ID;
    MimeType?: String;
    Encoding?: AnyURI;
    InnerXML: string;
}
export interface PGPDataType {
    InnerXML: string;
}
export interface RSAKeyValueType {
    Modulus: CryptoBinary;
    Exponent: CryptoBinary;
}
export interface ReferenceType {
    ID?: ID;
    URI?: AnyURI;
    TypeField?: AnyURI;
    Transforms?: TransformsType;
    DigestMethod: DigestMethodType;
    DigestValue: DigestValueType;
}
export interface RetrievalMethodType {
    URI?: AnyURI;
    TypeField?: AnyURI;
    Transforms?: TransformsType;
}
export interface SPKIDataType {
    InnerXML: string;
}
export interface SignatureMethodType {
    Algorithm: AnyURI;
    InnerXML: string;
}
export interface SignaturePropertiesType {
    ID?: ID;
    SignatureProperty: ReadonlyArray<SignaturePropertyType>;
}
export interface SignaturePropertyType {
    Target: AnyURI;
    ID?: ID;
    InnerXML: string;
}
export interface SignatureType {
    ID?: ID;
    SignedInfo: SignedInfoType;
    SignatureValue: SignatureValueType;
    KeyInfo?: KeyInfoType;
    Object: ReadonlyArray<ObjectType>;
}
export interface SignatureValueType {
    Value: Base64Binary;
    ID?: ID;
}
export interface SignedInfoType {
    ID?: ID;
    CanonicalizationMethod: CanonicalizationMethodType;
    SignatureMethod: SignatureMethodType;
    Reference: ReadonlyArray<ReferenceType>;
}
export interface TransformType {
    Algorithm: AnyURI;
    InnerXML: string;
}
export interface TransformsType {
    Transform: ReadonlyArray<TransformType>;
}
export interface X509DataType {
    InnerXML: string;
}
export interface X509IssuerSerialType {
    X509IssuerName: String;
    X509SerialNumber: Integer;
}
export type ID = string;
export type AnyURI = string;
export type Base64Binary = string;
export type Date = string;
export type Integer = string;
export type String = string;
export interface PedRegEvento {
    XMLName: string;
    Content: TCPedRegEvt;
}
export interface CanonicalizationMethod {
    XMLName: string;
    Content: CanonicalizationMethodType;
}
export interface DSAKeyValue {
    XMLName: string;
    Content: DSAKeyValueType;
}
export interface DigestMethod {
    XMLName: string;
    Content: DigestMethodType;
}
export interface DigestValue {
    XMLName: string;
    Value: DigestValueType;
}
export interface KeyInfo {
    XMLName: string;
    Content: KeyInfoType;
}
export interface KeyName {
    XMLName: string;
    Value: String;
}
export interface KeyValue {
    XMLName: string;
    Content: KeyValueType;
}
export interface Manifest {
    XMLName: string;
    Content: ManifestType;
}
export interface MgmtData {
    XMLName: string;
    Value: String;
}
export interface Object {
    XMLName: string;
    Content: ObjectType;
}
export interface PGPData {
    XMLName: string;
    Content: PGPDataType;
}
export interface RSAKeyValue {
    XMLName: string;
    Content: RSAKeyValueType;
}
export interface Reference {
    XMLName: string;
    Content: ReferenceType;
}
export interface RetrievalMethod {
    XMLName: string;
    Content: RetrievalMethodType;
}
export interface SPKIData {
    XMLName: string;
    Content: SPKIDataType;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export interface SignatureMethod {
    XMLName: string;
    Content: SignatureMethodType;
}
export interface SignatureProperties {
    XMLName: string;
    Content: SignaturePropertiesType;
}
export interface SignatureProperty {
    XMLName: string;
    Content: SignaturePropertyType;
}
export interface SignatureValue {
    XMLName: string;
    Content: SignatureValueType;
}
export interface SignedInfo {
    XMLName: string;
    Content: SignedInfoType;
}
export interface Transform {
    XMLName: string;
    Content: TransformType;
}
export interface Transforms {
    XMLName: string;
    Content: TransformsType;
}
export interface X509Data {
    XMLName: string;
    Content: X509DataType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"CanonicalizationMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","string",false],["Content","","CanonicalizationMethodType",false]],"CanonicalizationMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"DSAKeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# DSAKeyValue","string",false],["Content","","DSAKeyValueType",false]],"DSAKeyValueType":[["P","http://www.w3.org/2000/09/xmldsig# P,omitempty","CryptoBinary",false],["Q","http://www.w3.org/2000/09/xmldsig# Q,omitempty","CryptoBinary",false],["G","http://www.w3.org/2000/09/xmldsig# G,omitempty","CryptoBinary",false],["Y","http://www.w3.org/2000/09/xmldsig# Y","CryptoBinary",false],["J","http://www.w3.org/2000/09/xmldsig# J,omitempty","CryptoBinary",false],["Seed","http://www.w3.org/2000/09/xmldsig# Seed,omitempty","CryptoBinary",false],["PgenCounter","http://www.w3.org/2000/09/xmldsig# PgenCounter,omitempty","CryptoBinary",false]],"DigestMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# DigestMethod","string",false],["Content","","DigestMethodType",false]],"DigestMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"DigestValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# DigestValue","string",false],["Value",",chardata","DigestValueType",false]],"KeyInfo":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyInfo","string",false],["Content","","KeyInfoType",false]],"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"KeyName":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyName","string",false],["Value",",chardata","String",false]],"KeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# KeyValue","string",false],["Content","","KeyValueType",false]],"KeyValueType":[["InnerXML",",innerxml","string",false]],"Manifest":[["XMLName","http://www.w3.org/2000/09/xmldsig# Manifest","string",false],["Content","","ManifestType",false]],"ManifestType":[["ID","Id,attr,omitempty","ID",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference,omitempty","ReferenceType",true]],"MgmtData":[["XMLName","http://www.w3.org/2000/09/xmldsig# MgmtData","string",false],["Value",",chardata","String",false]],"Object":[["XMLName","http://www.w3.org/2000/09/xmldsig# Object","string",false],["Content","","ObjectType",false]],"ObjectType":[["ID","Id,attr,omitempty","ID",false],["MimeType","MimeType,attr,omitempty","String",false],["Encoding","Encoding,attr,omitempty","AnyURI",false],["InnerXML",",innerxml","string",false]],"PGPData":[["XMLName","http://www.w3.org/2000/09/xmldsig# PGPData","string",false],["Content","","PGPDataType",false]],"PGPDataType":[["InnerXML",",innerxml","string",false]],"PedRegEvento":[["XMLName","http://www.sped.fazenda.gov.br/nfse pedRegEvento","string",false],["Content","","TCPedRegEvt",false]],"RSAKeyValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# RSAKeyValue","string",false],["Content","","RSAKeyValueType",false]],"RSAKeyValueType":[["Modulus","http://www.w3.org/2000/09/xmldsig# Modulus","CryptoBinary",false],["Exponent","http://www.w3.org/2000/09/xmldsig# Exponent","CryptoBinary",false]],"Reference":[["XMLName","http://www.w3.org/2000/09/xmldsig# Reference","string",false],["Content","","ReferenceType",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr,omitempty","AnyURI",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms,omitempty","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","DigestMethodType",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"RetrievalMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# RetrievalMethod","string",false],["Content","","RetrievalMethodType",false]],"RetrievalMethodType":[["URI","URI,attr,omitempty","AnyURI",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms,omitempty","TransformsType",false]],"SPKIData":[["XMLName","http://www.w3.org/2000/09/xmldsig# SPKIData","string",false],["Content","","SPKIDataType",false]],"SPKIDataType":[["InnerXML",",innerxml","string",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureMethod":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureMethod","string",false],["Content","","SignatureMethodType",false]],"SignatureMethodType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"SignatureProperties":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureProperties","string",false],["Content","","SignaturePropertiesType",false]],"SignaturePropertiesType":[["ID","Id,attr,omitempty","ID",false],["SignatureProperty","http://www.w3.org/2000/09/xmldsig# SignatureProperty,omitempty","SignaturePropertyType",true]],"SignatureProperty":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureProperty","string",false],["Content","","SignaturePropertyType",false]],"SignaturePropertyType":[["Target","Target,attr","AnyURI",false],["ID","Id,attr,omitempty","ID",false],["InnerXML",",innerxml","string",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo,omitempty","KeyInfoType",false],["Object","http://www.w3.org/2000/09/xmldsig# Object,omitempty","ObjectType",true]],"SignatureValue":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignatureValue","string",false],["Content","","SignatureValueType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfo":[["XMLName","http://www.w3.org/2000/09/xmldsig# SignedInfo","string",false],["Content","","SignedInfoType",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","CanonicalizationMethodType",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignatureMethodType",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference,omitempty","ReferenceType",true]],"TCAtvEvento":[["XNome","http://www.sped.fazenda.gov.br/nfse xNome","TSDesc255",false],["DtIni","http://www.sped.fazenda.gov.br/nfse dtIni","TSData",false],["DtFim","http://www.sped.fazenda.gov.br/nfse dtFim","TSData",false],["IDAtvEvt","http://www.sped.fazenda.gov.br/nfse idAtvEvt,omitempty","TSIdeEvento",false],["End","http://www.sped.fazenda.gov.br/nfse end,omitempty","TCEnderecoSimples",false]],"TCBeneficioMunicipal":[["NBM","http://www.sped.fazenda.gov.br/nfse nBM","TSNumBeneficioMunicipal",false],["VRedBCBM","http://www.sped.fazenda.gov.br/nfse vRedBCBM,omitempty","TSDec15V2",false],["PRedBCBM","http://www.sped.fazenda.gov.br/nfse pRedBCBM,omitempty","TSDec3V2",false]],"TCCServ":[["CTribNac","http://www.sped.fazenda.gov.br/nfse cTribNac","TSCodTribNac",false],["CTribMun","http://www.sped.fazenda.gov.br/nfse cTribMun,omitempty","TCCodTribMun",false],["XDescServ","http://www.sped.fazenda.gov.br/nfse xDescServ","TSDesc2000",false],["CNBS","http://www.sped.fazenda.gov.br/nfse cNBS,omitempty","TSCodNBS",false],["CIntContrib","http://www.sped.fazenda.gov.br/nfse cIntContrib,omitempty","TSCodigoInternoContribuinte",false]],"TCComExterior":[["MdPrestacao","http://www.sped.fazenda.gov.br/nfse mdPrestacao","TSModoPrestacao",false],["VincPrest","http://www.sped.fazenda.gov.br/nfse vincPrest","TSVincPrest",false],["TpMoeda","http://www.sped.fazenda.gov.br/nfse tpMoeda","TSCodMoeda",false],["VServMoeda","http://www.sped.fazenda.gov.br/nfse vServMoeda","TSDec15V2",false],["MecAFComexP","http://www.sped.fazenda.gov.br/nfse mecAFComexP","TSMecAFComExPrest",false],["MecAFComexT","http://www.sped.fazenda.gov.br/nfse mecAFComexT","TSMecAFComExToma",false],["MovTempBens","http://www.sped.fazenda.gov.br/nfse movTempBens","TSMovTempBens",false],["NDI","http://www.sped.fazenda.gov.br/nfse nDI,omitempty","TSNumDocImport",false],["NRE","http://www.sped.fazenda.gov.br/nfse nRE,omitempty","TSNumRegExport",false],["Mdic","http://www.sped.fazenda.gov.br/nfse mdic","TSEnvMDIC",false]],"TCDPS":[["Versao","versao,attr","TVerNFSe",false],["InfDPS","http://www.sped.fazenda.gov.br/nfse infDPS","TCInfDPS",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TCDocDedRed":[["ChNFSe","http://www.sped.fazenda.gov.br/nfse chNFSe,omitempty","TSChaveNFSe",false],["ChNFe","http://www.sped.fazenda.gov.br/nfse chNFe,omitempty","TSChaveNFe",false],["NFSeMun","http://www.sped.fazenda.gov.br/nfse NFSeMun,omitempty","TCDocOutNFSe",false],["NFNFS","http://www.sped.fazenda.gov.br/nfse NFNFS,omitempty","TCDocNFNFS",false],["NDocFisc","http://www.sped.fazenda.gov.br/nfse nDocFisc,omitempty","TSDesc255",false],["NDoc","http://www.sped.fazenda.gov.br/nfse nDoc,omitempty","TSDesc255",false],["TpDedRed","http://www.sped.fazenda.gov.br/nfse tpDedRed","TSIdeDedRed",false],["XDescOutDed","http://www.sped.fazenda.gov.br/nfse xDescOutDed,omitempty","TSDescOutDedRed",false],["DtEmiDoc","http://www.sped.fazenda.gov.br/nfse dtEmiDoc","Date",false],["VDedutivelRedutivel","http://www.sped.fazenda.gov.br/nfse vDedutivelRedutivel","TSDec15V2",false],["VDeducaoReducao","http://www.sped.fazenda.gov.br/nfse vDeducaoReducao","TSDec15V2",false],["Fornec","http://www.sped.fazenda.gov.br/nfse fornec,omitempty","TCInfoPessoa",false]],"TCDocNFNFS":[["NNFS","http://www.sped.fazenda.gov.br/nfse nNFS","TSNum7Dig",false],["ModNFS","http://www.sped.fazenda.gov.br/nfse modNFS","TSNum15Dig",false],["SerieNFS","http://www.sped.fazenda.gov.br/nfse serieNFS","TSSerieNFNFS",false]],"TCDocOutNFSe":[["CMunNFSeMun","http://www.sped.fazenda.gov.br/nfse cMunNFSeMun","TSCodMunIBGE",false],["NNFSeMun","http://www.sped.fazenda.gov.br/nfse nNFSeMun","TSNum15Dig",false],["CVerifNFSeMun","http://www.sped.fazenda.gov.br/nfse cVerifNFSeMun","TSCodVerificacao",false]],"TCEmitente":[["CNPJ","http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty","TSCNPJ",false],["CPF","http://www.sped.fazenda.gov.br/nfse CPF,omitempty","TSCPF",false],["IM","http://www.sped.fazenda.gov.br/nfse IM,omitempty","TSInscMun",false],["XNome","http://www.sped.fazenda.gov.br/nfse xNome","TSNomeRazaoSocial",false],["XFant","http://www.sped.fazenda.gov.br/nfse xFant,omitempty","TSNomeFantasia",false],["EnderNac","http://www.sped.fazenda.gov.br/nfse enderNac","TCEnderecoEmitente",false],["Fone","http://www.sped.fazenda.gov.br/nfse fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfse email,omitempty","TSEmail",false]],"TCEnderExt":[["CPais","http://www.sped.fazenda.gov.br/nfse cPais","TSCodPaisISO",false],["CEndPost","http://www.sped.fazenda.gov.br/nfse cEndPost","TSCodigoEndPostal",false],["XCidade","http://www.sped.fazenda.gov.br/nfse xCidade","TSCidade",false],["XEstProvReg","http://www.sped.fazenda.gov.br/nfse xEstProvReg","TSEstadoProvRegiao",false]],"TCEnderExtSimples":[["CEndPost","http://www.sped.fazenda.gov.br/nfse cEndPost","TSCodigoEndPostal",false],["XCidade","http://www.sped.fazenda.gov.br/nfse xCidade","TSCidade",false],["XEstProvReg","http://www.sped.fazenda.gov.br/nfse xEstProvReg","TSEstadoProvRegiao",false]],"TCEnderNac":[["CMun","http://www.sped.fazenda.gov.br/nfse cMun","TSCodMunIBGE",false],["CEP","http://www.sped.fazenda.gov.br/nfse CEP","TSCEP",false]],"TCEnderObraEvento":[["CEP","http://www.sped.fazenda.gov.br/nfse CEP,omitempty","TSCEP",false],["EndExt","http://www.sped.fazenda.gov.br/nfse endExt,omitempty","TCEnderExtSimples",false],["XLgr","http://www.sped.fazenda.gov.br/nfse xLgr","TSLogradouro",false],["Nro","http://www.sped.fazenda.gov.br/nfse nro","TSNumeroEndereco",false],["XCpl","http://www.sped.fazenda.gov.br/nfse xCpl,omitempty","TSComplementoEndereco",false],["XBairro","http://www.sped.fazenda.gov.br/nfse xBairro","TSBairro",false]],"TCEndereco":[["EndNac","http://www.sped.fazenda.gov.br/nfse endNac,omitempty","TCEnderNac",false],["EndExt","http://www.sped.fazenda.gov.br/nfse endExt,omitempty","TCEnderExt",false],["XLgr","http://www.sped.fazenda.gov.br/nfse xLgr","TSLogradouro",false],["Nro","http://www.sped.fazenda.gov.br/nfse nro","TSNumeroEndereco",false],["XCpl","http://www.sped.fazenda.gov.br/nfse xCpl,omitempty","TSComplementoEndereco",false],["XBairro","http://www.sped.fazenda.gov.br/nfse xBairro","TSBairro",false]],"TCEnderecoEmitente":[["XLgr","http://www.sped.fazenda.gov.br/nfse xLgr","TSLogradouro",false],["Nro","http://www.sped.fazenda.gov.br/nfse nro","TSNumeroEndereco",false],["XCpl","http://www.sped.fazenda.gov.br/nfse xCpl,omitempty","TSComplementoEndereco",false],["XBairro","http://www.sped.fazenda.gov.br/nfse xBairro","TSBairro",false],["CMun","http://www.sped.fazenda.gov.br/nfse cMun","TSCodMunIBGE",false],["UF","http://www.sped.fazenda.gov.br/nfse UF","TSUF",false],["CEP","http://www.sped.fazenda.gov.br/nfse CEP","TSCEP",false]],"TCEnderecoSimples":[["CEP","http://www.sped.fazenda.gov.br/nfse CEP,omitempty","TSCEP",false],["EndExt","http://www.sped.fazenda.gov.br/nfse endExt,omitempty","TCEnderExtSimples",false],["XLgr","http://www.sped.fazenda.gov.br/nfse xLgr","TSLogradouro",false],["Nro","http://www.sped.fazenda.gov.br/nfse nro","TSNumeroEndereco",false],["XCpl","http://www.sped.fazenda.gov.br/nfse xCpl,omitempty","TSComplementoEndereco",false],["XBairro","http://www.sped.fazenda.gov.br/nfse xBairro","TSBairro",false]],"TCEvento":[["Versao","versao,attr","TVerNFSe",false],["InfEvento","http://www.sped.fazenda.gov.br/nfse infEvento","TCInfEvento",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TCExigSuspensa":[["TpSusp","http://www.sped.fazenda.gov.br/nfse tpSusp","TSOpExigSuspensa",false],["NProcesso","http://www.sped.fazenda.gov.br/nfse nProcesso","TSNumProcExigSuspensa",false]],"TCInfDPS":[["ID","Id,attr","TSIDDPS",false],["TpAmb","http://www.sped.fazenda.gov.br/nfse tpAmb","TSTipoAmbiente",false],["DhEmi","http://www.sped.fazenda.gov.br/nfse dhEmi","TSDateTimeUTC",false],["VerAplic","http://www.sped.fazenda.gov.br/nfse verAplic","TSVerAplic",false],["Serie","http://www.sped.fazenda.gov.br/nfse serie","TSSerieDPS",false],["NDPS","http://www.sped.fazenda.gov.br/nfse nDPS","TSNumDPS",false],["DCompet","http://www.sped.fazenda.gov.br/nfse dCompet","TSData",false],["TpEmit","http://www.sped.fazenda.gov.br/nfse tpEmit","TSEmitenteDPS",false],["CMotivoEmisTI","http://www.sped.fazenda.gov.br/nfse cMotivoEmisTI,omitempty","TSMotivoEmisTI",false],["ChNFSeRej","http://www.sped.fazenda.gov.br/nfse chNFSeRej,omitempty","TSChaveNFSe",false],["CLocEmi","http://www.sped.fazenda.gov.br/nfse cLocEmi","TSCodMunIBGE",false],["Subst","http://www.sped.fazenda.gov.br/nfse subst,omitempty","TCSubstituicao",false],["Prest","http://www.sped.fazenda.gov.br/nfse prest","TCInfoPrestador",false],["Toma","http://www.sped.fazenda.gov.br/nfse toma,omitempty","TCInfoPessoa",false],["Interm","http://www.sped.fazenda.gov.br/nfse interm,omitempty","TCInfoPessoa",false],["Serv","http://www.sped.fazenda.gov.br/nfse serv","TCServ",false],["Valores","http://www.sped.fazenda.gov.br/nfse valores","TCInfoValores",false],["IBSCBS","http://www.sped.fazenda.gov.br/nfse IBSCBS,omitempty","TCRTCInfoIBSCBS",false]],"TCInfEvento":[["ID","Id,attr","TSIDEvento",false],["VerAplic","http://www.sped.fazenda.gov.br/nfse verAplic","TSVerAplic",false],["AmbGer","http://www.sped.fazenda.gov.br/nfse ambGer","TSAmbGeradorEvt",false],["NSeqEvento","http://www.sped.fazenda.gov.br/nfse nSeqEvento","TSNum3Dig",false],["DhProc","http://www.sped.fazenda.gov.br/nfse dhProc","TSDateTimeUTC",false],["NDFSe","http://www.sped.fazenda.gov.br/nfse nDFSe","TSNumDFe",false],["PedRegEvento","http://www.sped.fazenda.gov.br/nfse pedRegEvento","TCPedRegEvt",false]],"TCInfNFSe":[["ID","Id,attr","TSIDNFSe",false],["XLocEmi","http://www.sped.fazenda.gov.br/nfse xLocEmi","TSDesc150",false],["XLocPrestacao","http://www.sped.fazenda.gov.br/nfse xLocPrestacao","TSDesc150",false],["NNFSe","http://www.sped.fazenda.gov.br/nfse nNFSe","TSNNFSe",false],["CLocIncid","http://www.sped.fazenda.gov.br/nfse cLocIncid,omitempty","TSCodMunIBGE",false],["XLocIncid","http://www.sped.fazenda.gov.br/nfse xLocIncid,omitempty","TSDesc150",false],["XTribNac","http://www.sped.fazenda.gov.br/nfse xTribNac","TSDesc600",false],["XTribMun","http://www.sped.fazenda.gov.br/nfse xTribMun,omitempty","TSDesc600",false],["XNBS","http://www.sped.fazenda.gov.br/nfse xNBS,omitempty","TSDesc600",false],["VerAplic","http://www.sped.fazenda.gov.br/nfse verAplic","TSVerAplic",false],["AmbGer","http://www.sped.fazenda.gov.br/nfse ambGer","TSAmbGeradorNFSe",false],["TpEmis","http://www.sped.fazenda.gov.br/nfse tpEmis","TSTipoEmissao",false],["ProcEmi","http://www.sped.fazenda.gov.br/nfse procEmi,omitempty","TSProcEmissao",false],["CStat","http://www.sped.fazenda.gov.br/nfse cStat","TStat",false],["DhProc","http://www.sped.fazenda.gov.br/nfse dhProc","TSDateTimeUTC",false],["NDFSe","http://www.sped.fazenda.gov.br/nfse nDFSe","TSNDFSe",false],["Emit","http://www.sped.fazenda.gov.br/nfse emit","TCEmitente",false],["Valores","http://www.sped.fazenda.gov.br/nfse valores","TCValoresNFSe",false],["XOutInf","http://www.sped.fazenda.gov.br/nfse xOutInf,omitempty","TSDesc2000",false],["IBSCBS","http://www.sped.fazenda.gov.br/nfse IBSCBS,omitempty","TCRTCIBSCBS",false],["DPS","http://www.sped.fazenda.gov.br/nfse DPS","TCDPS",false]],"TCInfPedReg":[["ID","Id,attr","TSIDPedRegEvt",false],["TpAmb","http://www.sped.fazenda.gov.br/nfse tpAmb","TSTipoAmbiente",false],["VerAplic","http://www.sped.fazenda.gov.br/nfse verAplic","TSVerAplic",false],["DhEvento","http://www.sped.fazenda.gov.br/nfse dhEvento","TSDateTimeUTC",false],["CNPJAutor","http://www.sped.fazenda.gov.br/nfse CNPJAutor,omitempty","TSCNPJ",false],["CPFAutor","http://www.sped.fazenda.gov.br/nfse CPFAutor,omitempty","TSCPF",false],["ChNFSe","http://www.sped.fazenda.gov.br/nfse chNFSe","TSChaveNFSe",false],["E101101","http://www.sped.fazenda.gov.br/nfse e101101,omitempty","TE101101",false],["E105102","http://www.sped.fazenda.gov.br/nfse e105102,omitempty","TE105102",false],["E101103","http://www.sped.fazenda.gov.br/nfse e101103,omitempty","TE101103",false],["E105104","http://www.sped.fazenda.gov.br/nfse e105104,omitempty","TE105104",false],["E105105","http://www.sped.fazenda.gov.br/nfse e105105,omitempty","TE105105",false],["E202201","http://www.sped.fazenda.gov.br/nfse e202201,omitempty","TE202201",false],["E203202","http://www.sped.fazenda.gov.br/nfse e203202,omitempty","TE203202",false],["E204203","http://www.sped.fazenda.gov.br/nfse e204203,omitempty","TE204203",false],["E205204","http://www.sped.fazenda.gov.br/nfse e205204,omitempty","TE205204",false],["E202205","http://www.sped.fazenda.gov.br/nfse e202205,omitempty","TE202205",false],["E203206","http://www.sped.fazenda.gov.br/nfse e203206,omitempty","TE203206",false],["E204207","http://www.sped.fazenda.gov.br/nfse e204207,omitempty","TE204207",false],["E205208","http://www.sped.fazenda.gov.br/nfse e205208,omitempty","TE205208",false],["E305101","http://www.sped.fazenda.gov.br/nfse e305101,omitempty","TE305101",false],["E305102","http://www.sped.fazenda.gov.br/nfse e305102,omitempty","TE305102",false],["E305103","http://www.sped.fazenda.gov.br/nfse e305103,omitempty","TE305103",false]],"TCInfoCompl":[["IDDocTec","http://www.sped.fazenda.gov.br/nfse idDocTec,omitempty","TSDRT",false],["DocRef","http://www.sped.fazenda.gov.br/nfse docRef,omitempty","TSDesc255",false],["XPed","http://www.sped.fazenda.gov.br/nfse xPed,omitempty","TSNumeroEndereco",false],["GItemPed","http://www.sped.fazenda.gov.br/nfse gItemPed,omitempty","TCInfoItemPed",false],["XInfComp","http://www.sped.fazenda.gov.br/nfse xInfComp,omitempty","TSDescInfCompl",false]],"TCInfoDedRed":[["PDR","http://www.sped.fazenda.gov.br/nfse pDR,omitempty","TSDec3V2",false],["VDR","http://www.sped.fazenda.gov.br/nfse vDR,omitempty","TSDec15V2",false],["Documentos","http://www.sped.fazenda.gov.br/nfse documentos,omitempty","TCListaDocDedRed",false]],"TCInfoItemPed":[["XItemPed","http://www.sped.fazenda.gov.br/nfse xItemPed,omitempty","TSNumeroEndereco",true]],"TCInfoObra":[["InscImobFisc","http://www.sped.fazenda.gov.br/nfse inscImobFisc,omitempty","TSInscImobFisc",false],["CObra","http://www.sped.fazenda.gov.br/nfse cObra,omitempty","TSCodObra",false],["CCIB","http://www.sped.fazenda.gov.br/nfse cCIB,omitempty","TSCodCIB",false],["End","http://www.sped.fazenda.gov.br/nfse end,omitempty","TCEnderObraEvento",false]],"TCInfoPessoa":[["CNPJ","http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty","TSCNPJ",false],["CPF","http://www.sped.fazenda.gov.br/nfse CPF,omitempty","TSCPF",false],["NIF","http://www.sped.fazenda.gov.br/nfse NIF,omitempty","TSNIF",false],["CNaoNIF","http://www.sped.fazenda.gov.br/nfse cNaoNIF,omitempty","TSCodNaoNIF",false],["CAEPF","http://www.sped.fazenda.gov.br/nfse CAEPF,omitempty","TSCAEPF",false],["IM","http://www.sped.fazenda.gov.br/nfse IM,omitempty","TSInscMun",false],["XNome","http://www.sped.fazenda.gov.br/nfse xNome","TSNomeRazaoSocial",false],["End","http://www.sped.fazenda.gov.br/nfse end,omitempty","TCEndereco",false],["Fone","http://www.sped.fazenda.gov.br/nfse fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfse email,omitempty","TSEmail",false]],"TCInfoPrestador":[["CNPJ","http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty","TSCNPJ",false],["CPF","http://www.sped.fazenda.gov.br/nfse CPF,omitempty","TSCPF",false],["NIF","http://www.sped.fazenda.gov.br/nfse NIF,omitempty","TSNIF",false],["CNaoNIF","http://www.sped.fazenda.gov.br/nfse cNaoNIF,omitempty","TSCodNaoNIF",false],["CAEPF","http://www.sped.fazenda.gov.br/nfse CAEPF,omitempty","TSCAEPF",false],["IM","http://www.sped.fazenda.gov.br/nfse IM,omitempty","TSInscMun",false],["XNome","http://www.sped.fazenda.gov.br/nfse xNome,omitempty","TSNomeRazaoSocial",false],["End","http://www.sped.fazenda.gov.br/nfse end,omitempty","TCEndereco",false],["Fone","http://www.sped.fazenda.gov.br/nfse fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfse email,omitempty","TSEmail",false],["RegTrib","http://www.sped.fazenda.gov.br/nfse regTrib","TCRegTrib",false]],"TCInfoRefNFSe":[["RefNFSe","http://www.sped.fazenda.gov.br/nfse refNFSe,omitempty","TSChaveNFSe",true]],"TCInfoTributacao":[["TribMun","http://www.sped.fazenda.gov.br/nfse tribMun","TCTribMunicipal",false],["TribFed","http://www.sped.fazenda.gov.br/nfse tribFed,omitempty","TCTribFederal",false],["TotTrib","http://www.sped.fazenda.gov.br/nfse totTrib","TCTribTotal",false]],"TCInfoValores":[["VServPrest","http://www.sped.fazenda.gov.br/nfse vServPrest","TCVServPrest",false],["VDescCondIncond","http://www.sped.fazenda.gov.br/nfse vDescCondIncond,omitempty","TCVDescCondIncond",false],["VDedRed","http://www.sped.fazenda.gov.br/nfse vDedRed,omitempty","TCInfoDedRed",false],["Trib","http://www.sped.fazenda.gov.br/nfse trib","TCInfoTributacao",false]],"TCListaDocDedRed":[["DocDedRed","http://www.sped.fazenda.gov.br/nfse docDedRed,omitempty","TCDocDedRed",true]],"TCLocPrest":[["CLocPrestacao","http://www.sped.fazenda.gov.br/nfse cLocPrestacao,omitempty","TSCodMunIBGE",false],["CPaisPrestacao","http://www.sped.fazenda.gov.br/nfse cPaisPrestacao,omitempty","TSCodPaisISO",false]],"TCNFSe":[["Versao","versao,attr","TVerNFSe",false],["InfNFSe","http://www.sped.fazenda.gov.br/nfse infNFSe","TCInfNFSe",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TCPedRegEvt":[["Versao","versao,attr","TVerNFSe",false],["InfPedReg","http://www.sped.fazenda.gov.br/nfse infPedReg","TCInfPedReg",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TCRTCIBSCBS":[["CLocalidadeIncid","http://www.sped.fazenda.gov.br/nfse cLocalidadeIncid","TSCodMunIBGE",false],["XLocalidadeIncid","http://www.sped.fazenda.gov.br/nfse xLocalidadeIncid","TSDesc600",false],["PRedutor","http://www.sped.fazenda.gov.br/nfse pRedutor,omitempty","TSDec2V2",false],["Valores","http://www.sped.fazenda.gov.br/nfse valores","TCRTCValoresIBSCBS",false],["TotCIBS","http://www.sped.fazenda.gov.br/nfse totCIBS","TCRTCTotalCIBS",false]],"TCRTCInfoDest":[["CNPJ","http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty","TSCNPJ",false],["CPF","http://www.sped.fazenda.gov.br/nfse CPF,omitempty","TSCPF",false],["NIF","http://www.sped.fazenda.gov.br/nfse NIF,omitempty","TSNIF",false],["CNaoNIF","http://www.sped.fazenda.gov.br/nfse cNaoNIF,omitempty","TSCodNaoNIF",false],["XNome","http://www.sped.fazenda.gov.br/nfse xNome","TSDesc150",false],["End","http://www.sped.fazenda.gov.br/nfse end,omitempty","TCEndereco",false],["Fone","http://www.sped.fazenda.gov.br/nfse fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfse email,omitempty","TSEmail",false]],"TCRTCInfoIBSCBS":[["FinNFSe","http://www.sped.fazenda.gov.br/nfse finNFSe","TSRTCFinNFSe",false],["IndFinal","http://www.sped.fazenda.gov.br/nfse indFinal,omitempty","TSRTCIndFinal",false],["CIndOp","http://www.sped.fazenda.gov.br/nfse cIndOp","TSRTCCodIndOp",false],["TpOper","http://www.sped.fazenda.gov.br/nfse tpOper,omitempty","TSRTCTpOper",false],["GRefNFSe","http://www.sped.fazenda.gov.br/nfse gRefNFSe,omitempty","TCInfoRefNFSe",false],["TpEnteGov","http://www.sped.fazenda.gov.br/nfse tpEnteGov,omitempty","TSRTCTpEnteGov",false],["IndDest","http://www.sped.fazenda.gov.br/nfse indDest","TSRTCIndDest",false],["Dest","http://www.sped.fazenda.gov.br/nfse dest,omitempty","TCRTCInfoDest",false],["Imovel","http://www.sped.fazenda.gov.br/nfse imovel,omitempty","TCRTCInfoImovel",false],["Valores","http://www.sped.fazenda.gov.br/nfse valores","TCRTCInfoValoresIBSCBS",false]],"TCRTCInfoImovel":[["InscImobFisc","http://www.sped.fazenda.gov.br/nfse inscImobFisc,omitempty","TSInscImobFisc",false],["CCIB","http://www.sped.fazenda.gov.br/nfse cCIB,omitempty","TSCodCIB",false],["End","http://www.sped.fazenda.gov.br/nfse end,omitempty","TCEnderObraEvento",false]],"TCRTCInfoReeRepRes":[["Documentos","http://www.sped.fazenda.gov.br/nfse documentos,omitempty","TCRTCListaDoc",true]],"TCRTCInfoTributosDif":[["PDifUF","http://www.sped.fazenda.gov.br/nfse pDifUF","TSDec3V2",false],["PDifMun","http://www.sped.fazenda.gov.br/nfse pDifMun","TSDec3V2",false],["PDifCBS","http://www.sped.fazenda.gov.br/nfse pDifCBS","TSDec3V2",false]],"TCRTCInfoTributosIBSCBS":[["GIBSCBS","http://www.sped.fazenda.gov.br/nfse gIBSCBS","TCRTCInfoTributosSitClas",false]],"TCRTCInfoTributosSitClas":[["CST","http://www.sped.fazenda.gov.br/nfse CST","TSRTCCodSitTrib",false],["CClassTrib","http://www.sped.fazenda.gov.br/nfse cClassTrib","TSRTCCodClassTrib",false],["CCredPres","http://www.sped.fazenda.gov.br/nfse cCredPres,omitempty","TSRTCCodCredPres",false],["GTribRegular","http://www.sped.fazenda.gov.br/nfse gTribRegular,omitempty","TCRTCInfoTributosTribRegular",false],["GDif","http://www.sped.fazenda.gov.br/nfse gDif,omitempty","TCRTCInfoTributosDif",false]],"TCRTCInfoTributosTribRegular":[["CSTReg","http://www.sped.fazenda.gov.br/nfse CSTReg","TSRTCCodSitTrib",false],["CClassTribReg","http://www.sped.fazenda.gov.br/nfse cClassTribReg","TSRTCCodClassTrib",false]],"TCRTCInfoValoresIBSCBS":[["GReeRepRes","http://www.sped.fazenda.gov.br/nfse gReeRepRes,omitempty","TCRTCInfoReeRepRes",false],["Trib","http://www.sped.fazenda.gov.br/nfse trib","TCRTCInfoTributosIBSCBS",false]],"TCRTCListaDoc":[["DFeNacional","http://www.sped.fazenda.gov.br/nfse dFeNacional,omitempty","TCRTCListaDocDFe",false],["DocFiscalOutro","http://www.sped.fazenda.gov.br/nfse docFiscalOutro,omitempty","TCRTCListaDocFiscalOutro",false],["DocOutro","http://www.sped.fazenda.gov.br/nfse docOutro,omitempty","TCRTCListaDocOutro",false],["Fornec","http://www.sped.fazenda.gov.br/nfse fornec,omitempty","TCRTCListaDocFornec",false],["DtEmiDoc","http://www.sped.fazenda.gov.br/nfse dtEmiDoc","TSData",false],["DtCompDoc","http://www.sped.fazenda.gov.br/nfse dtCompDoc","TSData",false],["TpReeRepRes","http://www.sped.fazenda.gov.br/nfse tpReeRepRes","TSRTCTpReeRepRes",false],["XTpReeRepRes","http://www.sped.fazenda.gov.br/nfse xTpReeRepRes,omitempty","TSDesc150",false],["VlrReeRepRes","http://www.sped.fazenda.gov.br/nfse vlrReeRepRes","TSDec15V2",false]],"TCRTCListaDocDFe":[["TipoChaveDFe","http://www.sped.fazenda.gov.br/nfse tipoChaveDFe","TSRTCTipoChaveDFe",false],["XTipoChaveDFe","http://www.sped.fazenda.gov.br/nfse xTipoChaveDFe,omitempty","TSDesc255",false],["ChaveDFe","http://www.sped.fazenda.gov.br/nfse chaveDFe","TSRTCChaveDFe",false]],"TCRTCListaDocFiscalOutro":[["CMunDocFiscal","http://www.sped.fazenda.gov.br/nfse cMunDocFiscal","TSNum7Dig",false],["NDocFiscal","http://www.sped.fazenda.gov.br/nfse nDocFiscal","TSDesc255",false],["XDocFiscal","http://www.sped.fazenda.gov.br/nfse xDocFiscal","TSDesc255",false]],"TCRTCListaDocFornec":[["CNPJ","http://www.sped.fazenda.gov.br/nfse CNPJ,omitempty","TSCNPJ",false],["CPF","http://www.sped.fazenda.gov.br/nfse CPF,omitempty","TSCPF",false],["NIF","http://www.sped.fazenda.gov.br/nfse NIF,omitempty","TSNIF",false],["CNaoNIF","http://www.sped.fazenda.gov.br/nfse cNaoNIF,omitempty","TSCodNaoNIF",false],["XNome","http://www.sped.fazenda.gov.br/nfse xNome","TSDesc150",false]],"TCRTCListaDocOutro":[["NDoc","http://www.sped.fazenda.gov.br/nfse nDoc","TSDesc255",false],["XDoc","http://www.sped.fazenda.gov.br/nfse xDoc","TSDesc255",false]],"TCRTCTotalCBS":[["GCBSCredPres","http://www.sped.fazenda.gov.br/nfse gCBSCredPres,omitempty","TCRTCTotalCBSCredPres",false],["VDifCBS","http://www.sped.fazenda.gov.br/nfse vDifCBS,omitempty","TSDec15V2",false],["VCBS","http://www.sped.fazenda.gov.br/nfse vCBS","TSDec15V2",false]],"TCRTCTotalCBSCredPres":[["PCredPresCBS","http://www.sped.fazenda.gov.br/nfse pCredPresCBS","TSDec2V2",false],["VCredPresCBS","http://www.sped.fazenda.gov.br/nfse vCredPresCBS","TSDec15V2",false]],"TCRTCTotalCIBS":[["VTotNF","http://www.sped.fazenda.gov.br/nfse vTotNF","TSDec15V2",false],["GIBS","http://www.sped.fazenda.gov.br/nfse gIBS","TCRTCTotalIBS",false],["GCBS","http://www.sped.fazenda.gov.br/nfse gCBS","TCRTCTotalCBS",false],["GTribRegular","http://www.sped.fazenda.gov.br/nfse gTribRegular,omitempty","TCRTCTotalTribRegular",false],["GTribCompraGov","http://www.sped.fazenda.gov.br/nfse gTribCompraGov,omitempty","TCRTCTotalTribCompraGov",false]],"TCRTCTotalIBS":[["VIBSTot","http://www.sped.fazenda.gov.br/nfse vIBSTot","TSDec15V2",false],["GIBSCredPres","http://www.sped.fazenda.gov.br/nfse gIBSCredPres,omitempty","TCRTCTotalIBSCredPres",false],["GIBSUFTot","http://www.sped.fazenda.gov.br/nfse gIBSUFTot","TCRTCTotalIBSUF",false],["GIBSMunTot","http://www.sped.fazenda.gov.br/nfse gIBSMunTot","TCRTCTotalIBSMun",false]],"TCRTCTotalIBSCredPres":[["PCredPresIBS","http://www.sped.fazenda.gov.br/nfse pCredPresIBS","TSDec2V2",false],["VCredPresIBS","http://www.sped.fazenda.gov.br/nfse vCredPresIBS","TSDec15V2",false]],"TCRTCTotalIBSMun":[["VDifMun","http://www.sped.fazenda.gov.br/nfse vDifMun,omitempty","TSDec15V2",false],["VIBSMun","http://www.sped.fazenda.gov.br/nfse vIBSMun","TSDec15V2",false]],"TCRTCTotalIBSUF":[["VDifUF","http://www.sped.fazenda.gov.br/nfse vDifUF,omitempty","TSDec15V2",false],["VIBSUF","http://www.sped.fazenda.gov.br/nfse vIBSUF","TSDec15V2",false]],"TCRTCTotalTribCompraGov":[["PIBSUF","http://www.sped.fazenda.gov.br/nfse pIBSUF","TSDec2V2",false],["VIBSUF","http://www.sped.fazenda.gov.br/nfse vIBSUF","TSDec15V2",false],["PIBSMun","http://www.sped.fazenda.gov.br/nfse pIBSMun","TSDec2V2",false],["VIBSMun","http://www.sped.fazenda.gov.br/nfse vIBSMun","TSDec15V2",false],["PCBS","http://www.sped.fazenda.gov.br/nfse pCBS","TSDec2V2",false],["VCBS","http://www.sped.fazenda.gov.br/nfse vCBS","TSDec15V2",false]],"TCRTCTotalTribRegular":[["PAliqEfeRegIBSUF","http://www.sped.fazenda.gov.br/nfse pAliqEfeRegIBSUF","TSDec2V2",false],["VTribRegIBSUF","http://www.sped.fazenda.gov.br/nfse vTribRegIBSUF","TSDec15V2",false],["PAliqEfeRegIBSMun","http://www.sped.fazenda.gov.br/nfse pAliqEfeRegIBSMun","TSDec2V2",false],["VTribRegIBSMun","http://www.sped.fazenda.gov.br/nfse vTribRegIBSMun","TSDec15V2",false],["PAliqEfeRegCBS","http://www.sped.fazenda.gov.br/nfse pAliqEfeRegCBS","TSDec2V2",false],["VTribRegCBS","http://www.sped.fazenda.gov.br/nfse vTribRegCBS","TSDec15V2",false]],"TCRTCValoresIBSCBS":[["VBC","http://www.sped.fazenda.gov.br/nfse vBC","TSDec15V2",false],["VCalcReeRepRes","http://www.sped.fazenda.gov.br/nfse vCalcReeRepRes,omitempty","TSDec15V2",false],["UF","http://www.sped.fazenda.gov.br/nfse uf","TCRTCValoresIBSCBSUF",false],["Mun","http://www.sped.fazenda.gov.br/nfse mun","TCRTCValoresIBSCBSMun",false],["Fed","http://www.sped.fazenda.gov.br/nfse fed","TCRTCValoresIBSCBSFed",false]],"TCRTCValoresIBSCBSFed":[["PCBS","http://www.sped.fazenda.gov.br/nfse pCBS","TSDec2V2",false],["PRedAliqCBS","http://www.sped.fazenda.gov.br/nfse pRedAliqCBS,omitempty","TSDec3V2",false],["PAliqEfetCBS","http://www.sped.fazenda.gov.br/nfse pAliqEfetCBS","TSDec2V2",false]],"TCRTCValoresIBSCBSMun":[["PIBSMun","http://www.sped.fazenda.gov.br/nfse pIBSMun","TSDec2V2",false],["PRedAliqMun","http://www.sped.fazenda.gov.br/nfse pRedAliqMun,omitempty","TSDec3V2",false],["PAliqEfetMun","http://www.sped.fazenda.gov.br/nfse pAliqEfetMun","TSDec2V2",false]],"TCRTCValoresIBSCBSUF":[["PIBSUF","http://www.sped.fazenda.gov.br/nfse pIBSUF","TSDec2V2",false],["PRedAliqUF","http://www.sped.fazenda.gov.br/nfse pRedAliqUF,omitempty","TSDec3V2",false],["PAliqEfetUF","http://www.sped.fazenda.gov.br/nfse pAliqEfetUF","TSDec2V2",false]],"TCRegTrib":[["OpSimpNac","http://www.sped.fazenda.gov.br/nfse opSimpNac","TSOpSimpNac",false],["RegApTribSN","http://www.sped.fazenda.gov.br/nfse regApTribSN,omitempty","TSRegimeApuracaoSimpNac",false],["RegEspTrib","http://www.sped.fazenda.gov.br/nfse regEspTrib","TSRegEspTrib",false]],"TCServ":[["LocPrest","http://www.sped.fazenda.gov.br/nfse locPrest","TCLocPrest",false],["CServ","http://www.sped.fazenda.gov.br/nfse cServ","TCCServ",false],["ComExt","http://www.sped.fazenda.gov.br/nfse comExt,omitempty","TCComExterior",false],["Obra","http://www.sped.fazenda.gov.br/nfse obra,omitempty","TCInfoObra",false],["AtvEvento","http://www.sped.fazenda.gov.br/nfse atvEvento,omitempty","TCAtvEvento",false],["InfoCompl","http://www.sped.fazenda.gov.br/nfse infoCompl,omitempty","TCInfoCompl",false]],"TCSubstituicao":[["ChSubstda","http://www.sped.fazenda.gov.br/nfse chSubstda","TSChaveNFSe",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodJustSubst",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty","TSMotivo",false]],"TCTribFederal":[["Piscofins","http://www.sped.fazenda.gov.br/nfse piscofins,omitempty","TCTribOutrosPISCOFINS",false],["VRetCP","http://www.sped.fazenda.gov.br/nfse vRetCP,omitempty","TSDec15V2",false],["VRetIRRF","http://www.sped.fazenda.gov.br/nfse vRetIRRF,omitempty","TSDec15V2",false],["VRetCSLL","http://www.sped.fazenda.gov.br/nfse vRetCSLL,omitempty","TSDec15V2",false]],"TCTribMunicipal":[["TribISSQN","http://www.sped.fazenda.gov.br/nfse tribISSQN","TSTribISSQN",false],["CPaisResult","http://www.sped.fazenda.gov.br/nfse cPaisResult,omitempty","TSCodPaisISO",false],["TpImunidade","http://www.sped.fazenda.gov.br/nfse tpImunidade,omitempty","TSTipoImunidadeISSQN",false],["ExigSusp","http://www.sped.fazenda.gov.br/nfse exigSusp,omitempty","TCExigSuspensa",false],["BM","http://www.sped.fazenda.gov.br/nfse BM,omitempty","TCBeneficioMunicipal",false],["TpRetISSQN","http://www.sped.fazenda.gov.br/nfse tpRetISSQN","TSTipoRetISSQN",false],["PAliq","http://www.sped.fazenda.gov.br/nfse pAliq,omitempty","TSDec1V2",false]],"TCTribOutrosPISCOFINS":[["CST","http://www.sped.fazenda.gov.br/nfse CST","TSTipoCST",false],["VBCPISCOFINS","http://www.sped.fazenda.gov.br/nfse vBCPisCofins,omitempty","TSDec15V2",false],["PAliqPIS","http://www.sped.fazenda.gov.br/nfse pAliqPis,omitempty","TSDec2V2",false],["PAliqCOFINS","http://www.sped.fazenda.gov.br/nfse pAliqCofins,omitempty","TSDec2V2",false],["VPIS","http://www.sped.fazenda.gov.br/nfse vPis,omitempty","TSDec15V2",false],["VCOFINS","http://www.sped.fazenda.gov.br/nfse vCofins,omitempty","TSDec15V2",false],["TpRetPISCOFINS","http://www.sped.fazenda.gov.br/nfse tpRetPisCofins,omitempty","TSTipoRetPISCOFINS",false]],"TCTribTotal":[["VTotTrib","http://www.sped.fazenda.gov.br/nfse vTotTrib,omitempty","TCTribTotalMonet",false],["PTotTrib","http://www.sped.fazenda.gov.br/nfse pTotTrib,omitempty","TCTribTotalPercent",false],["IndTotTrib","http://www.sped.fazenda.gov.br/nfse indTotTrib,omitempty","TSTipoIndTotTrib",false],["PTotTribSN","http://www.sped.fazenda.gov.br/nfse pTotTribSN,omitempty","TSDec2V2",false]],"TCTribTotalMonet":[["VTotTribFed","http://www.sped.fazenda.gov.br/nfse vTotTribFed","TSDec15V2",false],["VTotTribEst","http://www.sped.fazenda.gov.br/nfse vTotTribEst","TSDec15V2",false],["VTotTribMun","http://www.sped.fazenda.gov.br/nfse vTotTribMun","TSDec15V2",false]],"TCTribTotalPercent":[["PTotTribFed","http://www.sped.fazenda.gov.br/nfse pTotTribFed","TSDec3V2",false],["PTotTribEst","http://www.sped.fazenda.gov.br/nfse pTotTribEst","TSDec3V2",false],["PTotTribMun","http://www.sped.fazenda.gov.br/nfse pTotTribMun","TSDec3V2",false]],"TCVDescCondIncond":[["VDescIncond","http://www.sped.fazenda.gov.br/nfse vDescIncond,omitempty","TSDec15V2",false],["VDescCond","http://www.sped.fazenda.gov.br/nfse vDescCond,omitempty","TSDec15V2",false]],"TCVServPrest":[["VReceb","http://www.sped.fazenda.gov.br/nfse vReceb,omitempty","TSDec15V2",false],["VServ","http://www.sped.fazenda.gov.br/nfse vServ","TSDec15V2",false]],"TCValoresNFSe":[["VCalcDR","http://www.sped.fazenda.gov.br/nfse vCalcDR,omitempty","TSDec15V2",false],["TpBM","http://www.sped.fazenda.gov.br/nfse tpBM,omitempty","TBMISSQN",false],["VCalcBM","http://www.sped.fazenda.gov.br/nfse vCalcBM,omitempty","TSDec15V2",false],["VBC","http://www.sped.fazenda.gov.br/nfse vBC,omitempty","TSDec15V2",false],["PAliqAplic","http://www.sped.fazenda.gov.br/nfse pAliqAplic,omitempty","TSDec1V2",false],["VISSQN","http://www.sped.fazenda.gov.br/nfse vISSQN,omitempty","TSDec15V2",false],["VTotalRet","http://www.sped.fazenda.gov.br/nfse vTotalRet,omitempty","TSDec15V2",false],["VLiq","http://www.sped.fazenda.gov.br/nfse vLiq","TSDec15V2",false]],"TE101101":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodJustCanc",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo","TSMotivo",false]],"TE101103":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodJustAnaliseFiscalCanc",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo","TSMotivo",false]],"TE105102":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodJustSubst",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty","TSMotivo",false],["ChSubstituta","http://www.sped.fazenda.gov.br/nfse chSubstituta","TSChaveNFSe",false]],"TE105104":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CPFAgTrib","http://www.sped.fazenda.gov.br/nfse CPFAgTrib","TSCPF",false],["NProcAdm","http://www.sped.fazenda.gov.br/nfse nProcAdm,omitempty","TSNumProcAdmAnaliseFiscalCanc",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodJustAnaliseFiscalCancDef",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo","TSMotivo",false]],"TE105105":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CPFAgTrib","http://www.sped.fazenda.gov.br/nfse CPFAgTrib","TSCPF",false],["NProcAdm","http://www.sped.fazenda.gov.br/nfse nProcAdm,omitempty","TSNumProcAdmAnaliseFiscalCanc",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodJustAnaliseFiscalCancIndef",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo","TSMotivo",false]],"TE202201":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false]],"TE202205":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodMotivoRejeicao",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty","TSMotivo",false]],"TE203202":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false]],"TE203206":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodMotivoRejeicao",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty","TSMotivo",false]],"TE204203":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false]],"TE204207":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CMotivo","http://www.sped.fazenda.gov.br/nfse cMotivo","TSCodMotivoRejeicao",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo,omitempty","TSMotivo",false]],"TE205204":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false]],"TE205208":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CPFAgTrib","http://www.sped.fazenda.gov.br/nfse CPFAgTrib","TSCPF",false],["IDEvManifRej","http://www.sped.fazenda.gov.br/nfse idEvManifRej","TSIDNumEvento",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo","TSMotivo",false]],"TE305101":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CPFAgTrib","http://www.sped.fazenda.gov.br/nfse CPFAgTrib","TSCPF",false],["NProcAdm","http://www.sped.fazenda.gov.br/nfse nProcAdm","TSNumProcAdmAnaliseFiscalCanc",false],["XProcAdm","http://www.sped.fazenda.gov.br/nfse xProcAdm","TSMotivo",false]],"TE305102":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CPFAgTrib","http://www.sped.fazenda.gov.br/nfse CPFAgTrib","TSCPF",false],["CodEvento","http://www.sped.fazenda.gov.br/nfse codEvento","TSCodigoEventoNFSe",false],["XMotivo","http://www.sped.fazenda.gov.br/nfse xMotivo","TSMotivo",false]],"TE305103":[["XDesc","http://www.sped.fazenda.gov.br/nfse xDesc","string",false],["CPFAgTrib","http://www.sped.fazenda.gov.br/nfse CPFAgTrib","TSCPF",false],["IDBloqOfic","http://www.sped.fazenda.gov.br/nfse idBloqOfic","TSIDNumEvento",false]],"Transform":[["XMLName","http://www.w3.org/2000/09/xmldsig# Transform","string",false],["Content","","TransformType",false]],"TransformType":[["Algorithm","Algorithm,attr","AnyURI",false],["InnerXML",",innerxml","string",false]],"Transforms":[["XMLName","http://www.w3.org/2000/09/xmldsig# Transforms","string",false],["Content","","TransformsType",false]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509Data":[["XMLName","http://www.w3.org/2000/09/xmldsig# X509Data","string",false],["Content","","X509DataType",false]],"X509DataType":[["InnerXML",",innerxml","string",false]],"X509IssuerSerialType":[["X509IssuerName","http://www.w3.org/2000/09/xmldsig# X509IssuerName","String",false],["X509SerialNumber","http://www.w3.org/2000/09/xmldsig# X509SerialNumber","Integer",false]]};
