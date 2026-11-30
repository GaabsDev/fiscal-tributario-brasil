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
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TALCZFMCBSNFe:
    TpALCZFMCBS: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpALCZFMCBS"})
    NProcSuframa: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas nProcSuframa,omitempty"})
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vTribRegCBS"})
TAcessante = str

@dataclass(kw_only=True, slots=True)
class TAjusteCompet:
    CompetApur: TCompetApur = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas competApur"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBS"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBS"})
TAmb = str
TBand = str

@dataclass(kw_only=True, slots=True)
class TCIBSGIBSUF:
    PIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pIBSUF"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gRed,omitempty"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TCIBSGIBSMun:
    PIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pIBSMun"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gRed,omitempty"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TCIBSGCBS:
    PCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pCBS"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gRed,omitempty"})
    GALCZFMCBS: TALCZFMCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gALCZFMCBS,omitempty"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBS"})

@dataclass(kw_only=True, slots=True)
class TCIBS:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBC"})
    GIBSUF: TCIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSUF"})
    GIBSMun: TCIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBS"})
    GCBS: TCIBSGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gCBS"})
    GTribRegular: TTribRegular | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gTribRegular,omitempty"})
    GTribCompraGov: TTribCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gTribCompraGov,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGIBSUF:
    PIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pIBSUF"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gRed,omitempty"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGIBSMun:
    PIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pIBSMun"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gRed,omitempty"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGCBS:
    PCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pCBS"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gRed,omitempty"})
    GALCZFMCBS: TALCZFMCBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gALCZFMCBS,omitempty"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBS"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFe:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBC"})
    GIBSUF: TCIBSNFeGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSUF"})
    GIBSMun: TCIBSNFeGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBS"})
    GCBS: TCIBSNFeGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gCBS"})
    GTribRegular: TTribRegular | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gTribRegular,omitempty"})
    GTribCompraGov: TTribCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gTribCompraGov,omitempty"})
TCOrgaoIBGE = str
TCST = str
TCateg = str
TCFOP = str
TChDFe = str
TChDFeRTC = str
TClasse = str
TCNPJ = str
TCNPJBaseRTC = str
TCNPJOpc = str
TCNPJRTC = str
TCodMunIBGE = str
TCodUFIBGE = str
TCodUFIBGEEX = str
TCompFat = str
TCompet = str
TCompetApur = str

@dataclass(kw_only=True, slots=True)
class TCompraGov:
    TpEnteGov: TEnteGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpEnteGov"})
    PRedutor: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pRedutor"})
    TpOperGov: TOperCompraGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpOperGov"})
    RefDFeAnt: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas refDFeAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCompraGovReduzido:
    TpEnteGov: TEnteGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpEnteGov"})
    PRedutor: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pRedutor"})
    TpOperGov: TOperCompraGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpOperGov"})
    RefDFeAnt: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas refDFeAnt,omitempty"})
TCPF = str
TCPFVar = str

@dataclass(kw_only=True, slots=True)
class TCredPres:
    PCredPres: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pCredPres"})
    VCredPres: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCredPres,omitempty"})
    VCredPresCondSus: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCredPresCondSus,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCredPresIBSZFM:
    CompetApur: TCompetApur = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas competApur"})
    TpCredPresIBSZFM: TTpCredPresIBSZFM = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpCredPresIBSZFM"})
    VCredPresIBSZFM: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCredPresIBSZFM"})

@dataclass(kw_only=True, slots=True)
class TCredPresOper:
    VBCCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBCCredPres"})
    CCredPres: TcCredPres = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cCredPres"})
    GIBSCredPres: TCredPres | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSCredPres,omitempty"})
    GCBSCredPres: TCredPres | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gCBSCredPres,omitempty"})
