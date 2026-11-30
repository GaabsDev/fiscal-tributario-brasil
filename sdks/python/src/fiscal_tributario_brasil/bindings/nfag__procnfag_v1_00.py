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
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TALCZFMCBSNFe:
    TpALCZFMCBS: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpALCZFMCBS"})
    NProcSuframa: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag nProcSuframa,omitempty"})
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vTribRegCBS"})
TAcessante = str

@dataclass(kw_only=True, slots=True)
class TAjusteCompet:
    CompetApur: TCompetApur = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag competApur"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBS"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBS"})
TAmb = str
TBand = str

@dataclass(kw_only=True, slots=True)
class TCIBSGIBSUF:
    PIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pIBSUF"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gRed,omitempty"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TCIBSGIBSMun:
    PIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pIBSMun"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gRed,omitempty"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TCIBSGCBS:
    PCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pCBS"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gRed,omitempty"})
    GALCZFMCBS: TALCZFMCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gALCZFMCBS,omitempty"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBS"})

@dataclass(kw_only=True, slots=True)
class TCIBS:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vBC"})
    GIBSUF: TCIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSUF"})
    GIBSMun: TCIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBS"})
    GCBS: TCIBSGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag gCBS"})
    GTribRegular: TTribRegular | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gTribRegular,omitempty"})
    GTribCompraGov: TTribCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gTribCompraGov,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGIBSUF:
    PIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pIBSUF"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gRed,omitempty"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGIBSMun:
    PIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pIBSMun"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gRed,omitempty"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGCBS:
    PCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pCBS"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gRed,omitempty"})
    GALCZFMCBS: TALCZFMCBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gALCZFMCBS,omitempty"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBS"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFe:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vBC"})
    GIBSUF: TCIBSNFeGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSUF"})
    GIBSMun: TCIBSNFeGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBS"})
    GCBS: TCIBSNFeGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag gCBS"})
    GTribRegular: TTribRegular | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gTribRegular,omitempty"})
    GTribCompraGov: TTribCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gTribCompraGov,omitempty"})
TCOrgaoIBGE = str
TCST = str
TCategAG = str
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
    TpEnteGov: TEnteGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpEnteGov"})
    PRedutor: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pRedutor"})
    TpOperGov: TOperCompraGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpOperGov"})
    RefDFeAnt: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag refDFeAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCompraGovReduzido:
    TpEnteGov: TEnteGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpEnteGov"})
    PRedutor: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pRedutor"})
    TpOperGov: TOperCompraGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpOperGov"})
    RefDFeAnt: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag refDFeAnt,omitempty"})
TCPF = str
TCPFVar = str

@dataclass(kw_only=True, slots=True)
class TCredPres:
    PCredPres: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pCredPres"})
    VCredPres: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCredPres,omitempty"})
    VCredPresCondSus: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCredPresCondSus,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCredPresIBSZFM:
    CompetApur: TCompetApur = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag competApur"})
    TpCredPresIBSZFM: TTpCredPresIBSZFM = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpCredPresIBSZFM"})
    VCredPresIBSZFM: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCredPresIBSZFM"})

@dataclass(kw_only=True, slots=True)
class TCredPresOper:
    VBCCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vBCCredPres"})
    CCredPres: TcCredPres = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cCredPres"})
    GIBSCredPres: TCredPres | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSCredPres,omitempty"})
    GCBSCredPres: TCredPres | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gCBSCredPres,omitempty"})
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
    PDevTrib: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag pDevTrib,omitempty"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vDevTrib"})

@dataclass(kw_only=True, slots=True)
class TDif:
    PDif: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pDif"})
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vDif"})
TDoc = str
TEmail = str

@dataclass(kw_only=True, slots=True)
class TEmpresaSoft:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag CPF,omitempty"})
    XContato: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag xContato"})
    Email: TEmail = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag email"})
    Fone: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag fone"})

