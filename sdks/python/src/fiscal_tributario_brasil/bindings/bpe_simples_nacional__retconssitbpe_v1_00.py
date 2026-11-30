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
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TALCZFMCBSNFe:
    TpALCZFMCBS: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpALCZFMCBS"})
    NProcSuframa: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe nProcSuframa,omitempty"})
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TAjusteCompet:
    CompetApur: TCompetApur = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe competApur"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBS"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBS"})
TAmb = str

@dataclass(kw_only=True, slots=True)
class TBPeInfBPeIdeGMultaJuros:
    ChBPeRef: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe chBPeRef"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPeIde:
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cUF"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpAmb"})
    Mod: TModBPe = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe mod"})
    Serie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe serie"})
    NBP: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe nBP"})
    CBP: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cBP"})
    CDV: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cDV"})
    Modal: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe modal"})
    DhEmi: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe dhEmi"})
    TpEmis: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpEmis"})
    VerProc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe verProc"})
    TpBPe: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpBPe"})
    IndPres: TIndPres = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe indPres"})
    UFIni: TUFSemEX = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe UFIni"})
    CMunIni: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cMunIni"})
    UFFim: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe UFFim"})
    CMunFim: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cMunFim"})
    DhCont: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe dhCont,omitempty"})
    XJust: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe xJust,omitempty"})
    GCompraGov: TCompraGovReduzido | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gCompraGov,omitempty"})
    GMultaJuros: TBPeInfBPeIdeGMultaJuros | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gMultaJuros,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPeEmit:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNPJ"})
    IE: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe IE"})
    IEST: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe IEST,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xNome"})
    XFant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe xFant,omitempty"})
    IM: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe IM,omitempty"})
    CNAE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNAE,omitempty"})
    CRT: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CRT"})
    EnderEmit: TEndeEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe enderEmit"})
    TAR: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe TAR,omitempty"})
    ISUFEmit: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe ISUFEmit,omitempty"})
    TpRegimeIBSCBS: TRegimeIBSCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpRegimeIBSCBS,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPeComp:
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xNome"})
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe CPF,omitempty"})
    IDEstrangeiro: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe idEstrangeiro,omitempty"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe IE,omitempty"})
    EnderComp: TEndereco = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe enderComp"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPeAgencia:
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xNome"})
    CNPJ: TCNPJOpc = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNPJ"})
    EnderAgencia: TEndereco = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe enderAgencia"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPeInfBPeSub:
    ChBPe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe chBPe"})
    TpSub: TTipoSubstituicao = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpSub"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPeInfPassagemInfPassageiro:
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xNome"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe CPF,omitempty"})
    TpDoc: TDoc = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpDoc"})
    NDoc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe nDoc"})
    XDoc: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe xDoc,omitempty"})
    DNasc: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe dNasc,omitempty"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe fone,omitempty"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPeInfPassagem:
    CLocOrig: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cLocOrig"})
    XLocOrig: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xLocOrig"})
    CLocDest: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cLocDest"})
    XLocDest: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xLocDest"})
    DhEmb: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe dhEmb"})
    DhValidade: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe dhValidade"})
    InfPassageiro: TBPeInfBPeInfPassagemInfPassageiro | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infPassageiro,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPeInfViagemInfTravessia:
    TpVeiculo: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpVeiculo"})
    SitVeiculo: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe sitVeiculo"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPeInfViagem:
    CPercurso: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cPercurso"})
    XPercurso: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xPercurso"})
    TpViagem: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpViagem"})
    TpServ: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpServ"})
    TpAcomodacao: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpAcomodacao"})
    TpTrecho: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpTrecho"})
    DhViagem: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe dhViagem"})
    DhConexao: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe dhConexao,omitempty"})
    Prefixo: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe prefixo,omitempty"})
    Poltrona: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe poltrona,omitempty"})
    Plataforma: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe plataforma,omitempty"})
    InfTravessia: TBPeInfBPeInfViagemInfTravessia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infTravessia,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPeInfValorBPeComp:
    TpComp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpComp"})
    VComp: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vComp"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPeInfValorBPe:
    VBP: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBP"})
    VBPLiq: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBPLiq,omitempty"})
    VDesconto: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDesconto"})
    VPgto: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vPgto"})
    VTroco: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTroco"})
    TpDesconto: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpDesconto,omitempty"})
    XDesconto: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe xDesconto,omitempty"})
    CDesconto: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe cDesconto,omitempty"})
    Comp: list[TBPeInfBPeInfValorBPeComp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe Comp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPeImpICMSUFFim:
    VBCUFFim: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBCUFFim"})
    PFCPUFFim: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pFCPUFFim"})
    PICMSUFFim: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pICMSUFFim"})
    PICMSInter: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pICMSInter"})
    VFCPUFFim: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vFCPUFFim"})
    VICMSUFFim: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vICMSUFFim"})
    VICMSUFIni: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vICMSUFIni"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPeImp:
    ICMS: TImp = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe ICMS"})
    VTotTrib: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTotTrib,omitempty"})
    InfAdFisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty"})
    ICMSUFFim: TBPeInfBPeImpICMSUFFim | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe ICMSUFFim,omitempty"})
    IBSCBS: TTribBPe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe IBSCBS,omitempty"})
    VTotDFe: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTotDFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPePagCard:
    TpIntegra: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpIntegra"})
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNPJ,omitempty"})
    TBand: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe tBand,omitempty"})
    XBand: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe xBand,omitempty"})
    CAut: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe cAut,omitempty"})
    NsuTrans: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe nsuTrans,omitempty"})
    NsuHost: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe nsuHost,omitempty"})
    NParcelas: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe nParcelas,omitempty"})
    InfAdCard: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infAdCard,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPePag:
    TPag: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tPag"})
    XPag: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe xPag,omitempty"})
    NDocPag: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe nDocPag,omitempty"})
    VPag: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vPag"})
    Card: TBPeInfBPePagCard | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe card,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPePgtoVinc:
    Pgto: list[TPagamentoRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pgto,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPeAutXML:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe CPF,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPeInfAdic:
    InfAdFisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty"})
    InfCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infCpl,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPe:
    Versao: TVerBPe = field(metadata={"xml": "versao,attr"})
    ID: str = field(metadata={"xml": "Id,attr"})
    Ide: TBPeInfBPeIde = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe ide"})
    Emit: TBPeInfBPeEmit = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe emit"})
    Comp: TBPeInfBPeComp | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe comp,omitempty"})
    Agencia: TBPeInfBPeAgencia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe agencia,omitempty"})
    InfBPeSub: TBPeInfBPeInfBPeSub | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infBPeSub,omitempty"})
    InfPassagem: TBPeInfBPeInfPassagem = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe infPassagem"})
    InfViagem: list[TBPeInfBPeInfViagem] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe infViagem,omitempty"})
    InfValorBPe: TBPeInfBPeInfValorBPe = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe infValorBPe"})
    Imp: TBPeInfBPeImp = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe imp"})
    Pag: list[TBPeInfBPePag] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pag,omitempty"})
    PgtoVinc: TBPeInfBPePgtoVinc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe pgtoVinc,omitempty"})
    AutXML: list[TBPeInfBPeAutXML] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe autXML,omitempty"})
    InfAdic: TBPeInfBPeInfAdic | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infAdic,omitempty"})
    InfRespTec: TRespTec | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infRespTec,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeInfBPeSupl:
    QRCodBPe: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe qrCodBPe"})
    BoardPassBPe: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe boardPassBPe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPe:
    InfBPe: TBPeInfBPe = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe infBPe"})
    InfBPeSupl: TBPeInfBPeSupl = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe infBPeSupl"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPeIdeGMultaJuros:
    ChBPeRef: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe chBPeRef"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPeIde:
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cUF"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpAmb"})
    Mod: TModBPe = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe mod"})
    Serie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe serie"})
    NBP: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe nBP"})
    CBP: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cBP"})
    CDV: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cDV"})
    Modal: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe modal"})
    DhEmi: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe dhEmi"})
    TpEmis: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpEmis"})
    VerProc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe verProc"})
    TpBPe: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpBPe"})
    TpCompra: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpCompra"})
    IndPres: TIndPres = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe indPres"})
    UFIni: TUFSemEX = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe UFIni"})
    CMunIni: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cMunIni"})
    UFFim: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe UFFim"})
    CMunFim: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cMunFim"})
    DhCont: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe dhCont,omitempty"})
    XJust: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe xJust,omitempty"})
    NroBPIATA: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe nroBPIATA,omitempty"})
    GCompraGov: TCompraGovReduzido | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gCompraGov,omitempty"})
    GMultaJuros: TBPeTAInfBPeIdeGMultaJuros | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gMultaJuros,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPeEmit:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNPJ"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe IE,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xNome"})
    XFant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe xFant,omitempty"})
    CRT: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CRT"})
    EnderEmit: TEndeEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe enderEmit"})
    ISUFEmit: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe ISUFEmit,omitempty"})
    TpRegimeIBSCBS: TRegimeIBSCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpRegimeIBSCBS,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPeComp:
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xNome"})
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe CPF,omitempty"})
    IDEstrangeiro: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe idEstrangeiro,omitempty"})
    IE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe IE,omitempty"})
    EnderComp: TEndereco | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe enderComp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPeAgencia:
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xNome"})
    CNPJ: TCNPJOpc = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNPJ"})
    EnderAgencia: TEndereco = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe enderAgencia"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPeInfBPeSub:
    ChBPe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe chBPe"})
    TpSub: TTipoSubstituicaoTA = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpSub"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPeInfPassagemInfPassageiro:
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xNome"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe CPF,omitempty"})
    TpDoc: TDoc = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpDoc"})
    NDoc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe nDoc"})
    XDoc: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe xDoc,omitempty"})
    DNasc: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe dNasc,omitempty"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe fone,omitempty"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPeInfPassagem:
    DhEmb: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe dhEmb"})
    DhValidade: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe dhValidade"})
    InfPassageiro: TBPeTAInfBPeInfPassagemInfPassageiro | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infPassageiro,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPeInfViagem:
    NroVoo: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe nroVoo"})
    SiglaCiaOperVoo: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe SiglaCiaOperVoo"})
    TpViagem: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpViagem"})
    CAeroOrig: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cAeroOrig"})
    CAeroDest: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cAeroDest"})
    TpServ: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpServ"})
    TpAcomodacao: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpAcomodacao"})
    TpTrecho: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpTrecho"})
    DhViagem: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe dhViagem"})
    DhConexao: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe dhConexao,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPeInfValorBPeComp:
    TpComp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpComp"})
    VComp: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vComp"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPeInfValorBPe:
    VBP: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBP"})
    VBPLiq: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBPLiq,omitempty"})
    VDesconto: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDesconto"})
    VPgto: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vPgto"})
    VTroco: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTroco"})
    TpDesconto: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpDesconto,omitempty"})
    XDesconto: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe xDesconto,omitempty"})
    CDesconto: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe cDesconto,omitempty"})
    Comp: list[TBPeTAInfBPeInfValorBPeComp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe Comp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPeImp:
    IBSCBS: TTribBPe = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe IBSCBS"})
    VINSSRet: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vINSSRet,omitempty"})
    VTotTrib: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTotTrib,omitempty"})
    InfAdFisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty"})
    VTotDFe: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTotDFe"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPePagCard:
    TpIntegra: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpIntegra"})
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNPJ,omitempty"})
    TBand: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe tBand,omitempty"})
    XBand: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe xBand,omitempty"})
    CAut: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe cAut,omitempty"})
    NsuTrans: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe nsuTrans,omitempty"})
    NsuHost: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe nsuHost,omitempty"})
    NParcelas: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe nParcelas,omitempty"})
    InfAdCard: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infAdCard,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPePag:
    TPag: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tPag"})
    XPag: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe xPag,omitempty"})
    NDocPag: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe nDocPag,omitempty"})
    VPag: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vPag"})
    Card: TBPeTAInfBPePagCard | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe card,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPePgtoVinc:
    Pgto: list[TPagamentoRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pgto,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPeInfBPeVinculado:
    ChBPeMultiplo: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe chBPeMultiplo"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPeAutXML:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe CPF,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPeInfAdic:
    InfAdFisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty"})
    InfCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infCpl,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPe:
    Versao: TVerBPe = field(metadata={"xml": "versao,attr"})
    ID: str = field(metadata={"xml": "Id,attr"})
    Ide: TBPeTAInfBPeIde = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe ide"})
    Emit: TBPeTAInfBPeEmit = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe emit"})
    Comp: TBPeTAInfBPeComp | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe comp,omitempty"})
    Agencia: TBPeTAInfBPeAgencia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe agencia,omitempty"})
    InfBPeSub: TBPeTAInfBPeInfBPeSub | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infBPeSub,omitempty"})
    InfPassagem: TBPeTAInfBPeInfPassagem = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe infPassagem"})
    InfViagem: list[TBPeTAInfBPeInfViagem] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe infViagem,omitempty"})
    InfValorBPe: TBPeTAInfBPeInfValorBPe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infValorBPe,omitempty"})
    Imp: TBPeTAInfBPeImp | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe imp,omitempty"})
    Pag: list[TBPeTAInfBPePag] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pag,omitempty"})
    PgtoVinc: TBPeTAInfBPePgtoVinc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe pgtoVinc,omitempty"})
    InfBPeVinculado: TBPeTAInfBPeInfBPeVinculado | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infBPeVinculado,omitempty"})
    AutXML: list[TBPeTAInfBPeAutXML] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe autXML,omitempty"})
    InfAdic: TBPeTAInfBPeInfAdic | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infAdic,omitempty"})
    InfRespTec: TRespTec | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infRespTec,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTAInfBPeSupl:
    QRCodBPe: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe qrCodBPe"})

@dataclass(kw_only=True, slots=True)
class TBPeTA:
    InfBPe: TBPeTAInfBPe = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe infBPe"})
    InfBPeSupl: TBPeTAInfBPeSupl = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe infBPeSupl"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})

@dataclass(kw_only=True, slots=True)
class TBPeTMInfBPeIde:
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cUF"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpAmb"})
    Mod: TModBPe = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe mod"})
    Serie: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe serie"})
    NBP: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe nBP"})
    CBP: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cBP"})
    CDV: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cDV"})
    Modal: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe modal"})
    DhEmi: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe dhEmi"})
    DCompet: TData = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe dCompet"})
    TpEmis: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpEmis"})
    VerProc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe verProc"})
    TpBPe: TTipoBPeTM = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpBPe"})
    CFOP: TCFOP = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CFOP"})
    DhCont: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe dhCont,omitempty"})
    XJust: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe xJust,omitempty"})
    GCompraGov: TCompraGovReduzido | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gCompraGov,omitempty"})
    IndFornecimento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe indFornecimento,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTMInfBPeEmit:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNPJ"})
    IE: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe IE"})
    IEST: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe IEST,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xNome"})
    XFant: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe xFant,omitempty"})
    IM: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe IM,omitempty"})
    CNAE: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNAE,omitempty"})
    CRT: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CRT"})
    EnderEmit: TEndeEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe enderEmit"})
    TAR: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe TAR,omitempty"})
    ISUFEmit: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe ISUFEmit,omitempty"})
    TpRegimeIBSCBS: TRegimeIBSCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpRegimeIBSCBS,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTMInfBPeDetBPeTMDetImp:
    ICMS: TImp = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe ICMS"})
    InfAdFisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty"})
    IBSCBS: TTribBPe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe IBSCBS,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTMInfBPeDetBPeTMDetComp:
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xNome"})
    QComp: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe qComp"})