TData = str
TDateTimeUTC = str
TDec1104RTC = str
TDec1302RTC = str
TDec0302 = str
TDec0302Opc = str
TDec03020303 = str
TDec030204RTC = str
TDec0302a04 = str
TDec0302a04Max100 = str
TDec0302a04Opc = str
TDec0303 = str
TDec0303Opc = str
TDec04020408 = str
TDec0503 = str
TDec0803 = str
TDec0803Opc = str
TDec0804 = str
TDec0804Opc = str
TDec0906 = str
TDec0906Opc = str
TDec0908 = str
TDec0908Opc = str
TDec11001104 = str
TDec1104 = str
TDec1104OpRTC = str
TDec1104Opc = str
TDec1203 = str
TDec1203Opc = str
TDec1204 = str
TDec1204Opc = str
TDec1302 = str
TDec1302Opc = str
TDec13021304 = str
TDec13021306 = str
TDec13021308 = str
TDec13021310 = str

@dataclass(kw_only=True, slots=True)
class TDevTrib:
    PDevTrib: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pDevTrib,omitempty"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vDevTrib"})

@dataclass(kw_only=True, slots=True)
class TDif:
    PDif: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pDif"})
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vDif"})
TDoc = str
TEmail = str

@dataclass(kw_only=True, slots=True)
class TEmpresaSoft:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CPF,omitempty"})
    XContato: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xContato"})
    Email: TEmail = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas email"})
    Fone: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas fone"})

@dataclass(kw_only=True, slots=True)
class TEndeEmi:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xMun"})
    CEP: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CEP"})
    UF: TUFSemEX = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas UF"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas fone,omitempty"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEndereco:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xMun"})
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CEP,omitempty"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas UF"})
    CPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cPais,omitempty"})
    XPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xPais,omitempty"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas fone,omitempty"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas email,omitempty"})
TEnteGov = str

@dataclass(kw_only=True, slots=True)
class TEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBSEstCred"})
TFaixa = str
TFase = str
TFat = str
TFatNF = str
TFinNF = str
TGrContrat = str
TGrMed = str
TGrMedGas = str
TGrpTensao = str

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBSGIBSUF:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vDevTrib"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBSGIBSMun:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vDevTrib"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBS:
    GIBSUF: TIBSCBSMonoTotGIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSUF"})
    GIBSMun: TIBSCBSMonoTotGIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBS"})
    VCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCredPres"})
    VCredPresCondSus: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCredPresCondSus"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGCBS:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vDevTrib"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBS"})
    VCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCredPres"})
    VCredPresCondSus: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCredPresCondSus"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGMono:
    VIBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSMono"})
    VCBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBSMono"})
    VIBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSMonoReten"})
    VCBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBSMonoReten"})
    VIBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSMonoRet"})
    VCBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBSMonoRet"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTot:
    VBCIBSCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBCIBSCBS"})
    GIBS: TIBSCBSMonoTotGIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBS,omitempty"})
    GCBS: TIBSCBSMonoTotGCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gCBS,omitempty"})
    GMono: TIBSCBSMonoTotGMono | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gMono,omitempty"})
    GEstornoCred: TIBSCBSMonoTotGEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBSGIBSUF:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vDevTrib"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBSGIBSMun:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vDevTrib"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBS:
    GIBSUF: TIBSCBSTotGIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSUF"})
    GIBSMun: TIBSCBSTotGIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBS"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGCBS:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vDevTrib"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBS"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTot:
    VBCIBSCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBCIBSCBS"})
    GIBS: TIBSCBSTotGIBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBS"})
    GCBS: TIBSCBSTotGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gCBS"})
    GEstornoCred: TIBSCBSTotGEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty"})
TIPv4 = str

@dataclass(kw_only=True, slots=True)
class TIS:
    CSTIS: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CSTIS"})
    CClassTribIS: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cClassTribIS"})
    VBCIS: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBCIS,omitempty"})
    PIS: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pIS,omitempty"})
    AdRemIS: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas adRemIS,omitempty"})
    UTrib: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas uTrib,omitempty"})
    QTrib: TDec1104OpRTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas qTrib,omitempty"})
    VIS: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIS,omitempty"})

@dataclass(kw_only=True, slots=True)
class TISTot:
    VIS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIS"})
TIe = str
TIeDest = str

