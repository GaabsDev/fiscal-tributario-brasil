from __future__ import annotations
from dataclasses import dataclass, field

@dataclass(kw_only=True, slots=True)
class RawElement:
    __fiscal_raw_xml__ = True
    XmlName: str
    Attrs: list[tuple[str, str]]
    InnerXML: str
TAmb = str
TCIOT = str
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
TRNTRC = str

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
class RodoContentInfANTTInfCIOT:
    CIOT: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CIOT,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CPF,omitempty"})
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty"})

@dataclass(kw_only=True, slots=True)
class RodoContentInfANTTValePedDisp:
    CNPJForn: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJForn"})
    CNPJPg: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJPg,omitempty"})
    CPFPg: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CPFPg,omitempty"})
    NCompra: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nCompra,omitempty"})
    VValePed: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe vValePed"})
    TpValePed: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpValePed,omitempty"})

@dataclass(kw_only=True, slots=True)
class RodoContentInfANTTValePed:
    Disp: list[RodoContentInfANTTValePedDisp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe disp,omitempty"})
    CategCombVeic: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe categCombVeic,omitempty"})

@dataclass(kw_only=True, slots=True)
class RodoContentInfANTTInfContratanteInfContrato:
    NroContrato: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe NroContrato"})
    VContratoGlobal: TDec1302Opc = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe vContratoGlobal"})

@dataclass(kw_only=True, slots=True)
class RodoContentInfANTTInfContratante:
    XNome: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xNome,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CPF,omitempty"})
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty"})
    IDEstrangeiro: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe idEstrangeiro,omitempty"})
    InfContrato: RodoContentInfANTTInfContratanteInfContrato | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infContrato,omitempty"})

@dataclass(kw_only=True, slots=True)
class RodoContentInfANTTInfPagComp:
    TpComp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpComp"})
    VComp: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe vComp"})
    XComp: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xComp,omitempty"})

@dataclass(kw_only=True, slots=True)
class RodoContentInfANTTInfPagInfPrazo:
    NParcela: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nParcela"})
    DVenc: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe dVenc"})
    VParcela: TDec1302Opc = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe vParcela"})

@dataclass(kw_only=True, slots=True)
class RodoContentInfANTTInfPagInfBanc:
    CodBanco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe codBanco,omitempty"})
    CodAgencia: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe codAgencia,omitempty"})
    CNPJIPEF: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJIPEF,omitempty"})
    PIX: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe PIX,omitempty"})

@dataclass(kw_only=True, slots=True)
class RodoContentInfANTTInfPag:
    XNome: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xNome,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CPF,omitempty"})
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty"})
    IDEstrangeiro: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe idEstrangeiro,omitempty"})
    Comp: list[RodoContentInfANTTInfPagComp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe Comp,omitempty"})
    VContrato: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe vContrato"})
    IndAltoDesemp: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe indAltoDesemp,omitempty"})
    IndPag: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe indPag"})
    VAdiant: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe vAdiant,omitempty"})
    IndAntecipaAdiant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe indAntecipaAdiant,omitempty"})
    InfPrazo: list[RodoContentInfANTTInfPagInfPrazo] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infPrazo,omitempty"})
    TpAntecip: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpAntecip,omitempty"})
    InfBanc: RodoContentInfANTTInfPagInfBanc = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infBanc"})

@dataclass(kw_only=True, slots=True)
class RodoContentInfANTT:
    RNTRC: TRNTRC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe RNTRC,omitempty"})
    InfCIOT: list[RodoContentInfANTTInfCIOT] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infCIOT,omitempty"})
    ValePed: RodoContentInfANTTValePed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe valePed,omitempty"})
    InfContratante: list[RodoContentInfANTTInfContratante] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infContratante,omitempty"})
    InfPag: list[RodoContentInfANTTInfPag] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infPag,omitempty"})

@dataclass(kw_only=True, slots=True)
class RodoContentVeicTracaoProp:
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CPF,omitempty"})
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty"})
    RNTRC: TRNTRC = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe RNTRC"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xNome"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe IE,omitempty"})
    UF: TUF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe UF,omitempty"})
    TpProp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpProp"})

@dataclass(kw_only=True, slots=True)
class RodoContentVeicTracaoCondutor:
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xNome"})
    CPF: TCPF = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CPF"})

@dataclass(kw_only=True, slots=True)
class RodoContentVeicTracao:
    CInt: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cInt,omitempty"})
    Placa: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe placa"})
    RENAVAM: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe RENAVAM,omitempty"})
    Tara: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tara"})
    CapKG: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe capKG,omitempty"})
    CapM3: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe capM3,omitempty"})
    Prop: RodoContentVeicTracaoProp | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe prop,omitempty"})
    Condutor: list[RodoContentVeicTracaoCondutor] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe condutor,omitempty"})
    TpRod: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpRod"})
    TpCar: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpCar"})
    UF: TUF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe UF,omitempty"})

@dataclass(kw_only=True, slots=True)
class RodoContentVeicReboqueProp:
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CPF,omitempty"})
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty"})
    RNTRC: TRNTRC = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe RNTRC"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe xNome"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe IE,omitempty"})
    UF: TUF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe UF,omitempty"})
    TpProp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpProp"})

@dataclass(kw_only=True, slots=True)
class RodoContentVeicReboque:
    CInt: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe cInt,omitempty"})
    Placa: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe placa"})
    RENAVAM: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe RENAVAM,omitempty"})
    Tara: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tara"})
    CapKG: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe capKG"})
    CapM3: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe capM3,omitempty"})
    Prop: RodoContentVeicReboqueProp | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe prop,omitempty"})
    TpCar: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe tpCar"})
    UF: TUF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe UF,omitempty"})

@dataclass(kw_only=True, slots=True)
class RodoContentLacRodo:
    NLacre: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe nLacre"})

@dataclass(kw_only=True, slots=True)
class RodoContent:
    InfANTT: RodoContentInfANTT | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe infANTT,omitempty"})
    VeicTracao: RodoContentVeicTracao = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe veicTracao"})
    VeicReboque: list[RodoContentVeicReboque] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe veicReboque,omitempty"})
    CodAgPorto: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/mdfe codAgPorto,omitempty"})
    LacRodo: list[RodoContentLacRodo] = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe lacRodo,omitempty"})

@dataclass(kw_only=True, slots=True)
class Rodo:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/mdfe rodo"})
    Content: RodoContent = field(metadata={"xml": ""})
