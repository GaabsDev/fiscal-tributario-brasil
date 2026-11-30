from __future__ import annotations
from dataclasses import dataclass, field

@dataclass(kw_only=True, slots=True)
class RawElement:
    __fiscal_raw_xml__ = True
    XmlName: str
    Attrs: list[tuple[str, str]]
    InnerXML: str

@dataclass(kw_only=True, slots=True)
class TALCZFMCBS:
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TALCZFMCBSNFe:
    TpALCZFMCBS: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpALCZFMCBS"})
    NProcSuframa: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nProcSuframa,omitempty"})
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TAjusteCompet:
    CompetApur: TCompetApur = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte competApur"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBS"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBS"})
TAmb = str

@dataclass(kw_only=True, slots=True)
class TCIBSGIBSUF:
    PIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pIBSUF"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gRed,omitempty"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TCIBSGIBSMun:
    PIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pIBSMun"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gRed,omitempty"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TCIBSGCBS:
    PCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pCBS"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gRed,omitempty"})
    GALCZFMCBS: TALCZFMCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gALCZFMCBS,omitempty"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBS"})

@dataclass(kw_only=True, slots=True)
class TCIBS:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vBC"})
    GIBSUF: TCIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSUF"})
    GIBSMun: TCIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBS"})
    GCBS: TCIBSGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte gCBS"})
    GTribRegular: TTribRegular | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gTribRegular,omitempty"})
    GTribCompraGov: TTribCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gTribCompraGov,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGIBSUF:
    PIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pIBSUF"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gRed,omitempty"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGIBSMun:
    PIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pIBSMun"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gRed,omitempty"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGCBS:
    PCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pCBS"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gRed,omitempty"})
    GALCZFMCBS: TALCZFMCBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gALCZFMCBS,omitempty"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBS"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFe:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vBC"})
    GIBSUF: TCIBSNFeGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSUF"})
    GIBSMun: TCIBSNFeGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBS"})
    GCBS: TCIBSNFeGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte gCBS"})
    GTribRegular: TTribRegular | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gTribRegular,omitempty"})
    GTribCompraGov: TTribCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gTribCompraGov,omitempty"})
