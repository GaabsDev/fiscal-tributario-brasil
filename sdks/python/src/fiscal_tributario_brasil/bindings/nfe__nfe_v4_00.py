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
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TALCZFMCBSNFe:
    TpALCZFMCBS: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpALCZFMCBS"})
    NProcSuframa: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe nProcSuframa,omitempty"})
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TAjusteCompet:
    CompetApur: TCompetApur = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe competApur"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBS"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBS"})
TAmb = str

@dataclass(kw_only=True, slots=True)
class TCIBSGIBSUF:
    PIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pIBSUF"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gRed,omitempty"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TCIBSGIBSMun:
    PIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pIBSMun"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gRed,omitempty"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TCIBSGCBS:
    PCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pCBS"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gRed,omitempty"})
    GALCZFMCBS: TALCZFMCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gALCZFMCBS,omitempty"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBS"})

@dataclass(kw_only=True, slots=True)
class TCIBS:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vBC"})
    GIBSUF: TCIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSUF"})
    GIBSMun: TCIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBS"})
    GCBS: TCIBSGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe gCBS"})
    GTribRegular: TTribRegular | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gTribRegular,omitempty"})
    GTribCompraGov: TTribCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gTribCompraGov,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGIBSUF:
    PIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pIBSUF"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gRed,omitempty"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGIBSMun:
    PIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pIBSMun"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gRed,omitempty"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGCBS:
    PCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pCBS"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gRed,omitempty"})
    GALCZFMCBS: TALCZFMCBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gALCZFMCBS,omitempty"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBS"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFe:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vBC"})
    GIBSUF: TCIBSNFeGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSUF"})
    GIBSMun: TCIBSNFeGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBS"})
    GCBS: TCIBSNFeGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe gCBS"})
    GTribRegular: TTribRegular | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gTribRegular,omitempty"})
    GTribCompraGov: TTribCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gTribCompraGov,omitempty"})
TCListServ = str
TCOrgaoIBGE = str
TCST = str
TChDFeRTC = str
TChNFe = str
TCNPJ = str
TCNPJBaseRTC = str
TCNPJOpc = str
TCNPJRTC = str
TCNPJVar = str
TCodMunIBGE = str
TCodUFIBGE = str
TCompetApur = str

@dataclass(kw_only=True, slots=True)
class TCompraGov:
    TpEnteGov: TEnteGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpEnteGov"})
    PRedutor: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pRedutor"})
    TpOperGov: TOperCompraGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpOperGov"})
    RefDFeAnt: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe refDFeAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCompraGovReduzido:
    TpEnteGov: TEnteGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpEnteGov"})
    PRedutor: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pRedutor"})
    TpOperGov: TOperCompraGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpOperGov"})
    RefDFeAnt: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe refDFeAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TConsReciNFe:
    Versao: TVerNFe = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpAmb"})
    NRec: TRec = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nRec"})
TCPF = str
TCPFVar = str

@dataclass(kw_only=True, slots=True)
class TCredPres:
    PCredPres: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pCredPres"})
    VCredPres: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCredPres,omitempty"})
    VCredPresCondSus: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCredPresCondSus,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCredPresIBSZFM:
    CompetApur: TCompetApur = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe competApur"})
    TpCredPresIBSZFM: TTpCredPresIBSZFM = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpCredPresIBSZFM"})
    VCredPresIBSZFM: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCredPresIBSZFM"})

@dataclass(kw_only=True, slots=True)
class TCredPresOper:
    VBCCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vBCCredPres"})
    CCredPres: TcCredPres = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cCredPres"})
    GIBSCredPres: TCredPres | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSCredPres,omitempty"})
    GCBSCredPres: TCredPres | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gCBSCredPres,omitempty"})
TData = str
TDateTimeUTC = str
TDec1104RTC = str
TDec1302RTC = str
TDec0104v = str
TDec0204v = str
TDec0302Max100 = str
TDec030204RTC = str
TDec0302a04 = str
TDec0302a04Max100 = str
TDec0302a04Opc = str
TDec0304Max100 = str
TDec03v00a04Max100Opc = str
TDec0803v = str
TDec1104 = str
TDec1104OpRTC = str
TDec1104Opc = str
TDec1104v = str
TDec1110v = str
TDec1203 = str
TDec1204 = str
TDec1204Opc = str
TDec1204temperatura = str
TDec1204v = str
TDec1302 = str
TDec1302Opc = str

@dataclass(kw_only=True, slots=True)
class TDevTrib:
    PDevTrib: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe pDevTrib,omitempty"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDevTrib"})

@dataclass(kw_only=True, slots=True)
class TDif:
    PDif: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pDif"})
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDif"})

@dataclass(kw_only=True, slots=True)
class TEnderEmi:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xMun"})
    UF: TUFEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe UF"})
    CEP: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CEP"})
    CPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe cPais,omitempty"})
    XPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xPais,omitempty"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe fone,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEndereco:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xMun"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe UF"})
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CEP,omitempty"})
    CPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe cPais,omitempty"})
    XPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xPais,omitempty"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe fone,omitempty"})
TEnteGov = str

@dataclass(kw_only=True, slots=True)
class TEnviNFe:
    Versao: TVerNFe = field(metadata={"xml": "versao,attr"})
    IDLote: TIDLote = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe idLote"})
    IndSinc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe indSinc"})
    NFe: list[TNFe] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe NFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBSEstCred"})
