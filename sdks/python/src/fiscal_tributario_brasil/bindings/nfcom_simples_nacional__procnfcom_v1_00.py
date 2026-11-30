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
TAjusteNFComAnt = str
TAjusteNFComAntV2 = str
TAmb = str
TAssinante = str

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
TCRT = str
TCST = str
TCFOP = str
TChDFe = str
TChDFeRTC = str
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
TDoc = str
TEmail = str

@dataclass(kw_only=True, slots=True)
class TEmpresaSoft:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CPF,omitempty"})
    XContato: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xContato"})
    Email: TEmail = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom email"})
    Fone: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom fone"})

@dataclass(kw_only=True, slots=True)
class TEndeDest:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xMun"})
    CEP: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CEP"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom UF"})
    CPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cPais,omitempty"})
    XPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xPais,omitempty"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom fone,omitempty"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEndeEmi:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xMun"})
    CEP: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CEP"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom UF"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom fone,omitempty"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEndereco:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xMun"})
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CEP,omitempty"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom UF"})
    CPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cPais,omitempty"})
    XPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xPais,omitempty"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom fone,omitempty"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom email,omitempty"})
TEnteGov = str

@dataclass(kw_only=True, slots=True)
class TEnviNFCom:
    Versao: TVerNFCom = field(metadata={"xml": "versao,attr"})
    IDLote: TIDLote = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom idLote"})
    NFCom: list[TNFCom] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom NFCom,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBSEstCred"})
TFatNFCom = str
TFinNFCom = str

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
TIDLote = str
TIe = str
TIeDest = str

@dataclass(kw_only=True, slots=True)
class TImpICMS00:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CST"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vBC"})
    PICMS: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pICMS"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vICMS"})
    PFCP: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pFCP,omitempty"})
    VFCP: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vFCP,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS20:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CST"})
    PRedBC: TDec0302Opc = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pRedBC"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vBC"})
    PICMS: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pICMS"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vICMS"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cBenef,omitempty"})
    PFCP: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pFCP,omitempty"})
    VFCP: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vFCP,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS40:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CST"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS51:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CST"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS90:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CST"})
    VBC: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vBC,omitempty"})
    PICMS: TDec0302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pICMS,omitempty"})
    VICMS: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vICMS,omitempty"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cBenef,omitempty"})
    PFCP: TDec0302a04Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pFCP,omitempty"})
    VFCP: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vFCP,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMSSN:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CST"})
    IndSN: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom indSN"})

@dataclass(kw_only=True, slots=True)
class TImpGICMSPrevistoPagtoAntecip:
    VICMSPrevisto: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vICMSPrevisto"})

@dataclass(kw_only=True, slots=True)
class TImpICMSUFDest:
    CUFDest: TCodUFIBGE = field(metadata={"xml": "cUFDest,attr"})
    VBCUFDest: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vBCUFDest"})
    PFCPUFDest: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pFCPUFDest"})
    PICMSUFDest: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pICMSUFDest"})
    VFCPUFDest: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vFCPUFDest"})
    VICMSUFDest: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vICMSUFDest"})
    VICMSUFEmi: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vICMSUFEmi"})
    CBenefUFDest: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cBenefUFDest,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpPIS:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CST"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vBC"})
    PPIS: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pPIS"})
    VPIS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vPIS"})

@dataclass(kw_only=True, slots=True)
class TImpCOFINS:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CST"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vBC"})
    PCOFINS: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pCOFINS"})
    VCOFINS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCOFINS"})

@dataclass(kw_only=True, slots=True)
class TImpFUST:
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vBC"})
    PFUST: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pFUST"})
    VFUST: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vFUST"})

@dataclass(kw_only=True, slots=True)
class TImpFUNTTEL:
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vBC"})
    PFUNTTEL: TDec0302a04 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pFUNTTEL"})
    VFUNTTEL: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vFUNTTEL"})

@dataclass(kw_only=True, slots=True)
class TImpRetTrib:
    VRetPIS: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vRetPIS"})
    VRetCOFINS: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vRetCofins"})
    VRetCSLL: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vRetCSLL"})
    VBCIRRF: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vBCIRRF"})
    VIRRF: TDec13021308 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIRRF"})