@dataclass(kw_only=True, slots=True)
class TBPeTMInfBPeDetBPeTMDet:
    NViagem: str = field(metadata={"xml": "nViagem,attr"})
    CMunIni: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cMunIni"})
    CMunFim: TCodMunIBGE | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe cMunFim,omitempty"})
    NContInicio: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe nContInicio,omitempty"})
    NContFim: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe nContFim,omitempty"})
    QPass: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe qPass"})
    VBP: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBP"})
    VBPLiq: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBPLiq,omitempty"})
    Imp: TBPeTMInfBPeDetBPeTMDetImp = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe imp"})
    Comp: list[TBPeTMInfBPeDetBPeTMDetComp] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe Comp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTMInfBPeDetBPeTM:
    IDEqpCont: str = field(metadata={"xml": "idEqpCont,attr"})
    UFIniViagem: TUFSemEX = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe UFIniViagem"})
    UFFimViagem: TUFSemEX | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe UFFimViagem,omitempty"})
    Placa: TPlaca | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe placa,omitempty"})
    Prefixo: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe prefixo,omitempty"})
    Det: list[TBPeTMInfBPeDetBPeTMDet] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe det,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTMInfBPeTotalICMSTot:
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBC"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vICMS"})

@dataclass(kw_only=True, slots=True)
class TBPeTMInfBPeTotal:
    QPass: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe qPass"})
    VBP: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBP"})
    VBPLiq: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBPLiq,omitempty"})
    ICMSTot: TBPeTMInfBPeTotalICMSTot = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe ICMSTot"})
    IBSCBSTot: TIBSCBSTot | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe IBSCBSTot,omitempty"})
    VTotDFe: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTotDFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTMInfBPePgtoVinc:
    Pgto: list[TPagamentoRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pgto,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTMInfBPeAutXML:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe CPF,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTMInfBPeInfAdic:
    InfAdFisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infAdFisco,omitempty"})
    InfCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infCpl,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTMInfBPe:
    Versao: TVerBPe = field(metadata={"xml": "versao,attr"})
    ID: str = field(metadata={"xml": "Id,attr"})
    Ide: TBPeTMInfBPeIde = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe ide"})
    Emit: TBPeTMInfBPeEmit = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe emit"})
    DetBPeTM: list[TBPeTMInfBPeDetBPeTM] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe detBPeTM,omitempty"})
    Total: TBPeTMInfBPeTotal = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe total"})
    PgtoVinc: TBPeTMInfBPePgtoVinc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe pgtoVinc,omitempty"})
    AutXML: list[TBPeTMInfBPeAutXML] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe autXML,omitempty"})
    InfAdic: TBPeTMInfBPeInfAdic | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infAdic,omitempty"})
    InfRespTec: TRespTec | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infRespTec,omitempty"})

@dataclass(kw_only=True, slots=True)
class TBPeTM:
    InfBPe: TBPeTMInfBPe = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe infBPe"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})

@dataclass(kw_only=True, slots=True)
class TCIBSGIBSUF:
    PIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pIBSUF"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gRed,omitempty"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TCIBSGIBSMun:
    PIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pIBSMun"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gRed,omitempty"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TCIBSGCBS:
    PCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pCBS"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gRed,omitempty"})
    GALCZFMCBS: TALCZFMCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gALCZFMCBS,omitempty"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBS"})