@dataclass(kw_only=True, slots=True)
class TEndeEmi:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag xMun"})
    CEP: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CEP"})
    UF: TUFSemEX = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag UF"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag fone,omitempty"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEndereco:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag xMun"})
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag CEP,omitempty"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag UF"})
    CPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag cPais,omitempty"})
    XPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag xPais,omitempty"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag fone,omitempty"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag email,omitempty"})
TEnteGov = str

@dataclass(kw_only=True, slots=True)
class TEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBSEstCred"})
TFaixa = str
TFase = str
TFatNFAg = str
TFinNFAg = str
TGrContrat = str
TGrMed = str
TGrMedAG = str
TGrpTensao = str

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBSGIBSUF:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vDevTrib"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBSGIBSMun:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vDevTrib"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBS:
    GIBSUF: TIBSCBSMonoTotGIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSUF"})
    GIBSMun: TIBSCBSMonoTotGIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBS"})
    VCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCredPres"})
    VCredPresCondSus: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCredPresCondSus"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGCBS:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vDevTrib"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBS"})
    VCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCredPres"})
    VCredPresCondSus: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCredPresCondSus"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGMono:
    VIBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSMono"})
    VCBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBSMono"})
    VIBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSMonoReten"})
    VCBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBSMonoReten"})
    VIBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSMonoRet"})
    VCBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBSMonoRet"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTot:
    VBCIBSCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vBCIBSCBS"})
    GIBS: TIBSCBSMonoTotGIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBS,omitempty"})
    GCBS: TIBSCBSMonoTotGCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gCBS,omitempty"})
    GMono: TIBSCBSMonoTotGMono | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gMono,omitempty"})
    GEstornoCred: TIBSCBSMonoTotGEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBSGIBSUF:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vDevTrib"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBSGIBSMun:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vDevTrib"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBS:
    GIBSUF: TIBSCBSTotGIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSUF"})
    GIBSMun: TIBSCBSTotGIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBS"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGCBS:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vDevTrib"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBS"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTot:
    VBCIBSCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vBCIBSCBS"})
    GIBS: TIBSCBSTotGIBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBS"})
    GCBS: TIBSCBSTotGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag gCBS"})
    GEstornoCred: TIBSCBSTotGEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty"})
TIPv4 = str

@dataclass(kw_only=True, slots=True)
class TIS:
    CSTIS: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CSTIS"})
    CClassTribIS: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cClassTribIS"})
    VBCIS: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag vBCIS,omitempty"})
    PIS: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag pIS,omitempty"})
    AdRemIS: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag adRemIS,omitempty"})
    UTrib: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag uTrib,omitempty"})
    QTrib: TDec1104OpRTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag qTrib,omitempty"})
    VIS: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIS,omitempty"})

@dataclass(kw_only=True, slots=True)
class TISTot:
    VIS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIS"})
TIe = str
TIeDest = str
TIndDoacao = str
TIndIEDest = str
TJust = str
TLatitude = str
TLigacao = str
TLongitude = str
TMed = str

@dataclass(kw_only=True, slots=True)
class TMedidaAG:
    TpGrMed: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpGrMed"})
    NUnidConsumo: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag nUnidConsumo,omitempty"})
    VUnidConsumo: TDec13021304 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag vUnidConsumo,omitempty"})
    UMed: TUMedItemAG = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag uMed"})
    VMedAnt: TDec13021304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vMedAnt"})
    VMedAtu: TDec13021304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vMedAtu"})
    VConst: TDec13021306 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag vConst,omitempty"})
    VMed: TDec13021304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vMed"})
