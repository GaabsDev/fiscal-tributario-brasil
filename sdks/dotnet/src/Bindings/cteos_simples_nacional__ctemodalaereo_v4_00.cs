#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_cteos_simples_nacional__ctemodalaereo_v4_00;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public readonly record struct TAmb(string Value);
public readonly record struct TCOrgaoIBGE(string Value);
public readonly record struct TChDFe(string Value);
public readonly record struct TCNPJ(string Value);
public readonly record struct TCNPJOpc(string Value);
public readonly record struct TCodMunIBGE(string Value);
public readonly record struct TCodUFIBGE(string Value);
public readonly record struct TCPF(string Value);
public readonly record struct TCPFVar(string Value);
public readonly record struct TData(string Value);
public readonly record struct TDateTimeUTC(string Value);
public readonly record struct TDec0302(string Value);
public readonly record struct TDec0302Opc(string Value);
public readonly record struct TDec03020303(string Value);
public readonly record struct TDec0303(string Value);
public readonly record struct TDec0803(string Value);
public readonly record struct TDec0803Opc(string Value);
public readonly record struct TDec0804(string Value);
public readonly record struct TDec0804Opc(string Value);
public readonly record struct TDec0906Opc(string Value);
public readonly record struct TDec1104(string Value);
public readonly record struct TDec1104Opc(string Value);
public readonly record struct TDec1203(string Value);
public readonly record struct TDec1203Opc(string Value);
public readonly record struct TDec1204(string Value);
public readonly record struct TDec1204Opc(string Value);
public readonly record struct TDec1302(string Value);
public readonly record struct TDec1302Opc(string Value);
public readonly record struct TFone(string Value);
public readonly record struct TIPv4(string Value);
public readonly record struct TIe(string Value);
public readonly record struct TIeDest(string Value);
public readonly record struct TJust(string Value);
public readonly record struct TLatitude(string Value);
public readonly record struct TLongitude(string Value);
public readonly record struct TMed(string Value);
public readonly record struct TModCT(string Value);
public readonly record struct TModCTOS(string Value);
public readonly record struct TModCTCargaOS(string Value);
public readonly record struct TModGTVe(string Value);
public readonly record struct TModNF(string Value);
public readonly record struct TMotivo(string Value);
public readonly record struct TNF(string Value);
public readonly record struct TPlaca(string Value);
public readonly record struct TProt(string Value);
public sealed class TRSAKeyValueType {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte Modulus")]
    public required Base64Binary Modulus { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte Exponent")]
    public required Base64Binary Exponent { get; init; }
}
public readonly record struct TRec(string Value);
public readonly record struct TSerie(string Value);
public readonly record struct TServ(string Value);
public readonly record struct TStat(string Value);
public readonly record struct TString(string Value);
public readonly record struct TUFSemEX(string Value);
public readonly record struct TUF(string Value);
public readonly record struct TVerAplic(string Value);
public readonly record struct Tano(string Value);
public readonly record struct TtipoUnidCarga(string Value);
public readonly record struct TtipoUnidTransp(string Value);
public readonly record struct Base64Binary(string Value);
public readonly record struct String(string Value);
public sealed class AereoContentNatCarga {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xDime,omitempty")]
    public string? XDime { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cInfManu,omitempty")]
    public required string[] CInfManu { get; init; }
}
public sealed class AereoContentTarifa {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CL")]
    public required string CL { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cTar,omitempty")]
    public string? CTar { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vTar")]
    public required TDec1302 VTar { get; init; }
}
public sealed class AereoContentPeriInfTotAP {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte qTotProd")]
    public required TDec1104 QTotProd { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte uniAP")]
    public required string UniAP { get; init; }
}
public sealed class AereoContentPeri {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nONU")]
    public required string NONU { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte qTotEmb")]
    public required string QTotEmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infTotAP")]
    public required AereoContentPeriInfTotAP InfTotAP { get; init; }
}
public sealed class AereoContent {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nMinu,omitempty")]
    public string? NMinu { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nOCA,omitempty")]
    public string? NOCA { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dPrevAereo")]
    public required TData DPrevAereo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte natCarga")]
    public required AereoContentNatCarga NatCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tarifa")]
    public required AereoContentTarifa Tarifa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte peri,omitempty")]
    public required AereoContentPeri[] Peri { get; init; }
}
public sealed class Aereo {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte aereo")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required AereoContent Content { get; init; }
}
