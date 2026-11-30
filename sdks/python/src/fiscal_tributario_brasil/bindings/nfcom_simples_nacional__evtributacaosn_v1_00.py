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
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TALCZFMCBSNFe:
    TpALCZFMCBS: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpALCZFMCBS"})
    NProcSuframa: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom nProcSuframa,omitempty"})
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TAjusteCompet:
    CompetApur: TCompetApur = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom competApur"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBS"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBS"})
TAmb = str

@dataclass(kw_only=True, slots=True)
class TCIBSGIBSUF:
    PIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pIBSUF"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gRed,omitempty"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TCIBSGIBSMun:
    PIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pIBSMun"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gRed,omitempty"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TCIBSGCBS:
    PCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pCBS"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gRed,omitempty"})
    GALCZFMCBS: TALCZFMCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gALCZFMCBS,omitempty"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBS"})

@dataclass(kw_only=True, slots=True)
class TCIBS:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vBC"})
    GIBSUF: TCIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSUF"})
    GIBSMun: TCIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBS"})
    GCBS: TCIBSGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gCBS"})
    GTribRegular: TTribRegular | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gTribRegular,omitempty"})
    GTribCompraGov: TTribCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gTribCompraGov,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGIBSUF:
    PIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pIBSUF"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gRed,omitempty"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGIBSMun:
    PIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pIBSMun"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gRed,omitempty"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGCBS:
    PCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pCBS"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gRed,omitempty"})
    GALCZFMCBS: TALCZFMCBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gALCZFMCBS,omitempty"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBS"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFe:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vBC"})
    GIBSUF: TCIBSNFeGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSUF"})
    GIBSMun: TCIBSNFeGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBS"})
    GCBS: TCIBSNFeGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gCBS"})
    GTribRegular: TTribRegular | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gTribRegular,omitempty"})
    GTribCompraGov: TTribCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gTribCompraGov,omitempty"})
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
    TpEnteGov: TEnteGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpEnteGov"})
    PRedutor: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pRedutor"})
    TpOperGov: TOperCompraGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpOperGov"})
    RefDFeAnt: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom refDFeAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCompraGovReduzido:
    TpEnteGov: TEnteGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpEnteGov"})
    PRedutor: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pRedutor"})
    TpOperGov: TOperCompraGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpOperGov"})
    RefDFeAnt: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom refDFeAnt,omitempty"})
TCPF = str
TCPFVar = str

@dataclass(kw_only=True, slots=True)
class TCredPres:
    PCredPres: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pCredPres"})
    VCredPres: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCredPres,omitempty"})
    VCredPresCondSus: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCredPresCondSus,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCredPresIBSZFM:
    CompetApur: TCompetApur = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom competApur"})
    TpCredPresIBSZFM: TTpCredPresIBSZFM = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpCredPresIBSZFM"})
    VCredPresIBSZFM: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCredPresIBSZFM"})

@dataclass(kw_only=True, slots=True)
class TCredPresOper:
    VBCCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vBCCredPres"})
    CCredPres: TcCredPres = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cCredPres"})
    GIBSCredPres: TCredPres | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSCredPres,omitempty"})
    GCBSCredPres: TCredPres | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gCBSCredPres,omitempty"})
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

@dataclass(kw_only=True, slots=True)
class TDevTrib:
    PDevTrib: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pDevTrib,omitempty"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vDevTrib"})

@dataclass(kw_only=True, slots=True)
class TDif:
    PDif: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pDif"})
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vDif"})
TEnteGov = str

@dataclass(kw_only=True, slots=True)
class TEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TEventoInfEventoDetEvento:
    VersaoEvento: str = field(metadata={"xml": "versaoEvento,attr"})
    Any: list[RawElement] = field(metadata={"xml": ",any"})

@dataclass(kw_only=True, slots=True)
class TEventoInfEvento:
    ID: str = field(metadata={"xml": "Id,attr"})
    COrgao: TCOrgaoIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cOrgao"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpAmb"})
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CNPJ"})
    ChNFCom: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom chNFCom"})
    DhEvento: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom dhEvento"})
    TpEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpEvento"})
    NSeqEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom nSeqEvento"})
    DetEvento: TEventoInfEventoDetEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom detEvento"})

