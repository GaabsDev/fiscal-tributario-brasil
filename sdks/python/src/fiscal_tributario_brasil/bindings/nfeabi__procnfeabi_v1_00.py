from __future__ import annotations
from dataclasses import dataclass, field

@dataclass(kw_only=True, slots=True)
class RawElement:
    __fiscal_raw_xml__ = True
    XmlName: str
    Attrs: list[tuple[str, str]]
    InnerXML: str

@dataclass(kw_only=True, slots=True)
class GTorna:
    VTorna: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vTorna"})
    ImovelTorna: list[TImovel] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi imovelTorna,omitempty"})

@dataclass(kw_only=True, slots=True)
class TAdquirente:
    NAdquir: str = field(metadata={"xml": "nAdquir,attr"})
    IndDeclarante: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi indDeclarante,omitempty"})
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CPF,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xNome"})
    EnderAdquirente: TEndereco = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi enderAdquirente"})
    PAquisicao: TDec0304 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi pAquisicao,omitempty"})
    IndContrib: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi indContrib,omitempty"})
TAmb = str

@dataclass(kw_only=True, slots=True)
class TAutXML:
    NAutXML: String = field(metadata={"xml": "nAutXML,attr"})
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CPF,omitempty"})
TCOrgaoIBGE = str

@dataclass(kw_only=True, slots=True)
class TCadastroImovel:
    CCIB: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cCIB,omitempty"})
    IndIPTU: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi indIPTU,omitempty"})
    NIPTU: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi nIPTU,omitempty"})
    IndINCRA: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi indINCRA,omitempty"})
    NINCRA: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi nINCRA,omitempty"})
    IndRIP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi indRIP,omitempty"})
    NRIP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi nRIP,omitempty"})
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

@dataclass(kw_only=True, slots=True)
class TDetPagImovel:
    NDetPag: str = field(metadata={"xml": "nDetPag,attr"})
    TPag: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tPag"})
    XPag: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xPag,omitempty"})
    VPag: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vPag"})

@dataclass(kw_only=True, slots=True)
class TDetPagIncorpLote:
    NDetPag: String = field(metadata={"xml": "nDetPag,attr"})
    TParcela: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tParcela"})
    NParcela: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi nParcela"})
    XParcela: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xParcela,omitempty"})
TEmail = str

@dataclass(kw_only=True, slots=True)
class TEmit:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CPF,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xNome"})
    XFant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xFant,omitempty"})
    EnderEmit: TEndereco = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi enderEmit"})
    TpEmit: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tpEmit"})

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
class TGCont:
    DhCont: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi dhCont"})
    XJust: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xJust"})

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
class TGIncorpLote:
    IndIncorpLote: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi indIncorpLote"})
    CNPJempImob: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CNPJempImob,omitempty"})
    CCIBObra: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cCIBObra,omitempty"})
    CNO: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CNO,omitempty"})

@dataclass(kw_only=True, slots=True)
class TGInfPagAntecip:
    VPagAntecip: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vPagAntecip"})
    DtPagAntecip: TDate = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi dtPagAntecip"})
    IndCNPJempImob: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi indCNPJempImob"})
    CNPJempImob: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CNPJempImob,omitempty"})

@dataclass(kw_only=True, slots=True)
class TGInfTrib:
    GCompraGov: TGCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gCompraGov,omitempty"})
    IBSCBS: TIBSCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi IBSCBS"})

@dataclass(kw_only=True, slots=True)
class TGInfTribTransic:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CPF,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xNome"})
    IBSCBS: TIBSCBSTransic = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi IBSCBS"})

@dataclass(kw_only=True, slots=True)
class TGIntermedCorret:
    NCorretagem: str = field(metadata={"xml": "nCorretagem,attr"})
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CPF,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xNome"})
    VCorretagem: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vCorretagem"})

@dataclass(kw_only=True, slots=True)
class TGModNat:
    ModOper: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi modOper"})
    NatOper: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi natOper"})
    DetOper: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi detOper,omitempty"})

@dataclass(kw_only=True, slots=True)
class TGPagAntecipado:
    ChNFePagAnt: list[TChNFeABI] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi chNFePagAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TGRed:
    PRedAliq: TDec0304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi pRedAliq"})
    PAliqEfet: TDec0304 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi pAliqEfet"})

