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
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TALCZFMCBSNFe:
    TpALCZFMCBS: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpALCZFMCBS"})
    NProcSuframa: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe nProcSuframa,omitempty"})
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TAjusteCompet:
    CompetApur: TCompetApur = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe competApur"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBS"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBS"})
TAmb = str

@dataclass(kw_only=True, slots=True)
class TCIBSGIBSUF:
    PIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pIBSUF"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gRed,omitempty"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TCIBSGIBSMun:
    PIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pIBSMun"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gRed,omitempty"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TCIBSGCBS:
    PCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pCBS"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gRed,omitempty"})
    GALCZFMCBS: TALCZFMCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gALCZFMCBS,omitempty"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBS"})

@dataclass(kw_only=True, slots=True)
class TCIBS:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBC"})
    GIBSUF: TCIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSUF"})
    GIBSMun: TCIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBS"})
    GCBS: TCIBSGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gCBS"})
    GTribRegular: TTribRegular | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTribRegular,omitempty"})
    GTribCompraGov: TTribCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTribCompraGov,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGIBSUF:
    PIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pIBSUF"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gRed,omitempty"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGIBSMun:
    PIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pIBSMun"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gRed,omitempty"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGCBS:
    PCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pCBS"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gRed,omitempty"})
    GALCZFMCBS: TALCZFMCBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gALCZFMCBS,omitempty"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBS"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFe:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBC"})
    GIBSUF: TCIBSNFeGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSUF"})
    GIBSMun: TCIBSNFeGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBS"})
    GCBS: TCIBSNFeGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gCBS"})
    GTribRegular: TTribRegular | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTribRegular,omitempty"})
    GTribCompraGov: TTribCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTribCompraGov,omitempty"})
TCOrgaoIBGE = str
TCST = str
TChDFe = str
TChDFeRTC = str
TCNPJ = str
TCNPJBaseRTC = str
TCNPJOpc = str
TCNPJRTC = str
TCodMunIBGE = str
TCodUFIBGE = str
TCodUFIBGEEX = str
TCompetApur = str

@dataclass(kw_only=True, slots=True)
class TCompraGov:
    TpEnteGov: TEnteGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpEnteGov"})
    PRedutor: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pRedutor"})
    TpOperGov: TOperCompraGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpOperGov"})
    RefDFeAnt: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe refDFeAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCompraGovReduzido:
    TpEnteGov: TEnteGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpEnteGov"})
    PRedutor: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pRedutor"})
    TpOperGov: TOperCompraGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpOperGov"})
    RefDFeAnt: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe refDFeAnt,omitempty"})
TCPF = str
TCPFVar = str

@dataclass(kw_only=True, slots=True)
class TCredPres:
    PCredPres: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pCredPres"})
    VCredPres: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCredPres,omitempty"})
    VCredPresCondSus: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCredPresCondSus,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCredPresIBSZFM:
    CompetApur: TCompetApur = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe competApur"})
    TpCredPresIBSZFM: TTpCredPresIBSZFM = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpCredPresIBSZFM"})
    VCredPresIBSZFM: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCredPresIBSZFM"})

@dataclass(kw_only=True, slots=True)
class TCredPresOper:
    VBCCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBCCredPres"})
    CCredPres: TcCredPres = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cCredPres"})
    GIBSCredPres: TCredPres | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCredPres,omitempty"})
    GCBSCredPres: TCredPres | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gCBSCredPres,omitempty"})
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
    PDevTrib: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe pDevTrib,omitempty"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDevTrib"})

@dataclass(kw_only=True, slots=True)
class TDif:
    PDif: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pDif"})
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDif"})
TEnteGov = str

@dataclass(kw_only=True, slots=True)
class TEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TEventoInfEventoDetEvento:
    VersaoEvento: str = field(metadata={"xml": "versaoEvento,attr"})
    Any: list[RawElement] = field(metadata={"xml": ",any"})

@dataclass(kw_only=True, slots=True)
class TEventoInfEvento:
    ID: str = field(metadata={"xml": "Id,attr"})
    COrgao: TCOrgaoIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cOrgao"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpAmb"})
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNPJ"})
    ChBPe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe chBPe"})
    DhEvento: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe dhEvento"})
    TpEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpEvento"})
    NSeqEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe nSeqEvento"})
    DetEvento: TEventoInfEventoDetEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe detEvento"})

