#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_nfcom_simples_nacional__procnfcom_v1_00;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public sealed class TALCZFMCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public sealed class TALCZFMCBSNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom tpALCZFMCBS")]
    public required string TpALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom nProcSuframa,omitempty")]
    public string? NProcSuframa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public sealed class TAjusteCompet {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom competApur")]
    public required TCompetApur CompetApur { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public readonly record struct TAjusteNFComAnt(string Value);
public readonly record struct TAjusteNFComAntV2(string Value);
public readonly record struct TAmb(string Value);
public readonly record struct TAssinante(string Value);
public sealed class TCIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pIBSUF")]
    public required TDec030204RTC PIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TCIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pIBSMun")]
    public required TDec030204RTC PIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TCIBSGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pCBS")]
    public required TDec030204RTC PCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gALCZFMCBS,omitempty")]
    public TALCZFMCBS? GALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TCIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vBC")]
    public required TDec1302RTC VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSUF")]
    public required TCIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSMun")]
    public required TCIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gCBS")]
    public required TCIBSGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gTribRegular,omitempty")]
    public TTribRegular? GTribRegular { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gTribCompraGov,omitempty")]
    public TTribCompraGov? GTribCompraGov { get; init; }
}
public sealed class TCIBSNFeGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pIBSUF")]
    public required TDec030204RTC PIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TCIBSNFeGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pIBSMun")]
    public required TDec030204RTC PIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TCIBSNFeGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pCBS")]
    public required TDec030204RTC PCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gDif,omitempty")]
    public TDif? GDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gDevTrib,omitempty")]
    public TDevTrib? GDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gRed,omitempty")]
    public TRed? GRed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gALCZFMCBS,omitempty")]
    public TALCZFMCBSNFe? GALCZFMCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TCIBSNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vBC")]
    public required TDec1302RTC VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSUF")]
    public required TCIBSNFeGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSMun")]
    public required TCIBSNFeGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gCBS")]
    public required TCIBSNFeGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gTribRegular,omitempty")]
    public TTribRegular? GTribRegular { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gTribCompraGov,omitempty")]
    public TTribCompraGov? GTribCompraGov { get; init; }
}
public readonly record struct TCOrgaoIBGE(string Value);
public readonly record struct TCRT(string Value);
public readonly record struct TCST(string Value);
public readonly record struct TCFOP(string Value);
public readonly record struct TChDFe(string Value);
public readonly record struct TChDFeRTC(string Value);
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
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom tpEnteGov")]
    public required TEnteGov TpEnteGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pRedutor")]
    public required TDec030204RTC PRedutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom tpOperGov")]
    public required TOperCompraGov TpOperGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom refDFeAnt,omitempty")]
    public required TChDFeRTC[] RefDFeAnt { get; init; }
}
public sealed class TCompraGovReduzido {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom tpEnteGov")]
    public required TEnteGov TpEnteGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pRedutor")]
    public required TDec030204RTC PRedutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom tpOperGov")]
    public required TOperCompraGov TpOperGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom refDFeAnt,omitempty")]
    public required TChDFeRTC[] RefDFeAnt { get; init; }
}
public readonly record struct TCPF(string Value);
public readonly record struct TCPFVar(string Value);
public sealed class TCredPres {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pCredPres")]
    public required TDec030204RTC PCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCredPres,omitempty")]
    public TDec1302RTC? VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCredPresCondSus,omitempty")]
    public TDec1302RTC? VCredPresCondSus { get; init; }
}
public sealed class TCredPresIBSZFM {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom competApur")]
    public required TCompetApur CompetApur { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom tpCredPresIBSZFM")]
    public required TTpCredPresIBSZFM TpCredPresIBSZFM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCredPresIBSZFM")]
    public required TDec1302RTC VCredPresIBSZFM { get; init; }
}
public sealed class TCredPresOper {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vBCCredPres")]
    public required TDec1302RTC VBCCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cCredPres")]
    public required TcCredPres CCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSCredPres,omitempty")]
    public TCredPres? GIBSCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gCBSCredPres,omitempty")]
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
public sealed class TDevTrib {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pDevTrib,omitempty")]
    public TDec030204RTC? PDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
}
public sealed class TDif {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pDif")]
    public required TDec030204RTC PDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vDif")]
    public required TDec1302RTC VDif { get; init; }
}
public readonly record struct TDoc(string Value);
public readonly record struct TEmail(string Value);
public sealed class TEmpresaSoft {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xContato")]
    public required string XContato { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom email")]
    public required TEmail Email { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom fone")]
    public required string Fone { get; init; }
}
public sealed class TEndeDest {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CEP")]
    public required string CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom UF")]
    public required TUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cPais,omitempty")]
    public string? CPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xPais,omitempty")]
    public string? XPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom fone,omitempty")]
    public string? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom email,omitempty")]
    public TEmail? Email { get; init; }
}
public sealed class TEndeEmi {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CEP")]
    public required string CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom UF")]
    public required TUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom fone,omitempty")]
    public string? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom email,omitempty")]
    public TEmail? Email { get; init; }
}
public sealed class TEndereco {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xLgr")]
    public required string XLgr { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom nro")]
    public required string Nro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xCpl,omitempty")]
    public string? XCpl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xBairro")]
    public required string XBairro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cMun")]
    public required TCodMunIBGE CMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xMun")]
    public required string XMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CEP,omitempty")]
    public string? CEP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom UF")]
    public required TUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cPais,omitempty")]
    public string? CPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xPais,omitempty")]
    public string? XPais { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom fone,omitempty")]
    public string? Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom email,omitempty")]
    public TEmail? Email { get; init; }
}
public readonly record struct TEnteGov(string Value);
public sealed class TEnviNFCom {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFCom Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom idLote")]
    public required TIDLote IDLote { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom NFCom,omitempty")]
    public required TNFCom[] NFCom { get; init; }
}
public sealed class TEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public readonly record struct TFatNFCom(string Value);
public readonly record struct TFinNFCom(string Value);
public sealed class TIBSCBSMonoTotGIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TIBSCBSMonoTotGIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TIBSCBSMonoTotGIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSUF")]
    public required TIBSCBSMonoTotGIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSMun")]
    public required TIBSCBSMonoTotGIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCredPres")]
    public required TDec1302RTC VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCredPresCondSus")]
    public required TDec1302RTC VCredPresCondSus { get; init; }
}
public sealed class TIBSCBSMonoTotGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBS")]
    public required TDec1302RTC VCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCredPres")]
    public required TDec1302RTC VCredPres { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCredPresCondSus")]
    public required TDec1302RTC VCredPresCondSus { get; init; }
}
public sealed class TIBSCBSMonoTotGMono {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSMono")]
    public required TDec1302RTC VIBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBSMono")]
    public required TDec1302RTC VCBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSMonoReten")]
    public required TDec1302RTC VIBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBSMonoReten")]
    public required TDec1302RTC VCBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSMonoRet")]
    public required TDec1302RTC VIBSMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBSMonoRet")]
    public required TDec1302RTC VCBSMonoRet { get; init; }
}
public sealed class TIBSCBSMonoTotGEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public sealed class TIBSCBSMonoTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vBCIBSCBS")]
    public required TDec1302RTC VBCIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBS,omitempty")]
    public TIBSCBSMonoTotGIBS? GIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gCBS,omitempty")]
    public TIBSCBSMonoTotGCBS? GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gMono,omitempty")]
    public TIBSCBSMonoTotGMono? GMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty")]
    public TIBSCBSMonoTotGEstornoCred? GEstornoCred { get; init; }
}
public sealed class TIBSCBSTotGIBSGIBSUF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
}
public sealed class TIBSCBSTotGIBSGIBSMun {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
}
public sealed class TIBSCBSTotGIBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSUF")]
    public required TIBSCBSTotGIBSGIBSUF GIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSMun")]
    public required TIBSCBSTotGIBSGIBSMun GIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBS")]
    public required TDec1302RTC VIBS { get; init; }
}
public sealed class TIBSCBSTotGCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vDif")]
    public required TDec1302RTC VDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vDevTrib")]
    public required TDec1302RTC VDevTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TIBSCBSTotGTribSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSSN")]
    public required TDec1302RTC VIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBSSN")]
    public required TDec1302RTC VCBSSN { get; init; }
}
public sealed class TIBSCBSTotGEstornoCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSEstCred")]
    public required TDec1302RTC VIBSEstCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBSEstCred")]
    public required TDec1302RTC VCBSEstCred { get; init; }
}
public sealed class TIBSCBSTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vBCIBSCBS")]
    public required TDec1302RTC VBCIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBS")]
    public required TIBSCBSTotGIBS GIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gCBS")]
    public required TIBSCBSTotGCBS GCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty")]
    public TIBSCBSTotGTribSN? GTribSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty")]
    public TIBSCBSTotGEstornoCred? GEstornoCred { get; init; }
}
public readonly record struct TIPv4(string Value);
public sealed class TIS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CSTIS")]
    public required TCST CSTIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cClassTribIS")]
    public required TcClassTrib CClassTribIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vBCIS,omitempty")]
    public TDec1302RTC? VBCIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pIS,omitempty")]
    public TDec030204RTC? PIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom adRemIS,omitempty")]
    public TDec030204RTC? AdRemIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom uTrib,omitempty")]
    public string? UTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom qTrib,omitempty")]
    public TDec1104OpRTC? QTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIS,omitempty")]
    public TDec1302RTC? VIS { get; init; }
}
public sealed class TISTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIS")]
    public required TDec1302RTC VIS { get; init; }
}
public readonly record struct TIDLote(string Value);
public readonly record struct TIe(string Value);
public readonly record struct TIeDest(string Value);
public sealed class TImpICMS00 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pICMS")]
    public required TDec0302 PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pFCP,omitempty")]
    public TDec0302a04Opc? PFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vFCP,omitempty")]
    public TDec1302? VFCP { get; init; }
}
public sealed class TImpICMS20 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pRedBC")]
    public required TDec0302Opc PRedBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pICMS")]
    public required TDec0302 PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cBenef,omitempty")]
    public string? CBenef { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pFCP,omitempty")]
    public TDec0302a04Opc? PFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vFCP,omitempty")]
    public TDec1302? VFCP { get; init; }
}
public sealed class TImpICMS40 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpICMS51 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cBenef,omitempty")]
    public string? CBenef { get; init; }
}
public sealed class TImpICMS90 {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vBC,omitempty")]
    public TDec1302? VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pICMS,omitempty")]
    public TDec0302? PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vICMS,omitempty")]
    public TDec1302? VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vICMSDeson,omitempty")]
    public TDec1302? VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cBenef,omitempty")]
    public string? CBenef { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pFCP,omitempty")]
    public TDec0302a04Opc? PFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vFCP,omitempty")]
    public TDec1302? VFCP { get; init; }
}
public sealed class TImpICMSSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom indSN")]
    public required string IndSN { get; init; }
}
public sealed class TImpGICMSPrevistoPagtoAntecip {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vICMSPrevisto")]
    public required TDec1302 VICMSPrevisto { get; init; }
}
public sealed class TImpICMSUFDest {
    [FiscalTributarioBrasil.XmlField("cUFDest,attr")]
    public required TCodUFIBGE CUFDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vBCUFDest")]
    public required TDec1302 VBCUFDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pFCPUFDest")]
    public required TDec0302 PFCPUFDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pICMSUFDest")]
    public required TDec0302 PICMSUFDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vFCPUFDest")]
    public required TDec1302 VFCPUFDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vICMSUFDest")]
    public required TDec1302 VICMSUFDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vICMSUFEmi")]
    public required TDec1302 VICMSUFEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cBenefUFDest,omitempty")]
    public string? CBenefUFDest { get; init; }
}
public sealed class TImpPIS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pPIS")]
    public required TDec0302a04 PPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vPIS")]
    public required TDec1302 VPIS { get; init; }
}
public sealed class TImpCOFINS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CST")]
    public required string CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pCOFINS")]
    public required TDec0302a04 PCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCOFINS")]
    public required TDec1302 VCOFINS { get; init; }
}
public sealed class TImpFUST {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pFUST")]
    public required TDec0302a04 PFUST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vFUST")]
    public required TDec1302 VFUST { get; init; }
}
public sealed class TImpFUNTTEL {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pFUNTTEL")]
    public required TDec0302a04 PFUNTTEL { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vFUNTTEL")]
    public required TDec1302 VFUNTTEL { get; init; }
}
public sealed class TImpRetTrib {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vRetPIS")]
    public required TDec13021308 VRetPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vRetCofins")]
    public required TDec13021308 VRetCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vRetCSLL")]
    public required TDec13021308 VRetCSLL { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vBCIRRF")]
    public required TDec13021308 VBCIRRF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIRRF")]
    public required TDec13021308 VIRRF { get; init; }
}
public sealed class TImp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom ICMS00,omitempty")]
    public TImpICMS00? ICMS00 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom ICMS20,omitempty")]
    public TImpICMS20? ICMS20 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom ICMS40,omitempty")]
    public TImpICMS40? ICMS40 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom ICMS51,omitempty")]
    public TImpICMS51? ICMS51 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom ICMS90,omitempty")]
    public TImpICMS90? ICMS90 { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom ICMSSN,omitempty")]
    public TImpICMSSN? ICMSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gICMSPrevistoPagtoAntecip,omitempty")]
    public TImpGICMSPrevistoPagtoAntecip? GICMSPrevistoPagtoAntecip { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom ICMSUFDest,omitempty")]
    public required TImpICMSUFDest[] ICMSUFDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom indSemCST,omitempty")]
    public string? IndSemCST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom PIS,omitempty")]
    public TImpPIS? PIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom COFINS,omitempty")]
    public TImpCOFINS? COFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom FUST,omitempty")]
    public TImpFUST? FUST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom FUNTTEL,omitempty")]
    public TImpFUNTTEL? FUNTTEL { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom retTrib,omitempty")]
    public TImpRetTrib? RetTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom IBSCBS,omitempty")]
    public TTribNFCom? IBSCBS { get; init; }
}
public readonly record struct TIndDoacao(string Value);
public readonly record struct TIndIEDest(string Value);
public readonly record struct TJust(string Value);
public readonly record struct TLatitude(string Value);
public readonly record struct TLongitude(string Value);
public readonly record struct TMed(string Value);
public readonly record struct TModNFCom(string Value);
public readonly record struct TModNFPapel(string Value);
public sealed class TMonofasiaGMonoPadrao {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom qBCMono")]
    public required TDec1104RTC QBCMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom adRemIBS")]
    public required TDec030204RTC AdRemIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom adRemCBS")]
    public required TDec030204RTC AdRemCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSMono")]
    public required TDec1302RTC VIBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBSMono")]
    public required TDec1302RTC VCBSMono { get; init; }
}
public sealed class TMonofasiaGMonoReten {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom qBCMonoReten")]
    public required TDec1104RTC QBCMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom adRemIBSReten")]
    public required TDec030204RTC AdRemIBSReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSMonoReten")]
    public required TDec1302RTC VIBSMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom adRemCBSReten")]
    public required TDec030204RTC AdRemCBSReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBSMonoReten")]
    public required TDec1302RTC VCBSMonoReten { get; init; }
}
public sealed class TMonofasiaGMonoRet {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom qBCMonoRet")]
    public required TDec1104RTC QBCMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom adRemIBSRet")]
    public required TDec030204RTC AdRemIBSRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSMonoRet")]
    public required TDec1302RTC VIBSMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom adRemCBSRet")]
    public required TDec030204RTC AdRemCBSRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBSMonoRet")]
    public required TDec1302RTC VCBSMonoRet { get; init; }
}
public sealed class TMonofasiaGMonoDif {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pDifIBS")]
    public required TDec030204RTC PDifIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSMonoDif")]
    public required TDec1302RTC VIBSMonoDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pDifCBS")]
    public required TDec030204RTC PDifCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBSMonoDif")]
    public required TDec1302RTC VCBSMonoDif { get; init; }
}
public sealed class TMonofasia {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gMonoPadrao,omitempty")]
    public TMonofasiaGMonoPadrao? GMonoPadrao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gMonoReten,omitempty")]
    public TMonofasiaGMonoReten? GMonoReten { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gMonoRet,omitempty")]
    public TMonofasiaGMonoRet? GMonoRet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gMonoDif,omitempty")]
    public TMonofasiaGMonoDif? GMonoDif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vTotIBSMonoItem")]
    public required TDec1302RTC VTotIBSMonoItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vTotCBSMonoItem")]
    public required TDec1302RTC VTotCBSMonoItem { get; init; }
}
public readonly record struct TMotAjuste(string Value);
public readonly record struct TMotSub(string Value);
public readonly record struct TMotivo(string Value);
public readonly record struct TNF(string Value);
public sealed class TNFComInfNFComIde {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom mod")]
    public required TModNFCom Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom serie")]
    public required TSerie Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom nNF")]
    public required TNF NNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cNF")]
    public required string CNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cDV")]
    public required string CDV { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom dhEmi")]
    public required TDateTimeUTC DhEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom tpEmis")]
    public required TtpEmis TpEmis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom nSiteAutoriz")]
    public required string NSiteAutoriz { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cMunFG")]
    public required TCodMunIBGE CMunFG { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom finNFCom")]
    public required TFinNFCom FinNFCom { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom tpFat")]
    public required TFatNFCom TpFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom verProc")]
    public required string VerProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom indPrePago,omitempty")]
    public string? IndPrePago { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom indCessaoMeiosRede,omitempty")]
    public string? IndCessaoMeiosRede { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom indNotaEntrada,omitempty")]
    public string? IndNotaEntrada { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom dhCont,omitempty")]
    public TDateTimeUTC? DhCont { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xJust,omitempty")]
    public string? XJust { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gCompraGov,omitempty")]
    public TCompraGovReduzido? GCompraGov { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom tpPagAnt,omitempty")]
    public TPagAnt? TpPagAnt { get; init; }
}
public sealed class TNFComInfNFComEmit {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom IE")]
    public required TIe IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom IEUFDest,omitempty")]
    public string? IEUFDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CRT")]
    public required TCRT CRT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xFant,omitempty")]
    public string? XFant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom enderEmit")]
    public required TEndeEmi EnderEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom ISUFEmit,omitempty")]
    public string? ISUFEmit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom tpRegimeIBSCBS,omitempty")]
    public TRegimeIBSCBS? TpRegimeIBSCBS { get; init; }
}
public sealed class TNFComInfNFComDest {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xNome")]
    public required string XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom idOutros,omitempty")]
    public string? IDOutros { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom indIEDest")]
    public required TIndIEDest IndIEDest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom IE,omitempty")]
    public TIeDest? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom IM,omitempty")]
    public string? IM { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom enderDest")]
    public required TEndeDest EnderDest { get; init; }
}
public sealed class TNFComInfNFComAssinante {
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class TNFComInfNFComGSubGNF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom mod")]
    public required TModNFPapel Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom serie")]
    public required string Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom nNF")]
    public required TNF NNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CompetEmis")]
    public required TCompet CompetEmis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom hash115,omitempty")]
    public string? Hash115 { get; init; }
}
public sealed class TNFComInfNFComGSub {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom chNFCom,omitempty")]
    public TChDFe? ChNFCom { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gNF,omitempty")]
    public TNFComInfNFComGSubGNF? GNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom motSub")]
    public required TMotSub MotSub { get; init; }
}
public sealed class TNFComInfNFComGCofatGNF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom mod")]
    public required TModNFPapel Mod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom serie")]
    public required string Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom nNF")]
    public required TNF NNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CompetEmis")]
    public required TCompet CompetEmis { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom hash115,omitempty")]
    public string? Hash115 { get; init; }
}
public sealed class TNFComInfNFComGCofat {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom chNFComLocal,omitempty")]
    public TChDFe? ChNFComLocal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gNF,omitempty")]
    public TNFComInfNFComGCofatGNF? GNF { get; init; }
}
public sealed class TNFComInfNFComDetProdGPagAntecipado {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom chDFePagAnt")]
    public required TChDFe ChDFePagAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom nItemPagAnt,omitempty")]
    public string? NItemPagAnt { get; init; }
}
public sealed class TNFComInfNFComDetProd {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cProd")]
    public required string CProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xProd")]
    public required string XProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cClass")]
    public required string CClass { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CFOP,omitempty")]
    public TCFOP? CFOP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CNPJLD,omitempty")]
    public TCNPJ? CNPJLD { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom uMed")]
    public required TUMedItem UMed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom qFaturada")]
    public required TDec11001104 QFaturada { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vItem")]
    public required string VItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vDesc,omitempty")]
    public TDec1302Opc? VDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vOutro,omitempty")]
    public TDec1302Opc? VOutro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vProd")]
    public required string VProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vItemLiq,omitempty")]
    public string? VItemLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vProdLiq,omitempty")]
    public string? VProdLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom dExpiracao,omitempty")]
    public TData? DExpiracao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom indDevolucao,omitempty")]
    public string? IndDevolucao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CNPJCobrTerc,omitempty")]
    public TCNPJ? CNPJCobrTerc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gPagAntecipado,omitempty")]
    public TNFComInfNFComDetProdGPagAntecipado? GPagAntecipado { get; init; }
}
public sealed class TNFComInfNFComDetGProcRefGIBSCBS {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vBC")]
    public required TDec1302RTC VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSUF")]
    public required TDec1302RTC VIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSMun")]
    public required TDec1302RTC VIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TNFComInfNFComDetGProcRefGProc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom tpProc")]
    public required TProcesso TpProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom nProcesso")]
    public required string NProcesso { get; init; }
}
public sealed class TNFComInfNFComDetGProcRef {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vItem")]
    public required string VItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom qFaturada")]
    public required TDec11001104 QFaturada { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vProd")]
    public required string VProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vDesc,omitempty")]
    public TDec1302Opc? VDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vOutro,omitempty")]
    public TDec1302Opc? VOutro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom indDevolucao,omitempty")]
    public string? IndDevolucao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vBC,omitempty")]
    public TDec1302? VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pICMS,omitempty")]
    public TDec0302? PICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vICMS,omitempty")]
    public TDec1302? VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vPIS,omitempty")]
    public TDec1302? VPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCOFINS,omitempty")]
    public TDec1302? VCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vFCP,omitempty")]
    public TDec1302? VFCP { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty")]
    public TNFComInfNFComDetGProcRefGIBSCBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gProc,omitempty")]
    public required TNFComInfNFComDetGProcRefGProc[] GProc { get; init; }
}
public sealed class TNFComInfNFComDetGRessarc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom tpRessarc")]
    public required TRessarcimento TpRessarc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom dRef")]
    public required TData DRef { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom nProcesso,omitempty")]
    public string? NProcesso { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom nProtReclama,omitempty")]
    public string? NProtReclama { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xObs,omitempty")]
    public string? XObs { get; init; }
}
public sealed class TNFComInfNFComDet {
    [FiscalTributarioBrasil.XmlField("nItem,attr")]
    public required string NItem { get; init; }
    [FiscalTributarioBrasil.XmlField("chNFComAnt,attr,omitempty")]
    public TChDFe? ChNFComAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("nItemAnt,attr,omitempty")]
    public string? NItemAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("indNFComAntPapelFatCentral,attr,omitempty")]
    public string? IndNFComAntPapelFatCentral { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom prod")]
    public required TNFComInfNFComDetProd Prod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom imposto")]
    public required TImp Imposto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gProcRef,omitempty")]
    public TNFComInfNFComDetGProcRef? GProcRef { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gRessarc,omitempty")]
    public TNFComInfNFComDetGRessarc? GRessarc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom infAdProd,omitempty")]
    public string? InfAdProd { get; init; }
}
public sealed class TNFComInfNFComPgtoVinc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pgto,omitempty")]
    public required TPagamentoRTC[] Pgto { get; init; }
}
public sealed class TNFComInfNFComTotalICMSTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vBC")]
    public required TDec1302 VBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vICMS")]
    public required TDec1302 VICMS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vICMSDeson")]
    public required TDec1302 VICMSDeson { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vFCP")]
    public required TDec1302 VFCP { get; init; }
}
public sealed class TNFComInfNFComTotalVRetTribTot {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vRetPIS")]
    public required TDec1302 VRetPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vRetCofins")]
    public required TDec1302 VRetCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vRetCSLL")]
    public required TDec1302 VRetCSLL { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIRRF")]
    public required TDec1302 VIRRF { get; init; }
}
public sealed class TNFComInfNFComTotal {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vProd")]
    public required TDec1302 VProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vProdLiq,omitempty")]
    public TDec1302? VProdLiq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom ICMSTot")]
    public required TNFComInfNFComTotalICMSTot ICMSTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCOFINS")]
    public required TDec1302 VCOFINS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vPIS")]
    public required TDec1302 VPIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vFUNTTEL")]
    public required TDec1302 VFUNTTEL { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vFUST")]
    public required TDec1302 VFUST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vRetTribTot")]
    public required TNFComInfNFComTotalVRetTribTot VRetTribTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vDesc")]
    public required TDec1302 VDesc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vOutro")]
    public required TDec1302 VOutro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vNF")]
    public required TDec1302 VNF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom IBSCBSTot,omitempty")]
    public TIBSCBSTot? IBSCBSTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vTotDFe,omitempty")]
    public TDec1302? VTotDFe { get; init; }
}
public sealed class TNFComInfNFComGFidelidade {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom qtdSaldoPts")]
    public required string QtdSaldoPts { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom dRefSaldoPts")]
    public required TData DRefSaldoPts { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom qtdPtsResg")]
    public required string QtdPtsResg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom dRefResgPts")]
    public required TData DRefResgPts { get; init; }
}
public sealed class TNFComInfNFComGFatGPIX {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom urlQRCodePIX")]
    public required string URLQRCodePIX { get; init; }
}
public sealed class TNFComInfNFComGFat {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CompetFat")]
    public required TCompet CompetFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom dVencFat")]
    public required TData DVencFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom dPerUsoIni,omitempty")]
    public TData? DPerUsoIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom dPerUsoFim,omitempty")]
    public TData? DPerUsoFim { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom codBarras")]
    public required string CodBarras { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom codDebAuto,omitempty")]
    public string? CodDebAuto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom codBanco,omitempty")]
    public string? CodBanco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom codAgencia,omitempty")]
    public string? CodAgencia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom enderCorresp,omitempty")]
    public TEndeEmi? EnderCorresp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gPIX,omitempty")]
    public TNFComInfNFComGFatGPIX? GPIX { get; init; }
}
public sealed class TNFComInfNFComGFatCentral {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cUF")]
    public required TCodUFIBGE CUF { get; init; }
}
public sealed class TNFComInfNFComAutXML {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CPF,omitempty")]
    public TCPF? CPF { get; init; }
}
public sealed class TNFComInfNFComInfAdic {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom infAdFisco,omitempty")]
    public string? InfAdFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom infCpl,omitempty")]
    public required string[] InfCpl { get; init; }
}
public sealed class TNFComInfNFCom {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFCom Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom ide")]
    public required TNFComInfNFComIde Ide { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom emit")]
    public required TNFComInfNFComEmit Emit { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom dest")]
    public required TNFComInfNFComDest Dest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom assinante")]
    public required TNFComInfNFComAssinante Assinante { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gSub,omitempty")]
    public TNFComInfNFComGSub? GSub { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gCofat,omitempty")]
    public TNFComInfNFComGCofat? GCofat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom det,omitempty")]
    public required TNFComInfNFComDet[] Det { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pgtoVinc,omitempty")]
    public TNFComInfNFComPgtoVinc? PgtoVinc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom total")]
    public required TNFComInfNFComTotal Total { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gFidelidade,omitempty")]
    public TNFComInfNFComGFidelidade? GFidelidade { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gFat,omitempty")]
    public TNFComInfNFComGFat? GFat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gFatCentral,omitempty")]
    public TNFComInfNFComGFatCentral? GFatCentral { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom autXML,omitempty")]
    public required TNFComInfNFComAutXML[] AutXML { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom infAdic,omitempty")]
    public TNFComInfNFComInfAdic? InfAdic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gRespTec,omitempty")]
    public TRespTec? GRespTec { get; init; }
}
public sealed class TNFComInfNFComSupl {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom qrCodNFCom")]
    public required string QRCodNFCom { get; init; }
}
public sealed class TNFCom {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom infNFCom")]
    public required TNFComInfNFCom InfNFCom { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom infNFComSupl")]
    public required TNFComInfNFComSupl InfNFComSupl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public readonly record struct TNSU(string Value);
public readonly record struct TOperCompraGov(string Value);
public readonly record struct TPagAnt(string Value);
public sealed class TPagRef {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom refDFe,omitempty")]
    public required TChDFeRTC[] RefDFe { get; init; }
}
public sealed class TPagamentoRTC {
    [FiscalTributarioBrasil.XmlField("nPag,attr")]
    public required string NPag { get; init; }
    [FiscalTributarioBrasil.XmlField("idTransacao,attr")]
    public required string IDTransacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom tpMeioPgto")]
    public required string TpMeioPgto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CNPJReceb")]
    public required TCNPJRTC CNPJReceb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CNPJBasePSP")]
    public required TCNPJBaseRTC CNPJBasePSP { get; init; }
}
public readonly record struct TProcEmi(string Value);
public readonly record struct TProcesso(string Value);
public readonly record struct TProt(string Value);
public sealed class TProtNFComInfProt {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom chNFCom")]
    public required TChDFe ChNFCom { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom dhRecbto")]
    public required TDateTimeUTC DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom nProt,omitempty")]
    public TProt? NProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom digVal,omitempty")]
    public DigestValueType? DigVal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cStat")]
    public required string CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xMotivo")]
    public required TMotivo XMotivo { get; init; }
}
public sealed class TProtNFComInfFisco {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cMsg")]
    public required string CMsg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xMsg")]
    public required TMotivo XMsg { get; init; }
}
public sealed class TProtNFCom {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFCom Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom infProt")]
    public required TProtNFComInfProt InfProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom infFisco,omitempty")]
    public TProtNFComInfFisco? InfFisco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature,omitempty")]
    public SignatureType? Signature { get; init; }
}
public readonly record struct TRBSN(string Value);
public readonly record struct TRec(string Value);
public sealed class TRed {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pRedAliq")]
    public required TDec030204RTC PRedAliq { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pAliqEfet")]
    public required TDec030204RTC PAliqEfet { get; init; }
}
public readonly record struct TRegimeIBSCBS(string Value);
public sealed class TRespTec {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CNPJ")]
    public required TCNPJ CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xContato")]
    public required string XContato { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom email")]
    public required TEmail Email { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom fone")]
    public required string Fone { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom idCSRT,omitempty")]
    public string? IDCSRT { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom hashCSRT,omitempty")]
    public string? HashCSRT { get; init; }
}
public readonly record struct TRessarcimento(string Value);
public sealed class TRetEnviNFComInfRec {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom nRec")]
    public required TRec NRec { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom dhRecbto")]
    public required TDateTimeUTC DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom tMed")]
    public required string TMed { get; init; }
}
public sealed class TRetEnviNFCom {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFCom Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom infRec,omitempty")]
    public TRetEnviNFComInfRec? InfRec { get; init; }
}
public sealed class TRetNFCom {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFCom Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom protNFCom,omitempty")]
    public TProtNFCom? ProtNFCom { get; init; }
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
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vRBSNTot")]
    public required TDec1302RTC VRBSNTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSSNTot,omitempty")]
    public TDec1302RTC? VIBSSNTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSSNtotPendSusp,omitempty")]
    public TDec1302RTC? VIBSSNtotPendSusp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBSSNTot,omitempty")]
    public TDec1302RTC? VCBSSNTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBSSNtotPendSusp,omitempty")]
    public TDec1302RTC? VCBSSNtotPendSusp { get; init; }
}
public readonly record struct TTpCredPresIBSZFM(string Value);
public sealed class TTransfCred {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBS")]
    public required TDec1302RTC VIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBS")]
    public required TDec1302RTC VCBS { get; init; }
}
public sealed class TTribBPe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty")]
    public TTribSN? GTribSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribCTe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty")]
    public TTribSN? GTribSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribCompraGov {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pAliqIBSUF")]
    public required TDec030204RTC PAliqIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vTribIBSUF")]
    public required TDec1302RTC VTribIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pAliqIBSMun")]
    public required TDec030204RTC PAliqIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vTribIBSMun")]
    public required TDec1302RTC VTribIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pAliqCBS")]
    public required TDec030204RTC PAliqCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vTribCBS")]
    public required TDec1302RTC VTribCBS { get; init; }
}
public sealed class TTribItemSN {
    [FiscalTributarioBrasil.XmlField("nItem,attr")]
    public required string NItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vRBSNItem")]
    public required TDec1302RTC VRBSNItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom tpRBSN")]
    public required TRBSN TpRBSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pIBSSN,omitempty")]
    public TDec030204RTC? PIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSSN,omitempty")]
    public TDec1302RTC? VIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pCBSSN,omitempty")]
    public TDec030204RTC? PCBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBSSN,omitempty")]
    public TDec1302RTC? VCBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSPendSusp,omitempty")]
    public TDec1302RTC? VIBSPendSusp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBSPendSusp,omitempty")]
    public TDec1302RTC? VCBSPendSusp { get; init; }
}
public sealed class TTribNF3e {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFAg {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty")]
    public TTribSN? GTribSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFCe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty")]
    public TCIBSNFe? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSCBSMono,omitempty")]
    public TMonofasia? GIBSCBSMono { get; init; }
}
public sealed class TTribNFCom {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gTribSN,omitempty")]
    public TTribSN? GTribSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFGas {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty")]
    public TCIBS? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
}
public sealed class TTribNFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CST")]
    public required TCST CST { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cClassTrib")]
    public required TcClassTrib CClassTrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom indDoacao,omitempty")]
    public TIndDoacao? IndDoacao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSCBS,omitempty")]
    public TCIBSNFe? GIBSCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSCBSMono,omitempty")]
    public TMonofasia? GIBSCBSMono { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gTransfCred,omitempty")]
    public TTransfCred? GTransfCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gAjusteCompet,omitempty")]
    public TAjusteCompet? GAjusteCompet { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gEstornoCred,omitempty")]
    public TEstornoCred? GEstornoCred { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gCredPresOper,omitempty")]
    public TCredPresOper? GCredPresOper { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gCredPresIBSZFM,omitempty")]
    public TCredPresIBSZFM? GCredPresIBSZFM { get; init; }
}
public sealed class TTribRegular {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom CSTReg")]
    public required TCST CSTReg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom cClassTribReg")]
    public required TcClassTrib CClassTribReg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pAliqEfetRegIBSUF")]
    public required TDec030204RTC PAliqEfetRegIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vTribRegIBSUF")]
    public required TDec1302RTC VTribRegIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pAliqEfetRegIBSMun")]
    public required TDec030204RTC PAliqEfetRegIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vTribRegIBSMun")]
    public required TDec1302RTC VTribRegIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pAliqEfetRegCBS")]
    public required TDec030204RTC PAliqEfetRegCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vTribRegCBS")]
    public required TDec1302RTC VTribRegCBS { get; init; }
}
public sealed class TTribSNGIBSSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pIBSSN")]
    public required TDec030204RTC PIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vIBSSN")]
    public required TDec1302RTC VIBSSN { get; init; }
}
public sealed class TTribSNGCBSSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom pCBSSN")]
    public required TDec030204RTC PCBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom vCBSSN")]
    public required TDec1302RTC VCBSSN { get; init; }
}
public sealed class TTribSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gIBSSN,omitempty")]
    public TTribSNGIBSSN? GIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom gCBSSN,omitempty")]
    public TTribSNGCBSSN? GCBSSN { get; init; }
}
public readonly record struct TUMedItem(string Value);
public readonly record struct TUF(string Value);
public readonly record struct TUFSemEX(string Value);
public readonly record struct TUtilizacao(string Value);
public readonly record struct TVerAplic(string Value);
public readonly record struct TVerNFCom(string Value);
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
public sealed class NFComProcContent {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerNFCom Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("ipTransmissor,attr,omitempty")]
    public TIPv4? IpTransmissor { get; init; }
    [FiscalTributarioBrasil.XmlField("nPortaCon,attr,omitempty")]
    public string? NPortaCon { get; init; }
    [FiscalTributarioBrasil.XmlField("dhConexao,attr,omitempty")]
    public TDateTimeUTC? DhConexao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom NFCom")]
    public required TNFCom NFCom { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom protNFCom")]
    public required TProtNFCom ProtNFCom { get; init; }
}
public sealed class NFComProc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfcom nfcomProc")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required NFComProcContent Content { get; init; }
}
public sealed class Signature {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureType Content { get; init; }
}