@dataclass(kw_only=True, slots=True)
class TCIBS:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBC"})
    GIBSUF: TCIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSUF"})
    GIBSMun: TCIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBS"})
    GCBS: TCIBSGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gCBS"})
    GTribRegular: TTribRegular | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTribRegular,omitempty"})
    GTribCompraGov: TTribCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTribCompraGov,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGIBSUF:
    PIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pIBSUF"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gRed,omitempty"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGIBSMun:
    PIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pIBSMun"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gRed,omitempty"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFeGCBS:
    PCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pCBS"})
    GDif: TDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDif,omitempty"})
    GDevTrib: TDevTrib | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gDevTrib,omitempty"})
    GRed: TRed | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gRed,omitempty"})
    GALCZFMCBS: TALCZFMCBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gALCZFMCBS,omitempty"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBS"})

@dataclass(kw_only=True, slots=True)
class TCIBSNFe:
    VBC: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBC"})
    GIBSUF: TCIBSNFeGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSUF"})
    GIBSMun: TCIBSNFeGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBS"})
    GCBS: TCIBSNFeGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gCBS"})
    GTribRegular: TTribRegular | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTribRegular,omitempty"})
    GTribCompraGov: TTribCompraGov | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTribCompraGov,omitempty"})
TCOrgaoIBGE = str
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
TCompetApur = str