TFinNFe = str
TGuid = str

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBSGIBSUF:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDevTrib"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBSGIBSMun:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDevTrib"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBS:
    GIBSUF: TIBSCBSMonoTotGIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSUF"})
    GIBSMun: TIBSCBSMonoTotGIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBS"})
    VCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCredPres"})
    VCredPresCondSus: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCredPresCondSus"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGCBS:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDevTrib"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBS"})
    VCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCredPres"})
    VCredPresCondSus: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCredPresCondSus"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGMono:
    VIBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSMono"})
    VCBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBSMono"})
    VIBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSMonoReten"})
    VCBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBSMonoReten"})
    VIBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSMonoRet"})
    VCBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBSMonoRet"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGTribSN:
    VIBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSSN"})
    VCBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBSSN"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTot:
    VBCIBSCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vBCIBSCBS"})
    GIBS: TIBSCBSMonoTotGIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBS,omitempty"})
    GCBS: TIBSCBSMonoTotGCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gCBS,omitempty"})
    GMono: TIBSCBSMonoTotGMono | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gMono,omitempty"})
    GEstornoCred: TIBSCBSMonoTotGEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty"})
    GTribSN: TIBSCBSMonoTotGTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gTribSN,omitempty"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBSGIBSUF:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDevTrib"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBSGIBSMun:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDevTrib"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBS:
    GIBSUF: TIBSCBSTotGIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSUF"})
    GIBSMun: TIBSCBSTotGIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBS"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGCBS:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDevTrib"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBS"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTot:
    VBCIBSCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vBCIBSCBS"})
    GIBS: TIBSCBSTotGIBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBS"})
    GCBS: TIBSCBSTotGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe gCBS"})
    GEstornoCred: TIBSCBSTotGEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TIS:
    CSTIS: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CSTIS"})
    CClassTribIS: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cClassTribIS"})
    VBCIS: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vBCIS,omitempty"})
    PIS: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe pIS,omitempty"})
    AdRemIS: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe adRemIS,omitempty"})
    UTrib: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe uTrib,omitempty"})
    QTrib: TDec1104OpRTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe qTrib,omitempty"})
    VIS: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIS,omitempty"})

@dataclass(kw_only=True, slots=True)
class TISTot:
    VIS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIS"})
TIDLote = str
TIe = str
TIeDest = str
TIeDestNaoIsento = str
TIeST = str
TIndDoacao = str

@dataclass(kw_only=True, slots=True)
class TInfRespTec:
    CNPJ: TCNPJOpc = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJ"})
    XContato: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xContato"})
    Email: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe email"})
    Fone: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe fone"})
    IDCSRT: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe idCSRT,omitempty"})
    HashCSRT: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe hashCSRT,omitempty"})

@dataclass(kw_only=True, slots=True)
class TIPIIPITrib:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CST"})
    VBC: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vBC,omitempty"})
    PIPI: TDec0302a04 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe pIPI,omitempty"})
    QUnid: TDec1204v | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe qUnid,omitempty"})
    VUnid: TDec1104 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vUnid,omitempty"})
    VIPI: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIPI"})

@dataclass(kw_only=True, slots=True)
class TIPIIPINT:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CST"})

@dataclass(kw_only=True, slots=True)
class TIPI:
    CNPJProd: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJProd,omitempty"})
    CSelo: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe cSelo,omitempty"})
    QSelo: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe qSelo,omitempty"})
    CEnq: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cEnq"})
    IPITrib: TIPIIPITrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe IPITrib,omitempty"})
    IPINT: TIPIIPINT | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe IPINT,omitempty"})
TJust = str

@dataclass(kw_only=True, slots=True)
class TLocal:
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CPF,omitempty"})
    XNome: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xNome,omitempty"})
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xMun"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe UF"})
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CEP,omitempty"})
    CPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe cPais,omitempty"})
    XPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xPais,omitempty"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe fone,omitempty"})
    Email: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe email,omitempty"})
    IE: TIe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe IE,omitempty"})
TMed = str
TMod = str