@dataclass(kw_only=True, slots=True)
class TEvento:
    Versao: TVerEvento = field(metadata={"xml": "versao,attr"})
    InfEvento: TEventoInfEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom infEvento"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBSGIBSUF:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vDevTrib"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBSGIBSMun:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vDevTrib"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBS:
    GIBSUF: TIBSCBSMonoTotGIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSUF"})
    GIBSMun: TIBSCBSMonoTotGIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBS"})
    VCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCredPres"})
    VCredPresCondSus: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCredPresCondSus"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGCBS:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vDevTrib"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBS"})
    VCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCredPres"})
    VCredPresCondSus: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCredPresCondSus"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGMono:
    VIBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSMono"})
    VCBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBSMono"})
    VIBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSMonoReten"})
    VCBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBSMonoReten"})
    VIBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSMonoRet"})
    VCBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBSMonoRet"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTot:
    VBCIBSCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vBCIBSCBS"})
    GIBS: TIBSCBSMonoTotGIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBS,omitempty"})
    GCBS: TIBSCBSMonoTotGCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gCBS,omitempty"})
    GMono: TIBSCBSMonoTotGMono | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gMono,omitempty"})
    GEstornoCred: TIBSCBSMonoTotGEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBSGIBSUF:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vDevTrib"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBSGIBSMun:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vDevTrib"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBS:
    GIBSUF: TIBSCBSTotGIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSUF"})
    GIBSMun: TIBSCBSTotGIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBS"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGCBS:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vDevTrib"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBS"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGTribSN:
    VIBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSSN"})
    VCBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBSSN"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTot:
    VBCIBSCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vBCIBSCBS"})
    GIBS: TIBSCBSTotGIBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBS"})
    GCBS: TIBSCBSTotGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gCBS"})
    GTribSN: TIBSCBSTotGTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty"})
    GEstornoCred: TIBSCBSTotGEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty"})
TIPv4 = str

@dataclass(kw_only=True, slots=True)
class TIS:
    CSTIS: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CSTIS"})
    CClassTribIS: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cClassTribIS"})
    VBCIS: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vBCIS,omitempty"})
    PIS: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pIS,omitempty"})
    AdRemIS: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom adRemIS,omitempty"})
    UTrib: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom uTrib,omitempty"})
    QTrib: TDec1104OpRTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom qTrib,omitempty"})
    VIS: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIS,omitempty"})

@dataclass(kw_only=True, slots=True)
class TISTot:
    VIS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIS"})
TIe = str
TIeDest = str
TIndDoacao = str
TJust = str
TLatitude = str
TLongitude = str
TMed = str
TModNFCom = str

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoPadrao:
    QBCMono: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom qBCMono"})
    AdRemIBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom adRemIBS"})
    AdRemCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom adRemCBS"})
    VIBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSMono"})
    VCBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBSMono"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoReten:
    QBCMonoReten: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom qBCMonoReten"})
    AdRemIBSReten: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom adRemIBSReten"})
    VIBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSMonoReten"})
    AdRemCBSReten: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom adRemCBSReten"})
    VCBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBSMonoReten"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoRet:
    QBCMonoRet: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom qBCMonoRet"})
    AdRemIBSRet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom adRemIBSRet"})
    VIBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSMonoRet"})
    AdRemCBSRet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom adRemCBSRet"})
    VCBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBSMonoRet"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoDif:
    PDifIBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pDifIBS"})
    VIBSMonoDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSMonoDif"})
    PDifCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pDifCBS"})
    VCBSMonoDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBSMonoDif"})

@dataclass(kw_only=True, slots=True)
class TMonofasia:
    GMonoPadrao: TMonofasiaGMonoPadrao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gMonoPadrao,omitempty"})
    GMonoReten: TMonofasiaGMonoReten | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gMonoReten,omitempty"})
    GMonoRet: TMonofasiaGMonoRet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gMonoRet,omitempty"})
    GMonoDif: TMonofasiaGMonoDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gMonoDif,omitempty"})
    VTotIBSMonoItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vTotIBSMonoItem"})
    VTotCBSMonoItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vTotCBSMonoItem"})
TMotivo = str
TNF = str
TNSU = str
TOperCompraGov = str

@dataclass(kw_only=True, slots=True)
class TPagRef:
    RefDFe: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom refDFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TPagamentoRTC:
    NPag: str = field(metadata={"xml": "nPag,attr"})
    IDTransacao: str = field(metadata={"xml": "idTransacao,attr"})
    TpMeioPgto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpMeioPgto"})
    CNPJReceb: TCNPJRTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CNPJReceb"})
    CNPJBasePSP: TCNPJBaseRTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CNPJBasePSP"})

@dataclass(kw_only=True, slots=True)
class TProcEvento:
    Versao: TVerEvento = field(metadata={"xml": "versao,attr"})
    IpTransmissor: TIPv4 | None = field(default=None, metadata={"xml": "ipTransmissor,attr,omitempty"})
    NPortaCon: str | None = field(default=None, metadata={"xml": "nPortaCon,attr,omitempty"})
    DhConexao: TDateTimeUTC | None = field(default=None, metadata={"xml": "dhConexao,attr,omitempty"})
    EventoNFCom: TEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom eventoNFCom"})
    RetEventoNFCom: TRetEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom retEventoNFCom"})