@dataclass(kw_only=True, slots=True)
class TCompraGov:
    TpEnteGov: TEnteGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpEnteGov"})
    PRedutor: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pRedutor"})
    TpOperGov: TOperCompraGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpOperGov"})
    RefDFeAnt: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe refDFeAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCompraGovReduzido:
    TpEnteGov: TEnteGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpEnteGov"})
    PRedutor: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pRedutor"})
    TpOperGov: TOperCompraGov = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpOperGov"})
    RefDFeAnt: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe refDFeAnt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TConsSitBPe:
    Versao: TVerConsSitBPe = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpAmb"})
    XServ: TServ = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xServ"})
    ChBPe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe chBPe"})
TCPF = str
TCPFVar = str

@dataclass(kw_only=True, slots=True)
class TCredPres:
    PCredPres: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pCredPres"})
    VCredPres: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCredPres,omitempty"})
    VCredPresCondSus: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCredPresCondSus,omitempty"})

@dataclass(kw_only=True, slots=True)
class TCredPresIBSZFM:
    CompetApur: TCompetApur = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe competApur"})
    TpCredPresIBSZFM: TTpCredPresIBSZFM = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpCredPresIBSZFM"})
    VCredPresIBSZFM: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCredPresIBSZFM"})

@dataclass(kw_only=True, slots=True)
class TCredPresOper:
    VBCCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBCCredPres"})
    CCredPres: TcCredPres = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cCredPres"})
    GIBSCredPres: TCredPres | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCredPres,omitempty"})
    GCBSCredPres: TCredPres | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gCBSCredPres,omitempty"})