@dataclass(kw_only=True, slots=True)
class TEvento:
    Versao: TVerEvento = field(metadata={"xml": "versao,attr"})
    InfEvento: TEventoInfEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe infEvento"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBSGIBSUF:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDevTrib"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBSGIBSMun:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDevTrib"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBS:
    GIBSUF: TIBSCBSMonoTotGIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSUF"})
    GIBSMun: TIBSCBSMonoTotGIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBS"})
    VCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCredPres"})
    VCredPresCondSus: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCredPresCondSus"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGCBS:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDevTrib"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBS"})
    VCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCredPres"})
    VCredPresCondSus: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCredPresCondSus"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGMono:
    VIBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMono"})
    VCBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSMono"})
    VIBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMonoReten"})
    VCBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSMonoReten"})
    VIBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMonoRet"})
    VCBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSMonoRet"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTot:
    VBCIBSCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBCIBSCBS"})
    GIBS: TIBSCBSMonoTotGIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBS,omitempty"})
    GCBS: TIBSCBSMonoTotGCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gCBS,omitempty"})
    GMono: TIBSCBSMonoTotGMono | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gMono,omitempty"})
    GEstornoCred: TIBSCBSMonoTotGEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBSGIBSUF:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDevTrib"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBSGIBSMun:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDevTrib"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBS:
    GIBSUF: TIBSCBSTotGIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSUF"})
    GIBSMun: TIBSCBSTotGIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBS"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGCBS:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDevTrib"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBS"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGTribSN:
    VIBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSSN"})
    VCBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSSN"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTot:
    VBCIBSCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBCIBSCBS"})
    GIBS: TIBSCBSTotGIBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBS"})
    GCBS: TIBSCBSTotGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gCBS"})
    GTribSN: TIBSCBSTotGTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTribSN,omitempty"})
    GEstornoCred: TIBSCBSTotGEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty"})
TIPv4 = str

@dataclass(kw_only=True, slots=True)
class TIS:
    CSTIS: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CSTIS"})
    CClassTribIS: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTribIS"})
    VBCIS: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBCIS,omitempty"})
    PIS: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe pIS,omitempty"})
    AdRemIS: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe adRemIS,omitempty"})
    UTrib: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe uTrib,omitempty"})
    QTrib: TDec1104OpRTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe qTrib,omitempty"})
    VIS: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIS,omitempty"})

@dataclass(kw_only=True, slots=True)
class TISTot:
    VIS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIS"})
TIe = str
TIeDest = str
TIndDoacao = str
TJust = str
TLatitude = str
TLongitude = str
TMed = str
TModBPe = str

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoPadrao:
    QBCMono: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe qBCMono"})
    AdRemIBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe adRemIBS"})
    AdRemCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe adRemCBS"})
    VIBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMono"})
    VCBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSMono"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoReten:
    QBCMonoReten: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe qBCMonoReten"})
    AdRemIBSReten: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe adRemIBSReten"})
    VIBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMonoReten"})
    AdRemCBSReten: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe adRemCBSReten"})
    VCBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSMonoReten"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoRet:
    QBCMonoRet: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe qBCMonoRet"})
    AdRemIBSRet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe adRemIBSRet"})
    VIBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMonoRet"})
    AdRemCBSRet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe adRemCBSRet"})
    VCBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSMonoRet"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoDif:
    PDifIBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pDifIBS"})
    VIBSMonoDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMonoDif"})
    PDifCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pDifCBS"})
    VCBSMonoDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSMonoDif"})

@dataclass(kw_only=True, slots=True)
class TMonofasia:
    GMonoPadrao: TMonofasiaGMonoPadrao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gMonoPadrao,omitempty"})
    GMonoReten: TMonofasiaGMonoReten | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gMonoReten,omitempty"})
    GMonoRet: TMonofasiaGMonoRet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gMonoRet,omitempty"})
    GMonoDif: TMonofasiaGMonoDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gMonoDif,omitempty"})
    VTotIBSMonoItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTotIBSMonoItem"})
    VTotCBSMonoItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTotCBSMonoItem"})
TMotivo = str
TNF = str
TNSU = str
TOperCompraGov = str

@dataclass(kw_only=True, slots=True)
class TPagRef:
    RefDFe: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe refDFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TPagamentoRTC:
    NPag: str = field(metadata={"xml": "nPag,attr"})
    IDTransacao: str = field(metadata={"xml": "idTransacao,attr"})
    TpMeioPgto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpMeioPgto"})
    CNPJReceb: TCNPJRTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNPJReceb"})
    CNPJBasePSP: TCNPJBaseRTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNPJBasePSP"})
TPlaca = str

@dataclass(kw_only=True, slots=True)
class TProcEvento:
    Versao: TVerEvento = field(metadata={"xml": "versao,attr"})
    IpTransmissor: TIPv4 | None = field(default=None, metadata={"xml": "ipTransmissor,attr,omitempty"})
    NPortaCon: str | None = field(default=None, metadata={"xml": "nPortaCon,attr,omitempty"})
    DhConexao: TDateTimeUTC | None = field(default=None, metadata={"xml": "dhConexao,attr,omitempty"})
    EventoBPe: TEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe eventoBPe"})
    RetEventoBPe: TRetEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe retEventoBPe"})