@dataclass(kw_only=True, slots=True)
class TImpICMS00:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CST"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBC"})
    PICMS: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pICMS"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMS"})
    PFCP: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pFCP,omitempty"})
    VFCP: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vFCP,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS10:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CST"})
    ModBC: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas modBC"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBC"})
    PICMS: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pICMS"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMS"})
    PFCP: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pFCP,omitempty"})
    VFCP: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vFCP,omitempty"})
    ModBCST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas modBCST"})
    PMVAST: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pMVAST,omitempty"})
    VBCST: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBCST"})
    PICMSST: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pICMSST"})
    VICMSST: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMSST"})
    PFCPST: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pFCPST,omitempty"})
    VFCPST: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vFCPST,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS20:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CST"})
    PRedBC: TDec0302Opc = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pRedBC"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBC"})
    PICMS: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pICMS"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMS"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cBenef,omitempty"})
    PFCP: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pFCP,omitempty"})
    VFCP: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vFCP,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS40:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CST"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS51:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CST"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBC"})
    PICMS: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pICMS"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMS"})
    PDif: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pDif"})
    VICMSOp: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMSOp"})
    VICMSDif: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMSDif"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS60:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CST"})
    VBCSTRet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBCSTRet,omitempty"})
    PICMSSTRet: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pICMSSTRet,omitempty"})
    VICMSSubstituto: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMSSubstituto,omitempty"})
    VICMSSTRet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMSSTRet,omitempty"})
    VBCFCPSTRet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBCFCPSTRet,omitempty"})
    PFCPSTRet: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pFCPSTRet,omitempty"})
    VFCPSTRet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vFCPSTRet,omitempty"})
    PRedBCEfet: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pRedBCEfet,omitempty"})
    VBCEfet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBCEfet,omitempty"})
    PICMSEfet: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pICMSEfet,omitempty"})
    VICMSEfet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMSEfet,omitempty"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS70:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CST"})
    ModBC: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas modBC"})
    PRedBC: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pRedBC"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBC"})
    PICMS: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pICMS"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMS"})
    VBCFCP: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBCFCP,omitempty"})
    PFCP: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pFCP,omitempty"})
    VFCP: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vFCP,omitempty"})
    ModBCST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas modBCST"})
    PMVAST: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pMVAST,omitempty"})
    PRedBCST: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pRedBCST,omitempty"})
    VBCST: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBCST"})
    PICMSST: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pICMSST"})
    VICMSST: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMSST"})
    VBCFCPST: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBCFCPST,omitempty"})
    PFCPST: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pFCPST,omitempty"})
    VFCPST: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vFCPST,omitempty"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMSDeson,omitempty"})
    MotDesICMS: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas motDesICMS,omitempty"})
    IndDeduzDeson: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas indDeduzDeson,omitempty"})
    VICMSSTDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMSSTDeson,omitempty"})
    MotDesICMSST: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas motDesICMSST,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS90:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CST"})
    VBC: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBC,omitempty"})
    PICMS: TDec0302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pICMS,omitempty"})
    VICMS: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMS,omitempty"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cBenef,omitempty"})
    PFCP: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pFCP,omitempty"})
    VFCP: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vFCP,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpGICMSPrevistoPagtoAntecip:
    VICMSPrevisto: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMSPrevisto"})

@dataclass(kw_only=True, slots=True)
class TImpPIS:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CST"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBC"})
    PPIS: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pPIS"})
    VPIS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vPIS"})

@dataclass(kw_only=True, slots=True)
class TImpCOFINS:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CST"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBC"})
    PCOFINS: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pCOFINS"})
    VCOFINS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCOFINS"})

@dataclass(kw_only=True, slots=True)
class TImpRetTrib:
    VRetPIS: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vRetPIS"})
    VRetCOFINS: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vRetCofins"})
    VRetCSLL: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vRetCSLL"})
    VIRRF: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIRRF"})

@dataclass(kw_only=True, slots=True)
class TImpTxReg:
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBC"})
    PTaxa: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pTaxa"})
    VTaxa: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vTaxa"})