@dataclass(kw_only=True, slots=True)
class TImp:
    ICMS00: TImpICMS00 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom ICMS00,omitempty"})
    ICMS20: TImpICMS20 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom ICMS20,omitempty"})
    ICMS40: TImpICMS40 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom ICMS40,omitempty"})
    ICMS51: TImpICMS51 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom ICMS51,omitempty"})
    ICMS90: TImpICMS90 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom ICMS90,omitempty"})
    ICMSSN: TImpICMSSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom ICMSSN,omitempty"})
    GICMSPrevistoPagtoAntecip: TImpGICMSPrevistoPagtoAntecip | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gICMSPrevistoPagtoAntecip,omitempty"})
    ICMSUFDest: list[TImpICMSUFDest] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom ICMSUFDest,omitempty"})
    IndSemCST: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom indSemCST,omitempty"})
    PIS: TImpPIS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom PIS,omitempty"})
    COFINS: TImpCOFINS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom COFINS,omitempty"})
    FUST: TImpFUST | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom FUST,omitempty"})
    FUNTTEL: TImpFUNTTEL | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom FUNTTEL,omitempty"})
    RetTrib: TImpRetTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom retTrib,omitempty"})
    IBSCBS: TTribNFCom | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom IBSCBS,omitempty"})
TIndDoacao = str
TIndIEDest = str
TJust = str
TLatitude = str
TLongitude = str
TMed = str
TModNFCom = str
TModNFPapel = str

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
TMotAjuste = str
TMotSub = str
TMotivo = str
TNF = str

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComIde:
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cUF"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpAmb"})
    Mod: TModNFCom = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom mod"})
    Serie: TSerie = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom serie"})
    NNF: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom nNF"})
    CNF: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cNF"})
    CDV: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cDV"})
    DhEmi: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom dhEmi"})
    TpEmis: TtpEmis = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpEmis"})
    NSiteAutoriz: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom nSiteAutoriz"})
    CMunFG: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cMunFG"})
    FinNFCom: TFinNFCom = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom finNFCom"})
    TpFat: TFatNFCom = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpFat"})
    VerProc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom verProc"})
    IndPrePago: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom indPrePago,omitempty"})
    IndCessaoMeiosRede: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom indCessaoMeiosRede,omitempty"})
    IndNotaEntrada: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom indNotaEntrada,omitempty"})
    DhCont: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom dhCont,omitempty"})
    XJust: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xJust,omitempty"})
    GCompraGov: TCompraGovReduzido | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gCompraGov,omitempty"})
    TpPagAnt: TPagAnt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpPagAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComEmit:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CNPJ"})
    IE: TIe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom IE"})
    IEUFDest: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom IEUFDest,omitempty"})
    CRT: TCRT = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CRT"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xNome"})
    XFant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xFant,omitempty"})
    EnderEmit: TEndeEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom enderEmit"})
    ISUFEmit: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom ISUFEmit,omitempty"})
    TpRegimeIBSCBS: TRegimeIBSCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpRegimeIBSCBS,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComDest:
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xNome"})
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CPF,omitempty"})
    IDOutros: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom idOutros,omitempty"})
    IndIEDest: TIndIEDest = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom indIEDest"})
    IE: TIeDest | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom IE,omitempty"})
    IM: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom IM,omitempty"})
    EnderDest: TEndeDest = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom enderDest"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComAssinante:
    InnerXML: str = field(metadata={"xml": ",innerxml"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComGSubGNF:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CNPJ"})
    Mod: TModNFPapel = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom mod"})
    Serie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom serie"})
    NNF: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom nNF"})
    CompetEmis: TCompet = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CompetEmis"})
    Hash115: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom hash115,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComGSub:
    ChNFCom: TChDFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom chNFCom,omitempty"})
    GNF: TNFComInfNFComGSubGNF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gNF,omitempty"})
    MotSub: TMotSub = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom motSub"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComGCofatGNF:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CNPJ"})
    Mod: TModNFPapel = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom mod"})
    Serie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom serie"})
    NNF: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom nNF"})
    CompetEmis: TCompet = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CompetEmis"})
    Hash115: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom hash115,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComGCofat:
    ChNFComLocal: TChDFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom chNFComLocal,omitempty"})
    GNF: TNFComInfNFComGCofatGNF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gNF,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComDetProdGPagAntecipado:
    ChDFePagAnt: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom chDFePagAnt"})
    NItemPagAnt: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom nItemPagAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComDetProd:
    CProd: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cProd"})
    XProd: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xProd"})
    CClass: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cClass"})
    CFOP: TCFOP | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CFOP,omitempty"})
    CNPJLD: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CNPJLD,omitempty"})
    UMed: TUMedItem = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom uMed"})
    QFaturada: TDec11001104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom qFaturada"})
    VItem: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vItem"})
    VDesc: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vDesc,omitempty"})
    VOutro: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vOutro,omitempty"})
    VProd: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vProd"})
    VItemLiq: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vItemLiq,omitempty"})
    VProdLiq: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vProdLiq,omitempty"})
    DExpiracao: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom dExpiracao,omitempty"})
    IndDevolucao: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom indDevolucao,omitempty"})
    CNPJCobrTerc: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CNPJCobrTerc,omitempty"})
    GPagAntecipado: TNFComInfNFComDetProdGPagAntecipado | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gPagAntecipado,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComDetGProcRefGIBSCBS:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vBC"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSUF"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIBSMun"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCBS"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComDetGProcRefGProc:
    TpProc: TProcesso = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpProc"})
    NProcesso: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom nProcesso"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComDetGProcRef:
    VItem: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vItem"})
    QFaturada: TDec11001104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom qFaturada"})
    VProd: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vProd"})
    VDesc: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vDesc,omitempty"})
    VOutro: TDec1302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vOutro,omitempty"})
    IndDevolucao: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom indDevolucao,omitempty"})
    VBC: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vBC,omitempty"})
    PICMS: TDec0302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pICMS,omitempty"})
    VICMS: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vICMS,omitempty"})
    VPIS: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vPIS,omitempty"})
    VCOFINS: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCOFINS,omitempty"})
    VFCP: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vFCP,omitempty"})
    GIBSCBS: TNFComInfNFComDetGProcRefGIBSCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty"})
    GProc: list[TNFComInfNFComDetGProcRefGProc] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gProc,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComDetGRessarc:
    TpRessarc: TRessarcimento = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpRessarc"})
    DRef: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom dRef"})
    NProcesso: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom nProcesso,omitempty"})
    NProtReclama: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom nProtReclama,omitempty"})
    XObs: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xObs,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComDet:
    NItem: str = field(metadata={"xml": "nItem,attr"})
    ChNFComAnt: TChDFe | None = field(default=None, metadata={"xml": "chNFComAnt,attr,omitempty"})
    NItemAnt: str | None = field(default=None, metadata={"xml": "nItemAnt,attr,omitempty"})
    IndNFComAntPapelFatCentral: str | None = field(default=None, metadata={"xml": "indNFComAntPapelFatCentral,attr,omitempty"})
    Prod: TNFComInfNFComDetProd = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom prod"})
    Imposto: TImp = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom imposto"})
    GProcRef: TNFComInfNFComDetGProcRef | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gProcRef,omitempty"})
    GRessarc: TNFComInfNFComDetGRessarc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gRessarc,omitempty"})
    InfAdProd: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom infAdProd,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComPgtoVinc:
    Pgto: list[TPagamentoRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pgto,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComTotalICMSTot:
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vBC"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vICMS"})
    VICMSDeson: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vICMSDeson"})
    VFCP: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vFCP"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComTotalVRetTribTot:
    VRetPIS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vRetPIS"})
    VRetCOFINS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vRetCofins"})
    VRetCSLL: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vRetCSLL"})
    VIRRF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vIRRF"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComTotal:
    VProd: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vProd"})
    VProdLiq: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vProdLiq,omitempty"})
    ICMSTot: TNFComInfNFComTotalICMSTot = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom ICMSTot"})
    VCOFINS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vCOFINS"})
    VPIS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vPIS"})
    VFUNTTEL: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vFUNTTEL"})
    VFUST: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vFUST"})
    VRetTribTot: TNFComInfNFComTotalVRetTribTot = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vRetTribTot"})
    VDesc: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vDesc"})
    VOutro: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vOutro"})
    VNF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vNF"})
    IBSCBSTot: TIBSCBSTot | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom IBSCBSTot,omitempty"})
    VTotDFe: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom vTotDFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComGFidelidade:
    QtdSaldoPts: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom qtdSaldoPts"})
    DRefSaldoPts: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom dRefSaldoPts"})
    QtdPtsResg: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom qtdPtsResg"})
    DRefResgPts: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom dRefResgPts"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComGFatGPIX:
    URLQRCodePIX: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom urlQRCodePIX"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComGFat:
    CompetFat: TCompet = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CompetFat"})
    DVencFat: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom dVencFat"})
    DPerUsoIni: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom dPerUsoIni,omitempty"})
    DPerUsoFim: TData | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom dPerUsoFim,omitempty"})
    CodBarras: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom codBarras"})
    CodDebAuto: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom codDebAuto,omitempty"})
    CodBanco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom codBanco,omitempty"})
    CodAgencia: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom codAgencia,omitempty"})
    EnderCorresp: TEndeEmi | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom enderCorresp,omitempty"})
    GPIX: TNFComInfNFComGFatGPIX | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gPIX,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComGFatCentral:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CNPJ"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cUF"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComAutXML:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CPF,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComInfAdic:
    InfAdFisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom infAdFisco,omitempty"})
    InfCpl: list[str] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom infCpl,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFCom:
    Versao: TVerNFCom = field(metadata={"xml": "versao,attr"})
    ID: str = field(metadata={"xml": "Id,attr"})
    Ide: TNFComInfNFComIde = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom ide"})
    Emit: TNFComInfNFComEmit = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom emit"})
    Dest: TNFComInfNFComDest = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom dest"})
    Assinante: TNFComInfNFComAssinante = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom assinante"})
    GSub: TNFComInfNFComGSub | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gSub,omitempty"})
    GCofat: TNFComInfNFComGCofat | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gCofat,omitempty"})
    Det: list[TNFComInfNFComDet] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom det,omitempty"})
    PgtoVinc: TNFComInfNFComPgtoVinc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pgtoVinc,omitempty"})
    Total: TNFComInfNFComTotal = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom total"})
    GFidelidade: TNFComInfNFComGFidelidade | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gFidelidade,omitempty"})
    GFat: TNFComInfNFComGFat | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gFat,omitempty"})
    GFatCentral: TNFComInfNFComGFatCentral | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gFatCentral,omitempty"})
    AutXML: list[TNFComInfNFComAutXML] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom autXML,omitempty"})
    InfAdic: TNFComInfNFComInfAdic | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom infAdic,omitempty"})
    GRespTec: TRespTec | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom gRespTec,omitempty"})

