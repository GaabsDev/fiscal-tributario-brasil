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
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TALCZFMCBSNFe:
    TpALCZFMCBS: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpALCZFMCBS"})
    NProcSuframa: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e nProcSuframa,omitempty"})
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TANEELGHistFatGGrandFat:
    CompetFat: TCompet = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CompetFat"})
    VFat: TDec13021304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vFat"})
    UMed: TUMed = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e uMed"})
    QtdDias: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e qtdDias"})

@dataclass(kw_only=True, slots=True)
class TANEELGHistFat:
    XGrandFat: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xGrandFat"})
    GGrandFat: list[TANEELGHistFatGGrandFat] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gGrandFat,omitempty"})

@dataclass(kw_only=True, slots=True)
class TANEEL:
    GHistFat: list[TANEELGHistFat] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gHistFat,omitempty"})
TAcessante = str

@dataclass(kw_only=True, slots=True)
class TAjusteCompet:
    CompetApur: TCompetApur = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e competApur"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBS"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBS"})
TAjusteNF3eAnt = str
TAjusteNF3eAntV2 = str
TAmb = str
TAtoANEEL = str
TBand = str

@dataclass(kw_only=True, slots=True)
class TCIBSGIBSUF:
    PIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pIBSUF"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gRed,omitempty"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TCIBSGIBSMun:
    PIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pIBSMun"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gRed,omitempty"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TCIBSGCBS:
    PCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pCBS"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gRed,omitempty"})
    GALCZFMCBS: TALCZFMCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gALCZFMCBS,omitempty"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBS"})

@dataclass(kw_only=True, slots=True)
class TCIBS:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBC"})
    GIBSUF: TCIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSUF"})
    GIBSMun: TCIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBS"})
    GCBS: TCIBSGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gCBS"})
    GTribRegular: TTribRegular | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gTribRegular,omitempty"})
    GTribCompraGov: TTribCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gTribCompraGov,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGIBSUF:
    PIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pIBSUF"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gRed,omitempty"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGIBSMun:
    PIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pIBSMun"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gRed,omitempty"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGCBS:
    PCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pCBS"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gRed,omitempty"})
    GALCZFMCBS: TALCZFMCBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gALCZFMCBS,omitempty"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBS"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFe:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBC"})
    GIBSUF: TCIBSNFeGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSUF"})
    GIBSMun: TCIBSNFeGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBS"})
    GCBS: TCIBSNFeGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gCBS"})
    GTribRegular: TTribRegular | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gTribRegular,omitempty"})
    GTribCompraGov: TTribCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gTribCompraGov,omitempty"})
TCOrgaoIBGE = str
TCST = str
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
    TpEnteGov: TEnteGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpEnteGov"})
    PRedutor: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pRedutor"})
    TpOperGov: TOperCompraGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpOperGov"})
    RefDFeAnt: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e refDFeAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCompraGovReduzido:
    TpEnteGov: TEnteGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpEnteGov"})
    PRedutor: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pRedutor"})
    TpOperGov: TOperCompraGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpOperGov"})
    RefDFeAnt: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e refDFeAnt,omitempty"})
TCPF = str
TCPFVar = str

@dataclass(kw_only=True, slots=True)
class TCredPres:
    PCredPres: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pCredPres"})
    VCredPres: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCredPres,omitempty"})
    VCredPresCondSus: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCredPresCondSus,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCredPresIBSZFM:
    CompetApur: TCompetApur = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e competApur"})
    TpCredPresIBSZFM: TTpCredPresIBSZFM = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpCredPresIBSZFM"})
    VCredPresIBSZFM: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCredPresIBSZFM"})

@dataclass(kw_only=True, slots=True)
class TCredPresOper:
    VBCCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBCCredPres"})
    CCredPres: TcCredPres = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cCredPres"})
    GIBSCredPres: TCredPres | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSCredPres,omitempty"})
    GCBSCredPres: TCredPres | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gCBSCredPres,omitempty"})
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
    PDevTrib: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pDevTrib,omitempty"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vDevTrib"})

@dataclass(kw_only=True, slots=True)
class TDif:
    PDif: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pDif"})
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vDif"})
TDoc = str
TEmail = str

@dataclass(kw_only=True, slots=True)
class TEmpresaSoft:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CPF,omitempty"})
    XContato: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xContato"})
    Email: TEmail = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e email"})
    Fone: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e fone"})

