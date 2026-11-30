from __future__ import annotations
from dataclasses import dataclass, field

@dataclass(kw_only=True, slots=True)
class RawElement:
    __fiscal_raw_xml__ = True
    XmlName: str
    Attrs: list[tuple[str, str]]
    InnerXML: str

@dataclass(kw_only=True, slots=True)
class TAdquirApropCredInd:
    NAdquir: TSeq1a99 = field(metadata={"xml": "nAdquir,attr"})
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CPF,omitempty"})
    XNome: TNome = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xNome"})
    PParticip: TDec0304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi pParticip"})
TAmb = str
TCOrgaoIBGE = str
TCSTIBSCBS = str
TChDFe = str
TChNFeABI = str
TCNPJ = str
TCNPJOpc = str
TCNPJVar = str
TCodMunIBGE = str
TCodUFIBGE = str
TCodUFIBGEEX = str
TCPF = str
TCPFVar = str
TData = str
TDate = str
TDateTimeUTC = str
TDec0302 = str
TDec0302Opc = str
TDec03020303 = str
TDec030204 = str
TDec0302a04 = str
TDec0302a04Max100 = str
TDec0302a04Opc = str
TDec0303 = str
TDec0303Opc = str
TDec0304 = str
TDec04020408 = str
TDec0503 = str
TDec0702 = str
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
TEmail = str

@dataclass(kw_only=True, slots=True)
class TEndereco:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xCpl,omitempty"})
    XBairro: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xBairro,omitempty"})
    CMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xMun"})
    UF: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi UF"})
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CEP,omitempty"})
    CPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cPais,omitempty"})
    XPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xPais,omitempty"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi fone,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEventoInfEventoDetEvento:
    VersaoEvento: TVerEvento = field(metadata={"xml": "versaoEvento,attr"})
    Any: list[RawElement] = field(metadata={"xml": ",any"})

@dataclass(kw_only=True, slots=True)
class TEventoInfEvento:
    ID: str = field(metadata={"xml": "Id,attr"})
    COrgao: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cOrgao"})
    TpAmb: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tpAmb"})
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CPF,omitempty"})
    ChNFeABI: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi chNFeABI"})
    DhEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi dhEvento"})
    TpEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tpEvento"})
    NSeqEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi nSeqEvento"})
    VerEvento: TVerEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi verEvento"})
    DetEvento: TEventoInfEventoDetEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi detEvento"})

@dataclass(kw_only=True, slots=True)
class TEvento:
    Versao: TVerEvento = field(metadata={"xml": "versao,attr"})
    InfEvento: TEventoInfEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi infEvento"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})

@dataclass(kw_only=True, slots=True)
class TGCBS:
    PCBS: TDec0304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi pCBS"})
    GRed: TGRed = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gRed"})
    VCBS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vCBS"})

@dataclass(kw_only=True, slots=True)
class TGCBSTransic:
    PCBS: TDec0304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi pCBS"})
    VCBS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vCBS"})

@dataclass(kw_only=True, slots=True)
class TGCompraGov:
    TpEnteGov: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tpEnteGov"})
    PRedutor: TDec030204 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi pRedutor"})
    TpOperGov: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tpOperGov"})

@dataclass(kw_only=True, slots=True)
class TGEstornoCred:
    VIBSEstCred: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vIBSEstCred"})
    VCBSEstCred: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TGExigSusp:
    TpSusp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tpSusp"})
    NProcesso: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi nProcesso"})

@dataclass(kw_only=True, slots=True)
class TGIBSCBS:
    GInfPagAntecip: TGInfPagAntecip | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gInfPagAntecip,omitempty"})
    VOperacIndiv: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vOperacIndiv,omitempty"})
    VTornaIndiv: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vTornaIndiv,omitempty"})
    VRedAjusteIndiv: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vRedAjusteIndiv,omitempty"})
    VRedSocialIndiv: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vRedSocialIndiv,omitempty"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vBC"})
    GIBSUF: TGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gIBSUF"})
    GIBSMun: TGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gIBSMun"})
    GCBS: TGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gCBS"})
    GTribCompraGov: TGTribCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gTribCompraGov,omitempty"})

@dataclass(kw_only=True, slots=True)
class TGIBSCBSEventoPagParcela:
    VOperacIndiv: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vOperacIndiv,omitempty"})
    VRedAjusteIndiv: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vRedAjusteIndiv,omitempty"})
    VRedSocialIndiv: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vRedSocialIndiv,omitempty"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vBC"})
    GIBSUF: TGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gIBSUF"})
    GIBSMun: TGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gIBSMun"})
    GCBS: TGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gCBS"})
    GTribCompraGov: TGTribCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gTribCompraGov,omitempty"})

@dataclass(kw_only=True, slots=True)
class TGIBSCBSTransic:
    CNPJIncImob: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CNPJIncImob"})
    DtRecUni: TDate | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi dtRecUni,omitempty"})
    VRecRecebRET: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vRecRecebRET"})
    VRecFinRET: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vRecFinRET"})
    VRecTotal: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vRecTotal"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vBC"})
    GIBSUF: TGIBSUFTransic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gIBSUF"})
    GIBSMun: TGIBSMunTransic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gIBSMun"})
    GCBS: TGCBSTransic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gCBS"})

