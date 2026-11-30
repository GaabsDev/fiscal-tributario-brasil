from __future__ import annotations
from dataclasses import dataclass, field

@dataclass(kw_only=True, slots=True)
class RawElement:
    __fiscal_raw_xml__ = True
    XmlName: str
    Attrs: list[tuple[str, str]]
    InnerXML: str
TAmb = str
TCOrgaoIBGE = str
TChCTe = str
TChMDFe = str
TChNFe = str
TCNPJ = str
TCNPJOpc = str
TCodMunIBGE = str
TCodUFIBGE = str
TCodUFIBGEEX = str
TContainer = str
TCPF = str
TCPFVar = str
TData = str
TDateTimeUTC = str
TDec0302 = str
TDec0302Opc = str
TDec03020303 = str
TDec0303 = str
TDec0803 = str
TDec0803Opc = str
TDec0804 = str
TDec0804Opc = str
TDec0906Opc = str
TDec1104 = str
TDec1104Opc = str
TDec1203 = str
TDec1203Opc = str
TDec1204 = str
TDec1204Opc = str
TDec1302 = str
TDec1302Opc = str
TEmail = str
TEmit = str

@dataclass(kw_only=True, slots=True)
class TEndOrg:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xMun"})
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CEP,omitempty"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe UF"})
    CPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cPais,omitempty"})
    XPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xPais,omitempty"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe fone,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEndReEnt:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CPF,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xNome"})
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xMun"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe UF"})

@dataclass(kw_only=True, slots=True)
class TEndeEmi:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xMun"})
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CEP,omitempty"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe UF"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe fone,omitempty"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEnderFer:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xLgr"})
    Nro: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nro,omitempty"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xCpl,omitempty"})
    XBairro: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xBairro,omitempty"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xMun"})
    CEP: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CEP"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe UF"})

@dataclass(kw_only=True, slots=True)
class TEndereco:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xMun"})
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CEP,omitempty"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe UF"})
    CPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cPais,omitempty"})
    XPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xPais,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEndernac:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xMun"})
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CEP,omitempty"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe UF"})

@dataclass(kw_only=True, slots=True)
class TEnviMDFe:
    Versao: TVerMDe = field(metadata={"xml": "versao,attr"})
    IDLote: TIDLote = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe idLote"})
    MDFe: TMDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe MDFe"})
TIPv4 = str
TIDLote = str
TIe = str
TIeDest = str
TJust = str
TLatitude = str