@dataclass(kw_only=True, slots=True)
class TEndeEmi:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xMun"})
    CEP: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CEP"})
    UF: TUFSemEX = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e UF"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e fone,omitempty"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEndereco:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xMun"})
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CEP,omitempty"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e UF"})
    CPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cPais,omitempty"})
    XPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xPais,omitempty"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e fone,omitempty"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e email,omitempty"})
TEnteGov = str

@dataclass(kw_only=True, slots=True)
class TEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBSEstCred"})
TFase = str
TFinNF3e = str
TFonteEnergia = str
TGrContrat = str
TGrMed = str
TGrpTensao = str

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBSGIBSUF:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vDevTrib"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBSGIBSMun:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vDevTrib"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBS:
    GIBSUF: TIBSCBSMonoTotGIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSUF"})
    GIBSMun: TIBSCBSMonoTotGIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBS"})
    VCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCredPres"})
    VCredPresCondSus: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCredPresCondSus"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGCBS:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vDevTrib"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBS"})
    VCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCredPres"})
    VCredPresCondSus: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCredPresCondSus"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGMono:
    VIBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSMono"})
    VCBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBSMono"})
    VIBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSMonoReten"})
    VCBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBSMonoReten"})
    VIBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSMonoRet"})
    VCBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBSMonoRet"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTot:
    VBCIBSCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBCIBSCBS"})
    GIBS: TIBSCBSMonoTotGIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBS,omitempty"})
    GCBS: TIBSCBSMonoTotGCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gCBS,omitempty"})
    GMono: TIBSCBSMonoTotGMono | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gMono,omitempty"})
    GEstornoCred: TIBSCBSMonoTotGEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBSGIBSUF:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vDevTrib"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBSGIBSMun:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vDevTrib"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBS:
    GIBSUF: TIBSCBSTotGIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSUF"})
    GIBSMun: TIBSCBSTotGIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBS"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGCBS:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vDevTrib"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBS"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTot:
    VBCIBSCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBCIBSCBS"})
    GIBS: TIBSCBSTotGIBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBS"})
    GCBS: TIBSCBSTotGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gCBS"})
    GEstornoCred: TIBSCBSTotGEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty"})
TIPv4 = str

@dataclass(kw_only=True, slots=True)
class TIS:
    CSTIS: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CSTIS"})
    CClassTribIS: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cClassTribIS"})
    VBCIS: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBCIS,omitempty"})
    PIS: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pIS,omitempty"})
    AdRemIS: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e adRemIS,omitempty"})
    UTrib: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e uTrib,omitempty"})
    QTrib: TDec1104OpRTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e qTrib,omitempty"})
    VIS: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIS,omitempty"})

@dataclass(kw_only=True, slots=True)
class TISTot:
    VIS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIS"})
TIDLote = str
TIe = str
TIeDest = str

@dataclass(kw_only=True, slots=True)
class TImpICMS00:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CST"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBC"})
    PICMS: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pICMS"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vICMS"})
    PFCP: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pFCP,omitempty"})
    VFCP: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vFCP,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS10:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CST"})
    VBCST: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBCST"})
    PICMSST: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pICMSST"})
    VICMSST: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vICMSST"})
    PFCPST: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pFCPST,omitempty"})
    VFCPST: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vFCPST,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS20:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CST"})
    PRedBC: TDec0302Opc = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pRedBC"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBC"})
    PICMS: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pICMS"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vICMS"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cBenef,omitempty"})
    PFCP: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pFCP,omitempty"})
    VFCP: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vFCP,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS40:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CST"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS51:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CST"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS60:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CST"})
    VBCSTRet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBCSTRet,omitempty"})
    PICMSSTRet: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pICMSSTRet,omitempty"})
    VICMSSubstituto: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vICMSSubstituto,omitempty"})
    VICMSSTRet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vICMSSTRet,omitempty"})
    VBCFCPSTRet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBCFCPSTRet,omitempty"})
    PFCPSTRet: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pFCPSTRet,omitempty"})
    VFCPSTRet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vFCPSTRet,omitempty"})
    PRedBCEfet: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pRedBCEfet,omitempty"})
    VBCEfet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBCEfet,omitempty"})
    PICMSEfet: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pICMSEfet,omitempty"})
    VICMSEfet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vICMSEfet,omitempty"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS90:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CST"})
    VBC: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBC,omitempty"})
    PICMS: TDec0302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pICMS,omitempty"})
    VICMS: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vICMS,omitempty"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cBenef,omitempty"})
    PFCP: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pFCP,omitempty"})
    VFCP: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vFCP,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpGICMSPrevistoPagtoAntecip:
    VICMSPrevisto: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vICMSPrevisto"})