TModNFAg = str
TModTar = str

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoPadrao:
    QBCMono: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag qBCMono"})
    AdRemIBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag adRemIBS"})
    AdRemCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag adRemCBS"})
    VIBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSMono"})
    VCBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBSMono"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoReten:
    QBCMonoReten: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag qBCMonoReten"})
    AdRemIBSReten: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag adRemIBSReten"})
    VIBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSMonoReten"})
    AdRemCBSReten: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag adRemCBSReten"})
    VCBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBSMonoReten"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoRet:
    QBCMonoRet: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag qBCMonoRet"})
    AdRemIBSRet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag adRemIBSRet"})
    VIBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSMonoRet"})
    AdRemCBSRet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag adRemCBSRet"})
    VCBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBSMonoRet"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoDif:
    PDifIBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pDifIBS"})
    VIBSMonoDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSMonoDif"})
    PDifCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pDifCBS"})
    VCBSMonoDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBSMonoDif"})

@dataclass(kw_only=True, slots=True)
class TMonofasia:
    GMonoPadrao: TMonofasiaGMonoPadrao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gMonoPadrao,omitempty"})
    GMonoReten: TMonofasiaGMonoReten | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gMonoReten,omitempty"})
    GMonoRet: TMonofasiaGMonoRet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gMonoRet,omitempty"})
    GMonoDif: TMonofasiaGMonoDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gMonoDif,omitempty"})
    VTotIBSMonoItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vTotIBSMonoItem"})
    VTotCBSMonoItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vTotCBSMonoItem"})