TCIOT = str
TCListServ = str
TCOrgaoIBGE = str
TCRT = str
TCST = str

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeIdeToma3:
    Toma: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte toma"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeIdeToma4:
    Toma: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte toma"})
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IE,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})
    XFant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xFant,omitempty"})
    Fone: TFone | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte fone,omitempty"})
    EnderToma: TEndereco = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte enderToma"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeIdeGPagAntecipado:
    ChDFePagAnt: list[TChDFe] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chDFePagAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeIdeGMultaJuros:
    ChCTeRef: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chCTeRef"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeIde:
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cUF"})
    CCT: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cCT"})
    CFOP: TCFOP = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CFOP"})
    NatOp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte natOp"})
    Mod: TModCT = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte mod"})
    Serie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte serie"})
    NCT: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nCT"})
    DhEmi: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dhEmi"})
    TpImp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpImp"})
    TpEmis: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpEmis"})
    CDV: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cDV"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpAmb"})
    TpCTe: TFinCTe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpCTe"})
    ProcEmi: TProcEmiCTe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte procEmi"})
    VerProc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte verProc"})
    IndGlobalizado: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte indGlobalizado,omitempty"})
    CMunEnv: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cMunEnv"})
    XMunEnv: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMunEnv"})
    UFEnv: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte UFEnv"})
    Modal: TModTransp = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte modal"})
    TpServ: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpServ"})
    CMunIni: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cMunIni"})
    XMunIni: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMunIni"})
    UFIni: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte UFIni"})
    CMunFim: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cMunFim"})
    XMunFim: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMunFim"})
    UFFim: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte UFFim"})
    Retira: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte retira"})
    XDetRetira: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xDetRetira,omitempty"})
    IndIEToma: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte indIEToma"})
    Toma3: TCTeInfCTeIdeToma3 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte toma3,omitempty"})
    Toma4: TCTeInfCTeIdeToma4 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte toma4,omitempty"})
    DhCont: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte dhCont,omitempty"})
    XJust: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xJust,omitempty"})
    GCompraGov: TCompraGovReduzido | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gCompraGov,omitempty"})
    TpPagAnt: TPagAnt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte tpPagAnt,omitempty"})
    GPagAntecipado: TCTeInfCTeIdeGPagAntecipado | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gPagAntecipado,omitempty"})
    GMultaJuros: TCTeInfCTeIdeGMultaJuros | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gMultaJuros,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeComplFluxoPass:
    XPass: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xPass,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeComplFluxo:
    XOrig: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xOrig,omitempty"})
    Pass: list[TCTeInfCTeComplFluxoPass] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pass,omitempty"})
    XDest: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xDest,omitempty"})
    XRota: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xRota,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeComplEntregaSemData:
    TpPer: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpPer"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeComplEntregaComData:
    TpPer: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpPer"})
    DProg: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dProg"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeComplEntregaNoPeriodo:
    TpPer: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpPer"})
    DIni: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dIni"})
    DFim: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dFim"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeComplEntregaSemHora:
    TpHor: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpHor"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeComplEntregaComHora:
    TpHor: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpHor"})
    HProg: TTime = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte hProg"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeComplEntregaNoInter:
    TpHor: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpHor"})
    HIni: TTime = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte hIni"})
    HFim: TTime = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte hFim"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeComplEntrega:
    SemData: TCTeInfCTeComplEntregaSemData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte semData,omitempty"})
    ComData: TCTeInfCTeComplEntregaComData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte comData,omitempty"})
    NoPeriodo: TCTeInfCTeComplEntregaNoPeriodo | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte noPeriodo,omitempty"})
    SemHora: TCTeInfCTeComplEntregaSemHora | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte semHora,omitempty"})
    ComHora: TCTeInfCTeComplEntregaComHora | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte comHora,omitempty"})
    NoInter: TCTeInfCTeComplEntregaNoInter | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte noInter,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeComplObsCont:
    XCampo: str = field(metadata={"xml": "xCampo,attr"})
    XTexto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xTexto"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeComplObsFisco:
    XCampo: str = field(metadata={"xml": "xCampo,attr"})
    XTexto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xTexto"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeCompl:
    XCaracAd: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xCaracAd,omitempty"})
    XCaracSer: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xCaracSer,omitempty"})
    XEmi: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xEmi,omitempty"})
    Fluxo: TCTeInfCTeComplFluxo | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte fluxo,omitempty"})
    Entrega: TCTeInfCTeComplEntrega | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte Entrega,omitempty"})
    OrigCalc: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte origCalc,omitempty"})
    DestCalc: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte destCalc,omitempty"})
    XObs: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xObs,omitempty"})
    ObsCont: list[TCTeInfCTeComplObsCont] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte ObsCont,omitempty"})
    ObsFisco: list[TCTeInfCTeComplObsFisco] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte ObsFisco,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeEmit:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IE,omitempty"})
    IEST: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IEST,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})
    XFant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xFant,omitempty"})
    EnderEmit: TEndeEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte enderEmit"})
    CRT: TCRT = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CRT"})
    ISUFEmit: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ISUFEmit,omitempty"})
    TpRegimeIBSCBS: TRegimeIBSCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte tpRegimeIBSCBS,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeRem:
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IE,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})
    XFant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xFant,omitempty"})
    Fone: TFone | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte fone,omitempty"})
    EnderReme: TEndereco = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte enderReme"})
    Email: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeExped:
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IE,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})
    Fone: TFone | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte fone,omitempty"})
    EnderExped: TEndereco = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte enderExped"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeReceb:
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IE,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})
    Fone: TFone | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte fone,omitempty"})
    EnderReceb: TEndereco = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte enderReceb"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeDest:
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IE,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})
    Fone: TFone | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte fone,omitempty"})
    ISUF: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ISUF,omitempty"})
    EnderDest: TEndereco = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte enderDest"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeVPrestComp:
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})
    VComp: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vComp"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeVPrest:
    VTPrest: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vTPrest"})
    VTPrestLiq: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vTPrestLiq,omitempty"})
    VRec: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vRec"})
    Comp: list[TCTeInfCTeVPrestComp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte Comp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeImpICMSUFFim:
    VBCUFFim: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vBCUFFim"})
    PFCPUFFim: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pFCPUFFim"})
    PICMSUFFim: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pICMSUFFim"})
    PICMSInter: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pICMSInter"})
    VFCPUFFim: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vFCPUFFim"})
    VICMSUFFim: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSUFFim"})
    VICMSUFIni: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSUFIni"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeImp:
    ICMS: TImp = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte ICMS"})
    VTotTrib: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vTotTrib,omitempty"})
    InfAdFisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infAdFisco,omitempty"})
    ICMSUFFim: TCTeInfCTeImpICMSUFFim | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ICMSUFFim,omitempty"})
    IBSCBS: TTribCTe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IBSCBS,omitempty"})
    VTotDFe: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vTotDFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTePgtoVinc:
    Pgto: list[TPagamentoRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pgto,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormInfCargaInfQ:
    CUnid: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cUnid"})
    TpMed: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpMed"})
    QCarga: TDec1104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte qCarga"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormInfCarga:
    VCarga: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vCarga,omitempty"})
    ProPred: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte proPred"})
    XOutCat: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xOutCat,omitempty"})
    InfQ: list[TCTeInfCTeInfCTeNormInfCargaInfQ] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infQ,omitempty"})
    VCargaAverb: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vCargaAverb,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormInfDocInfNF:
    NRoma: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nRoma,omitempty"})
    NPed: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nPed,omitempty"})
    Mod: TModNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte mod"})
    Serie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte serie"})
    NDoc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nDoc"})
    DEmi: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dEmi"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vBC"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMS"})
    VBCST: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vBCST"})
    VST: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vST"})
    VProd: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vProd"})
    VNF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vNF"})
    NCFOP: TCFOP = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nCFOP"})
    NPeso: TDec1203Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nPeso,omitempty"})
    PIN: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte PIN,omitempty"})
    DPrev: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte dPrev,omitempty"})
    InfUnidCarga: list[TUnidCarga] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty"})
    InfUnidTransp: list[TUnidadeTransp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infUnidTransp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormInfDocInfNFe:
    Chave: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chave"})
    PIN: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte PIN,omitempty"})
    DPrev: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte dPrev,omitempty"})
    InfUnidCarga: list[TUnidCarga] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty"})
    InfUnidTransp: list[TUnidadeTransp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infUnidTransp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormInfDocInfOutros:
    TpDoc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpDoc"})
    DescOutros: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte descOutros,omitempty"})
    NDoc: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nDoc,omitempty"})
    DEmi: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte dEmi,omitempty"})
    VDocFisc: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vDocFisc,omitempty"})
    DPrev: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte dPrev,omitempty"})
    InfUnidCarga: list[TUnidCarga] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty"})
    InfUnidTransp: list[TUnidadeTransp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infUnidTransp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormInfDocInfDCe:
    Chave: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chave"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormInfDoc:
    InfNF: list[TCTeInfCTeInfCTeNormInfDocInfNF] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infNF,omitempty"})
    InfNFe: list[TCTeInfCTeInfCTeNormInfDocInfNFe] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infNFe,omitempty"})
    InfOutros: list[TCTeInfCTeInfCTeNormInfDocInfOutros] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infOutros,omitempty"})
    InfDCe: list[TCTeInfCTeInfCTeNormInfDocInfDCe] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infDCe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntPap:
    TpDoc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpDoc"})
    Serie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte serie"})
    Subser: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte subser,omitempty"})
    NDoc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nDoc"})
    DEmi: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dEmi"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntEle:
    ChCTe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chCTe"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAnt:
    IDDocAntPap: list[TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntPap] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte idDocAntPap,omitempty"})
    IDDocAntEle: list[TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntEle] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte idDocAntEle,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormDocAntEmiDocAnt:
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})
    IE: TIe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IE,omitempty"})
    UF: TUF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte UF,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})
    IDDocAnt: list[TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAnt] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte idDocAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormDocAnt:
    EmiDocAnt: list[TCTeInfCTeInfCTeNormDocAntEmiDocAnt] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte emiDocAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormInfModal:
    VersaoModal: str = field(metadata={"xml": "versaoModal,attr"})
    Any: list[RawElement] = field(metadata={"xml": ",any"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormVeicNovos:
    Chassi: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chassi"})
    CCor: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cCor"})
    XCor: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xCor"})
    CMod: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cMod"})
    VUnit: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vUnit"})
    VFrete: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vFrete"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormCobrFat:
    NFat: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nFat,omitempty"})
    VOrig: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vOrig,omitempty"})
    VDesc: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vDesc,omitempty"})
    VLiq: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vLiq,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormCobrDup:
    NDup: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nDup,omitempty"})
    DVenc: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte dVenc,omitempty"})
    VDup: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vDup,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormCobr:
    Fat: TCTeInfCTeInfCTeNormCobrFat | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte fat,omitempty"})
    Dup: list[TCTeInfCTeInfCTeNormCobrDup] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dup,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormInfCTeSub:
    ChCTe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chCte"})
    IndAlteraToma: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte indAlteraToma,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormInfGlobalizado:
    XObs: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xObs"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormInfServVincInfCTeMultimodal:
    ChCTeMultimodal: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chCTeMultimodal"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNormInfServVinc:
    InfCTeMultimodal: list[TCTeInfCTeInfCTeNormInfServVincInfCTeMultimodal] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infCTeMultimodal,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeNorm:
    InfCarga: TCTeInfCTeInfCTeNormInfCarga = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infCarga"})
    InfDoc: TCTeInfCTeInfCTeNormInfDoc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infDoc,omitempty"})
    DocAnt: TCTeInfCTeInfCTeNormDocAnt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte docAnt,omitempty"})
    InfModal: TCTeInfCTeInfCTeNormInfModal = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infModal"})
    VeicNovos: list[TCTeInfCTeInfCTeNormVeicNovos] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte veicNovos,omitempty"})
    Cobr: TCTeInfCTeInfCTeNormCobr | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte cobr,omitempty"})
    InfCTeSub: TCTeInfCTeInfCTeNormInfCTeSub | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infCteSub,omitempty"})
    InfGlobalizado: TCTeInfCTeInfCTeNormInfGlobalizado | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infGlobalizado,omitempty"})
    InfServVinc: TCTeInfCTeInfCTeNormInfServVinc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infServVinc,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfCTeComp:
    ChCTe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chCTe"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeAutXML:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfSolicNFF:
    XSolic: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xSolic"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfPAAPAASignature:
    SignatureValue: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte SignatureValue"})
    RSAKeyValue: TRSAKeyValueType = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte RSAKeyValue"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeInfPAA:
    CNPJPAA: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJPAA"})
    PAASignature: TCTeInfCTeInfPAAPAASignature = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte PAASignature"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTe:
    Versao: str = field(metadata={"xml": "versao,attr"})
    ID: str = field(metadata={"xml": "Id,attr"})
    Ide: TCTeInfCTeIde = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte ide"})
    Compl: TCTeInfCTeCompl | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte compl,omitempty"})
    Emit: TCTeInfCTeEmit = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte emit"})
    Rem: TCTeInfCTeRem | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte rem,omitempty"})
    Exped: TCTeInfCTeExped | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte exped,omitempty"})
    Receb: TCTeInfCTeReceb | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte receb,omitempty"})
    Dest: TCTeInfCTeDest | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte dest,omitempty"})
    VPrest: TCTeInfCTeVPrest = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vPrest"})
    Imp: TCTeInfCTeImp = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte imp"})
    PgtoVinc: TCTeInfCTePgtoVinc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte pgtoVinc,omitempty"})
    InfCTeNorm: TCTeInfCTeInfCTeNorm | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infCTeNorm,omitempty"})
    InfCTeComp: list[TCTeInfCTeInfCTeComp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infCteComp,omitempty"})
    AutXML: list[TCTeInfCTeAutXML] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte autXML,omitempty"})
    InfRespTec: TRespTec | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infRespTec,omitempty"})
    InfSolicNFF: TCTeInfCTeInfSolicNFF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infSolicNFF,omitempty"})
    InfPAA: TCTeInfCTeInfPAA | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infPAA,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeInfCTeSupl:
    QRCodCTe: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte qrCodCTe"})

@dataclass(kw_only=True, slots=True)
class TCTe:
    InfCTe: TCTeInfCTe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infCte"})
    InfCTeSupl: TCTeInfCTeSupl | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infCTeSupl,omitempty"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeIdeInfPercurso:
    UFPer: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte UFPer"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeIdeGPagAntecipado:
    ChDFePagAnt: list[TChDFe] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chDFePagAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeIdeGMultaJuros:
    ChCTeRef: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chCTeRef"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeIde:
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cUF"})
    CCT: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cCT"})
    CFOP: TCFOP = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CFOP"})
    NatOp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte natOp"})
    Mod: TModCTOS = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte mod"})
    Serie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte serie"})
    NCT: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nCT"})
    DhEmi: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dhEmi"})
    TpImp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpImp"})
    TpEmis: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpEmis"})
    CDV: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cDV"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpAmb"})
    TpCTe: TFinCTe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpCTe"})
    ProcEmi: TProcEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte procEmi"})
    VerProc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte verProc"})
    CMunEnv: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cMunEnv"})
    XMunEnv: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMunEnv"})
    UFEnv: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte UFEnv"})
    Modal: TModTranspOS = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte modal"})
    TpServ: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpServ"})
    IndIEToma: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte indIEToma"})
    CMunIni: TCodMunIBGE | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte cMunIni,omitempty"})
    XMunIni: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xMunIni,omitempty"})
    UFIni: TUF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte UFIni,omitempty"})
    CMunFim: TCodMunIBGE | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte cMunFim,omitempty"})
    XMunFim: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xMunFim,omitempty"})
    UFFim: TUF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte UFFim,omitempty"})
    InfPercurso: list[TCTeOSInfCTeIdeInfPercurso] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infPercurso,omitempty"})
    DhCont: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte dhCont,omitempty"})
    XJust: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xJust,omitempty"})
    GCompraGov: TCompraGovReduzido | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gCompraGov,omitempty"})
    TpPagAnt: TPagAnt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte tpPagAnt,omitempty"})
    GPagAntecipado: TCTeOSInfCTeIdeGPagAntecipado | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gPagAntecipado,omitempty"})
    GMultaJuros: TCTeOSInfCTeIdeGMultaJuros | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gMultaJuros,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeComplObsCont:
    XCampo: str = field(metadata={"xml": "xCampo,attr"})
    XTexto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xTexto"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeComplObsFisco:
    XCampo: str = field(metadata={"xml": "xCampo,attr"})
    XTexto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xTexto"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeCompl:
    XCaracAd: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xCaracAd,omitempty"})
    XCaracSer: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xCaracSer,omitempty"})
    XEmi: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xEmi,omitempty"})
    XObs: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xObs,omitempty"})
    ObsCont: list[TCTeOSInfCTeComplObsCont] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte ObsCont,omitempty"})
    ObsFisco: list[TCTeOSInfCTeComplObsFisco] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte ObsFisco,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeEmit:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ"})
    IE: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte IE"})
    IEST: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IEST,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})
    XFant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xFant,omitempty"})
    EnderEmit: TEndeEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte enderEmit"})
    CRT: TCRT = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CRT"})
    ISUFEmit: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ISUFEmit,omitempty"})
    TpRegimeIBSCBS: TRegimeIBSCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte tpRegimeIBSCBS,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeToma:
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IE,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})
    XFant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xFant,omitempty"})
    Fone: TFone | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte fone,omitempty"})
    EnderToma: TEndereco = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte enderToma"})
    Email: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeVPrestComp:
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})
    VComp: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vComp"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeVPrest:
    VTPrest: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vTPrest"})
    VTPrestLiq: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vTPrestLiq,omitempty"})
    VRec: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vRec"})
    Comp: list[TCTeOSInfCTeVPrestComp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte Comp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeImpICMSUFFim:
    VBCUFFim: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vBCUFFim"})
    PFCPUFFim: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pFCPUFFim"})
    PICMSUFFim: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pICMSUFFim"})
    PICMSInter: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pICMSInter"})
    VFCPUFFim: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vFCPUFFim"})
    VICMSUFFim: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSUFFim"})
    VICMSUFIni: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSUFIni"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeImpInfTribFed:
    VPIS: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vPIS,omitempty"})
    VCOFINS: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vCOFINS,omitempty"})
    VIR: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vIR,omitempty"})
    VINSS: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vINSS,omitempty"})
    VCSLL: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vCSLL,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeImp:
    ICMS: TImpOS = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte ICMS"})
    VTotTrib: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vTotTrib,omitempty"})
    InfAdFisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infAdFisco,omitempty"})
    ICMSUFFim: TCTeOSInfCTeImpICMSUFFim | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ICMSUFFim,omitempty"})
    InfTribFed: TCTeOSInfCTeImpInfTribFed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infTribFed,omitempty"})
    IBSCBS: TTribCTe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IBSCBS,omitempty"})
    VTotDFe: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vTotDFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTePgtoVinc:
    Pgto: list[TPagamentoRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pgto,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeInfCTeNormInfServicoInfQ:
    QCarga: TDec1104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte qCarga"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeInfCTeNormInfServico:
    XDescServ: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xDescServ"})
    InfQ: TCTeOSInfCTeInfCTeNormInfServicoInfQ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infQ,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeInfCTeNormInfDocRef:
    NDoc: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nDoc,omitempty"})
    Serie: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte serie,omitempty"})
    Subserie: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte subserie,omitempty"})
    DEmi: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte dEmi,omitempty"})
    VDoc: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vDoc,omitempty"})
    ChBPe: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte chBPe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeInfCTeNormSeg:
    RespSeg: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte respSeg"})
    XSeg: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xSeg,omitempty"})
    NApol: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nApol,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeInfCTeNormInfModal:
    VersaoModal: str = field(metadata={"xml": "versaoModal,attr"})
    Any: list[RawElement] = field(metadata={"xml": ",any"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeInfCTeNormInfCTeSub:
    ChCTe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chCte"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeInfCTeNormCobrFat:
    NFat: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nFat,omitempty"})
    VOrig: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vOrig,omitempty"})
    VDesc: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vDesc,omitempty"})
    VLiq: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vLiq,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeInfCTeNormCobrDup:
    NDup: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nDup,omitempty"})
    DVenc: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte dVenc,omitempty"})
    VDup: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vDup,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeInfCTeNormCobr:
    Fat: TCTeOSInfCTeInfCTeNormCobrFat | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte fat,omitempty"})
    Dup: list[TCTeOSInfCTeInfCTeNormCobrDup] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dup,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeInfCTeNormInfGTVeComp:
    TpComp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpComp"})
    VComp: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vComp"})
    XComp: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xComp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeInfCTeNormInfGTVe:
    ChCTe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chCTe"})
    Comp: list[TCTeOSInfCTeInfCTeNormInfGTVeComp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte Comp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeInfCTeNorm:
    InfServico: TCTeOSInfCTeInfCTeNormInfServico = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infServico"})
    InfDocRef: list[TCTeOSInfCTeInfCTeNormInfDocRef] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infDocRef,omitempty"})
    Seg: list[TCTeOSInfCTeInfCTeNormSeg] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte seg,omitempty"})
    InfModal: TCTeOSInfCTeInfCTeNormInfModal | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infModal,omitempty"})
    InfCTeSub: TCTeOSInfCTeInfCTeNormInfCTeSub | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infCteSub,omitempty"})
    RefCTeCanc: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte refCTeCanc,omitempty"})
    Cobr: TCTeOSInfCTeInfCTeNormCobr | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte cobr,omitempty"})
    InfGTVe: list[TCTeOSInfCTeInfCTeNormInfGTVe] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infGTVe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeInfCTeComp:
    ChCTe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chCTe"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeAutXML:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTe:
    Versao: str = field(metadata={"xml": "versao,attr"})
    ID: str = field(metadata={"xml": "Id,attr"})
    Ide: TCTeOSInfCTeIde = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte ide"})
    Compl: TCTeOSInfCTeCompl | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte compl,omitempty"})
    Emit: TCTeOSInfCTeEmit = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte emit"})
    Toma: TCTeOSInfCTeToma | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte toma,omitempty"})
    VPrest: TCTeOSInfCTeVPrest = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vPrest"})
    Imp: TCTeOSInfCTeImp = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte imp"})
    PgtoVinc: TCTeOSInfCTePgtoVinc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte pgtoVinc,omitempty"})
    InfCTeNorm: TCTeOSInfCTeInfCTeNorm | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infCTeNorm,omitempty"})
    InfCTeComp: list[TCTeOSInfCTeInfCTeComp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infCteComp,omitempty"})
    AutXML: list[TCTeOSInfCTeAutXML] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte autXML,omitempty"})
    InfRespTec: TRespTec | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infRespTec,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeOSInfCTeSupl:
    QRCodCTe: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte qrCodCTe"})

@dataclass(kw_only=True, slots=True)
class TCTeOS:
    Versao: str = field(metadata={"xml": "versao,attr"})
    InfCTe: TCTeOSInfCTe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infCte"})
    InfCTeSupl: TCTeOSInfCTeSupl | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infCTeSupl,omitempty"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeIdeGPagAntecipado:
    ChDFePagAnt: list[TChDFe] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chDFePagAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeIdeGMultaJuros:
    ChCTeRef: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chCTeRef"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeIde:
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cUF"})
    CCT: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cCT"})
    CFOP: TCFOP = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CFOP"})
    NatOp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte natOp"})
    Mod: TModCT = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte mod"})
    Serie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte serie"})
    NCT: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nCT"})
    DhEmi: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dhEmi"})
    TpImp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpImp"})
    TpEmis: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpEmis"})
    CDV: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cDV"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpAmb"})
    TpCTe: TFinCTeSimp = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpCTe"})
    ProcEmi: TProcEmiCTe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte procEmi"})
    VerProc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte verProc"})
    CMunEnv: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cMunEnv"})
    XMunEnv: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMunEnv"})
    UFEnv: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte UFEnv"})
    Modal: TModTranspSimp = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte modal"})
    TpServ: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpServ"})
    UFIni: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte UFIni"})
    UFFim: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte UFFim"})
    Retira: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte retira"})
    XDetRetira: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xDetRetira,omitempty"})
    DhCont: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte dhCont,omitempty"})
    XJust: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xJust,omitempty"})
    GCompraGov: TCompraGovReduzido | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gCompraGov,omitempty"})
    TpPagAnt: TPagAnt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte tpPagAnt,omitempty"})
    GPagAntecipado: TCTeSimpInfCTeIdeGPagAntecipado | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gPagAntecipado,omitempty"})
    GMultaJuros: TCTeSimpInfCTeIdeGMultaJuros | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gMultaJuros,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeComplFluxoPass:
    XPass: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xPass,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeComplFluxo:
    XOrig: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xOrig,omitempty"})
    Pass: list[TCTeSimpInfCTeComplFluxoPass] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pass,omitempty"})
    XDest: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xDest,omitempty"})
    XRota: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xRota,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeComplObsCont:
    XCampo: str = field(metadata={"xml": "xCampo,attr"})
    XTexto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xTexto"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeComplObsFisco:
    XCampo: str = field(metadata={"xml": "xCampo,attr"})
    XTexto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xTexto"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeCompl:
    XCaracAd: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xCaracAd,omitempty"})
    XCaracSer: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xCaracSer,omitempty"})
    Fluxo: TCTeSimpInfCTeComplFluxo | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte fluxo,omitempty"})
    XObs: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xObs,omitempty"})
    ObsCont: list[TCTeSimpInfCTeComplObsCont] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte ObsCont,omitempty"})
    ObsFisco: list[TCTeSimpInfCTeComplObsFisco] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte ObsFisco,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeEmit:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IE,omitempty"})
    IEST: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IEST,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})
    XFant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xFant,omitempty"})
    EnderEmit: TEndeEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte enderEmit"})
    CRT: TCRT = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CRT"})
    ISUFEmit: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ISUFEmit,omitempty"})
    TpRegimeIBSCBS: TRegimeIBSCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte tpRegimeIBSCBS,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeToma:
    Toma: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte toma"})
    IndIEToma: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte indIEToma"})
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IE,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})
    ISUF: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ISUF,omitempty"})
    Fone: TFone | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte fone,omitempty"})
    EnderToma: TEndereco = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte enderToma"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeInfCargaInfQ:
    CUnid: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cUnid"})
    TpMed: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpMed"})
    QCarga: TDec1104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte qCarga"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeInfCarga:
    VCarga: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCarga"})
    ProPred: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte proPred"})
    XOutCat: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xOutCat,omitempty"})
    InfQ: list[TCTeSimpInfCTeInfCargaInfQ] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infQ,omitempty"})
    VCargaAverb: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vCargaAverb,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeDetComp:
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})
    VComp: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vComp"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeDetInfNFe:
    ChNFe: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chNFe"})
    PIN: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte PIN,omitempty"})
    DPrev: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte dPrev,omitempty"})
    InfUnidCarga: list[TUnidCarga] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty"})
    InfUnidTransp: list[TUnidadeTransp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infUnidTransp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeDetInfDocAntInfNFeTranspParcial:
    ChNFe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chNFe"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeDetInfDocAnt:
    ChCTe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chCTe"})
    TpPrest: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpPrest"})
    InfNFeTranspParcial: list[TCTeSimpInfCTeDetInfDocAntInfNFeTranspParcial] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infNFeTranspParcial,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeDet:
    NItem: str = field(metadata={"xml": "nItem,attr"})
    CMunIni: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cMunIni"})
    XMunIni: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMunIni"})
    CMunFim: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cMunFim"})
    XMunFim: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMunFim"})
    VPrest: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vPrest"})
    VPrestLiq: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vPrestLiq,omitempty"})
    VRec: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vRec"})
    Comp: list[TCTeSimpInfCTeDetComp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte Comp,omitempty"})
    IBSCBS: TTribCTe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IBSCBS,omitempty"})
    InfNFe: list[TCTeSimpInfCTeDetInfNFe] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infNFe,omitempty"})
    InfDocAnt: list[TCTeSimpInfCTeDetInfDocAnt] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infDocAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeInfModal:
    VersaoModal: str = field(metadata={"xml": "versaoModal,attr"})
    Any: list[RawElement] = field(metadata={"xml": ",any"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeCobrFat:
    NFat: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nFat,omitempty"})
    VOrig: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vOrig,omitempty"})
    VDesc: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vDesc,omitempty"})
    VLiq: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vLiq,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeCobrDup:
    NDup: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nDup,omitempty"})
    DVenc: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte dVenc,omitempty"})
    VDup: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vDup,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeCobr:
    Fat: TCTeSimpInfCTeCobrFat | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte fat,omitempty"})
    Dup: list[TCTeSimpInfCTeCobrDup] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dup,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeInfCTeSub:
    ChCTe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chCte"})
    IndAlteraToma: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte indAlteraToma,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeImpICMSUFFim:
    VBCUFFim: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vBCUFFim"})
    PFCPUFFim: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pFCPUFFim"})
    PICMSUFFim: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pICMSUFFim"})
    PICMSInter: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pICMSInter"})
    VFCPUFFim: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vFCPUFFim"})
    VICMSUFFim: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSUFFim"})
    VICMSUFIni: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSUFIni"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeImp:
    ICMS: TImp = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte ICMS"})
    VTotTrib: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vTotTrib,omitempty"})
    InfAdFisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infAdFisco,omitempty"})
    ICMSUFFim: TCTeSimpInfCTeImpICMSUFFim | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ICMSUFFim,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTePgtoVinc:
    Pgto: list[TPagamentoRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pgto,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeTotal:
    VTPrest: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vTPrest"})
    VTPrestLiq: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vTPrestLiq,omitempty"})
    VTRec: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vTRec"})
    IBSCBSTot: TIBSCBSTot | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IBSCBSTot,omitempty"})
    VTotDFe: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vTotDFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeAutXML:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeInfSolicNFF:
    XSolic: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xSolic"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeInfPAAPAASignature:
    SignatureValue: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte SignatureValue"})
    RSAKeyValue: TRSAKeyValueType = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte RSAKeyValue"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeInfPAA:
    CNPJPAA: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJPAA"})
    PAASignature: TCTeSimpInfCTeInfPAAPAASignature = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte PAASignature"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTe:
    Versao: str = field(metadata={"xml": "versao,attr"})
    ID: str = field(metadata={"xml": "Id,attr"})
    Ide: TCTeSimpInfCTeIde = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte ide"})
    Compl: TCTeSimpInfCTeCompl | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte compl,omitempty"})
    Emit: TCTeSimpInfCTeEmit = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte emit"})
    Toma: TCTeSimpInfCTeToma = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte toma"})
    InfCarga: TCTeSimpInfCTeInfCarga = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infCarga"})
    Det: list[TCTeSimpInfCTeDet] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte det,omitempty"})
    InfModal: TCTeSimpInfCTeInfModal = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infModal"})
    Cobr: TCTeSimpInfCTeCobr | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte cobr,omitempty"})
    InfCTeSub: TCTeSimpInfCTeInfCTeSub | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infCteSub,omitempty"})
    Imp: TCTeSimpInfCTeImp = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte imp"})
    PgtoVinc: TCTeSimpInfCTePgtoVinc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte pgtoVinc,omitempty"})
    Total: TCTeSimpInfCTeTotal = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte total"})
    AutXML: list[TCTeSimpInfCTeAutXML] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte autXML,omitempty"})
    InfRespTec: TRespTec | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infRespTec,omitempty"})
    InfSolicNFF: TCTeSimpInfCTeInfSolicNFF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infSolicNFF,omitempty"})
    InfPAA: TCTeSimpInfCTeInfPAA | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infPAA,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCTeSimpInfCTeSupl:
    QRCodCTe: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte qrCodCTe"})

@dataclass(kw_only=True, slots=True)
class TCTeSimp:
    InfCTe: TCTeSimpInfCTe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infCte"})
    InfCTeSupl: TCTeSimpInfCTeSupl | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infCTeSupl,omitempty"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
TCFOP = str
TChDFe = str
TChDFeRTC = str
TCNPJ = str
TCNPJBaseRTC = str
TCNPJOpc = str
TCNPJRTC = str
TCodMunIBGE = str
TCodUFIBGE = str
TCompetApur = str

@dataclass(kw_only=True, slots=True)
class TCompraGov:
    TpEnteGov: TEnteGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpEnteGov"})
    PRedutor: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pRedutor"})
    TpOperGov: TOperCompraGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpOperGov"})
    RefDFeAnt: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte refDFeAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCompraGovReduzido:
    TpEnteGov: TEnteGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpEnteGov"})
    PRedutor: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pRedutor"})
    TpOperGov: TOperCompraGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpOperGov"})
    RefDFeAnt: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte refDFeAnt,omitempty"})
TContainer = str
TCPF = str
TCPFVar = str

@dataclass(kw_only=True, slots=True)
class TCredPres:
    PCredPres: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pCredPres"})
    VCredPres: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vCredPres,omitempty"})
    VCredPresCondSus: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vCredPresCondSus,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCredPresIBSZFM:
    CompetApur: TCompetApur = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte competApur"})
    TpCredPresIBSZFM: TTpCredPresIBSZFM = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpCredPresIBSZFM"})
    VCredPresIBSZFM: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCredPresIBSZFM"})

@dataclass(kw_only=True, slots=True)
class TCredPresOper:
    VBCCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vBCCredPres"})
    CCredPres: TcCredPres = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cCredPres"})
    GIBSCredPres: TCredPres | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSCredPres,omitempty"})
    GCBSCredPres: TCredPres | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gCBSCredPres,omitempty"})
TData = str
TDateTimeUTC = str
TDec1104RTC = str
TDec1302RTC = str
TDec0302 = str
TDec0302Opc = str
TDec03020303 = str
TDec030204RTC = str
TDec0303 = str
TDec0803 = str
TDec0803Opc = str
TDec0804 = str
TDec0804Opc = str
TDec0906Opc = str
TDec1104 = str
TDec1104OpRTC = str
TDec1104Opc = str
TDec1203 = str
TDec1203Opc = str
TDec1204 = str
TDec1204Opc = str
TDec1302 = str
TDec1302Opc = str

@dataclass(kw_only=True, slots=True)
class TDevTrib:
    PDevTrib: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte pDevTrib,omitempty"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vDevTrib"})

@dataclass(kw_only=True, slots=True)
class TDif:
    PDif: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pDif"})
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vDif"})
TDocAssoc = str
TEmail = str

@dataclass(kw_only=True, slots=True)
class TEndOrg:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMun"})
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CEP,omitempty"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte UF"})
    CPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte cPais,omitempty"})
    XPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xPais,omitempty"})
    Fone: TFone | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte fone,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEndReEnt:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMun"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte UF"})