@dataclass(kw_only=True, slots=True)
class TImpPIS:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CST"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBC"})
    PPIS: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pPIS"})
    VPIS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vPIS"})

@dataclass(kw_only=True, slots=True)
class TImpPISEfet:
    VBCPISEfet: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBCPISEfet"})
    PPISEfet: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pPISEfet"})
    VPISEfet: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vPISEfet"})

@dataclass(kw_only=True, slots=True)
class TImpCOFINS:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CST"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBC"})
    PCOFINS: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pCOFINS"})
    VCOFINS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCOFINS"})

@dataclass(kw_only=True, slots=True)
class TImpCOFINSEfet:
    VBCCOFINSEfet: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBCCOFINSEfet"})
    PCOFINSEfet: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pCOFINSEfet"})
    VCOFINSEfet: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCOFINSEfet"})

@dataclass(kw_only=True, slots=True)
class TImpRetTrib:
    VRetPIS: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vRetPIS"})
    VRetCOFINS: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vRetCofins"})
    VRetCSLL: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vRetCSLL"})
    VBCIRRF: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBCIRRF"})
    VIRRF: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIRRF"})

@dataclass(kw_only=True, slots=True)
class TImp:
    ICMS00: TImpICMS00 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e ICMS00,omitempty"})
    ICMS10: TImpICMS10 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e ICMS10,omitempty"})
    ICMS20: TImpICMS20 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e ICMS20,omitempty"})
    ICMS40: TImpICMS40 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e ICMS40,omitempty"})
    ICMS51: TImpICMS51 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e ICMS51,omitempty"})
    ICMS60: TImpICMS60 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e ICMS60,omitempty"})
    ICMS90: TImpICMS90 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e ICMS90,omitempty"})
    GICMSPrevistoPagtoAntecip: TImpGICMSPrevistoPagtoAntecip | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gICMSPrevistoPagtoAntecip,omitempty"})
    IndSemCST: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e indSemCST,omitempty"})
    PIS: TImpPIS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e PIS,omitempty"})
    PISEfet: TImpPISEfet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e PISEfet,omitempty"})
    COFINS: TImpCOFINS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e COFINS,omitempty"})
    COFINSEfet: TImpCOFINSEfet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e COFINSEfet,omitempty"})
    RetTrib: TImpRetTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e retTrib,omitempty"})
    IBSCBS: TTribNF3e | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e IBSCBS,omitempty"})
TIndDoacao = str
TIndIEDest = str
TJust = str
TLatitude = str
TLongitude = str
TMed = str

@dataclass(kw_only=True, slots=True)
class TMedida:
    TpGrMed: TGrMed = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpGrMed"})
    CPosTarif: TPosTarifCompleto = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cPosTarif"})
    UMed: TUMed = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e uMed"})
    VMedAnt: TDec13021304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vMedAnt"})
    VMedAtu: TDec13021304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vMedAtu"})
    VConst: TDec13021306 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vConst"})
    VMed: TDec13021304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vMed"})
    PPerdaTran: TDec0302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pPerdaTran,omitempty"})
    VMedPerdaTran: TDec13021304 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vMedPerdaTran,omitempty"})
    VMedPerdaTec: TDec13021304 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vMedPerdaTec,omitempty"})
TModNF3e = str
TModTar = str

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoPadrao:
    QBCMono: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e qBCMono"})
    AdRemIBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e adRemIBS"})
    AdRemCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e adRemCBS"})
    VIBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSMono"})
    VCBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBSMono"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoReten:
    QBCMonoReten: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e qBCMonoReten"})
    AdRemIBSReten: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e adRemIBSReten"})
    VIBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSMonoReten"})
    AdRemCBSReten: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e adRemCBSReten"})
    VCBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBSMonoReten"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoRet:
    QBCMonoRet: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e qBCMonoRet"})
    AdRemIBSRet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e adRemIBSRet"})
    VIBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSMonoRet"})
    AdRemCBSRet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e adRemCBSRet"})
    VCBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBSMonoRet"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoDif:
    PDifIBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pDifIBS"})
    VIBSMonoDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSMonoDif"})
    PDifCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pDifCBS"})
    VCBSMonoDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBSMonoDif"})

@dataclass(kw_only=True, slots=True)
class TMonofasia:
    GMonoPadrao: TMonofasiaGMonoPadrao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gMonoPadrao,omitempty"})
    GMonoReten: TMonofasiaGMonoReten | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gMonoReten,omitempty"})
    GMonoRet: TMonofasiaGMonoRet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gMonoRet,omitempty"})
    GMonoDif: TMonofasiaGMonoDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gMonoDif,omitempty"})
    VTotIBSMonoItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vTotIBSMonoItem"})
    VTotCBSMonoItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vTotCBSMonoItem"})
