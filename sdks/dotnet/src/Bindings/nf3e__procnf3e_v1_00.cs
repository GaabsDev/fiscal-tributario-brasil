#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_nf3e__procnf3e_v1_00;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public sealed class TALCZFMCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public sealed class TALCZFMCBSNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpALCZFMCBS")]
    public required string TpALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e nProcSuframa,omitempty")]
    public string? NProcSuframa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public sealed class TANEELGHistFatGGrandFat {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CompetFat")]
    public required TCompet CompetFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vFat")]
    public required TDec13021304 VFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e uMed")]
    public required TUMed UMed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e qtdDias")]
    public required string QtdDias { get; init; }
}
public sealed class TANEELGHistFat {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xGrandFat")]
    public required string XGrandFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gGrandFat,omitempty")]
    public required TANEELGHistFatGGrandFat[] GGrandFat { get; init; }
}
public sealed class TANEEL {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gHistFat,omitempty")]
    public required TANEELGHistFat[] GHistFat { get; init; }
}
public readonly record struct TAcessante(string Value);
public sealed class TAjusteCompet {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e competApur")]
    public required TCompetApur CompetApur { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public readonly record struct TAjusteNF3eAnt(string Value);
public readonly record struct TAjusteNF3eAntV2(string Value);
public readonly record struct TAmb(string Value);
public readonly record struct TAtoANEEL(string Value);
public readonly record struct TBand(string Value);
public sealed class TCIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pIBSUF")]
    public required TDec030204RTC PIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TCIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pIBSMun")]
    public required TDec030204RTC PIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TCIBSGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pCBS")]
    public required TDec030204RTC PCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gALCZFMCBS,omitempty")]
    public TALCZFMCBS? GALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TCIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBC")]
    public required TDec1302RTC VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSUF")]
    public required TCIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSMun")]
    public required TCIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gCBS")]
    public required TCIBSGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gTribRegular,omitempty")]
    public TTribRegular? GTribRegular { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gTribCompraGov,omitempty")]
    public TTribCompraGov? GTribCompraGov { get; init; }
}
public sealed class TCIBSNFeGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pIBSUF")]
    public required TDec030204RTC PIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TCIBSNFeGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pIBSMun")]
    public required TDec030204RTC PIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TCIBSNFeGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pCBS")]
    public required TDec030204RTC PCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gALCZFMCBS,omitempty")]
    public TALCZFMCBSNFe? GALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TCIBSNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBC")]
    public required TDec1302RTC VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSUF")]
    public required TCIBSNFeGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSMun")]
    public required TCIBSNFeGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gCBS")]
    public required TCIBSNFeGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gTribRegular,omitempty")]
    public TTribRegular? GTribRegular { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gTribCompraGov,omitempty")]
    public TTribCompraGov? GTribCompraGov { get; init; }
}
public readonly record struct TCOrgaoIBGE(string Value);
public readonly record struct TCST(string Value);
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
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpEnteGov")]
    public required TEnteGov TpEnteGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pRedutor")]
    public required TDec030204RTC PRedutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpOperGov")]
    public required TOperCompraGov TpOperGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e refDFeAnt,omitempty")]
    public required TChDFeRTC[] RefDFeAnt { get; init; }
}
public sealed class TCompraGovReduzido {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpEnteGov")]
    public required TEnteGov TpEnteGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pRedutor")]
    public required TDec030204RTC PRedutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpOperGov")]
    public required TOperCompraGov TpOperGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e refDFeAnt,omitempty")]
    public required TChDFeRTC[] RefDFeAnt { get; init; }
}
public readonly record struct TCPF(string Value);
public readonly record struct TCPFVar(string Value);
public sealed class TCredPres {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pCredPres")]
    public required TDec030204RTC PCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCredPres,omitempty")]
    public TDec1302RTC? VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCredPresCondSus,omitempty")]
    public TDec1302RTC? VCredPresCondSus { get; init; }
}
public sealed class TCredPresIBSZFM {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e competApur")]
    public required TCompetApur CompetApur { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpCredPresIBSZFM")]
    public required TTpCredPresIBSZFM TpCredPresIBSZFM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCredPresIBSZFM")]
    public required TDec1302RTC VCredPresIBSZFM { get; init; }
}
public sealed class TCredPresOper {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBCCredPres")]
    public required TDec1302RTC VBCCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cCredPres")]
    public required TcCredPres CCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSCredPres,omitempty")]
    public TCredPres? GIBSCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gCBSCredPres,omitempty")]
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
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pDevTrib,omitempty")]
    public TDec030204RTC? PDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
}
public sealed class TDif {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pDif")]
    public required TDec030204RTC PDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vDif")]
    public required TDec1302RTC VDif { get; init; }
}
public readonly record struct TDoc(string Value);
public readonly record struct TEmail(string Value);
public sealed class TEmpresaSoft {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xContato")]
    public required string XContato { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e email")]
    public required TEmail Email { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e fone")]
    public required string Fone { get; init; }
}
public sealed class TEndeEmi {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CEP")]
    public required string CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e UF")]
    public required TUFSemEX UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e fone,omitempty")]
    public string? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e email,omitempty")]
    public TEmail? Email { get; init; }
}
public sealed class TEndereco {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CEP,omitempty")]
    public string? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e UF")]
    public required TUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cPais,omitempty")]
    public string? CPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xPais,omitempty")]
    public string? XPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e fone,omitempty")]
    public string? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e email,omitempty")]
    public TEmail? Email { get; init; }
}
public readonly record struct TEnteGov(string Value);
public sealed class TEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public readonly record struct TFase(string Value);
public readonly record struct TFinNF3e(string Value);
public readonly record struct TFonteEnergia(string Value);
public readonly record struct TGrContrat(string Value);
public readonly record struct TGrMed(string Value);
public readonly record struct TGrpTensao(string Value);
public sealed class TIBSCBSMonoTotGIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TIBSCBSMonoTotGIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TIBSCBSMonoTotGIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSUF")]
    public required TIBSCBSMonoTotGIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSMun")]
    public required TIBSCBSMonoTotGIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCredPres")]
    public required TDec1302RTC VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCredPresCondSus")]
    public required TDec1302RTC VCredPresCondSus { get; init; }
}
public sealed class TIBSCBSMonoTotGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBS")]
    public required TDec1302RTC VCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCredPres")]
    public required TDec1302RTC VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCredPresCondSus")]
    public required TDec1302RTC VCredPresCondSus { get; init; }
}
public sealed class TIBSCBSMonoTotGMono {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSMono")]
    public required TDec1302RTC VIBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBSMono")]
    public required TDec1302RTC VCBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSMonoReten")]
    public required TDec1302RTC VIBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBSMonoReten")]
    public required TDec1302RTC VCBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSMonoRet")]
    public required TDec1302RTC VIBSMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBSMonoRet")]
    public required TDec1302RTC VCBSMonoRet { get; init; }
}
public sealed class TIBSCBSMonoTotGEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public sealed class TIBSCBSMonoTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBCIBSCBS")]
    public required TDec1302RTC VBCIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBS,omitempty")]
    public TIBSCBSMonoTotGIBS? GIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gCBS,omitempty")]
    public TIBSCBSMonoTotGCBS? GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gMono,omitempty")]
    public TIBSCBSMonoTotGMono? GMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty")]
    public TIBSCBSMonoTotGEstornoCred? GEstornoCred { get; init; }
}
public sealed class TIBSCBSTotGIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TIBSCBSTotGIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TIBSCBSTotGIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSUF")]
    public required TIBSCBSTotGIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSMun")]
    public required TIBSCBSTotGIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBS")]
    public required TDec1302RTC VIBS { get; init; }
}
public sealed class TIBSCBSTotGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TIBSCBSTotGEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public sealed class TIBSCBSTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBCIBSCBS")]
    public required TDec1302RTC VBCIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBS")]
    public required TIBSCBSTotGIBS GIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gCBS")]
    public required TIBSCBSTotGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty")]
    public TIBSCBSTotGEstornoCred? GEstornoCred { get; init; }
}
public readonly record struct TIPv4(string Value);
public sealed class TIS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CSTIS")]
    public required TCST CSTIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cClassTribIS")]
    public required TcClassTrib CClassTribIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBCIS,omitempty")]
    public TDec1302RTC? VBCIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pIS,omitempty")]
    public TDec030204RTC? PIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e adRemIS,omitempty")]
    public TDec030204RTC? AdRemIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e uTrib,omitempty")]
    public string? UTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e qTrib,omitempty")]
    public TDec1104OpRTC? QTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIS,omitempty")]
    public TDec1302RTC? VIS { get; init; }
}
public sealed class TISTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIS")]
    public required TDec1302RTC VIS { get; init; }
}
public readonly record struct TIDLote(string Value);
public readonly record struct TIe(string Value);
public readonly record struct TIeDest(string Value);
public sealed class TImpICMS00 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pICMS")]
    public required TDec0302 PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pFCP,omitempty")]
    public TDec0302a04Opc? PFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vFCP,omitempty")]
    public TDec1302? VFCP { get; init; }
}
public sealed class TImpICMS10 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBCST")]
    public required TDec1302 VBCST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pICMSST")]
    public required TDec0302 PICMSST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vICMSST")]
    public required TDec1302 VICMSST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pFCPST,omitempty")]
    public TDec0302a04Opc? PFCPST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vFCPST,omitempty")]
    public TDec1302? VFCPST { get; init; }
}
public sealed class TImpICMS20 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pRedBC")]
    public required TDec0302Opc PRedBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pICMS")]
    public required TDec0302 PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cBenef,omitempty")]
    public string? CBenef { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pFCP,omitempty")]
    public TDec0302a04Opc? PFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vFCP,omitempty")]
    public TDec1302? VFCP { get; init; }
}
public sealed class TImpICMS40 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpICMS51 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpICMS60 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBCSTRet,omitempty")]
    public TDec1302? VBCSTRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pICMSSTRet,omitempty")]
    public TDec0302a04Opc? PICMSSTRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vICMSSubstituto,omitempty")]
    public TDec1302? VICMSSubstituto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vICMSSTRet,omitempty")]
    public TDec1302? VICMSSTRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBCFCPSTRet,omitempty")]
    public TDec1302? VBCFCPSTRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pFCPSTRet,omitempty")]
    public TDec0302a04Opc? PFCPSTRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vFCPSTRet,omitempty")]
    public TDec1302? VFCPSTRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pRedBCEfet,omitempty")]
    public TDec0302a04Opc? PRedBCEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBCEfet,omitempty")]
    public TDec1302? VBCEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pICMSEfet,omitempty")]
    public TDec0302a04Opc? PICMSEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vICMSEfet,omitempty")]
    public TDec1302? VICMSEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpICMS90 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBC,omitempty")]
    public TDec1302? VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pICMS,omitempty")]
    public TDec0302? PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vICMS,omitempty")]
    public TDec1302? VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cBenef,omitempty")]
    public string? CBenef { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pFCP,omitempty")]
    public TDec0302a04Opc? PFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vFCP,omitempty")]
    public TDec1302? VFCP { get; init; }
}
public sealed class TImpGICMSPrevistoPagtoAntecip {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vICMSPrevisto")]
    public required TDec1302 VICMSPrevisto { get; init; }
}
public sealed class TImpPIS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pPIS")]
    public required TDec0302a04 PPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vPIS")]
    public required TDec1302 VPIS { get; init; }
}
public sealed class TImpPISEfet {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBCPISEfet")]
    public required TDec1302 VBCPISEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pPISEfet")]
    public required TDec0302a04 PPISEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vPISEfet")]
    public required TDec1302 VPISEfet { get; init; }
}
public sealed class TImpCOFINS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pCOFINS")]
    public required TDec0302a04 PCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCOFINS")]
    public required TDec1302 VCOFINS { get; init; }
}
public sealed class TImpCOFINSEfet {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBCCOFINSEfet")]
    public required TDec1302 VBCCOFINSEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pCOFINSEfet")]
    public required TDec0302a04 PCOFINSEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCOFINSEfet")]
    public required TDec1302 VCOFINSEfet { get; init; }
}
public sealed class TImpRetTrib {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vRetPIS")]
    public required TDec13021308 VRetPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vRetCofins")]
    public required TDec13021308 VRetCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vRetCSLL")]
    public required TDec13021308 VRetCSLL { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBCIRRF")]
    public required TDec13021308 VBCIRRF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIRRF")]
    public required TDec13021308 VIRRF { get; init; }
}
public sealed class TImp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e ICMS00,omitempty")]
    public TImpICMS00? ICMS00 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e ICMS10,omitempty")]
    public TImpICMS10? ICMS10 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e ICMS20,omitempty")]
    public TImpICMS20? ICMS20 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e ICMS40,omitempty")]
    public TImpICMS40? ICMS40 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e ICMS51,omitempty")]
    public TImpICMS51? ICMS51 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e ICMS60,omitempty")]
    public TImpICMS60? ICMS60 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e ICMS90,omitempty")]
    public TImpICMS90? ICMS90 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gICMSPrevistoPagtoAntecip,omitempty")]
    public TImpGICMSPrevistoPagtoAntecip? GICMSPrevistoPagtoAntecip { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e indSemCST,omitempty")]
    public string? IndSemCST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e PIS,omitempty")]
    public TImpPIS? PIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e PISEfet,omitempty")]
    public TImpPISEfet? PISEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e COFINS,omitempty")]
    public TImpCOFINS? COFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e COFINSEfet,omitempty")]
    public TImpCOFINSEfet? COFINSEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e retTrib,omitempty")]
    public TImpRetTrib? RetTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e IBSCBS,omitempty")]
    public TTribNF3e? IBSCBS { get; init; }
}
public readonly record struct TIndDoacao(string Value);
public readonly record struct TIndIEDest(string Value);
public readonly record struct TJust(string Value);
public readonly record struct TLatitude(string Value);
public readonly record struct TLongitude(string Value);
public readonly record struct TMed(string Value);
public sealed class TMedida {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpGrMed")]
    public required TGrMed TpGrMed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cPosTarif")]
    public required TPosTarifCompleto CPosTarif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e uMed")]
    public required TUMed UMed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vMedAnt")]
    public required TDec13021304 VMedAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vMedAtu")]
    public required TDec13021304 VMedAtu { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vConst")]
    public required TDec13021306 VConst { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vMed")]
    public required TDec13021304 VMed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pPerdaTran,omitempty")]
    public TDec0302? PPerdaTran { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vMedPerdaTran,omitempty")]
    public TDec13021304? VMedPerdaTran { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vMedPerdaTec,omitempty")]
    public TDec13021304? VMedPerdaTec { get; init; }
}
public readonly record struct TModNF3e(string Value);
public readonly record struct TModTar(string Value);
public sealed class TMonofasiaGMonoPadrao {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e qBCMono")]
    public required TDec1104RTC QBCMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e adRemIBS")]
    public required TDec030204RTC AdRemIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e adRemCBS")]
    public required TDec030204RTC AdRemCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSMono")]
    public required TDec1302RTC VIBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBSMono")]
    public required TDec1302RTC VCBSMono { get; init; }
}
public sealed class TMonofasiaGMonoReten {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e qBCMonoReten")]
    public required TDec1104RTC QBCMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e adRemIBSReten")]
    public required TDec030204RTC AdRemIBSReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSMonoReten")]
    public required TDec1302RTC VIBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e adRemCBSReten")]
    public required TDec030204RTC AdRemCBSReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBSMonoReten")]
    public required TDec1302RTC VCBSMonoReten { get; init; }
}
public sealed class TMonofasiaGMonoRet {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e qBCMonoRet")]
    public required TDec1104RTC QBCMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e adRemIBSRet")]
    public required TDec030204RTC AdRemIBSRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSMonoRet")]
    public required TDec1302RTC VIBSMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e adRemCBSRet")]
    public required TDec030204RTC AdRemCBSRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBSMonoRet")]
    public required TDec1302RTC VCBSMonoRet { get; init; }
}
public sealed class TMonofasiaGMonoDif {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pDifIBS")]
    public required TDec030204RTC PDifIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSMonoDif")]
    public required TDec1302RTC VIBSMonoDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pDifCBS")]
    public required TDec030204RTC PDifCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBSMonoDif")]
    public required TDec1302RTC VCBSMonoDif { get; init; }
}
public sealed class TMonofasia {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gMonoPadrao,omitempty")]
    public TMonofasiaGMonoPadrao? GMonoPadrao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gMonoReten,omitempty")]
    public TMonofasiaGMonoReten? GMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gMonoRet,omitempty")]
    public TMonofasiaGMonoRet? GMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gMonoDif,omitempty")]
    public TMonofasiaGMonoDif? GMonoDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vTotIBSMonoItem")]
    public required TDec1302RTC VTotIBSMonoItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vTotCBSMonoItem")]
    public required TDec1302RTC VTotCBSMonoItem { get; init; }
}
public readonly record struct TMotAjuste(string Value);
public readonly record struct TMotNaoLeitura(string Value);
public readonly record struct TMotSub(string Value);
public readonly record struct TMotivo(string Value);
public readonly record struct TNF(string Value);
public sealed class TNF3eInfNF3eIde {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e mod")]
    public required TModNF3e Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e serie")]
    public required TSerie Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e nNF")]
    public required TNF NNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cNF")]
    public required string CNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cDV")]
    public required string CDV { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e dhEmi")]
    public required TDateTimeUTC DhEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpEmis")]
    public required TtpEmis TpEmis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e nSiteAutoriz")]
    public required string NSiteAutoriz { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cMunFG")]
    public required TCodMunIBGE CMunFG { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e finNF3e")]
    public required TFinNF3e FinNF3e { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e verProc")]
    public required string VerProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e dhCont,omitempty")]
    public TDateTimeUTC? DhCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xJust,omitempty")]
    public string? XJust { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gCompraGov,omitempty")]
    public TCompraGovReduzido? GCompraGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpPagAnt,omitempty")]
    public TPagAnt? TpPagAnt { get; init; }
}
public sealed class TNF3eInfNF3eEmit {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e IE")]
    public required TIe IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xFant,omitempty")]
    public string? XFant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e enderEmit")]
    public required TEndeEmi EnderEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e ISUFEmit,omitempty")]
    public string? ISUFEmit { get; init; }
}
public sealed class TNF3eInfNF3eDest {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e idOutros,omitempty")]
    public string? IDOutros { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e indIEDest")]
    public required TIndIEDest IndIEDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e IE,omitempty")]
    public TIeDest? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e IM,omitempty")]
    public string? IM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cNIS,omitempty")]
    public string? CNIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e NB,omitempty")]
    public string? NB { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xNomeAdicional,omitempty")]
    public string? XNomeAdicional { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e enderDest")]
    public required TEndeEmi EnderDest { get; init; }
}
public sealed class TNF3eInfNF3eAcessante {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e idAcesso")]
    public required string IDAcesso { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e idCodCliente,omitempty")]
    public string? IDCodCliente { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpAcesso")]
    public required TAcessante TpAcesso { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xNomeUC,omitempty")]
    public string? XNomeUC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpClasse,omitempty")]
    public TClasse? TpClasse { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpSubClasse,omitempty")]
    public TSubClasse? TpSubClasse { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpFase")]
    public required TFase TpFase { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpGrpTensao")]
    public required TGrpTensao TpGrpTensao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpModTar")]
    public required TModTar TpModTar { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e latGPS")]
    public required TLatitude LatGPS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e longGPS")]
    public required TLongitude LongGPS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e codRoteiroLeitura,omitempty")]
    public string? CodRoteiroLeitura { get; init; }
}
public sealed class TNF3eInfNF3eGSubGNF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e serie")]
    public required string Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e nNF")]
    public required TNF NNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CompetEmis")]
    public required TCompet CompetEmis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CompetApur")]
    public required TCompet CompetApur { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e hash115,omitempty")]
    public string? Hash115 { get; init; }
}
public sealed class TNF3eInfNF3eGSub {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e chNF3e,omitempty")]
    public TChDFe? ChNF3e { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gNF,omitempty")]
    public TNF3eInfNF3eGSubGNF? GNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e motSub")]
    public required TMotSub MotSub { get; init; }
}
public sealed class TNF3eInfNF3eGJudic {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e chNF3e")]
    public required TChDFe ChNF3e { get; init; }
}
public sealed class TNF3eInfNF3eGGrContrat {
    [FiscalTributarioBrasil.XmlField("nContrat,attr")]
    public required string NContrat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpGrContrat")]
    public required TGrContrat TpGrContrat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpPosTar")]
    public required TPosTarSimples TpPosTar { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e qUnidContrat")]
    public required TDec13021306 QUnidContrat { get; init; }
}
public sealed class TNF3eInfNF3eGMed {
    [FiscalTributarioBrasil.XmlField("nMed,attr")]
    public required string NMed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e idMedidor")]
    public required string IDMedidor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e dMedAnt")]
    public required TData DMedAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e dMedAtu")]
    public required TData DMedAtu { get; init; }
}
public sealed class TNF3eInfNF3eGSCEEGConsumidor {
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class TNF3eInfNF3eGSCEEGSaldoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpPosTar")]
    public required TPosTarSimples TpPosTar { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vSaldAnt")]
    public required TDec11001104 VSaldAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCredExpirado")]
    public required TDec11001104 VCredExpirado { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vSaldAtual")]
    public required TDec11001104 VSaldAtual { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCredExpirar,omitempty")]
    public TDec11001104? VCredExpirar { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CompetExpirar,omitempty")]
    public TCompet? CompetExpirar { get; init; }
}
public sealed class TNF3eInfNF3eGSCEEGTipoSaldoGSaldoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpPosTar")]
    public required TPosTarSimples TpPosTar { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vSaldAnt")]
    public required TDec11001104 VSaldAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCredExpirado")]
    public required TDec11001104 VCredExpirado { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vSaldAtual")]
    public required TDec11001104 VSaldAtual { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCredExpirar,omitempty")]
    public TDec11001104? VCredExpirar { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CompetExpirar,omitempty")]
    public TCompet? CompetExpirar { get; init; }
}
public sealed class TNF3eInfNF3eGSCEEGTipoSaldo {
    [FiscalTributarioBrasil.XmlField("nTipoSaldo,attr")]
    public required string NTipoSaldo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gSaldoCred,omitempty")]
    public required TNF3eInfNF3eGSCEEGTipoSaldoGSaldoCred[] GSaldoCred { get; init; }
}
public sealed class TNF3eInfNF3eGSCEE {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpPartComp")]
    public required TPartComp TpPartComp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gConsumidor,omitempty")]
    public required TNF3eInfNF3eGSCEEGConsumidor[] GConsumidor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gSaldoCred,omitempty")]
    public required TNF3eInfNF3eGSCEEGSaldoCred[] GSaldoCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gTipoSaldo,omitempty")]
    public required TNF3eInfNF3eGSCEEGTipoSaldo[] GTipoSaldo { get; init; }
}
public sealed class TNF3eInfNF3eNFdetDetGAjusteNF3eAnt {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpAjuste")]
    public required TAjusteNF3eAnt TpAjuste { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e motAjuste")]
    public required TMotAjuste MotAjuste { get; init; }
}
public sealed class TNF3eInfNF3eNFdetDetDetItemAntRetTrib {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vRetPIS")]
    public required TDec13021308 VRetPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vRetCofins")]
    public required TDec13021308 VRetCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vRetCSLL")]
    public required TDec13021308 VRetCSLL { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBCIRRF")]
    public required TDec13021308 VBCIRRF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIRRF")]
    public required TDec13021308 VIRRF { get; init; }
}
public sealed class TNF3eInfNF3eNFdetDetDetItemAnt {
    [FiscalTributarioBrasil.XmlField("nItemAnt,attr")]
    public required string NItemAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vItem")]
    public required TDec13021310 VItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e qFaturada")]
    public required TDec11001104 QFaturada { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vProd")]
    public required TDec13021310 VProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cClass")]
    public required string CClass { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBC,omitempty")]
    public TDec1302? VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pICMS,omitempty")]
    public TDec0302? PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vICMS,omitempty")]
    public TDec1302? VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vFCP,omitempty")]
    public TDec1302? VFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBCST,omitempty")]
    public TDec1302? VBCST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vICMSST,omitempty")]
    public TDec1302? VICMSST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vFCPST,omitempty")]
    public TDec1302? VFCPST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vPIS,omitempty")]
    public TDec1302? VPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vPISEfet,omitempty")]
    public TDec1302? VPISEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCOFINS,omitempty")]
    public TDec1302? VCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCOFINSEfet,omitempty")]
    public TDec1302? VCOFINSEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e retTrib,omitempty")]
    public TNF3eInfNF3eNFdetDetDetItemAntRetTrib? RetTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e indDevolucao,omitempty")]
    public string? IndDevolucao { get; init; }
}
public sealed class TNF3eInfNF3eNFdetDetDetItemGTarif {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e dIniTarif")]
    public required TData DIniTarif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e dFimTarif")]
    public required TData DFimTarif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpAto")]
    public required TAtoANEEL TpAto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e nAto")]
    public required string NAto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e anoAto")]
    public required string AnoAto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpTarif")]
    public required TTarifa TpTarif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cPosTarif")]
    public required TPosTarifCompleto CPosTarif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e uMed")]
    public required string UMed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vTarifHom")]
    public required string VTarifHom { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vTarifAplic,omitempty")]
    public string? VTarifAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e motDifTarif,omitempty")]
    public string? MotDifTarif { get; init; }
}
public sealed class TNF3eInfNF3eNFdetDetDetItemGAdBand {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e dIniAdBand")]
    public required TData DIniAdBand { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e dFimAdBand")]
    public required TData DFimAdBand { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpBand")]
    public required TBand TpBand { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vAdBand")]
    public required TDec13021310 VAdBand { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vAdBandAplic,omitempty")]
    public TDec13021310? VAdBandAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e motDifBand,omitempty")]
    public string? MotDifBand { get; init; }
}
public sealed class TNF3eInfNF3eNFdetDetDetItemProdGMedicao {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e nMed")]
    public required string NMed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e nContrat,omitempty")]
    public string? NContrat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gMedida,omitempty")]
    public TMedida? GMedida { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpMotNaoLeitura,omitempty")]
    public TMotNaoLeitura? TpMotNaoLeitura { get; init; }
}
public sealed class TNF3eInfNF3eNFdetDetDetItemProdGPagAntecipado {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e chDFePagAnt")]
    public required TChDFe ChDFePagAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e nItemPagAnt,omitempty")]
    public string? NItemPagAnt { get; init; }
}
public sealed class TNF3eInfNF3eNFdetDetDetItemProd {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e indOrigemQtd")]
    public required TOrigemQtd IndOrigemQtd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gMedicao,omitempty")]
    public TNF3eInfNF3eNFdetDetDetItemProdGMedicao? GMedicao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cProd")]
    public required string CProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xProd")]
    public required string XProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cClass")]
    public required string CClass { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CFOP,omitempty")]
    public TCFOP? CFOP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e uMed")]
    public required TUMedItem UMed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e qFaturada")]
    public required TDec11001104 QFaturada { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vItem")]
    public required TDec13021310 VItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vProd")]
    public required TDec13021310 VProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vItemLiq,omitempty")]
    public TDec13021310? VItemLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vProdLiq,omitempty")]
    public TDec13021310? VProdLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e indDevolucao,omitempty")]
    public string? IndDevolucao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e indPrecoACL,omitempty")]
    public string? IndPrecoACL { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gPagAntecipado,omitempty")]
    public TNF3eInfNF3eNFdetDetDetItemProdGPagAntecipado? GPagAntecipado { get; init; }
}
public sealed class TNF3eInfNF3eNFdetDetDetItemGProcRefGIBSCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBC")]
    public required TDec1302RTC VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TNF3eInfNF3eNFdetDetDetItemGProcRefGProc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpProc")]
    public required TProcesso TpProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e nProcesso")]
    public required string NProcesso { get; init; }
}
public sealed class TNF3eInfNF3eNFdetDetDetItemGProcRef {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vItem")]
    public required TDec13021310 VItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e qFaturada")]
    public required TDec11001104 QFaturada { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vProd")]
    public required TDec13021310 VProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e indDevolucao,omitempty")]
    public string? IndDevolucao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBC,omitempty")]
    public TDec1302? VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pICMS,omitempty")]
    public TDec0302? PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vICMS,omitempty")]
    public TDec1302? VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pFCP,omitempty")]
    public TDec0302a04Opc? PFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vFCP,omitempty")]
    public TDec1302? VFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBCST,omitempty")]
    public TDec1302? VBCST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pICMSST,omitempty")]
    public TDec0302? PICMSST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vICMSST,omitempty")]
    public TDec1302? VICMSST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pFCPST,omitempty")]
    public TDec0302a04Opc? PFCPST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vFCPST,omitempty")]
    public TDec1302? VFCPST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vPIS,omitempty")]
    public TDec1302? VPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vPISEfet,omitempty")]
    public TDec1302? VPISEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCOFINS,omitempty")]
    public TDec1302? VCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCOFINSEfet,omitempty")]
    public TDec1302? VCOFINSEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty")]
    public TNF3eInfNF3eNFdetDetDetItemGProcRefGIBSCBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gProc,omitempty")]
    public required TNF3eInfNF3eNFdetDetDetItemGProcRefGProc[] GProc { get; init; }
}
public sealed class TNF3eInfNF3eNFdetDetDetItemGContab {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cContab")]
    public required string CContab { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xContab")]
    public required string XContab { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vContab")]
    public required TDec1302 VContab { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpLanc")]
    public required string TpLanc { get; init; }
}
public sealed class TNF3eInfNF3eNFdetDetDetItem {
    [FiscalTributarioBrasil.XmlField("nItemAnt,attr,omitempty")]
    public string? NItemAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gTarif,omitempty")]
    public required TNF3eInfNF3eNFdetDetDetItemGTarif[] GTarif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gAdBand,omitempty")]
    public required TNF3eInfNF3eNFdetDetDetItemGAdBand[] GAdBand { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e prod")]
    public required TNF3eInfNF3eNFdetDetDetItemProd Prod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e imposto")]
    public required TImp Imposto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gProcRef,omitempty")]
    public TNF3eInfNF3eNFdetDetDetItemGProcRef? GProcRef { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gContab,omitempty")]
    public required TNF3eInfNF3eNFdetDetDetItemGContab[] GContab { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e infAdProd,omitempty")]
    public string? InfAdProd { get; init; }
}
public sealed class TNF3eInfNF3eNFdetDet {
    [FiscalTributarioBrasil.XmlField("nItem,attr")]
    public required string NItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gAjusteNF3eAnt,omitempty")]
    public TNF3eInfNF3eNFdetDetGAjusteNF3eAnt? GAjusteNF3eAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e detItemAnt,omitempty")]
    public TNF3eInfNF3eNFdetDetDetItemAnt? DetItemAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e detItem,omitempty")]
    public TNF3eInfNF3eNFdetDetDetItem? DetItem { get; init; }
}
public sealed class TNF3eInfNF3eNFdet {
    [FiscalTributarioBrasil.XmlField("chNF3eAnt,attr,omitempty")]
    public TChDFe? ChNF3eAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("mod6HashAnt,attr,omitempty")]
    public Base64Binary? Mod6HashAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e det,omitempty")]
    public required TNF3eInfNF3eNFdetDet[] Det { get; init; }
}
public sealed class TNF3eInfNF3eTotalICMSTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vICMSDeson")]
    public required TDec1302 VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vFCP")]
    public required TDec1302 VFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vBCST")]
    public required TDec1302 VBCST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vST")]
    public required TDec1302 VST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vFCPST")]
    public required TDec1302 VFCPST { get; init; }
}
public sealed class TNF3eInfNF3eTotalVRetTribTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vRetPIS")]
    public required TDec1302 VRetPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vRetCofins")]
    public required TDec1302 VRetCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vRetCSLL")]
    public required TDec1302 VRetCSLL { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIRRF")]
    public required TDec1302 VIRRF { get; init; }
}
public sealed class TNF3eInfNF3eTotal {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vProd")]
    public required TDec1302 VProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vProdLiq,omitempty")]
    public TDec1302? VProdLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e ICMSTot")]
    public required TNF3eInfNF3eTotalICMSTot ICMSTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vRetTribTot")]
    public required TNF3eInfNF3eTotalVRetTribTot VRetTribTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCOFINS")]
    public required TDec1302 VCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCOFINSEfet")]
    public required TDec1302 VCOFINSEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vPIS")]
    public required TDec1302 VPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vPISEfet")]
    public required TDec1302 VPISEfet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vNF")]
    public required TDec1302 VNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e IBSCBSTot,omitempty")]
    public TIBSCBSTot? IBSCBSTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vTotDFe,omitempty")]
    public TDec1302? VTotDFe { get; init; }
}
public sealed class TNF3eInfNF3ePgtoVinc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pgto,omitempty")]
    public required TPagamentoRTC[] Pgto { get; init; }
}
public sealed class TNF3eInfNF3eGFatGPIX {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e urlQRCodePIX")]
    public required string URLQRCodePIX { get; init; }
}
public sealed class TNF3eInfNF3eGFat {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CompetFat")]
    public required TCompet CompetFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e dVencFat")]
    public required TData DVencFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e dApresFat,omitempty")]
    public TData? DApresFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e dProxLeitura")]
    public required TData DProxLeitura { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e nFat,omitempty")]
    public string? NFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e codBarras")]
    public required string CodBarras { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e codDebAuto,omitempty")]
    public string? CodDebAuto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e codBanco,omitempty")]
    public string? CodBanco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e codAgencia,omitempty")]
    public string? CodAgencia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e enderCorresp,omitempty")]
    public TEndeEmi? EnderCorresp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gPIX,omitempty")]
    public TNF3eInfNF3eGFatGPIX? GPIX { get; init; }
}
public sealed class TNF3eInfNF3eAutXML {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CPF,omitempty")]
    public TCPF? CPF { get; init; }
}
public sealed class TNF3eInfNF3eInfAdic {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e infAdFisco,omitempty")]
    public string? InfAdFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e infCpl,omitempty")]
    public required string[] InfCpl { get; init; }
}
public sealed class TNF3eInfNF3e {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNF3e Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e ide")]
    public required TNF3eInfNF3eIde Ide { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e emit")]
    public required TNF3eInfNF3eEmit Emit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e dest")]
    public required TNF3eInfNF3eDest Dest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e acessante")]
    public required TNF3eInfNF3eAcessante Acessante { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gSub,omitempty")]
    public TNF3eInfNF3eGSub? GSub { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gJudic,omitempty")]
    public TNF3eInfNF3eGJudic? GJudic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gGrContrat,omitempty")]
    public required TNF3eInfNF3eGGrContrat[] GGrContrat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gMed,omitempty")]
    public required TNF3eInfNF3eGMed[] GMed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gSCEE,omitempty")]
    public TNF3eInfNF3eGSCEE? GSCEE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e NFdet,omitempty")]
    public required TNF3eInfNF3eNFdet[] NFdet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e total")]
    public required TNF3eInfNF3eTotal Total { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pgtoVinc,omitempty")]
    public TNF3eInfNF3ePgtoVinc? PgtoVinc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gFat")]
    public required TNF3eInfNF3eGFat GFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gANEEL")]
    public required TANEEL GANEEL { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e autXML,omitempty")]
    public required TNF3eInfNF3eAutXML[] AutXML { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e infAdic,omitempty")]
    public TNF3eInfNF3eInfAdic? InfAdic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gRespTec,omitempty")]
    public TRespTec? GRespTec { get; init; }
}
public sealed class TNF3eInfNF3eSupl {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e qrCodNF3e")]
    public required string QRCodNF3e { get; init; }
}
public sealed class TNF3e {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e infNF3e")]
    public required TNF3eInfNF3e InfNF3e { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e infNF3eSupl")]
    public required TNF3eInfNF3eSupl InfNF3eSupl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public readonly record struct TNSU(string Value);
public readonly record struct TOperCompraGov(string Value);
public readonly record struct TOrigemQtd(string Value);
public readonly record struct TPagAnt(string Value);
public sealed class TPagRef {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e refDFe,omitempty")]
    public required TChDFeRTC[] RefDFe { get; init; }
}
public sealed class TPagamentoRTC {
    [FiscalTributarioBrasil.XmlField("nPag,attr")]
    public required string NPag { get; init; }
    [FiscalTributarioBrasil.XmlField("idTransacao,attr")]
    public required string IDTransacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpMeioPgto")]
    public required string TpMeioPgto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CNPJReceb")]
    public required TCNPJRTC CNPJReceb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CNPJBasePSP")]
    public required TCNPJBaseRTC CNPJBasePSP { get; init; }
}
public readonly record struct TPartComp(string Value);
public readonly record struct TPosTarSimples(string Value);
public readonly record struct TPosTarifCompleto(string Value);
public readonly record struct TProcEmi(string Value);
public readonly record struct TProcesso(string Value);
public readonly record struct TProt(string Value);
public sealed class TProtNF3eInfProt {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e chNF3e")]
    public required TChDFe ChNF3e { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e dhRecbto")]
    public required TDateTimeUTC DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e nProt,omitempty")]
    public TProt? NProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e digVal,omitempty")]
    public DigestValueType? DigVal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cStat")]
    public required string CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xMotivo")]
    public required TMotivo XMotivo { get; init; }
}
public sealed class TProtNF3eInfFisco {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cMsg")]
    public required string CMsg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xMsg")]
    public required TMotivo XMsg { get; init; }
}
public sealed class TProtNF3e {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNF3e Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e infProt")]
    public required TProtNF3eInfProt InfProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e infFisco,omitempty")]
    public TProtNF3eInfFisco? InfFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature,omitempty")]
    public SignatureType? Signature { get; init; }
}
public readonly record struct TRBSN(string Value);
public readonly record struct TRec(string Value);
public sealed class TRed {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pRedAliq")]
    public required TDec030204RTC PRedAliq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pAliqEfet")]
    public required TDec030204RTC PAliqEfet { get; init; }
}
public sealed class TRespTec {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xContato")]
    public required string XContato { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e email")]
    public required TEmail Email { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e fone")]
    public required string Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e idCSRT,omitempty")]
    public string? IDCSRT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e hashCSRT,omitempty")]
    public string? HashCSRT { get; init; }
}
public sealed class TRetEnviNF3eInfRec {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e nRec")]
    public required TRec NRec { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e dhRecbto")]
    public required TDateTimeUTC DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tMed")]
    public required string TMed { get; init; }
}
public sealed class TRetEnviNF3e {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNF3e Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e infRec,omitempty")]
    public TRetEnviNF3eInfRec? InfRec { get; init; }
}
public sealed class TRetNF3e {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNF3e Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e protNF3e,omitempty")]
    public TProtNF3e? ProtNF3e { get; init; }
}
public readonly record struct TSegCodBarra(string Value);
public readonly record struct TSerie(string Value);
public readonly record struct TServ(string Value);
public readonly record struct TStat(string Value);
public readonly record struct TString(string Value);
public readonly record struct TStringRTC(string Value);
public readonly record struct TSubClasse(string Value);
public readonly record struct TTarifa(string Value);
public readonly record struct TTime(string Value);
public sealed class TTotalSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vRBSNTot")]
    public required TDec1302RTC VRBSNTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSSNTot,omitempty")]
    public TDec1302RTC? VIBSSNTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSSNtotPendSusp,omitempty")]
    public TDec1302RTC? VIBSSNtotPendSusp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBSSNTot,omitempty")]
    public TDec1302RTC? VCBSSNTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBSSNtotPendSusp,omitempty")]
    public TDec1302RTC? VCBSSNtotPendSusp { get; init; }
}
public readonly record struct TTpCredPresIBSZFM(string Value);
public sealed class TTransfCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TTribBPe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribCTe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribCompraGov {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pAliqIBSUF")]
    public required TDec030204RTC PAliqIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vTribIBSUF")]
    public required TDec1302RTC VTribIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pAliqIBSMun")]
    public required TDec030204RTC PAliqIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vTribIBSMun")]
    public required TDec1302RTC VTribIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pAliqCBS")]
    public required TDec030204RTC PAliqCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vTribCBS")]
    public required TDec1302RTC VTribCBS { get; init; }
}
public sealed class TTribItemSN {
    [FiscalTributarioBrasil.XmlField("nItem,attr")]
    public required string NItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vRBSNItem")]
    public required TDec1302RTC VRBSNItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e tpRBSN")]
    public required TRBSN TpRBSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pIBSSN,omitempty")]
    public TDec030204RTC? PIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSSN,omitempty")]
    public TDec1302RTC? VIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pCBSSN,omitempty")]
    public TDec030204RTC? PCBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBSSN,omitempty")]
    public TDec1302RTC? VCBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vIBSPendSusp,omitempty")]
    public TDec1302RTC? VIBSPendSusp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vCBSPendSusp,omitempty")]
    public TDec1302RTC? VCBSPendSusp { get; init; }
}
public sealed class TTribNF3e {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFAg {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFCe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty")]
    public TCIBSNFe? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSCBSMono,omitempty")]
    public TMonofasia? GIBSCBSMono { get; init; }
}
public sealed class TTribNFCom {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFGas {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSCBS,omitempty")]
    public TCIBSNFe? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gIBSCBSMono,omitempty")]
    public TMonofasia? GIBSCBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gTransfCred,omitempty")]
    public TTransfCred? GTransfCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gAjusteCompet,omitempty")]
    public TAjusteCompet? GAjusteCompet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gCredPresOper,omitempty")]
    public TCredPresOper? GCredPresOper { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e gCredPresIBSZFM,omitempty")]
    public TCredPresIBSZFM? GCredPresIBSZFM { get; init; }
}
public sealed class TTribRegular {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e CSTReg")]
    public required TCST CSTReg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e cClassTribReg")]
    public required TcClassTrib CClassTribReg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pAliqEfetRegIBSUF")]
    public required TDec030204RTC PAliqEfetRegIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vTribRegIBSUF")]
    public required TDec1302RTC VTribRegIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pAliqEfetRegIBSMun")]
    public required TDec030204RTC PAliqEfetRegIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vTribRegIBSMun")]
    public required TDec1302RTC VTribRegIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public readonly record struct TUMed(string Value);
public readonly record struct TUMedItem(string Value);
public readonly record struct TUF(string Value);
public readonly record struct TUFSemEX(string Value);
public readonly record struct TVerAplic(string Value);
public readonly record struct TVerNF3e(string Value);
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
public readonly record struct Integer(string Value);
public readonly record struct String(string Value);
public sealed class NF3eProcContent {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNF3e Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("ipTransmissor,attr,omitempty")]
    public TIPv4? IpTransmissor { get; init; }
    [FiscalTributarioBrasil.XmlField("nPortaCon,attr,omitempty")]
    public string? NPortaCon { get; init; }
    [FiscalTributarioBrasil.XmlField("dhConexao,attr,omitempty")]
    public TDateTimeUTC? DhConexao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e NF3e")]
    public required TNF3e NF3e { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e protNF3e")]
    public required TProtNF3e ProtNF3e { get; init; }
}
public sealed class NF3eProc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nf3e nf3eProc")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required NF3eProcContent Content { get; init; }
}
public sealed class Signature {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureType Content { get; init; }
}