TMotNaoLeitura = str
TMotSubAG = str
TMotivo = str
TNF = str

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgIde:
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cUF"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpAmb"})
    Mod: TModNFAg = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag mod"})
    Serie: TSerie = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag serie"})
    NNF: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag nNF"})
    CNF: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cNF"})
    CDV: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cDV"})
    DhEmi: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag dhEmi"})
    TpEmis: TtpEmis = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpEmis"})
    NSiteAutoriz: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag nSiteAutoriz"})
    CMunFG: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cMunFG"})
    FinNFAg: TFinNFAg = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag finNFAg"})
    TpFat: TFatNFAg = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpFat"})
    VerProc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag verProc"})
    DhCont: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag dhCont,omitempty"})
    XJust: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag xJust,omitempty"})
    GCompraGov: TCompraGovReduzido | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gCompraGov,omitempty"})
    TpPagAnt: TPagAnt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpPagAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgEmit:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CNPJ"})
    IE: TIe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag IE,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag xNome"})
    XFant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag xFant,omitempty"})
    EnderEmit: TEndeEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag enderEmit"})
    ISUFEmit: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag ISUFEmit,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgDest:
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag xNome"})
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag CPF,omitempty"})
    IDOutros: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag idOutros,omitempty"})
    IE: TIeDest | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag IE,omitempty"})
    IM: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag IM,omitempty"})
    CNIS: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag cNIS,omitempty"})
    NB: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag NB,omitempty"})
    XNomeAdicional: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag xNomeAdicional,omitempty"})
    EnderDest: TEndeEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag enderDest"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgLigacao:
    IDLigacao: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag idLigacao"})
    IDCodCliente: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag idCodCliente,omitempty"})
    TpLigacao: TLigacao = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpLigacao"})
    LatGPS: TLatitude = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag latGPS"})
    LongGPS: TLongitude = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag longGPS"})
    CodRoteiroLeitura: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag codRoteiroLeitura,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgGSub:
    ChNFAg: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag chNFAg"})
    MotSub: TMotSubAG = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag motSub"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgGMed:
    NMed: str = field(metadata={"xml": "nMed,attr"})
    IDMedidor: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag idMedidor"})
    DMedAnt: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag dMedAnt"})
    DMedAtu: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag dMedAtu"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgGFatConjunto:
    ChNFAgFat: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag chNFAgFat"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgDetGTarif:
    DIniTarif: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag dIniTarif"})
    DFimTarif: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag dFimTarif,omitempty"})
    NAto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag nAto"})
    AnoAto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag anoAto"})
    TpFaixaCons: TFaixa | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpFaixaCons,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgDetProdGMedicao:
    NMed: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag nMed"})
    GMedida: TMedidaAG | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gMedida,omitempty"})
    TpMotNaoLeitura: TMotNaoLeitura | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpMotNaoLeitura,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgDetProdGPagAntecipado:
    ChDFePagAnt: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag chDFePagAnt"})
    NItemPagAnt: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag nItemPagAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgDetProd:
    IndOrigemQtd: TOrigemQtdAG = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag indOrigemQtd"})
    GMedicao: TNFAgInfNFAgDetProdGMedicao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gMedicao,omitempty"})
    CProd: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cProd"})
    XProd: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag xProd"})
    CClass: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cClass"})
    TpCategoria: TCategAG | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpCategoria,omitempty"})
    XCategoria: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag xCategoria,omitempty"})
    QEconomias: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag qEconomias,omitempty"})
    UMed: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag uMed"})
    QFaturada: TDec11001104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag qFaturada"})
    VItem: TDec13021310 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vItem"})
    FatorPoluicao: TDec11001104 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag fatorPoluicao,omitempty"})
    VProd: TDec13021310 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vProd"})
    VItemLiq: TDec13021310 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag vItemLiq,omitempty"})
    VProdLiq: TDec13021310 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag vProdLiq,omitempty"})
    IndDevolucao: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag indDevolucao,omitempty"})
    GPagAntecipado: TNFAgInfNFAgDetProdGPagAntecipado | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gPagAntecipado,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgDetImpostoPIS:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CST"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vBC"})
    PPIS: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pPIS"})
    VPIS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vPIS"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgDetImpostoCOFINS:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CST"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vBC"})
    PCOFINS: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pCOFINS"})
    VCOFINS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCOFINS"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgDetImpostoRetTrib:
    VRetPIS: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vRetPIS"})
    VRetCOFINS: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vRetCofins"})
    VRetCSLL: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vRetCSLL"})
    VIRRF: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIRRF"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgDetImpostoTFS:
    VBCTFS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vBCTFS"})
    PTFS: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pTFS"})
    VTFS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vTFS"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgDetImpostoTFU:
    VBCTFU: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vBCTFU"})
    PTFU: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pTFU"})
    VTFU: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vTFU"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgDetImposto:
    IBSCBS: TTribNFAg = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag IBSCBS"})
    PIS: TNFAgInfNFAgDetImpostoPIS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag PIS,omitempty"})
    COFINS: TNFAgInfNFAgDetImpostoCOFINS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag COFINS,omitempty"})
    RetTrib: TNFAgInfNFAgDetImpostoRetTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag retTrib,omitempty"})
    TFS: TNFAgInfNFAgDetImpostoTFS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag TFS,omitempty"})
    TFU: TNFAgInfNFAgDetImpostoTFU | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag TFU,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgDetGProcRefGIBSCBS:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vBC"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSUF"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSMun"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBS"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgDetGProcRefGProc:
    TpProc: TProcessoAG = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpProc"})
    NProcesso: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag nProcesso"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgDetGProcRef:
    VItem: TDec13021310 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vItem"})
    QFaturada: TDec11001104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag qFaturada"})
    VProd: TDec13021310 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vProd"})
    IndDevolucao: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag indDevolucao,omitempty"})
    GIBSCBS: TNFAgInfNFAgDetGProcRefGIBSCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty"})
    GProc: list[TNFAgInfNFAgDetGProcRefGProc] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag gProc,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgDetGAgregadora:
    CClass: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cClass"})
    VTotDFe: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vTotDFe"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgDet:
    NItem: str = field(metadata={"xml": "nItem,attr"})
    ChNFAgAnt: TChDFe | None = field(default=None, metadata={"xml": "chNFAgAnt,attr,omitempty"})
    NItemAnt: str | None = field(default=None, metadata={"xml": "nItemAnt,attr,omitempty"})
    GTarif: list[TNFAgInfNFAgDetGTarif] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag gTarif,omitempty"})
    Prod: TNFAgInfNFAgDetProd | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag prod,omitempty"})
    Imposto: TNFAgInfNFAgDetImposto | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag imposto,omitempty"})
    GProcRef: TNFAgInfNFAgDetGProcRef | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gProcRef,omitempty"})
    InfAdProd: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag infAdProd,omitempty"})
    GAgregadora: TNFAgInfNFAgDetGAgregadora | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gAgregadora,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgTotalVRetTribTot:
    VRetPIS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vRetPIS"})
    VRetCOFINS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vRetCofins"})
    VRetCSLL: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vRetCSLL"})
    VIRRF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIRRF"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgTotal:
    VProd: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vProd"})
    VProdLiq: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag vProdLiq,omitempty"})
    VRetTribTot: TNFAgInfNFAgTotalVRetTribTot = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vRetTribTot"})
    VCOFINS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCOFINS"})
    VPIS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vPIS"})
    VTFS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vTFS"})
    VTFU: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vTFU"})
    VNF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vNF"})
    IBSCBSTot: TIBSCBSTot = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag IBSCBSTot"})
    VTotDFe: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vTotDFe"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgPgtoVinc:
    Pgto: list[TPagamentoRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pgto,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgGFatGPIX:
    URLQRCodePIX: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag urlQRCodePIX"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgGFat:
    CompetFat: TCompet = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CompetFat"})
    DVencFat: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag dVencFat"})
    DApresFat: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag dApresFat,omitempty"})
    DProxLeitura: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag dProxLeitura"})
    NFat: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag nFat,omitempty"})
    CodBarras: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag codBarras"})
    CodDebAuto: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag codDebAuto,omitempty"})
    CodBanco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag codBanco,omitempty"})
    CodAgencia: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag codAgencia,omitempty"})
    EnderCorresp: TEndeEmi | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag enderCorresp,omitempty"})
    GPIX: TNFAgInfNFAgGFatGPIX | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gPIX,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgGAgenciaGHistConsGCons:
    CompetFat: TCompet = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CompetFat"})
    UMed: TUMedAG = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag uMed"})
    QtdDias: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag qtdDias"})
    MedDiaria: TDec13021304 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag medDiaria,omitempty"})
    Consumo: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag consumo,omitempty"})
    VolFat: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag volFat"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgGAgenciaGHistCons:
    XHistorico: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag xHistorico"})
    GCons: list[TNFAgInfNFAgGAgenciaGHistConsGCons] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag gCons,omitempty"})
    MedMensal: TDec13021304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag medMensal"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgGAgencia:
    Econ: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag econ,omitempty"})
    EconAcumulada: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag econAcumulada,omitempty"})
    SPrestador: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag sPrestador,omitempty"})
    DEmissSelo: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag dEmissSelo,omitempty"})
    SRegulador: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag sRegulador,omitempty"})
    NAgenciaAtend: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag nAgenciaAtend"})
    EnderAgenciaAtend: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag enderAgenciaAtend"})
    GHistCons: list[TNFAgInfNFAgGAgenciaGHistCons] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag gHistCons,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgGQualiAguaGAnalise:
    XItemAnalisado: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag xItemAnalisado"})
    NAmostraMinima: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag nAmostraMinima,omitempty"})
    NAmostraAnalisada: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag nAmostraAnalisada,omitempty"})
    NAmostraFPadrao: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag nAmostraFPadrao,omitempty"})
    NAmostraDPadrao: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag nAmostraDPadrao,omitempty"})
    NMediaMensal: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag nMediaMensal,omitempty"})
    XValorReferencia: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag xValorReferencia,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgGQualiAgua:
    CompetAnalise: TCompet = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CompetAnalise"})
    GAnalise: list[TNFAgInfNFAgGQualiAguaGAnalise] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag gAnalise,omitempty"})
    Conclusao: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag Conclusao,omitempty"})
    CProcesso: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag cProcesso,omitempty"})
    SistemaAbast: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag SistemaAbast,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgAutXML:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag CPF,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgInfAdic:
    InfAdFisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag infAdFisco,omitempty"})
    InfCpl: list[str] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag infCpl,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgInfPAA:
    CNPJPAA: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CNPJPAA"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAg:
    Versao: TVerNFAg = field(metadata={"xml": "versao,attr"})
    ID: str = field(metadata={"xml": "Id,attr"})
    Ide: TNFAgInfNFAgIde = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag ide"})
    Emit: TNFAgInfNFAgEmit = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag emit"})
    Dest: TNFAgInfNFAgDest = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag dest"})
    Ligacao: TNFAgInfNFAgLigacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag ligacao,omitempty"})
    GSub: TNFAgInfNFAgGSub | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gSub,omitempty"})
    GMed: list[TNFAgInfNFAgGMed] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag gMed,omitempty"})
    GFatConjunto: TNFAgInfNFAgGFatConjunto | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gFatConjunto,omitempty"})
    Det: list[TNFAgInfNFAgDet] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag det,omitempty"})
    Total: TNFAgInfNFAgTotal = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag total"})
    PgtoVinc: TNFAgInfNFAgPgtoVinc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag pgtoVinc,omitempty"})
    GFat: TNFAgInfNFAgGFat | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gFat,omitempty"})
    GAgencia: TNFAgInfNFAgGAgencia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gAgencia,omitempty"})
    GQualiAgua: TNFAgInfNFAgGQualiAgua | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gQualiAgua,omitempty"})
    AutXML: list[TNFAgInfNFAgAutXML] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag autXML,omitempty"})
    InfAdic: TNFAgInfNFAgInfAdic | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag infAdic,omitempty"})
    InfPAA: TNFAgInfNFAgInfPAA | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag infPAA,omitempty"})
    GRespTec: TRespTec | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gRespTec,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFAgInfNFAgSupl:
    QRCodNFAg: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag qrCodNFAg"})

@dataclass(kw_only=True, slots=True)
class TNFAg:
    InfNFAg: TNFAgInfNFAg = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag infNFAg"})
    InfNFAgSupl: TNFAgInfNFAgSupl = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag infNFAgSupl"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
TNSU = str
TOperCompraGov = str
TOrigemQtdAG = str
TPagAnt = str

@dataclass(kw_only=True, slots=True)
class TPagRef:
    RefDFe: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag refDFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TPagamentoRTC:
    NPag: str = field(metadata={"xml": "nPag,attr"})
    IDTransacao: str = field(metadata={"xml": "idTransacao,attr"})
    TpMeioPgto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpMeioPgto"})
    CNPJReceb: TCNPJRTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CNPJReceb"})
    CNPJBasePSP: TCNPJBaseRTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CNPJBasePSP"})
TPosTarSimples = str
TPosTarifCompleto = str
TProcEmi = str
TProcessoAG = str
TProt = str

@dataclass(kw_only=True, slots=True)
class TProtNFAgInfProt:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag verAplic"})
    ChNFAg: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag chNFAg"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag dhRecbto"})
    NProt: TProt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag nProt,omitempty"})
    DigVal: DigestValueType | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag digVal,omitempty"})
    CStat: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag xMotivo"})