TData = str
TDateTimeUTC = str
TDec1104RTC = str
TDec1302RTC = str
TDec0302 = str
TDec0302Opc = str
TDec03020303 = str
TDec030204RTC = str
TDec0303 = str
TDec0803 = str
TDec0803Opc = str
TDec0804 = str
TDec0804Opc = str
TDec0906Opc = str
TDec1104 = str
TDec1104OpRTC = str
TDec1104Opc = str
TDec1203 = str
TDec1203Opc = str
TDec1204 = str
TDec1204Opc = str
TDec1302 = str
TDec1302Opc = str

@dataclass(kw_only=True, slots=True)
class TDevTrib:
    PDevTrib: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe pDevTrib,omitempty"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDevTrib"})

@dataclass(kw_only=True, slots=True)
class TDif:
    PDif: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pDif"})
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDif"})
TDoc = str
TEmail = str

@dataclass(kw_only=True, slots=True)
class TEndeEmi:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xMun"})
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe CEP,omitempty"})
    UF: TUFSemEX = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe UF"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe fone,omitempty"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEndereco:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xMun"})
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe CEP,omitempty"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe UF"})
    CPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe cPais,omitempty"})
    XPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe xPais,omitempty"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe fone,omitempty"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe email,omitempty"})
TEnteGov = str

@dataclass(kw_only=True, slots=True)
class TEnviBPe:
    Versao: TVerBPe = field(metadata={"xml": "versao,attr"})
    IDLote: TIDLote = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe idLote"})
    BPe: TBPe = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe BPe"})

@dataclass(kw_only=True, slots=True)
class TEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TEventoInfEventoDetEvento:
    VersaoEvento: str = field(metadata={"xml": "versaoEvento,attr"})
    Any: list[RawElement] = field(metadata={"xml": ",any"})

@dataclass(kw_only=True, slots=True)
class TEventoInfEvento:
    ID: str = field(metadata={"xml": "Id,attr"})
    COrgao: TCOrgaoIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cOrgao"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpAmb"})
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNPJ"})
    ChBPe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe chBPe"})
    DhEvento: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe dhEvento"})
    TpEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpEvento"})
    NSeqEvento: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe nSeqEvento"})
    DetEvento: TEventoInfEventoDetEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe detEvento"})

