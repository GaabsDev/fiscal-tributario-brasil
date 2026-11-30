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
TCRT = str
TChDFe = str
TCNPJ = str
TCNPJOpc = str
TCNPJVar = str
TCodMunIBGE = str
TCodUFIBGE = str
TCodUFIBGEEX = str
TCompet = str
TCPF = str
TCPFVar = str

@dataclass(kw_only=True, slots=True)
class TDCeInfDCeIde:
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce cUF"})
    CDC: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce cDC"})
    Mod: TModDCe = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce mod"})
    Serie: TSerie = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce serie"})
    NDC: TNF = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce nDC"})
    DhEmi: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce dhEmi"})
    TpEmis: TtpEmis = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce tpEmis"})
    TpEmit: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce tpEmit"})
    NSiteAutoriz: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce nSiteAutoriz"})
    CDV: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce cDV"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce tpAmb"})
    VerProc: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce verProc"})

@dataclass(kw_only=True, slots=True)
class TDCeInfDCeEmit:
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce CPF,omitempty"})
    IDOutros: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce idOutros,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xNome"})
    EnderEmit: TEndeEmi = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce enderEmit"})

@dataclass(kw_only=True, slots=True)
class TDCeInfDCeFisco:
    CNPJ: TCNPJOpc = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce CNPJ"})
    XOrgao: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xOrgao"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce UF"})

@dataclass(kw_only=True, slots=True)
class TDCeInfDCeMarketplace:
    CNPJ: TCNPJOpc = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce CNPJ"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xNome"})
    Site: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce Site"})

@dataclass(kw_only=True, slots=True)
class TDCeInfDCeTransportadora:
    CNPJ: TCNPJOpc = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce CNPJ"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xNome"})

@dataclass(kw_only=True, slots=True)
class TDCeInfDCeECT:
    CNPJ: TCNPJOpc = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce CNPJ"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xNome"})

@dataclass(kw_only=True, slots=True)
class TDCeInfDCeDest:
    CNPJ: TCNPJOpc | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce CPF,omitempty"})
    IDOutros: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce idOutros,omitempty"})
    XNome: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xNome"})
    EnderDest: TEndeDest = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce enderDest"})

@dataclass(kw_only=True, slots=True)
class TDCeInfDCeAutXML:
    CNPJ: TCNPJ | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce CNPJ,omitempty"})
    CPF: TCPF | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce CPF,omitempty"})

@dataclass(kw_only=True, slots=True)
class TDCeInfDCeDetProd:
    XProd: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xProd"})
    NCM: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce NCM"})
    QCom: TDec1104Opc = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce qCom"})
    VUnCom: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce vUnCom"})
    VProd: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce vProd"})

@dataclass(kw_only=True, slots=True)
class TDCeInfDCeDet:
    NItem: str = field(metadata={"xml": "nItem,attr"})
    Prod: TDCeInfDCeDetProd = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce prod"})
    InfAdProd: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce infAdProd,omitempty"})

@dataclass(kw_only=True, slots=True)
class TDCeInfDCeTotal:
    VDC: TDec1302 = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce vDC"})

@dataclass(kw_only=True, slots=True)
class TDCeInfDCeTransp:
    ModTrans: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce modTrans"})
    CNPJTransp: TCNPJOpc = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce CNPJTransp"})

@dataclass(kw_only=True, slots=True)
class TDCeInfDCeInfAdicObsEmit:
    XCampo: str | None = field(default=None, metadata={"xml": "xCampo,attr,omitempty"})
    XTexto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xTexto"})

@dataclass(kw_only=True, slots=True)
class TDCeInfDCeInfAdicObsFisco:
    XCampo: str | None = field(default=None, metadata={"xml": "xCampo,attr,omitempty"})
    XTexto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xTexto"})

@dataclass(kw_only=True, slots=True)
class TDCeInfDCeInfAdicObsMarketplace:
    XCampo: str | None = field(default=None, metadata={"xml": "xCampo,attr,omitempty"})
    XTexto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xTexto"})

@dataclass(kw_only=True, slots=True)
class TDCeInfDCeInfAdicObsECT:
    XCampo: str | None = field(default=None, metadata={"xml": "xCampo,attr,omitempty"})
    XTexto: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xTexto"})

@dataclass(kw_only=True, slots=True)
class TDCeInfDCeInfAdic:
    InfAdFisco: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce infAdFisco,omitempty"})
    InfCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce infCpl,omitempty"})
    InfAdMarketplace: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce infAdMarketplace,omitempty"})
    InfAdECT: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce infAdECT,omitempty"})
    ObsEmit: list[TDCeInfDCeInfAdicObsEmit] = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce obsEmit,omitempty"})
    ObsFisco: list[TDCeInfDCeInfAdicObsFisco] = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce obsFisco,omitempty"})
    ObsMarketplace: list[TDCeInfDCeInfAdicObsMarketplace] = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce obsMarketplace,omitempty"})
    ObsECT: list[TDCeInfDCeInfAdicObsECT] = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce obsECT,omitempty"})

@dataclass(kw_only=True, slots=True)
class TDCeInfDCeInfDec:
    XObs1: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xObs1"})
    XObs2: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xObs2"})