@dataclass(kw_only=True, slots=True)
class TEndeEmi:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMun"})
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CEP,omitempty"})
    UF: TUFSemEX = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte UF"})
    Fone: TFone | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte fone,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEndereco:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMun"})
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CEP,omitempty"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte UF"})
    CPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte cPais,omitempty"})
    XPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xPais,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEndernac:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMun"})
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CEP,omitempty"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte UF"})
TEnteGov = str

@dataclass(kw_only=True, slots=True)
class TEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBSEstCred"})
TFinCTe = str
TFinCTeSimp = str
TFinGTVe = str
TFone = str

@dataclass(kw_only=True, slots=True)
class TGTVeInfCTeIdeToma:
    Toma: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte toma"})

@dataclass(kw_only=True, slots=True)
class TGTVeInfCTeIdeTomaTerceiro:
    Toma: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte toma"})
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IE,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})
    XFant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xFant,omitempty"})
    Fone: TFone | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte fone,omitempty"})
    EnderToma: TEndereco = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte enderToma"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TGTVeInfCTeIde:
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cUF"})
    CCT: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cCT"})
    CFOP: TCFOP = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CFOP"})
    NatOp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte natOp"})
    Mod: TModGTVe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte mod"})
    Serie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte serie"})
    NCT: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nCT"})
    DhEmi: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dhEmi"})
    TpImp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpImp"})
    TpEmis: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpEmis"})
    CDV: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cDV"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpAmb"})
    TpCTe: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpCTe"})
    VerProc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte verProc"})
    CMunEnv: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cMunEnv"})
    XMunEnv: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMunEnv"})
    UFEnv: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte UFEnv"})
    Modal: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte modal"})
    TpServ: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpServ"})
    IndIEToma: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte indIEToma"})
    DhSaidaOrig: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dhSaidaOrig"})
    DhChegadaDest: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dhChegadaDest"})
    Toma: TGTVeInfCTeIdeToma | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte toma,omitempty"})
    TomaTerceiro: TGTVeInfCTeIdeTomaTerceiro | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte tomaTerceiro,omitempty"})
    DhCont: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte dhCont,omitempty"})
    XJust: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xJust,omitempty"})