@dataclass(kw_only=True, slots=True)
class TEvento:
    Versao: TVerEvento = field(metadata={"xml": "versao,attr"})
    InfEvento: TEventoInfEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe infEvento"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
TForPag = str

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBSGIBSUF:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDevTrib"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBSGIBSMun:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDevTrib"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGIBS:
    GIBSUF: TIBSCBSMonoTotGIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSUF"})
    GIBSMun: TIBSCBSMonoTotGIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBS"})
    VCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCredPres"})
    VCredPresCondSus: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCredPresCondSus"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGCBS:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDevTrib"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBS"})
    VCredPres: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCredPres"})
    VCredPresCondSus: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCredPresCondSus"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGMono:
    VIBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMono"})
    VCBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSMono"})
    VIBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMonoReten"})
    VCBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSMonoReten"})
    VIBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMonoRet"})
    VCBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSMonoRet"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTotGEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSMonoTot:
    VBCIBSCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBCIBSCBS"})
    GIBS: TIBSCBSMonoTotGIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBS,omitempty"})
    GCBS: TIBSCBSMonoTotGCBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gCBS,omitempty"})
    GMono: TIBSCBSMonoTotGMono | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gMono,omitempty"})
    GEstornoCred: TIBSCBSMonoTotGEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBSGIBSUF:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDevTrib"})
    VIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSUF"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBSGIBSMun:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDevTrib"})
    VIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMun"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGIBS:
    GIBSUF: TIBSCBSTotGIBSGIBSUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSUF"})
    GIBSMun: TIBSCBSTotGIBSGIBSMun = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSMun"})
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBS"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGCBS:
    VDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDif"})
    VDevTrib: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vDevTrib"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBS"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGTribSN:
    VIBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSSN"})
    VCBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSSN"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTotGEstornoCred:
    VIBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSEstCred"})
    VCBSEstCred: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSEstCred"})

@dataclass(kw_only=True, slots=True)
class TIBSCBSTot:
    VBCIBSCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBCIBSCBS"})
    GIBS: TIBSCBSTotGIBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBS"})
    GCBS: TIBSCBSTotGCBS = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe gCBS"})
    GTribSN: TIBSCBSTotGTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTribSN,omitempty"})
    GEstornoCred: TIBSCBSTotGEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty"})
TIPv4 = str

@dataclass(kw_only=True, slots=True)
class TIS:
    CSTIS: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CSTIS"})
    CClassTribIS: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTribIS"})
    VBCIS: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBCIS,omitempty"})
    PIS: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe pIS,omitempty"})
    AdRemIS: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe adRemIS,omitempty"})
    UTrib: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe uTrib,omitempty"})
    QTrib: TDec1104OpRTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe qTrib,omitempty"})
    VIS: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIS,omitempty"})

@dataclass(kw_only=True, slots=True)
class TISTot:
    VIS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIS"})
TIDLote = str
TIe = str
TIeDest = str

@dataclass(kw_only=True, slots=True)
class TImpICMS00:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBC"})
    PICMS: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pICMS"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vICMS"})

@dataclass(kw_only=True, slots=True)
class TImpICMS20:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    PRedBC: TDec0302Opc = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pRedBC"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBC"})
    PICMS: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pICMS"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vICMS"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS45:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMS90:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    PRedBC: TDec0302Opc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe pRedBC,omitempty"})
    VBC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vBC"})
    PICMS: TDec0302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pICMS"})
    VICMS: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vICMS"})
    VCred: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCred,omitempty"})
    VICMSDeson: TDec1302 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vICMSDeson,omitempty"})
    CBenef: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe cBenef,omitempty"})

@dataclass(kw_only=True, slots=True)
class TImpICMSSN:
    CST: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    IndSN: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe indSN"})

@dataclass(kw_only=True, slots=True)
class TImp:
    ICMS00: TImpICMS00 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe ICMS00,omitempty"})
    ICMS20: TImpICMS20 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe ICMS20,omitempty"})
    ICMS45: TImpICMS45 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe ICMS45,omitempty"})
    ICMS90: TImpICMS90 | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe ICMS90,omitempty"})
    ICMSSN: TImpICMSSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe ICMSSN,omitempty"})
TIndDoacao = str
TIndPres = str
TJust = str
TLatitude = str
TLongitude = str
TMed = str
TModBPe = str
TModal = str

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoPadrao:
    QBCMono: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe qBCMono"})
    AdRemIBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe adRemIBS"})
    AdRemCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe adRemCBS"})
    VIBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMono"})
    VCBSMono: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSMono"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoReten:
    QBCMonoReten: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe qBCMonoReten"})
    AdRemIBSReten: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe adRemIBSReten"})
    VIBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMonoReten"})
    AdRemCBSReten: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe adRemCBSReten"})
    VCBSMonoReten: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSMonoReten"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoRet:
    QBCMonoRet: TDec1104RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe qBCMonoRet"})
    AdRemIBSRet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe adRemIBSRet"})
    VIBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMonoRet"})
    AdRemCBSRet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe adRemCBSRet"})
    VCBSMonoRet: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSMonoRet"})

