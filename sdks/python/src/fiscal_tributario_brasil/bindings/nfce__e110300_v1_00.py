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
TChNFe = str
TCNPJ = str
TCNPJBase = str
TCNPJOpc = str
TCNPJVar = str
TCodMunIBGE = str
TCodUFIBGE = str
TCPF = str
TCPFVar = str
TData = str
TDateTimeUTC = str
TDec1302 = str
TDec0302 = str
TDec0302Opc = str
TDec030204 = str
TDec0803 = str
TDec0803Opc = str
TDec0804 = str
TDec0804Opc = str
TDec1104 = str
TDec1104Neg = str
TDec1104Opc = str
TDec1104v = str
TDec1110 = str
TDec1203 = str
TDec1203Opc = str
TDec1204 = str
TDec1204Opc = str
TDec13022 = str
TDec1302Opc = str

@dataclass(kw_only=True, slots=True)
class TEventoPgto:
    IDTransacao: str = field(metadata={"xml": "idTransacao,attr"})
    TpMeioPgto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpMeioPgto"})
    CNPJReceb: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJReceb"})
    CNPJBasePSP: TCNPJBase = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe CNPJBasePSP"})
TIe = str
TIeDest = str
TIeST = str
TJust = str
TLatitude = str
TLongitude = str
TMed = str
TMod = str
TMotivo = str
TNF = str
TPlaca = str
TProt = str

@dataclass(kw_only=True, slots=True)
class TRSAKeyValueType:
    Modulus: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe Modulus"})
    Exponent: Base64Binary = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe Exponent"})
TRec = str
TSerie = str
TServ = str
TStat = str
TString = str
TTime = str
TUF = str
TUFEmi = str
TVerAplic = str
Tano = str
TnItem = str
Tpais = str
Base64Binary = str
String = str

@dataclass(kw_only=True, slots=True)
class DetEventoContent:
    Versao: str = field(metadata={"xml": "versao,attr"})
    DescEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe descEvento"})
    COrgaoAutor: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe cOrgaoAutor"})
    TpAutor: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe tpAutor"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe verAplic"})
    NProt: TProt = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe nProt"})
    GPgto: TEventoPgto = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe gPgto"})

@dataclass(kw_only=True, slots=True)
class DetEvento:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfe detEvento"})
    Content: DetEventoContent = field(metadata={"xml": ""})