@dataclass(kw_only=True, slots=True)
class TGTVeInfCTeComplObsCont:
    XCampo: str = field(metadata={"xml": "xCampo,attr"})
    XTexto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xTexto"})

@dataclass(kw_only=True, slots=True)
class TGTVeInfCTeComplObsFisco:
    XCampo: str = field(metadata={"xml": "xCampo,attr"})
    XTexto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xTexto"})

@dataclass(kw_only=True, slots=True)
class TGTVeInfCTeCompl:
    XCaracAd: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xCaracAd,omitempty"})
    XCaracSer: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xCaracSer,omitempty"})
    XEmi: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xEmi,omitempty"})
    XObs: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xObs,omitempty"})
    ObsCont: list[TGTVeInfCTeComplObsCont] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte ObsCont,omitempty"})
    ObsFisco: list[TGTVeInfCTeComplObsFisco] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte ObsFisco,omitempty"})

@dataclass(kw_only=True, slots=True)
class TGTVeInfCTeEmit:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ"})
    IE: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte IE"})
    IEST: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IEST,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})
    XFant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xFant,omitempty"})
    EnderEmit: TEndeEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte enderEmit"})
    ISUFEmit: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ISUFEmit,omitempty"})

@dataclass(kw_only=True, slots=True)
class TGTVeInfCTeRem:
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IE,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})
    XFant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xFant,omitempty"})
    Fone: TFone | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte fone,omitempty"})
    EnderReme: TEndereco = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte enderReme"})
    Email: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TGTVeInfCTeDest:
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte IE,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNome"})
    Fone: TFone | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte fone,omitempty"})
    ISUF: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ISUF,omitempty"})
    EnderDest: TEndereco = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte enderDest"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TGTVeInfCTeDetGTVInfEspecie:
    TpEspecie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpEspecie"})
    VEspecie: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vEspecie"})
    TpNumerario: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpNumerario"})
    XMoedaEstr: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xMoedaEstr,omitempty"})

