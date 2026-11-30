from __future__ import annotations
from dataclasses import dataclass, field

@dataclass(kw_only=True, slots=True)
class RawElement:
    __fiscal_raw_xml__ = True
    XmlName: str
    Attrs: list[tuple[str, str]]
    InnerXML: str

@dataclass(kw_only=True, slots=True)
class TCCompradorOuro:
    TpComp: TSTipoCompOuro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro tpComp"})
    CNPJ: TSCNPJ | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro CNPJ,omitempty"})
    IDCPF: TCIDCPFCompVend | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro idCPF,omitempty"})
    NIF: TSNIF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro NIF,omitempty"})
    XNome: TSNomeFantasia | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xNome,omitempty"})
    End: TCEnderecoVendedor = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro end"})
    Fone: TSTelefone | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro fone,omitempty"})
    Email: TSEmail | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCDAO:
    Versao: TVerNFeOuro = field(metadata={"xml": "versao,attr"})
    InfDAO: TCInfDAO = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro infDAO"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCDetInfoOuro:
    TpOuro: TSTipologiaOuro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro tpOuro"})
    TeorOuro: TSDec2V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro teorOuro"})
    Metodo: TSMetodoPurezaOuro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro metodo"})
    QtdOuroBruto: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro qtdOuroBruto"})
    CNCM: TSNomComumMercosul = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro cNCM"})

@dataclass(kw_only=True, slots=True)
class TCDetOuro:
    VUnGrOuro: TSDec15V2 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro vUnGrOuro"})
    InfOuro: list[TCDetInfoOuro] = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro infOuro,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCEmitenteDAO:
    CNPJ: TSCNPJ = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro CNPJ"})
    IM: TSInscMun = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro IM"})
    XNome: TSNomeFantasia | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xNome,omitempty"})
    End: TCEnderecoEmit | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro end,omitempty"})
    Fone: TSTelefone | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro fone,omitempty"})
    Email: TSEmail | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCEndExterior:
    CPais: TSCodPaisISO = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro cPais"})
    CEndPost: TSCodigoEndPostal = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro cEndPost"})
    XCidade: TSCidade = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xCidade"})
    XEstProvReg: TSEstadoProvRegiao = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xEstProvReg"})

@dataclass(kw_only=True, slots=True)
class TCEndNacional:
    CMun: TSCodMunIBGE = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro cMun"})
    CEP: TSCEP = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro CEP"})

@dataclass(kw_only=True, slots=True)
class TCEnderecoEmit:
    CMun: TSCodMunIBGE = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro cMun"})
    CEP: TSCEP = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro CEP"})
    XLgr: TSLogradouro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xLgr"})
    Nro: TSNumeroEndereco = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro nro"})
    XCpl: TSComplementoEndereco | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xCpl,omitempty"})
    XBairro: TSBairro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xBairro"})

@dataclass(kw_only=True, slots=True)
class TCEnderecoPostoAtend:
    CMun: TSCodMunIBGE = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro cMun"})
    CEP: TSCEP | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro CEP,omitempty"})
    XLgr: TSLogradouro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xLgr"})
    Nro: TSNumeroEndereco = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro nro"})
    XCpl: TSComplementoEndereco | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xCpl,omitempty"})
    XBairro: TSBairro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xBairro"})

@dataclass(kw_only=True, slots=True)
class TCEnderecoVendedor:
    EndNac: TCEndNacional | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro endNac,omitempty"})
    EndExt: TCEndExterior | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro endExt,omitempty"})
    XLgr: TSLogradouro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xLgr"})
    Nro: TSNumeroEndereco = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro nro"})
    XCpl: TSComplementoEndereco | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xCpl,omitempty"})
    XBairro: TSBairro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xBairro"})

@dataclass(kw_only=True, slots=True)
class TCIDCNPJVendedor:
    CNPJ: TSCNPJ = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro CNPJ"})
    CPFRepPJ: TSCPF = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro cpfRepPJ"})

@dataclass(kw_only=True, slots=True)
class TCIDCPFCompVend:
    CPF: TSCPF = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro CPF"})
    NDI: TSNumDocIdent = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro nDI"})
    OrgExp: TSDesc60 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro orgExp"})

@dataclass(kw_only=True, slots=True)
class TCIDTranspOuro:
    CNPJ: TSCNPJ | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro CNPJ,omitempty"})
    CPF: TSCPF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro CPF,omitempty"})
    XNome: TSNomeFantasia = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xNome"})
    CMunOr: TSCodMunIBGE = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro cMunOr"})
    CMunDest: TSCodMunIBGE = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro cMunDest"})