@dataclass(kw_only=True, slots=True)
class TLocal:
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xMun"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe UF"})
TLongitude = str

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeIdeInfMunCarrega:
    CMunCarrega: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cMunCarrega"})
    XMunCarrega: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xMunCarrega"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeIdeInfPercurso:
    UFPer: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe UFPer"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeIde:
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cUF"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpAmb"})
    TpEmit: TEmit = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpEmit"})
    TpTransp: TTransp | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpTransp,omitempty"})
    Mod: TModMD = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe mod"})
    Serie: TSerie = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe serie"})
    NMDF: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nMDF"})
    CMDF: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cMDF"})
    CDV: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cDV"})
    Modal: TModalMD = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe modal"})
    DhEmi: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe dhEmi"})
    TpEmis: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpEmis"})
    ProcEmi: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe procEmi"})
    VerProc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe verProc"})
    UFIni: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe UFIni"})
    UFFim: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe UFFim"})
    InfMunCarrega: list[TMDFeInfMDFeIdeInfMunCarrega] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infMunCarrega,omitempty"})
    InfPercurso: list[TMDFeInfMDFeIdeInfPercurso] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infPercurso,omitempty"})
    DhIniViagem: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe dhIniViagem,omitempty"})
    IndCanalVerde: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe indCanalVerde,omitempty"})
    IndCarregaPosterior: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe indCarregaPosterior,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeEmit:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CPF,omitempty"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe IE,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xNome"})
    XFant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xFant,omitempty"})
    EnderEmit: TEndeEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe enderEmit"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeInfModal:
    VersaoModal: str = field(metadata={"xml": "versaoModal,attr"})
    Any: list[RawElement] = field(metadata={"xml": ",any"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeInfDocInfMunDescargaInfCTePeri:
    NONU: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nONU"})
    XNomeAE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xNomeAE,omitempty"})
    XClaRisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xClaRisco,omitempty"})
    GrEmb: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe grEmb,omitempty"})
    QTotProd: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe qTotProd"})
    QVolTipo: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe qVolTipo,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfEntregaParcial:
    QtdTotal: TDec1104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe qtdTotal"})
    QtdParcial: TDec1104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe qtdParcial"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfNFePrestParcial:
    ChNFe: TChCTe = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe chNFe"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeInfDocInfMunDescargaInfCTe:
    ChCTe: TChCTe = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe chCTe"})
    SegCodBarra: TSegCodBarra | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe SegCodBarra,omitempty"})
    IndReentrega: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe indReentrega,omitempty"})
    InfUnidTransp: list[TUnidadeTransp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infUnidTransp,omitempty"})
    Peri: list[TMDFeInfMDFeInfDocInfMunDescargaInfCTePeri] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe peri,omitempty"})
    InfEntregaParcial: TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfEntregaParcial | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infEntregaParcial,omitempty"})
    IndPrestacaoParcial: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe indPrestacaoParcial,omitempty"})
    InfNFePrestParcial: list[TMDFeInfMDFeInfDocInfMunDescargaInfCTeInfNFePrestParcial] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infNFePrestParcial,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeInfDocInfMunDescargaInfNFePeri:
    NONU: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nONU"})
    XNomeAE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xNomeAE,omitempty"})
    XClaRisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xClaRisco,omitempty"})
    GrEmb: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe grEmb,omitempty"})
    QTotProd: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe qTotProd"})
    QVolTipo: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe qVolTipo,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeInfDocInfMunDescargaInfNFe:
    ChNFe: TChNFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe chNFe"})
    SegCodBarra: TSegCodBarra | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe SegCodBarra,omitempty"})
    IndReentrega: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe indReentrega,omitempty"})
    InfUnidTransp: list[TUnidadeTransp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infUnidTransp,omitempty"})
    Peri: list[TMDFeInfMDFeInfDocInfMunDescargaInfNFePeri] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe peri,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTranspPeri:
    NONU: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nONU"})
    XNomeAE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xNomeAE,omitempty"})
    XClaRisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xClaRisco,omitempty"})
    GrEmb: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe grEmb,omitempty"})
    QTotProd: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe qTotProd"})
    QVolTipo: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe qVolTipo,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTransp:
    ChMDFe: TChNFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe chMDFe"})
    IndReentrega: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe indReentrega,omitempty"})
    InfUnidTransp: list[TUnidadeTransp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infUnidTransp,omitempty"})
    Peri: list[TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTranspPeri] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe peri,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeInfDocInfMunDescarga:
    CMunDescarga: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cMunDescarga"})
    XMunDescarga: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xMunDescarga"})
    InfCTe: list[TMDFeInfMDFeInfDocInfMunDescargaInfCTe] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infCTe,omitempty"})
    InfNFe: list[TMDFeInfMDFeInfDocInfMunDescargaInfNFe] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infNFe,omitempty"})
    InfMDFeTransp: list[TMDFeInfMDFeInfDocInfMunDescargaInfMDFeTransp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infMDFeTransp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeInfDoc:
    InfMunDescarga: list[TMDFeInfMDFeInfDocInfMunDescarga] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infMunDescarga,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeSegInfResp:
    RespSeg: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe respSeg"})
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CPF,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeSegInfSeg:
    XSeg: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xSeg"})
    CNPJ: TCNPJOpc = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJ"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeSeg:
    InfResp: TMDFeInfMDFeSegInfResp = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infResp"})
    InfSeg: TMDFeInfMDFeSegInfSeg | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infSeg,omitempty"})
    NApol: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nApol,omitempty"})
    NAver: list[str] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nAver,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeProdPredInfLotacaoInfLocalCarrega:
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CEP,omitempty"})
    Latitude: TLatitude | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe latitude,omitempty"})
    Longitude: TLongitude | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe longitude,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeProdPredInfLotacaoInfLocalDescarrega:
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CEP,omitempty"})
    Latitude: TLatitude | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe latitude,omitempty"})
    Longitude: TLongitude | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe longitude,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeProdPredInfLotacao:
    InfLocalCarrega: TMDFeInfMDFeProdPredInfLotacaoInfLocalCarrega = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infLocalCarrega"})
    InfLocalDescarrega: TMDFeInfMDFeProdPredInfLotacaoInfLocalDescarrega = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infLocalDescarrega"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeProdPred:
    TpCarga: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpCarga"})
    XProd: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xProd"})
    CEAN: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cEAN,omitempty"})
    NCM: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe NCM,omitempty"})
    InfLotacao: TMDFeInfMDFeProdPredInfLotacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infLotacao,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeTot:
    QCTe: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe qCTe,omitempty"})
    QNFe: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe qNFe,omitempty"})
    QMDFe: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe qMDFe,omitempty"})
    VCarga: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe vCarga"})
    CUnid: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cUnid"})
    QCarga: TDec1104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe qCarga"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeLacres:
    NLacre: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nLacre"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeAutXML:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CPF,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeInfAdic:
    InfAdFisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infAdFisco,omitempty"})
    InfCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infCpl,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeInfSolicNFF:
    XSolic: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xSolic"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeInfPAAPAASignature:
    SignatureValue: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe SignatureValue"})
    RSAKeyValue: TRSAKeyValueType = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe RSAKeyValue"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeInfPAA:
    CNPJPAA: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJPAA"})
    PAASignature: TMDFeInfMDFeInfPAAPAASignature = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe PAASignature"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFe:
    Versao: TVerMDe = field(metadata={"xml": "versao,attr"})
    ID: str = field(metadata={"xml": "Id,attr"})
    Ide: TMDFeInfMDFeIde = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe ide"})
    Emit: TMDFeInfMDFeEmit = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe emit"})
    InfModal: TMDFeInfMDFeInfModal = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infModal"})
    InfDoc: TMDFeInfMDFeInfDoc = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infDoc"})
    Seg: list[TMDFeInfMDFeSeg] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe seg,omitempty"})
    ProdPred: TMDFeInfMDFeProdPred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe prodPred,omitempty"})
    Tot: TMDFeInfMDFeTot = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tot"})
    Lacres: list[TMDFeInfMDFeLacres] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe lacres,omitempty"})
    AutXML: list[TMDFeInfMDFeAutXML] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe autXML,omitempty"})
    InfAdic: TMDFeInfMDFeInfAdic | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infAdic,omitempty"})
    InfRespTec: TRespTec | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infRespTec,omitempty"})
    InfSolicNFF: TMDFeInfMDFeInfSolicNFF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infSolicNFF,omitempty"})
    InfPAA: TMDFeInfMDFeInfPAA | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infPAA,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMDFeInfMDFeSupl:
    QRCodMDFe: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe qrCodMDFe"})

@dataclass(kw_only=True, slots=True)
class TMDFe:
    InfMDFe: TMDFeInfMDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infMDFe"})
    InfMDFeSupl: TMDFeInfMDFeSupl | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infMDFeSupl,omitempty"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
TMed = str
TModDoc = str
TModMD = str
TModalMD = str
TMotivo = str
TNF = str

@dataclass(kw_only=True, slots=True)
class TNFeNFInfNFe:
    ChNFe: TChNFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe chNFe"})
    PIN: TPIN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe PIN,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeNFInfNFEmi:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJ"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xNome"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe UF"})

@dataclass(kw_only=True, slots=True)
class TNFeNFInfNFDest:
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CPF,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xNome"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe UF"})

@dataclass(kw_only=True, slots=True)
class TNFeNFInfNF:
    Emi: TNFeNFInfNFEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe emi"})
    Dest: TNFeNFInfNFDest = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe dest"})
    Serie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe serie"})
    NNF: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nNF"})
    DEmi: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe dEmi"})
    VNF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe vNF"})
    PIN: TPIN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe PIN,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeNF:
    InfNFe: TNFeNFInfNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infNFe,omitempty"})
    InfNF: TNFeNFInfNF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infNF,omitempty"})
TNSU = str
TPIN = str
TPlaca = str
TProcEmi = str
TProt = str

@dataclass(kw_only=True, slots=True)
class TProtMDFeInfProt:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe verAplic"})
    ChMDFe: TChMDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe chMDFe"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe dhRecbto"})
    NProt: TProt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nProt,omitempty"})
    DigVal: DigestValueType | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe digVal,omitempty"})
    CStat: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xMotivo"})

@dataclass(kw_only=True, slots=True)
class TProtMDFeInfFisco:
    CMsg: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cMsg"})
    XMsg: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xMsg"})

@dataclass(kw_only=True, slots=True)
class TProtMDFe:
    Versao: TVerMDe = field(metadata={"xml": "versao,attr"})
    InfProt: TProtMDFeInfProt = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infProt"})
    InfFisco: TProtMDFeInfFisco | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infFisco,omitempty"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRSAKeyValueType:
    Modulus: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe Modulus"})
    Exponent: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe Exponent"})
TRec = str

@dataclass(kw_only=True, slots=True)
class TRespTec:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJ"})
    XContato: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xContato"})
    Email: TEmail = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe email"})
    Fone: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe fone"})
    IDCSRT: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe idCSRT,omitempty"})
    HashCSRT: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe hashCSRT,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetEnviMDFeInfRec:
    NRec: TRec = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nRec"})
    DhRecbto: DateTime = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe dhRecbto"})
    TMed: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tMed"})

@dataclass(kw_only=True, slots=True)
class TRetEnviMDFe:
    Versao: TVerMDe = field(metadata={"xml": "versao,attr"})
    TpAmb: RawElement = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpAmb"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cUF"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xMotivo"})
    InfRec: TRetEnviMDFeInfRec | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infRec,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetMDFe:
    Versao: TVerMDe = field(metadata={"xml": "versao,attr"})
    TpAmb: RawElement = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpAmb"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cUF"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xMotivo"})
    ProtMDFe: TProtMDFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe protMDFe,omitempty"})
TSegCodBarra = str
TSerie = str
TServ = str
TStat = str
TString = str
TTime = str
TTransp = str
TUF = str

@dataclass(kw_only=True, slots=True)
class TUnidCargaLacUnidCarga:
    NLacre: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nLacre"})

@dataclass(kw_only=True, slots=True)
class TUnidCarga:
    TpUnidCarga: TtipoUnidCarga = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpUnidCarga"})
    IDUnidCarga: TContainer = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe idUnidCarga"})
    LacUnidCarga: list[TUnidCargaLacUnidCarga] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe lacUnidCarga,omitempty"})
    QtdRat: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe qtdRat,omitempty"})

@dataclass(kw_only=True, slots=True)
class TUnidadeTranspLacUnidTransp:
    NLacre: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nLacre"})

@dataclass(kw_only=True, slots=True)
class TUnidadeTransp:
    TpUnidTransp: TtipoUnidTransp = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpUnidTransp"})
    IDUnidTransp: TContainer = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe idUnidTransp"})
    LacUnidTransp: list[TUnidadeTranspLacUnidTransp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe lacUnidTransp,omitempty"})
    InfUnidCarga: list[TUnidCarga] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infUnidCarga,omitempty"})
    QtdRat: TDec03020303 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe qtdRat,omitempty"})
TVerAplic = str
TVerMDe = str
Tano = str
TtipoUnidCarga = str
TtipoUnidTransp = str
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
DateTime = str
Integer = str
String = str

@dataclass(kw_only=True, slots=True)
class AquavContentInfTermCarreg:
    CTermCarreg: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cTermCarreg"})
    XTermCarreg: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xTermCarreg"})

@dataclass(kw_only=True, slots=True)
class AquavContentInfTermDescarreg:
    CTermDescarreg: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cTermDescarreg"})
    XTermDescarreg: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xTermDescarreg"})

@dataclass(kw_only=True, slots=True)
class AquavContentInfEmbComb:
    CEmbComb: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cEmbComb"})
    XBalsa: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xBalsa"})

@dataclass(kw_only=True, slots=True)
class AquavContentInfUnidCargaVazia:
    IDUnidCargaVazia: TContainer = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe idUnidCargaVazia"})
    TpUnidCargaVazia: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpUnidCargaVazia"})

@dataclass(kw_only=True, slots=True)
class AquavContentInfUnidTranspVazia:
    IDUnidTranspVazia: TContainer = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe idUnidTranspVazia"})
    TpUnidTranspVazia: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpUnidTranspVazia"})

@dataclass(kw_only=True, slots=True)
class AquavContent:
    Irin: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe irin"})
    TpEmb: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpEmb"})
    CEmbar: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cEmbar"})
    XEmbar: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xEmbar"})
    NViag: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nViag"})
    CPrtEmb: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cPrtEmb"})
    CPrtDest: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cPrtDest"})
    PrtTrans: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe prtTrans,omitempty"})
    TpNav: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpNav,omitempty"})
    InfTermCarreg: list[AquavContentInfTermCarreg] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infTermCarreg,omitempty"})
    InfTermDescarreg: list[AquavContentInfTermDescarreg] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infTermDescarreg,omitempty"})
    InfEmbComb: list[AquavContentInfEmbComb] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infEmbComb,omitempty"})
    InfUnidCargaVazia: list[AquavContentInfUnidCargaVazia] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infUnidCargaVazia,omitempty"})
    InfUnidTranspVazia: list[AquavContentInfUnidTranspVazia] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infUnidTranspVazia,omitempty"})
    MMSI: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe MMSI,omitempty"})

@dataclass(kw_only=True, slots=True)
class Aquav:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe aquav"})
    Content: AquavContent = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
