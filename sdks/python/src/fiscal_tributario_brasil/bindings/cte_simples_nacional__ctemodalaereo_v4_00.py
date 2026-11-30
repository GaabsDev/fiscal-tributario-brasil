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
TChDFe = str
TCNPJ = str
TCNPJOpc = str
TCodMunIBGE = str
TCodUFIBGE = str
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
TFone = str
TIPv4 = str
TIe = str
TIeDest = str
TJust = str
TLatitude = str
TLongitude = str
TMed = str
TModCT = str
TModCTOS = str
TModCTCargaOS = str
TModGTVe = str
TModNF = str
TMotivo = str
TNF = str
TPlaca = str
TProt = str

@dataclass(kw_only=True, slots=True)
class TRSAKeyValueType:
    Modulus: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte Modulus"})
    Exponent: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte Exponent"})
TRec = str
TSerie = str
TServ = str
TStat = str
TString = str
TUFSemEX = str
TUF = str
TVerAplic = str
Tano = str
TtipoUnidCarga = str
TtipoUnidTransp = str
Base64Binary = str
String = str

@dataclass(kw_only=True, slots=True)
class AereoContentNatCarga:
    XDime: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xDime,omitempty"})
    CInfManu: list[str] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cInfManu,omitempty"})

@dataclass(kw_only=True, slots=True)
class AereoContentTarifa:
    CL: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte CL"})
    CTar: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte cTar,omitempty"})
    VTar: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte vTar"})

@dataclass(kw_only=True, slots=True)
class AereoContentPeriInfTotAP:
    QTotProd: TDec1104 = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte qTotProd"})
    UniAP: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte uniAP"})

@dataclass(kw_only=True, slots=True)
class AereoContentPeri:
    NONU: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte nONU"})
    QTotEmb: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte qTotEmb"})
    InfTotAP: AereoContentPeriInfTotAP = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte infTotAP"})

@dataclass(kw_only=True, slots=True)
class AereoContent:
    NMinu: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nMinu,omitempty"})
    NOCA: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte nOCA,omitempty"})
    DPrevAereo: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dPrevAereo"})
    NatCarga: AereoContentNatCarga = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte natCarga"})
    Tarifa: AereoContentTarifa = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tarifa"})
    Peri: list[AereoContentPeri] = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte peri,omitempty"})

@dataclass(kw_only=True, slots=True)
class Aereo:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte aereo"})
    Content: AereoContent = field(metadata={"xml": ""})