@dataclass(kw_only=True, slots=True)
class TGIBSMun:
    PIBSMun: TDec0304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi pIBSMun"})
    GRed: TGRed = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gRed"})
    VIBSMun: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TGIBSMunTransic:
    PIBSMun: TDec0304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi pIBSMun"})
    VIBSMun: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TGIBSUF:
    PIBSUF: TDec0304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi pIBSUF"})
    GRed: TGRed = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gRed"})
    VIBSUF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TGIBSUFTransic:
    PIBSUF: TDec0304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi pIBSUF"})
    VIBSUF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TGInfPagAntecip:
    VPagAntecip: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vPagAntecip"})
    DtPagAntecip: TDate = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi dtPagAntecip"})
    IndCNPJempImob: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi indCNPJempImob"})
    CNPJempImob: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CNPJempImob,omitempty"})

@dataclass(kw_only=True, slots=True)
class TGIntermedCorret:
    NCorretagem: str = field(metadata={"xml": "nCorretagem,attr"})
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CPF,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xNome"})
    VCorretagem: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vCorretagem"})

@dataclass(kw_only=True, slots=True)
class TGRed:
    PRedAliq: TDec0304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi pRedAliq"})
    PAliqEfet: TDec0304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi pAliqEfet"})

@dataclass(kw_only=True, slots=True)
class TGTribCompraGov:
    PAliqIBSUF: TDec0304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi pAliqIBSUF"})
    VTribIBSUF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vTribIBSUF"})
    PAliqIBSMun: TDec0304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi pAliqIBSMun"})
    VTribIBSMun: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vTribIBSMun"})
    PAliqCBS: TDec0304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi pAliqCBS"})
    VTribCBS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vTribCBS"})

@dataclass(kw_only=True, slots=True)
class TIBSCBS:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CST"})
    CClassTrib: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cClassTrib"})
    GIBSCBS: TGIBSCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gIBSCBS,omitempty"})
    GEstornoCred: TGEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTransic:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CST"})
    CClassTrib: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cClassTrib"})
    GExigSusp: TGExigSusp | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gExigSusp,omitempty"})
    GIBSCBSTransic: TGIBSCBSTransic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gIBSCBSTransic"})
TIPv4 = str
TIe = str
TIeDest = str
TJust = str
TLatitude = str
TLongitude = str
TMed = str
TModNFeABI = str
TMotivo = str
TNF = str
TNSU = str
TNome = str

@dataclass(kw_only=True, slots=True)
class TProcEvento:
    Versao: TVerEvento = field(metadata={"xml": "versao,attr"})
    IpTransmissor: str | None = field(default=None, metadata={"xml": "ipTransmissor,attr,omitempty"})
    NPortaCon: str | None = field(default=None, metadata={"xml": "nPortaCon,attr,omitempty"})
    DhConexao: str | None = field(default=None, metadata={"xml": "dhConexao,attr,omitempty"})
    EventoNFeABI: TEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi eventoNFeABI"})
    RetEventoNFeABI: TRetEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi retEventoNFeABI"})
TProt = str

@dataclass(kw_only=True, slots=True)
class TProtNFeABIInfProt:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tpAmb"})
    VerAplic: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi verAplic"})
    ChNFeABI: TChNFeABI = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi chNFeABI"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi dhRecbto"})
    NProt: TProt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi nProt,omitempty"})
    DigVal: DigestValueType | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi digVal,omitempty"})
    CStat: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cStat"})
    XMotivo: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xMotivo"})

@dataclass(kw_only=True, slots=True)
class TProtNFeABI:
    Versao: TVerNFeABI = field(metadata={"xml": "versao,attr"})
    InfProt: TProtNFeABIInfProt = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi infProt"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})
TRec = str

@dataclass(kw_only=True, slots=True)
class TRetEventoInfEvento:
    ID: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi Id,omitempty"})
    TpAmb: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tpAmb"})
    VerAplic: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi verAplic"})
    COrgao: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cOrgao"})
    CStat: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cStat"})
    XMotivo: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xMotivo"})
    ChNFeABI: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi chNFeABI,omitempty"})
    TpEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tpEvento,omitempty"})
    XEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xEvento,omitempty"})
    NSeqEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi nSeqEvento,omitempty"})
    DhRegEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi dhRegEvento,omitempty"})
    NProt: TProt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi nProt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetEvento:
    Versao: TVerEvento = field(metadata={"xml": "versao,attr"})
    InfEvento: TRetEventoInfEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi infEvento"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetNFeABI:
    Versao: TVerNFeABI = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tpAmb"})
    VerAplic: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi verAplic"})
    CStat: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cStat"})
    XMotivo: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xMotivo"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cUF"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi dhRecbto"})
    ProtNFeABI: TProtNFeABI | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi protNFeABI,omitempty"})
TSeq1a99 = str
TSerie = str
TServ = str
TStat = str
TString = str
TUF = str
TUFSemEX = str
TVerAplic = str
TVerEvento = str
TVerNFeABI = str
Tano = str
TcClassTribIBSCBS = str
TtpEventoPagParcela = str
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
String = str

@dataclass(kw_only=True, slots=True)
class EvPagParcelaNFeABIContent:
    Versao: TVerEvento = field(metadata={"xml": "versao,attr"})
    DescEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi descEvento"})
    CdEventoPag: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cdEventoPag"})
    VParcela: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vParcela,omitempty"})
    VAcrescimos: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vAcrescimos,omitempty"})
    VTotalParcela: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vTotalParcela,omitempty"})
    VOrigParcela: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vOrigParcela,omitempty"})
    VAcrescParcela: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vAcrescParcela,omitempty"})
    DataPag: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi dataPag"})
    CST: TCSTIBSCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CST"})
    CClassTrib: TcClassTribIBSCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cClassTrib"})
    GIBSCBS: TGIBSCBSEventoPagParcela = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gIBSCBS"})

@dataclass(kw_only=True, slots=True)
class EvPagParcelaNFeABI:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi evPagParcelaNFeABI"})
    Content: EvPagParcelaNFeABIContent = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