@dataclass(kw_only=True, slots=True)
class TGTVeInfCTeDetGTVInfVeiculo:
    Placa: TPlaca = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte placa"})
    UF: TUF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte UF,omitempty"})
    RNTRC: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte RNTRC,omitempty"})

@dataclass(kw_only=True, slots=True)
class TGTVeInfCTeDetGTV:
    InfEspecie: list[TGTVeInfCTeDetGTVInfEspecie] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infEspecie,omitempty"})
    QCarga: TDec1104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte qCarga"})
    InfVeiculo: list[TGTVeInfCTeDetGTVInfVeiculo] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infVeiculo,omitempty"})

@dataclass(kw_only=True, slots=True)
class TGTVeInfCTeAutXML:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte CPF,omitempty"})

@dataclass(kw_only=True, slots=True)
class TGTVeInfCTe:
    Versao: str = field(metadata={"xml": "versao,attr"})
    ID: str = field(metadata={"xml": "Id,attr"})
    Ide: TGTVeInfCTeIde = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte ide"})
    Compl: TGTVeInfCTeCompl | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte compl,omitempty"})
    Emit: TGTVeInfCTeEmit = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte emit"})
    Rem: TGTVeInfCTeRem = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte rem"})
    Dest: TGTVeInfCTeDest = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dest"})
    Origem: TEndeEmi | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte origem,omitempty"})
    Destino: TEndeEmi | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte destino,omitempty"})
    DetGTV: TGTVeInfCTeDetGTV = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte detGTV"})
    AutXML: list[TGTVeInfCTeAutXML] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte autXML,omitempty"})
    InfRespTec: TRespTec | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infRespTec,omitempty"})

