#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_nfgas__procnfgas_v1_00;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public sealed class TALCZFMCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public sealed class TALCZFMCBSNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpALCZFMCBS")]
    public required string TpALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas nProcSuframa,omitempty")]
    public string? NProcSuframa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public readonly record struct TAcessante(string Value);
public sealed class TAjusteCompet {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas competApur")]
    public required TCompetApur CompetApur { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public readonly record struct TAmb(string Value);
public readonly record struct TBand(string Value);
public sealed class TCIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pIBSUF")]
    public required TDec030204RTC PIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TCIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pIBSMun")]
    public required TDec030204RTC PIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TCIBSGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pCBS")]
    public required TDec030204RTC PCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gALCZFMCBS,omitempty")]
    public TALCZFMCBS? GALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TCIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBC")]
    public required TDec1302RTC VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSUF")]
    public required TCIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSMun")]
    public required TCIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gCBS")]
    public required TCIBSGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gTribRegular,omitempty")]
    public TTribRegular? GTribRegular { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gTribCompraGov,omitempty")]
    public TTribCompraGov? GTribCompraGov { get; init; }
}
public sealed class TCIBSNFeGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pIBSUF")]
    public required TDec030204RTC PIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TCIBSNFeGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pIBSMun")]
    public required TDec030204RTC PIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TCIBSNFeGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pCBS")]
    public required TDec030204RTC PCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gALCZFMCBS,omitempty")]
    public TALCZFMCBSNFe? GALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TCIBSNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBC")]
    public required TDec1302RTC VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSUF")]
    public required TCIBSNFeGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSMun")]
    public required TCIBSNFeGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gCBS")]
    public required TCIBSNFeGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gTribRegular,omitempty")]
    public TTribRegular? GTribRegular { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gTribCompraGov,omitempty")]
    public TTribCompraGov? GTribCompraGov { get; init; }
}
public readonly record struct TCOrgaoIBGE(string Value);
public readonly record struct TCST(string Value);
public readonly record struct TCateg(string Value);
public readonly record struct TCFOP(string Value);
public readonly record struct TChDFe(string Value);
public readonly record struct TChDFeRTC(string Value);
public readonly record struct TClasse(string Value);
public readonly record struct TCNPJ(string Value);
public readonly record struct TCNPJBaseRTC(string Value);
public readonly record struct TCNPJOpc(string Value);
public readonly record struct TCNPJRTC(string Value);
public readonly record struct TCodMunIBGE(string Value);
public readonly record struct TCodUFIBGE(string Value);
public readonly record struct TCodUFIBGEEX(string Value);
public readonly record struct TCompFat(string Value);
public readonly record struct TCompet(string Value);
public readonly record struct TCompetApur(string Value);
public sealed class TCompraGov {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpEnteGov")]
    public required TEnteGov TpEnteGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pRedutor")]
    public required TDec030204RTC PRedutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpOperGov")]
    public required TOperCompraGov TpOperGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas refDFeAnt,omitempty")]
    public required TChDFeRTC[] RefDFeAnt { get; init; }
}
public sealed class TCompraGovReduzido {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpEnteGov")]
    public required TEnteGov TpEnteGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pRedutor")]
    public required TDec030204RTC PRedutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpOperGov")]
    public required TOperCompraGov TpOperGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas refDFeAnt,omitempty")]
    public required TChDFeRTC[] RefDFeAnt { get; init; }
}
public readonly record struct TCPF(string Value);
public readonly record struct TCPFVar(string Value);
public sealed class TCredPres {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pCredPres")]
    public required TDec030204RTC PCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCredPres,omitempty")]
    public TDec1302RTC? VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCredPresCondSus,omitempty")]
    public TDec1302RTC? VCredPresCondSus { get; init; }
}
public sealed class TCredPresIBSZFM {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas competApur")]
    public required TCompetApur CompetApur { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpCredPresIBSZFM")]
    public required TTpCredPresIBSZFM TpCredPresIBSZFM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCredPresIBSZFM")]
    public required TDec1302RTC VCredPresIBSZFM { get; init; }
}
public sealed class TCredPresOper {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBCCredPres")]
    public required TDec1302RTC VBCCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cCredPres")]
    public required TcCredPres CCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSCredPres,omitempty")]
    public TCredPres? GIBSCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gCBSCredPres,omitempty")]
    public TCredPres? GCBSCredPres { get; init; }
}
public readonly record struct TData(string Value);
public readonly record struct TDateTimeUTC(string Value);
public readonly record struct TDec1104RTC(string Value);
public readonly record struct TDec1302RTC(string Value);
public readonly record struct TDec0302(string Value);
public readonly record struct TDec0302Opc(string Value);
public readonly record struct TDec03020303(string Value);
public readonly record struct TDec030204RTC(string Value);
public readonly record struct TDec0302a04(string Value);
public readonly record struct TDec0302a04Max100(string Value);
public readonly record struct TDec0302a04Opc(string Value);
public readonly record struct TDec0303(string Value);
public readonly record struct TDec0303Opc(string Value);
public readonly record struct TDec04020408(string Value);
public readonly record struct TDec0503(string Value);
public readonly record struct TDec0803(string Value);
public readonly record struct TDec0803Opc(string Value);
public readonly record struct TDec0804(string Value);
public readonly record struct TDec0804Opc(string Value);
public readonly record struct TDec0906(string Value);
public readonly record struct TDec0906Opc(string Value);
public readonly record struct TDec0908(string Value);
public readonly record struct TDec0908Opc(string Value);
public readonly record struct TDec11001104(string Value);
public readonly record struct TDec1104(string Value);
public readonly record struct TDec1104OpRTC(string Value);
public readonly record struct TDec1104Opc(string Value);
public readonly record struct TDec1203(string Value);
public readonly record struct TDec1203Opc(string Value);
public readonly record struct TDec1204(string Value);
public readonly record struct TDec1204Opc(string Value);
public readonly record struct TDec1302(string Value);
public readonly record struct TDec1302Opc(string Value);
public readonly record struct TDec13021304(string Value);
public readonly record struct TDec13021306(string Value);
public readonly record struct TDec13021308(string Value);
public readonly record struct TDec13021310(string Value);
public sealed class TDevTrib {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pDevTrib,omitempty")]
    public TDec030204RTC? PDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
}
public sealed class TDif {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pDif")]
    public required TDec030204RTC PDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vDif")]
    public required TDec1302RTC VDif { get; init; }
}
public readonly record struct TDoc(string Value);
public readonly record struct TEmail(string Value);
public sealed class TEmpresaSoft {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xContato")]
    public required string XContato { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas email")]
    public required TEmail Email { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas fone")]
    public required string Fone { get; init; }
}
public sealed class TEndeEmi {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CEP")]
    public required string CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas UF")]
    public required TUFSemEX UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas fone,omitempty")]
    public string? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas email,omitempty")]
    public TEmail? Email { get; init; }
}
public sealed class TEndereco {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CEP,omitempty")]
    public string? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas UF")]
    public required TUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cPais,omitempty")]
    public string? CPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xPais,omitempty")]
    public string? XPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas fone,omitempty")]
    public string? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas email,omitempty")]
    public TEmail? Email { get; init; }
}
public readonly record struct TEnteGov(string Value);
public sealed class TEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public readonly record struct TFaixa(string Value);
public readonly record struct TFase(string Value);
public readonly record struct TFat(string Value);
public readonly record struct TFatNF(string Value);
public readonly record struct TFinNF(string Value);
public readonly record struct TGrContrat(string Value);
public readonly record struct TGrMed(string Value);
public readonly record struct TGrMedGas(string Value);
public readonly record struct TGrpTensao(string Value);
public sealed class TIBSCBSMonoTotGIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TIBSCBSMonoTotGIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TIBSCBSMonoTotGIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSUF")]
    public required TIBSCBSMonoTotGIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSMun")]
    public required TIBSCBSMonoTotGIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCredPres")]
    public required TDec1302RTC VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCredPresCondSus")]
    public required TDec1302RTC VCredPresCondSus { get; init; }
}
public sealed class TIBSCBSMonoTotGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBS")]
    public required TDec1302RTC VCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCredPres")]
    public required TDec1302RTC VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCredPresCondSus")]
    public required TDec1302RTC VCredPresCondSus { get; init; }
}
public sealed class TIBSCBSMonoTotGMono {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSMono")]
    public required TDec1302RTC VIBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBSMono")]
    public required TDec1302RTC VCBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSMonoReten")]
    public required TDec1302RTC VIBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBSMonoReten")]
    public required TDec1302RTC VCBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSMonoRet")]
    public required TDec1302RTC VIBSMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBSMonoRet")]
    public required TDec1302RTC VCBSMonoRet { get; init; }
}
public sealed class TIBSCBSMonoTotGEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public sealed class TIBSCBSMonoTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBCIBSCBS")]
    public required TDec1302RTC VBCIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBS,omitempty")]
    public TIBSCBSMonoTotGIBS? GIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gCBS,omitempty")]
    public TIBSCBSMonoTotGCBS? GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gMono,omitempty")]
    public TIBSCBSMonoTotGMono? GMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty")]
    public TIBSCBSMonoTotGEstornoCred? GEstornoCred { get; init; }
}
public sealed class TIBSCBSTotGIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TIBSCBSTotGIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TIBSCBSTotGIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSUF")]
    public required TIBSCBSTotGIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSMun")]
    public required TIBSCBSTotGIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBS")]
    public required TDec1302RTC VIBS { get; init; }
}
public sealed class TIBSCBSTotGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TIBSCBSTotGEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public sealed class TIBSCBSTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBCIBSCBS")]
    public required TDec1302RTC VBCIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBS")]
    public required TIBSCBSTotGIBS GIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gCBS")]
    public required TIBSCBSTotGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty")]
    public TIBSCBSTotGEstornoCred? GEstornoCred { get; init; }
}
public readonly record struct TIPv4(string Value);
public sealed class TIS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CSTIS")]
    public required TCST CSTIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cClassTribIS")]
    public required TcClassTrib CClassTribIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBCIS,omitempty")]
    public TDec1302RTC? VBCIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pIS,omitempty")]
    public TDec030204RTC? PIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas adRemIS,omitempty")]
    public TDec030204RTC? AdRemIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas uTrib,omitempty")]
    public string? UTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas qTrib,omitempty")]
    public TDec1104OpRTC? QTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIS,omitempty")]
    public TDec1302RTC? VIS { get; init; }
}
public sealed class TISTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIS")]
    public required TDec1302RTC VIS { get; init; }
}
public readonly record struct TIe(string Value);
public readonly record struct TIeDest(string Value);
public sealed class TImpICMS00 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pICMS")]
    public required TDec0302 PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pFCP,omitempty")]
    public TDec0302a04Opc? PFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vFCP,omitempty")]
    public TDec1302? VFCP { get; init; }
}
public sealed class TImpICMS10 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas modBC")]
    public required string ModBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pICMS")]
    public required TDec0302 PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pFCP,omitempty")]
    public TDec0302a04Opc? PFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vFCP,omitempty")]
    public TDec1302? VFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas modBCST")]
    public required string ModBCST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pMVAST,omitempty")]
    public TDec0302a04Opc? PMVAST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBCST")]
    public required TDec1302 VBCST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pICMSST")]
    public required TDec0302 PICMSST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMSST")]
    public required TDec1302 VICMSST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pFCPST,omitempty")]
    public TDec0302a04Opc? PFCPST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vFCPST,omitempty")]
    public TDec1302? VFCPST { get; init; }
}
public sealed class TImpICMS20 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pRedBC")]
    public required TDec0302Opc PRedBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pICMS")]
    public required TDec0302 PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cBenef,omitempty")]
    public string? CBenef { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pFCP,omitempty")]
    public TDec0302a04Opc? PFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vFCP,omitempty")]
    public TDec1302? VFCP { get; init; }
}
public sealed class TImpICMS40 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpICMS51 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pICMS")]
    public required TDec0302 PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pDif")]
    public required TDec0302 PDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMSOp")]
    public required TDec1302 VICMSOp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMSDif")]
    public required TDec1302 VICMSDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpICMS60 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBCSTRet,omitempty")]
    public TDec1302? VBCSTRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pICMSSTRet,omitempty")]
    public TDec0302a04Opc? PICMSSTRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMSSubstituto,omitempty")]
    public TDec1302? VICMSSubstituto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMSSTRet,omitempty")]
    public TDec1302? VICMSSTRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBCFCPSTRet,omitempty")]
    public TDec1302? VBCFCPSTRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pFCPSTRet,omitempty")]
    public TDec0302a04Opc? PFCPSTRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vFCPSTRet,omitempty")]
    public TDec1302? VFCPSTRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pRedBCEfet,omitempty")]
    public TDec0302a04Opc? PRedBCEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBCEfet,omitempty")]
    public TDec1302? VBCEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pICMSEfet,omitempty")]
    public TDec0302a04Opc? PICMSEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMSEfet,omitempty")]
    public TDec1302? VICMSEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpICMS70 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas modBC")]
    public required string ModBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pRedBC")]
    public required TDec0302a04 PRedBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pICMS")]
    public required TDec0302a04 PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBCFCP,omitempty")]
    public TDec1302? VBCFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pFCP,omitempty")]
    public TDec0302a04Opc? PFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vFCP,omitempty")]
    public TDec1302? VFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas modBCST")]
    public required string ModBCST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pMVAST,omitempty")]
    public TDec0302a04Opc? PMVAST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pRedBCST,omitempty")]
    public TDec0302a04Opc? PRedBCST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBCST")]
    public required TDec1302 VBCST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pICMSST")]
    public required TDec0302a04 PICMSST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMSST")]
    public required TDec1302 VICMSST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBCFCPST,omitempty")]
    public TDec1302? VBCFCPST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pFCPST,omitempty")]
    public TDec0302a04Opc? PFCPST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vFCPST,omitempty")]
    public TDec1302? VFCPST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas motDesICMS,omitempty")]
    public string? MotDesICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas indDeduzDeson,omitempty")]
    public string? IndDeduzDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMSSTDeson,omitempty")]
    public TDec1302? VICMSSTDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas motDesICMSST,omitempty")]
    public string? MotDesICMSST { get; init; }
}
public sealed class TImpICMS90 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBC,omitempty")]
    public TDec1302? VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pICMS,omitempty")]
    public TDec0302? PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMS,omitempty")]
    public TDec1302? VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cBenef,omitempty")]
    public string? CBenef { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pFCP,omitempty")]
    public TDec0302a04Opc? PFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vFCP,omitempty")]
    public TDec1302? VFCP { get; init; }
}
public sealed class TImpGICMSPrevistoPagtoAntecip {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMSPrevisto")]
    public required TDec1302 VICMSPrevisto { get; init; }
}
public sealed class TImpPIS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pPIS")]
    public required TDec0302a04 PPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vPIS")]
    public required TDec1302 VPIS { get; init; }
}
public sealed class TImpCOFINS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pCOFINS")]
    public required TDec0302a04 PCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCOFINS")]
    public required TDec1302 VCOFINS { get; init; }
}
public sealed class TImpRetTrib {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vRetPIS")]
    public required TDec13021308 VRetPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vRetCofins")]
    public required TDec13021308 VRetCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vRetCSLL")]
    public required TDec13021308 VRetCSLL { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIRRF")]
    public required TDec13021308 VIRRF { get; init; }
}
public sealed class TImpTxReg {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pTaxa")]
    public required TDec0302a04 PTaxa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vTaxa")]
    public required TDec1302 VTaxa { get; init; }
}
public sealed class TImp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas orig,omitempty")]
    public string? Orig { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas ICMS00,omitempty")]
    public TImpICMS00? ICMS00 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas ICMS10,omitempty")]
    public TImpICMS10? ICMS10 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas ICMS20,omitempty")]
    public TImpICMS20? ICMS20 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas ICMS40,omitempty")]
    public TImpICMS40? ICMS40 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas ICMS51,omitempty")]
    public TImpICMS51? ICMS51 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas ICMS60,omitempty")]
    public TImpICMS60? ICMS60 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas ICMS70,omitempty")]
    public TImpICMS70? ICMS70 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas ICMS90,omitempty")]
    public TImpICMS90? ICMS90 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gICMSPrevistoPagtoAntecip,omitempty")]
    public TImpGICMSPrevistoPagtoAntecip? GICMSPrevistoPagtoAntecip { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas indSemCST,omitempty")]
    public string? IndSemCST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas IBSCBS")]
    public required TTribNFGas IBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas PIS,omitempty")]
    public TImpPIS? PIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas COFINS,omitempty")]
    public TImpCOFINS? COFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas retTrib,omitempty")]
    public TImpRetTrib? RetTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas TxReg,omitempty")]
    public TImpTxReg? TxReg { get; init; }
}
public readonly record struct TIndDoacao(string Value);
public readonly record struct TIndIEDest(string Value);
public readonly record struct TJust(string Value);
public readonly record struct TLatitude(string Value);
public readonly record struct TLigacao(string Value);
public readonly record struct TLongitude(string Value);
public readonly record struct TMed(string Value);
public sealed class TMedida {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas uMed")]
    public required TUMed UMed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vMed")]
    public required TDec13021304 VMed { get; init; }
}
public readonly record struct TModNF(string Value);
public readonly record struct TModTar(string Value);
public sealed class TMonofasiaGMonoPadrao {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas qBCMono")]
    public required TDec1104RTC QBCMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas adRemIBS")]
    public required TDec030204RTC AdRemIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas adRemCBS")]
    public required TDec030204RTC AdRemCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSMono")]
    public required TDec1302RTC VIBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBSMono")]
    public required TDec1302RTC VCBSMono { get; init; }
}
public sealed class TMonofasiaGMonoReten {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas qBCMonoReten")]
    public required TDec1104RTC QBCMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas adRemIBSReten")]
    public required TDec030204RTC AdRemIBSReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSMonoReten")]
    public required TDec1302RTC VIBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas adRemCBSReten")]
    public required TDec030204RTC AdRemCBSReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBSMonoReten")]
    public required TDec1302RTC VCBSMonoReten { get; init; }
}
public sealed class TMonofasiaGMonoRet {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas qBCMonoRet")]
    public required TDec1104RTC QBCMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas adRemIBSRet")]
    public required TDec030204RTC AdRemIBSRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSMonoRet")]
    public required TDec1302RTC VIBSMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas adRemCBSRet")]
    public required TDec030204RTC AdRemCBSRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBSMonoRet")]
    public required TDec1302RTC VCBSMonoRet { get; init; }
}
public sealed class TMonofasiaGMonoDif {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pDifIBS")]
    public required TDec030204RTC PDifIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSMonoDif")]
    public required TDec1302RTC VIBSMonoDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pDifCBS")]
    public required TDec030204RTC PDifCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBSMonoDif")]
    public required TDec1302RTC VCBSMonoDif { get; init; }
}
public sealed class TMonofasia {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gMonoPadrao,omitempty")]
    public TMonofasiaGMonoPadrao? GMonoPadrao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gMonoReten,omitempty")]
    public TMonofasiaGMonoReten? GMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gMonoRet,omitempty")]
    public TMonofasiaGMonoRet? GMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gMonoDif,omitempty")]
    public TMonofasiaGMonoDif? GMonoDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vTotIBSMonoItem")]
    public required TDec1302RTC VTotIBSMonoItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vTotCBSMonoItem")]
    public required TDec1302RTC VTotCBSMonoItem { get; init; }
}
public readonly record struct TMotNaoLeitura(string Value);
public readonly record struct TMotSub(string Value);
public readonly record struct TMotivo(string Value);
public readonly record struct TNF(string Value);
public sealed class TNFGasInfNFGasIde {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas mod")]
    public required TModNF Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas serie")]
    public required TSerie Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas nNF")]
    public required TNF NNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cNF")]
    public required string CNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cDV")]
    public required string CDV { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas dhEmi")]
    public required TDateTimeUTC DhEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpEmis")]
    public required TtpEmis TpEmis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas nSiteAutoriz")]
    public required string NSiteAutoriz { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cMunFG")]
    public required TCodMunIBGE CMunFG { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas finNFGas")]
    public required TFinNF FinNFGas { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpFat")]
    public required TFatNF TpFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas verProc")]
    public required string VerProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas dhCont,omitempty")]
    public TDateTimeUTC? DhCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xJust,omitempty")]
    public string? XJust { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gCompraGov,omitempty")]
    public TCompraGovReduzido? GCompraGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpPagAnt,omitempty")]
    public TPagAnt? TpPagAnt { get; init; }
}
public sealed class TNFGasInfNFGasEmit {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas IE")]
    public required TIe IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xFant,omitempty")]
    public string? XFant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas enderEmit")]
    public required TEndeEmi EnderEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas ISUFEmit,omitempty")]
    public string? ISUFEmit { get; init; }
}
public sealed class TNFGasInfNFGasDest {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas idOutros,omitempty")]
    public string? IDOutros { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas IE,omitempty")]
    public TIeDest? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas IM,omitempty")]
    public string? IM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cNIS,omitempty")]
    public string? CNIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas NB,omitempty")]
    public string? NB { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xNomeAdicional,omitempty")]
    public string? XNomeAdicional { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas enderDest")]
    public required TEndeEmi EnderDest { get; init; }
}
public sealed class TNFGasInfNFGasInstalacao {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas idInstalacao")]
    public required string IDInstalacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas idCodCliente,omitempty")]
    public string? IDCodCliente { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpInstalacao")]
    public required TLigacao TpInstalacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas nContrato,omitempty")]
    public string? NContrato { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpClasse")]
    public required TClasse TpClasse { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xClasse,omitempty")]
    public string? XClasse { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas latGPS,omitempty")]
    public TLatitude? LatGPS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas longGPS,omitempty")]
    public TLongitude? LongGPS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas codRoteiroLeitura,omitempty")]
    public string? CodRoteiroLeitura { get; init; }
}
public sealed class TNFGasInfNFGasGSubGNF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas serie")]
    public required string Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas nNF")]
    public required TNF NNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CompetEmis")]
    public required TCompet CompetEmis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CompetApur")]
    public required TCompet CompetApur { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas hash115,omitempty")]
    public string? Hash115 { get; init; }
}
public sealed class TNFGasInfNFGasGSub {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas chNFGas,omitempty")]
    public TChDFe? ChNFGas { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gNF,omitempty")]
    public TNFGasInfNFGasGSubGNF? GNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas motSub")]
    public required TMotSub MotSub { get; init; }
}
public sealed class TNFGasInfNFGasGVolContrat {
    [FiscalTributarioBrasil.XmlField("nContrat,attr")]
    public required string NContrat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpVolContrat")]
    public required TGrContrat TpVolContrat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas qUnidContrat")]
    public required TDec13021306 QUnidContrat { get; init; }
}
public sealed class TNFGasInfNFGasGMed {
    [FiscalTributarioBrasil.XmlField("nMed,attr")]
    public required string NMed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas idEqp")]
    public required string IDEqp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas dMedAnt")]
    public required TData DMedAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vMedAnt")]
    public required TDec13021304 VMedAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas dMedAtu")]
    public required TData DMedAtu { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vMedAtu")]
    public required TDec13021304 VMedAtu { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas dMedProx,omitempty")]
    public TData? DMedProx { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpEqp")]
    public required string TpEqp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpMedidor,omitempty")]
    public string? TpMedidor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas descPontoCons,omitempty")]
    public string? DescPontoCons { get; init; }
}
public sealed class TNFGasInfNFGasDetGNormalGTarif {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas dIniTarif")]
    public required TData DIniTarif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas dFimTarif,omitempty")]
    public TData? DFimTarif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas nAto")]
    public required string NAto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas anoAto")]
    public required string AnoAto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpFaixaCons")]
    public required TFaixa TpFaixaCons { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vTarifAplic")]
    public required string VTarifAplic { get; init; }
}
public sealed class TNFGasInfNFGasDetGNormalProdGMedicao {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas nMed")]
    public required string NMed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas nContrat,omitempty")]
    public string? NContrat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gMedida,omitempty")]
    public TMedida? GMedida { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpMotNaoLeitura,omitempty")]
    public TMotNaoLeitura? TpMotNaoLeitura { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xMotNaoLeitura,omitempty")]
    public string? XMotNaoLeitura { get; init; }
}
public sealed class TNFGasInfNFGasDetGNormalProdGPagAntecipado {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas chDFePagAnt")]
    public required TChDFe ChDFePagAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas nItemPagAnt,omitempty")]
    public string? NItemPagAnt { get; init; }
}
public sealed class TNFGasInfNFGasDetGNormalProd {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas indOrigemQtd")]
    public required TOrigemQtd IndOrigemQtd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gMedicao,omitempty")]
    public TNFGasInfNFGasDetGNormalProdGMedicao? GMedicao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cProd")]
    public required string CProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xProd")]
    public required string XProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cClass")]
    public required string CClass { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CFOP,omitempty")]
    public TCFOP? CFOP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas uMed")]
    public required TUMedItem UMed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas qFaturada")]
    public required TDec11001104 QFaturada { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vItem")]
    public required TDec13021310 VItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas fatorPCS,omitempty")]
    public TDec11001104? FatorPCS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas fatorPTZ,omitempty")]
    public TDec11001104? FatorPTZ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas fatorP,omitempty")]
    public TDec11001104? FatorP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas fatorT,omitempty")]
    public TDec11001104? FatorT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vProd")]
    public required TDec13021310 VProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vItemLiq,omitempty")]
    public TDec13021310? VItemLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vProdLiq,omitempty")]
    public TDec13021310? VProdLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas indDevolucao,omitempty")]
    public string? IndDevolucao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gPagAntecipado,omitempty")]
    public TNFGasInfNFGasDetGNormalProdGPagAntecipado? GPagAntecipado { get; init; }
}
public sealed class TNFGasInfNFGasDetGNormalGProcRefGIBSCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBC")]
    public required TDec1302RTC VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TNFGasInfNFGasDetGNormalGProcRefGProc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpProc")]
    public required TProcesso TpProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas nProcesso")]
    public required string NProcesso { get; init; }
}
public sealed class TNFGasInfNFGasDetGNormalGProcRef {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vItem")]
    public required TDec13021310 VItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas qFaturada")]
    public required TDec11001104 QFaturada { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vProd")]
    public required TDec13021310 VProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas indDevolucao,omitempty")]
    public string? IndDevolucao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty")]
    public TNFGasInfNFGasDetGNormalGProcRefGIBSCBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gProc,omitempty")]
    public required TNFGasInfNFGasDetGNormalGProcRefGProc[] GProc { get; init; }
}
public sealed class TNFGasInfNFGasDetGNormal {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gTarif,omitempty")]
    public required TNFGasInfNFGasDetGNormalGTarif[] GTarif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas prod")]
    public required TNFGasInfNFGasDetGNormalProd Prod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas imposto")]
    public required TImp Imposto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gProcRef,omitempty")]
    public TNFGasInfNFGasDetGNormalGProcRef? GProcRef { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas infAdProd,omitempty")]
    public string? InfAdProd { get; init; }
}
public sealed class TNFGasInfNFGasDetGAgregadora {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cClass")]
    public required string CClass { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vTotDFe")]
    public required TDec1302 VTotDFe { get; init; }
}
public sealed class TNFGasInfNFGasDet {
    [FiscalTributarioBrasil.XmlField("nItem,attr")]
    public required string NItem { get; init; }
    [FiscalTributarioBrasil.XmlField("chNFGasAnt,attr,omitempty")]
    public TChDFe? ChNFGasAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("nItemAnt,attr,omitempty")]
    public string? NItemAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gNormal,omitempty")]
    public TNFGasInfNFGasDetGNormal? GNormal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gAgregadora,omitempty")]
    public TNFGasInfNFGasDetGAgregadora? GAgregadora { get; init; }
}
public sealed class TNFGasInfNFGasTotalICMSTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vICMSDeson")]
    public required TDec1302 VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vFCP")]
    public required TDec1302 VFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vBCST")]
    public required TDec1302 VBCST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vST")]
    public required TDec1302 VST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vFCPST")]
    public required TDec1302 VFCPST { get; init; }
}
public sealed class TNFGasInfNFGasTotalVRetTribTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vRetPIS")]
    public required TDec1302 VRetPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vRetCofins")]
    public required TDec1302 VRetCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vRetCSLL")]
    public required TDec1302 VRetCSLL { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIRRF")]
    public required TDec1302 VIRRF { get; init; }
}
public sealed class TNFGasInfNFGasTotal {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vProd")]
    public required TDec1302 VProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vProdLiq,omitempty")]
    public TDec1302? VProdLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas ICMSTot")]
    public required TNFGasInfNFGasTotalICMSTot ICMSTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vRetTribTot")]
    public required TNFGasInfNFGasTotalVRetTribTot VRetTribTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCOFINS")]
    public required TDec1302 VCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vPIS")]
    public required TDec1302 VPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vTxReg")]
    public required TDec1302 VTxReg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vNF")]
    public required TDec1302 VNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas IBSCBSTot")]
    public required TIBSCBSTot IBSCBSTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vTotDFe")]
    public required TDec1302 VTotDFe { get; init; }
}
public sealed class TNFGasInfNFGasPgtoVinc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pgto,omitempty")]
    public required TPagamentoRTC[] Pgto { get; init; }
}
public sealed class TNFGasInfNFGasGFatGPIX {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas urlQRCodePIX")]
    public required string URLQRCodePIX { get; init; }
}
public sealed class TNFGasInfNFGasGFat {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CompetFat")]
    public required TCompet CompetFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas dVencFat")]
    public required TData DVencFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas dApresFat,omitempty")]
    public TData? DApresFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas dProxLeitura")]
    public required TData DProxLeitura { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas nFat,omitempty")]
    public string? NFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas codBarras")]
    public required string CodBarras { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas codDebAuto,omitempty")]
    public string? CodDebAuto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas codBanco,omitempty")]
    public string? CodBanco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas codAgencia,omitempty")]
    public string? CodAgencia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas enderCorresp,omitempty")]
    public TEndeEmi? EnderCorresp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gPIX,omitempty")]
    public TNFGasInfNFGasGFatGPIX? GPIX { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas infAdFat,omitempty")]
    public string? InfAdFat { get; init; }
}
public sealed class TNFGasInfNFGasGAgenciaGHistConsGCons {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CompetFat")]
    public required TCompet CompetFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas uMed")]
    public required TUMed UMed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas qtdDias")]
    public required string QtdDias { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas medDiaria,omitempty")]
    public TDec13021304? MedDiaria { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas consumo,omitempty")]
    public TDec13021304? Consumo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vFat")]
    public required TDec13021304 VFat { get; init; }
}
public sealed class TNFGasInfNFGasGAgenciaGHistCons {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xHistorico")]
    public required string XHistorico { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gCons,omitempty")]
    public required TNFGasInfNFGasGAgenciaGHistConsGCons[] GCons { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas medMensal")]
    public required TDec13021304 MedMensal { get; init; }
}
public sealed class TNFGasInfNFGasGAgencia {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas nomeAgenciaAtend,omitempty")]
    public string? NomeAgenciaAtend { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas enderAgenciaAtend,omitempty")]
    public string? EnderAgenciaAtend { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas sitioAgenciaAtend,omitempty")]
    public string? SitioAgenciaAtend { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gHistCons,omitempty")]
    public required TNFGasInfNFGasGAgenciaGHistCons[] GHistCons { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas infAdReg,omitempty")]
    public string? InfAdReg { get; init; }
}
public sealed class TNFGasInfNFGasAutXML {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CPF,omitempty")]
    public TCPF? CPF { get; init; }
}
public sealed class TNFGasInfNFGasInfAdic {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas infAdFisco,omitempty")]
    public string? InfAdFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas infCpl,omitempty")]
    public required string[] InfCpl { get; init; }
}
public sealed class TNFGasInfNFGas {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFGas Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas ide")]
    public required TNFGasInfNFGasIde Ide { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas emit")]
    public required TNFGasInfNFGasEmit Emit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas dest")]
    public required TNFGasInfNFGasDest Dest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas instalacao,omitempty")]
    public TNFGasInfNFGasInstalacao? Instalacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gSub,omitempty")]
    public TNFGasInfNFGasGSub? GSub { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gVolContrat,omitempty")]
    public required TNFGasInfNFGasGVolContrat[] GVolContrat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gMed,omitempty")]
    public required TNFGasInfNFGasGMed[] GMed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas det,omitempty")]
    public required TNFGasInfNFGasDet[] Det { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas total")]
    public required TNFGasInfNFGasTotal Total { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pgtoVinc,omitempty")]
    public TNFGasInfNFGasPgtoVinc? PgtoVinc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gFat,omitempty")]
    public TNFGasInfNFGasGFat? GFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gAgencia,omitempty")]
    public TNFGasInfNFGasGAgencia? GAgencia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas autXML,omitempty")]
    public required TNFGasInfNFGasAutXML[] AutXML { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas infAdic,omitempty")]
    public TNFGasInfNFGasInfAdic? InfAdic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gRespTec,omitempty")]
    public TRespTec? GRespTec { get; init; }
}
public sealed class TNFGasInfNFGasSupl {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas qrCodNFGas")]
    public required string QRCodNFGas { get; init; }
}
public sealed class TNFGas {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas infNFGas")]
    public required TNFGasInfNFGas InfNFGas { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas infNFGasSupl")]
    public required TNFGasInfNFGasSupl InfNFGasSupl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public readonly record struct TNSU(string Value);
public readonly record struct TOperCompraGov(string Value);
public readonly record struct TOrigemQtd(string Value);
public readonly record struct TPagAnt(string Value);
public sealed class TPagRef {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas refDFe,omitempty")]
    public required TChDFeRTC[] RefDFe { get; init; }
}
public sealed class TPagamentoRTC {
    [FiscalTributarioBrasil.XmlField("nPag,attr")]
    public required string NPag { get; init; }
    [FiscalTributarioBrasil.XmlField("idTransacao,attr")]
    public required string IDTransacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpMeioPgto")]
    public required string TpMeioPgto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CNPJReceb")]
    public required TCNPJRTC CNPJReceb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CNPJBasePSP")]
    public required TCNPJBaseRTC CNPJBasePSP { get; init; }
}
public readonly record struct TPosTarSimples(string Value);
public readonly record struct TPosTarifCompleto(string Value);
public readonly record struct TProcEmi(string Value);
public readonly record struct TProcesso(string Value);
public readonly record struct TProt(string Value);
public sealed class TProtNFGasInfProt {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas chNFGas")]
    public required TChDFe ChNFGas { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas dhRecbto")]
    public required TDateTimeUTC DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas nProt,omitempty")]
    public TProt? NProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas digVal,omitempty")]
    public DigestValueType? DigVal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cStat")]
    public required string CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xMotivo")]
    public required TMotivo XMotivo { get; init; }
}
public sealed class TProtNFGasInfFisco {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cMsg")]
    public required string CMsg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xMsg")]
    public required TMotivo XMsg { get; init; }
}
public sealed class TProtNFGas {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFGas Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas infProt")]
    public required TProtNFGasInfProt InfProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas infFisco,omitempty")]
    public TProtNFGasInfFisco? InfFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature,omitempty")]
    public SignatureType? Signature { get; init; }
}
public readonly record struct TRBSN(string Value);
public readonly record struct TRec(string Value);
public sealed class TRed {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pRedAliq")]
    public required TDec030204RTC PRedAliq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pAliqEfet")]
    public required TDec030204RTC PAliqEfet { get; init; }
}
public sealed class TRespTec {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xContato")]
    public required string XContato { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas email")]
    public required TEmail Email { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas fone")]
    public required string Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas idCSRT,omitempty")]
    public string? IDCSRT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas hashCSRT,omitempty")]
    public string? HashCSRT { get; init; }
}
public sealed class TRetNFGas {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFGas Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas protNFGas,omitempty")]
    public TProtNFGas? ProtNFGas { get; init; }
}
public readonly record struct TSegCodBarra(string Value);
public readonly record struct TSerie(string Value);
public readonly record struct TServ(string Value);
public readonly record struct TStat(string Value);
public readonly record struct TString(string Value);
public readonly record struct TStringRTC(string Value);
public readonly record struct TTarifa(string Value);
public readonly record struct TTime(string Value);
public sealed class TTotalSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vRBSNTot")]
    public required TDec1302RTC VRBSNTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSSNTot,omitempty")]
    public TDec1302RTC? VIBSSNTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSSNtotPendSusp,omitempty")]
    public TDec1302RTC? VIBSSNtotPendSusp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBSSNTot,omitempty")]
    public TDec1302RTC? VCBSSNTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBSSNtotPendSusp,omitempty")]
    public TDec1302RTC? VCBSSNtotPendSusp { get; init; }
}
public readonly record struct TTpCredPresIBSZFM(string Value);
public sealed class TTransfCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TTribBPe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribCTe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribCompraGov {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pAliqIBSUF")]
    public required TDec030204RTC PAliqIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vTribIBSUF")]
    public required TDec1302RTC VTribIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pAliqIBSMun")]
    public required TDec030204RTC PAliqIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vTribIBSMun")]
    public required TDec1302RTC VTribIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pAliqCBS")]
    public required TDec030204RTC PAliqCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vTribCBS")]
    public required TDec1302RTC VTribCBS { get; init; }
}
public sealed class TTribItemSN {
    [FiscalTributarioBrasil.XmlField("nItem,attr")]
    public required string NItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vRBSNItem")]
    public required TDec1302RTC VRBSNItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas tpRBSN")]
    public required TRBSN TpRBSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pIBSSN,omitempty")]
    public TDec030204RTC? PIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSSN,omitempty")]
    public TDec1302RTC? VIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pCBSSN,omitempty")]
    public TDec030204RTC? PCBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBSSN,omitempty")]
    public TDec1302RTC? VCBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vIBSPendSusp,omitempty")]
    public TDec1302RTC? VIBSPendSusp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vCBSPendSusp,omitempty")]
    public TDec1302RTC? VCBSPendSusp { get; init; }
}
public sealed class TTribNF3e {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFAg {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFCe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty")]
    public TCIBSNFe? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSCBSMono,omitempty")]
    public TMonofasia? GIBSCBSMono { get; init; }
}
public sealed class TTribNFCom {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFGas {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSCBS,omitempty")]
    public TCIBSNFe? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gIBSCBSMono,omitempty")]
    public TMonofasia? GIBSCBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gTransfCred,omitempty")]
    public TTransfCred? GTransfCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gAjusteCompet,omitempty")]
    public TAjusteCompet? GAjusteCompet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gCredPresOper,omitempty")]
    public TCredPresOper? GCredPresOper { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas gCredPresIBSZFM,omitempty")]
    public TCredPresIBSZFM? GCredPresIBSZFM { get; init; }
}
public sealed class TTribRegular {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas CSTReg")]
    public required TCST CSTReg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas cClassTribReg")]
    public required TcClassTrib CClassTribReg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pAliqEfetRegIBSUF")]
    public required TDec030204RTC PAliqEfetRegIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vTribRegIBSUF")]
    public required TDec1302RTC VTribRegIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pAliqEfetRegIBSMun")]
    public required TDec030204RTC PAliqEfetRegIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vTribRegIBSMun")]
    public required TDec1302RTC VTribRegIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public readonly record struct TUMed(string Value);
public readonly record struct TUMedItem(string Value);
public readonly record struct TUF(string Value);
public readonly record struct TUFSemEX(string Value);
public readonly record struct TVerAplic(string Value);
public readonly record struct TVerNFGas(string Value);
public readonly record struct Tano(string Value);
public readonly record struct TcClassTrib(string Value);
public readonly record struct TcCredPres(string Value);
public readonly record struct TtpEmis(string Value);
public readonly record struct DigestValueType(string Value);
public sealed class KeyInfoType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# X509Data")]
    public required X509DataType X509Data { get; init; }
}
public sealed class ReferenceTypeDigestMethod {
    [FiscalTributarioBrasil.XmlField("Algorithm,attr")]
    public required AnyURI Algorithm { get; init; }
}
public sealed class ReferenceType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("URI,attr")]
    public required string URI { get; init; }
    [FiscalTributarioBrasil.XmlField("Type,attr,omitempty")]
    public AnyURI? TypeField { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Transforms")]
    public required TransformsType Transforms { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# DigestMethod")]
    public required ReferenceTypeDigestMethod DigestMethod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# DigestValue")]
    public required DigestValueType DigestValue { get; init; }
}
public sealed class SignatureType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignedInfo")]
    public required SignedInfoType SignedInfo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignatureValue")]
    public required SignatureValueType SignatureValue { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# KeyInfo")]
    public required KeyInfoType KeyInfo { get; init; }
}
public sealed class SignatureValueType {
    [FiscalTributarioBrasil.XmlField(",chardata")]
    public required Base64Binary Value { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
}
public sealed class SignedInfoTypeCanonicalizationMethod {
    [FiscalTributarioBrasil.XmlField("Algorithm,attr")]
    public required AnyURI Algorithm { get; init; }
}
public sealed class SignedInfoTypeSignatureMethod {
    [FiscalTributarioBrasil.XmlField("Algorithm,attr")]
    public required AnyURI Algorithm { get; init; }
}
public sealed class SignedInfoType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod")]
    public required SignedInfoTypeCanonicalizationMethod CanonicalizationMethod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignatureMethod")]
    public required SignedInfoTypeSignatureMethod SignatureMethod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Reference")]
    public required ReferenceType Reference { get; init; }
}
public readonly record struct TTransformURI(string Value);
public sealed class TransformType {
    [FiscalTributarioBrasil.XmlField("Algorithm,attr")]
    public required TTransformURI Algorithm { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# XPath,omitempty")]
    public required String[] XPath { get; init; }
}
public sealed class TransformsType {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Transform,omitempty")]
    public required TransformType[] Transform { get; init; }
}
public sealed class X509DataType {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# X509Certificate")]
    public required Base64Binary X509Certificate { get; init; }
}
public readonly record struct ID(string Value);
public readonly record struct AnyURI(string Value);
public readonly record struct Base64Binary(string Value);
public readonly record struct GYearMonth(string Value);
public readonly record struct String(string Value);
public sealed class NFGasProcContent {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFGas Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("ipTransmissor,attr,omitempty")]
    public TIPv4? IpTransmissor { get; init; }
    [FiscalTributarioBrasil.XmlField("nPortaCon,attr,omitempty")]
    public string? NPortaCon { get; init; }
    [FiscalTributarioBrasil.XmlField("dhConexao,attr,omitempty")]
    public TDateTimeUTC? DhConexao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas NFGas")]
    public required TNFGas NFGas { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas protNFGas")]
    public required TProtNFGas ProtNFGas { get; init; }
}
public sealed class NFGasProc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfgas nfgasProc")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required NFGasProcContent Content { get; init; }
}
public sealed class Signature {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureType Content { get; init; }
}