@dataclass(kw_only=True, slots=True)
class TCInfAquisOuro:
    NTitLavra: TSNumTitLavra = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro nTitLavra"})
    CNPJ: TSCNPJ | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro CNPJ,omitempty"})
    CPF: TSCPF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro CPF,omitempty"})
    NProcPermLavra: TSNumProcPermLavra = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro nProcPermLavra"})
    CMun: TSCodMunIBGE = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro cMun"})
    AreaLavra: TSDesc255 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro areaLavra"})
    FaseProcPerm: TSTipoFaseProcPerm = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro faseProcPerm"})
    SitPLG: TSTipoSituacoPLG = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro sitPLG"})
    DtVencPLG: TSData = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro dtVencPLG"})
    NLicAmb: TSNumLicAmbiental = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro nLicAmb"})
    OrgLicAmb: TSDesc255 = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro orgLicAmb"})
    NGuia: TSNumGuia | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro nGuia,omitempty"})
    DEmisGuia: TSData | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro dEmisGuia,omitempty"})
    DFimTrans: TSData | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro dFimTrans,omitempty"})
    LocalAq: TCInfLocalAquis = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro localAq"})
    PgtoOp: TCInfPgtoAquis | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro pgtoOp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCInfComercioExtOuro:
    NEdmov: TSNumEDmov = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro nEdmov"})
    CMun: TSCodMunIBGE | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro cMun,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCInfDAO:
    ID: TSIDDAO = field(metadata={"xml": "Id,attr"})
    TpAmb: TSTipoAmbiente = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro tpAmb"})
    DhEmi: TSDateTimeUTC = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro dhEmi"})
    VerAplic: TSVerAplic = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro verAplic"})
    SerieDAO: TSSerieDAO = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro serieDAO"})
    NDAO: TSNumDAO = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro nDAO"})
    OpDAO: TSTipoOperDAO = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro opDAO"})
    TpOp: TSTipoPapelEmitente = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro tpOp"})
    DCompet: TSData = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro dCompet"})
    CMunEmi: TSCodMunIBGE = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro cMunEmi"})
    Subst: TCSubstituicao | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro subst,omitempty"})
    Emit: TCEmitenteDAO = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro emit"})
    Vendedor: TCVendedorOuro | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro vendedor,omitempty"})
    Comprador: TCCompradorOuro | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro comprador,omitempty"})
    Transp: TCTranspOuro | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro transp,omitempty"})
    InfOp: TCInfOperOuro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro infOp"})
    NotasRef: TCNotasReferenc | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro notasRef,omitempty"})
    Ouro: TCDetOuro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro ouro"})
    XInfComp: TSDesc255 | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xInfComp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCInfLocalAquis:
    CPF: TSCPF = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro CPF"})
    NUnicad: TSNumDoisDigitos | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro nUnicad,omitempty"})
    XNome: TSNomeFantasia = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xNome"})
    End: TCEnderecoPostoAtend = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro end"})
    Fone: TSTelefone | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro fone,omitempty"})
    Email: TSEmail | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCInfNFeOuro:
    pass

@dataclass(kw_only=True, slots=True)
class TCInfNegocOuro:
    NatOp: TSTipoNatNegocOuro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro natOp"})
    CustodCNPJ: TSCNPJ | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro custodCNPJ,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCInfOperOuro:
    Aquis: TCInfAquisOuro | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro aquis,omitempty"})
    Regmin: TCRegAprMineral | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro regmin,omitempty"})
    Remes: TCInfRemessaOuro | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro remes,omitempty"})
    Negoc: TCInfNegocOuro | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro negoc,omitempty"})
    Comex: TCInfComercioExtOuro | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro comex,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCInfPgtoAquis:
    NBanco: TSNumBanco = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro nBanco"})
    NAgencia: TSNumAgencia = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro nAgencia"})
    NConta: TSNumConta = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro nConta"})

@dataclass(kw_only=True, slots=True)
class TCInfRemessaOuro:
    NatRem: TSTipoNatRemessa = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro natRem"})
    CNPJ: TSCNPJ | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro CNPJ,omitempty"})
    CPF: TSCPF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro CPF,omitempty"})
    XNome: TSNomeFantasia | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xNome,omitempty"})
    End: TCEnderecoEmit | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro end,omitempty"})
    Fone: TSTelefone | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro fone,omitempty"})
    Email: TSEmail | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCNFeOuro:
    Versao: TVerNFeOuro = field(metadata={"xml": "versao,attr"})
    InfNFeOuro: TCInfNFeOuro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro infNFeOuro"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})

@dataclass(kw_only=True, slots=True)
class TCNotasReferenc:
    ChaveAcesso: list[TSChaveNFeOuro] = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro chaveAcesso,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCRegAprMineral:
    XInfo: TSDescPrimVendaOuro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xInfo"})