@dataclass(kw_only=True, slots=True)
class TGTVeInfCTeSupl:
    QRCodCTe: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte qrCodCTe"})

@dataclass(kw_only=True, slots=True)
class TGTVe:
    Versao: str = field(metadata={"xml": "versao,attr"})
    InfCTe: TGTVeInfCTe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infCte"})
    InfCTeSupl: TGTVeInfCTeSupl | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infCTeSupl,omitempty"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBSGIBSUF:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vDevTrib"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBSGIBSMun:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vDevTrib"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBS:
    GIBSUF: TIBSCBSMonoTotGIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSUF"})
    GIBSMun: TIBSCBSMonoTotGIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBS"})
    VCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCredPres"})
    VCredPresCondSus: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCredPresCondSus"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGCBS:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vDevTrib"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBS"})
    VCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCredPres"})
    VCredPresCondSus: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCredPresCondSus"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGMono:
    VIBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSMono"})
    VCBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBSMono"})
    VIBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSMonoReten"})
    VCBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBSMonoReten"})
    VIBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSMonoRet"})
    VCBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBSMonoRet"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTot:
    VBCIBSCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vBCIBSCBS"})
    GIBS: TIBSCBSMonoTotGIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBS,omitempty"})
    GCBS: TIBSCBSMonoTotGCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gCBS,omitempty"})
    GMono: TIBSCBSMonoTotGMono | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gMono,omitempty"})
    GEstornoCred: TIBSCBSMonoTotGEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBSGIBSUF:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vDevTrib"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBSGIBSMun:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vDevTrib"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBS:
    GIBSUF: TIBSCBSTotGIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSUF"})
    GIBSMun: TIBSCBSTotGIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBS"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGCBS:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vDevTrib"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBS"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGTribSN:
    VIBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSSN"})
    VCBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBSSN"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTot:
    VBCIBSCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vBCIBSCBS"})
    GIBS: TIBSCBSTotGIBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBS"})
    GCBS: TIBSCBSTotGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte gCBS"})
    GTribSN: TIBSCBSTotGTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gTribSN,omitempty"})
    GEstornoCred: TIBSCBSTotGEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty"})
TIPv4 = str

@dataclass(kw_only=True, slots=True)
class TIS:
    CSTIS: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CSTIS"})
    CClassTribIS: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cClassTribIS"})
    VBCIS: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vBCIS,omitempty"})
    PIS: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte pIS,omitempty"})
    AdRemIS: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte adRemIS,omitempty"})
    UTrib: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte uTrib,omitempty"})
    QTrib: TDec1104OpRTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte qTrib,omitempty"})
    VIS: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vIS,omitempty"})

@dataclass(kw_only=True, slots=True)
class TISTot:
    VIS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIS"})
TIDLote = str
TIe = str
TIeDest = str

@dataclass(kw_only=True, slots=True)
class TImpICMS00:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vBC"})
    PICMS: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pICMS"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMS"})

