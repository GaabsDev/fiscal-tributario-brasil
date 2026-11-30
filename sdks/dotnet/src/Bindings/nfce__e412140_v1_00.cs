#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_nfce__e412140_v1_00;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public readonly record struct TAmb(string Value);
public readonly record struct TCOrgaoIBGE(string Value);
public readonly record struct TChNFe(string Value);
public readonly record struct TCNPJ(string Value);
public readonly record struct TCNPJBase(string Value);
public readonly record struct TCNPJOpc(string Value);
public readonly record struct TCNPJVar(string Value);
public readonly record struct TCodMunIBGE(string Value);
public readonly record struct TCodUFIBGE(string Value);
public readonly record struct TCPF(string Value);
public readonly record struct TCPFVar(string Value);
public readonly record struct TData(string Value);
public readonly record struct TDateTimeUTC(string Value);
public readonly record struct TDec1302(string Value);
public readonly record struct TDec0302(string Value);
public readonly record struct TDec0302Opc(string Value);
public readonly record struct TDec030204(string Value);
public readonly record struct TDec0803(string Value);
public readonly record struct TDec0803Opc(string Value);
public readonly record struct TDec0804(string Value);
public readonly record struct TDec0804Opc(string Value);
public readonly record struct TDec1104(string Value);
public readonly record struct TDec1104Neg(string Value);
public readonly record struct TDec1104Opc(string Value);
public readonly record struct TDec1104v(string Value);
public readonly record struct TDec1110(string Value);
public readonly record struct TDec1203(string Value);
public readonly record struct TDec1203Opc(string Value);
public readonly record struct TDec1204(string Value);
public readonly record struct TDec1204Opc(string Value);
public readonly record struct TDec13022(string Value);
public readonly record struct TDec1302Opc(string Value);
public readonly record struct TIe(string Value);
public readonly record struct TIeDest(string Value);
public readonly record struct TIeST(string Value);
public readonly record struct TJust(string Value);
public readonly record struct TLatitude(string Value);
public readonly record struct TLongitude(string Value);
public readonly record struct TMed(string Value);
public readonly record struct TMod(string Value);
public readonly record struct TMotivo(string Value);
public readonly record struct TNF(string Value);
public readonly record struct TPlaca(string Value);
public readonly record struct TProt(string Value);
public readonly record struct TRBSN(string Value);
public sealed class TRSAKeyValueType {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe Modulus")]
    public required Base64Binary Modulus { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe Exponent")]
    public required Base64Binary Exponent { get; init; }
}
public readonly record struct TRec(string Value);
public readonly record struct TSerie(string Value);
public readonly record struct TServ(string Value);
public readonly record struct TStat(string Value);
public readonly record struct TString(string Value);
public readonly record struct TTime(string Value);
public sealed class TTotalSN {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vRBSNtot")]
    public required TDec1302 VRBSNtot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSSNtot,omitempty")]
    public TDec1302? VIBSSNtot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSSNtotPendSusp,omitempty")]
    public TDec1302? VIBSSNtotPendSusp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSSNtot,omitempty")]
    public TDec1302? VCBSSNtot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSSNtotPendSusp,omitempty")]
    public TDec1302? VCBSSNtotPendSusp { get; init; }
}
public sealed class TTribItemSN {
    [FiscalTributarioBrasil.XmlField("nItem,attr")]
    public required string NItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vRBSNitem")]
    public required TDec1302 VRBSNitem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpRBSN")]
    public required TRBSN TpRBSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pIBSSN,omitempty")]
    public TDec030204? PIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSSN,omitempty")]
    public TDec1302? VIBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe pCBSSN,omitempty")]
    public TDec030204? PCBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSSN,omitempty")]
    public TDec1302? VCBSSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vIBSPendSusp,omitempty")]
    public TDec1302? VIBSPendSusp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe vCBSPendSusp,omitempty")]
    public TDec1302? VCBSPendSusp { get; init; }
}
public readonly record struct TUF(string Value);
public readonly record struct TUFEmi(string Value);
public readonly record struct TVerAplic(string Value);
public readonly record struct Tano(string Value);
public readonly record struct TnItem(string Value);
public readonly record struct Tpais(string Value);
public readonly record struct Base64Binary(string Value);
public readonly record struct String(string Value);
public sealed class DetEventoContent {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required string Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe descEvento")]
    public required string DescEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe cOrgaoAutor")]
    public required TCodUFIBGE COrgaoAutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe tpAutor")]
    public required string TpAutor { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gTribItemSN,omitempty")]
    public required TTribItemSN[] GTribItemSN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe gTotalSN")]
    public required TTotalSN GTotalSN { get; init; }
}
public sealed class DetEvento {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfe detEvento")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required DetEventoContent Content { get; init; }
}