@dataclass(kw_only=True, slots=True)
class TMonofasiaGIBSMonoAdRemGMonoPadrao:
    QBCMono: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe qBCMono"})
    AdRemIBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe adRemIBS"})
    VIBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSMono"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGIBSMonoAdRemGMonoReten:
    QBCMonoReten: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe qBCMonoReten"})
    AdRemIBSReten: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe adRemIBSReten"})
    VIBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSMonoReten"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGIBSMonoAdRemGMonoRet:
    VIBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSMonoRet"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGIBSMonoAdRemGpBioDiferenca:
    QBCBioComb: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe qBCBioComb"})
    VIBSDiferenca: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSDiferenca"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGIBSMonoAdRem:
    GMonoPadrao: TMonofasiaGIBSMonoAdRemGMonoPadrao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gMonoPadrao,omitempty"})
    GMonoReten: TMonofasiaGIBSMonoAdRemGMonoReten | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gMonoReten,omitempty"})
    GMonoRet: TMonofasiaGIBSMonoAdRemGMonoRet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gMonoRet,omitempty"})
    GpBioDiferenca: TMonofasiaGIBSMonoAdRemGpBioDiferenca | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gpBioDiferenca,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGIBSMonoAdValoremGMonoPadrao:
    VBCMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vBCMono"})
    PAliqMonoUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pAliqMonoUF"})
    VIBSMonoUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSMonoUF"})
    PAliqMonoMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pAliqMonoMun"})
    VIBSMonoMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSMonoMun"})
    VIBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSMono"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGIBSMonoAdValoremGMonoReten:
    VBCMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vBCMonoReten"})
    PAliqMonoReten: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pAliqMonoReten"})
    VIBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSMonoReten"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGIBSMonoAdValoremGMonoRet:
    VIBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSMonoRet"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGIBSMonoAdValoremGpBioDiferenca:
    QBCBioComb: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe qBCBioComb"})
    VIBSDiferenca: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSDiferenca"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGIBSMonoAdValorem:
    GMonoPadrao: TMonofasiaGIBSMonoAdValoremGMonoPadrao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gMonoPadrao,omitempty"})
    GMonoReten: TMonofasiaGIBSMonoAdValoremGMonoReten | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gMonoReten,omitempty"})
    GMonoRet: TMonofasiaGIBSMonoAdValoremGMonoRet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gMonoRet,omitempty"})
    GpBioDiferenca: TMonofasiaGIBSMonoAdValoremGpBioDiferenca | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gpBioDiferenca,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGCBSMonoAdRemGMonoPadrao:
    QBCMono: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe qBCMono"})
    AdRemCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe adRemCBS"})
    VCBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBSMono"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGCBSMonoAdRemGMonoReten:
    QBCMonoReten: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe qBCMonoReten"})
    AdRemCBSReten: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe adRemCBSReten"})
    VCBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBSMonoReten"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGCBSMonoAdRemGMonoRet:
    VCBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBSMonoRet"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGCBSMonoAdRemGpBioDiferenca:
    QBCBioComb: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe qBCBioComb"})
    VCBSDiferenca: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBSDiferenca"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGCBSMonoAdRem:
    GMonoPadrao: TMonofasiaGCBSMonoAdRemGMonoPadrao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gMonoPadrao,omitempty"})
    GMonoReten: TMonofasiaGCBSMonoAdRemGMonoReten | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gMonoReten,omitempty"})
    GMonoRet: TMonofasiaGCBSMonoAdRemGMonoRet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gMonoRet,omitempty"})
    GpBioDiferenca: TMonofasiaGCBSMonoAdRemGpBioDiferenca | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gpBioDiferenca,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGCBSMonoAdValoremGMonoPadrao:
    VBCMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vBCMono"})
    PAliqMonoCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pAliqMonoCBS"})
    VCBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBSMono"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGCBSMonoAdValoremGMonoReten:
    VBCMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vBCMonoReten"})
    PAliqMonoReten: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pAliqMonoReten"})
    VCBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBSMonoReten"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGCBSMonoAdValoremGMonoRet:
    VCBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBSMonoRet"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGCBSMonoAdValoremGpBioDiferenca:
    QBCBioComb: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe qBCBioComb"})
    VCBSDiferenca: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBSDiferenca"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGCBSMonoAdValorem:
    GMonoPadrao: TMonofasiaGCBSMonoAdValoremGMonoPadrao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gMonoPadrao,omitempty"})
    GMonoReten: TMonofasiaGCBSMonoAdValoremGMonoReten | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gMonoReten,omitempty"})
    GMonoRet: TMonofasiaGCBSMonoAdValoremGMonoRet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gMonoRet,omitempty"})
    GpBioDiferenca: TMonofasiaGCBSMonoAdValoremGpBioDiferenca | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gpBioDiferenca,omitempty"})

@dataclass(kw_only=True, slots=True)
class TMonofasia:
    GIBSMonoAdRem: TMonofasiaGIBSMonoAdRem | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSMonoAdRem,omitempty"})
    GIBSMonoAdValorem: TMonofasiaGIBSMonoAdValorem | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSMonoAdValorem,omitempty"})
    GCBSMonoAdRem: TMonofasiaGCBSMonoAdRem | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gCBSMonoAdRem,omitempty"})
    GCBSMonoAdValorem: TMonofasiaGCBSMonoAdValorem | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gCBSMonoAdValorem,omitempty"})
    VTotIBSMonoItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vTotIBSMonoItem"})
    VTotCBSMonoItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vTotCBSMonoItem"})