@dataclass(kw_only=True, slots=True)
class TImpICMS20:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    PRedBC: TDec0302Opc = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pRedBC"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vBC"})
    PICMS: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pICMS"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMS"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS45:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS60:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    VBCSTRet: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vBCSTRet"})
    VICMSSTRet: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSSTRet"})
    PICMSSTRet: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pICMSSTRet"})
    VCred: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vCred,omitempty"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS90:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    PRedBC: TDec0302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte pRedBC,omitempty"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vBC"})
    PICMS: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pICMS"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMS"})
    VCred: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vCred,omitempty"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMSOutraUF:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    PRedBCOutraUF: TDec0302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte pRedBCOutraUF,omitempty"})
    VBCOutraUF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vBCOutraUF"})
    PICMSOutraUF: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pICMSOutraUF"})
    VICMSOutraUF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSOutraUF"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMSSN:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    IndSN: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte indSN"})

@dataclass(kw_only=True, slots=True)
class TImpGICMSPrevistoPagtoAntecip:
    VICMSPrevisto: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSPrevisto"})

@dataclass(kw_only=True, slots=True)
class TImp:
    ICMS00: TImpICMS00 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ICMS00,omitempty"})
    ICMS20: TImpICMS20 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ICMS20,omitempty"})
    ICMS45: TImpICMS45 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ICMS45,omitempty"})
    ICMS60: TImpICMS60 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ICMS60,omitempty"})
    ICMS90: TImpICMS90 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ICMS90,omitempty"})
    ICMSOutraUF: TImpICMSOutraUF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ICMSOutraUF,omitempty"})
    ICMSSN: TImpICMSSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ICMSSN,omitempty"})
    GICMSPrevistoPagtoAntecip: TImpGICMSPrevistoPagtoAntecip | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gICMSPrevistoPagtoAntecip,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpOSICMS00:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vBC"})
    PICMS: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pICMS"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMS"})

@dataclass(kw_only=True, slots=True)
class TImpOSICMS20:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    PRedBC: TDec0302Opc = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pRedBC"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vBC"})
    PICMS: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pICMS"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMS"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpOSICMS45:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpOSICMS90:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    PRedBC: TDec0302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte pRedBC,omitempty"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vBC"})
    PICMS: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pICMS"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMS"})
    VCred: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vCred,omitempty"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpOSICMSOutraUF:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    PRedBCOutraUF: TDec0302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte pRedBCOutraUF,omitempty"})
    VBCOutraUF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vBCOutraUF"})
    PICMSOutraUF: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pICMSOutraUF"})
    VICMSOutraUF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSOutraUF"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpOSICMSSN:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    IndSN: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte indSN"})

@dataclass(kw_only=True, slots=True)
class TImpOSGICMSPrevistoPagtoAntecip:
    VICMSPrevisto: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vICMSPrevisto"})

@dataclass(kw_only=True, slots=True)
class TImpOS:
    ICMS00: TImpOSICMS00 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ICMS00,omitempty"})
    ICMS20: TImpOSICMS20 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ICMS20,omitempty"})
    ICMS45: TImpOSICMS45 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ICMS45,omitempty"})
    ICMS90: TImpOSICMS90 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ICMS90,omitempty"})
    ICMSOutraUF: TImpOSICMSOutraUF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ICMSOutraUF,omitempty"})
    ICMSSN: TImpOSICMSSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte ICMSSN,omitempty"})
    GICMSPrevistoPagtoAntecip: TImpOSGICMSPrevistoPagtoAntecip | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gICMSPrevistoPagtoAntecip,omitempty"})
TIndDoacao = str
TJust = str
TLatitude = str

@dataclass(kw_only=True, slots=True)
class TLocal:
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMun"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte UF"})
TLongitude = str
TMed = str
TModCT = str
TModCTOS = str
TModCTCargaOS = str
TModDoc = str
TModGTVe = str
TModNF = str
TModTransp = str
TModTranspGTVe = str
TModTranspOS = str
TModTranspSimp = str

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoPadrao:
    QBCMono: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte qBCMono"})
    AdRemIBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte adRemIBS"})
    AdRemCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte adRemCBS"})
    VIBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSMono"})
    VCBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBSMono"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoReten:
    QBCMonoReten: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte qBCMonoReten"})
    AdRemIBSReten: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte adRemIBSReten"})
    VIBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSMonoReten"})
    AdRemCBSReten: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte adRemCBSReten"})
    VCBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBSMonoReten"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoRet:
    QBCMonoRet: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte qBCMonoRet"})
    AdRemIBSRet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte adRemIBSRet"})
    VIBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSMonoRet"})
    AdRemCBSRet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte adRemCBSRet"})
    VCBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBSMonoRet"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoDif:
    PDifIBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pDifIBS"})
    VIBSMonoDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSMonoDif"})
    PDifCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pDifCBS"})
    VCBSMonoDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBSMonoDif"})

@dataclass(kw_only=True, slots=True)
class TMonofasia:
    GMonoPadrao: TMonofasiaGMonoPadrao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gMonoPadrao,omitempty"})
    GMonoReten: TMonofasiaGMonoReten | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gMonoReten,omitempty"})
    GMonoRet: TMonofasiaGMonoRet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gMonoRet,omitempty"})
    GMonoDif: TMonofasiaGMonoDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gMonoDif,omitempty"})
    VTotIBSMonoItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vTotIBSMonoItem"})
    VTotCBSMonoItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vTotCBSMonoItem"})
TMotivo = str
TNF = str
TOperCompraGov = str
TPagAnt = str

@dataclass(kw_only=True, slots=True)
class TPagRef:
    RefDFe: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte refDFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TPagamentoRTC:
    NPag: str = field(metadata={"xml": "nPag,attr"})
    IDTransacao: str = field(metadata={"xml": "idTransacao,attr"})
    TpMeioPgto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpMeioPgto"})
    CNPJReceb: TCNPJRTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJReceb"})
    CNPJBasePSP: TCNPJBaseRTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJBasePSP"})
TPlaca = str
TProcEmi = str
TProcEmiCTe = str
TProt = str

@dataclass(kw_only=True, slots=True)
class TProtCTeInfProt:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte verAplic"})
    ChCTe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chCTe"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dhRecbto"})
    NProt: TProt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nProt,omitempty"})
    DigVal: DigestValueType | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte digVal,omitempty"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMotivo"})

@dataclass(kw_only=True, slots=True)
class TProtCTeInfFisco:
    CMsg: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cMsg"})
    XMsg: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMsg"})

@dataclass(kw_only=True, slots=True)
class TProtCTe:
    Versao: str = field(metadata={"xml": "versao,attr"})
    InfProt: TProtCTeInfProt = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infProt"})
    InfFisco: TProtCTeInfFisco | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infFisco,omitempty"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})

@dataclass(kw_only=True, slots=True)
class TProtCTeOSInfProt:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte verAplic"})
    ChCTe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chCTe"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dhRecbto"})
    NProt: TProt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nProt,omitempty"})
    DigVal: DigestValueType | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte digVal,omitempty"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMotivo"})

@dataclass(kw_only=True, slots=True)
class TProtCTeOSInfFisco:
    CMsg: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cMsg"})
    XMsg: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMsg"})

@dataclass(kw_only=True, slots=True)
class TProtCTeOS:
    Versao: str = field(metadata={"xml": "versao,attr"})
    InfProt: TProtCTeOSInfProt = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infProt"})
    InfFisco: TProtCTeOSInfFisco | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infFisco,omitempty"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})

@dataclass(kw_only=True, slots=True)
class TProtGTVeInfProt:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte verAplic"})
    ChCTe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chCTe"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dhRecbto"})
    NProt: TProt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nProt,omitempty"})
    DigVal: DigestValueType | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte digVal,omitempty"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMotivo"})

@dataclass(kw_only=True, slots=True)
class TProtGTVeInfFisco:
    CMsg: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cMsg"})
    XMsg: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMsg"})

@dataclass(kw_only=True, slots=True)
class TProtGTVe:
    Versao: str = field(metadata={"xml": "versao,attr"})
    InfProt: TProtGTVeInfProt = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infProt"})
    InfFisco: TProtGTVeInfFisco | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infFisco,omitempty"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})
