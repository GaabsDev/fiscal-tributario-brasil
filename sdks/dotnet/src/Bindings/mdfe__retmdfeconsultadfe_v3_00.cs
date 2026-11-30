#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_mdfe__retmdfeconsultadfe_v3_00;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public readonly record struct TAmb(string Value);
public readonly record struct TCOrgaoIBGE(string Value);
public readonly record struct TChCTe(string Value);
public readonly record struct TChMDFe(string Value);
public readonly record struct TChNFe(string Value);
public readonly record struct TCNPJ(string Value);
public readonly record struct TCNPJOpc(string Value);
public readonly record struct TCodMunIBGE(string Value);
public readonly record struct TCodUFIBGE(string Value);
public readonly record struct TCodUFIBGEEX(string Value);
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
public readonly record struct TEmit(string Value);
public readonly record struct TIPv4(string Value);
public readonly record struct TIe(string Value);
public readonly record struct TIeDest(string Value);
public readonly record struct TJust(string Value);
public readonly record struct TLatitude(string Value);
public readonly record struct TLongitude(string Value);
public sealed class TMDFeConsultaDFe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerMDFeConsultaDFe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xServ")]
    public required TServ XServ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe chMDFe")]
    public required TChNFe ChMDFe { get; init; }
}
public sealed class TMDFeDFeProcMDFe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerMDFeConsultaDFe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField(",any")]
    public required RawElement[] Any { get; init; }
}
public sealed class TMDFeDFeProcEventoMDFe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerMDFeConsultaDFe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField(",any")]
    public required RawElement[] Any { get; init; }
}
public sealed class TMDFeDFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe procMDFe")]
    public required TMDFeDFeProcMDFe ProcMDFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe procEventoMDFe,omitempty")]
    public required TMDFeDFeProcEventoMDFe[] ProcEventoMDFe { get; init; }
}
public readonly record struct TMed(string Value);
public readonly record struct TModMD(string Value);
public readonly record struct TMotivo(string Value);
public readonly record struct TNF(string Value);
public readonly record struct TNSU(string Value);
public readonly record struct TPlaca(string Value);
public readonly record struct TProt(string Value);
public sealed class TRSAKeyValueType {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe Modulus")]
    public required Base64Binary Modulus { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe Exponent")]
    public required Base64Binary Exponent { get; init; }
}
public readonly record struct TRec(string Value);
public sealed class TRetMDFeConsultaDFe {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerMDFeConsultaDFe Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe MDFeDFe,omitempty")]
    public TMDFeDFe? MDFeDFe { get; init; }
}
public readonly record struct TSegCodBarra(string Value);
public readonly record struct TSerie(string Value);
public readonly record struct TServ(string Value);
public readonly record struct TStat(string Value);
public readonly record struct TString(string Value);
public readonly record struct TTransp(string Value);
public readonly record struct TUF(string Value);
public readonly record struct TVerAplic(string Value);
public readonly record struct TVerMDFeConsultaDFe(string Value);
public readonly record struct Tano(string Value);
public readonly record struct TtipoUnidCarga(string Value);
public readonly record struct TtipoUnidTransp(string Value);
public readonly record struct Base64Binary(string Value);
public readonly record struct String(string Value);
public sealed class RetMDFeConsultaDFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe retMDFeConsultaDFe")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required TRetMDFeConsultaDFe Content { get; init; }
}