TMotivo = str
TNF = str

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeIdeNFrefRefNF:
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cUF"})
    AAMM: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe AAMM"})
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJ"})
    Mod: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe mod"})
    Serie: TSerie = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe serie"})
    NNF: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nNF"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeIdeNFrefRefNFP:
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cUF"})
    AAMM: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe AAMM"})
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CPF,omitempty"})
    IE: TIeDest = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe IE"})
    Mod: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe mod"})
    Serie: TSerie = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe serie"})
    NNF: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nNF"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeIdeNFrefRefECF:
    Mod: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe mod"})
    NECF: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nECF"})
    NCOO: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nCOO"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeIdeNFref:
    RefNFe: TChNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe refNFe,omitempty"})
    RefNFeSig: TChNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe refNFeSig,omitempty"})
    RefNF: TNFeInfNFeIdeNFrefRefNF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe refNF,omitempty"})
    RefNFP: TNFeInfNFeIdeNFrefRefNFP | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe refNFP,omitempty"})
    RefCTe: TChNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe refCTe,omitempty"})
    RefECF: TNFeInfNFeIdeNFrefRefECF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe refECF,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeIdeGPagAntecipado:
    RefNFe: list[TChNFe] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe refNFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeIde:
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cUF"})
    CNF: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cNF"})
    NatOp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe natOp"})
    Mod: TMod = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe mod"})
    Serie: TSerie = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe serie"})
    NNF: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nNF"})
    DhEmi: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe dhEmi"})
    DhSaiEnt: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe dhSaiEnt,omitempty"})
    DPrevEntrega: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe dPrevEntrega,omitempty"})
    TpNF: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpNF"})
    IDDest: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe idDest"})
    CMunFG: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cMunFG"})
    CMunFGIBS: TCodMunIBGE | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe cMunFGIBS,omitempty"})
    TpImp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpImp"})
    TpEmis: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpEmis"})
    CDV: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cDV"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpAmb"})
    FinNFe: TFinNFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe finNFe"})
    TpNFDebito: TTpNFDebito | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpNFDebito,omitempty"})
    TpNFCredito: TTpNFCredito | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpNFCredito,omitempty"})
    IndFinal: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe indFinal"})
    IndPres: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe indPres"})
    IndIntermed: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe indIntermed,omitempty"})
    CIndOp: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe cIndOp,omitempty"})
    ProcEmi: TProcEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe procEmi"})
    VerProc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe verProc"})
    DhCont: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe dhCont,omitempty"})
    XJust: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xJust,omitempty"})
    NFref: list[TNFeInfNFeIdeNFref] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe NFref,omitempty"})
    GCompraGov: TCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gCompraGov,omitempty"})
    GPagAntecipado: TNFeInfNFeIdeGPagAntecipado | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gPagAntecipado,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeEmit:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CPF,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xNome"})
    XFant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xFant,omitempty"})
    EnderEmit: TEnderEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe enderEmit"})
    IE: TIe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe IE,omitempty"})
    IEST: TIeST | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe IEST,omitempty"})
    IM: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe IM,omitempty"})
    CNAE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNAE,omitempty"})
    CRT: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CRT"})
    TpRegimeIBSCBS: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpRegimeIBSCBS,omitempty"})
    ISUFEmit: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe ISUFEmit,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeAvulsa:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJ"})
    XOrgao: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xOrgao"})
    Matr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe matr"})
    XAgente: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xAgente"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe fone,omitempty"})
    UF: TUFEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe UF"})
    NDAR: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe nDAR,omitempty"})
    DEmi: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe dEmi,omitempty"})
    VDAR: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDAR,omitempty"})
    RepEmi: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe repEmi"})
    DPag: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe dPag,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDest:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CPF,omitempty"})
    IDEstrangeiro: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe idEstrangeiro,omitempty"})
    XNome: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xNome,omitempty"})
    EnderDest: TEndereco | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe enderDest,omitempty"})
    IndIEDest: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe indIEDest"})
    IE: TIeDestNaoIsento | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe IE,omitempty"})
    ISUF: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe ISUF,omitempty"})
    IM: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe IM,omitempty"})
    Email: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeAutXML:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CPF,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetProdGCred:
    CCredPresumido: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cCredPresumido"})
    PCredPresumido: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pCredPresumido"})
    VCredPresumido: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCredPresumido"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetProdDIAdi:
    NAdicao: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe nAdicao,omitempty"})
    NSeqAdic: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nSeqAdic"})
    CFabricante: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cFabricante"})
    VDescDI: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDescDI,omitempty"})
    NDraw: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe nDraw,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetProdDI:
    NDI: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nDI"})
    DDI: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe dDI"})
    XLocDesemb: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xLocDesemb"})
    UFDesemb: TUFEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe UFDesemb"})
    DDesemb: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe dDesemb"})
    TpViaTransp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpViaTransp"})
    VAFRMM: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vAFRMM,omitempty"})
    TpIntermedio: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpIntermedio"})
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CPF,omitempty"})
    UFTerceiro: TUFEmi | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe UFTerceiro,omitempty"})
    CExportador: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cExportador"})
    Adi: list[TNFeInfNFeDetProdDIAdi] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe adi,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetProdDetExportExportInd:
    NRE: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nRE"})
    ChNFe: TChNFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe chNFe"})
    QExport: TDec1104v = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe qExport"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetProdDetExport:
    NDraw: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe nDraw,omitempty"})
    ExportInd: TNFeInfNFeDetProdDetExportExportInd | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe exportInd,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetProdRastro:
    NLote: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nLote"})
    QLote: TDec0803v = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe qLote"})
    DFab: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe dFab"})
    DVal: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe dVal"})
    CAgreg: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe cAgreg,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetProdInfProdNFF:
    CProdFisco: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cProdFisco"})
    COperNFF: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cOperNFF"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetProdInfProdEmb:
    XEmb: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xEmb"})
    QVolEmb: TDec0803v = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe qVolEmb"})
    UEmb: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe uEmb"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetProdVeicProd:
    TpOp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpOp"})
    Chassi: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe chassi"})
    CCor: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cCor"})
    XCor: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xCor"})
    Pot: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pot"})
    Cilin: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cilin"})
    PesoL: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pesoL"})
    PesoB: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pesoB"})
    NSerie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nSerie"})
    TpComb: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpComb"})
    NMotor: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nMotor"})
    CMT: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CMT"})
    Dist: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe dist"})
    AnoMod: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe anoMod"})
    AnoFab: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe anoFab"})
    TpPint: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpPint"})
    TpVeic: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpVeic"})
    EspVeic: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe espVeic"})
    VIN: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe VIN"})
    CondVeic: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe condVeic"})
    CMod: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cMod"})
    CCorDENATRAN: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cCorDENATRAN"})
    Lota: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe lota"})
    TpRest: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpRest"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetProdMed:
    CProdANVISA: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cProdANVISA"})
    XMotivoIsencao: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xMotivoIsencao,omitempty"})
    VPMC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vPMC"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetProdArma:
    TpArma: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpArma"})
    NSerie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nSerie"})
    NCano: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nCano"})
    Descr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe descr"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetProdCombCIDE:
    QBCProd: TDec1204v = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe qBCProd"})
    VAliqProd: TDec1104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vAliqProd"})
    VCIDE: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCIDE"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetProdCombEncerrante:
    NBico: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nBico"})
    NBomba: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe nBomba,omitempty"})
    NTanque: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nTanque"})
    VEncIni: TDec1203 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vEncIni"})
    VEncFin: TDec1203 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vEncFin"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetProdCombOrigComb:
    IndImport: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe indImport"})
    CUFOrig: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cUFOrig"})
    POrig: TDec03v00a04Max100Opc = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pOrig"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetProdComb:
    CProdANP: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cProdANP"})
    DescANP: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe descANP"})
    PGLP: TDec0302a04Max100 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe pGLP,omitempty"})
    PGNn: TDec0302a04Max100 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe pGNn,omitempty"})
    PGNi: TDec0302a04Max100 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe pGNi,omitempty"})
    VPart: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vPart,omitempty"})
    CODIF: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CODIF,omitempty"})
    QTemp: TDec1204temperatura | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe qTemp,omitempty"})
    UFCons: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe UFCons"})
    CIDE: TNFeInfNFeDetProdCombCIDE | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CIDE,omitempty"})
    Encerrante: TNFeInfNFeDetProdCombEncerrante | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe encerrante,omitempty"})
    PBio: TDec03v00a04Max100Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe pBio,omitempty"})
    OrigComb: list[TNFeInfNFeDetProdCombOrigComb] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe origComb,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetProd:
    CProd: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cProd"})
    CEAN: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cEAN"})
    CBarra: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe cBarra,omitempty"})
    XProd: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xProd"})
    NCM: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe NCM"})
    NVE: list[str] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe NVE,omitempty"})
    CEST: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CEST,omitempty"})
    IndEscala: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe indEscala,omitempty"})
    CNPJFab: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJFab,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe cBenef,omitempty"})
    GCred: list[TNFeInfNFeDetProdGCred] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe gCred,omitempty"})
    TpCredPresIBSZFM: TTpCredPresIBSZFM | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpCredPresIBSZFM,omitempty"})
    EXTIPI: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe EXTIPI,omitempty"})
    CFOP: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CFOP"})
    UCom: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe uCom"})
    QCom: TDec1104v = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe qCom"})
    VUnCom: TDec1110v = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vUnCom"})
    VProd: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vProd"})
    VUnComLiq: TDec1110v | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vUnComLiq,omitempty"})
    VProdLiq: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vProdLiq,omitempty"})
    CEANTrib: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cEANTrib"})
    CBarraTrib: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe cBarraTrib,omitempty"})
    UTrib: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe uTrib"})
    QTrib: TDec1104v = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe qTrib"})
    VUnTrib: TDec1110v = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vUnTrib"})
    VFrete: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vFrete,omitempty"})
    VSeg: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vSeg,omitempty"})
    VDesc: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDesc,omitempty"})
    VOutro: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vOutro,omitempty"})
    IndTot: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe indTot"})
    IndBemMovelUsado: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe indBemMovelUsado,omitempty"})
    CAtivSN: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe cAtivSN,omitempty"})
    DI: list[TNFeInfNFeDetProdDI] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe DI,omitempty"})
    DetExport: list[TNFeInfNFeDetProdDetExport] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe detExport,omitempty"})
    XPed: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xPed,omitempty"})
    NItemPed: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe nItemPed,omitempty"})
    NFCI: TGuid | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe nFCI,omitempty"})
    Rastro: list[TNFeInfNFeDetProdRastro] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe rastro,omitempty"})
    InfProdNFF: TNFeInfNFeDetProdInfProdNFF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe infProdNFF,omitempty"})
    InfProdEmb: TNFeInfNFeDetProdInfProdEmb | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe infProdEmb,omitempty"})
    VeicProd: TNFeInfNFeDetProdVeicProd | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe veicProd,omitempty"})
    Med: TNFeInfNFeDetProdMed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe med,omitempty"})
    Arma: list[TNFeInfNFeDetProdArma] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe arma,omitempty"})
    Comb: TNFeInfNFeDetProdComb | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe comb,omitempty"})
    NRECOPI: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe nRECOPI,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetImposto:
    InnerXML: str = field(metadata={"xml": ",innerxml"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetImpostoDevolIPI:
    VIPIDevol: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIPIDevol"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetImpostoDevol:
    PDevol: TDec0302Max100 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pDevol"})
    IPI: TNFeInfNFeDetImpostoDevolIPI = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe IPI"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetObsItemObsCont:
    XCampo: str = field(metadata={"xml": "xCampo,attr"})
    XTexto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xTexto"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetObsItemObsFisco:
    XCampo: str = field(metadata={"xml": "xCampo,attr"})
    XTexto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xTexto"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetObsItem:
    ObsCont: TNFeInfNFeDetObsItemObsCont | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe obsCont,omitempty"})
    ObsFisco: TNFeInfNFeDetObsItemObsFisco | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe obsFisco,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDetDFeReferenciado:
    ChaveAcesso: TChNFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe chaveAcesso"})
    NItem: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe nItem,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeDet:
    NItem: str = field(metadata={"xml": "nItem,attr"})
    Prod: TNFeInfNFeDetProd = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe prod"})
    Imposto: TNFeInfNFeDetImposto = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe imposto"})
    ImpostoDevol: TNFeInfNFeDetImpostoDevol | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe impostoDevol,omitempty"})
    InfAdProd: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe infAdProd,omitempty"})
    ObsItem: TNFeInfNFeDetObsItem | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe obsItem,omitempty"})
    VItem: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vItem,omitempty"})
    DFeReferenciado: TNFeInfNFeDetDFeReferenciado | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe DFeReferenciado,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeTotalICMSTot:
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vBC"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vICMS"})
    VICMSDeson: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vICMSDeson"})
    VFCPUFDest: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vFCPUFDest,omitempty"})
    VICMSUFDest: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vICMSUFDest,omitempty"})
    VICMSUFRemet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vICMSUFRemet,omitempty"})
    VFCP: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vFCP"})
    VBCST: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vBCST"})
    VST: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vST"})
    VFCPST: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vFCPST"})
    VFCPSTRet: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vFCPSTRet"})
    QBCMono: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe qBCMono,omitempty"})
    VICMSMono: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vICMSMono,omitempty"})
    QBCMonoReten: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe qBCMonoReten,omitempty"})
    VICMSMonoReten: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vICMSMonoReten,omitempty"})
    QBCMonoRet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe qBCMonoRet,omitempty"})
    VICMSMonoRet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vICMSMonoRet,omitempty"})
    VProd: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vProd"})
    VFrete: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vFrete"})
    VSeg: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vSeg"})
    VDesc: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDesc"})
    VII: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vII"})
    VIPI: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIPI"})
    VIPIDevol: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIPIDevol"})
    VPIS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vPIS"})
    VCOFINS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCOFINS"})
    VOutro: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vOutro"})
    VNF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vNF"})
    VTotTrib: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vTotTrib,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeTotalISSQNtot:
    VServ: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vServ,omitempty"})
    VBC: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vBC,omitempty"})
    VISS: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vISS,omitempty"})
    VPIS: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vPIS,omitempty"})
    VCOFINS: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCOFINS,omitempty"})
    DCompet: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe dCompet"})
    VDeducao: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDeducao,omitempty"})
    VOutro: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vOutro,omitempty"})
    VDescIncond: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDescIncond,omitempty"})
    VDescCond: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDescCond,omitempty"})
    VISSRet: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vISSRet,omitempty"})
    CRegTrib: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe cRegTrib,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeTotalRetTrib:
    VRetPIS: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vRetPIS,omitempty"})
    VRetCOFINS: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vRetCOFINS,omitempty"})
    VRetCSLL: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vRetCSLL,omitempty"})
    VBCIRRF: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vBCIRRF,omitempty"})
    VIRRF: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIRRF,omitempty"})
    VBCRetPrev: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vBCRetPrev,omitempty"})
    VRetPrev: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vRetPrev,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeTotal:
    VProdLiqTot: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vProdLiqTot,omitempty"})
    ICMSTot: TNFeInfNFeTotalICMSTot = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe ICMSTot"})
    ISSQNtot: TNFeInfNFeTotalISSQNtot | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe ISSQNtot,omitempty"})
    RetTrib: TNFeInfNFeTotalRetTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe retTrib,omitempty"})
    ISTot: TISTot | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe ISTot,omitempty"})
    IBSCBSTot: TIBSCBSMonoTot | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe IBSCBSTot,omitempty"})
    VNFTot: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vNFTot,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeTranspTransporta:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CPF,omitempty"})
    XNome: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xNome,omitempty"})
    IE: TIeDest | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe IE,omitempty"})
    XEnder: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xEnder,omitempty"})
    XMun: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xMun,omitempty"})
    UF: TUF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe UF,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeTranspRetTransp:
    VServ: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vServ"})
    VBCRet: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vBCRet"})
    PICMSRet: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pICMSRet"})
    VICMSRet: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vICMSRet"})
    CFOP: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CFOP"})
    CMunFG: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cMunFG"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeTranspVolLacres:
    NLacre: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nLacre"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeTranspVol:
    QVol: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe qVol,omitempty"})
    Esp: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe esp,omitempty"})
    Marca: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe marca,omitempty"})
    NVol: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe nVol,omitempty"})
    PesoL: TDec1203 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe pesoL,omitempty"})
    PesoB: TDec1203 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe pesoB,omitempty"})
    Lacres: list[TNFeInfNFeTranspVolLacres] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe lacres,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeTransp:
    ModFrete: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe modFrete"})
    Transporta: TNFeInfNFeTranspTransporta | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe transporta,omitempty"})
    RetTransp: TNFeInfNFeTranspRetTransp | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe retTransp,omitempty"})
    VeicTransp: TVeiculo | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe veicTransp,omitempty"})
    Reboque: list[TVeiculo] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe reboque,omitempty"})
    Vagao: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vagao,omitempty"})
    Balsa: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe balsa,omitempty"})
    Vol: list[TNFeInfNFeTranspVol] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vol,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeCobrFat:
    NFat: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe nFat,omitempty"})
    VOrig: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vOrig,omitempty"})
    VDesc: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDesc,omitempty"})
    VLiq: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vLiq,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeCobrDup:
    NDup: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe nDup,omitempty"})
    DVenc: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe dVenc,omitempty"})
    VDup: TDec1302Opc = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDup"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeCobr:
    Fat: TNFeInfNFeCobrFat | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe fat,omitempty"})
    Dup: list[TNFeInfNFeCobrDup] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe dup,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFePagDetPagCard:
    TpIntegra: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpIntegra"})
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJ,omitempty"})
    TBand: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe tBand,omitempty"})
    CAut: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe cAut,omitempty"})
    CNPJReceb: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJReceb,omitempty"})
    IDTermPag: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe idTermPag,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFePagDetPag:
    IndPag: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe indPag,omitempty"})
    TPag: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tPag"})
    XPag: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xPag,omitempty"})
    VPag: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vPag"})
    DPag: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe dPag,omitempty"})
    CNPJPag: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJPag,omitempty"})
    UFPag: TUFEmi | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe UFPag,omitempty"})
    Card: TNFeInfNFePagDetPagCard | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe card,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFePag:
    DetPag: list[TNFeInfNFePagDetPag] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe detPag,omitempty"})
    VTroco: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe vTroco,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeInfIntermed:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJ"})
    IDCadIntTran: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe idCadIntTran"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeInfAdicObsCont:
    XCampo: str = field(metadata={"xml": "xCampo,attr"})
    XTexto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xTexto"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeInfAdicObsFisco:
    XCampo: str = field(metadata={"xml": "xCampo,attr"})
    XTexto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xTexto"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeInfAdicProcRef:
    NProc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nProc"})
    IndProc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe indProc"})
    TpAto: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpAto,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeInfAdic:
    InfAdFisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe infAdFisco,omitempty"})
    InfCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe infCpl,omitempty"})
    ObsCont: list[TNFeInfNFeInfAdicObsCont] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe obsCont,omitempty"})
    ObsFisco: list[TNFeInfNFeInfAdicObsFisco] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe obsFisco,omitempty"})
    ProcRef: list[TNFeInfNFeInfAdicProcRef] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe procRef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeExporta:
    UFSaidaPais: TUFEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe UFSaidaPais"})
    XLocExporta: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xLocExporta"})
    XLocDespacho: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xLocDespacho,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeCompra:
    XNEmp: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xNEmp,omitempty"})
    XPed: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xPed,omitempty"})
    XCont: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xCont,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeCanaForDia:
    Dia: str = field(metadata={"xml": "dia,attr"})
    Qtde: TDec1110v = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe qtde"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeCanaDeduc:
    XDed: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xDed"})
    VDed: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vDed"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeCana:
    Safra: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe safra"})
    Ref: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe ref"})
    ForDia: list[TNFeInfNFeCanaForDia] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe forDia,omitempty"})
    QTotMes: TDec1110v = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe qTotMes"})
    QTotAnt: TDec1110v = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe qTotAnt"})
    QTotGer: TDec1110v = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe qTotGer"})
    Deduc: list[TNFeInfNFeCanaDeduc] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe deduc,omitempty"})
    VFor: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vFor"})
    VTotDed: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vTotDed"})
    VLiqFor: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vLiqFor"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeInfSolicNFF:
    XSolic: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xSolic"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeAgropecuarioDefensivo:
    NReceituario: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nReceituario"})
    CPFRespTec: TCPF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CPFRespTec"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeAgropecuarioGuiaTransito:
    TpGuia: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpGuia"})
    UFGuia: TUFEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe UFGuia"})
    SerieGuia: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe serieGuia,omitempty"})
    NGuia: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nGuia"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeAgropecuario:
    Defensivo: list[TNFeInfNFeAgropecuarioDefensivo] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe defensivo,omitempty"})
    GuiaTransito: TNFeInfNFeAgropecuarioGuiaTransito | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe guiaTransito,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeInfPAAPAASignature:
    SignatureValue: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe SignatureValue"})
    RSAKeyValue: TRSAKeyValueType = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe RSAKeyValue"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeInfPAA:
    CNPJPAA: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJPAA"})
    PAASignature: TNFeInfNFeInfPAAPAASignature = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe PAASignature"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFe:
    Versao: TVerNFe = field(metadata={"xml": "versao,attr"})
    ID: str = field(metadata={"xml": "Id,attr"})
    Ide: TNFeInfNFeIde = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe ide"})
    Emit: TNFeInfNFeEmit = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe emit"})
    Avulsa: TNFeInfNFeAvulsa | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe avulsa,omitempty"})
    Dest: TNFeInfNFeDest | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe dest,omitempty"})
    Retirada: TLocal | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe retirada,omitempty"})
    Entrega: TLocal | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe entrega,omitempty"})
    AutXML: list[TNFeInfNFeAutXML] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe autXML,omitempty"})
    Det: list[TNFeInfNFeDet] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe det,omitempty"})
    Total: TNFeInfNFeTotal = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe total"})
    Transp: TNFeInfNFeTransp = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe transp"})
    Cobr: TNFeInfNFeCobr | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe cobr,omitempty"})
    Pag: TNFeInfNFePag = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pag"})
    InfIntermed: TNFeInfNFeInfIntermed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe infIntermed,omitempty"})
    GPgtoVinc: TPgtoVinc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gPgtoVinc,omitempty"})
    InfAdic: TNFeInfNFeInfAdic | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe infAdic,omitempty"})
    Exporta: TNFeInfNFeExporta | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe exporta,omitempty"})
    Compra: TNFeInfNFeCompra | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe compra,omitempty"})
    Cana: TNFeInfNFeCana | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe cana,omitempty"})
    InfRespTec: TInfRespTec | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe infRespTec,omitempty"})
    InfSolicNFF: TNFeInfNFeInfSolicNFF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe infSolicNFF,omitempty"})
    Agropecuario: TNFeInfNFeAgropecuario | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe agropecuario,omitempty"})
    InfPAA: TNFeInfNFeInfPAA | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe infPAA,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFeInfNFeSupl:
    QRCode: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe qrCode"})
    URLChave: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe urlChave"})