TRBSN = str
TRNTRC = str

@dataclass(kw_only=True, slots=True)
class TRSAKeyValueType:
    Modulus: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte Modulus"})
    Exponent: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte Exponent"})
TRec = str

@dataclass(kw_only=True, slots=True)
class TRed:
    PRedAliq: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pRedAliq"})
    PAliqEfet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pAliqEfet"})
TRegimeIBSCBS = str

@dataclass(kw_only=True, slots=True)
class TRespTec:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CNPJ"})
    XContato: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xContato"})
    Email: TEmail = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte email"})
    Fone: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte fone"})
    IDCSRT: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte idCSRT,omitempty"})
    HashCSRT: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte hashCSRT,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetCTe:
    Versao: TVerCTe = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpAmb"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cUF"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMotivo"})
    ProtCTe: TProtCTe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte protCTe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetCTeOS:
    Versao: TVerCTe = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpAmb"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cUF"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMotivo"})
    ProtCTe: TProtCTeOS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte protCTe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetCTeSimp:
    Versao: TVerCTe = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpAmb"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cUF"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMotivo"})
    ProtCTe: TProtCTe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte protCTe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetGTVe:
    Versao: TVerCTe = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpAmb"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cUF"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMotivo"})
    ProtCTe: TProtGTVe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte protCTe,omitempty"})
TSerie = str
TServ = str
TStat = str
TString = str
TStringRTC = str
TTime = str

@dataclass(kw_only=True, slots=True)
class TTotalSN:
    VRBSNTot: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vRBSNTot"})
    VIBSSNTot: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSSNTot,omitempty"})
    VIBSSNtotPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSSNtotPendSusp,omitempty"})
    VCBSSNTot: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBSSNTot,omitempty"})
    VCBSSNtotPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBSSNtotPendSusp,omitempty"})
TTpCredPresIBSZFM = str

@dataclass(kw_only=True, slots=True)
class TTransfCred:
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBS"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBS"})

@dataclass(kw_only=True, slots=True)
class TTribBPe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty"})
    GTribSN: TTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gTribSN,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribCTe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty"})
    GTribSN: TTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gTribSN,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribCompraGov:
    PAliqIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pAliqIBSUF"})
    VTribIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vTribIBSUF"})
    PAliqIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pAliqIBSMun"})
    VTribIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vTribIBSMun"})
    PAliqCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pAliqCBS"})
    VTribCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vTribCBS"})

@dataclass(kw_only=True, slots=True)
class TTribItemSN:
    NItem: str = field(metadata={"xml": "nItem,attr"})
    VRBSNItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vRBSNItem"})
    TpRBSN: TRBSN = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpRBSN"})
    PIBSSN: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte pIBSSN,omitempty"})
    VIBSSN: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSSN,omitempty"})
    PCBSSN: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte pCBSSN,omitempty"})
    VCBSSN: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBSSN,omitempty"})
    VIBSPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSPendSusp,omitempty"})
    VCBSPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBSPendSusp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNF3e:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFAg:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty"})
    GTribSN: TTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gTribSN,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFCe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte indDoacao,omitempty"})
    GIBSCBS: TCIBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty"})
    GIBSCBSMono: TMonofasia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSCBSMono,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFCom:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty"})
    GTribSN: TTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gTribSN,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFGas:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte indDoacao,omitempty"})
    GIBSCBS: TCIBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty"})
    GIBSCBSMono: TMonofasia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSCBSMono,omitempty"})
    GTransfCred: TTransfCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gTransfCred,omitempty"})
    GAjusteCompet: TAjusteCompet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gAjusteCompet,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty"})
    GCredPresOper: TCredPresOper | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gCredPresOper,omitempty"})
    GCredPresIBSZFM: TCredPresIBSZFM | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gCredPresIBSZFM,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribRegular:
    CSTReg: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CSTReg"})
    CClassTribReg: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cClassTribReg"})
    PAliqEfetRegIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pAliqEfetRegIBSUF"})
    VTribRegIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vTribRegIBSUF"})
    PAliqEfetRegIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pAliqEfetRegIBSMun"})
    VTribRegIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vTribRegIBSMun"})
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TTribSNGIBSSN:
    PIBSSN: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pIBSSN"})
    VIBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vIBSSN"})

@dataclass(kw_only=True, slots=True)
class TTribSNGCBSSN:
    PCBSSN: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte pCBSSN"})
    VCBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vCBSSN"})

@dataclass(kw_only=True, slots=True)
class TTribSN:
    GIBSSN: TTribSNGIBSSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gIBSSN,omitempty"})
    GCBSSN: TTribSNGCBSSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte gCBSSN,omitempty"})
TUFSemEX = str
TUF = str

@dataclass(kw_only=True, slots=True)
class TUnidCargaLacUnidCarga:
    NLacre: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nLacre"})

@dataclass(kw_only=True, slots=True)
class TUnidCarga:
    TpUnidCarga: TtipoUnidCarga = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpUnidCarga"})
    IDUnidCarga: TContainer = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte idUnidCarga"})
    LacUnidCarga: list[TUnidCargaLacUnidCarga] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte lacUnidCarga,omitempty"})
    QtdRat: TDec03020303 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte qtdRat,omitempty"})

@dataclass(kw_only=True, slots=True)
class TUnidadeTranspLacUnidTransp:
    NLacre: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nLacre"})

@dataclass(kw_only=True, slots=True)
class TUnidadeTransp:
    TpUnidTransp: TtipoUnidTransp = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpUnidTransp"})
    IDUnidTransp: TContainer = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte idUnidTransp"})
    LacUnidTransp: list[TUnidadeTranspLacUnidTransp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte lacUnidTransp,omitempty"})
    InfUnidCarga: list[TUnidCarga] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty"})
    QtdRat: TDec03020303 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte qtdRat,omitempty"})
TVerAplic = str
TVerCTe = str
Tano = str
TcClassTrib = str
TcCredPres = str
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
GYearMonth = str
String = str

@dataclass(kw_only=True, slots=True)
class AquavContentBalsa:
    XBalsa: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xBalsa"})

@dataclass(kw_only=True, slots=True)
class AquavContentDetContLacre:
    NLacre: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nLacre"})

@dataclass(kw_only=True, slots=True)
class AquavContentDetContInfDocInfNF:
    Serie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte serie"})
    NDoc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nDoc"})
    UnidRat: TDec03020303 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte unidRat,omitempty"})

@dataclass(kw_only=True, slots=True)
class AquavContentDetContInfDocInfNFe:
    Chave: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte chave"})
    UnidRat: TDec03020303 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte unidRat,omitempty"})

@dataclass(kw_only=True, slots=True)
class AquavContentDetContInfDoc:
    InfNF: list[AquavContentDetContInfDocInfNF] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infNF,omitempty"})
    InfNFe: list[AquavContentDetContInfDocInfNFe] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infNFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class AquavContentDetCont:
    NCont: TContainer = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nCont"})
    Lacre: list[AquavContentDetContLacre] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte lacre,omitempty"})
    InfDoc: AquavContentDetContInfDoc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte infDoc,omitempty"})

@dataclass(kw_only=True, slots=True)
class AquavContent:
    VPrest: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vPrest"})
    VAFRMM: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vAFRMM"})
    XNavio: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xNavio"})
    Balsa: list[AquavContentBalsa] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte balsa,omitempty"})
    NViag: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nViag,omitempty"})
    Direc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte direc"})
    Irin: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte irin"})
    DetCont: list[AquavContentDetCont] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte detCont,omitempty"})
    TpNav: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte tpNav,omitempty"})

@dataclass(kw_only=True, slots=True)
class Aquav:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte aquav"})
    Content: AquavContent = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