TProt = str
TRBSN = str
TRec = str

@dataclass(kw_only=True, slots=True)
class TRed:
    PRedAliq: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pRedAliq"})
    PAliqEfet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pAliqEfet"})
TRegimeIBSCBS = str

@dataclass(kw_only=True, slots=True)
class TRetEventoInfEvento:
    ID: str | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe verAplic"})
    COrgao: TCOrgaoIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cOrgao"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xMotivo"})
    ChBPe: TChDFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe chBPe,omitempty"})
    TpEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpEvento,omitempty"})
    XEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe xEvento,omitempty"})
    NSeqEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe nSeqEvento,omitempty"})
    DhRegEvento: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe dhRegEvento,omitempty"})
    NProt: TProt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe nProt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetEvento:
    Versao: str = field(metadata={"xml": "versao,attr"})
    InfEvento: TRetEventoInfEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe infEvento"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})
TSegCodBarra = str
TSerie = str
TServ = str
TStat = str
TString = str
TStringRTC = str

@dataclass(kw_only=True, slots=True)
class TTotalSN:
    VRBSNTot: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vRBSNTot"})
    VIBSSNTot: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSSNTot,omitempty"})
    VIBSSNtotPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSSNtotPendSusp,omitempty"})
    VCBSSNTot: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSSNTot,omitempty"})
    VCBSSNtotPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSSNtotPendSusp,omitempty"})
TTpCredPresIBSZFM = str

@dataclass(kw_only=True, slots=True)
class TTransfCred:
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBS"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBS"})

@dataclass(kw_only=True, slots=True)
class TTribBPe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty"})
    GTribSN: TTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTribSN,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribCTe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty"})
    GTribSN: TTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTribSN,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribCompraGov:
    PAliqIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pAliqIBSUF"})
    VTribIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTribIBSUF"})
    PAliqIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pAliqIBSMun"})
    VTribIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTribIBSMun"})
    PAliqCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pAliqCBS"})
    VTribCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTribCBS"})

@dataclass(kw_only=True, slots=True)
class TTribItemSN:
    NItem: str = field(metadata={"xml": "nItem,attr"})
    VRBSNItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vRBSNItem"})
    TpRBSN: TRBSN = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpRBSN"})
    PIBSSN: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe pIBSSN,omitempty"})
    VIBSSN: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSSN,omitempty"})
    PCBSSN: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe pCBSSN,omitempty"})
    VCBSSN: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSSN,omitempty"})
    VIBSPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSPendSusp,omitempty"})
    VCBSPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSPendSusp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNF3e:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFAg:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty"})
    GTribSN: TTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTribSN,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFCe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe indDoacao,omitempty"})
    GIBSCBS: TCIBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty"})
    GIBSCBSMono: TMonofasia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBSMono,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFCom:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty"})
    GTribSN: TTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTribSN,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFGas:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe indDoacao,omitempty"})
    GIBSCBS: TCIBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty"})
    GIBSCBSMono: TMonofasia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBSMono,omitempty"})
    GTransfCred: TTransfCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTransfCred,omitempty"})
    GAjusteCompet: TAjusteCompet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gAjusteCompet,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty"})
    GCredPresOper: TCredPresOper | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gCredPresOper,omitempty"})
    GCredPresIBSZFM: TCredPresIBSZFM | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gCredPresIBSZFM,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribRegular:
    CSTReg: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CSTReg"})
    CClassTribReg: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTribReg"})
    PAliqEfetRegIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pAliqEfetRegIBSUF"})
    VTribRegIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTribRegIBSUF"})
    PAliqEfetRegIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pAliqEfetRegIBSMun"})
    VTribRegIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTribRegIBSMun"})
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TTribSNGIBSSN:
    PIBSSN: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pIBSSN"})
    VIBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSSN"})

@dataclass(kw_only=True, slots=True)
class TTribSNGCBSSN:
    PCBSSN: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pCBSSN"})
    VCBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSSN"})

@dataclass(kw_only=True, slots=True)
class TTribSN:
    GIBSSN: TTribSNGIBSSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSSN,omitempty"})
    GCBSSN: TTribSNGCBSSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gCBSSN,omitempty"})
TUF = str
TUFSemEX = str
TVerAplic = str
TVerEvento = str
Tano = str
TcClassTrib = str
TcCredPres = str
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
class EvExcessoBagagemContent:
    DescEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe descEvento"})
    NProt: TProt = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe nProt"})
    QBagagem: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe qBagagem"})
    VTotBag: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTotBag"})
    IBSCBS: TTribBPe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe IBSCBS,omitempty"})
    VTotDFe: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTotDFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class EvExcessoBagagem:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe evExcessoBagagem"})
    Content: EvExcessoBagagemContent = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