@dataclass(kw_only=True, slots=True)
class TNFComInfNFComSupl:
    QRCodNFCom: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom qrCodNFCom"})

@dataclass(kw_only=True, slots=True)
class TNFCom:
    InfNFCom: TNFComInfNFCom = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom infNFCom"})
    InfNFComSupl: TNFComInfNFComSupl = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom infNFComSupl"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
TNSU = str
TOperCompraGov = str
TPagAnt = str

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
TProcEmi = str
TProcesso = str
TProt = str

@dataclass(kw_only=True, slots=True)
class TProtNFComInfProt:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom verAplic"})
    ChNFCom: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom chNFCom"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom dhRecbto"})
    NProt: TProt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom nProt,omitempty"})
    DigVal: DigestValueType | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom digVal,omitempty"})
    CStat: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xMotivo"})

@dataclass(kw_only=True, slots=True)
class TProtNFComInfFisco:
    CMsg: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cMsg"})
    XMsg: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xMsg"})

@dataclass(kw_only=True, slots=True)
class TProtNFCom:
    Versao: TVerNFCom = field(metadata={"xml": "versao,attr"})
    InfProt: TProtNFComInfProt = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom infProt"})
    InfFisco: TProtNFComInfFisco | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom infFisco,omitempty"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})
TRBSN = str
TRec = str