@dataclass(kw_only=True, slots=True)
class TGRedAjusteImovel:
    VInicial: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vInicial,omitempty"})
    VITBI: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vITBI,omitempty"})
    VLaudemio: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vLaudemio,omitempty"})
    VContrap: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vContrap,omitempty"})
    VRedAjusteImovel: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vRedAjusteImovel"})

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

@dataclass(kw_only=True, slots=True)
class TIde:
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cUF"})
    CNF: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cNF"})
    Mod: TModNFeABI = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi mod"})
    Serie: TSerie = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi serie"})
    NNF: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi nNF"})
    DhEmi: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi dhEmi"})
    TpNF: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tpNF"})
    TpImp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tpImp"})
    GModNat: TGModNat | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gModNat,omitempty"})
    TpEmis: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tpEmis"})
    NSiteAutoriz: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi nSiteAutoriz"})
    CDV: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cDV"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tpAmb"})
    FinNFe: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi finNFe"})
    TpPagAnt: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tpPagAnt,omitempty"})
    ProcEmi: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi procEmi"})
    VerProc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi verProc"})
    GCont: TGCont | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gCont,omitempty"})
TIe = str
TIeDest = str

@dataclass(kw_only=True, slots=True)
class TImovel:
    Tipo: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tipo"})
    Cadastro: TCadastroImovel = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cadastro"})
    EspImovel: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi espImovel"})
    XOutrosEspecies: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xOutrosEspecies,omitempty"})
    Enquadramento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi enquadramento"})
    EnderImovel: TEndereco = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi enderImovel"})
    ObsLocalImovel: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi obsLocalImovel,omitempty"})
    AreaTotal: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi areaTotal,omitempty"})
    UAreaTotal: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi uAreaTotal,omitempty"})
    CartorioRegistro: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cartorioRegistro,omitempty"})
    MatricTransc: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi matricTransc,omitempty"})

@dataclass(kw_only=True, slots=True)
class TInfAdic:
    InfAdFisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi infAdFisco,omitempty"})
    InfCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi infCpl,omitempty"})
    ObsCont: list[TObs] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi obsCont,omitempty"})
    ObsFisco: list[TObs] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi obsFisco,omitempty"})

@dataclass(kw_only=True, slots=True)
class TInfNFeABI:
    Versao: TVerNFeABI = field(metadata={"xml": "versao,attr"})
    ID: ID = field(metadata={"xml": "Id,attr"})
    Ide: TIde = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi ide"})
    NFref: list[TNFref] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi NFref,omitempty"})
    GPagAntecipado: TGPagAntecipado | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gPagAntecipado,omitempty"})
    Emit: TEmit = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi emit"})
    Transmit: list[TTransmit] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi transmit,omitempty"})
    Adquirente: list[TAdquirente] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi adquirente,omitempty"})
    Imovel: TImovel | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi imovel,omitempty"})
    AutXML: list[TAutXML] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi autXML,omitempty"})
    InfOper: TInfOper | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi infOper,omitempty"})
    GInfTrib: TGInfTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gInfTrib,omitempty"})
    GInfTribTransic: TGInfTribTransic | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gInfTribTransic,omitempty"})
    Pag: TPag | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi pag,omitempty"})
    Total: TTotal | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi total,omitempty"})
    InfAdic: TInfAdic | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi infAdic,omitempty"})
    InfRespTec: TInfRespTec = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi infRespTec"})

@dataclass(kw_only=True, slots=True)
class TInfNFeSupl:
    QRCode: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi qrCode"})
    URLChave: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi urlChave"})

@dataclass(kw_only=True, slots=True)
class TInfOper:
    PTransImovel: TDec0304 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi pTransImovel,omitempty"})
    VTotalOperacao: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vTotalOperacao"})
    IndTorna: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi indTorna,omitempty"})
    GTorna: GTorna | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gTorna,omitempty"})
    GIncorpLote: TGIncorpLote | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gIncorpLote,omitempty"})
    GRedAjusteImovel: TGRedAjusteImovel | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gRedAjusteImovel,omitempty"})
    IndRedSocial: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi indRedSocial,omitempty"})
    VRedSocial: TDec0702 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vRedSocial,omitempty"})
    Instrumento: TInstrumento = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi instrumento"})
    IndIntermedCorret: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi indIntermedCorret,omitempty"})
    GIntermedCorret: list[TGIntermedCorret] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi gIntermedCorret,omitempty"})

