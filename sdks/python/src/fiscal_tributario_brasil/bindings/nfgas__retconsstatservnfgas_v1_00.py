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
TCodUFIBGEEX = str

@dataclass(kw_only=True, slots=True)
class TConsStatServ:
    Versao: TVerConsStat = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpAmb"})
    XServ: TServ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xServ"})
TCPF = str
TCPFVar = str
TData = str
TDateTimeUTC = str
TDec0302 = str
TDec0302Opc = str
TDec03020303 = str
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
TIPv4 = str
TIe = str
TIeDest = str
TJust = str
TLatitude = str
TLongitude = str
TMed = str
TModNF = str
TMotivo = str
TNF = str
TNSU = str
TProt = str
TRec = str

@dataclass(kw_only=True, slots=True)
class TRetConsStatServ:
    Versao: TVerConsStat = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tpAmb"})
    VerAplic: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xMotivo"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas cUF"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas dhRecbto"})
    TMed: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas tMed,omitempty"})
    DhRetorno: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas dhRetorno,omitempty"})
    XObs: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfgas xObs,omitempty"})
TSegCodBarra = str
TSerie = str
TServ = str
TStat = str
TString = str
TUF = str
TUFSemEX = str
TVerAplic = str
TVerConsStat = str
Tano = str
Integer = str
String = str

@dataclass(kw_only=True, slots=True)
class RetConsStatServNFGas:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfgas retConsStatServNFGas"})
    Content: TRetConsStatServ = field(metadata={"xml": ""})