@dataclass(kw_only=True, slots=True)
class TCSubstituicao:
    ChSubstda: TSChaveNFeOuro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro chSubstda"})
    CMotivo: TSCodMotivSubst = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro cMotivo"})
    XMotivo: TSMotivo | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xMotivo,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTranspOuro:
    IDTransp: list[TCIDTranspOuro] = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro idTransp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCVendedorOuro:
    TpVend: TSTipoVendOuro = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro tpVend"})
    IDCNPJ: TCIDCNPJVendedor | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro idCNPJ,omitempty"})
    IDCPF: TCIDCPFCompVend | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro idCPF,omitempty"})
    NIF: TSNIF | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro NIF,omitempty"})
    XNome: TSNomeFantasia | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro xNome,omitempty"})
    NRegVend: TSNumRegComercVend | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro nRegVend,omitempty"})
    End: TCEnderecoVendedor = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro end"})
    Fone: TSTelefone | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro fone,omitempty"})
    Email: TSEmail | None = field(default=None, metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro email,omitempty"})
TSBairro = str
TSCEP = str
TSCNPJ = str
TSCPF = str
TSChaveNFeOuro = str
TSCidade = str
TSCodMotivSubst = str
TSCodMunIBGE = str
TSCodPaisISO = str
TSCodigoEndPostal = str
TSComplementoEndereco = str
TSData = str
TSDateTimeUTC = str
TSDec15V2 = str
TSDec1V2 = str
TSDec2V2 = str
TSDesc255 = str
TSDesc60 = str
TSDescPrimVendaOuro = str
TSEmail = str
TSEstadoProvRegiao = str
TSIDDAO = str
TSInscMun = str
TSLogradouro = str
TSMetodoPurezaOuro = str
TSMotivo = str
TSNIF = str
TSNomComumMercosul = str
TSNomeFantasia = str
TSNumAgencia = str
TSNumBanco = str
TSNumConta = str
TSNumDAO = str
TSNumDocIdent = str
TSNumDoisDigitos = str
TSNumEDmov = str
TSNumGuia = str
TSNumLicAmbiental = str
TSNumProcPermLavra = str
TSNumRegComercVend = str
TSNumTitLavra = str
TSNumeroEndereco = str
TSSerieDAO = str
TSString = str
TSStringComQuebraDeLinha = str
TSTelefone = str
TSTipoAmbiente = str
TSTipoCompOuro = str
TSTipoFaseProcPerm = str
TSTipoInscFederal = str
TSTipoNatNegocOuro = str
TSTipoNatRemessa = str
TSTipoOperDAO = str
TSTipoPapelEmitente = str
TSTipoSituacoPLG = str
TSTipoVendOuro = str
TSTipologiaOuro = str
TSVerAplic = str
TVerNFeOuro = str
DigestValueType = str

@dataclass(kw_only=True, slots=True)
class KeyInfoType:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    X509Data: X509DataType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# X509Data"})

@dataclass(kw_only=True, slots=True)
class ReferenceTypeDigestMethod:
    Algorithm: AnyURI = field(metadata={"xml": "Algorithm,attr"})

@dataclass(kw_only=True, slots=True)
class ReferenceType:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    URI: str = field(metadata={"xml": "URI,attr"})
    TypeField: AnyURI | None = field(default=None, metadata={"xml": "Type,attr,omitempty"})
    Transforms: TransformsType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Transforms"})
    DigestMethod: ReferenceTypeDigestMethod = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# DigestMethod"})
    DigestValue: DigestValueType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# DigestValue"})

@dataclass(kw_only=True, slots=True)
class SignatureType:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    SignedInfo: SignedInfoType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# SignedInfo"})
    SignatureValue: SignatureValueType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# SignatureValue"})
    KeyInfo: KeyInfoType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# KeyInfo"})

@dataclass(kw_only=True, slots=True)
class SignatureValueType:
    Value: Base64Binary = field(metadata={"xml": ",chardata"})
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})

@dataclass(kw_only=True, slots=True)
class SignedInfoTypeCanonicalizationMethod:
    Algorithm: AnyURI = field(metadata={"xml": "Algorithm,attr"})

@dataclass(kw_only=True, slots=True)
class SignedInfoTypeSignatureMethod:
    Algorithm: AnyURI = field(metadata={"xml": "Algorithm,attr"})

@dataclass(kw_only=True, slots=True)
class SignedInfoType:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    CanonicalizationMethod: SignedInfoTypeCanonicalizationMethod = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod"})
    SignatureMethod: SignedInfoTypeSignatureMethod = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# SignatureMethod"})
    Reference: ReferenceType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Reference"})
TTransformURI = str

@dataclass(kw_only=True, slots=True)
class TransformType:
    Algorithm: TTransformURI = field(metadata={"xml": "Algorithm,attr"})
    XPath: list[String] = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# XPath,omitempty"})

@dataclass(kw_only=True, slots=True)
class TransformsType:
    Transform: list[TransformType] = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Transform,omitempty"})

@dataclass(kw_only=True, slots=True)
class X509DataType:
    X509Certificate: Base64Binary = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# X509Certificate"})
ID = str
AnyURI = str
Base64Binary = str
String = str

@dataclass(kw_only=True, slots=True)
class NFeOuro:
    XMLName: str = field(metadata={"xml": "http://www.sped.fazenda.gov.br/nfeouro NFeOuro"})
    Content: TCNFeOuro = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