@dataclass(kw_only=True, slots=True)
class TMonofasiaGMonoDif:
    PDifIBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pDifIBS"})
    VIBSMonoDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSMonoDif"})
    PDifCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pDifCBS"})
    VCBSMonoDif: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSMonoDif"})

@dataclass(kw_only=True, slots=True)
class TMonofasia:
    GMonoPadrao: TMonofasiaGMonoPadrao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gMonoPadrao,omitempty"})
    GMonoReten: TMonofasiaGMonoReten | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gMonoReten,omitempty"})
    GMonoRet: TMonofasiaGMonoRet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gMonoRet,omitempty"})
    GMonoDif: TMonofasiaGMonoDif | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gMonoDif,omitempty"})
    VTotIBSMonoItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTotIBSMonoItem"})
    VTotCBSMonoItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTotCBSMonoItem"})
TMotivo = str
TNF = str
TNSU = str
TOperCompraGov = str

@dataclass(kw_only=True, slots=True)
class TPagRef:
    RefDFe: list[TChDFeRTC] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe refDFe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TPagamentoRTC:
    NPag: str = field(metadata={"xml": "nPag,attr"})
    IDTransacao: str = field(metadata={"xml": "idTransacao,attr"})
    TpMeioPgto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpMeioPgto"})
    CNPJReceb: TCNPJRTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNPJReceb"})
    CNPJBasePSP: TCNPJBaseRTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNPJBasePSP"})
TPlaca = str
TProcEmi = str

@dataclass(kw_only=True, slots=True)
class TProcEvento:
    Versao: TVerEvento = field(metadata={"xml": "versao,attr"})
    IpTransmissor: TIPv4 | None = field(default=None, metadata={"xml": "ipTransmissor,attr,omitempty"})
    NPortaCon: str | None = field(default=None, metadata={"xml": "nPortaCon,attr,omitempty"})
    DhConexao: TDateTimeUTC | None = field(default=None, metadata={"xml": "dhConexao,attr,omitempty"})
    EventoBPe: TEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe eventoBPe"})
    RetEventoBPe: TRetEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe retEventoBPe"})
TProt = str

@dataclass(kw_only=True, slots=True)
class TProtBPeInfProt:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe verAplic"})
    ChBPe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe chBPe"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe dhRecbto"})
    NProt: TProt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe nProt,omitempty"})
    DigVal: DigestValueType | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe digVal,omitempty"})
    CStat: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xMotivo"})

@dataclass(kw_only=True, slots=True)
class TProtBPeInfFisco:
    CMsg: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cMsg"})
    XMsg: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xMsg"})

@dataclass(kw_only=True, slots=True)
class TProtBPe:
    Versao: TVerBPe = field(metadata={"xml": "versao,attr"})
    InfProt: TProtBPeInfProt = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe infProt"})
    InfFisco: TProtBPeInfFisco | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe infFisco,omitempty"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})
TRBSN = str
TRec = str

@dataclass(kw_only=True, slots=True)
class TRed:
    PRedAliq: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pRedAliq"})
    PAliqEfet: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pAliqEfet"})
TRegimeIBSCBS = str

@dataclass(kw_only=True, slots=True)
class TRespTec:
    CNPJ: TCNPJ = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CNPJ"})
    XContato: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xContato"})
    Email: TEmail = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe email"})
    Fone: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe fone"})
    IDCSRT: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe idCSRT,omitempty"})
    HashCSRT: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe hashCSRT,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetBPe:
    Versao: TVerBPe = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpAmb"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cUF"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xMotivo"})
    ProtBPe: TProtBPe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe protBPe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetConsSitBPe:
    Versao: TVerConsSitBPe = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xMotivo"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cUF"})
    ProtBPe: list[TProtBPe] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe protBPe,omitempty"})
    ProcEventoBPe: list[TProcEvento] = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe procEventoBPe,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetEventoInfEvento:
    ID: str | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe verAplic"})
    COrgao: TCOrgaoIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cOrgao"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe xMotivo"})
    ChBPe: TChDFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe chBPe,omitempty"})
    TpEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpEvento,omitempty"})
    XEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe xEvento,omitempty"})
    NSeqEvento: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe nSeqEvento,omitempty"})
    DhRegEvento: TDateTimeUTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe dhRegEvento,omitempty"})
    NProt: TProt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe nProt,omitempty"})