@dataclass(kw_only=True, slots=True)
class TProtNFAgInfFisco:
    CMsg: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cMsg"})
    XMsg: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag xMsg"})

@dataclass(kw_only=True, slots=True)
class TProtNFAg:
    Versao: TVerNFAg = field(metadata={"xml": "versao,attr"})
    InfProt: TProtNFAgInfProt = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag infProt"})
    InfFisco: TProtNFAgInfFisco | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag infFisco,omitempty"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})
TRBSN = str
TRec = str

@dataclass(kw_only=True, slots=True)
class TRed:
    PRedAliq: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pRedAliq"})
    PAliqEfet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pAliqEfet"})

@dataclass(kw_only=True, slots=True)
class TRespTec:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CNPJ"})
    XContato: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag xContato"})
    Email: TEmail = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag email"})
    Fone: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag fone"})
    IDCSRT: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag idCSRT,omitempty"})
    HashCSRT: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag hashCSRT,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetNFAg:
    Versao: TVerNFAg = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpAmb"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cUF"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag xMotivo"})
    ProtNFAg: TProtNFAg | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag protNFAg,omitempty"})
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
    VRBSNTot: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vRBSNTot"})
    VIBSSNTot: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSSNTot,omitempty"})
    VIBSSNtotPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSSNtotPendSusp,omitempty"})
    VCBSSNTot: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBSSNTot,omitempty"})
    VCBSSNtotPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBSSNtotPendSusp,omitempty"})