@dataclass(kw_only=True, slots=True)
class TImp:
    Orig: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas orig,omitempty"})
    ICMS00: TImpICMS00 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas ICMS00,omitempty"})
    ICMS10: TImpICMS10 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas ICMS10,omitempty"})
    ICMS20: TImpICMS20 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas ICMS20,omitempty"})
    ICMS40: TImpICMS40 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas ICMS40,omitempty"})
    ICMS51: TImpICMS51 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas ICMS51,omitempty"})
    ICMS60: TImpICMS60 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas ICMS60,omitempty"})
    ICMS70: TImpICMS70 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas ICMS70,omitempty"})
    ICMS90: TImpICMS90 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas ICMS90,omitempty"})
    GICMSPrevistoPagtoAntecip: TImpGICMSPrevistoPagtoAntecip | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gICMSPrevistoPagtoAntecip,omitempty"})
    IndSemCST: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas indSemCST,omitempty"})
    IBSCBS: TTribNFGas = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas IBSCBS"})
    PIS: TImpPIS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas PIS,omitempty"})
    COFINS: TImpCOFINS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas COFINS,omitempty"})
    RetTrib: TImpRetTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas retTrib,omitempty"})
    TxReg: TImpTxReg | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas TxReg,omitempty"})
TIndDoacao = str
TIndIEDest = str
TJust = str
TLatitude = str
TLigacao = str
TLongitude = str
TMed = str

@dataclass(kw_only=True, slots=True)
class TMedida:
    UMed: TUMed = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas uMed"})
    VMed: TDec13021304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vMed"})
TModNF = str
TModTar = str

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoPadrao:
    QBCMono: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas qBCMono"})
    AdRemIBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas adRemIBS"})
    AdRemCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas adRemCBS"})
    VIBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSMono"})
    VCBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBSMono"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoReten:
    QBCMonoReten: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas qBCMonoReten"})
    AdRemIBSReten: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas adRemIBSReten"})
    VIBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSMonoReten"})
    AdRemCBSReten: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas adRemCBSReten"})
    VCBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBSMonoReten"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoRet:
    QBCMonoRet: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas qBCMonoRet"})
    AdRemIBSRet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas adRemIBSRet"})
    VIBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSMonoRet"})
    AdRemCBSRet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas adRemCBSRet"})
    VCBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBSMonoRet"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoDif:
    PDifIBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pDifIBS"})
    VIBSMonoDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSMonoDif"})
    PDifCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pDifCBS"})
    VCBSMonoDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBSMonoDif"})

@dataclass(kw_only=True, slots=True)
class TMonofasia:
    GMonoPadrao: TMonofasiaGMonoPadrao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gMonoPadrao,omitempty"})
    GMonoReten: TMonofasiaGMonoReten | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gMonoReten,omitempty"})
    GMonoRet: TMonofasiaGMonoRet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gMonoRet,omitempty"})
    GMonoDif: TMonofasiaGMonoDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gMonoDif,omitempty"})
    VTotIBSMonoItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vTotIBSMonoItem"})
    VTotCBSMonoItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vTotCBSMonoItem"})
