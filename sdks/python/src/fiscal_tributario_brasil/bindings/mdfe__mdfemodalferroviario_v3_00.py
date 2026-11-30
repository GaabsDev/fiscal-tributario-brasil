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
TEmit = str
TIPv4 = str
TIe = str
TIeDest = str
TJust = str
TLatitude = str
TLongitude = str
TMed = str
TModMD = str
TMotivo = str
TNF = str
TNSU = str
TPlaca = str
TProt = str

@dataclass(kw_only=True, slots=True)
class TRSAKeyValueType:
    Modulus: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe Modulus"})
    Exponent: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe Exponent"})
TRec = str
TSegCodBarra = str
TSerie = str
TServ = str
TStat = str
TString = str
TTransp = str
TUF = str
TVerAplic = str
Tano = str
TtipoUnidCarga = str
TtipoUnidTransp = str
Base64Binary = str
String = str

@dataclass(kw_only=True, slots=True)
class FerrovContentTrem:
    XPref: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xPref"})
    DhTrem: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe dhTrem,omitempty"})
    XOri: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xOri"})
    XDest: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xDest"})
    QVag: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe qVag"})

@dataclass(kw_only=True, slots=True)
class FerrovContentVag:
    PesoBC: TDec0303 = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe pesoBC"})
    PesoR: TDec0303 = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe pesoR"})
    TpVag: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpVag,omitempty"})
    Serie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe serie"})
    NVag: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nVag"})
    NSeq: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nSeq,omitempty"})
    TU: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe TU"})

@dataclass(kw_only=True, slots=True)
class FerrovContent:
    Trem: FerrovContentTrem = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe trem"})
    Vag: list[FerrovContentVag] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe vag,omitempty"})

@dataclass(kw_only=True, slots=True)
class Ferrov:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe ferrov"})
    Content: FerrovContent = field(metadata={"xml": ""})
