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

@dataclass(kw_only=True, slots=True)
class TMDFeConsultaDFe:
    Versao: TVerMDFeConsultaDFe = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpAmb"})
    XServ: TServ = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xServ"})
    ChMDFe: TChNFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe chMDFe"})

@dataclass(kw_only=True, slots=True)
class TMDFeDFeProcMDFe:
    Versao: TVerMDFeConsultaDFe = field(metadata={"xml": "versao,attr"})
    Any: list[RawElement] = field(metadata={"xml": ",any"})

@dataclass(kw_only=True, slots=True)
class TMDFeDFeProcEventoMDFe:
    Versao: TVerMDFeConsultaDFe = field(metadata={"xml": "versao,attr"})
    Any: list[RawElement] = field(metadata={"xml": ",any"})

@dataclass(kw_only=True, slots=True)
class TMDFeDFe:
    ProcMDFe: TMDFeDFeProcMDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe procMDFe"})
    ProcEventoMDFe: list[TMDFeDFeProcEventoMDFe] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe procEventoMDFe,omitempty"})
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

@dataclass(kw_only=True, slots=True)
class TRetMDFeConsultaDFe:
    Versao: TVerMDFeConsultaDFe = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xMotivo"})
    MDFeDFe: TMDFeDFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe MDFeDFe,omitempty"})
TSegCodBarra = str
TSerie = str
TServ = str
TStat = str
TString = str
TTransp = str
TUF = str
TVerAplic = str
TVerMDFeConsultaDFe = str
Tano = str
TtipoUnidCarga = str
TtipoUnidTransp = str
Base64Binary = str
String = str

@dataclass(kw_only=True, slots=True)
class RetMDFeConsultaDFe:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe retMDFeConsultaDFe"})
    Content: TRetMDFeConsultaDFe = field(metadata={"xml": ""})