@dataclass(kw_only=True, slots=True)
class TNFe:
    InfNFe: TNFeInfNFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe infNFe"})
    InfNFeSupl: TNFeInfNFeSupl | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe infNFeSupl,omitempty"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})

@dataclass(kw_only=True, slots=True)
class TNFeProc:
    Versao: TVerNFe = field(metadata={"xml": "versao,attr"})
    NFe: TNFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe NFe"})
    ProtNFe: TProtNFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe protNFe"})
TOperCompraGov = str

@dataclass(kw_only=True, slots=True)
class TPagRef:
    RefDFe: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe refDFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TPgtoVincGPgto:
    NPag: str = field(metadata={"xml": "nPag,attr"})
    IDTransacao: str = field(metadata={"xml": "idTransacao,attr"})
    TpMeioPgto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpMeioPgto"})
    CNPJReceb: TCNPJRTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJReceb"})
    CNPJBasePSP: TCNPJBaseRTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJBasePSP"})

@dataclass(kw_only=True, slots=True)
class TPgtoVinc:
    GPgto: list[TPgtoVincGPgto] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe gPgto,omitempty"})
TPlaca = str
TProcEmi = str
TProt = str

@dataclass(kw_only=True, slots=True)
class TProtNFeInfProt:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    InnerXML: str = field(metadata={"xml": ",innerxml"})

