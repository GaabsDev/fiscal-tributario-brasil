#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_nfce__nfe_v4_00;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public sealed class TALCZFMCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public sealed class TALCZFMCBSNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpALCZFMCBS")]
    public required string TpALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nProcSuframa,omitempty")]
    public string? NProcSuframa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public sealed class TAjusteCompet {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe competApur")]
    public required TCompetApur CompetApur { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public readonly record struct TAmb(string Value);
public sealed class TCIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pIBSUF")]
    public required TDec030204RTC PIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TCIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pIBSMun")]
    public required TDec030204RTC PIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TCIBSGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pCBS")]
    public required TDec030204RTC PCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gALCZFMCBS,omitempty")]
    public TALCZFMCBS? GALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TCIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vBC")]
    public required TDec1302RTC VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSUF")]
    public required TCIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSMun")]
    public required TCIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gCBS")]
    public required TCIBSGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gTribRegular,omitempty")]
    public TTribRegular? GTribRegular { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gTribCompraGov,omitempty")]
    public TTribCompraGov? GTribCompraGov { get; init; }
}
public sealed class TCIBSNFeGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pIBSUF")]
    public required TDec030204RTC PIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TCIBSNFeGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pIBSMun")]
    public required TDec030204RTC PIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TCIBSNFeGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pCBS")]
    public required TDec030204RTC PCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gALCZFMCBS,omitempty")]
    public TALCZFMCBSNFe? GALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TCIBSNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vBC")]
    public required TDec1302RTC VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSUF")]
    public required TCIBSNFeGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSMun")]
    public required TCIBSNFeGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gCBS")]
    public required TCIBSNFeGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gTribRegular,omitempty")]
    public TTribRegular? GTribRegular { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gTribCompraGov,omitempty")]
    public TTribCompraGov? GTribCompraGov { get; init; }
}
public readonly record struct TCListServ(string Value);
public readonly record struct TCOrgaoIBGE(string Value);
public readonly record struct TCST(string Value);
public readonly record struct TChDFeRTC(string Value);
public readonly record struct TChNFe(string Value);
public readonly record struct TCNPJ(string Value);
public readonly record struct TCNPJBaseRTC(string Value);
public readonly record struct TCNPJOpc(string Value);
public readonly record struct TCNPJRTC(string Value);
public readonly record struct TCNPJVar(string Value);
public readonly record struct TCodMunIBGE(string Value);
public readonly record struct TCodUFIBGE(string Value);
public readonly record struct TCompetApur(string Value);
public sealed class TCompraGov {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpEnteGov")]
    public required TEnteGov TpEnteGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pRedutor")]
    public required TDec030204RTC PRedutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpOperGov")]
    public required TOperCompraGov TpOperGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe refDFeAnt,omitempty")]
    public required TChDFeRTC[] RefDFeAnt { get; init; }
}
public sealed class TCompraGovReduzido {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpEnteGov")]
    public required TEnteGov TpEnteGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pRedutor")]
    public required TDec030204RTC PRedutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpOperGov")]
    public required TOperCompraGov TpOperGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe refDFeAnt,omitempty")]
    public required TChDFeRTC[] RefDFeAnt { get; init; }
}
public sealed class TConsReciNFe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nRec")]
    public required TRec NRec { get; init; }
}
public readonly record struct TCPF(string Value);
public readonly record struct TCPFVar(string Value);
public sealed class TCredPres {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pCredPres")]
    public required TDec030204RTC PCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCredPres,omitempty")]
    public TDec1302RTC? VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCredPresCondSus,omitempty")]
    public TDec1302RTC? VCredPresCondSus { get; init; }
}
public sealed class TCredPresIBSZFM {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe competApur")]
    public required TCompetApur CompetApur { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpCredPresIBSZFM")]
    public required TTpCredPresIBSZFM TpCredPresIBSZFM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCredPresIBSZFM")]
    public required TDec1302RTC VCredPresIBSZFM { get; init; }
}
public sealed class TCredPresOper {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vBCCredPres")]
    public required TDec1302RTC VBCCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cCredPres")]
    public required TcCredPres CCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSCredPres,omitempty")]
    public TCredPres? GIBSCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gCBSCredPres,omitempty")]
    public TCredPres? GCBSCredPres { get; init; }
}
public readonly record struct TData(string Value);
public readonly record struct TDateTimeUTC(string Value);
public readonly record struct TDec1104RTC(string Value);
public readonly record struct TDec1302RTC(string Value);
public readonly record struct TDec0104v(string Value);
public readonly record struct TDec0204v(string Value);
public readonly record struct TDec0302Max100(string Value);
public readonly record struct TDec030204RTC(string Value);
public readonly record struct TDec0302a04(string Value);
public readonly record struct TDec0302a04Max100(string Value);
public readonly record struct TDec0302a04Opc(string Value);
public readonly record struct TDec0304Max100(string Value);
public readonly record struct TDec03v00a04Max100Opc(string Value);
public readonly record struct TDec0803v(string Value);
public readonly record struct TDec1104(string Value);
public readonly record struct TDec1104OpRTC(string Value);
public readonly record struct TDec1104Opc(string Value);
public readonly record struct TDec1104v(string Value);
public readonly record struct TDec1110v(string Value);
public readonly record struct TDec1203(string Value);
public readonly record struct TDec1204(string Value);
public readonly record struct TDec1204Opc(string Value);
public readonly record struct TDec1204temperatura(string Value);
public readonly record struct TDec1204v(string Value);
public readonly record struct TDec1302(string Value);
public readonly record struct TDec1302Opc(string Value);
public sealed class TDevTrib {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pDevTrib,omitempty")]
    public TDec030204RTC? PDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
}
public sealed class TDif {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pDif")]
    public required TDec030204RTC PDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDif")]
    public required TDec1302RTC VDif { get; init; }
}
public sealed class TEnderEmi {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe UF")]
    public required TUFEmi UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CEP")]
    public required string CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cPais,omitempty")]
    public string? CPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xPais,omitempty")]
    public string? XPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe fone,omitempty")]
    public string? Fone { get; init; }
}
public sealed class TEndereco {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe UF")]
    public required TUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CEP,omitempty")]
    public string? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cPais,omitempty")]
    public string? CPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xPais,omitempty")]
    public string? XPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe fone,omitempty")]
    public string? Fone { get; init; }
}
public readonly record struct TEnteGov(string Value);
public sealed class TEnviNFe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe idLote")]
    public required TIDLote IDLote { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe indSinc")]
    public required string IndSinc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe NFe,omitempty")]
    public required TNFe[] NFe { get; init; }
}
public sealed class TEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public readonly record struct TFinNFe(string Value);
public readonly record struct TGuid(string Value);
public sealed class TIBSCBSMonoTotGIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TIBSCBSMonoTotGIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TIBSCBSMonoTotGIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSUF")]
    public required TIBSCBSMonoTotGIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSMun")]
    public required TIBSCBSMonoTotGIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCredPres")]
    public required TDec1302RTC VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCredPresCondSus")]
    public required TDec1302RTC VCredPresCondSus { get; init; }
}
public sealed class TIBSCBSMonoTotGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBS")]
    public required TDec1302RTC VCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCredPres")]
    public required TDec1302RTC VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCredPresCondSus")]
    public required TDec1302RTC VCredPresCondSus { get; init; }
}
public sealed class TIBSCBSMonoTotGMono {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSMono")]
    public required TDec1302RTC VIBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSMono")]
    public required TDec1302RTC VCBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSMonoReten")]
    public required TDec1302RTC VIBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSMonoReten")]
    public required TDec1302RTC VCBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSMonoRet")]
    public required TDec1302RTC VIBSMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSMonoRet")]
    public required TDec1302RTC VCBSMonoRet { get; init; }
}
public sealed class TIBSCBSMonoTotGEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public sealed class TIBSCBSMonoTotGTribSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSSN")]
    public required TDec1302RTC VIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSSN")]
    public required TDec1302RTC VCBSSN { get; init; }
}
public sealed class TIBSCBSMonoTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vBCIBSCBS")]
    public required TDec1302RTC VBCIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBS,omitempty")]
    public TIBSCBSMonoTotGIBS? GIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gCBS,omitempty")]
    public TIBSCBSMonoTotGCBS? GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gMono,omitempty")]
    public TIBSCBSMonoTotGMono? GMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty")]
    public TIBSCBSMonoTotGEstornoCred? GEstornoCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gTribSN,omitempty")]
    public TIBSCBSMonoTotGTribSN? GTribSN { get; init; }
}
public sealed class TIBSCBSTotGIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TIBSCBSTotGIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TIBSCBSTotGIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSUF")]
    public required TIBSCBSTotGIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSMun")]
    public required TIBSCBSTotGIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBS")]
    public required TDec1302RTC VIBS { get; init; }
}
public sealed class TIBSCBSTotGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TIBSCBSTotGEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public sealed class TIBSCBSTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vBCIBSCBS")]
    public required TDec1302RTC VBCIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBS")]
    public required TIBSCBSTotGIBS GIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gCBS")]
    public required TIBSCBSTotGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty")]
    public TIBSCBSTotGEstornoCred? GEstornoCred { get; init; }
}
public sealed class TIS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CSTIS")]
    public required TCST CSTIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cClassTribIS")]
    public required TcClassTrib CClassTribIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vBCIS,omitempty")]
    public TDec1302RTC? VBCIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pIS,omitempty")]
    public TDec030204RTC? PIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe adRemIS,omitempty")]
    public TDec030204RTC? AdRemIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe uTrib,omitempty")]
    public string? UTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qTrib,omitempty")]
    public TDec1104OpRTC? QTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIS,omitempty")]
    public TDec1302RTC? VIS { get; init; }
}
public sealed class TISTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIS")]
    public required TDec1302RTC VIS { get; init; }
}
public readonly record struct TIDLote(string Value);
public readonly record struct TIe(string Value);
public readonly record struct TIeDest(string Value);
public readonly record struct TIeDestNaoIsento(string Value);
public readonly record struct TIeST(string Value);
public readonly record struct TIndDoacao(string Value);
public sealed class TInfRespTec {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNPJ")]
    public required TCNPJOpc CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xContato")]
    public required string XContato { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe email")]
    public required string Email { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe fone")]
    public required string Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe idCSRT,omitempty")]
    public string? IDCSRT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe hashCSRT,omitempty")]
    public string? HashCSRT { get; init; }
}
public sealed class TIPIIPITrib {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vBC,omitempty")]
    public TDec1302? VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pIPI,omitempty")]
    public TDec0302a04? PIPI { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qUnid,omitempty")]
    public TDec1204v? QUnid { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vUnid,omitempty")]
    public TDec1104? VUnid { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIPI")]
    public required TDec1302 VIPI { get; init; }
}
public sealed class TIPIIPINT {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CST")]
    public required string CST { get; init; }
}
public sealed class TIPI {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNPJProd,omitempty")]
    public TCNPJ? CNPJProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cSelo,omitempty")]
    public string? CSelo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qSelo,omitempty")]
    public string? QSelo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cEnq")]
    public required string CEnq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe IPITrib,omitempty")]
    public TIPIIPITrib? IPITrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe IPINT,omitempty")]
    public TIPIIPINT? IPINT { get; init; }
}
public readonly record struct TJust(string Value);
public sealed class TLocal {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xNome,omitempty")]
    public string? XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe UF")]
    public required TUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CEP,omitempty")]
    public string? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cPais,omitempty")]
    public string? CPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xPais,omitempty")]
    public string? XPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe fone,omitempty")]
    public string? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe email,omitempty")]
    public string? Email { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe IE,omitempty")]
    public TIe? IE { get; init; }
}
public readonly record struct TMed(string Value);
public readonly record struct TMod(string Value);
public sealed class TMonofasiaGIBSMonoAdRemGMonoPadrao {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qBCMono")]
    public required TDec1104RTC QBCMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe adRemIBS")]
    public required TDec030204RTC AdRemIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSMono")]
    public required TDec1302RTC VIBSMono { get; init; }
}
public sealed class TMonofasiaGIBSMonoAdRemGMonoReten {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qBCMonoReten")]
    public required TDec1104RTC QBCMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe adRemIBSReten")]
    public required TDec030204RTC AdRemIBSReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSMonoReten")]
    public required TDec1302RTC VIBSMonoReten { get; init; }
}
public sealed class TMonofasiaGIBSMonoAdRemGMonoRet {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSMonoRet")]
    public required TDec1302RTC VIBSMonoRet { get; init; }
}
public sealed class TMonofasiaGIBSMonoAdRemGpBioDiferenca {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qBCBioComb")]
    public required TDec1104RTC QBCBioComb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSDiferenca")]
    public required TDec1302RTC VIBSDiferenca { get; init; }
}
public sealed class TMonofasiaGIBSMonoAdRem {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gMonoPadrao,omitempty")]
    public TMonofasiaGIBSMonoAdRemGMonoPadrao? GMonoPadrao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gMonoReten,omitempty")]
    public TMonofasiaGIBSMonoAdRemGMonoReten? GMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gMonoRet,omitempty")]
    public TMonofasiaGIBSMonoAdRemGMonoRet? GMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gpBioDiferenca,omitempty")]
    public TMonofasiaGIBSMonoAdRemGpBioDiferenca? GpBioDiferenca { get; init; }
}
public sealed class TMonofasiaGIBSMonoAdValoremGMonoPadrao {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vBCMono")]
    public required TDec1302RTC VBCMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pAliqMonoUF")]
    public required TDec030204RTC PAliqMonoUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSMonoUF")]
    public required TDec1302RTC VIBSMonoUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pAliqMonoMun")]
    public required TDec030204RTC PAliqMonoMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSMonoMun")]
    public required TDec1302RTC VIBSMonoMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSMono")]
    public required TDec1302RTC VIBSMono { get; init; }
}
public sealed class TMonofasiaGIBSMonoAdValoremGMonoReten {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vBCMonoReten")]
    public required TDec1302RTC VBCMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pAliqMonoReten")]
    public required TDec030204RTC PAliqMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSMonoReten")]
    public required TDec1302RTC VIBSMonoReten { get; init; }
}
public sealed class TMonofasiaGIBSMonoAdValoremGMonoRet {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSMonoRet")]
    public required TDec1302RTC VIBSMonoRet { get; init; }
}
public sealed class TMonofasiaGIBSMonoAdValoremGpBioDiferenca {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qBCBioComb")]
    public required TDec1104RTC QBCBioComb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSDiferenca")]
    public required TDec1302RTC VIBSDiferenca { get; init; }
}
public sealed class TMonofasiaGIBSMonoAdValorem {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gMonoPadrao,omitempty")]
    public TMonofasiaGIBSMonoAdValoremGMonoPadrao? GMonoPadrao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gMonoReten,omitempty")]
    public TMonofasiaGIBSMonoAdValoremGMonoReten? GMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gMonoRet,omitempty")]
    public TMonofasiaGIBSMonoAdValoremGMonoRet? GMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gpBioDiferenca,omitempty")]
    public TMonofasiaGIBSMonoAdValoremGpBioDiferenca? GpBioDiferenca { get; init; }
}
public sealed class TMonofasiaGCBSMonoAdRemGMonoPadrao {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qBCMono")]
    public required TDec1104RTC QBCMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe adRemCBS")]
    public required TDec030204RTC AdRemCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSMono")]
    public required TDec1302RTC VCBSMono { get; init; }
}
public sealed class TMonofasiaGCBSMonoAdRemGMonoReten {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qBCMonoReten")]
    public required TDec1104RTC QBCMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe adRemCBSReten")]
    public required TDec030204RTC AdRemCBSReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSMonoReten")]
    public required TDec1302RTC VCBSMonoReten { get; init; }
}
public sealed class TMonofasiaGCBSMonoAdRemGMonoRet {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSMonoRet")]
    public required TDec1302RTC VCBSMonoRet { get; init; }
}
public sealed class TMonofasiaGCBSMonoAdRemGpBioDiferenca {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qBCBioComb")]
    public required TDec1104RTC QBCBioComb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSDiferenca")]
    public required TDec1302RTC VCBSDiferenca { get; init; }
}
public sealed class TMonofasiaGCBSMonoAdRem {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gMonoPadrao,omitempty")]
    public TMonofasiaGCBSMonoAdRemGMonoPadrao? GMonoPadrao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gMonoReten,omitempty")]
    public TMonofasiaGCBSMonoAdRemGMonoReten? GMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gMonoRet,omitempty")]
    public TMonofasiaGCBSMonoAdRemGMonoRet? GMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gpBioDiferenca,omitempty")]
    public TMonofasiaGCBSMonoAdRemGpBioDiferenca? GpBioDiferenca { get; init; }
}
public sealed class TMonofasiaGCBSMonoAdValoremGMonoPadrao {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vBCMono")]
    public required TDec1302RTC VBCMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pAliqMonoCBS")]
    public required TDec030204RTC PAliqMonoCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSMono")]
    public required TDec1302RTC VCBSMono { get; init; }
}
public sealed class TMonofasiaGCBSMonoAdValoremGMonoReten {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vBCMonoReten")]
    public required TDec1302RTC VBCMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pAliqMonoReten")]
    public required TDec030204RTC PAliqMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSMonoReten")]
    public required TDec1302RTC VCBSMonoReten { get; init; }
}
public sealed class TMonofasiaGCBSMonoAdValoremGMonoRet {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSMonoRet")]
    public required TDec1302RTC VCBSMonoRet { get; init; }
}
public sealed class TMonofasiaGCBSMonoAdValoremGpBioDiferenca {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qBCBioComb")]
    public required TDec1104RTC QBCBioComb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSDiferenca")]
    public required TDec1302RTC VCBSDiferenca { get; init; }
}
public sealed class TMonofasiaGCBSMonoAdValorem {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gMonoPadrao,omitempty")]
    public TMonofasiaGCBSMonoAdValoremGMonoPadrao? GMonoPadrao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gMonoReten,omitempty")]
    public TMonofasiaGCBSMonoAdValoremGMonoReten? GMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gMonoRet,omitempty")]
    public TMonofasiaGCBSMonoAdValoremGMonoRet? GMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gpBioDiferenca,omitempty")]
    public TMonofasiaGCBSMonoAdValoremGpBioDiferenca? GpBioDiferenca { get; init; }
}
public sealed class TMonofasia {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSMonoAdRem,omitempty")]
    public TMonofasiaGIBSMonoAdRem? GIBSMonoAdRem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSMonoAdValorem,omitempty")]
    public TMonofasiaGIBSMonoAdValorem? GIBSMonoAdValorem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gCBSMonoAdRem,omitempty")]
    public TMonofasiaGCBSMonoAdRem? GCBSMonoAdRem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gCBSMonoAdValorem,omitempty")]
    public TMonofasiaGCBSMonoAdValorem? GCBSMonoAdValorem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vTotIBSMonoItem")]
    public required TDec1302RTC VTotIBSMonoItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vTotCBSMonoItem")]
    public required TDec1302RTC VTotCBSMonoItem { get; init; }
}
public readonly record struct TMotivo(string Value);
public readonly record struct TNF(string Value);
public sealed class TNFeInfNFeIdeNFrefRefNF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe AAMM")]
    public required string AAMM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe mod")]
    public required string Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe serie")]
    public required TSerie Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nNF")]
    public required TNF NNF { get; init; }
}
public sealed class TNFeInfNFeIdeNFrefRefNFP {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe AAMM")]
    public required string AAMM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe IE")]
    public required TIeDest IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe mod")]
    public required string Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe serie")]
    public required TSerie Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nNF")]
    public required TNF NNF { get; init; }
}
public sealed class TNFeInfNFeIdeNFrefRefECF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe mod")]
    public required string Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nECF")]
    public required string NECF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nCOO")]
    public required string NCOO { get; init; }
}
public sealed class TNFeInfNFeIdeNFref {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe refNFe,omitempty")]
    public TChNFe? RefNFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe refNFeSig,omitempty")]
    public TChNFe? RefNFeSig { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe refNF,omitempty")]
    public TNFeInfNFeIdeNFrefRefNF? RefNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe refNFP,omitempty")]
    public TNFeInfNFeIdeNFrefRefNFP? RefNFP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe refCTe,omitempty")]
    public TChNFe? RefCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe refECF,omitempty")]
    public TNFeInfNFeIdeNFrefRefECF? RefECF { get; init; }
}
public sealed class TNFeInfNFeIdeGPagAntecipado {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe refNFe,omitempty")]
    public required TChNFe[] RefNFe { get; init; }
}
public sealed class TNFeInfNFeIde {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cNF")]
    public required string CNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe natOp")]
    public required string NatOp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe mod")]
    public required TMod Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe serie")]
    public required TSerie Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nNF")]
    public required TNF NNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe dhEmi")]
    public required TDateTimeUTC DhEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe dhSaiEnt,omitempty")]
    public TDateTimeUTC? DhSaiEnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe dPrevEntrega,omitempty")]
    public TData? DPrevEntrega { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpNF")]
    public required string TpNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe idDest")]
    public required string IDDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cMunFG")]
    public required TCodMunIBGE CMunFG { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cMunFGIBS,omitempty")]
    public TCodMunIBGE? CMunFGIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpImp")]
    public required string TpImp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpEmis")]
    public required string TpEmis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cDV")]
    public required string CDV { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe finNFe")]
    public required TFinNFe FinNFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpNFDebito,omitempty")]
    public TTpNFDebito? TpNFDebito { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpNFCredito,omitempty")]
    public TTpNFCredito? TpNFCredito { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe indFinal")]
    public required string IndFinal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe indPres")]
    public required string IndPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe indIntermed,omitempty")]
    public string? IndIntermed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cIndOp,omitempty")]
    public string? CIndOp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe procEmi")]
    public required TProcEmi ProcEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe verProc")]
    public required string VerProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe dhCont,omitempty")]
    public TDateTimeUTC? DhCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xJust,omitempty")]
    public string? XJust { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe NFref,omitempty")]
    public required TNFeInfNFeIdeNFref[] NFref { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gCompraGov,omitempty")]
    public TCompraGov? GCompraGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gPagAntecipado,omitempty")]
    public TNFeInfNFeIdeGPagAntecipado? GPagAntecipado { get; init; }
}
public sealed class TNFeInfNFeEmit {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xFant,omitempty")]
    public string? XFant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe enderEmit")]
    public required TEnderEmi EnderEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe IE,omitempty")]
    public TIe? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe IEST,omitempty")]
    public TIeST? IEST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe IM,omitempty")]
    public string? IM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNAE,omitempty")]
    public string? CNAE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CRT")]
    public required string CRT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpRegimeIBSCBS,omitempty")]
    public string? TpRegimeIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe ISUFEmit,omitempty")]
    public string? ISUFEmit { get; init; }
}
public sealed class TNFeInfNFeAvulsa {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xOrgao")]
    public required string XOrgao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe matr")]
    public required string Matr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xAgente")]
    public required string XAgente { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe fone,omitempty")]
    public string? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe UF")]
    public required TUFEmi UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nDAR,omitempty")]
    public string? NDAR { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe dEmi,omitempty")]
    public TData? DEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDAR,omitempty")]
    public TDec1302? VDAR { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe repEmi")]
    public required string RepEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe dPag,omitempty")]
    public TData? DPag { get; init; }
}
public sealed class TNFeInfNFeDest {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe idEstrangeiro,omitempty")]
    public string? IDEstrangeiro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xNome,omitempty")]
    public string? XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe enderDest,omitempty")]
    public TEndereco? EnderDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe indIEDest")]
    public required string IndIEDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe IE,omitempty")]
    public TIeDestNaoIsento? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe ISUF,omitempty")]
    public string? ISUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe IM,omitempty")]
    public string? IM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe email,omitempty")]
    public string? Email { get; init; }
}
public sealed class TNFeInfNFeAutXML {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CPF,omitempty")]
    public TCPF? CPF { get; init; }
}
public sealed class TNFeInfNFeDetProdGCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cCredPresumido")]
    public required string CCredPresumido { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pCredPresumido")]
    public required TDec0302a04 PCredPresumido { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCredPresumido")]
    public required TDec1302 VCredPresumido { get; init; }
}
public sealed class TNFeInfNFeDetProdDIAdi {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nAdicao,omitempty")]
    public string? NAdicao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nSeqAdic")]
    public required string NSeqAdic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cFabricante")]
    public required string CFabricante { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDescDI,omitempty")]
    public TDec1302Opc? VDescDI { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nDraw,omitempty")]
    public string? NDraw { get; init; }
}
public sealed class TNFeInfNFeDetProdDI {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nDI")]
    public required string NDI { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe dDI")]
    public required TData DDI { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xLocDesemb")]
    public required string XLocDesemb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe UFDesemb")]
    public required TUFEmi UFDesemb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe dDesemb")]
    public required TData DDesemb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpViaTransp")]
    public required string TpViaTransp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vAFRMM,omitempty")]
    public TDec1302? VAFRMM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpIntermedio")]
    public required string TpIntermedio { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe UFTerceiro,omitempty")]
    public TUFEmi? UFTerceiro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cExportador")]
    public required string CExportador { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe adi,omitempty")]
    public required TNFeInfNFeDetProdDIAdi[] Adi { get; init; }
}
public sealed class TNFeInfNFeDetProdDetExportExportInd {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nRE")]
    public required string NRE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe chNFe")]
    public required TChNFe ChNFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qExport")]
    public required TDec1104v QExport { get; init; }
}
public sealed class TNFeInfNFeDetProdDetExport {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nDraw,omitempty")]
    public string? NDraw { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe exportInd,omitempty")]
    public TNFeInfNFeDetProdDetExportExportInd? ExportInd { get; init; }
}
public sealed class TNFeInfNFeDetProdRastro {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nLote")]
    public required string NLote { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qLote")]
    public required TDec0803v QLote { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe dFab")]
    public required TData DFab { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe dVal")]
    public required TData DVal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cAgreg,omitempty")]
    public string? CAgreg { get; init; }
}
public sealed class TNFeInfNFeDetProdInfProdNFF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cProdFisco")]
    public required string CProdFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cOperNFF")]
    public required string COperNFF { get; init; }
}
public sealed class TNFeInfNFeDetProdInfProdEmb {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xEmb")]
    public required string XEmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qVolEmb")]
    public required TDec0803v QVolEmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe uEmb")]
    public required string UEmb { get; init; }
}
public sealed class TNFeInfNFeDetProdVeicProd {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpOp")]
    public required string TpOp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe chassi")]
    public required string Chassi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cCor")]
    public required string CCor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xCor")]
    public required string XCor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pot")]
    public required string Pot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cilin")]
    public required string Cilin { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pesoL")]
    public required string PesoL { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pesoB")]
    public required string PesoB { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nSerie")]
    public required string NSerie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpComb")]
    public required string TpComb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nMotor")]
    public required string NMotor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CMT")]
    public required string CMT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe dist")]
    public required string Dist { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe anoMod")]
    public required string AnoMod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe anoFab")]
    public required string AnoFab { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpPint")]
    public required string TpPint { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpVeic")]
    public required string TpVeic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe espVeic")]
    public required string EspVeic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe VIN")]
    public required string VIN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe condVeic")]
    public required string CondVeic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cMod")]
    public required string CMod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cCorDENATRAN")]
    public required string CCorDENATRAN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe lota")]
    public required string Lota { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpRest")]
    public required string TpRest { get; init; }
}
public sealed class TNFeInfNFeDetProdMed {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cProdANVISA")]
    public required string CProdANVISA { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xMotivoIsencao,omitempty")]
    public string? XMotivoIsencao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vPMC")]
    public required TDec1302 VPMC { get; init; }
}
public sealed class TNFeInfNFeDetProdArma {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpArma")]
    public required string TpArma { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nSerie")]
    public required string NSerie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nCano")]
    public required string NCano { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe descr")]
    public required string Descr { get; init; }
}
public sealed class TNFeInfNFeDetProdCombCIDE {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qBCProd")]
    public required TDec1204v QBCProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vAliqProd")]
    public required TDec1104 VAliqProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCIDE")]
    public required TDec1302 VCIDE { get; init; }
}
public sealed class TNFeInfNFeDetProdCombEncerrante {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nBico")]
    public required string NBico { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nBomba,omitempty")]
    public string? NBomba { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nTanque")]
    public required string NTanque { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vEncIni")]
    public required TDec1203 VEncIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vEncFin")]
    public required TDec1203 VEncFin { get; init; }
}
public sealed class TNFeInfNFeDetProdCombOrigComb {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe indImport")]
    public required string IndImport { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cUFOrig")]
    public required TCodUFIBGE CUFOrig { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pOrig")]
    public required TDec03v00a04Max100Opc POrig { get; init; }
}
public sealed class TNFeInfNFeDetProdComb {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cProdANP")]
    public required string CProdANP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe descANP")]
    public required string DescANP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pGLP,omitempty")]
    public TDec0302a04Max100? PGLP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pGNn,omitempty")]
    public TDec0302a04Max100? PGNn { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pGNi,omitempty")]
    public TDec0302a04Max100? PGNi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vPart,omitempty")]
    public TDec1302? VPart { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CODIF,omitempty")]
    public string? CODIF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qTemp,omitempty")]
    public TDec1204temperatura? QTemp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe UFCons")]
    public required TUF UFCons { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CIDE,omitempty")]
    public TNFeInfNFeDetProdCombCIDE? CIDE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe encerrante,omitempty")]
    public TNFeInfNFeDetProdCombEncerrante? Encerrante { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pBio,omitempty")]
    public TDec03v00a04Max100Opc? PBio { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe origComb,omitempty")]
    public required TNFeInfNFeDetProdCombOrigComb[] OrigComb { get; init; }
}
public sealed class TNFeInfNFeDetProd {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cProd")]
    public required string CProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cEAN")]
    public required string CEAN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cBarra,omitempty")]
    public string? CBarra { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xProd")]
    public required string XProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe NCM")]
    public required string NCM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe NVE,omitempty")]
    public required string[] NVE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CEST,omitempty")]
    public string? CEST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe indEscala,omitempty")]
    public string? IndEscala { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNPJFab,omitempty")]
    public TCNPJ? CNPJFab { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cBenef,omitempty")]
    public string? CBenef { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gCred,omitempty")]
    public required TNFeInfNFeDetProdGCred[] GCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpCredPresIBSZFM,omitempty")]
    public TTpCredPresIBSZFM? TpCredPresIBSZFM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe EXTIPI,omitempty")]
    public string? EXTIPI { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CFOP")]
    public required string CFOP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe uCom")]
    public required string UCom { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qCom")]
    public required TDec1104v QCom { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vUnCom")]
    public required TDec1110v VUnCom { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vProd")]
    public required TDec1302 VProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vUnComLiq,omitempty")]
    public TDec1110v? VUnComLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vProdLiq,omitempty")]
    public TDec1302? VProdLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cEANTrib")]
    public required string CEANTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cBarraTrib,omitempty")]
    public string? CBarraTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe uTrib")]
    public required string UTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qTrib")]
    public required TDec1104v QTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vUnTrib")]
    public required TDec1110v VUnTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vFrete,omitempty")]
    public TDec1302Opc? VFrete { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vSeg,omitempty")]
    public TDec1302Opc? VSeg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDesc,omitempty")]
    public TDec1302Opc? VDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vOutro,omitempty")]
    public TDec1302Opc? VOutro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe indTot")]
    public required string IndTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe indBemMovelUsado,omitempty")]
    public string? IndBemMovelUsado { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cAtivSN,omitempty")]
    public string? CAtivSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe DI,omitempty")]
    public required TNFeInfNFeDetProdDI[] DI { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe detExport,omitempty")]
    public required TNFeInfNFeDetProdDetExport[] DetExport { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xPed,omitempty")]
    public string? XPed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nItemPed,omitempty")]
    public string? NItemPed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nFCI,omitempty")]
    public TGuid? NFCI { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe rastro,omitempty")]
    public required TNFeInfNFeDetProdRastro[] Rastro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe infProdNFF,omitempty")]
    public TNFeInfNFeDetProdInfProdNFF? InfProdNFF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe infProdEmb,omitempty")]
    public TNFeInfNFeDetProdInfProdEmb? InfProdEmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe veicProd,omitempty")]
    public TNFeInfNFeDetProdVeicProd? VeicProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe med,omitempty")]
    public TNFeInfNFeDetProdMed? Med { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe arma,omitempty")]
    public required TNFeInfNFeDetProdArma[] Arma { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe comb,omitempty")]
    public TNFeInfNFeDetProdComb? Comb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nRECOPI,omitempty")]
    public string? NRECOPI { get; init; }
}
public sealed class TNFeInfNFeDetImposto {
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class TNFeInfNFeDetImpostoDevolIPI {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIPIDevol")]
    public required TDec1302 VIPIDevol { get; init; }
}
public sealed class TNFeInfNFeDetImpostoDevol {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pDevol")]
    public required TDec0302Max100 PDevol { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe IPI")]
    public required TNFeInfNFeDetImpostoDevolIPI IPI { get; init; }
}
public sealed class TNFeInfNFeDetObsItemObsCont {
    [FiscalTributarioBrasil.XmlField("xCampo,attr")]
    public required string XCampo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xTexto")]
    public required string XTexto { get; init; }
}
public sealed class TNFeInfNFeDetObsItemObsFisco {
    [FiscalTributarioBrasil.XmlField("xCampo,attr")]
    public required string XCampo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xTexto")]
    public required string XTexto { get; init; }
}
public sealed class TNFeInfNFeDetObsItem {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe obsCont,omitempty")]
    public TNFeInfNFeDetObsItemObsCont? ObsCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe obsFisco,omitempty")]
    public TNFeInfNFeDetObsItemObsFisco? ObsFisco { get; init; }
}
public sealed class TNFeInfNFeDetDFeReferenciado {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe chaveAcesso")]
    public required TChNFe ChaveAcesso { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nItem,omitempty")]
    public string? NItem { get; init; }
}
public sealed class TNFeInfNFeDet {
    [FiscalTributarioBrasil.XmlField("nItem,attr")]
    public required string NItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe prod")]
    public required TNFeInfNFeDetProd Prod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe imposto")]
    public required TNFeInfNFeDetImposto Imposto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe impostoDevol,omitempty")]
    public TNFeInfNFeDetImpostoDevol? ImpostoDevol { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe infAdProd,omitempty")]
    public string? InfAdProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe obsItem,omitempty")]
    public TNFeInfNFeDetObsItem? ObsItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vItem,omitempty")]
    public TDec1302? VItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe DFeReferenciado,omitempty")]
    public TNFeInfNFeDetDFeReferenciado? DFeReferenciado { get; init; }
}
public sealed class TNFeInfNFeTotalICMSTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vICMSDeson")]
    public required TDec1302 VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vFCPUFDest,omitempty")]
    public TDec1302? VFCPUFDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vICMSUFDest,omitempty")]
    public TDec1302? VICMSUFDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vICMSUFRemet,omitempty")]
    public TDec1302? VICMSUFRemet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vFCP")]
    public required TDec1302 VFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vBCST")]
    public required TDec1302 VBCST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vST")]
    public required TDec1302 VST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vFCPST")]
    public required TDec1302 VFCPST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vFCPSTRet")]
    public required TDec1302 VFCPSTRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qBCMono,omitempty")]
    public TDec1302? QBCMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vICMSMono,omitempty")]
    public TDec1302? VICMSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qBCMonoReten,omitempty")]
    public TDec1302? QBCMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vICMSMonoReten,omitempty")]
    public TDec1302? VICMSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qBCMonoRet,omitempty")]
    public TDec1302? QBCMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vICMSMonoRet,omitempty")]
    public TDec1302? VICMSMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vProd")]
    public required TDec1302 VProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vFrete")]
    public required TDec1302 VFrete { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vSeg")]
    public required TDec1302 VSeg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDesc")]
    public required TDec1302 VDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vII")]
    public required TDec1302 VII { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIPI")]
    public required TDec1302 VIPI { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIPIDevol")]
    public required TDec1302 VIPIDevol { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vPIS")]
    public required TDec1302 VPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCOFINS")]
    public required TDec1302 VCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vOutro")]
    public required TDec1302 VOutro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vNF")]
    public required TDec1302 VNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vTotTrib,omitempty")]
    public TDec1302? VTotTrib { get; init; }
}
public sealed class TNFeInfNFeTotalISSQNtot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vServ,omitempty")]
    public TDec1302Opc? VServ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vBC,omitempty")]
    public TDec1302Opc? VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vISS,omitempty")]
    public TDec1302Opc? VISS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vPIS,omitempty")]
    public TDec1302Opc? VPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCOFINS,omitempty")]
    public TDec1302Opc? VCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe dCompet")]
    public required TData DCompet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDeducao,omitempty")]
    public TDec1302Opc? VDeducao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vOutro,omitempty")]
    public TDec1302Opc? VOutro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDescIncond,omitempty")]
    public TDec1302Opc? VDescIncond { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDescCond,omitempty")]
    public TDec1302Opc? VDescCond { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vISSRet,omitempty")]
    public TDec1302Opc? VISSRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cRegTrib,omitempty")]
    public string? CRegTrib { get; init; }
}
public sealed class TNFeInfNFeTotalRetTrib {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vRetPIS,omitempty")]
    public TDec1302Opc? VRetPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vRetCOFINS,omitempty")]
    public TDec1302Opc? VRetCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vRetCSLL,omitempty")]
    public TDec1302Opc? VRetCSLL { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vBCIRRF,omitempty")]
    public TDec1302Opc? VBCIRRF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIRRF,omitempty")]
    public TDec1302Opc? VIRRF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vBCRetPrev,omitempty")]
    public TDec1302Opc? VBCRetPrev { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vRetPrev,omitempty")]
    public TDec1302Opc? VRetPrev { get; init; }
}
public sealed class TNFeInfNFeTotal {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vProdLiqTot,omitempty")]
    public TDec1302? VProdLiqTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe ICMSTot")]
    public required TNFeInfNFeTotalICMSTot ICMSTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe ISSQNtot,omitempty")]
    public TNFeInfNFeTotalISSQNtot? ISSQNtot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe retTrib,omitempty")]
    public TNFeInfNFeTotalRetTrib? RetTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe ISTot,omitempty")]
    public TISTot? ISTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe IBSCBSTot,omitempty")]
    public TIBSCBSMonoTot? IBSCBSTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vNFTot,omitempty")]
    public TDec1302? VNFTot { get; init; }
}
public sealed class TNFeInfNFeTranspTransporta {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xNome,omitempty")]
    public string? XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe IE,omitempty")]
    public TIeDest? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xEnder,omitempty")]
    public string? XEnder { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xMun,omitempty")]
    public string? XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe UF,omitempty")]
    public TUF? UF { get; init; }
}
public sealed class TNFeInfNFeTranspRetTransp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vServ")]
    public required TDec1302 VServ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vBCRet")]
    public required TDec1302 VBCRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pICMSRet")]
    public required TDec0302a04 PICMSRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vICMSRet")]
    public required TDec1302 VICMSRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CFOP")]
    public required string CFOP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cMunFG")]
    public required TCodMunIBGE CMunFG { get; init; }
}
public sealed class TNFeInfNFeTranspVolLacres {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nLacre")]
    public required string NLacre { get; init; }
}
public sealed class TNFeInfNFeTranspVol {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qVol,omitempty")]
    public string? QVol { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe esp,omitempty")]
    public string? Esp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe marca,omitempty")]
    public string? Marca { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nVol,omitempty")]
    public string? NVol { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pesoL,omitempty")]
    public TDec1203? PesoL { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pesoB,omitempty")]
    public TDec1203? PesoB { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe lacres,omitempty")]
    public required TNFeInfNFeTranspVolLacres[] Lacres { get; init; }
}
public sealed class TNFeInfNFeTransp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe modFrete")]
    public required string ModFrete { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe transporta,omitempty")]
    public TNFeInfNFeTranspTransporta? Transporta { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe retTransp,omitempty")]
    public TNFeInfNFeTranspRetTransp? RetTransp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe veicTransp,omitempty")]
    public TVeiculo? VeicTransp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe reboque,omitempty")]
    public required TVeiculo[] Reboque { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vagao,omitempty")]
    public string? Vagao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe balsa,omitempty")]
    public string? Balsa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vol,omitempty")]
    public required TNFeInfNFeTranspVol[] Vol { get; init; }
}
public sealed class TNFeInfNFeCobrFat {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nFat,omitempty")]
    public string? NFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vOrig,omitempty")]
    public TDec1302? VOrig { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDesc,omitempty")]
    public TDec1302? VDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vLiq,omitempty")]
    public TDec1302? VLiq { get; init; }
}
public sealed class TNFeInfNFeCobrDup {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nDup,omitempty")]
    public string? NDup { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe dVenc,omitempty")]
    public TData? DVenc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDup")]
    public required TDec1302Opc VDup { get; init; }
}
public sealed class TNFeInfNFeCobr {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe fat,omitempty")]
    public TNFeInfNFeCobrFat? Fat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe dup,omitempty")]
    public required TNFeInfNFeCobrDup[] Dup { get; init; }
}
public sealed class TNFeInfNFePagDetPagCard {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpIntegra")]
    public required string TpIntegra { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tBand,omitempty")]
    public string? TBand { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cAut,omitempty")]
    public string? CAut { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNPJReceb,omitempty")]
    public TCNPJ? CNPJReceb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe idTermPag,omitempty")]
    public string? IDTermPag { get; init; }
}
public sealed class TNFeInfNFePagDetPag {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe indPag,omitempty")]
    public string? IndPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tPag")]
    public required string TPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xPag,omitempty")]
    public string? XPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vPag")]
    public required TDec1302 VPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe dPag,omitempty")]
    public TData? DPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNPJPag,omitempty")]
    public TCNPJ? CNPJPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe UFPag,omitempty")]
    public TUFEmi? UFPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe card,omitempty")]
    public TNFeInfNFePagDetPagCard? Card { get; init; }
}
public sealed class TNFeInfNFePag {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe detPag,omitempty")]
    public required TNFeInfNFePagDetPag[] DetPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vTroco,omitempty")]
    public TDec1302? VTroco { get; init; }
}
public sealed class TNFeInfNFeInfIntermed {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe idCadIntTran")]
    public required string IDCadIntTran { get; init; }
}
public sealed class TNFeInfNFeInfAdicObsCont {
    [FiscalTributarioBrasil.XmlField("xCampo,attr")]
    public required string XCampo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xTexto")]
    public required string XTexto { get; init; }
}
public sealed class TNFeInfNFeInfAdicObsFisco {
    [FiscalTributarioBrasil.XmlField("xCampo,attr")]
    public required string XCampo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xTexto")]
    public required string XTexto { get; init; }
}
public sealed class TNFeInfNFeInfAdicProcRef {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nProc")]
    public required string NProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe indProc")]
    public required string IndProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpAto,omitempty")]
    public string? TpAto { get; init; }
}
public sealed class TNFeInfNFeInfAdic {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe infAdFisco,omitempty")]
    public string? InfAdFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe infCpl,omitempty")]
    public string? InfCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe obsCont,omitempty")]
    public required TNFeInfNFeInfAdicObsCont[] ObsCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe obsFisco,omitempty")]
    public required TNFeInfNFeInfAdicObsFisco[] ObsFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe procRef,omitempty")]
    public required TNFeInfNFeInfAdicProcRef[] ProcRef { get; init; }
}
public sealed class TNFeInfNFeExporta {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe UFSaidaPais")]
    public required TUFEmi UFSaidaPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xLocExporta")]
    public required string XLocExporta { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xLocDespacho,omitempty")]
    public string? XLocDespacho { get; init; }
}
public sealed class TNFeInfNFeCompra {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xNEmp,omitempty")]
    public string? XNEmp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xPed,omitempty")]
    public string? XPed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xCont,omitempty")]
    public string? XCont { get; init; }
}
public sealed class TNFeInfNFeCanaForDia {
    [FiscalTributarioBrasil.XmlField("dia,attr")]
    public required string Dia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qtde")]
    public required TDec1110v Qtde { get; init; }
}
public sealed class TNFeInfNFeCanaDeduc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xDed")]
    public required string XDed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vDed")]
    public required TDec1302 VDed { get; init; }
}
public sealed class TNFeInfNFeCana {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe safra")]
    public required string Safra { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe ref")]
    public required string Ref { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe forDia,omitempty")]
    public required TNFeInfNFeCanaForDia[] ForDia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qTotMes")]
    public required TDec1110v QTotMes { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qTotAnt")]
    public required TDec1110v QTotAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qTotGer")]
    public required TDec1110v QTotGer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe deduc,omitempty")]
    public required TNFeInfNFeCanaDeduc[] Deduc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vFor")]
    public required TDec1302 VFor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vTotDed")]
    public required TDec1302 VTotDed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vLiqFor")]
    public required TDec1302 VLiqFor { get; init; }
}
public sealed class TNFeInfNFeInfSolicNFF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xSolic")]
    public required string XSolic { get; init; }
}
public sealed class TNFeInfNFeAgropecuarioDefensivo {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nReceituario")]
    public required string NReceituario { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CPFRespTec")]
    public required TCPF CPFRespTec { get; init; }
}
public sealed class TNFeInfNFeAgropecuarioGuiaTransito {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpGuia")]
    public required string TpGuia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe UFGuia")]
    public required TUFEmi UFGuia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe serieGuia,omitempty")]
    public string? SerieGuia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nGuia")]
    public required string NGuia { get; init; }
}
public sealed class TNFeInfNFeAgropecuario {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe defensivo,omitempty")]
    public required TNFeInfNFeAgropecuarioDefensivo[] Defensivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe guiaTransito,omitempty")]
    public TNFeInfNFeAgropecuarioGuiaTransito? GuiaTransito { get; init; }
}
public sealed class TNFeInfNFeInfPAAPAASignature {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe SignatureValue")]
    public required Base64Binary SignatureValue { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe RSAKeyValue")]
    public required TRSAKeyValueType RSAKeyValue { get; init; }
}
public sealed class TNFeInfNFeInfPAA {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNPJPAA")]
    public required TCNPJ CNPJPAA { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe PAASignature")]
    public required TNFeInfNFeInfPAAPAASignature PAASignature { get; init; }
}
public sealed class TNFeInfNFe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe ide")]
    public required TNFeInfNFeIde Ide { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe emit")]
    public required TNFeInfNFeEmit Emit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe avulsa,omitempty")]
    public TNFeInfNFeAvulsa? Avulsa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe dest,omitempty")]
    public TNFeInfNFeDest? Dest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe retirada,omitempty")]
    public TLocal? Retirada { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe entrega,omitempty")]
    public TLocal? Entrega { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe autXML,omitempty")]
    public required TNFeInfNFeAutXML[] AutXML { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe det,omitempty")]
    public required TNFeInfNFeDet[] Det { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe total")]
    public required TNFeInfNFeTotal Total { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe transp")]
    public required TNFeInfNFeTransp Transp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cobr,omitempty")]
    public TNFeInfNFeCobr? Cobr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pag")]
    public required TNFeInfNFePag Pag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe infIntermed,omitempty")]
    public TNFeInfNFeInfIntermed? InfIntermed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gPgtoVinc,omitempty")]
    public TPgtoVinc? GPgtoVinc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe infAdic,omitempty")]
    public TNFeInfNFeInfAdic? InfAdic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe exporta,omitempty")]
    public TNFeInfNFeExporta? Exporta { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe compra,omitempty")]
    public TNFeInfNFeCompra? Compra { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cana,omitempty")]
    public TNFeInfNFeCana? Cana { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe infRespTec,omitempty")]
    public TInfRespTec? InfRespTec { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe infSolicNFF,omitempty")]
    public TNFeInfNFeInfSolicNFF? InfSolicNFF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe agropecuario,omitempty")]
    public TNFeInfNFeAgropecuario? Agropecuario { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe infPAA,omitempty")]
    public TNFeInfNFeInfPAA? InfPAA { get; init; }
}
public sealed class TNFeInfNFeSupl {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe qrCode")]
    public required string QRCode { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe urlChave")]
    public required string URLChave { get; init; }
}
public sealed class TNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe infNFe")]
    public required TNFeInfNFe InfNFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe infNFeSupl,omitempty")]
    public TNFeInfNFeSupl? InfNFeSupl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public sealed class TNFeProc {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe NFe")]
    public required TNFe NFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe protNFe")]
    public required TProtNFe ProtNFe { get; init; }
}
public readonly record struct TOperCompraGov(string Value);
public sealed class TPagRef {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe refDFe,omitempty")]
    public required TChDFeRTC[] RefDFe { get; init; }
}
public sealed class TPgtoVincGPgto {
    [FiscalTributarioBrasil.XmlField("nPag,attr")]
    public required string NPag { get; init; }
    [FiscalTributarioBrasil.XmlField("idTransacao,attr")]
    public required string IDTransacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpMeioPgto")]
    public required string TpMeioPgto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNPJReceb")]
    public required TCNPJRTC CNPJReceb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CNPJBasePSP")]
    public required TCNPJBaseRTC CNPJBasePSP { get; init; }
}
public sealed class TPgtoVinc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gPgto,omitempty")]
    public required TPgtoVincGPgto[] GPgto { get; init; }
}
public readonly record struct TPlaca(string Value);
public readonly record struct TProcEmi(string Value);
public readonly record struct TProt(string Value);
public sealed class TProtNFeInfProt {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class TProtNFe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe infProt")]
    public required TProtNFeInfProt InfProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature,omitempty")]
    public SignatureType? Signature { get; init; }
}
public sealed class TRSAKeyValueType {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe Modulus")]
    public required Base64Binary Modulus { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe Exponent")]
    public required Base64Binary Exponent { get; init; }
}
public readonly record struct TRec(string Value);
public sealed class TRed {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pRedAliq")]
    public required TDec030204RTC PRedAliq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pAliqEfet")]
    public required TDec030204RTC PAliqEfet { get; init; }
}
public sealed class TRetConsReciNFe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nRec")]
    public required TRec NRec { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe dhRecbto")]
    public required TDateTimeUTC DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cMsg,omitempty")]
    public string? CMsg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xMsg,omitempty")]
    public string? XMsg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe protNFe,omitempty")]
    public required TProtNFe[] ProtNFe { get; init; }
}
public sealed class TRetEnviNFeInfRec {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe nRec")]
    public required TRec NRec { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tMed")]
    public required TMed TMed { get; init; }
}
public sealed class TRetEnviNFe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe dhRecbto")]
    public required TDateTimeUTC DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe infRec,omitempty")]
    public TRetEnviNFeInfRec? InfRec { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe protNFe,omitempty")]
    public TProtNFe? ProtNFe { get; init; }
}
public readonly record struct TSerie(string Value);
public readonly record struct TServ(string Value);
public readonly record struct TStat(string Value);
public readonly record struct TString(string Value);
public readonly record struct TStringRTC(string Value);
public readonly record struct TTime(string Value);
public readonly record struct TTpCredPresIBSZFM(string Value);
public readonly record struct TTpNFCredito(string Value);
public readonly record struct TTpNFDebito(string Value);
public sealed class TTransfCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TTribBPe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribCTe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribCompraGov {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pAliqIBSUF")]
    public required TDec030204RTC PAliqIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vTribIBSUF")]
    public required TDec1302RTC VTribIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pAliqIBSMun")]
    public required TDec030204RTC PAliqIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vTribIBSMun")]
    public required TDec1302RTC VTribIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pAliqCBS")]
    public required TDec030204RTC PAliqCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vTribCBS")]
    public required TDec1302RTC VTribCBS { get; init; }
}
public sealed class TTribNF3e {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFAg {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFCe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty")]
    public TCIBSNFe? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gTribSN,omitempty")]
    public TTribSN? GTribSN { get; init; }
}
public sealed class TTribNFCom {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFGas {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSCBS,omitempty")]
    public TCIBSNFe? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSCBSMono,omitempty")]
    public TMonofasia? GIBSCBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gTransfCred,omitempty")]
    public TTransfCred? GTransfCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gAjusteCompet,omitempty")]
    public TAjusteCompet? GAjusteCompet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gTribSN,omitempty")]
    public TTribSN? GTribSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gCredPresOper,omitempty")]
    public TCredPresOper? GCredPresOper { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gCredPresIBSZFM,omitempty")]
    public TCredPresIBSZFM? GCredPresIBSZFM { get; init; }
}
public sealed class TTribRegular {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe CSTReg")]
    public required TCST CSTReg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cClassTribReg")]
    public required TcClassTrib CClassTribReg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pAliqEfetRegIBSUF")]
    public required TDec030204RTC PAliqEfetRegIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vTribRegIBSUF")]
    public required TDec1302RTC VTribRegIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pAliqEfetRegIBSMun")]
    public required TDec030204RTC PAliqEfetRegIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vTribRegIBSMun")]
    public required TDec1302RTC VTribRegIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public sealed class TTribSNGIBSSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pIBSSN")]
    public required TDec030204RTC PIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSSN")]
    public required TDec1302RTC VIBSSN { get; init; }
}
public sealed class TTribSNGCBSSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pCBSSN")]
    public required TDec030204RTC PCBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSSN")]
    public required TDec1302RTC VCBSSN { get; init; }
}
public sealed class TTribSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gIBSSN,omitempty")]
    public TTribSNGIBSSN? GIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gCBSSN")]
    public required TTribSNGCBSSN GCBSSN { get; init; }
}
public readonly record struct TUF(string Value);
public readonly record struct TUFEmi(string Value);
public sealed class TVeiculo {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe placa")]
    public required string Placa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe UF,omitempty")]
    public TUF? UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe RNTC,omitempty")]
    public string? RNTC { get; init; }
}
public readonly record struct TVerAplic(string Value);
public readonly record struct TVerNFe(string Value);
public readonly record struct Tano(string Value);
public readonly record struct TcClassTrib(string Value);
public readonly record struct TcCredPres(string Value);
public readonly record struct Torig(string Value);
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
public sealed class NFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe NFe")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required TNFe Content { get; init; }
}
public sealed class Signature {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureType Content { get; init; }
}