TMotAjuste = str
TMotNaoLeitura = str
TMotSub = str
TMotivo = str
TNF = str

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eIde:
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cUF"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpAmb"})
    Mod: TModNF3e = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e mod"})
    Serie: TSerie = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e serie"})
    NNF: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e nNF"})
    CNF: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cNF"})
    CDV: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cDV"})
    DhEmi: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e dhEmi"})
    TpEmis: TtpEmis = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpEmis"})
    NSiteAutoriz: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e nSiteAutoriz"})
    CMunFG: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cMunFG"})
    FinNF3e: TFinNF3e = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e finNF3e"})
    VerProc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e verProc"})
    DhCont: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e dhCont,omitempty"})
    XJust: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xJust,omitempty"})
    GCompraGov: TCompraGovReduzido | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gCompraGov,omitempty"})
    TpPagAnt: TPagAnt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpPagAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eEmit:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CNPJ"})
    IE: TIe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e IE"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xNome"})
    XFant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xFant,omitempty"})
    EnderEmit: TEndeEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e enderEmit"})
    ISUFEmit: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e ISUFEmit,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eDest:
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xNome"})
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CPF,omitempty"})
    IDOutros: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e idOutros,omitempty"})
    IndIEDest: TIndIEDest = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e indIEDest"})
    IE: TIeDest | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e IE,omitempty"})
    IM: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e IM,omitempty"})
    CNIS: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cNIS,omitempty"})
    NB: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e NB,omitempty"})
    XNomeAdicional: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xNomeAdicional,omitempty"})
    EnderDest: TEndeEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e enderDest"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eAcessante:
    IDAcesso: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e idAcesso"})
    IDCodCliente: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e idCodCliente,omitempty"})
    TpAcesso: TAcessante = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpAcesso"})
    XNomeUC: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xNomeUC,omitempty"})
    TpClasse: TClasse | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpClasse,omitempty"})
    TpSubClasse: TSubClasse | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpSubClasse,omitempty"})
    TpFase: TFase = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpFase"})
    TpGrpTensao: TGrpTensao = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpGrpTensao"})
    TpModTar: TModTar = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpModTar"})
    LatGPS: TLatitude = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e latGPS"})
    LongGPS: TLongitude = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e longGPS"})
    CodRoteiroLeitura: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e codRoteiroLeitura,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eGSubGNF:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CNPJ"})
    Serie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e serie"})
    NNF: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e nNF"})
    CompetEmis: TCompet = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CompetEmis"})
    CompetApur: TCompet = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CompetApur"})
    Hash115: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e hash115,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eGSub:
    ChNF3e: TChDFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e chNF3e,omitempty"})
    GNF: TNF3eInfNF3eGSubGNF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gNF,omitempty"})
    MotSub: TMotSub = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e motSub"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eGJudic:
    ChNF3e: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e chNF3e"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eGGrContrat:
    NContrat: str = field(metadata={"xml": "nContrat,attr"})
    TpGrContrat: TGrContrat = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpGrContrat"})
    TpPosTar: TPosTarSimples = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpPosTar"})
    QUnidContrat: TDec13021306 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e qUnidContrat"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eGMed:
    NMed: str = field(metadata={"xml": "nMed,attr"})
    IDMedidor: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e idMedidor"})
    DMedAnt: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e dMedAnt"})
    DMedAtu: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e dMedAtu"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eGSCEEGConsumidor:
    InnerXML: str = field(metadata={"xml": ",innerxml"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eGSCEEGSaldoCred:
    TpPosTar: TPosTarSimples = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpPosTar"})
    VSaldAnt: TDec11001104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vSaldAnt"})
    VCredExpirado: TDec11001104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCredExpirado"})
    VSaldAtual: TDec11001104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vSaldAtual"})
    VCredExpirar: TDec11001104 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCredExpirar,omitempty"})
    CompetExpirar: TCompet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CompetExpirar,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eGSCEEGTipoSaldoGSaldoCred:
    TpPosTar: TPosTarSimples = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpPosTar"})
    VSaldAnt: TDec11001104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vSaldAnt"})
    VCredExpirado: TDec11001104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCredExpirado"})
    VSaldAtual: TDec11001104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vSaldAtual"})
    VCredExpirar: TDec11001104 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCredExpirar,omitempty"})
    CompetExpirar: TCompet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CompetExpirar,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eGSCEEGTipoSaldo:
    NTipoSaldo: str = field(metadata={"xml": "nTipoSaldo,attr"})
    GSaldoCred: list[TNF3eInfNF3eGSCEEGTipoSaldoGSaldoCred] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gSaldoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eGSCEE:
    TpPartComp: TPartComp = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpPartComp"})
    GConsumidor: list[TNF3eInfNF3eGSCEEGConsumidor] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gConsumidor,omitempty"})
    GSaldoCred: list[TNF3eInfNF3eGSCEEGSaldoCred] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gSaldoCred,omitempty"})
    GTipoSaldo: list[TNF3eInfNF3eGSCEEGTipoSaldo] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gTipoSaldo,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eNFdetDetGAjusteNF3eAnt:
    TpAjuste: TAjusteNF3eAnt = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpAjuste"})
    MotAjuste: TMotAjuste = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e motAjuste"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eNFdetDetDetItemAntRetTrib:
    VRetPIS: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vRetPIS"})
    VRetCOFINS: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vRetCofins"})
    VRetCSLL: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vRetCSLL"})
    VBCIRRF: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBCIRRF"})
    VIRRF: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIRRF"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eNFdetDetDetItemAnt:
    NItemAnt: str = field(metadata={"xml": "nItemAnt,attr"})
    VItem: TDec13021310 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vItem"})
    QFaturada: TDec11001104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e qFaturada"})
    VProd: TDec13021310 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vProd"})
    CClass: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cClass"})
    VBC: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBC,omitempty"})
    PICMS: TDec0302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pICMS,omitempty"})
    VICMS: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vICMS,omitempty"})
    VFCP: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vFCP,omitempty"})
    VBCST: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBCST,omitempty"})
    VICMSST: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vICMSST,omitempty"})
    VFCPST: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vFCPST,omitempty"})
    VPIS: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vPIS,omitempty"})
    VPISEfet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vPISEfet,omitempty"})
    VCOFINS: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCOFINS,omitempty"})
    VCOFINSEfet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCOFINSEfet,omitempty"})
    RetTrib: TNF3eInfNF3eNFdetDetDetItemAntRetTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e retTrib,omitempty"})
    IndDevolucao: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e indDevolucao,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eNFdetDetDetItemGTarif:
    DIniTarif: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e dIniTarif"})
    DFimTarif: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e dFimTarif"})
    TpAto: TAtoANEEL = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpAto"})
    NAto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e nAto"})
    AnoAto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e anoAto"})
    TpTarif: TTarifa = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpTarif"})
    CPosTarif: TPosTarifCompleto = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cPosTarif"})
    UMed: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e uMed"})
    VTarifHom: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vTarifHom"})
    VTarifAplic: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vTarifAplic,omitempty"})
    MotDifTarif: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e motDifTarif,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eNFdetDetDetItemGAdBand:
    DIniAdBand: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e dIniAdBand"})
    DFimAdBand: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e dFimAdBand"})
    TpBand: TBand = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpBand"})
    VAdBand: TDec13021310 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vAdBand"})
    VAdBandAplic: TDec13021310 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vAdBandAplic,omitempty"})
    MotDifBand: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e motDifBand,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eNFdetDetDetItemProdGMedicao:
    NMed: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e nMed"})
    NContrat: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e nContrat,omitempty"})
    GMedida: TMedida | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gMedida,omitempty"})
    TpMotNaoLeitura: TMotNaoLeitura | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpMotNaoLeitura,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eNFdetDetDetItemProdGPagAntecipado:
    ChDFePagAnt: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e chDFePagAnt"})
    NItemPagAnt: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e nItemPagAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eNFdetDetDetItemProd:
    IndOrigemQtd: TOrigemQtd = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e indOrigemQtd"})
    GMedicao: TNF3eInfNF3eNFdetDetDetItemProdGMedicao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gMedicao,omitempty"})
    CProd: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cProd"})
    XProd: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xProd"})
    CClass: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cClass"})
    CFOP: TCFOP | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CFOP,omitempty"})
    UMed: TUMedItem = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e uMed"})
    QFaturada: TDec11001104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e qFaturada"})
    VItem: TDec13021310 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vItem"})
    VProd: TDec13021310 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vProd"})
    VItemLiq: TDec13021310 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vItemLiq,omitempty"})
    VProdLiq: TDec13021310 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vProdLiq,omitempty"})
    IndDevolucao: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e indDevolucao,omitempty"})
    IndPrecoACL: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e indPrecoACL,omitempty"})
    GPagAntecipado: TNF3eInfNF3eNFdetDetDetItemProdGPagAntecipado | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gPagAntecipado,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eNFdetDetDetItemGProcRefGIBSCBS:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBC"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSUF"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSMun"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBS"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eNFdetDetDetItemGProcRefGProc:
    TpProc: TProcesso = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpProc"})
    NProcesso: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e nProcesso"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eNFdetDetDetItemGProcRef:
    VItem: TDec13021310 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vItem"})
    QFaturada: TDec11001104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e qFaturada"})
    VProd: TDec13021310 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vProd"})
    IndDevolucao: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e indDevolucao,omitempty"})
    VBC: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBC,omitempty"})
    PICMS: TDec0302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pICMS,omitempty"})
    VICMS: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vICMS,omitempty"})
    PFCP: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pFCP,omitempty"})
    VFCP: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vFCP,omitempty"})
    VBCST: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBCST,omitempty"})
    PICMSST: TDec0302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pICMSST,omitempty"})
    VICMSST: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vICMSST,omitempty"})
    PFCPST: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pFCPST,omitempty"})
    VFCPST: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vFCPST,omitempty"})
    VPIS: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vPIS,omitempty"})
    VPISEfet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vPISEfet,omitempty"})
    VCOFINS: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCOFINS,omitempty"})
    VCOFINSEfet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCOFINSEfet,omitempty"})
    GIBSCBS: TNF3eInfNF3eNFdetDetDetItemGProcRefGIBSCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty"})
    GProc: list[TNF3eInfNF3eNFdetDetDetItemGProcRefGProc] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gProc,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eNFdetDetDetItemGContab:
    CContab: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cContab"})
    XContab: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xContab"})
    VContab: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vContab"})
    TpLanc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpLanc"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eNFdetDetDetItem:
    NItemAnt: str | None = field(default=None, metadata={"xml": "nItemAnt,attr,omitempty"})
    GTarif: list[TNF3eInfNF3eNFdetDetDetItemGTarif] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gTarif,omitempty"})
    GAdBand: list[TNF3eInfNF3eNFdetDetDetItemGAdBand] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gAdBand,omitempty"})
    Prod: TNF3eInfNF3eNFdetDetDetItemProd = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e prod"})
    Imposto: TImp = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e imposto"})
    GProcRef: TNF3eInfNF3eNFdetDetDetItemGProcRef | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gProcRef,omitempty"})
    GContab: list[TNF3eInfNF3eNFdetDetDetItemGContab] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gContab,omitempty"})
    InfAdProd: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e infAdProd,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eNFdetDet:
    NItem: str = field(metadata={"xml": "nItem,attr"})
    GAjusteNF3eAnt: TNF3eInfNF3eNFdetDetGAjusteNF3eAnt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gAjusteNF3eAnt,omitempty"})
    DetItemAnt: TNF3eInfNF3eNFdetDetDetItemAnt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e detItemAnt,omitempty"})
    DetItem: TNF3eInfNF3eNFdetDetDetItem | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e detItem,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eNFdet:
    ChNF3eAnt: TChDFe | None = field(default=None, metadata={"xml": "chNF3eAnt,attr,omitempty"})
    Mod6HashAnt: Base64Binary | None = field(default=None, metadata={"xml": "mod6HashAnt,attr,omitempty"})
    Det: list[TNF3eInfNF3eNFdetDet] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e det,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eTotalICMSTot:
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBC"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vICMS"})
    VICMSDeson: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vICMSDeson"})
    VFCP: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vFCP"})
    VBCST: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vBCST"})
    VST: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vST"})
    VFCPST: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vFCPST"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eTotalVRetTribTot:
    VRetPIS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vRetPIS"})
    VRetCOFINS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vRetCofins"})
    VRetCSLL: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vRetCSLL"})
    VIRRF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIRRF"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eTotal:
    VProd: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vProd"})
    VProdLiq: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vProdLiq,omitempty"})
    ICMSTot: TNF3eInfNF3eTotalICMSTot = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e ICMSTot"})
    VRetTribTot: TNF3eInfNF3eTotalVRetTribTot = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vRetTribTot"})
    VCOFINS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCOFINS"})
    VCOFINSEfet: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCOFINSEfet"})
    VPIS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vPIS"})
    VPISEfet: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vPISEfet"})
    VNF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vNF"})
    IBSCBSTot: TIBSCBSTot | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e IBSCBSTot,omitempty"})
    VTotDFe: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vTotDFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3ePgtoVinc:
    Pgto: list[TPagamentoRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pgto,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eGFatGPIX:
    URLQRCodePIX: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e urlQRCodePIX"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eGFat:
    CompetFat: TCompet = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CompetFat"})
    DVencFat: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e dVencFat"})
    DApresFat: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e dApresFat,omitempty"})
    DProxLeitura: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e dProxLeitura"})
    NFat: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e nFat,omitempty"})
    CodBarras: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e codBarras"})
    CodDebAuto: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e codDebAuto,omitempty"})
    CodBanco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e codBanco,omitempty"})
    CodAgencia: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e codAgencia,omitempty"})
    EnderCorresp: TEndeEmi | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e enderCorresp,omitempty"})
    GPIX: TNF3eInfNF3eGFatGPIX | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gPIX,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eAutXML:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CPF,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eInfAdic:
    InfAdFisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e infAdFisco,omitempty"})
    InfCpl: list[str] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e infCpl,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3e:
    Versao: TVerNF3e = field(metadata={"xml": "versao,attr"})
    ID: str = field(metadata={"xml": "Id,attr"})
    Ide: TNF3eInfNF3eIde = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e ide"})
    Emit: TNF3eInfNF3eEmit = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e emit"})
    Dest: TNF3eInfNF3eDest = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e dest"})
    Acessante: TNF3eInfNF3eAcessante = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e acessante"})
    GSub: TNF3eInfNF3eGSub | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gSub,omitempty"})
    GJudic: TNF3eInfNF3eGJudic | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gJudic,omitempty"})
    GGrContrat: list[TNF3eInfNF3eGGrContrat] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gGrContrat,omitempty"})
    GMed: list[TNF3eInfNF3eGMed] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gMed,omitempty"})
    GSCEE: TNF3eInfNF3eGSCEE | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gSCEE,omitempty"})
    NFdet: list[TNF3eInfNF3eNFdet] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e NFdet,omitempty"})
    Total: TNF3eInfNF3eTotal = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e total"})
    PgtoVinc: TNF3eInfNF3ePgtoVinc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pgtoVinc,omitempty"})
    GFat: TNF3eInfNF3eGFat = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gFat"})
    GANEEL: TANEEL = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gANEEL"})
    AutXML: list[TNF3eInfNF3eAutXML] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e autXML,omitempty"})
    InfAdic: TNF3eInfNF3eInfAdic | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e infAdic,omitempty"})
    GRespTec: TRespTec | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gRespTec,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNF3eInfNF3eSupl:
    QRCodNF3e: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e qrCodNF3e"})

@dataclass(kw_only=True, slots=True)
class TNF3e:
    InfNF3e: TNF3eInfNF3e = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e infNF3e"})
    InfNF3eSupl: TNF3eInfNF3eSupl = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e infNF3eSupl"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
TNSU = str
TOperCompraGov = str
TOrigemQtd = str
TPagAnt = str

@dataclass(kw_only=True, slots=True)
class TPagRef:
    RefDFe: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e refDFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TPagamentoRTC:
    NPag: str = field(metadata={"xml": "nPag,attr"})
    IDTransacao: str = field(metadata={"xml": "idTransacao,attr"})
    TpMeioPgto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpMeioPgto"})
    CNPJReceb: TCNPJRTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CNPJReceb"})
    CNPJBasePSP: TCNPJBaseRTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CNPJBasePSP"})
TPartComp = str
TPosTarSimples = str
TPosTarifCompleto = str
TProcEmi = str
TProcesso = str
TProt = str

@dataclass(kw_only=True, slots=True)
class TProtNF3eInfProt:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e verAplic"})
    ChNF3e: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e chNF3e"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e dhRecbto"})
    NProt: TProt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e nProt,omitempty"})
    DigVal: DigestValueType | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e digVal,omitempty"})
    CStat: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xMotivo"})