@dataclass(kw_only=True, slots=True)
class TProtNFe:
    Versao: TVerNFe = field(metadata={"xml": "versao,attr"})
    InfProt: TProtNFeInfProt = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe infProt"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRSAKeyValueType:
    Modulus: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe Modulus"})
    Exponent: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe Exponent"})
TRec = str

@dataclass(kw_only=True, slots=True)
class TRed:
    PRedAliq: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pRedAliq"})
    PAliqEfet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pAliqEfet"})

@dataclass(kw_only=True, slots=True)
class TRetConsReciNFe:
    Versao: TVerNFe = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe verAplic"})
    NRec: TRec = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nRec"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xMotivo"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cUF"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe dhRecbto"})
    CMsg: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe cMsg,omitempty"})
    XMsg: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe xMsg,omitempty"})
    ProtNFe: list[TProtNFe] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe protNFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetEnviNFeInfRec:
    NRec: TRec = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nRec"})
    TMed: TMed = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tMed"})

@dataclass(kw_only=True, slots=True)
class TRetEnviNFe:
    Versao: TVerNFe = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe xMotivo"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cUF"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe dhRecbto"})
    InfRec: TRetEnviNFeInfRec | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe infRec,omitempty"})
    ProtNFe: TProtNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe protNFe,omitempty"})
