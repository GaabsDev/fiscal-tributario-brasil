#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_nfag__evvincpgto_v1_00;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public sealed class TALCZFMCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public sealed class TALCZFMCBSNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag tpALCZFMCBS")]
    public required string TpALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag nProcSuframa,omitempty")]
    public string? NProcSuframa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public sealed class TAjusteCompet {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag competApur")]
    public required TCompetApur CompetApur { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public readonly record struct TAmb(string Value);
public sealed class TCIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pIBSUF")]
    public required TDec030204RTC PIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TCIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pIBSMun")]
    public required TDec030204RTC PIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TCIBSGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pCBS")]
    public required TDec030204RTC PCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gALCZFMCBS,omitempty")]
    public TALCZFMCBS? GALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TCIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vBC")]
    public required TDec1302RTC VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBSUF")]
    public required TCIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBSMun")]
    public required TCIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gCBS")]
    public required TCIBSGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gTribRegular,omitempty")]
    public TTribRegular? GTribRegular { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gTribCompraGov,omitempty")]
    public TTribCompraGov? GTribCompraGov { get; init; }
}
public sealed class TCIBSNFeGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pIBSUF")]
    public required TDec030204RTC PIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TCIBSNFeGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pIBSMun")]
    public required TDec030204RTC PIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TCIBSNFeGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pCBS")]
    public required TDec030204RTC PCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gALCZFMCBS,omitempty")]
    public TALCZFMCBSNFe? GALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TCIBSNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vBC")]
    public required TDec1302RTC VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBSUF")]
    public required TCIBSNFeGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBSMun")]
    public required TCIBSNFeGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gCBS")]
    public required TCIBSNFeGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gTribRegular,omitempty")]
    public TTribRegular? GTribRegular { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gTribCompraGov,omitempty")]
    public TTribCompraGov? GTribCompraGov { get; init; }
}
public readonly record struct TCOrgaoIBGE(string Value);
public readonly record struct TCST(string Value);
public readonly record struct TChDFe(string Value);
public readonly record struct TChDFeRTC(string Value);
public readonly record struct TCNPJ(string Value);
public readonly record struct TCNPJBaseRTC(string Value);
public readonly record struct TCNPJOpc(string Value);
public readonly record struct TCNPJRTC(string Value);
public readonly record struct TCodMunIBGE(string Value);
public readonly record struct TCodUFIBGE(string Value);
public readonly record struct TCodUFIBGEEX(string Value);
public readonly record struct TCompetApur(string Value);
public sealed class TCompraGov {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag tpEnteGov")]
    public required TEnteGov TpEnteGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pRedutor")]
    public required TDec030204RTC PRedutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag tpOperGov")]
    public required TOperCompraGov TpOperGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag refDFeAnt,omitempty")]
    public required TChDFeRTC[] RefDFeAnt { get; init; }
}
public sealed class TCompraGovReduzido {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag tpEnteGov")]
    public required TEnteGov TpEnteGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pRedutor")]
    public required TDec030204RTC PRedutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag tpOperGov")]
    public required TOperCompraGov TpOperGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag refDFeAnt,omitempty")]
    public required TChDFeRTC[] RefDFeAnt { get; init; }
}
public readonly record struct TCPF(string Value);
public readonly record struct TCPFVar(string Value);
public sealed class TCredPres {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pCredPres")]
    public required TDec030204RTC PCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCredPres,omitempty")]
    public TDec1302RTC? VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCredPresCondSus,omitempty")]
    public TDec1302RTC? VCredPresCondSus { get; init; }
}
public sealed class TCredPresIBSZFM {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag competApur")]
    public required TCompetApur CompetApur { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag tpCredPresIBSZFM")]
    public required TTpCredPresIBSZFM TpCredPresIBSZFM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCredPresIBSZFM")]
    public required TDec1302RTC VCredPresIBSZFM { get; init; }
}
public sealed class TCredPresOper {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vBCCredPres")]
    public required TDec1302RTC VBCCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag cCredPres")]
    public required TcCredPres CCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBSCredPres,omitempty")]
    public TCredPres? GIBSCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gCBSCredPres,omitempty")]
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
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pDevTrib,omitempty")]
    public TDec030204RTC? PDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
}
public sealed class TDif {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pDif")]
    public required TDec030204RTC PDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vDif")]
    public required TDec1302RTC VDif { get; init; }
}
public readonly record struct TEnteGov(string Value);
public sealed class TEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public sealed class TEventoInfEventoDetEvento {
    [FiscalTributarioBrasil.XmlField("versaoEvento,attr")]
    public required string VersaoEvento { get; init; }
    [FiscalTributarioBrasil.XmlField(",any")]
    public required RawElement[] Any { get; init; }
}
public sealed class TEventoInfEventoInfPAA {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag CNPJPAA")]
    public required TCNPJ CNPJPAA { get; init; }
}
public sealed class TEventoInfEvento {
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag cOrgao")]
    public required TCOrgaoIBGE COrgao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag chNFAg")]
    public required TChDFe ChNFAg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag dhEvento")]
    public required TDateTimeUTC DhEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag tpEvento")]
    public required string TpEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag nSeqEvento")]
    public required string NSeqEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag detEvento")]
    public required TEventoInfEventoDetEvento DetEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag infPAA,omitempty")]
    public TEventoInfEventoInfPAA? InfPAA { get; init; }
}
public sealed class TEvento {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerEvento Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag infEvento")]
    public required TEventoInfEvento InfEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public sealed class TIBSCBSMonoTotGIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TIBSCBSMonoTotGIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TIBSCBSMonoTotGIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBSUF")]
    public required TIBSCBSMonoTotGIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBSMun")]
    public required TIBSCBSMonoTotGIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCredPres")]
    public required TDec1302RTC VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCredPresCondSus")]
    public required TDec1302RTC VCredPresCondSus { get; init; }
}
public sealed class TIBSCBSMonoTotGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBS")]
    public required TDec1302RTC VCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCredPres")]
    public required TDec1302RTC VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCredPresCondSus")]
    public required TDec1302RTC VCredPresCondSus { get; init; }
}
public sealed class TIBSCBSMonoTotGMono {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSMono")]
    public required TDec1302RTC VIBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBSMono")]
    public required TDec1302RTC VCBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSMonoReten")]
    public required TDec1302RTC VIBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBSMonoReten")]
    public required TDec1302RTC VCBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSMonoRet")]
    public required TDec1302RTC VIBSMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBSMonoRet")]
    public required TDec1302RTC VCBSMonoRet { get; init; }
}
public sealed class TIBSCBSMonoTotGEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public sealed class TIBSCBSMonoTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vBCIBSCBS")]
    public required TDec1302RTC VBCIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBS,omitempty")]
    public TIBSCBSMonoTotGIBS? GIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gCBS,omitempty")]
    public TIBSCBSMonoTotGCBS? GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gMono,omitempty")]
    public TIBSCBSMonoTotGMono? GMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty")]
    public TIBSCBSMonoTotGEstornoCred? GEstornoCred { get; init; }
}
public sealed class TIBSCBSTotGIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TIBSCBSTotGIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TIBSCBSTotGIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBSUF")]
    public required TIBSCBSTotGIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBSMun")]
    public required TIBSCBSTotGIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBS")]
    public required TDec1302RTC VIBS { get; init; }
}
public sealed class TIBSCBSTotGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TIBSCBSTotGEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public sealed class TIBSCBSTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vBCIBSCBS")]
    public required TDec1302RTC VBCIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBS")]
    public required TIBSCBSTotGIBS GIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gCBS")]
    public required TIBSCBSTotGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty")]
    public TIBSCBSTotGEstornoCred? GEstornoCred { get; init; }
}
public readonly record struct TIPv4(string Value);
public sealed class TIS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag CSTIS")]
    public required TCST CSTIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag cClassTribIS")]
    public required TcClassTrib CClassTribIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vBCIS,omitempty")]
    public TDec1302RTC? VBCIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pIS,omitempty")]
    public TDec030204RTC? PIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag adRemIS,omitempty")]
    public TDec030204RTC? AdRemIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag uTrib,omitempty")]
    public string? UTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag qTrib,omitempty")]
    public TDec1104OpRTC? QTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIS,omitempty")]
    public TDec1302RTC? VIS { get; init; }
}
public sealed class TISTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIS")]
    public required TDec1302RTC VIS { get; init; }
}
public readonly record struct TIe(string Value);
public readonly record struct TIeDest(string Value);
public readonly record struct TIndDoacao(string Value);
public readonly record struct TJust(string Value);
public readonly record struct TLatitude(string Value);
public readonly record struct TLongitude(string Value);
public readonly record struct TMed(string Value);
public readonly record struct TModNFAg(string Value);
public sealed class TMonofasiaGMonoPadrao {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag qBCMono")]
    public required TDec1104RTC QBCMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag adRemIBS")]
    public required TDec030204RTC AdRemIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag adRemCBS")]
    public required TDec030204RTC AdRemCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSMono")]
    public required TDec1302RTC VIBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBSMono")]
    public required TDec1302RTC VCBSMono { get; init; }
}
public sealed class TMonofasiaGMonoReten {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag qBCMonoReten")]
    public required TDec1104RTC QBCMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag adRemIBSReten")]
    public required TDec030204RTC AdRemIBSReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSMonoReten")]
    public required TDec1302RTC VIBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag adRemCBSReten")]
    public required TDec030204RTC AdRemCBSReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBSMonoReten")]
    public required TDec1302RTC VCBSMonoReten { get; init; }
}
public sealed class TMonofasiaGMonoRet {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag qBCMonoRet")]
    public required TDec1104RTC QBCMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag adRemIBSRet")]
    public required TDec030204RTC AdRemIBSRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSMonoRet")]
    public required TDec1302RTC VIBSMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag adRemCBSRet")]
    public required TDec030204RTC AdRemCBSRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBSMonoRet")]
    public required TDec1302RTC VCBSMonoRet { get; init; }
}
public sealed class TMonofasiaGMonoDif {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pDifIBS")]
    public required TDec030204RTC PDifIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSMonoDif")]
    public required TDec1302RTC VIBSMonoDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pDifCBS")]
    public required TDec030204RTC PDifCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBSMonoDif")]
    public required TDec1302RTC VCBSMonoDif { get; init; }
}
public sealed class TMonofasia {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gMonoPadrao,omitempty")]
    public TMonofasiaGMonoPadrao? GMonoPadrao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gMonoReten,omitempty")]
    public TMonofasiaGMonoReten? GMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gMonoRet,omitempty")]
    public TMonofasiaGMonoRet? GMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gMonoDif,omitempty")]
    public TMonofasiaGMonoDif? GMonoDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vTotIBSMonoItem")]
    public required TDec1302RTC VTotIBSMonoItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vTotCBSMonoItem")]
    public required TDec1302RTC VTotCBSMonoItem { get; init; }
}
public readonly record struct TMotivo(string Value);
public readonly record struct TNF(string Value);
public readonly record struct TNSU(string Value);
public readonly record struct TOperCompraGov(string Value);
public sealed class TPagRef {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag refDFe,omitempty")]
    public required TChDFeRTC[] RefDFe { get; init; }
}
public sealed class TPagamentoRTC {
    [FiscalTributarioBrasil.XmlField("nPag,attr")]
    public required string NPag { get; init; }
    [FiscalTributarioBrasil.XmlField("idTransacao,attr")]
    public required string IDTransacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag tpMeioPgto")]
    public required string TpMeioPgto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag CNPJReceb")]
    public required TCNPJRTC CNPJReceb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag CNPJBasePSP")]
    public required TCNPJBaseRTC CNPJBasePSP { get; init; }
}
public sealed class TProcEvento {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerEvento Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("ipTransmissor,attr,omitempty")]
    public TIPv4? IpTransmissor { get; init; }
    [FiscalTributarioBrasil.XmlField("nPortaCon,attr,omitempty")]
    public string? NPortaCon { get; init; }
    [FiscalTributarioBrasil.XmlField("dhConexao,attr,omitempty")]
    public TDateTimeUTC? DhConexao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag eventoNFAg")]
    public required TEvento EventoNFAg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag retEventoNFAg")]
    public required TRetEvento RetEventoNFAg { get; init; }
}
public readonly record struct TProt(string Value);
public readonly record struct TRBSN(string Value);
public readonly record struct TRec(string Value);
public sealed class TRed {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pRedAliq")]
    public required TDec030204RTC PRedAliq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pAliqEfet")]
    public required TDec030204RTC PAliqEfet { get; init; }
}
public sealed class TRetEventoInfEvento {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public string? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag cOrgao")]
    public required TCOrgaoIBGE COrgao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag chNFAg,omitempty")]
    public TChDFe? ChNFAg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag tpEvento,omitempty")]
    public string? TpEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag xEvento,omitempty")]
    public string? XEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag nSeqEvento,omitempty")]
    public string? NSeqEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag dhRegEvento,omitempty")]
    public TDateTimeUTC? DhRegEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag nProt,omitempty")]
    public TProt? NProt { get; init; }
}
public sealed class TRetEvento {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required string Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag infEvento")]
    public required TRetEventoInfEvento InfEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature,omitempty")]
    public SignatureType? Signature { get; init; }
}
public readonly record struct TSegCodBarra(string Value);
public readonly record struct TSerie(string Value);
public readonly record struct TServ(string Value);
public readonly record struct TStat(string Value);
public readonly record struct TString(string Value);
public readonly record struct TStringRTC(string Value);
public sealed class TTotalSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vRBSNTot")]
    public required TDec1302RTC VRBSNTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSSNTot,omitempty")]
    public TDec1302RTC? VIBSSNTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSSNtotPendSusp,omitempty")]
    public TDec1302RTC? VIBSSNtotPendSusp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBSSNTot,omitempty")]
    public TDec1302RTC? VCBSSNTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBSSNtotPendSusp,omitempty")]
    public TDec1302RTC? VCBSSNtotPendSusp { get; init; }
}
public readonly record struct TTpCredPresIBSZFM(string Value);
public sealed class TTransfCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TTribBPe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribCTe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribCompraGov {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pAliqIBSUF")]
    public required TDec030204RTC PAliqIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vTribIBSUF")]
    public required TDec1302RTC VTribIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pAliqIBSMun")]
    public required TDec030204RTC PAliqIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vTribIBSMun")]
    public required TDec1302RTC VTribIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pAliqCBS")]
    public required TDec030204RTC PAliqCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vTribCBS")]
    public required TDec1302RTC VTribCBS { get; init; }
}
public sealed class TTribItemSN {
    [FiscalTributarioBrasil.XmlField("nItem,attr")]
    public required string NItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vRBSNItem")]
    public required TDec1302RTC VRBSNItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag tpRBSN")]
    public required TRBSN TpRBSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pIBSSN,omitempty")]
    public TDec030204RTC? PIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSSN,omitempty")]
    public TDec1302RTC? VIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pCBSSN,omitempty")]
    public TDec030204RTC? PCBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBSSN,omitempty")]
    public TDec1302RTC? VCBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vIBSPendSusp,omitempty")]
    public TDec1302RTC? VIBSPendSusp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vCBSPendSusp,omitempty")]
    public TDec1302RTC? VCBSPendSusp { get; init; }
}
public sealed class TTribNF3e {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFAg {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFCe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty")]
    public TCIBSNFe? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBSCBSMono,omitempty")]
    public TMonofasia? GIBSCBSMono { get; init; }
}
public sealed class TTribNFCom {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFGas {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBSCBS,omitempty")]
    public TCIBSNFe? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gIBSCBSMono,omitempty")]
    public TMonofasia? GIBSCBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gTransfCred,omitempty")]
    public TTransfCred? GTransfCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gAjusteCompet,omitempty")]
    public TAjusteCompet? GAjusteCompet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gCredPresOper,omitempty")]
    public TCredPresOper? GCredPresOper { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag gCredPresIBSZFM,omitempty")]
    public TCredPresIBSZFM? GCredPresIBSZFM { get; init; }
}
public sealed class TTribRegular {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag CSTReg")]
    public required TCST CSTReg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag cClassTribReg")]
    public required TcClassTrib CClassTribReg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pAliqEfetRegIBSUF")]
    public required TDec030204RTC PAliqEfetRegIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vTribRegIBSUF")]
    public required TDec1302RTC VTribRegIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pAliqEfetRegIBSMun")]
    public required TDec030204RTC PAliqEfetRegIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vTribRegIBSMun")]
    public required TDec1302RTC VTribRegIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public readonly record struct TUF(string Value);
public readonly record struct TUFSemEX(string Value);
public readonly record struct TVerAplic(string Value);
public readonly record struct TVerEvento(string Value);
public readonly record struct Tano(string Value);
public readonly record struct TcClassTrib(string Value);
public readonly record struct TcCredPres(string Value);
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
public sealed class EvVincPgtoContent {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag descEvento")]
    public required string DescEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag nProt")]
    public required TProt NProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag pgto")]
    public required TPagamentoRTC Pgto { get; init; }
}
public sealed class EvVincPgto {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag evVincPgto")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required EvVincPgtoContent Content { get; init; }
}
public sealed class Signature {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureType Content { get; init; }
}