TMotNaoLeitura = str
TMotSub = str
TMotivo = str
TNF = str

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasIde:
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cUF"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpAmb"})
    Mod: TModNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas mod"})
    Serie: TSerie = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas serie"})
    NNF: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas nNF"})
    CNF: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cNF"})
    CDV: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cDV"})
    DhEmi: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas dhEmi"})
    TpEmis: TtpEmis = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpEmis"})
    NSiteAutoriz: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas nSiteAutoriz"})
    CMunFG: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cMunFG"})
    FinNFGas: TFinNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas finNFGas"})
    TpFat: TFatNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpFat"})
    VerProc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas verProc"})
    DhCont: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas dhCont,omitempty"})
    XJust: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xJust,omitempty"})
    GCompraGov: TCompraGovReduzido | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gCompraGov,omitempty"})
    TpPagAnt: TPagAnt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpPagAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasEmit:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CNPJ"})
    IE: TIe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas IE"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xNome"})
    XFant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xFant,omitempty"})
    EnderEmit: TEndeEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas enderEmit"})
    ISUFEmit: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas ISUFEmit,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasDest:
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xNome"})
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CPF,omitempty"})
    IDOutros: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas idOutros,omitempty"})
    IE: TIeDest | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas IE,omitempty"})
    IM: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas IM,omitempty"})
    CNIS: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cNIS,omitempty"})
    NB: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas NB,omitempty"})
    XNomeAdicional: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xNomeAdicional,omitempty"})
    EnderDest: TEndeEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas enderDest"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasInstalacao:
    IDInstalacao: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas idInstalacao"})
    IDCodCliente: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas idCodCliente,omitempty"})
    TpInstalacao: TLigacao = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpInstalacao"})
    NContrato: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas nContrato,omitempty"})
    TpClasse: TClasse = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpClasse"})
    XClasse: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xClasse,omitempty"})
    LatGPS: TLatitude | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas latGPS,omitempty"})
    LongGPS: TLongitude | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas longGPS,omitempty"})
    CodRoteiroLeitura: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas codRoteiroLeitura,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasGSubGNF:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CNPJ"})
    Serie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas serie"})
    NNF: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas nNF"})
    CompetEmis: TCompet = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CompetEmis"})
    CompetApur: TCompet = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CompetApur"})
    Hash115: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas hash115,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasGSub:
    ChNFGas: TChDFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas chNFGas,omitempty"})
    GNF: TNFGasInfNFGasGSubGNF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gNF,omitempty"})
    MotSub: TMotSub = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas motSub"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasGVolContrat:
    NContrat: str = field(metadata={"xml": "nContrat,attr"})
    TpVolContrat: TGrContrat = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpVolContrat"})
    QUnidContrat: TDec13021306 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas qUnidContrat"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasGMed:
    NMed: str = field(metadata={"xml": "nMed,attr"})
    IDEqp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas idEqp"})
    DMedAnt: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas dMedAnt"})
    VMedAnt: TDec13021304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vMedAnt"})
    DMedAtu: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas dMedAtu"})
    VMedAtu: TDec13021304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vMedAtu"})
    DMedProx: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas dMedProx,omitempty"})
    TpEqp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpEqp"})
    TpMedidor: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpMedidor,omitempty"})
    DescPontoCons: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas descPontoCons,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasDetGNormalGTarif:
    DIniTarif: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas dIniTarif"})
    DFimTarif: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas dFimTarif,omitempty"})
    NAto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas nAto"})
    AnoAto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas anoAto"})
    TpFaixaCons: TFaixa = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpFaixaCons"})
    VTarifAplic: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vTarifAplic"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasDetGNormalProdGMedicao:
    NMed: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas nMed"})
    NContrat: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas nContrat,omitempty"})
    GMedida: TMedida | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gMedida,omitempty"})
    TpMotNaoLeitura: TMotNaoLeitura | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpMotNaoLeitura,omitempty"})
    XMotNaoLeitura: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xMotNaoLeitura,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasDetGNormalProdGPagAntecipado:
    ChDFePagAnt: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas chDFePagAnt"})
    NItemPagAnt: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas nItemPagAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasDetGNormalProd:
    IndOrigemQtd: TOrigemQtd = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas indOrigemQtd"})
    GMedicao: TNFGasInfNFGasDetGNormalProdGMedicao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gMedicao,omitempty"})
    CProd: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cProd"})
    XProd: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xProd"})
    CClass: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cClass"})
    CFOP: TCFOP | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CFOP,omitempty"})
    UMed: TUMedItem = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas uMed"})
    QFaturada: TDec11001104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas qFaturada"})
    VItem: TDec13021310 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vItem"})
    FatorPCS: TDec11001104 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas fatorPCS,omitempty"})
    FatorPTZ: TDec11001104 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas fatorPTZ,omitempty"})
    FatorP: TDec11001104 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas fatorP,omitempty"})
    FatorT: TDec11001104 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas fatorT,omitempty"})
    VProd: TDec13021310 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vProd"})
    VItemLiq: TDec13021310 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vItemLiq,omitempty"})
    VProdLiq: TDec13021310 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vProdLiq,omitempty"})
    IndDevolucao: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas indDevolucao,omitempty"})
    GPagAntecipado: TNFGasInfNFGasDetGNormalProdGPagAntecipado | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gPagAntecipado,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasDetGNormalGProcRefGIBSCBS:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBC"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSUF"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSMun"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBS"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasDetGNormalGProcRefGProc:
    TpProc: TProcesso = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpProc"})
    NProcesso: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas nProcesso"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasDetGNormalGProcRef:
    VItem: TDec13021310 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vItem"})
    QFaturada: TDec11001104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas qFaturada"})
    VProd: TDec13021310 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vProd"})
    IndDevolucao: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas indDevolucao,omitempty"})
    GIBSCBS: TNFGasInfNFGasDetGNormalGProcRefGIBSCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty"})
    GProc: list[TNFGasInfNFGasDetGNormalGProcRefGProc] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gProc,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasDetGNormal:
    GTarif: list[TNFGasInfNFGasDetGNormalGTarif] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gTarif,omitempty"})
    Prod: TNFGasInfNFGasDetGNormalProd = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas prod"})
    Imposto: TImp = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas imposto"})
    GProcRef: TNFGasInfNFGasDetGNormalGProcRef | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gProcRef,omitempty"})
    InfAdProd: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas infAdProd,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasDetGAgregadora:
    CClass: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cClass"})
    VTotDFe: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vTotDFe"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasDet:
    NItem: str = field(metadata={"xml": "nItem,attr"})
    ChNFGasAnt: TChDFe | None = field(default=None, metadata={"xml": "chNFGasAnt,attr,omitempty"})
    NItemAnt: str | None = field(default=None, metadata={"xml": "nItemAnt,attr,omitempty"})
    GNormal: TNFGasInfNFGasDetGNormal | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gNormal,omitempty"})
    GAgregadora: TNFGasInfNFGasDetGAgregadora | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gAgregadora,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasTotalICMSTot:
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBC"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMS"})
    VICMSDeson: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vICMSDeson"})
    VFCP: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vFCP"})
    VBCST: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vBCST"})
    VST: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vST"})
    VFCPST: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vFCPST"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasTotalVRetTribTot:
    VRetPIS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vRetPIS"})
    VRetCOFINS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vRetCofins"})
    VRetCSLL: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vRetCSLL"})
    VIRRF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIRRF"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasTotal:
    VProd: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vProd"})
    VProdLiq: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vProdLiq,omitempty"})
    ICMSTot: TNFGasInfNFGasTotalICMSTot = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas ICMSTot"})
    VRetTribTot: TNFGasInfNFGasTotalVRetTribTot = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vRetTribTot"})
    VCOFINS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCOFINS"})
    VPIS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vPIS"})
    VTxReg: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vTxReg"})
    VNF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vNF"})
    IBSCBSTot: TIBSCBSTot = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas IBSCBSTot"})
    VTotDFe: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vTotDFe"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasPgtoVinc:
    Pgto: list[TPagamentoRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pgto,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasGFatGPIX:
    URLQRCodePIX: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas urlQRCodePIX"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasGFat:
    CompetFat: TCompet = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CompetFat"})
    DVencFat: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas dVencFat"})
    DApresFat: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas dApresFat,omitempty"})
    DProxLeitura: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas dProxLeitura"})
    NFat: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas nFat,omitempty"})
    CodBarras: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas codBarras"})
    CodDebAuto: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas codDebAuto,omitempty"})
    CodBanco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas codBanco,omitempty"})
    CodAgencia: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas codAgencia,omitempty"})
    EnderCorresp: TEndeEmi | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas enderCorresp,omitempty"})
    GPIX: TNFGasInfNFGasGFatGPIX | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gPIX,omitempty"})
    InfAdFat: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas infAdFat,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasGAgenciaGHistConsGCons:
    CompetFat: TCompet = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CompetFat"})
    UMed: TUMed = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas uMed"})
    QtdDias: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas qtdDias"})
    MedDiaria: TDec13021304 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas medDiaria,omitempty"})
    Consumo: TDec13021304 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas consumo,omitempty"})
    VFat: TDec13021304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vFat"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasGAgenciaGHistCons:
    XHistorico: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xHistorico"})
    GCons: list[TNFGasInfNFGasGAgenciaGHistConsGCons] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gCons,omitempty"})
    MedMensal: TDec13021304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas medMensal"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasGAgencia:
    NomeAgenciaAtend: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas nomeAgenciaAtend,omitempty"})
    EnderAgenciaAtend: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas enderAgenciaAtend,omitempty"})
    SitioAgenciaAtend: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas sitioAgenciaAtend,omitempty"})
    GHistCons: list[TNFGasInfNFGasGAgenciaGHistCons] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gHistCons,omitempty"})
    InfAdReg: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas infAdReg,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasAutXML:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CPF,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasInfAdic:
    InfAdFisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas infAdFisco,omitempty"})
    InfCpl: list[str] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas infCpl,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGas:
    Versao: TVerNFGas = field(metadata={"xml": "versao,attr"})
    ID: str = field(metadata={"xml": "Id,attr"})
    Ide: TNFGasInfNFGasIde = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas ide"})
    Emit: TNFGasInfNFGasEmit = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas emit"})
    Dest: TNFGasInfNFGasDest = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas dest"})
    Instalacao: TNFGasInfNFGasInstalacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas instalacao,omitempty"})
    GSub: TNFGasInfNFGasGSub | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gSub,omitempty"})
    GVolContrat: list[TNFGasInfNFGasGVolContrat] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gVolContrat,omitempty"})
    GMed: list[TNFGasInfNFGasGMed] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gMed,omitempty"})
    Det: list[TNFGasInfNFGasDet] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas det,omitempty"})
    Total: TNFGasInfNFGasTotal = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas total"})
    PgtoVinc: TNFGasInfNFGasPgtoVinc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pgtoVinc,omitempty"})
    GFat: TNFGasInfNFGasGFat | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gFat,omitempty"})
    GAgencia: TNFGasInfNFGasGAgencia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gAgencia,omitempty"})
    AutXML: list[TNFGasInfNFGasAutXML] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas autXML,omitempty"})
    InfAdic: TNFGasInfNFGasInfAdic | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas infAdic,omitempty"})
    GRespTec: TRespTec | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gRespTec,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFGasInfNFGasSupl:
    QRCodNFGas: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas qrCodNFGas"})

@dataclass(kw_only=True, slots=True)
class TNFGas:
    InfNFGas: TNFGasInfNFGas = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas infNFGas"})
    InfNFGasSupl: TNFGasInfNFGasSupl = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas infNFGasSupl"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
TNSU = str
TOperCompraGov = str
TOrigemQtd = str
TPagAnt = str

@dataclass(kw_only=True, slots=True)
class TPagRef:
    RefDFe: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas refDFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TPagamentoRTC:
    NPag: str = field(metadata={"xml": "nPag,attr"})
    IDTransacao: str = field(metadata={"xml": "idTransacao,attr"})
    TpMeioPgto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpMeioPgto"})
    CNPJReceb: TCNPJRTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CNPJReceb"})
    CNPJBasePSP: TCNPJBaseRTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CNPJBasePSP"})
TPosTarSimples = str
TPosTarifCompleto = str
TProcEmi = str
TProcesso = str
TProt = str

@dataclass(kw_only=True, slots=True)
class TProtNFGasInfProt:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas verAplic"})
    ChNFGas: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas chNFGas"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas dhRecbto"})
    NProt: TProt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas nProt,omitempty"})
    DigVal: DigestValueType | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas digVal,omitempty"})
    CStat: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xMotivo"})