@dataclass(kw_only=True, slots=True)
class TDCeInfDCe:
    Versao: TVerDCe = field(metadata={"xml": "versao,attr"})
    ID: str = field(metadata={"xml": "Id,attr"})
    Ide: TDCeInfDCeIde = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce ide"})
    Emit: TDCeInfDCeEmit = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce emit"})
    Fisco: TDCeInfDCeFisco | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce Fisco,omitempty"})
    Marketplace: TDCeInfDCeMarketplace | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce Marketplace,omitempty"})
    Transportadora: TDCeInfDCeTransportadora | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce Transportadora,omitempty"})
    ECT: TDCeInfDCeECT | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce ECT,omitempty"})
    Dest: TDCeInfDCeDest = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce dest"})
    AutXML: list[TDCeInfDCeAutXML] = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce autXML,omitempty"})
    Det: list[TDCeInfDCeDet] = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce det,omitempty"})
    Total: TDCeInfDCeTotal = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce total"})
    Transp: TDCeInfDCeTransp = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce transp"})
    InfAdic: TDCeInfDCeInfAdic | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce infAdic,omitempty"})
    InfDec: TDCeInfDCeInfDec = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce infDec"})

@dataclass(kw_only=True, slots=True)
class TDCeInfSolicDCe:
    XSolic: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xSolic"})

@dataclass(kw_only=True, slots=True)
class TDCeInfDCeSupl:
    QRCodDCe: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce qrCodDCe"})
    URLChave: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce urlChave"})

@dataclass(kw_only=True, slots=True)
class TDCe:
    InfDCe: TDCeInfDCe = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce infDCe"})
    InfSolicDCe: TDCeInfSolicDCe = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce infSolicDCe"})
    InfDCeSupl: TDCeInfDCeSupl = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce infDCeSupl"})
    Signature: SignatureType = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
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
TDoc = str
TEmail = str

@dataclass(kw_only=True, slots=True)
class TEndeDest:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xMun"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce UF"})
    CEP: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce CEP"})
    CPais: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce cPais"})
    XPais: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xPais"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce fone,omitempty"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce email,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEndeEmi:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xMun"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce UF"})
    CEP: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce CEP"})
    CPais: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce cPais"})
    XPais: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xPais"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce fone,omitempty"})

@dataclass(kw_only=True, slots=True)
class TEndereco:
    XLgr: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xLgr"})
    Nro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce nro"})
    XCpl: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce xCpl,omitempty"})
    XBairro: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xBairro"})
    CMun: TCodMunIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce cMun"})
    XMun: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xMun"})
    CEP: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce CEP,omitempty"})
    UF: TUF = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce UF"})
    CPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce cPais,omitempty"})
    XPais: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce xPais,omitempty"})
    Fone: str | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce fone,omitempty"})
    Email: TEmail | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce email,omitempty"})
TFinDCe = str
TIPv4 = str
TIe = str
TIeDest = str

@dataclass(kw_only=True, slots=True)
class TImp:
    pass
TJust = str
TLatitude = str
TLongitude = str
TMed = str
TModDCe = str
TMotivo = str
TNF = str
TNSU = str
TProcEmi = str
TProt = str

@dataclass(kw_only=True, slots=True)
class TProtDCeInfProt:
    ID: ID | None = field(default=None, metadata={"xml": "Id,attr,omitempty"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce verAplic"})
    ChDCe: TChDFe = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce chDCe"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce dhRecbto"})
    NProt: TProt | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce nProt,omitempty"})
    DigVal: DigestValueType | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce digVal,omitempty"})
    CStat: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xMotivo"})

@dataclass(kw_only=True, slots=True)
class TProtDCeInfFisco:
    CMsg: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce cMsg"})
    XMsg: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xMsg"})

@dataclass(kw_only=True, slots=True)
class TProtDCe:
    Versao: TVerDCe = field(metadata={"xml": "versao,attr"})
    InfProt: TProtDCeInfProt = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce infProt"})
    InfFisco: TProtDCeInfFisco | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce infFisco,omitempty"})
    Signature: SignatureType | None = field(default=None, metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature,omitempty"})
TRec = str

@dataclass(kw_only=True, slots=True)
class TRetDCe:
    Versao: TVerDCe = field(metadata={"xml": "versao,attr"})
    TpAmb: TAmb = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce tpAmb"})
    VerAplic: TVerAplic = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce verAplic"})
    CStat: TStat = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce cStat"})
    XMotivo: TMotivo = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce xMotivo"})
    CUF: TCodUFIBGE = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce cUF"})
    DhRecbto: TDateTimeUTC = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce dhRecbto"})
    ProtDCe: TProtDCe | None = field(default=None, metadata={"xml": "http://www.portalfiscal.inf.br/dce protDCe,omitempty"})
TSerie = str
TServ = str
TStat = str
TString = str
TTime = str
TUF = str
TUFSemEX = str
TUtilizacao = str
TVerAplic = str
TVerDCe = str
Tano = str
TtpEmis = str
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
class DCeProcContent:
    Versao: TVerDCe = field(metadata={"xml": "versao,attr"})
    IpTransmissor: TIPv4 | None = field(default=None, metadata={"xml": "ipTransmissor,attr,omitempty"})
    NPortaCon: str | None = field(default=None, metadata={"xml": "nPortaCon,attr,omitempty"})
    DhConexao: TDateTimeUTC | None = field(default=None, metadata={"xml": "dhConexao,attr,omitempty"})
    DCe: TDCe = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce DCe"})
    ProtDCe: TProtDCe = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce protDCe"})

@dataclass(kw_only=True, slots=True)
class DCeProc:
    XMLName: str = field(metadata={"xml": "http://www.portalfiscal.inf.br/dce dceProc"})
    Content: DCeProcContent = field(metadata={"xml": ""})

@dataclass(kw_only=True, slots=True)
class Signature:
    XMLName: str = field(metadata={"xml": "http://www.w3.org/2000/09/xmldsig# Signature"})
    Content: SignatureType = field(metadata={"xml": ""})
