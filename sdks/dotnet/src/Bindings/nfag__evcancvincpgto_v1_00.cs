#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_nfag__evcancvincpgto_v1_00;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public readonly record struct TAmb(string Value);
public readonly record struct TCOrgaoIBGE(string Value);
public readonly record struct TChDFe(string Value);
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
public readonly record struct TIPv4(string Value);
public readonly record struct TIe(string Value);
public readonly record struct TIeDest(string Value);
public readonly record struct TJust(string Value);
public readonly record struct TLatitude(string Value);
public readonly record struct TLongitude(string Value);
public readonly record struct TMed(string Value);
public readonly record struct TModNFAg(string Value);
public readonly record struct TMotivo(string Value);
public readonly record struct TNF(string Value);
public readonly record struct TNSU(string Value);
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
public readonly record struct TRec(string Value);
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
public readonly record struct TUF(string Value);
public readonly record struct TUFSemEX(string Value);
public readonly record struct TVerAplic(string Value);
public readonly record struct TVerEvento(string Value);
public readonly record struct Tano(string Value);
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
public readonly record struct String(string Value);
public sealed class EvCancVincPgtoContent {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag descEvento")]
    public required string DescEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag nProt")]
    public required TProt NProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag nProtVincPgto")]
    public required TProt NProtVincPgto { get; init; }
}
public sealed class EvCancVincPgto {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/nfag evCancVincPgto")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required EvCancVincPgtoContent Content { get; init; }
}
public sealed class Signature {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureType Content { get; init; }
}