@dataclass(kw_only=True, slots=True)
class TProtNFGasInfFisco:
    CMsg: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cMsg"})
    XMsg: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xMsg"})

@dataclass(kw_only=True, slots=True)
class TProtNFGas:
    Versao: TVerNFGas = field(metadata={"xml": "versao,attr"})
    InfProt: TProtNFGasInfProt = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas infProt"})
    InfFisco: TProtNFGasInfFisco | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas infFisco,omitempty"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})
TRBSN = str
TRec = str

@dataclass(kw_only=True, slots=True)
class TRed:
    PRedAliq: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pRedAliq"})
    PAliqEfet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pAliqEfet"})

@dataclass(kw_only=True, slots=True)
class TRespTec:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CNPJ"})
    XContato: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xContato"})
    Email: TEmail = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas email"})
    Fone: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas fone"})
    IDCSRT: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas idCSRT,omitempty"})
    HashCSRT: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas hashCSRT,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetNFGas:
    Versao: TVerNFGas = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpAmb"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cUF"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xMotivo"})
    ProtNFGas: TProtNFGas | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas protNFGas,omitempty"})
TSegCodBarra = str
TSerie = str
TServ = str
TStat = str
TString = str
TStringRTC = str
TTarifa = str
TTime = str

@dataclass(kw_only=True, slots=True)
class TTotalSN:
    VRBSNTot: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vRBSNTot"})
    VIBSSNTot: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSSNTot,omitempty"})
    VIBSSNtotPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSSNtotPendSusp,omitempty"})
    VCBSSNTot: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBSSNTot,omitempty"})
    VCBSSNtotPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBSSNtotPendSusp,omitempty"})