@dataclass(kw_only=True, slots=True)
class TProtNF3eInfFisco:
    CMsg: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cMsg"})
    XMsg: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xMsg"})

@dataclass(kw_only=True, slots=True)
class TProtNF3e:
    Versao: TVerNF3e = field(metadata={"xml": "versao,attr"})
    InfProt: TProtNF3eInfProt = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e infProt"})
    InfFisco: TProtNF3eInfFisco | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e infFisco,omitempty"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})
TRBSN = str
TRec = str

@dataclass(kw_only=True, slots=True)
class TRed:
    PRedAliq: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pRedAliq"})
    PAliqEfet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pAliqEfet"})

@dataclass(kw_only=True, slots=True)
class TRespTec:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CNPJ"})
    XContato: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xContato"})
    Email: TEmail = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e email"})
    Fone: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e fone"})
    IDCSRT: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e idCSRT,omitempty"})
    HashCSRT: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e hashCSRT,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetEnviNF3eInfRec:
    NRec: TRec = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e nRec"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e dhRecbto"})
    TMed: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tMed"})

@dataclass(kw_only=True, slots=True)
class TRetEnviNF3e:
    Versao: TVerNF3e = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpAmb"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cUF"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xMotivo"})
    InfRec: TRetEnviNF3eInfRec | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e infRec,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetNF3e:
    Versao: TVerNF3e = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpAmb"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cUF"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e xMotivo"})
    ProtNF3e: TProtNF3e | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e protNF3e,omitempty"})
