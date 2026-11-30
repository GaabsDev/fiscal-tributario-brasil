export interface RawElement { XmlName: string; Attrs: ReadonlyArray<XmlAttribute>; InnerXML: string }
export interface XmlAttribute { Name: string; Value: string }
export interface TCCompradorOuro {
    TpComp: TSTipoCompOuro;
    CNPJ?: TSCNPJ;
    IDCPF?: TCIDCPFCompVend;
    NIF?: TSNIF;
    XNome?: TSNomeFantasia;
    End: TCEnderecoVendedor;
    Fone?: TSTelefone;
    Email?: TSEmail;
}
export interface TCDAO {
    Versao: TVerNFeOuro;
    InfDAO: TCInfDAO;
    Signature?: SignatureType;
}
export interface TCDetInfoOuro {
    TpOuro: TSTipologiaOuro;
    TeorOuro: TSDec2V2;
    Metodo: TSMetodoPurezaOuro;
    QtdOuroBruto: TSDec15V2;
    CNCM: TSNomComumMercosul;
}
export interface TCDetOuro {
    VUnGrOuro: TSDec15V2;
    InfOuro: ReadonlyArray<TCDetInfoOuro>;
}
export interface TCEmitenteDAO {
    CNPJ: TSCNPJ;
    IM: TSInscMun;
    XNome?: TSNomeFantasia;
    End?: TCEnderecoEmit;
    Fone?: TSTelefone;
    Email?: TSEmail;
}
export interface TCEndExterior {
    CPais: TSCodPaisISO;
    CEndPost: TSCodigoEndPostal;
    XCidade: TSCidade;
    XEstProvReg: TSEstadoProvRegiao;
}
export interface TCEndNacional {
    CMun: TSCodMunIBGE;
    CEP: TSCEP;
}
export interface TCEnderecoEmit {
    CMun: TSCodMunIBGE;
    CEP: TSCEP;
    XLgr: TSLogradouro;
    Nro: TSNumeroEndereco;
    XCpl?: TSComplementoEndereco;
    XBairro: TSBairro;
}
export interface TCEnderecoPostoAtend {
    CMun: TSCodMunIBGE;
    CEP?: TSCEP;
    XLgr: TSLogradouro;
    Nro: TSNumeroEndereco;
    XCpl?: TSComplementoEndereco;
    XBairro: TSBairro;
}
export interface TCEnderecoVendedor {
    EndNac?: TCEndNacional;
    EndExt?: TCEndExterior;
    XLgr: TSLogradouro;
    Nro: TSNumeroEndereco;
    XCpl?: TSComplementoEndereco;
    XBairro: TSBairro;
}
export interface TCIDCNPJVendedor {
    CNPJ: TSCNPJ;
    CPFRepPJ: TSCPF;
}
export interface TCIDCPFCompVend {
    CPF: TSCPF;
    NDI: TSNumDocIdent;
    OrgExp: TSDesc60;
}
export interface TCIDTranspOuro {
    CNPJ?: TSCNPJ;
    CPF?: TSCPF;
    XNome: TSNomeFantasia;
    CMunOr: TSCodMunIBGE;
    CMunDest: TSCodMunIBGE;
}
export interface TCInfAquisOuro {
    NTitLavra: TSNumTitLavra;
    CNPJ?: TSCNPJ;
    CPF?: TSCPF;
    NProcPermLavra: TSNumProcPermLavra;
    CMun: TSCodMunIBGE;
    AreaLavra: TSDesc255;
    FaseProcPerm: TSTipoFaseProcPerm;
    SitPLG: TSTipoSituacoPLG;
    DtVencPLG: TSData;
    NLicAmb: TSNumLicAmbiental;
    OrgLicAmb: TSDesc255;
    NGuia?: TSNumGuia;
    DEmisGuia?: TSData;
    DFimTrans?: TSData;
    LocalAq: TCInfLocalAquis;
    PgtoOp?: TCInfPgtoAquis;
}
export interface TCInfComercioExtOuro {
    NEdmov: TSNumEDmov;
    CMun?: TSCodMunIBGE;
}
export interface TCInfDAO {
    ID: TSIDDAO;
    TpAmb: TSTipoAmbiente;
    DhEmi: TSDateTimeUTC;
    VerAplic: TSVerAplic;
    SerieDAO: TSSerieDAO;
    NDAO: TSNumDAO;
    OpDAO: TSTipoOperDAO;
    TpOp: TSTipoPapelEmitente;
    DCompet: TSData;
    CMunEmi: TSCodMunIBGE;
    Subst?: TCSubstituicao;
    Emit: TCEmitenteDAO;
    Vendedor?: TCVendedorOuro;
    Comprador?: TCCompradorOuro;
    Transp?: TCTranspOuro;
    InfOp: TCInfOperOuro;
    NotasRef?: TCNotasReferenc;
    Ouro: TCDetOuro;
    XInfComp?: TSDesc255;
}
export interface TCInfLocalAquis {
    CPF: TSCPF;
    NUnicad?: TSNumDoisDigitos;
    XNome: TSNomeFantasia;
    End: TCEnderecoPostoAtend;
    Fone?: TSTelefone;
    Email?: TSEmail;
}
export interface TCInfNFeOuro {
}
export interface TCInfNegocOuro {
    NatOp: TSTipoNatNegocOuro;
    CustodCNPJ?: TSCNPJ;
}
export interface TCInfOperOuro {
    Aquis?: TCInfAquisOuro;
    Regmin?: TCRegAprMineral;
    Remes?: TCInfRemessaOuro;
    Negoc?: TCInfNegocOuro;
    Comex?: TCInfComercioExtOuro;
}
export interface TCInfPgtoAquis {
    NBanco: TSNumBanco;
    NAgencia: TSNumAgencia;
    NConta: TSNumConta;
}
export interface TCInfRemessaOuro {
    NatRem: TSTipoNatRemessa;
    CNPJ?: TSCNPJ;
    CPF?: TSCPF;
    XNome?: TSNomeFantasia;
    End?: TCEnderecoEmit;
    Fone?: TSTelefone;
    Email?: TSEmail;
}
export interface TCNFeOuro {
    Versao: TVerNFeOuro;
    InfNFeOuro: TCInfNFeOuro;
    Signature: SignatureType;
}
export interface TCNotasReferenc {
    ChaveAcesso: ReadonlyArray<TSChaveNFeOuro>;
}
export interface TCRegAprMineral {
    XInfo: TSDescPrimVendaOuro;
}
export interface TCSubstituicao {
    ChSubstda: TSChaveNFeOuro;
    CMotivo: TSCodMotivSubst;
    XMotivo?: TSMotivo;
}
export interface TCTranspOuro {
    IDTransp: ReadonlyArray<TCIDTranspOuro>;
}
export interface TCVendedorOuro {
    TpVend: TSTipoVendOuro;
    IDCNPJ?: TCIDCNPJVendedor;
    IDCPF?: TCIDCPFCompVend;
    NIF?: TSNIF;
    XNome?: TSNomeFantasia;
    NRegVend?: TSNumRegComercVend;
    End: TCEnderecoVendedor;
    Fone?: TSTelefone;
    Email?: TSEmail;
}
export type TSBairro = string;
export type TSCEP = string;
export type TSCNPJ = string;
export type TSCPF = string;
export type TSChaveNFeOuro = string;
export type TSCidade = string;
export type TSCodMotivSubst = string;
export type TSCodMunIBGE = string;
export type TSCodPaisISO = string;
export type TSCodigoEndPostal = string;
export type TSComplementoEndereco = string;
export type TSData = string;
export type TSDateTimeUTC = string;
export type TSDec15V2 = string;
export type TSDec1V2 = string;
export type TSDec2V2 = string;
export type TSDesc255 = string;
export type TSDesc60 = string;
export type TSDescPrimVendaOuro = string;
export type TSEmail = string;
export type TSEstadoProvRegiao = string;
export type TSIDDAO = string;
export type TSInscMun = string;
export type TSLogradouro = string;
export type TSMetodoPurezaOuro = string;
export type TSMotivo = string;
export type TSNIF = string;
export type TSNomComumMercosul = string;
export type TSNomeFantasia = string;
export type TSNumAgencia = string;
export type TSNumBanco = string;
export type TSNumConta = string;
export type TSNumDAO = string;
export type TSNumDocIdent = string;
export type TSNumDoisDigitos = string;
export type TSNumEDmov = string;
export type TSNumGuia = string;
export type TSNumLicAmbiental = string;
export type TSNumProcPermLavra = string;
export type TSNumRegComercVend = string;
export type TSNumTitLavra = string;
export type TSNumeroEndereco = string;
export type TSSerieDAO = string;
export type TSString = string;
export type TSStringComQuebraDeLinha = string;
export type TSTelefone = string;
export type TSTipoAmbiente = string;
export type TSTipoCompOuro = string;
export type TSTipoFaseProcPerm = string;
export type TSTipoInscFederal = string;
export type TSTipoNatNegocOuro = string;
export type TSTipoNatRemessa = string;
export type TSTipoOperDAO = string;
export type TSTipoPapelEmitente = string;
export type TSTipoSituacoPLG = string;
export type TSTipoVendOuro = string;
export type TSTipologiaOuro = string;
export type TSVerAplic = string;
export type TVerNFeOuro = string;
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
export interface NFeOuro {
    XMLName: string;
    Content: TCNFeOuro;
}
export interface Signature {
    XMLName: string;
    Content: SignatureType;
}
export const xmlLayouts: import("../native-xml.js").XmlLayouts = {"KeyInfoType":[["ID","Id,attr,omitempty","ID",false],["X509Data","http://www.w3.org/2000/09/xmldsig# X509Data","X509DataType",false]],"NFeOuro":[["XMLName","http://www.sped.fazenda.gov.br/nfeouro NFeOuro","string",false],["Content","","TCNFeOuro",false]],"ReferenceType":[["ID","Id,attr,omitempty","ID",false],["URI","URI,attr","string",false],["TypeField","Type,attr,omitempty","AnyURI",false],["Transforms","http://www.w3.org/2000/09/xmldsig# Transforms","TransformsType",false],["DigestMethod","http://www.w3.org/2000/09/xmldsig# DigestMethod","ReferenceTypeDigestMethod",false],["DigestValue","http://www.w3.org/2000/09/xmldsig# DigestValue","DigestValueType",false]],"ReferenceTypeDigestMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"Signature":[["XMLName","http://www.w3.org/2000/09/xmldsig# Signature","string",false],["Content","","SignatureType",false]],"SignatureType":[["ID","Id,attr,omitempty","ID",false],["SignedInfo","http://www.w3.org/2000/09/xmldsig# SignedInfo","SignedInfoType",false],["SignatureValue","http://www.w3.org/2000/09/xmldsig# SignatureValue","SignatureValueType",false],["KeyInfo","http://www.w3.org/2000/09/xmldsig# KeyInfo","KeyInfoType",false]],"SignatureValueType":[["Value",",chardata","Base64Binary",false],["ID","Id,attr,omitempty","ID",false]],"SignedInfoType":[["ID","Id,attr,omitempty","ID",false],["CanonicalizationMethod","http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod","SignedInfoTypeCanonicalizationMethod",false],["SignatureMethod","http://www.w3.org/2000/09/xmldsig# SignatureMethod","SignedInfoTypeSignatureMethod",false],["Reference","http://www.w3.org/2000/09/xmldsig# Reference","ReferenceType",false]],"SignedInfoTypeCanonicalizationMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"SignedInfoTypeSignatureMethod":[["Algorithm","Algorithm,attr","AnyURI",false]],"TCCompradorOuro":[["TpComp","http://www.sped.fazenda.gov.br/nfeouro tpComp","TSTipoCompOuro",false],["CNPJ","http://www.sped.fazenda.gov.br/nfeouro CNPJ,omitempty","TSCNPJ",false],["IDCPF","http://www.sped.fazenda.gov.br/nfeouro idCPF,omitempty","TCIDCPFCompVend",false],["NIF","http://www.sped.fazenda.gov.br/nfeouro NIF,omitempty","TSNIF",false],["XNome","http://www.sped.fazenda.gov.br/nfeouro xNome,omitempty","TSNomeFantasia",false],["End","http://www.sped.fazenda.gov.br/nfeouro end","TCEnderecoVendedor",false],["Fone","http://www.sped.fazenda.gov.br/nfeouro fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfeouro email,omitempty","TSEmail",false]],"TCDAO":[["Versao","versao,attr","TVerNFeOuro",false],["InfDAO","http://www.sped.fazenda.gov.br/nfeouro infDAO","TCInfDAO",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature,omitempty","SignatureType",false]],"TCDetInfoOuro":[["TpOuro","http://www.sped.fazenda.gov.br/nfeouro tpOuro","TSTipologiaOuro",false],["TeorOuro","http://www.sped.fazenda.gov.br/nfeouro teorOuro","TSDec2V2",false],["Metodo","http://www.sped.fazenda.gov.br/nfeouro metodo","TSMetodoPurezaOuro",false],["QtdOuroBruto","http://www.sped.fazenda.gov.br/nfeouro qtdOuroBruto","TSDec15V2",false],["CNCM","http://www.sped.fazenda.gov.br/nfeouro cNCM","TSNomComumMercosul",false]],"TCDetOuro":[["VUnGrOuro","http://www.sped.fazenda.gov.br/nfeouro vUnGrOuro","TSDec15V2",false],["InfOuro","http://www.sped.fazenda.gov.br/nfeouro infOuro,omitempty","TCDetInfoOuro",true]],"TCEmitenteDAO":[["CNPJ","http://www.sped.fazenda.gov.br/nfeouro CNPJ","TSCNPJ",false],["IM","http://www.sped.fazenda.gov.br/nfeouro IM","TSInscMun",false],["XNome","http://www.sped.fazenda.gov.br/nfeouro xNome,omitempty","TSNomeFantasia",false],["End","http://www.sped.fazenda.gov.br/nfeouro end,omitempty","TCEnderecoEmit",false],["Fone","http://www.sped.fazenda.gov.br/nfeouro fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfeouro email,omitempty","TSEmail",false]],"TCEndExterior":[["CPais","http://www.sped.fazenda.gov.br/nfeouro cPais","TSCodPaisISO",false],["CEndPost","http://www.sped.fazenda.gov.br/nfeouro cEndPost","TSCodigoEndPostal",false],["XCidade","http://www.sped.fazenda.gov.br/nfeouro xCidade","TSCidade",false],["XEstProvReg","http://www.sped.fazenda.gov.br/nfeouro xEstProvReg","TSEstadoProvRegiao",false]],"TCEndNacional":[["CMun","http://www.sped.fazenda.gov.br/nfeouro cMun","TSCodMunIBGE",false],["CEP","http://www.sped.fazenda.gov.br/nfeouro CEP","TSCEP",false]],"TCEnderecoEmit":[["CMun","http://www.sped.fazenda.gov.br/nfeouro cMun","TSCodMunIBGE",false],["CEP","http://www.sped.fazenda.gov.br/nfeouro CEP","TSCEP",false],["XLgr","http://www.sped.fazenda.gov.br/nfeouro xLgr","TSLogradouro",false],["Nro","http://www.sped.fazenda.gov.br/nfeouro nro","TSNumeroEndereco",false],["XCpl","http://www.sped.fazenda.gov.br/nfeouro xCpl,omitempty","TSComplementoEndereco",false],["XBairro","http://www.sped.fazenda.gov.br/nfeouro xBairro","TSBairro",false]],"TCEnderecoPostoAtend":[["CMun","http://www.sped.fazenda.gov.br/nfeouro cMun","TSCodMunIBGE",false],["CEP","http://www.sped.fazenda.gov.br/nfeouro CEP,omitempty","TSCEP",false],["XLgr","http://www.sped.fazenda.gov.br/nfeouro xLgr","TSLogradouro",false],["Nro","http://www.sped.fazenda.gov.br/nfeouro nro","TSNumeroEndereco",false],["XCpl","http://www.sped.fazenda.gov.br/nfeouro xCpl,omitempty","TSComplementoEndereco",false],["XBairro","http://www.sped.fazenda.gov.br/nfeouro xBairro","TSBairro",false]],"TCEnderecoVendedor":[["EndNac","http://www.sped.fazenda.gov.br/nfeouro endNac,omitempty","TCEndNacional",false],["EndExt","http://www.sped.fazenda.gov.br/nfeouro endExt,omitempty","TCEndExterior",false],["XLgr","http://www.sped.fazenda.gov.br/nfeouro xLgr","TSLogradouro",false],["Nro","http://www.sped.fazenda.gov.br/nfeouro nro","TSNumeroEndereco",false],["XCpl","http://www.sped.fazenda.gov.br/nfeouro xCpl,omitempty","TSComplementoEndereco",false],["XBairro","http://www.sped.fazenda.gov.br/nfeouro xBairro","TSBairro",false]],"TCIDCNPJVendedor":[["CNPJ","http://www.sped.fazenda.gov.br/nfeouro CNPJ","TSCNPJ",false],["CPFRepPJ","http://www.sped.fazenda.gov.br/nfeouro cpfRepPJ","TSCPF",false]],"TCIDCPFCompVend":[["CPF","http://www.sped.fazenda.gov.br/nfeouro CPF","TSCPF",false],["NDI","http://www.sped.fazenda.gov.br/nfeouro nDI","TSNumDocIdent",false],["OrgExp","http://www.sped.fazenda.gov.br/nfeouro orgExp","TSDesc60",false]],"TCIDTranspOuro":[["CNPJ","http://www.sped.fazenda.gov.br/nfeouro CNPJ,omitempty","TSCNPJ",false],["CPF","http://www.sped.fazenda.gov.br/nfeouro CPF,omitempty","TSCPF",false],["XNome","http://www.sped.fazenda.gov.br/nfeouro xNome","TSNomeFantasia",false],["CMunOr","http://www.sped.fazenda.gov.br/nfeouro cMunOr","TSCodMunIBGE",false],["CMunDest","http://www.sped.fazenda.gov.br/nfeouro cMunDest","TSCodMunIBGE",false]],"TCInfAquisOuro":[["NTitLavra","http://www.sped.fazenda.gov.br/nfeouro nTitLavra","TSNumTitLavra",false],["CNPJ","http://www.sped.fazenda.gov.br/nfeouro CNPJ,omitempty","TSCNPJ",false],["CPF","http://www.sped.fazenda.gov.br/nfeouro CPF,omitempty","TSCPF",false],["NProcPermLavra","http://www.sped.fazenda.gov.br/nfeouro nProcPermLavra","TSNumProcPermLavra",false],["CMun","http://www.sped.fazenda.gov.br/nfeouro cMun","TSCodMunIBGE",false],["AreaLavra","http://www.sped.fazenda.gov.br/nfeouro areaLavra","TSDesc255",false],["FaseProcPerm","http://www.sped.fazenda.gov.br/nfeouro faseProcPerm","TSTipoFaseProcPerm",false],["SitPLG","http://www.sped.fazenda.gov.br/nfeouro sitPLG","TSTipoSituacoPLG",false],["DtVencPLG","http://www.sped.fazenda.gov.br/nfeouro dtVencPLG","TSData",false],["NLicAmb","http://www.sped.fazenda.gov.br/nfeouro nLicAmb","TSNumLicAmbiental",false],["OrgLicAmb","http://www.sped.fazenda.gov.br/nfeouro orgLicAmb","TSDesc255",false],["NGuia","http://www.sped.fazenda.gov.br/nfeouro nGuia,omitempty","TSNumGuia",false],["DEmisGuia","http://www.sped.fazenda.gov.br/nfeouro dEmisGuia,omitempty","TSData",false],["DFimTrans","http://www.sped.fazenda.gov.br/nfeouro dFimTrans,omitempty","TSData",false],["LocalAq","http://www.sped.fazenda.gov.br/nfeouro localAq","TCInfLocalAquis",false],["PgtoOp","http://www.sped.fazenda.gov.br/nfeouro pgtoOp,omitempty","TCInfPgtoAquis",false]],"TCInfComercioExtOuro":[["NEdmov","http://www.sped.fazenda.gov.br/nfeouro nEdmov","TSNumEDmov",false],["CMun","http://www.sped.fazenda.gov.br/nfeouro cMun,omitempty","TSCodMunIBGE",false]],"TCInfDAO":[["ID","Id,attr","TSIDDAO",false],["TpAmb","http://www.sped.fazenda.gov.br/nfeouro tpAmb","TSTipoAmbiente",false],["DhEmi","http://www.sped.fazenda.gov.br/nfeouro dhEmi","TSDateTimeUTC",false],["VerAplic","http://www.sped.fazenda.gov.br/nfeouro verAplic","TSVerAplic",false],["SerieDAO","http://www.sped.fazenda.gov.br/nfeouro serieDAO","TSSerieDAO",false],["NDAO","http://www.sped.fazenda.gov.br/nfeouro nDAO","TSNumDAO",false],["OpDAO","http://www.sped.fazenda.gov.br/nfeouro opDAO","TSTipoOperDAO",false],["TpOp","http://www.sped.fazenda.gov.br/nfeouro tpOp","TSTipoPapelEmitente",false],["DCompet","http://www.sped.fazenda.gov.br/nfeouro dCompet","TSData",false],["CMunEmi","http://www.sped.fazenda.gov.br/nfeouro cMunEmi","TSCodMunIBGE",false],["Subst","http://www.sped.fazenda.gov.br/nfeouro subst,omitempty","TCSubstituicao",false],["Emit","http://www.sped.fazenda.gov.br/nfeouro emit","TCEmitenteDAO",false],["Vendedor","http://www.sped.fazenda.gov.br/nfeouro vendedor,omitempty","TCVendedorOuro",false],["Comprador","http://www.sped.fazenda.gov.br/nfeouro comprador,omitempty","TCCompradorOuro",false],["Transp","http://www.sped.fazenda.gov.br/nfeouro transp,omitempty","TCTranspOuro",false],["InfOp","http://www.sped.fazenda.gov.br/nfeouro infOp","TCInfOperOuro",false],["NotasRef","http://www.sped.fazenda.gov.br/nfeouro notasRef,omitempty","TCNotasReferenc",false],["Ouro","http://www.sped.fazenda.gov.br/nfeouro ouro","TCDetOuro",false],["XInfComp","http://www.sped.fazenda.gov.br/nfeouro xInfComp,omitempty","TSDesc255",false]],"TCInfLocalAquis":[["CPF","http://www.sped.fazenda.gov.br/nfeouro CPF","TSCPF",false],["NUnicad","http://www.sped.fazenda.gov.br/nfeouro nUnicad,omitempty","TSNumDoisDigitos",false],["XNome","http://www.sped.fazenda.gov.br/nfeouro xNome","TSNomeFantasia",false],["End","http://www.sped.fazenda.gov.br/nfeouro end","TCEnderecoPostoAtend",false],["Fone","http://www.sped.fazenda.gov.br/nfeouro fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfeouro email,omitempty","TSEmail",false]],"TCInfNFeOuro":[],"TCInfNegocOuro":[["NatOp","http://www.sped.fazenda.gov.br/nfeouro natOp","TSTipoNatNegocOuro",false],["CustodCNPJ","http://www.sped.fazenda.gov.br/nfeouro custodCNPJ,omitempty","TSCNPJ",false]],"TCInfOperOuro":[["Aquis","http://www.sped.fazenda.gov.br/nfeouro aquis,omitempty","TCInfAquisOuro",false],["Regmin","http://www.sped.fazenda.gov.br/nfeouro regmin,omitempty","TCRegAprMineral",false],["Remes","http://www.sped.fazenda.gov.br/nfeouro remes,omitempty","TCInfRemessaOuro",false],["Negoc","http://www.sped.fazenda.gov.br/nfeouro negoc,omitempty","TCInfNegocOuro",false],["Comex","http://www.sped.fazenda.gov.br/nfeouro comex,omitempty","TCInfComercioExtOuro",false]],"TCInfPgtoAquis":[["NBanco","http://www.sped.fazenda.gov.br/nfeouro nBanco","TSNumBanco",false],["NAgencia","http://www.sped.fazenda.gov.br/nfeouro nAgencia","TSNumAgencia",false],["NConta","http://www.sped.fazenda.gov.br/nfeouro nConta","TSNumConta",false]],"TCInfRemessaOuro":[["NatRem","http://www.sped.fazenda.gov.br/nfeouro natRem","TSTipoNatRemessa",false],["CNPJ","http://www.sped.fazenda.gov.br/nfeouro CNPJ,omitempty","TSCNPJ",false],["CPF","http://www.sped.fazenda.gov.br/nfeouro CPF,omitempty","TSCPF",false],["XNome","http://www.sped.fazenda.gov.br/nfeouro xNome,omitempty","TSNomeFantasia",false],["End","http://www.sped.fazenda.gov.br/nfeouro end,omitempty","TCEnderecoEmit",false],["Fone","http://www.sped.fazenda.gov.br/nfeouro fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfeouro email,omitempty","TSEmail",false]],"TCNFeOuro":[["Versao","versao,attr","TVerNFeOuro",false],["InfNFeOuro","http://www.sped.fazenda.gov.br/nfeouro infNFeOuro","TCInfNFeOuro",false],["Signature","http://www.w3.org/2000/09/xmldsig# Signature","SignatureType",false]],"TCNotasReferenc":[["ChaveAcesso","http://www.sped.fazenda.gov.br/nfeouro chaveAcesso,omitempty","TSChaveNFeOuro",true]],"TCRegAprMineral":[["XInfo","http://www.sped.fazenda.gov.br/nfeouro xInfo","TSDescPrimVendaOuro",false]],"TCSubstituicao":[["ChSubstda","http://www.sped.fazenda.gov.br/nfeouro chSubstda","TSChaveNFeOuro",false],["CMotivo","http://www.sped.fazenda.gov.br/nfeouro cMotivo","TSCodMotivSubst",false],["XMotivo","http://www.sped.fazenda.gov.br/nfeouro xMotivo,omitempty","TSMotivo",false]],"TCTranspOuro":[["IDTransp","http://www.sped.fazenda.gov.br/nfeouro idTransp,omitempty","TCIDTranspOuro",true]],"TCVendedorOuro":[["TpVend","http://www.sped.fazenda.gov.br/nfeouro tpVend","TSTipoVendOuro",false],["IDCNPJ","http://www.sped.fazenda.gov.br/nfeouro idCNPJ,omitempty","TCIDCNPJVendedor",false],["IDCPF","http://www.sped.fazenda.gov.br/nfeouro idCPF,omitempty","TCIDCPFCompVend",false],["NIF","http://www.sped.fazenda.gov.br/nfeouro NIF,omitempty","TSNIF",false],["XNome","http://www.sped.fazenda.gov.br/nfeouro xNome,omitempty","TSNomeFantasia",false],["NRegVend","http://www.sped.fazenda.gov.br/nfeouro nRegVend,omitempty","TSNumRegComercVend",false],["End","http://www.sped.fazenda.gov.br/nfeouro end","TCEnderecoVendedor",false],["Fone","http://www.sped.fazenda.gov.br/nfeouro fone,omitempty","TSTelefone",false],["Email","http://www.sped.fazenda.gov.br/nfeouro email,omitempty","TSEmail",false]],"TransformType":[["Algorithm","Algorithm,attr","TTransformURI",false],["XPath","http://www.w3.org/2000/09/xmldsig# XPath,omitempty","String",true]],"TransformsType":[["Transform","http://www.w3.org/2000/09/xmldsig# Transform,omitempty","TransformType",true]],"X509DataType":[["X509Certificate","http://www.w3.org/2000/09/xmldsig# X509Certificate","Base64Binary",false]]};