TTpCredPresIBSZFM = str

@dataclass(kw_only=True, slots=True)
class TTransfCred:
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBS"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBS"})

@dataclass(kw_only=True, slots=True)
class TTribBPe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribCTe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribCompraGov:
    PAliqIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pAliqIBSUF"})
    VTribIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vTribIBSUF"})
    PAliqIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pAliqIBSMun"})
    VTribIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vTribIBSMun"})
    PAliqCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pAliqCBS"})
    VTribCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vTribCBS"})

@dataclass(kw_only=True, slots=True)
class TTribItemSN:
    NItem: str = field(metadata={"xml": "nItem,attr"})
    VRBSNItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vRBSNItem"})
    TpRBSN: TRBSN = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpRBSN"})
    PIBSSN: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pIBSSN,omitempty"})
    VIBSSN: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSSN,omitempty"})
    PCBSSN: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pCBSSN,omitempty"})
    VCBSSN: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBSSN,omitempty"})
    VIBSPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vIBSPendSusp,omitempty"})
    VCBSPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vCBSPendSusp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNF3e:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFAg:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFCe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty"})
    GIBSCBS: TCIBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty"})
    GIBSCBSMono: TMonofasia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSCBSMono,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFCom:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFGas:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty"})
    GIBSCBS: TCIBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty"})
    GIBSCBSMono: TMonofasia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gIBSCBSMono,omitempty"})
    GTransfCred: TTransfCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gTransfCred,omitempty"})
    GAjusteCompet: TAjusteCompet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gAjusteCompet,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty"})
    GCredPresOper: TCredPresOper | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gCredPresOper,omitempty"})
    GCredPresIBSZFM: TCredPresIBSZFM | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas gCredPresIBSZFM,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribRegular:
    CSTReg: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas CSTReg"})
    CClassTribReg: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cClassTribReg"})
    PAliqEfetRegIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pAliqEfetRegIBSUF"})
    VTribRegIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vTribRegIBSUF"})
    PAliqEfetRegIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pAliqEfetRegIBSMun"})
    VTribRegIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vTribRegIBSMun"})
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas vTribRegCBS"})
TUMed = str
TUMedItem = str
TUF = str
TUFSemEX = str
TVerAplic = str
TVerNFGas = str
Tano = str
TcClassTrib = str
TcCredPres = str
TtpEmis = str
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
class NFGasProcContent:
    Versao: TVerNFGas = field(metadata={"xml": "versao,attr"})
    IpTransmissor: TIPv4 | None = field(default=None, metadata={"xml": "ipTransmissor,attr,omitempty"})
    NPortaCon: str | None = field(default=None, metadata={"xml": "nPortaCon,attr,omitempty"})
    DhConexao: TDateTimeUTC | None = field(default=None, metadata={"xml": "dhConexao,attr,omitempty"})
    NFGas: TNFGas = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas NFGas"})
    ProtNFGas: TProtNFGas = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas protNFGas"})

@dataclass(kw_only=True, slots=True)
class NFGasProc:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas nfgasProc"})
    Content: NFGasProcContent = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
