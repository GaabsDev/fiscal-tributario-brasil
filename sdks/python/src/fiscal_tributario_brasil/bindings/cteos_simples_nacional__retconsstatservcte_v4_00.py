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

@dataclass(kw_only=True, slots=True)
class TConsStatServ:
    Versao: str = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpAmb"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cUF"})
    XServ: TServ = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xServ"})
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

@dataclass(kw_only=True, slots=True)
class TRetConsStatServ:
    Versao: TVerConsStat = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte tpAmb"})
    VerAplic: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte xMotivo"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte cUF"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte dhRecbto"})
    TMed: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte tMed,omitempty"})
    DhRetorno: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte dhRetorno,omitempty"})
    XObs: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/cte xObs,omitempty"})
TSerie = str
TServ = str
TStat = str
TString = str
TUFSemEX = str
TUF = str
TVerAplic = str
TVerConsStat = str
Tano = str
TtipoUnidCarga = str
TtipoUnidTransp = str
Base64Binary = str
Integer = str
String = str

@dataclass(kw_only=True, slots=True)
class RetConsStatServCTe:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/cte retConsStatServCTe"})
    Content: TRetConsStatServ = field(metadata={"xml": ""})