@dataclass(kw_only=True, slots=True)
class TRetEvento:
    Versao: str = field(metadata={"xml": "versao,attr"})
    InfEvento: TRetEventoInfEvento = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe infEvento"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})
TSegCodBarra = str
TSerie = str
TServ = str
TStat = str
TString = str
TStringRTC = str
TTime = str
TTipoBPe = str
TTipoBPeTM = str
TTipoOper = str
TTipoServ = str
TTipoSubstituicao = str
TTipoSubstituicaoTA = str

@dataclass(kw_only=True, slots=True)
class TTotalSN:
    VRBSNTot: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vRBSNTot"})
    VIBSSNTot: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSSNTot,omitempty"})
    VIBSSNtotPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSSNtotPendSusp,omitempty"})
    VCBSSNTot: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSSNTot,omitempty"})
    VCBSSNtotPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSSNtotPendSusp,omitempty"})
TTpCredPresIBSZFM = str

@dataclass(kw_only=True, slots=True)
class TTransfCred:
    VIBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBS"})
    VCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBS"})

@dataclass(kw_only=True, slots=True)
class TTribBPe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty"})
    GTribSN: TTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTribSN,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribCTe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty"})
    GTribSN: TTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTribSN,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribCompraGov:
    PAliqIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pAliqIBSUF"})
    VTribIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTribIBSUF"})
    PAliqIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pAliqIBSMun"})
    VTribIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTribIBSMun"})
    PAliqCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pAliqCBS"})
    VTribCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTribCBS"})

@dataclass(kw_only=True, slots=True)
class TTribItemSN:
    NItem: str = field(metadata={"xml": "nItem,attr"})
    VRBSNItem: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vRBSNItem"})
    TpRBSN: TRBSN = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe tpRBSN"})
    PIBSSN: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe pIBSSN,omitempty"})
    VIBSSN: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSSN,omitempty"})
    PCBSSN: TDec030204RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe pCBSSN,omitempty"})
    VCBSSN: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSSN,omitempty"})
    VIBSPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSPendSusp,omitempty"})
    VCBSPendSusp: TDec1302RTC | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSPendSusp,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNF3e:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFAg:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty"})
    GTribSN: TTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTribSN,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFCe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe indDoacao,omitempty"})
    GIBSCBS: TCIBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty"})
    GIBSCBSMono: TMonofasia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBSMono,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFCom:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty"})
    GTribSN: TTribSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTribSN,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFGas:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe indDoacao,omitempty"})
    GIBSCBS: TCIBS | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribNFe:
    CST: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CST"})
    CClassTrib: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTrib"})
    IndDoacao: TIndDoacao | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe indDoacao,omitempty"})
    GIBSCBS: TCIBSNFe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBS,omitempty"})
    GIBSCBSMono: TMonofasia | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSCBSMono,omitempty"})
    GTransfCred: TTransfCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gTransfCred,omitempty"})
    GAjusteCompet: TAjusteCompet | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gAjusteCompet,omitempty"})
    GEstornoCred: TEstornoCred | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gEstornoCred,omitempty"})
    GCredPresOper: TCredPresOper | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gCredPresOper,omitempty"})
    GCredPresIBSZFM: TCredPresIBSZFM | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gCredPresIBSZFM,omitempty"})

@dataclass(kw_only=True, slots=True)
class TTribRegular:
    CSTReg: TCST = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe CSTReg"})
    CClassTribReg: TcClassTrib = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe cClassTribReg"})
    PAliqEfetRegIBSUF: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pAliqEfetRegIBSUF"})
    VTribRegIBSUF: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTribRegIBSUF"})
    PAliqEfetRegIBSMun: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pAliqEfetRegIBSMun"})
    VTribRegIBSMun: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTribRegIBSMun"})
    PAliqEfetRegCBS: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pAliqEfetRegCBS"})
    VTribRegCBS: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vTribRegCBS"})

@dataclass(kw_only=True, slots=True)
class TTribSNGIBSSN:
    PIBSSN: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pIBSSN"})
    VIBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vIBSSN"})

@dataclass(kw_only=True, slots=True)
class TTribSNGCBSSN:
    PCBSSN: TDec030204RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe pCBSSN"})
    VCBSSN: TDec1302RTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe vCBSSN"})

@dataclass(kw_only=True, slots=True)
class TTribSN:
    GIBSSN: TTribSNGIBSSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gIBSSN,omitempty"})
    GCBSSN: TTribSNGCBSSN | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/bpe gCBSSN,omitempty"})
TUF = str
TUFSemEX = str
TVerAplic = str
TVerBPe = str
TVerConsSitBPe = str
TVerEvento = str
Tano = str
TcClassTrib = str
TcCredPres = str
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
String = str

@dataclass(kw_only=True, slots=True)
class RetConsSitBPe:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/bpe retConsSitBPe"})
    Content: TRetConsSitBPe = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