TSerie = str
TServ = str
TStat = str
TString = str
TStringRTC = str
TTime = str
TTpCredPresIBSZFM = str
TTpNFCredito = str
TTpNFDebito = str

@dataclass(kw_only=True, slots=True)
class TTransfCred:
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBS"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBS"})

@dataclass(kw_only=True, slots=True)
class TTribBPe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribCTe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribCompraGov:
    PAliqIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pAliqIBSUF"})
    VTribIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vTribIBSUF"})
    PAliqIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pAliqIBSMun"})
    VTribIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vTribIBSMun"})
    PAliqCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pAliqCBS"})
    VTribCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vTribCBS"})

@dataclass(kw_only=True, slots=True)
class TTribNF3e:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFAg:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFCe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe indDoacao,omitempty"})
    GIBSCBS: TCIBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty"})
    GTribSN: TTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gTribSN,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFCom:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFGas:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe indDoacao,omitempty"})
    GIBSCBS: TCIBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty"})
    GIBSCBSMono: TMonofasia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSCBSMono,omitempty"})
    GTransfCred: TTransfCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gTransfCred,omitempty"})
    GAjusteCompet: TAjusteCompet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gAjusteCompet,omitempty"})
    GTribSN: TTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gTribSN,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty"})
    GCredPresOper: TCredPresOper | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gCredPresOper,omitempty"})
    GCredPresIBSZFM: TCredPresIBSZFM | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gCredPresIBSZFM,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribRegular:
    CSTReg: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CSTReg"})
    CClassTribReg: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cClassTribReg"})
    PAliqEfetRegIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pAliqEfetRegIBSUF"})
    VTribRegIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vTribRegIBSUF"})
    PAliqEfetRegIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pAliqEfetRegIBSMun"})
    VTribRegIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vTribRegIBSMun"})
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TTribSNGIBSSN:
    PIBSSN: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pIBSSN"})
    VIBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vIBSSN"})

@dataclass(kw_only=True, slots=True)
class TTribSNGCBSSN:
    PCBSSN: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe pCBSSN"})
    VCBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe vCBSSN"})

@dataclass(kw_only=True, slots=True)
class TTribSN:
    GIBSSN: TTribSNGIBSSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe gIBSSN,omitempty"})
    GCBSSN: TTribSNGCBSSN = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe gCBSSN"})
TUF = str
TUFEmi = str

@dataclass(kw_only=True, slots=True)
class TVeiculo:
    Placa: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe placa"})
    UF: TUF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe UF,omitempty"})
    RNTC: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfe RNTC,omitempty"})
TVerAplic = str
TVerNFe = str
Tano = str
TcClassTrib = str
TcCredPres = str
Torig = str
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
class NFe:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe NFe"})
    Content: TNFe = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