@dataclass(kw_only=True, slots=True)
class TInfRespTec:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CNPJ"})
    XContato: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xContato"})
    Email: TEmail = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi email"})
    Fone: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi fone"})

@dataclass(kw_only=True, slots=True)
class TInstrumento:
    TpInstrumento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tpInstrumento"})
    XOutrosInst: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xOutrosInst,omitempty"})
    DtInstrumento: TDate = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi dtInstrumento"})
TJust = str
TLatitude = str
TLongitude = str
TMed = str
TModNFeABI = str
TMotivo = str
TNF = str

@dataclass(kw_only=True, slots=True)
class TNFeABI:
    InfNFeABI: TInfNFeABI = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi infNFeABI"})
    InfNFeSupl: TInfNFeSupl = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi infNFeSupl"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})

@dataclass(kw_only=True, slots=True)
class TNFref:
    RefNFeABI: TChNFeABI = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi refNFeABI"})
TNSU = str

@dataclass(kw_only=True, slots=True)
class TObs:
    XCampo: String = field(metadata={"xml": "xCampo,attr"})
    XTexto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xTexto"})

@dataclass(kw_only=True, slots=True)
class TPag:
    DetPagImovel: list[TDetPagImovel] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi detPagImovel,omitempty"})
    DetPagIncorpLote: list[TDetPagIncorpLote] = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi detPagIncorpLote,omitempty"})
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
class TRetNFeABI:
    Versao: TVerNFeABI = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tpAmb"})
    VerAplic: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi verAplic"})
    CStat: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cStat"})
    XMotivo: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xMotivo"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi cUF"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi dhRecbto"})
    ProtNFeABI: TProtNFeABI | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi protNFeABI,omitempty"})
TSerie = str
TServ = str
TStat = str
TString = str

@dataclass(kw_only=True, slots=True)
class TTotal:
    VTotalOperacao: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vTotalOperacao,omitempty"})
    VOperacIndiv: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vOperacIndiv,omitempty"})
    TribTot: TTribTot = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi tribTot"})
    VNF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vNF"})

@dataclass(kw_only=True, slots=True)
class TTransmit:
    NTransmit: str = field(metadata={"xml": "nTransmit,attr"})
    IndDeclarante: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi indDeclarante,omitempty"})
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi CPF,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi xNome"})
    EnderTransmit: TEndereco | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi enderTransmit,omitempty"})
    PTransIndiv: TDec0304 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi pTransIndiv,omitempty"})
    IndContrib: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi indContrib,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribTot:
    VRedAjusteIndiv: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vRedAjusteIndiv"})
    VRedSocialIndiv: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vRedSocialIndiv"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vBC"})
    VIBSUF: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vIBSUF"})
    VIBSMun: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vIBSMun"})
    VCBS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi vCBS"})
TUF = str
TUFSemEX = str
TVerAplic = str
TVerNFeABI = str
Tano = str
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
class NFeABI:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi NFeABI"})
    Content: TNFeABI = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class NFeABIProcContent:
    Versao: TVerNFeABI = field(metadata={"xml": "versao,attr"})
    IpTransmissor: TIPv4 | None = field(default=None, metadata={"xml": "ipTransmissor,attr,omitempty"})
    NPortaCon: str | None = field(default=None, metadata={"xml": "nPortaCon,attr,omitempty"})
    DhConexao: TDateTimeUTC | None = field(default=None, metadata={"xml": "dhConexao,attr,omitempty"})
    NFeABI: TNFeABI = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi NFeABI"})
    ProtNFeABI: TProtNFeABI = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi protNFeABI"})

@dataclass(kw_only=True, slots=True)
class NFeABIProc:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/nfeabi nfeabiProc"})
    Content: NFeABIProcContent = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