@dataclass(kw_only=True, slots=True)
class TRed:
    PRedAliq: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pRedAliq"})
    PAliqEfet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom pAliqEfet"})
TRegimeIBSCBS = str

@dataclass(kw_only=True, slots=True)
class TRespTec:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom CNPJ"})
    XContato: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xContato"})
    Email: TEmail = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom email"})
    Fone: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom fone"})
    IDCSRT: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom idCSRT,omitempty"})
    HashCSRT: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom hashCSRT,omitempty"})
TRessarcimento = str

@dataclass(kw_only=True, slots=True)
class TRetEnviNFComInfRec:
    NRec: TRec = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom nRec"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom dhRecbto"})
    TMed: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tMed"})

@dataclass(kw_only=True, slots=True)
class TRetEnviNFCom:
    Versao: TVerNFCom = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpAmb"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cUF"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xMotivo"})
    InfRec: TRetEnviNFComInfRec | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom infRec,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetNFCom:
    Versao: TVerNFCom = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom tpAmb"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cUF"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom xMotivo"})
    ProtNFCom: TProtNFCom | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfcom protNFCom,omitempty"})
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
TUMedItem = str
TUF = str
TUFSemEX = str
TUtilizacao = str
TVerAplic = str
TVerNFCom = str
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
class NFComProcContent:
    Versao: TVerNFCom = field(metadata={"xml": "versao,attr"})
    IpTransmissor: TIPv4 | None = field(default=None, metadata={"xml": "ipTransmissor,attr,omitempty"})
    NPortaCon: str | None = field(default=None, metadata={"xml": "nPortaCon,attr,omitempty"})
    DhConexao: TDateTimeUTC | None = field(default=None, metadata={"xml": "dhConexao,attr,omitempty"})
    NFCom: TNFCom = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom NFCom"})
    ProtNFCom: TProtNFCom = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom protNFCom"})

@dataclass(kw_only=True, slots=True)
class NFComProc:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfcom nfcomProc"})
    Content: NFComProcContent = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
