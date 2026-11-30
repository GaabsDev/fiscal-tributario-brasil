#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_cteos_simples_nacional__evgtv_v4_00;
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
public sealed class TEventoInfEventoDetEvento {
    [FiscalTributarioBrasil.XmlField("versaoEvento,attr")]
    public required string VersaoEvento { get; init; }
    [FiscalTributarioBrasil.XmlField(",any")]
    public required RawElement[] Any { get; init; }
}
public sealed class TEventoInfEventoInfSolicNFF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xSolic")]
    public required string XSolic { get; init; }
}
public sealed class TEventoInfEventoInfPAAPAASignature {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte SignatureValue")]
    public required Base64Binary SignatureValue { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte RSAKeyValue")]
    public required TRSAKeyValueType RSAKeyValue { get; init; }
}
public sealed class TEventoInfEventoInfPAA {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJPAA")]
    public required TCNPJ CNPJPAA { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte PAASignature")]
    public required TEventoInfEventoInfPAAPAASignature PAASignature { get; init; }
}
public sealed class TEventoInfEvento {
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cOrgao")]
    public required TCOrgaoIBGE COrgao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chCTe")]
    public required TChDFe ChCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dhEvento")]
    public required TDateTimeUTC DhEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpEvento")]
    public required string TpEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nSeqEvento")]
    public required string NSeqEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte detEvento")]
    public required TEventoInfEventoDetEvento DetEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infSolicNFF,omitempty")]
    public TEventoInfEventoInfSolicNFF? InfSolicNFF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infPAA,omitempty")]
    public TEventoInfEventoInfPAA? InfPAA { get; init; }
}
public sealed class TEvento {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerEvento Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infEvento")]
    public required TEventoInfEvento InfEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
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
public readonly record struct TModTransp(string Value);
public readonly record struct TMotivo(string Value);
public readonly record struct TNF(string Value);
public readonly record struct TNSU(string Value);
public readonly record struct TPlaca(string Value);
public sealed class TProcEvento {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerEvento Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("ipTransmissor,attr,omitempty")]
    public TIPv4? IpTransmissor { get; init; }
    [FiscalTributarioBrasil.XmlField("nPortaCon,attr,omitempty")]
    public string? NPortaCon { get; init; }
    [FiscalTributarioBrasil.XmlField("dhConexao,attr,omitempty")]
    public TDateTimeUTC? DhConexao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte eventoCTe")]
    public required TEvento EventoCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte retEventoCTe")]
    public required TRetEvento RetEventoCTe { get; init; }
}
public readonly record struct TProt(string Value);
public sealed class TRSAKeyValueType {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte Modulus")]
    public required Base64Binary Modulus { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte Exponent")]
    public required Base64Binary Exponent { get; init; }
}
public readonly record struct TRec(string Value);
public sealed class TRetEventoInfEvento {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public string? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cOrgao")]
    public required TCOrgaoIBGE COrgao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte chCTe,omitempty")]
    public TChDFe? ChCTe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpEvento,omitempty")]
    public string? TpEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xEvento,omitempty")]
    public string? XEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nSeqEvento,omitempty")]
    public string? NSeqEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dhRegEvento,omitempty")]
    public TDateTimeUTC? DhRegEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nProt,omitempty")]
    public TProt? NProt { get; init; }
}
public sealed class TRetEvento {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required string Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infEvento")]
    public required TRetEventoInfEvento InfEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature,omitempty")]
    public SignatureType? Signature { get; init; }
}
public readonly record struct TSerie(string Value);
public readonly record struct TServ(string Value);
public readonly record struct TStat(string Value);
public readonly record struct TString(string Value);
public readonly record struct TUFSemEX(string Value);
public readonly record struct TUF(string Value);
public readonly record struct TVerAplic(string Value);
public readonly record struct TVerEvento(string Value);
public readonly record struct Tano(string Value);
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
public readonly record struct String(string Value);
public sealed class EvGTVContentInfGTVInfEspecie {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte tpEspecie")]
    public required string TpEspecie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte vEspecie,omitempty")]
    public TDec1302? VEspecie { get; init; }
}
public sealed class EvGTVContentInfGTVRem {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UF")]
    public required TUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
}
public sealed class EvGTVContentInfGTVDest {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte IE,omitempty")]
    public string? IE { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UF")]
    public required TUF UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte xNome")]
    public required string XNome { get; init; }
}
public sealed class EvGTVContentInfGTV {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nDoc")]
    public required string NDoc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte id")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte serie,omitempty")]
    public string? Serie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte subserie,omitempty")]
    public string? Subserie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dEmi")]
    public required TData DEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte nDV")]
    public required string NDV { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte qCarga")]
    public required TDec1104 QCarga { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infEspecie,omitempty")]
    public required EvGTVContentInfGTVInfEspecie[] InfEspecie { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte rem")]
    public required EvGTVContentInfGTVRem Rem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte dest")]
    public required EvGTVContentInfGTVDest Dest { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte placa,omitempty")]
    public TPlaca? Placa { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte UF,omitempty")]
    public TUF? UF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte RNTRC,omitempty")]
    public string? RNTRC { get; init; }
}
public sealed class EvGTVContent {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte descEvento")]
    public required string DescEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte infGTV,omitempty")]
    public required EvGTVContentInfGTV[] InfGTV { get; init; }
}
public sealed class EvGTV {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/cte evGTV")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required EvGTVContent Content { get; init; }
}
public sealed class Signature {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureType Content { get; init; }
}