TTpCredPresIBSZFM = str

@dataclass(kw_only=True, slots=True)
class TTransfCred:
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBS"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBS"})

@dataclass(kw_only=True, slots=True)
class TTribBPe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribCTe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribCompraGov:
    PAliqIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pAliqIBSUF"})
    VTribIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vTribIBSUF"})
    PAliqIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pAliqIBSMun"})
    VTribIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vTribIBSMun"})
    PAliqCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pAliqCBS"})
    VTribCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vTribCBS"})

@dataclass(kw_only=True, slots=True)
class TTribItemSN:
    NItem: str = field(metadata={"xml": "nItem,attr"})
    VRBSNItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vRBSNItem"})
    TpRBSN: TRBSN = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag tpRBSN"})
    PIBSSN: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag pIBSSN,omitempty"})
    VIBSSN: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSSN,omitempty"})
    PCBSSN: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag pCBSSN,omitempty"})
    VCBSSN: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBSSN,omitempty"})
    VIBSPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag vIBSPendSusp,omitempty"})
    VCBSPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag vCBSPendSusp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNF3e:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFAg:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFCe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag indDoacao,omitempty"})
    GIBSCBS: TCIBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty"})
    GIBSCBSMono: TMonofasia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSCBSMono,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFCom:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFGas:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag indDoacao,omitempty"})
    GIBSCBS: TCIBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty"})
    GIBSCBSMono: TMonofasia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gIBSCBSMono,omitempty"})
    GTransfCred: TTransfCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gTransfCred,omitempty"})
    GAjusteCompet: TAjusteCompet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gAjusteCompet,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty"})
    GCredPresOper: TCredPresOper | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gCredPresOper,omitempty"})
    GCredPresIBSZFM: TCredPresIBSZFM | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfag gCredPresIBSZFM,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribRegular:
    CSTReg: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag CSTReg"})
    CClassTribReg: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag cClassTribReg"})
    PAliqEfetRegIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pAliqEfetRegIBSUF"})
    VTribRegIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vTribRegIBSUF"})
    PAliqEfetRegIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pAliqEfetRegIBSMun"})
    VTribRegIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vTribRegIBSMun"})
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag vTribRegCBS"})
TUMedAG = str
TUMedItemAG = str
TUF = str
TUFSemEX = str
TVerAplic = str
TVerNFAg = str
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
class NFAgProcContent:
    Versao: TVerNFAg = field(metadata={"xml": "versao,attr"})
    IpTransmissor: TIPv4 | None = field(default=None, metadata={"xml": "ipTransmissor,attr,omitempty"})
    NPortaCon: str | None = field(default=None, metadata={"xml": "nPortaCon,attr,omitempty"})
    DhConexao: TDateTimeUTC | None = field(default=None, metadata={"xml": "dhConexao,attr,omitempty"})
    NFAg: TNFAg = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag NFAg"})
    ProtNFAg: TProtNFAg = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag protNFAg"})

@dataclass(kw_only=True, slots=True)
class NFAgProc:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfag nfagProc"})
    Content: NFAgProcContent = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