TProt = str
TRBSN = str
TRec = str

@dataclass(kw_only=True, slots=True)
class TRed:
    PRedAliq: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pRedAliq"})
    PAliqEfet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pAliqEfet"})
TRegimeIBSCBS = str

@dataclass(kw_only=True, slots=True)
class TRetEventoInfEvento:
    ID: str | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom verAplic"})
    COrgao: TCOrgaoIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cOrgao"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xMotivo"})
    ChNFCom: TChDFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom chNFCom,omitempty"})
    TpEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpEvento,omitempty"})
    XEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xEvento,omitempty"})
    NSeqEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom nSeqEvento,omitempty"})
    DhRegEvento: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom dhRegEvento,omitempty"})
    NProt: TProt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom nProt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetEvento:
    Versao: str = field(metadata={"xml": "versao,attr"})
    InfEvento: TRetEventoInfEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom infEvento"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})
TSegCodBarra = str
TSerie = str
TServ = str
TStat = str
TString = str
TStringRTC = str

@dataclass(kw_only=True, slots=True)
class TTotalSN:
    VRBSNTot: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vRBSNTot"})
    VIBSSNTot: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSSNTot,omitempty"})
    VIBSSNtotPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSSNtotPendSusp,omitempty"})
    VCBSSNTot: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBSSNTot,omitempty"})
    VCBSSNtotPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBSSNtotPendSusp,omitempty"})
TTpCredPresIBSZFM = str

@dataclass(kw_only=True, slots=True)
class TTransfCred:
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBS"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBS"})

@dataclass(kw_only=True, slots=True)
class TTribBPe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty"})
    GTribSN: TTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribCTe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty"})
    GTribSN: TTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribCompraGov:
    PAliqIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pAliqIBSUF"})
    VTribIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vTribIBSUF"})
    PAliqIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pAliqIBSMun"})
    VTribIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vTribIBSMun"})
    PAliqCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pAliqCBS"})
    VTribCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vTribCBS"})

@dataclass(kw_only=True, slots=True)
class TTribItemSN:
    NItem: str = field(metadata={"xml": "nItem,attr"})
    VRBSNItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vRBSNItem"})
    TpRBSN: TRBSN = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpRBSN"})
    PIBSSN: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pIBSSN,omitempty"})
    VIBSSN: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSSN,omitempty"})
    PCBSSN: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pCBSSN,omitempty"})
    VCBSSN: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBSSN,omitempty"})
    VIBSPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSPendSusp,omitempty"})
    VCBSPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBSPendSusp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNF3e:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFAg:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty"})
    GTribSN: TTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFCe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty"})
    GIBSCBS: TCIBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty"})
    GIBSCBSMono: TMonofasia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSCBSMono,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFCom:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty"})
    GTribSN: TTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFGas:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty"})
    GIBSCBS: TCIBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty"})
    GIBSCBSMono: TMonofasia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSCBSMono,omitempty"})
    GTransfCred: TTransfCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gTransfCred,omitempty"})
    GAjusteCompet: TAjusteCompet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gAjusteCompet,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty"})
    GCredPresOper: TCredPresOper | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gCredPresOper,omitempty"})
    GCredPresIBSZFM: TCredPresIBSZFM | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gCredPresIBSZFM,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribRegular:
    CSTReg: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CSTReg"})
    CClassTribReg: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cClassTribReg"})
    PAliqEfetRegIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pAliqEfetRegIBSUF"})
    VTribRegIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vTribRegIBSUF"})
    PAliqEfetRegIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pAliqEfetRegIBSMun"})
    VTribRegIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vTribRegIBSMun"})
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TTribSNGIBSSN:
    PIBSSN: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pIBSSN"})
    VIBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSSN"})

@dataclass(kw_only=True, slots=True)
class TTribSNGCBSSN:
    PCBSSN: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pCBSSN"})
    VCBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBSSN"})

@dataclass(kw_only=True, slots=True)
class TTribSN:
    GIBSSN: TTribSNGIBSSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSSN,omitempty"})
    GCBSSN: TTribSNGCBSSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gCBSSN,omitempty"})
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
class EvTributacaoSNContent:
    DescEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom descEvento"})
    NProt: TProt = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom nProt"})
    GTribItemSN: list[TTribItemSN] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gTribItemSN,omitempty"})
    GTotalSN: TTotalSN = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gTotalSN"})

@dataclass(kw_only=True, slots=True)
class EvTributacaoSN:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom evTributacaoSN"})
    Content: EvTributacaoSNContent = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
