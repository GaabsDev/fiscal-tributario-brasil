#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_bpe_simples_nacional__retconsstatservbpe_v1_00;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public readonly record struct TAmb(string Value);
public readonly record struct TCOrgaoIBGE(string Value);
public readonly record struct TChDFe(string Value);
public readonly record struct TCNPJ(string Value);
public readonly record struct TCNPJOpc(string Value);
public readonly record struct TCodMunIBGE(string Value);
public readonly record struct TCodUFIBGE(string Value);
public readonly record struct TCodUFIBGEEX(string Value);
public sealed class TConsStatServ {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required string Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xServ")]
    public required TServ XServ { get; init; }
}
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
public readonly record struct TIPv4(string Value);
public readonly record struct TIe(string Value);
public readonly record struct TIeDest(string Value);
public readonly record struct TJust(string Value);
public readonly record struct TLatitude(string Value);
public readonly record struct TLongitude(string Value);
public readonly record struct TMed(string Value);
public readonly record struct TModBPe(string Value);
public readonly record struct TMotivo(string Value);
public readonly record struct TNF(string Value);
public readonly record struct TNSU(string Value);
public readonly record struct TPlaca(string Value);
public readonly record struct TProt(string Value);
public readonly record struct TRec(string Value);
public sealed class TRetConsStatServ {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerConsStat Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe verAplic")]
    public required string VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe cUF")]
    public required TCodUFIBGE CUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dhRecbto")]
    public required TDateTimeUTC DhRecbto { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe tMed,omitempty")]
    public string? TMed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe dhRetorno,omitempty")]
    public TDateTimeUTC? DhRetorno { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe xObs,omitempty")]
    public string? XObs { get; init; }
}
public readonly record struct TSegCodBarra(string Value);
public readonly record struct TSerie(string Value);
public readonly record struct TServ(string Value);
public readonly record struct TStat(string Value);
public readonly record struct TString(string Value);
public readonly record struct TUF(string Value);
public readonly record struct TUFSemEX(string Value);
public readonly record struct TVerAplic(string Value);
public readonly record struct TVerConsStat(string Value);
public readonly record struct Tano(string Value);
public readonly record struct Integer(string Value);
public readonly record struct String(string Value);
public sealed class RetConsStatServBPe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/bpe retConsStatServBPe")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required TRetConsStatServ Content { get; init; }
}
