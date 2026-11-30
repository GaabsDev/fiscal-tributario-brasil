#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_cteos_simples_nacional__ctemodalaquaviario_v4_00;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public sealed class TALCZFMCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public sealed class TALCZFMCBSNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpALCZFMCBS")]
    public required string TpALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nProcSuframa,omitempty")]
    public string? NProcSuframa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public sealed class TAjusteCompet {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte competApur")]
    public required TCompetApur CompetApur { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public readonly record struct TAmb(string Value);
public sealed class TCIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pIBSUF")]
    public required TDec030204RTC PIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TCIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pIBSMun")]
    public required TDec030204RTC PIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TCIBSGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pCBS")]
    public required TDec030204RTC PCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gALCZFMCBS,omitempty")]
    public TALCZFMCBS? GALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TCIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBC")]
    public required TDec1302RTC VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSUF")]
    public required TCIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSMun")]
    public required TCIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gCBS")]
    public required TCIBSGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gTribRegular,omitempty")]
    public TTribRegular? GTribRegular { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gTribCompraGov,omitempty")]
    public TTribCompraGov? GTribCompraGov { get; init; }
}
public sealed class TCIBSNFeGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pIBSUF")]
    public required TDec030204RTC PIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TCIBSNFeGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pIBSMun")]
    public required TDec030204RTC PIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TCIBSNFeGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pCBS")]
    public required TDec030204RTC PCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gALCZFMCBS,omitempty")]
    public TALCZFMCBSNFe? GALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TCIBSNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBC")]
    public required TDec1302RTC VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSUF")]
    public required TCIBSNFeGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSMun")]
    public required TCIBSNFeGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gCBS")]
    public required TCIBSNFeGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gTribRegular,omitempty")]
    public TTribRegular? GTribRegular { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gTribCompraGov,omitempty")]
    public TTribCompraGov? GTribCompraGov { get; init; }
}
public readonly record struct TCIOT(string Value);
public readonly record struct TCListServ(string Value);
public readonly record struct TCOrgaoIBGE(string Value);
public readonly record struct TCRT(string Value);
public readonly record struct TCST(string Value);
public sealed class TCTeInfCTeIdeToma3 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte toma")]
    public required string Toma { get; init; }
}
public sealed class TCTeInfCTeIdeToma4 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte toma")]
    public required string Toma { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xFant,omitempty")]
    public string? XFant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte fone,omitempty")]
    public TFone? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte enderToma")]
    public required TEndereco EnderToma { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte email,omitempty")]
    public TEmail? Email { get; init; }
}
public sealed class TCTeInfCTeIdeGPagAntecipado {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chDFePagAnt,omitempty")]
    public required TChDFe[] ChDFePagAnt { get; init; }
}
public sealed class TCTeInfCTeIdeGMultaJuros {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chCTeRef")]
    public required TChDFe ChCTeRef { get; init; }
}
public sealed class TCTeInfCTeIde {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cCT")]
    public required string CCT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CFOP")]
    public required TCFOP CFOP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte natOp")]
    public required string NatOp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte mod")]
    public required TModCT Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte serie")]
    public required string Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nCT")]
    public required TNF NCT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dhEmi")]
    public required string DhEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpImp")]
    public required string TpImp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpEmis")]
    public required string TpEmis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cDV")]
    public required string CDV { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpCTe")]
    public required TFinCTe TpCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte procEmi")]
    public required TProcEmiCTe ProcEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte verProc")]
    public required string VerProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte indGlobalizado,omitempty")]
    public string? IndGlobalizado { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMunEnv")]
    public required TCodMunIBGE CMunEnv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMunEnv")]
    public required string XMunEnv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UFEnv")]
    public required TUF UFEnv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte modal")]
    public required TModTransp Modal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpServ")]
    public required string TpServ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMunIni")]
    public required TCodMunIBGE CMunIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMunIni")]
    public required string XMunIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UFIni")]
    public required TUF UFIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMunFim")]
    public required TCodMunIBGE CMunFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMunFim")]
    public required string XMunFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UFFim")]
    public required TUF UFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte retira")]
    public required string Retira { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xDetRetira,omitempty")]
    public string? XDetRetira { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte indIEToma")]
    public required string IndIEToma { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte toma3,omitempty")]
    public TCTeInfCTeIdeToma3? Toma3 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte toma4,omitempty")]
    public TCTeInfCTeIdeToma4? Toma4 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dhCont,omitempty")]
    public TDateTimeUTC? DhCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xJust,omitempty")]
    public string? XJust { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gCompraGov,omitempty")]
    public TCompraGovReduzido? GCompraGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpPagAnt,omitempty")]
    public TPagAnt? TpPagAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gPagAntecipado,omitempty")]
    public TCTeInfCTeIdeGPagAntecipado? GPagAntecipado { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gMultaJuros,omitempty")]
    public TCTeInfCTeIdeGMultaJuros? GMultaJuros { get; init; }
}
public sealed class TCTeInfCTeComplFluxoPass {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xPass,omitempty")]
    public string? XPass { get; init; }
}
public sealed class TCTeInfCTeComplFluxo {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xOrig,omitempty")]
    public string? XOrig { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pass,omitempty")]
    public required TCTeInfCTeComplFluxoPass[] Pass { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xDest,omitempty")]
    public string? XDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xRota,omitempty")]
    public string? XRota { get; init; }
}
public sealed class TCTeInfCTeComplEntregaSemData {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpPer")]
    public required string TpPer { get; init; }
}
public sealed class TCTeInfCTeComplEntregaComData {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpPer")]
    public required string TpPer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dProg")]
    public required TData DProg { get; init; }
}
public sealed class TCTeInfCTeComplEntregaNoPeriodo {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpPer")]
    public required string TpPer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dIni")]
    public required TData DIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dFim")]
    public required TData DFim { get; init; }
}
public sealed class TCTeInfCTeComplEntregaSemHora {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpHor")]
    public required string TpHor { get; init; }
}
public sealed class TCTeInfCTeComplEntregaComHora {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpHor")]
    public required string TpHor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte hProg")]
    public required TTime HProg { get; init; }
}
public sealed class TCTeInfCTeComplEntregaNoInter {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpHor")]
    public required string TpHor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte hIni")]
    public required TTime HIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte hFim")]
    public required TTime HFim { get; init; }
}
public sealed class TCTeInfCTeComplEntrega {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte semData,omitempty")]
    public TCTeInfCTeComplEntregaSemData? SemData { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte comData,omitempty")]
    public TCTeInfCTeComplEntregaComData? ComData { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte noPeriodo,omitempty")]
    public TCTeInfCTeComplEntregaNoPeriodo? NoPeriodo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte semHora,omitempty")]
    public TCTeInfCTeComplEntregaSemHora? SemHora { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte comHora,omitempty")]
    public TCTeInfCTeComplEntregaComHora? ComHora { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte noInter,omitempty")]
    public TCTeInfCTeComplEntregaNoInter? NoInter { get; init; }
}
public sealed class TCTeInfCTeComplObsCont {
    [FiscalTributarioBrasil.XmlField("xCampo,attr")]
    public required string XCampo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xTexto")]
    public required string XTexto { get; init; }
}
public sealed class TCTeInfCTeComplObsFisco {
    [FiscalTributarioBrasil.XmlField("xCampo,attr")]
    public required string XCampo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xTexto")]
    public required string XTexto { get; init; }
}
public sealed class TCTeInfCTeCompl {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xCaracAd,omitempty")]
    public string? XCaracAd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xCaracSer,omitempty")]
    public string? XCaracSer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xEmi,omitempty")]
    public string? XEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte fluxo,omitempty")]
    public TCTeInfCTeComplFluxo? Fluxo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte Entrega,omitempty")]
    public TCTeInfCTeComplEntrega? Entrega { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte origCalc,omitempty")]
    public string? OrigCalc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte destCalc,omitempty")]
    public string? DestCalc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xObs,omitempty")]
    public string? XObs { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ObsCont,omitempty")]
    public required TCTeInfCTeComplObsCont[] ObsCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ObsFisco,omitempty")]
    public required TCTeInfCTeComplObsFisco[] ObsFisco { get; init; }
}
public sealed class TCTeInfCTeEmit {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IEST,omitempty")]
    public string? IEST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xFant,omitempty")]
    public string? XFant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte enderEmit")]
    public required TEndeEmi EnderEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CRT")]
    public required TCRT CRT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ISUFEmit,omitempty")]
    public string? ISUFEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpRegimeIBSCBS,omitempty")]
    public TRegimeIBSCBS? TpRegimeIBSCBS { get; init; }
}
public sealed class TCTeInfCTeRem {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xFant,omitempty")]
    public string? XFant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte fone,omitempty")]
    public TFone? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte enderReme")]
    public required TEndereco EnderReme { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte email,omitempty")]
    public string? Email { get; init; }
}
public sealed class TCTeInfCTeExped {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte fone,omitempty")]
    public TFone? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte enderExped")]
    public required TEndereco EnderExped { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte email,omitempty")]
    public TEmail? Email { get; init; }
}
public sealed class TCTeInfCTeReceb {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte fone,omitempty")]
    public TFone? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte enderReceb")]
    public required TEndereco EnderReceb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte email,omitempty")]
    public TEmail? Email { get; init; }
}
public sealed class TCTeInfCTeDest {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte fone,omitempty")]
    public TFone? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ISUF,omitempty")]
    public string? ISUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte enderDest")]
    public required TEndereco EnderDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte email,omitempty")]
    public TEmail? Email { get; init; }
}
public sealed class TCTeInfCTeVPrestComp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vComp")]
    public required TDec1302 VComp { get; init; }
}
public sealed class TCTeInfCTeVPrest {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTPrest")]
    public required TDec1302 VTPrest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTPrestLiq,omitempty")]
    public TDec1302? VTPrestLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vRec")]
    public required TDec1302 VRec { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte Comp,omitempty")]
    public required TCTeInfCTeVPrestComp[] Comp { get; init; }
}
public sealed class TCTeInfCTeImpICMSUFFim {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBCUFFim")]
    public required TDec1302 VBCUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pFCPUFFim")]
    public required TDec0302 PFCPUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pICMSUFFim")]
    public required TDec0302 PICMSUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pICMSInter")]
    public required TDec0302 PICMSInter { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vFCPUFFim")]
    public required TDec1302 VFCPUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSUFFim")]
    public required TDec1302 VICMSUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSUFIni")]
    public required TDec1302 VICMSUFIni { get; init; }
}
public sealed class TCTeInfCTeImp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ICMS")]
    public required TImp ICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTotTrib,omitempty")]
    public TDec1302? VTotTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infAdFisco,omitempty")]
    public string? InfAdFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ICMSUFFim,omitempty")]
    public TCTeInfCTeImpICMSUFFim? ICMSUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IBSCBS,omitempty")]
    public TTribCTe? IBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTotDFe,omitempty")]
    public TDec1302? VTotDFe { get; init; }
}
public sealed class TCTeInfCTePgtoVinc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pgto,omitempty")]
    public required TPagamentoRTC[] Pgto { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormInfCargaInfQ {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cUnid")]
    public required string CUnid { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpMed")]
    public required string TpMed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte qCarga")]
    public required TDec1104 QCarga { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormInfCarga {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCarga,omitempty")]
    public TDec1302? VCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte proPred")]
    public required string ProPred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xOutCat,omitempty")]
    public string? XOutCat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infQ,omitempty")]
    public required TCTeInfCTeInfCTeNormInfCargaInfQ[] InfQ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCargaAverb,omitempty")]
    public TDec1302Opc? VCargaAverb { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormInfDocInfNF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nRoma,omitempty")]
    public string? NRoma { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nPed,omitempty")]
    public string? NPed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte mod")]
    public required TModNF Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte serie")]
    public required string Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nDoc")]
    public required string NDoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dEmi")]
    public required TData DEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBCST")]
    public required TDec1302 VBCST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vST")]
    public required TDec1302 VST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vProd")]
    public required TDec1302 VProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vNF")]
    public required TDec1302 VNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nCFOP")]
    public required TCFOP NCFOP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nPeso,omitempty")]
    public TDec1203Opc? NPeso { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte PIN,omitempty")]
    public string? PIN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dPrev,omitempty")]
    public TData? DPrev { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty")]
    public required TUnidCarga[] InfUnidCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infUnidTransp,omitempty")]
    public required TUnidadeTransp[] InfUnidTransp { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormInfDocInfNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chave")]
    public required TChDFe Chave { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte PIN,omitempty")]
    public string? PIN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dPrev,omitempty")]
    public TData? DPrev { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty")]
    public required TUnidCarga[] InfUnidCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infUnidTransp,omitempty")]
    public required TUnidadeTransp[] InfUnidTransp { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormInfDocInfOutros {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpDoc")]
    public required string TpDoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte descOutros,omitempty")]
    public string? DescOutros { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nDoc,omitempty")]
    public string? NDoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dEmi,omitempty")]
    public TData? DEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDocFisc,omitempty")]
    public TDec1302Opc? VDocFisc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dPrev,omitempty")]
    public TData? DPrev { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty")]
    public required TUnidCarga[] InfUnidCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infUnidTransp,omitempty")]
    public required TUnidadeTransp[] InfUnidTransp { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormInfDocInfDCe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chave")]
    public required TChDFe Chave { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormInfDoc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infNF,omitempty")]
    public required TCTeInfCTeInfCTeNormInfDocInfNF[] InfNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infNFe,omitempty")]
    public required TCTeInfCTeInfCTeNormInfDocInfNFe[] InfNFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infOutros,omitempty")]
    public required TCTeInfCTeInfCTeNormInfDocInfOutros[] InfOutros { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infDCe,omitempty")]
    public required TCTeInfCTeInfCTeNormInfDocInfDCe[] InfDCe { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntPap {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpDoc")]
    public required string TpDoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte serie")]
    public required string Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte subser,omitempty")]
    public string? Subser { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nDoc")]
    public required string NDoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dEmi")]
    public required TData DEmi { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntEle {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chCTe")]
    public required TChDFe ChCTe { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAnt {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte idDocAntPap,omitempty")]
    public required TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntPap[] IDDocAntPap { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte idDocAntEle,omitempty")]
    public required TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAntIDDocAntEle[] IDDocAntEle { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormDocAntEmiDocAnt {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IE,omitempty")]
    public TIe? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UF,omitempty")]
    public TUF? UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte idDocAnt,omitempty")]
    public required TCTeInfCTeInfCTeNormDocAntEmiDocAntIDDocAnt[] IDDocAnt { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormDocAnt {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte emiDocAnt,omitempty")]
    public required TCTeInfCTeInfCTeNormDocAntEmiDocAnt[] EmiDocAnt { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormInfModal {
    [FiscalTributarioBrasil.XmlField("versaoModal,attr")]
    public required string VersaoModal { get; init; }
    [FiscalTributarioBrasil.XmlField(",any")]
    public required RawElement[] Any { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormVeicNovos {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chassi")]
    public required string Chassi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cCor")]
    public required string CCor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xCor")]
    public required string XCor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMod")]
    public required string CMod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vUnit")]
    public required TDec1302 VUnit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vFrete")]
    public required TDec1302 VFrete { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormCobrFat {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nFat,omitempty")]
    public string? NFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vOrig,omitempty")]
    public TDec1302Opc? VOrig { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDesc,omitempty")]
    public TDec1302Opc? VDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vLiq,omitempty")]
    public TDec1302Opc? VLiq { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormCobrDup {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nDup,omitempty")]
    public string? NDup { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dVenc,omitempty")]
    public TData? DVenc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDup,omitempty")]
    public TDec1302Opc? VDup { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormCobr {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte fat,omitempty")]
    public TCTeInfCTeInfCTeNormCobrFat? Fat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dup,omitempty")]
    public required TCTeInfCTeInfCTeNormCobrDup[] Dup { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormInfCTeSub {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chCte")]
    public required TChDFe ChCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte indAlteraToma,omitempty")]
    public string? IndAlteraToma { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormInfGlobalizado {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xObs")]
    public required string XObs { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormInfServVincInfCTeMultimodal {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chCTeMultimodal")]
    public required TChDFe ChCTeMultimodal { get; init; }
}
public sealed class TCTeInfCTeInfCTeNormInfServVinc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infCTeMultimodal,omitempty")]
    public required TCTeInfCTeInfCTeNormInfServVincInfCTeMultimodal[] InfCTeMultimodal { get; init; }
}
public sealed class TCTeInfCTeInfCTeNorm {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infCarga")]
    public required TCTeInfCTeInfCTeNormInfCarga InfCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infDoc,omitempty")]
    public TCTeInfCTeInfCTeNormInfDoc? InfDoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte docAnt,omitempty")]
    public TCTeInfCTeInfCTeNormDocAnt? DocAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infModal")]
    public required TCTeInfCTeInfCTeNormInfModal InfModal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte veicNovos,omitempty")]
    public required TCTeInfCTeInfCTeNormVeicNovos[] VeicNovos { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cobr,omitempty")]
    public TCTeInfCTeInfCTeNormCobr? Cobr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infCteSub,omitempty")]
    public TCTeInfCTeInfCTeNormInfCTeSub? InfCTeSub { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infGlobalizado,omitempty")]
    public TCTeInfCTeInfCTeNormInfGlobalizado? InfGlobalizado { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infServVinc,omitempty")]
    public TCTeInfCTeInfCTeNormInfServVinc? InfServVinc { get; init; }
}
public sealed class TCTeInfCTeInfCTeComp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chCTe")]
    public required TChDFe ChCTe { get; init; }
}
public sealed class TCTeInfCTeAutXML {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
}
public sealed class TCTeInfCTeInfSolicNFF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xSolic")]
    public required string XSolic { get; init; }
}
public sealed class TCTeInfCTeInfPAAPAASignature {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte SignatureValue")]
    public required Base64Binary SignatureValue { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte RSAKeyValue")]
    public required TRSAKeyValueType RSAKeyValue { get; init; }
}
public sealed class TCTeInfCTeInfPAA {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJPAA")]
    public required TCNPJ CNPJPAA { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte PAASignature")]
    public required TCTeInfCTeInfPAAPAASignature PAASignature { get; init; }
}
public sealed class TCTeInfCTe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required string Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ide")]
    public required TCTeInfCTeIde Ide { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte compl,omitempty")]
    public TCTeInfCTeCompl? Compl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte emit")]
    public required TCTeInfCTeEmit Emit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte rem,omitempty")]
    public TCTeInfCTeRem? Rem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte exped,omitempty")]
    public TCTeInfCTeExped? Exped { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte receb,omitempty")]
    public TCTeInfCTeReceb? Receb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dest,omitempty")]
    public TCTeInfCTeDest? Dest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vPrest")]
    public required TCTeInfCTeVPrest VPrest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte imp")]
    public required TCTeInfCTeImp Imp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pgtoVinc,omitempty")]
    public TCTeInfCTePgtoVinc? PgtoVinc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infCTeNorm,omitempty")]
    public TCTeInfCTeInfCTeNorm? InfCTeNorm { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infCteComp,omitempty")]
    public required TCTeInfCTeInfCTeComp[] InfCTeComp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte autXML,omitempty")]
    public required TCTeInfCTeAutXML[] AutXML { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infRespTec,omitempty")]
    public TRespTec? InfRespTec { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infSolicNFF,omitempty")]
    public TCTeInfCTeInfSolicNFF? InfSolicNFF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infPAA,omitempty")]
    public TCTeInfCTeInfPAA? InfPAA { get; init; }
}
public sealed class TCTeInfCTeSupl {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte qrCodCTe")]
    public required string QRCodCTe { get; init; }
}
public sealed class TCTe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infCte")]
    public required TCTeInfCTe InfCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infCTeSupl,omitempty")]
    public TCTeInfCTeSupl? InfCTeSupl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public sealed class TCTeOSInfCTeIdeInfPercurso {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UFPer")]
    public required TUF UFPer { get; init; }
}
public sealed class TCTeOSInfCTeIdeGPagAntecipado {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chDFePagAnt,omitempty")]
    public required TChDFe[] ChDFePagAnt { get; init; }
}
public sealed class TCTeOSInfCTeIdeGMultaJuros {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chCTeRef")]
    public required TChDFe ChCTeRef { get; init; }
}
public sealed class TCTeOSInfCTeIde {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cCT")]
    public required string CCT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CFOP")]
    public required TCFOP CFOP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte natOp")]
    public required string NatOp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte mod")]
    public required TModCTOS Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte serie")]
    public required string Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nCT")]
    public required TNF NCT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dhEmi")]
    public required string DhEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpImp")]
    public required string TpImp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpEmis")]
    public required string TpEmis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cDV")]
    public required string CDV { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpCTe")]
    public required TFinCTe TpCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte procEmi")]
    public required TProcEmi ProcEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte verProc")]
    public required string VerProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMunEnv")]
    public required TCodMunIBGE CMunEnv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMunEnv")]
    public required string XMunEnv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UFEnv")]
    public required TUF UFEnv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte modal")]
    public required TModTranspOS Modal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpServ")]
    public required string TpServ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte indIEToma")]
    public required string IndIEToma { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMunIni,omitempty")]
    public TCodMunIBGE? CMunIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMunIni,omitempty")]
    public string? XMunIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UFIni,omitempty")]
    public TUF? UFIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMunFim,omitempty")]
    public TCodMunIBGE? CMunFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMunFim,omitempty")]
    public string? XMunFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UFFim,omitempty")]
    public TUF? UFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infPercurso,omitempty")]
    public required TCTeOSInfCTeIdeInfPercurso[] InfPercurso { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dhCont,omitempty")]
    public TDateTimeUTC? DhCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xJust,omitempty")]
    public string? XJust { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gCompraGov,omitempty")]
    public TCompraGovReduzido? GCompraGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpPagAnt,omitempty")]
    public TPagAnt? TpPagAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gPagAntecipado,omitempty")]
    public TCTeOSInfCTeIdeGPagAntecipado? GPagAntecipado { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gMultaJuros,omitempty")]
    public TCTeOSInfCTeIdeGMultaJuros? GMultaJuros { get; init; }
}
public sealed class TCTeOSInfCTeComplObsCont {
    [FiscalTributarioBrasil.XmlField("xCampo,attr")]
    public required string XCampo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xTexto")]
    public required string XTexto { get; init; }
}
public sealed class TCTeOSInfCTeComplObsFisco {
    [FiscalTributarioBrasil.XmlField("xCampo,attr")]
    public required string XCampo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xTexto")]
    public required string XTexto { get; init; }
}
public sealed class TCTeOSInfCTeCompl {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xCaracAd,omitempty")]
    public string? XCaracAd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xCaracSer,omitempty")]
    public string? XCaracSer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xEmi,omitempty")]
    public string? XEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xObs,omitempty")]
    public string? XObs { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ObsCont,omitempty")]
    public required TCTeOSInfCTeComplObsCont[] ObsCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ObsFisco,omitempty")]
    public required TCTeOSInfCTeComplObsFisco[] ObsFisco { get; init; }
}
public sealed class TCTeOSInfCTeEmit {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IE")]
    public required string IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IEST,omitempty")]
    public string? IEST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xFant,omitempty")]
    public string? XFant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte enderEmit")]
    public required TEndeEmi EnderEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CRT")]
    public required TCRT CRT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ISUFEmit,omitempty")]
    public string? ISUFEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpRegimeIBSCBS,omitempty")]
    public TRegimeIBSCBS? TpRegimeIBSCBS { get; init; }
}
public sealed class TCTeOSInfCTeToma {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xFant,omitempty")]
    public string? XFant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte fone,omitempty")]
    public TFone? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte enderToma")]
    public required TEndereco EnderToma { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte email,omitempty")]
    public string? Email { get; init; }
}
public sealed class TCTeOSInfCTeVPrestComp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vComp")]
    public required TDec1302 VComp { get; init; }
}
public sealed class TCTeOSInfCTeVPrest {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTPrest")]
    public required TDec1302 VTPrest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTPrestLiq,omitempty")]
    public TDec1302? VTPrestLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vRec")]
    public required TDec1302 VRec { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte Comp,omitempty")]
    public required TCTeOSInfCTeVPrestComp[] Comp { get; init; }
}
public sealed class TCTeOSInfCTeImpICMSUFFim {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBCUFFim")]
    public required TDec1302 VBCUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pFCPUFFim")]
    public required TDec0302 PFCPUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pICMSUFFim")]
    public required TDec0302 PICMSUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pICMSInter")]
    public required TDec0302 PICMSInter { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vFCPUFFim")]
    public required TDec1302 VFCPUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSUFFim")]
    public required TDec1302 VICMSUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSUFIni")]
    public required TDec1302 VICMSUFIni { get; init; }
}
public sealed class TCTeOSInfCTeImpInfTribFed {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vPIS,omitempty")]
    public TDec1302? VPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCOFINS,omitempty")]
    public TDec1302? VCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIR,omitempty")]
    public TDec1302? VIR { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vINSS,omitempty")]
    public TDec1302? VINSS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCSLL,omitempty")]
    public TDec1302? VCSLL { get; init; }
}
public sealed class TCTeOSInfCTeImp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ICMS")]
    public required TImpOS ICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTotTrib,omitempty")]
    public TDec1302? VTotTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infAdFisco,omitempty")]
    public string? InfAdFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ICMSUFFim,omitempty")]
    public TCTeOSInfCTeImpICMSUFFim? ICMSUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infTribFed,omitempty")]
    public TCTeOSInfCTeImpInfTribFed? InfTribFed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IBSCBS,omitempty")]
    public TTribCTe? IBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTotDFe,omitempty")]
    public TDec1302? VTotDFe { get; init; }
}
public sealed class TCTeOSInfCTePgtoVinc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pgto,omitempty")]
    public required TPagamentoRTC[] Pgto { get; init; }
}
public sealed class TCTeOSInfCTeInfCTeNormInfServicoInfQ {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte qCarga")]
    public required TDec1104 QCarga { get; init; }
}
public sealed class TCTeOSInfCTeInfCTeNormInfServico {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xDescServ")]
    public required string XDescServ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infQ,omitempty")]
    public TCTeOSInfCTeInfCTeNormInfServicoInfQ? InfQ { get; init; }
}
public sealed class TCTeOSInfCTeInfCTeNormInfDocRef {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nDoc,omitempty")]
    public string? NDoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte serie,omitempty")]
    public string? Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte subserie,omitempty")]
    public string? Subserie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dEmi,omitempty")]
    public TData? DEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDoc,omitempty")]
    public TDec1302? VDoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chBPe,omitempty")]
    public string? ChBPe { get; init; }
}
public sealed class TCTeOSInfCTeInfCTeNormSeg {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte respSeg")]
    public required string RespSeg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xSeg,omitempty")]
    public string? XSeg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nApol,omitempty")]
    public string? NApol { get; init; }
}
public sealed class TCTeOSInfCTeInfCTeNormInfModal {
    [FiscalTributarioBrasil.XmlField("versaoModal,attr")]
    public required string VersaoModal { get; init; }
    [FiscalTributarioBrasil.XmlField(",any")]
    public required RawElement[] Any { get; init; }
}
public sealed class TCTeOSInfCTeInfCTeNormInfCTeSub {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chCte")]
    public required TChDFe ChCTe { get; init; }
}
public sealed class TCTeOSInfCTeInfCTeNormCobrFat {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nFat,omitempty")]
    public string? NFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vOrig,omitempty")]
    public TDec1302Opc? VOrig { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDesc,omitempty")]
    public TDec1302Opc? VDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vLiq,omitempty")]
    public TDec1302Opc? VLiq { get; init; }
}
public sealed class TCTeOSInfCTeInfCTeNormCobrDup {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nDup,omitempty")]
    public string? NDup { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dVenc,omitempty")]
    public TData? DVenc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDup,omitempty")]
    public TDec1302Opc? VDup { get; init; }
}
public sealed class TCTeOSInfCTeInfCTeNormCobr {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte fat,omitempty")]
    public TCTeOSInfCTeInfCTeNormCobrFat? Fat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dup,omitempty")]
    public required TCTeOSInfCTeInfCTeNormCobrDup[] Dup { get; init; }
}
public sealed class TCTeOSInfCTeInfCTeNormInfGTVeComp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpComp")]
    public required string TpComp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vComp")]
    public required TDec1302 VComp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xComp,omitempty")]
    public string? XComp { get; init; }
}
public sealed class TCTeOSInfCTeInfCTeNormInfGTVe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chCTe")]
    public required TChDFe ChCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte Comp,omitempty")]
    public required TCTeOSInfCTeInfCTeNormInfGTVeComp[] Comp { get; init; }
}
public sealed class TCTeOSInfCTeInfCTeNorm {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infServico")]
    public required TCTeOSInfCTeInfCTeNormInfServico InfServico { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infDocRef,omitempty")]
    public required TCTeOSInfCTeInfCTeNormInfDocRef[] InfDocRef { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte seg,omitempty")]
    public required TCTeOSInfCTeInfCTeNormSeg[] Seg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infModal,omitempty")]
    public TCTeOSInfCTeInfCTeNormInfModal? InfModal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infCteSub,omitempty")]
    public TCTeOSInfCTeInfCTeNormInfCTeSub? InfCTeSub { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte refCTeCanc,omitempty")]
    public string? RefCTeCanc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cobr,omitempty")]
    public TCTeOSInfCTeInfCTeNormCobr? Cobr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infGTVe,omitempty")]
    public required TCTeOSInfCTeInfCTeNormInfGTVe[] InfGTVe { get; init; }
}
public sealed class TCTeOSInfCTeInfCTeComp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chCTe")]
    public required TChDFe ChCTe { get; init; }
}
public sealed class TCTeOSInfCTeAutXML {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
}
public sealed class TCTeOSInfCTe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required string Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ide")]
    public required TCTeOSInfCTeIde Ide { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte compl,omitempty")]
    public TCTeOSInfCTeCompl? Compl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte emit")]
    public required TCTeOSInfCTeEmit Emit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte toma,omitempty")]
    public TCTeOSInfCTeToma? Toma { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vPrest")]
    public required TCTeOSInfCTeVPrest VPrest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte imp")]
    public required TCTeOSInfCTeImp Imp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pgtoVinc,omitempty")]
    public TCTeOSInfCTePgtoVinc? PgtoVinc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infCTeNorm,omitempty")]
    public TCTeOSInfCTeInfCTeNorm? InfCTeNorm { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infCteComp,omitempty")]
    public required TCTeOSInfCTeInfCTeComp[] InfCTeComp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte autXML,omitempty")]
    public required TCTeOSInfCTeAutXML[] AutXML { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infRespTec,omitempty")]
    public TRespTec? InfRespTec { get; init; }
}
public sealed class TCTeOSInfCTeSupl {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte qrCodCTe")]
    public required string QRCodCTe { get; init; }
}
public sealed class TCTeOS {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required string Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infCte")]
    public required TCTeOSInfCTe InfCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infCTeSupl,omitempty")]
    public TCTeOSInfCTeSupl? InfCTeSupl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public sealed class TCTeSimpInfCTeIdeGPagAntecipado {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chDFePagAnt,omitempty")]
    public required TChDFe[] ChDFePagAnt { get; init; }
}
public sealed class TCTeSimpInfCTeIdeGMultaJuros {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chCTeRef")]
    public required TChDFe ChCTeRef { get; init; }
}
public sealed class TCTeSimpInfCTeIde {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cCT")]
    public required string CCT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CFOP")]
    public required TCFOP CFOP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte natOp")]
    public required string NatOp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte mod")]
    public required TModCT Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte serie")]
    public required string Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nCT")]
    public required TNF NCT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dhEmi")]
    public required string DhEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpImp")]
    public required string TpImp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpEmis")]
    public required string TpEmis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cDV")]
    public required string CDV { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpCTe")]
    public required TFinCTeSimp TpCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte procEmi")]
    public required TProcEmiCTe ProcEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte verProc")]
    public required string VerProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMunEnv")]
    public required TCodMunIBGE CMunEnv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMunEnv")]
    public required string XMunEnv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UFEnv")]
    public required TUF UFEnv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte modal")]
    public required TModTranspSimp Modal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpServ")]
    public required string TpServ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UFIni")]
    public required TUF UFIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UFFim")]
    public required TUF UFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte retira")]
    public required string Retira { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xDetRetira,omitempty")]
    public string? XDetRetira { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dhCont,omitempty")]
    public TDateTimeUTC? DhCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xJust,omitempty")]
    public string? XJust { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gCompraGov,omitempty")]
    public TCompraGovReduzido? GCompraGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpPagAnt,omitempty")]
    public TPagAnt? TpPagAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gPagAntecipado,omitempty")]
    public TCTeSimpInfCTeIdeGPagAntecipado? GPagAntecipado { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gMultaJuros,omitempty")]
    public TCTeSimpInfCTeIdeGMultaJuros? GMultaJuros { get; init; }
}
public sealed class TCTeSimpInfCTeComplFluxoPass {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xPass,omitempty")]
    public string? XPass { get; init; }
}
public sealed class TCTeSimpInfCTeComplFluxo {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xOrig,omitempty")]
    public string? XOrig { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pass,omitempty")]
    public required TCTeSimpInfCTeComplFluxoPass[] Pass { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xDest,omitempty")]
    public string? XDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xRota,omitempty")]
    public string? XRota { get; init; }
}
public sealed class TCTeSimpInfCTeComplObsCont {
    [FiscalTributarioBrasil.XmlField("xCampo,attr")]
    public required string XCampo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xTexto")]
    public required string XTexto { get; init; }
}
public sealed class TCTeSimpInfCTeComplObsFisco {
    [FiscalTributarioBrasil.XmlField("xCampo,attr")]
    public required string XCampo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xTexto")]
    public required string XTexto { get; init; }
}
public sealed class TCTeSimpInfCTeCompl {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xCaracAd,omitempty")]
    public string? XCaracAd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xCaracSer,omitempty")]
    public string? XCaracSer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte fluxo,omitempty")]
    public TCTeSimpInfCTeComplFluxo? Fluxo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xObs,omitempty")]
    public string? XObs { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ObsCont,omitempty")]
    public required TCTeSimpInfCTeComplObsCont[] ObsCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ObsFisco,omitempty")]
    public required TCTeSimpInfCTeComplObsFisco[] ObsFisco { get; init; }
}
public sealed class TCTeSimpInfCTeEmit {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IEST,omitempty")]
    public string? IEST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xFant,omitempty")]
    public string? XFant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte enderEmit")]
    public required TEndeEmi EnderEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CRT")]
    public required TCRT CRT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ISUFEmit,omitempty")]
    public string? ISUFEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpRegimeIBSCBS,omitempty")]
    public TRegimeIBSCBS? TpRegimeIBSCBS { get; init; }
}
public sealed class TCTeSimpInfCTeToma {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte toma")]
    public required string Toma { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte indIEToma")]
    public required string IndIEToma { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ISUF,omitempty")]
    public string? ISUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte fone,omitempty")]
    public TFone? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte enderToma")]
    public required TEndereco EnderToma { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte email,omitempty")]
    public TEmail? Email { get; init; }
}
public sealed class TCTeSimpInfCTeInfCargaInfQ {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cUnid")]
    public required string CUnid { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpMed")]
    public required string TpMed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte qCarga")]
    public required TDec1104 QCarga { get; init; }
}
public sealed class TCTeSimpInfCTeInfCarga {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCarga")]
    public required TDec1302 VCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte proPred")]
    public required string ProPred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xOutCat,omitempty")]
    public string? XOutCat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infQ,omitempty")]
    public required TCTeSimpInfCTeInfCargaInfQ[] InfQ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCargaAverb,omitempty")]
    public TDec1302Opc? VCargaAverb { get; init; }
}
public sealed class TCTeSimpInfCTeDetComp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vComp")]
    public required TDec1302 VComp { get; init; }
}
public sealed class TCTeSimpInfCTeDetInfNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chNFe")]
    public required string ChNFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte PIN,omitempty")]
    public string? PIN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dPrev,omitempty")]
    public TData? DPrev { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty")]
    public required TUnidCarga[] InfUnidCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infUnidTransp,omitempty")]
    public required TUnidadeTransp[] InfUnidTransp { get; init; }
}
public sealed class TCTeSimpInfCTeDetInfDocAntInfNFeTranspParcial {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chNFe")]
    public required TChDFe ChNFe { get; init; }
}
public sealed class TCTeSimpInfCTeDetInfDocAnt {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chCTe")]
    public required TChDFe ChCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpPrest")]
    public required string TpPrest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infNFeTranspParcial,omitempty")]
    public required TCTeSimpInfCTeDetInfDocAntInfNFeTranspParcial[] InfNFeTranspParcial { get; init; }
}
public sealed class TCTeSimpInfCTeDet {
    [FiscalTributarioBrasil.XmlField("nItem,attr")]
    public required string NItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMunIni")]
    public required TCodMunIBGE CMunIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMunIni")]
    public required string XMunIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMunFim")]
    public required TCodMunIBGE CMunFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMunFim")]
    public required string XMunFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vPrest")]
    public required TDec1302 VPrest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vPrestLiq,omitempty")]
    public TDec1302? VPrestLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vRec")]
    public required TDec1302 VRec { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte Comp,omitempty")]
    public required TCTeSimpInfCTeDetComp[] Comp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IBSCBS,omitempty")]
    public TTribCTe? IBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infNFe,omitempty")]
    public required TCTeSimpInfCTeDetInfNFe[] InfNFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infDocAnt,omitempty")]
    public required TCTeSimpInfCTeDetInfDocAnt[] InfDocAnt { get; init; }
}
public sealed class TCTeSimpInfCTeInfModal {
    [FiscalTributarioBrasil.XmlField("versaoModal,attr")]
    public required string VersaoModal { get; init; }
    [FiscalTributarioBrasil.XmlField(",any")]
    public required RawElement[] Any { get; init; }
}
public sealed class TCTeSimpInfCTeCobrFat {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nFat,omitempty")]
    public string? NFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vOrig,omitempty")]
    public TDec1302Opc? VOrig { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDesc,omitempty")]
    public TDec1302Opc? VDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vLiq,omitempty")]
    public TDec1302Opc? VLiq { get; init; }
}
public sealed class TCTeSimpInfCTeCobrDup {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nDup,omitempty")]
    public string? NDup { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dVenc,omitempty")]
    public TData? DVenc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDup,omitempty")]
    public TDec1302Opc? VDup { get; init; }
}
public sealed class TCTeSimpInfCTeCobr {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte fat,omitempty")]
    public TCTeSimpInfCTeCobrFat? Fat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dup,omitempty")]
    public required TCTeSimpInfCTeCobrDup[] Dup { get; init; }
}
public sealed class TCTeSimpInfCTeInfCTeSub {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chCte")]
    public required TChDFe ChCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte indAlteraToma,omitempty")]
    public string? IndAlteraToma { get; init; }
}
public sealed class TCTeSimpInfCTeImpICMSUFFim {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBCUFFim")]
    public required TDec1302 VBCUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pFCPUFFim")]
    public required TDec0302 PFCPUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pICMSUFFim")]
    public required TDec0302 PICMSUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pICMSInter")]
    public required TDec0302 PICMSInter { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vFCPUFFim")]
    public required TDec1302 VFCPUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSUFFim")]
    public required TDec1302 VICMSUFFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSUFIni")]
    public required TDec1302 VICMSUFIni { get; init; }
}
public sealed class TCTeSimpInfCTeImp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ICMS")]
    public required TImp ICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTotTrib,omitempty")]
    public TDec1302? VTotTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infAdFisco,omitempty")]
    public string? InfAdFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ICMSUFFim,omitempty")]
    public TCTeSimpInfCTeImpICMSUFFim? ICMSUFFim { get; init; }
}
public sealed class TCTeSimpInfCTePgtoVinc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pgto,omitempty")]
    public required TPagamentoRTC[] Pgto { get; init; }
}
public sealed class TCTeSimpInfCTeTotal {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTPrest")]
    public required TDec1302 VTPrest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTPrestLiq,omitempty")]
    public TDec1302? VTPrestLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTRec")]
    public required TDec1302 VTRec { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IBSCBSTot,omitempty")]
    public TIBSCBSTot? IBSCBSTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTotDFe,omitempty")]
    public TDec1302? VTotDFe { get; init; }
}
public sealed class TCTeSimpInfCTeAutXML {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
}
public sealed class TCTeSimpInfCTeInfSolicNFF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xSolic")]
    public required string XSolic { get; init; }
}
public sealed class TCTeSimpInfCTeInfPAAPAASignature {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte SignatureValue")]
    public required Base64Binary SignatureValue { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte RSAKeyValue")]
    public required TRSAKeyValueType RSAKeyValue { get; init; }
}
public sealed class TCTeSimpInfCTeInfPAA {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJPAA")]
    public required TCNPJ CNPJPAA { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte PAASignature")]
    public required TCTeSimpInfCTeInfPAAPAASignature PAASignature { get; init; }
}
public sealed class TCTeSimpInfCTe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required string Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ide")]
    public required TCTeSimpInfCTeIde Ide { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte compl,omitempty")]
    public TCTeSimpInfCTeCompl? Compl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte emit")]
    public required TCTeSimpInfCTeEmit Emit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte toma")]
    public required TCTeSimpInfCTeToma Toma { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infCarga")]
    public required TCTeSimpInfCTeInfCarga InfCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte det,omitempty")]
    public required TCTeSimpInfCTeDet[] Det { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infModal")]
    public required TCTeSimpInfCTeInfModal InfModal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cobr,omitempty")]
    public TCTeSimpInfCTeCobr? Cobr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infCteSub,omitempty")]
    public TCTeSimpInfCTeInfCTeSub? InfCTeSub { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte imp")]
    public required TCTeSimpInfCTeImp Imp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pgtoVinc,omitempty")]
    public TCTeSimpInfCTePgtoVinc? PgtoVinc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte total")]
    public required TCTeSimpInfCTeTotal Total { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte autXML,omitempty")]
    public required TCTeSimpInfCTeAutXML[] AutXML { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infRespTec,omitempty")]
    public TRespTec? InfRespTec { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infSolicNFF,omitempty")]
    public TCTeSimpInfCTeInfSolicNFF? InfSolicNFF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infPAA,omitempty")]
    public TCTeSimpInfCTeInfPAA? InfPAA { get; init; }
}
public sealed class TCTeSimpInfCTeSupl {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte qrCodCTe")]
    public required string QRCodCTe { get; init; }
}
public sealed class TCTeSimp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infCte")]
    public required TCTeSimpInfCTe InfCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infCTeSupl,omitempty")]
    public TCTeSimpInfCTeSupl? InfCTeSupl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public readonly record struct TCFOP(string Value);
public readonly record struct TChDFe(string Value);
public readonly record struct TChDFeRTC(string Value);
public readonly record struct TCNPJ(string Value);
public readonly record struct TCNPJBaseRTC(string Value);
public readonly record struct TCNPJOpc(string Value);
public readonly record struct TCNPJRTC(string Value);
public readonly record struct TCodMunIBGE(string Value);
public readonly record struct TCodUFIBGE(string Value);
public readonly record struct TCompetApur(string Value);
public sealed class TCompraGov {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpEnteGov")]
    public required TEnteGov TpEnteGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pRedutor")]
    public required TDec030204RTC PRedutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpOperGov")]
    public required TOperCompraGov TpOperGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte refDFeAnt,omitempty")]
    public required TChDFeRTC[] RefDFeAnt { get; init; }
}
public sealed class TCompraGovReduzido {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpEnteGov")]
    public required TEnteGov TpEnteGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pRedutor")]
    public required TDec030204RTC PRedutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpOperGov")]
    public required TOperCompraGov TpOperGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte refDFeAnt,omitempty")]
    public required TChDFeRTC[] RefDFeAnt { get; init; }
}
public readonly record struct TContainer(string Value);
public readonly record struct TCPF(string Value);
public readonly record struct TCPFVar(string Value);
public sealed class TCredPres {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pCredPres")]
    public required TDec030204RTC PCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCredPres,omitempty")]
    public TDec1302RTC? VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCredPresCondSus,omitempty")]
    public TDec1302RTC? VCredPresCondSus { get; init; }
}
public sealed class TCredPresIBSZFM {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte competApur")]
    public required TCompetApur CompetApur { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpCredPresIBSZFM")]
    public required TTpCredPresIBSZFM TpCredPresIBSZFM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCredPresIBSZFM")]
    public required TDec1302RTC VCredPresIBSZFM { get; init; }
}
public sealed class TCredPresOper {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBCCredPres")]
    public required TDec1302RTC VBCCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cCredPres")]
    public required TcCredPres CCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSCredPres,omitempty")]
    public TCredPres? GIBSCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gCBSCredPres,omitempty")]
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
public readonly record struct TDec0303(string Value);
public readonly record struct TDec0803(string Value);
public readonly record struct TDec0803Opc(string Value);
public readonly record struct TDec0804(string Value);
public readonly record struct TDec0804Opc(string Value);
public readonly record struct TDec0906Opc(string Value);
public readonly record struct TDec1104(string Value);
public readonly record struct TDec1104OpRTC(string Value);
public readonly record struct TDec1104Opc(string Value);
public readonly record struct TDec1203(string Value);
public readonly record struct TDec1203Opc(string Value);
public readonly record struct TDec1204(string Value);
public readonly record struct TDec1204Opc(string Value);
public readonly record struct TDec1302(string Value);
public readonly record struct TDec1302Opc(string Value);
public sealed class TDevTrib {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pDevTrib,omitempty")]
    public TDec030204RTC? PDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
}
public sealed class TDif {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pDif")]
    public required TDec030204RTC PDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDif")]
    public required TDec1302RTC VDif { get; init; }
}
public readonly record struct TDocAssoc(string Value);
public readonly record struct TEmail(string Value);
public sealed class TEndOrg {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CEP,omitempty")]
    public string? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UF")]
    public required TUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cPais,omitempty")]
    public string? CPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xPais,omitempty")]
    public string? XPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte fone,omitempty")]
    public TFone? Fone { get; init; }
}
public sealed class TEndReEnt {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UF")]
    public required TUF UF { get; init; }
}
public sealed class TEndeEmi {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CEP,omitempty")]
    public string? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UF")]
    public required TUFSemEX UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte fone,omitempty")]
    public TFone? Fone { get; init; }
}
public sealed class TEndereco {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CEP,omitempty")]
    public string? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UF")]
    public required TUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cPais,omitempty")]
    public string? CPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xPais,omitempty")]
    public string? XPais { get; init; }
}
public sealed class TEndernac {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CEP,omitempty")]
    public string? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UF")]
    public required TUF UF { get; init; }
}
public readonly record struct TEnteGov(string Value);
public sealed class TEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public readonly record struct TFinCTe(string Value);
public readonly record struct TFinCTeSimp(string Value);
public readonly record struct TFinGTVe(string Value);
public readonly record struct TFone(string Value);
public sealed class TGTVeInfCTeIdeToma {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte toma")]
    public required string Toma { get; init; }
}
public sealed class TGTVeInfCTeIdeTomaTerceiro {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte toma")]
    public required string Toma { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xFant,omitempty")]
    public string? XFant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte fone,omitempty")]
    public TFone? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte enderToma")]
    public required TEndereco EnderToma { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte email,omitempty")]
    public TEmail? Email { get; init; }
}
public sealed class TGTVeInfCTeIde {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cCT")]
    public required string CCT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CFOP")]
    public required TCFOP CFOP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte natOp")]
    public required string NatOp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte mod")]
    public required TModGTVe Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte serie")]
    public required string Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nCT")]
    public required TNF NCT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dhEmi")]
    public required string DhEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpImp")]
    public required string TpImp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpEmis")]
    public required string TpEmis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cDV")]
    public required string CDV { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpCTe")]
    public required string TpCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte verProc")]
    public required string VerProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMunEnv")]
    public required TCodMunIBGE CMunEnv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMunEnv")]
    public required string XMunEnv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UFEnv")]
    public required TUF UFEnv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte modal")]
    public required string Modal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpServ")]
    public required string TpServ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte indIEToma")]
    public required string IndIEToma { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dhSaidaOrig")]
    public required string DhSaidaOrig { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dhChegadaDest")]
    public required string DhChegadaDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte toma,omitempty")]
    public TGTVeInfCTeIdeToma? Toma { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tomaTerceiro,omitempty")]
    public TGTVeInfCTeIdeTomaTerceiro? TomaTerceiro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dhCont,omitempty")]
    public TDateTimeUTC? DhCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xJust,omitempty")]
    public string? XJust { get; init; }
}
public sealed class TGTVeInfCTeComplObsCont {
    [FiscalTributarioBrasil.XmlField("xCampo,attr")]
    public required string XCampo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xTexto")]
    public required string XTexto { get; init; }
}
public sealed class TGTVeInfCTeComplObsFisco {
    [FiscalTributarioBrasil.XmlField("xCampo,attr")]
    public required string XCampo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xTexto")]
    public required string XTexto { get; init; }
}
public sealed class TGTVeInfCTeCompl {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xCaracAd,omitempty")]
    public string? XCaracAd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xCaracSer,omitempty")]
    public string? XCaracSer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xEmi,omitempty")]
    public string? XEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xObs,omitempty")]
    public string? XObs { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ObsCont,omitempty")]
    public required TGTVeInfCTeComplObsCont[] ObsCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ObsFisco,omitempty")]
    public required TGTVeInfCTeComplObsFisco[] ObsFisco { get; init; }
}
public sealed class TGTVeInfCTeEmit {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IE")]
    public required string IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IEST,omitempty")]
    public string? IEST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xFant,omitempty")]
    public string? XFant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte enderEmit")]
    public required TEndeEmi EnderEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ISUFEmit,omitempty")]
    public string? ISUFEmit { get; init; }
}
public sealed class TGTVeInfCTeRem {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xFant,omitempty")]
    public string? XFant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte fone,omitempty")]
    public TFone? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte enderReme")]
    public required TEndereco EnderReme { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte email,omitempty")]
    public string? Email { get; init; }
}
public sealed class TGTVeInfCTeDest {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte fone,omitempty")]
    public TFone? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ISUF,omitempty")]
    public string? ISUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte enderDest")]
    public required TEndereco EnderDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte email,omitempty")]
    public TEmail? Email { get; init; }
}
public sealed class TGTVeInfCTeDetGTVInfEspecie {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpEspecie")]
    public required string TpEspecie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vEspecie")]
    public required TDec1302 VEspecie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpNumerario")]
    public required string TpNumerario { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMoedaEstr,omitempty")]
    public string? XMoedaEstr { get; init; }
}
public sealed class TGTVeInfCTeDetGTVInfVeiculo {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte placa")]
    public required TPlaca Placa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UF,omitempty")]
    public TUF? UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte RNTRC,omitempty")]
    public string? RNTRC { get; init; }
}
public sealed class TGTVeInfCTeDetGTV {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infEspecie,omitempty")]
    public required TGTVeInfCTeDetGTVInfEspecie[] InfEspecie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte qCarga")]
    public required TDec1104 QCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infVeiculo,omitempty")]
    public required TGTVeInfCTeDetGTVInfVeiculo[] InfVeiculo { get; init; }
}
public sealed class TGTVeInfCTeAutXML {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
}
public sealed class TGTVeInfCTe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required string Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ide")]
    public required TGTVeInfCTeIde Ide { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte compl,omitempty")]
    public TGTVeInfCTeCompl? Compl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte emit")]
    public required TGTVeInfCTeEmit Emit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte rem")]
    public required TGTVeInfCTeRem Rem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dest")]
    public required TGTVeInfCTeDest Dest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte origem,omitempty")]
    public TEndeEmi? Origem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte destino,omitempty")]
    public TEndeEmi? Destino { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte detGTV")]
    public required TGTVeInfCTeDetGTV DetGTV { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte autXML,omitempty")]
    public required TGTVeInfCTeAutXML[] AutXML { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infRespTec,omitempty")]
    public TRespTec? InfRespTec { get; init; }
}
public sealed class TGTVeInfCTeSupl {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte qrCodCTe")]
    public required string QRCodCTe { get; init; }
}
public sealed class TGTVe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required string Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infCte")]
    public required TGTVeInfCTe InfCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infCTeSupl,omitempty")]
    public TGTVeInfCTeSupl? InfCTeSupl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public sealed class TIBSCBSMonoTotGIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TIBSCBSMonoTotGIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TIBSCBSMonoTotGIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSUF")]
    public required TIBSCBSMonoTotGIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSMun")]
    public required TIBSCBSMonoTotGIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCredPres")]
    public required TDec1302RTC VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCredPresCondSus")]
    public required TDec1302RTC VCredPresCondSus { get; init; }
}
public sealed class TIBSCBSMonoTotGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBS")]
    public required TDec1302RTC VCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCredPres")]
    public required TDec1302RTC VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCredPresCondSus")]
    public required TDec1302RTC VCredPresCondSus { get; init; }
}
public sealed class TIBSCBSMonoTotGMono {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSMono")]
    public required TDec1302RTC VIBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBSMono")]
    public required TDec1302RTC VCBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSMonoReten")]
    public required TDec1302RTC VIBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBSMonoReten")]
    public required TDec1302RTC VCBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSMonoRet")]
    public required TDec1302RTC VIBSMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBSMonoRet")]
    public required TDec1302RTC VCBSMonoRet { get; init; }
}
public sealed class TIBSCBSMonoTotGEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public sealed class TIBSCBSMonoTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBCIBSCBS")]
    public required TDec1302RTC VBCIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBS,omitempty")]
    public TIBSCBSMonoTotGIBS? GIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gCBS,omitempty")]
    public TIBSCBSMonoTotGCBS? GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gMono,omitempty")]
    public TIBSCBSMonoTotGMono? GMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty")]
    public TIBSCBSMonoTotGEstornoCred? GEstornoCred { get; init; }
}
public sealed class TIBSCBSTotGIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TIBSCBSTotGIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TIBSCBSTotGIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSUF")]
    public required TIBSCBSTotGIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSMun")]
    public required TIBSCBSTotGIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBS")]
    public required TDec1302RTC VIBS { get; init; }
}
public sealed class TIBSCBSTotGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TIBSCBSTotGTribSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSSN")]
    public required TDec1302RTC VIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBSSN")]
    public required TDec1302RTC VCBSSN { get; init; }
}
public sealed class TIBSCBSTotGEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public sealed class TIBSCBSTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBCIBSCBS")]
    public required TDec1302RTC VBCIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBS")]
    public required TIBSCBSTotGIBS GIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gCBS")]
    public required TIBSCBSTotGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gTribSN,omitempty")]
    public TIBSCBSTotGTribSN? GTribSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty")]
    public TIBSCBSTotGEstornoCred? GEstornoCred { get; init; }
}
public readonly record struct TIPv4(string Value);
public sealed class TIS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CSTIS")]
    public required TCST CSTIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cClassTribIS")]
    public required TcClassTrib CClassTribIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBCIS,omitempty")]
    public TDec1302RTC? VBCIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pIS,omitempty")]
    public TDec030204RTC? PIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte adRemIS,omitempty")]
    public TDec030204RTC? AdRemIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte uTrib,omitempty")]
    public string? UTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte qTrib,omitempty")]
    public TDec1104OpRTC? QTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIS,omitempty")]
    public TDec1302RTC? VIS { get; init; }
}
public sealed class TISTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIS")]
    public required TDec1302RTC VIS { get; init; }
}
public readonly record struct TIDLote(string Value);
public readonly record struct TIe(string Value);
public readonly record struct TIeDest(string Value);
public sealed class TImpICMS00 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pICMS")]
    public required TDec0302 PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMS")]
    public required TDec1302 VICMS { get; init; }
}
public sealed class TImpICMS20 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pRedBC")]
    public required TDec0302Opc PRedBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pICMS")]
    public required TDec0302 PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpICMS45 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpICMS60 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBCSTRet")]
    public required TDec1302 VBCSTRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSSTRet")]
    public required TDec1302 VICMSSTRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pICMSSTRet")]
    public required TDec0302 PICMSSTRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCred,omitempty")]
    public TDec1302? VCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpICMS90 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pRedBC,omitempty")]
    public TDec0302Opc? PRedBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pICMS")]
    public required TDec0302 PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCred,omitempty")]
    public TDec1302? VCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpICMSOutraUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pRedBCOutraUF,omitempty")]
    public TDec0302Opc? PRedBCOutraUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBCOutraUF")]
    public required TDec1302 VBCOutraUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pICMSOutraUF")]
    public required TDec0302 PICMSOutraUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSOutraUF")]
    public required TDec1302 VICMSOutraUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpICMSSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte indSN")]
    public required string IndSN { get; init; }
}
public sealed class TImpGICMSPrevistoPagtoAntecip {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSPrevisto")]
    public required TDec1302 VICMSPrevisto { get; init; }
}
public sealed class TImp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ICMS00,omitempty")]
    public TImpICMS00? ICMS00 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ICMS20,omitempty")]
    public TImpICMS20? ICMS20 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ICMS45,omitempty")]
    public TImpICMS45? ICMS45 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ICMS60,omitempty")]
    public TImpICMS60? ICMS60 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ICMS90,omitempty")]
    public TImpICMS90? ICMS90 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ICMSOutraUF,omitempty")]
    public TImpICMSOutraUF? ICMSOutraUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ICMSSN,omitempty")]
    public TImpICMSSN? ICMSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gICMSPrevistoPagtoAntecip,omitempty")]
    public TImpGICMSPrevistoPagtoAntecip? GICMSPrevistoPagtoAntecip { get; init; }
}
public sealed class TImpOSICMS00 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pICMS")]
    public required TDec0302 PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMS")]
    public required TDec1302 VICMS { get; init; }
}
public sealed class TImpOSICMS20 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pRedBC")]
    public required TDec0302Opc PRedBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pICMS")]
    public required TDec0302 PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpOSICMS45 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpOSICMS90 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pRedBC,omitempty")]
    public TDec0302Opc? PRedBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pICMS")]
    public required TDec0302 PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCred,omitempty")]
    public TDec1302? VCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpOSICMSOutraUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pRedBCOutraUF,omitempty")]
    public TDec0302Opc? PRedBCOutraUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vBCOutraUF")]
    public required TDec1302 VBCOutraUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pICMSOutraUF")]
    public required TDec0302 PICMSOutraUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSOutraUF")]
    public required TDec1302 VICMSOutraUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpOSICMSSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte indSN")]
    public required string IndSN { get; init; }
}
public sealed class TImpOSGICMSPrevistoPagtoAntecip {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vICMSPrevisto")]
    public required TDec1302 VICMSPrevisto { get; init; }
}
public sealed class TImpOS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ICMS00,omitempty")]
    public TImpOSICMS00? ICMS00 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ICMS20,omitempty")]
    public TImpOSICMS20? ICMS20 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ICMS45,omitempty")]
    public TImpOSICMS45? ICMS45 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ICMS90,omitempty")]
    public TImpOSICMS90? ICMS90 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ICMSOutraUF,omitempty")]
    public TImpOSICMSOutraUF? ICMSOutraUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte ICMSSN,omitempty")]
    public TImpOSICMSSN? ICMSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gICMSPrevistoPagtoAntecip,omitempty")]
    public TImpOSGICMSPrevistoPagtoAntecip? GICMSPrevistoPagtoAntecip { get; init; }
}
public readonly record struct TIndDoacao(string Value);
public readonly record struct TJust(string Value);
public readonly record struct TLatitude(string Value);
public sealed class TLocal {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UF")]
    public required TUF UF { get; init; }
}
public readonly record struct TLongitude(string Value);
public readonly record struct TMed(string Value);
public readonly record struct TModCT(string Value);
public readonly record struct TModCTOS(string Value);
public readonly record struct TModCTCargaOS(string Value);
public readonly record struct TModDoc(string Value);
public readonly record struct TModGTVe(string Value);
public readonly record struct TModNF(string Value);
public readonly record struct TModTransp(string Value);
public readonly record struct TModTranspGTVe(string Value);
public readonly record struct TModTranspOS(string Value);
public readonly record struct TModTranspSimp(string Value);
public sealed class TMonofasiaGMonoPadrao {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte qBCMono")]
    public required TDec1104RTC QBCMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte adRemIBS")]
    public required TDec030204RTC AdRemIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte adRemCBS")]
    public required TDec030204RTC AdRemCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSMono")]
    public required TDec1302RTC VIBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBSMono")]
    public required TDec1302RTC VCBSMono { get; init; }
}
public sealed class TMonofasiaGMonoReten {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte qBCMonoReten")]
    public required TDec1104RTC QBCMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte adRemIBSReten")]
    public required TDec030204RTC AdRemIBSReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSMonoReten")]
    public required TDec1302RTC VIBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte adRemCBSReten")]
    public required TDec030204RTC AdRemCBSReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBSMonoReten")]
    public required TDec1302RTC VCBSMonoReten { get; init; }
}
public sealed class TMonofasiaGMonoRet {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte qBCMonoRet")]
    public required TDec1104RTC QBCMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte adRemIBSRet")]
    public required TDec030204RTC AdRemIBSRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSMonoRet")]
    public required TDec1302RTC VIBSMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte adRemCBSRet")]
    public required TDec030204RTC AdRemCBSRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBSMonoRet")]
    public required TDec1302RTC VCBSMonoRet { get; init; }
}
public sealed class TMonofasiaGMonoDif {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pDifIBS")]
    public required TDec030204RTC PDifIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSMonoDif")]
    public required TDec1302RTC VIBSMonoDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pDifCBS")]
    public required TDec030204RTC PDifCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBSMonoDif")]
    public required TDec1302RTC VCBSMonoDif { get; init; }
}
public sealed class TMonofasia {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gMonoPadrao,omitempty")]
    public TMonofasiaGMonoPadrao? GMonoPadrao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gMonoReten,omitempty")]
    public TMonofasiaGMonoReten? GMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gMonoRet,omitempty")]
    public TMonofasiaGMonoRet? GMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gMonoDif,omitempty")]
    public TMonofasiaGMonoDif? GMonoDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTotIBSMonoItem")]
    public required TDec1302RTC VTotIBSMonoItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTotCBSMonoItem")]
    public required TDec1302RTC VTotCBSMonoItem { get; init; }
}
public readonly record struct TMotivo(string Value);
public readonly record struct TNF(string Value);
public readonly record struct TOperCompraGov(string Value);
public readonly record struct TPagAnt(string Value);
public sealed class TPagRef {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte refDFe,omitempty")]
    public required TChDFeRTC[] RefDFe { get; init; }
}
public sealed class TPagamentoRTC {
    [FiscalTributarioBrasil.XmlField("nPag,attr")]
    public required string NPag { get; init; }
    [FiscalTributarioBrasil.XmlField("idTransacao,attr")]
    public required string IDTransacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpMeioPgto")]
    public required string TpMeioPgto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJReceb")]
    public required TCNPJRTC CNPJReceb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJBasePSP")]
    public required TCNPJBaseRTC CNPJBasePSP { get; init; }
}
public readonly record struct TPlaca(string Value);
public readonly record struct TProcEmi(string Value);
public readonly record struct TProcEmiCTe(string Value);
public readonly record struct TProt(string Value);
public sealed class TProtCTeInfProt {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chCTe")]
    public required TChDFe ChCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dhRecbto")]
    public required TDateTimeUTC DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nProt,omitempty")]
    public TProt? NProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte digVal,omitempty")]
    public DigestValueType? DigVal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMotivo")]
    public required TMotivo XMotivo { get; init; }
}
public sealed class TProtCTeInfFisco {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMsg")]
    public required TStat CMsg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMsg")]
    public required TMotivo XMsg { get; init; }
}
public sealed class TProtCTe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required string Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infProt")]
    public required TProtCTeInfProt InfProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infFisco,omitempty")]
    public TProtCTeInfFisco? InfFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature,omitempty")]
    public SignatureType? Signature { get; init; }
}
public sealed class TProtCTeOSInfProt {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chCTe")]
    public required TChDFe ChCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dhRecbto")]
    public required TDateTimeUTC DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nProt,omitempty")]
    public TProt? NProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte digVal,omitempty")]
    public DigestValueType? DigVal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMotivo")]
    public required TMotivo XMotivo { get; init; }
}
public sealed class TProtCTeOSInfFisco {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMsg")]
    public required TStat CMsg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMsg")]
    public required TMotivo XMsg { get; init; }
}
public sealed class TProtCTeOS {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required string Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infProt")]
    public required TProtCTeOSInfProt InfProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infFisco,omitempty")]
    public TProtCTeOSInfFisco? InfFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature,omitempty")]
    public SignatureType? Signature { get; init; }
}
public sealed class TProtGTVeInfProt {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chCTe")]
    public required TChDFe ChCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dhRecbto")]
    public required TDateTimeUTC DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nProt,omitempty")]
    public TProt? NProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte digVal,omitempty")]
    public DigestValueType? DigVal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMotivo")]
    public required TMotivo XMotivo { get; init; }
}
public sealed class TProtGTVeInfFisco {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cMsg")]
    public required TStat CMsg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMsg")]
    public required TMotivo XMsg { get; init; }
}
public sealed class TProtGTVe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required string Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infProt")]
    public required TProtGTVeInfProt InfProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infFisco,omitempty")]
    public TProtGTVeInfFisco? InfFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature,omitempty")]
    public SignatureType? Signature { get; init; }
}
public readonly record struct TRBSN(string Value);
public readonly record struct TRNTRC(string Value);
public sealed class TRSAKeyValueType {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte Modulus")]
    public required Base64Binary Modulus { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte Exponent")]
    public required Base64Binary Exponent { get; init; }
}
public readonly record struct TRec(string Value);
public sealed class TRed {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pRedAliq")]
    public required TDec030204RTC PRedAliq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pAliqEfet")]
    public required TDec030204RTC PAliqEfet { get; init; }
}
public readonly record struct TRegimeIBSCBS(string Value);
public sealed class TRespTec {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xContato")]
    public required string XContato { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte email")]
    public required TEmail Email { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte fone")]
    public required string Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte idCSRT,omitempty")]
    public string? IDCSRT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte hashCSRT,omitempty")]
    public string? HashCSRT { get; init; }
}
public sealed class TRetCTe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerCTe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte protCTe,omitempty")]
    public TProtCTe? ProtCTe { get; init; }
}
public sealed class TRetCTeOS {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerCTe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte protCTe,omitempty")]
    public TProtCTeOS? ProtCTe { get; init; }
}
public sealed class TRetCTeSimp {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerCTe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte protCTe,omitempty")]
    public TProtCTe? ProtCTe { get; init; }
}
public sealed class TRetGTVe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerCTe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte protCTe,omitempty")]
    public TProtGTVe? ProtCTe { get; init; }
}
public readonly record struct TSerie(string Value);
public readonly record struct TServ(string Value);
public readonly record struct TStat(string Value);
public readonly record struct TString(string Value);
public readonly record struct TStringRTC(string Value);
public readonly record struct TTime(string Value);
public sealed class TTotalSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vRBSNTot")]
    public required TDec1302RTC VRBSNTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSSNTot,omitempty")]
    public TDec1302RTC? VIBSSNTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSSNtotPendSusp,omitempty")]
    public TDec1302RTC? VIBSSNtotPendSusp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBSSNTot,omitempty")]
    public TDec1302RTC? VCBSSNTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBSSNtotPendSusp,omitempty")]
    public TDec1302RTC? VCBSSNtotPendSusp { get; init; }
}
public readonly record struct TTpCredPresIBSZFM(string Value);
public sealed class TTransfCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TTribBPe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gTribSN,omitempty")]
    public TTribSN? GTribSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribCTe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gTribSN,omitempty")]
    public TTribSN? GTribSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribCompraGov {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pAliqIBSUF")]
    public required TDec030204RTC PAliqIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTribIBSUF")]
    public required TDec1302RTC VTribIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pAliqIBSMun")]
    public required TDec030204RTC PAliqIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTribIBSMun")]
    public required TDec1302RTC VTribIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pAliqCBS")]
    public required TDec030204RTC PAliqCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTribCBS")]
    public required TDec1302RTC VTribCBS { get; init; }
}
public sealed class TTribItemSN {
    [FiscalTributarioBrasil.XmlField("nItem,attr")]
    public required string NItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vRBSNItem")]
    public required TDec1302RTC VRBSNItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpRBSN")]
    public required TRBSN TpRBSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pIBSSN,omitempty")]
    public TDec030204RTC? PIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSSN,omitempty")]
    public TDec1302RTC? VIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pCBSSN,omitempty")]
    public TDec030204RTC? PCBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBSSN,omitempty")]
    public TDec1302RTC? VCBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSPendSusp,omitempty")]
    public TDec1302RTC? VIBSPendSusp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBSPendSusp,omitempty")]
    public TDec1302RTC? VCBSPendSusp { get; init; }
}
public sealed class TTribNF3e {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFAg {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gTribSN,omitempty")]
    public TTribSN? GTribSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFCe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty")]
    public TCIBSNFe? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSCBSMono,omitempty")]
    public TMonofasia? GIBSCBSMono { get; init; }
}
public sealed class TTribNFCom {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gTribSN,omitempty")]
    public TTribSN? GTribSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFGas {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSCBS,omitempty")]
    public TCIBSNFe? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSCBSMono,omitempty")]
    public TMonofasia? GIBSCBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gTransfCred,omitempty")]
    public TTransfCred? GTransfCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gAjusteCompet,omitempty")]
    public TAjusteCompet? GAjusteCompet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gCredPresOper,omitempty")]
    public TCredPresOper? GCredPresOper { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gCredPresIBSZFM,omitempty")]
    public TCredPresIBSZFM? GCredPresIBSZFM { get; init; }
}
public sealed class TTribRegular {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CSTReg")]
    public required TCST CSTReg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cClassTribReg")]
    public required TcClassTrib CClassTribReg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pAliqEfetRegIBSUF")]
    public required TDec030204RTC PAliqEfetRegIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTribRegIBSUF")]
    public required TDec1302RTC VTribRegIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pAliqEfetRegIBSMun")]
    public required TDec030204RTC PAliqEfetRegIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTribRegIBSMun")]
    public required TDec1302RTC VTribRegIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public sealed class TTribSNGIBSSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pIBSSN")]
    public required TDec030204RTC PIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vIBSSN")]
    public required TDec1302RTC VIBSSN { get; init; }
}
public sealed class TTribSNGCBSSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte pCBSSN")]
    public required TDec030204RTC PCBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vCBSSN")]
    public required TDec1302RTC VCBSSN { get; init; }
}
public sealed class TTribSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gIBSSN,omitempty")]
    public TTribSNGIBSSN? GIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte gCBSSN,omitempty")]
    public TTribSNGCBSSN? GCBSSN { get; init; }
}
public readonly record struct TUFSemEX(string Value);
public readonly record struct TUF(string Value);
public sealed class TUnidCargaLacUnidCarga {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nLacre")]
    public required string NLacre { get; init; }
}
public sealed class TUnidCarga {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpUnidCarga")]
    public required TtipoUnidCarga TpUnidCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte idUnidCarga")]
    public required TContainer IDUnidCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte lacUnidCarga,omitempty")]
    public required TUnidCargaLacUnidCarga[] LacUnidCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte qtdRat,omitempty")]
    public TDec03020303? QtdRat { get; init; }
}
public sealed class TUnidadeTranspLacUnidTransp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nLacre")]
    public required string NLacre { get; init; }
}
public sealed class TUnidadeTransp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpUnidTransp")]
    public required TtipoUnidTransp TpUnidTransp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte idUnidTransp")]
    public required TContainer IDUnidTransp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte lacUnidTransp,omitempty")]
    public required TUnidadeTranspLacUnidTransp[] LacUnidTransp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infUnidCarga,omitempty")]
    public required TUnidCarga[] InfUnidCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte qtdRat,omitempty")]
    public TDec03020303? QtdRat { get; init; }
}
public readonly record struct TVerAplic(string Value);
public readonly record struct TVerCTe(string Value);
public readonly record struct Tano(string Value);
public readonly record struct TcClassTrib(string Value);
public readonly record struct TcCredPres(string Value);
public readonly record struct TtipoUnidCarga(string Value);
public readonly record struct TtipoUnidTransp(string Value);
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
public sealed class AquavContentBalsa {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xBalsa")]
    public required string XBalsa { get; init; }
}
public sealed class AquavContentDetContLacre {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nLacre")]
    public required string NLacre { get; init; }
}
public sealed class AquavContentDetContInfDocInfNF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte serie")]
    public required string Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nDoc")]
    public required string NDoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte unidRat,omitempty")]
    public TDec03020303? UnidRat { get; init; }
}
public sealed class AquavContentDetContInfDocInfNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chave")]
    public required TChDFe Chave { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte unidRat,omitempty")]
    public TDec03020303? UnidRat { get; init; }
}
public sealed class AquavContentDetContInfDoc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infNF,omitempty")]
    public required AquavContentDetContInfDocInfNF[] InfNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infNFe,omitempty")]
    public required AquavContentDetContInfDocInfNFe[] InfNFe { get; init; }
}
public sealed class AquavContentDetCont {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nCont")]
    public required TContainer NCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte lacre,omitempty")]
    public required AquavContentDetContLacre[] Lacre { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infDoc,omitempty")]
    public AquavContentDetContInfDoc? InfDoc { get; init; }
}
public sealed class AquavContent {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vPrest")]
    public required TDec1302 VPrest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vAFRMM")]
    public required TDec1302 VAFRMM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNavio")]
    public required string XNavio { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte balsa,omitempty")]
    public required AquavContentBalsa[] Balsa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nViag,omitempty")]
    public string? NViag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte direc")]
    public required string Direc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte irin")]
    public required string Irin { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte detCont,omitempty")]
    public required AquavContentDetCont[] DetCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpNav,omitempty")]
    public string? TpNav { get; init; }
}
public sealed class Aquav {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte aquav")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required AquavContent Content { get; init; }
}
public sealed class Signature {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureType Content { get; init; }
}