TSegCodBarra = str
TSerie = str
TServ = str
TStat = str
TString = str
TStringRTC = str
TSubClasse = str
TTarifa = str
TTime = str

@dataclass(kw_only=True, slots=True)
class TTotalSN:
    VRBSNTot: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vRBSNTot"})
    VIBSSNTot: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSSNTot,omitempty"})
    VIBSSNtotPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSSNtotPendSusp,omitempty"})
    VCBSSNTot: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBSSNTot,omitempty"})
    VCBSSNtotPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBSSNtotPendSusp,omitempty"})
TTpCredPresIBSZFM = str

@dataclass(kw_only=True, slots=True)
class TTransfCred:
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBS"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBS"})

@dataclass(kw_only=True, slots=True)
class TTribBPe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribCTe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribCompraGov:
    PAliqIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pAliqIBSUF"})
    VTribIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vTribIBSUF"})
    PAliqIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pAliqIBSMun"})
    VTribIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vTribIBSMun"})
    PAliqCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pAliqCBS"})
    VTribCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vTribCBS"})

@dataclass(kw_only=True, slots=True)
class TTribItemSN:
    NItem: str = field(metadata={"xml": "nItem,attr"})
    VRBSNItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vRBSNItem"})
    TpRBSN: TRBSN = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e tpRBSN"})
    PIBSSN: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pIBSSN,omitempty"})
    VIBSSN: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSSN,omitempty"})
    PCBSSN: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pCBSSN,omitempty"})
    VCBSSN: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBSSN,omitempty"})
    VIBSPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vIBSPendSusp,omitempty"})
    VCBSPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vCBSPendSusp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNF3e:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFAg:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFCe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty"})
    GIBSCBS: TCIBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty"})
    GIBSCBSMono: TMonofasia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSCBSMono,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFCom:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFGas:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty"})
    GIBSCBS: TCIBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty"})
    GIBSCBSMono: TMonofasia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gIBSCBSMono,omitempty"})
    GTransfCred: TTransfCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gTransfCred,omitempty"})
    GAjusteCompet: TAjusteCompet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gAjusteCompet,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty"})
    GCredPresOper: TCredPresOper | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gCredPresOper,omitempty"})
    GCredPresIBSZFM: TCredPresIBSZFM | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nf3e gCredPresIBSZFM,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribRegular:
    CSTReg: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e CSTReg"})
    CClassTribReg: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e cClassTribReg"})
    PAliqEfetRegIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pAliqEfetRegIBSUF"})
    VTribRegIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vTribRegIBSUF"})
    PAliqEfetRegIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pAliqEfetRegIBSMun"})
    VTribRegIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vTribRegIBSMun"})
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e vTribRegCBS"})
TUMed = str
TUMedItem = str
TUF = str
TUFSemEX = str
TVerAplic = str
TVerNF3e = str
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
Integer = str
String = str

@dataclass(kw_only=True, slots=True)
class NF3eProcContent:
    Versao: TVerNF3e = field(metadata={"xml": "versao,attr"})
    IpTransmissor: TIPv4 | None = field(default=None, metadata={"xml": "ipTransmissor,attr,omitempty"})
    NPortaCon: str | None = field(default=None, metadata={"xml": "nPortaCon,attr,omitempty"})
    DhConexao: TDateTimeUTC | None = field(default=None, metadata={"xml": "dhConexao,attr,omitempty"})
    NF3e: TNF3e = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e NF3e"})
    ProtNF3e: TProtNF3e = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e protNF3e"})

@dataclass(kw_only=True, slots=True)
class NF3eProc:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nf3e nf3eProc"})
    Content: NF3eProcContent = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
