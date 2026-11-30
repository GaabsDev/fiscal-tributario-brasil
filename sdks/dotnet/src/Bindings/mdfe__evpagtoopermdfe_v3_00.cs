#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_mdfe__evpagtoopermdfe_v3_00;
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
public sealed class TEventoInfEventoDetEvento {
    [FiscalTributarioBrasil.XmlField("versaoEvento,attr")]
    public required TVerEvento VersaoEvento { get; init; }
    [FiscalTributarioBrasil.XmlField(",any")]
    public required RawElement[] Any { get; init; }
}
public sealed class TEventoInfEventoInfSolicNFF {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xSolic")]
    public required string XSolic { get; init; }
}
public sealed class TEventoInfEventoInfPAAPAASignature {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe SignatureValue")]
    public required Base64Binary SignatureValue { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe RSAKeyValue")]
    public required TRSAKeyValueType RSAKeyValue { get; init; }
}
public sealed class TEventoInfEventoInfPAA {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJPAA")]
    public required TCNPJ CNPJPAA { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe PAASignature")]
    public required TEventoInfEventoInfPAAPAASignature PAASignature { get; init; }
}
public sealed class TEventoInfEvento {
    [FiscalTributarioBrasil.XmlField("Id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cOrgao")]
    public required TCOrgaoIBGE COrgao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty")]
    public TCNPJ? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe chMDFe")]
    public required TChMDFe ChMDFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe dhEvento")]
    public required TDateTimeUTC DhEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpEvento")]
    public required String TpEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nSeqEvento")]
    public required string NSeqEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe detEvento")]
    public required TEventoInfEventoDetEvento DetEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infSolicNFF,omitempty")]
    public TEventoInfEventoInfSolicNFF? InfSolicNFF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infPAA,omitempty")]
    public TEventoInfEventoInfPAA? InfPAA { get; init; }
}
public sealed class TEvento {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerEvento Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infEvento")]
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
public readonly record struct TModMD(string Value);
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
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe eventoMDFe")]
    public required TEvento EventoMDFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe retEventoMDFe")]
    public required TRetEvento RetEventoMDFe { get; init; }
}
public readonly record struct TProt(string Value);
public sealed class TRSAKeyValueType {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe Modulus")]
    public required Base64Binary Modulus { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe Exponent")]
    public required Base64Binary Exponent { get; init; }
}
public readonly record struct TRec(string Value);
public sealed class TRetEventoInfEvento {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public string? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpAmb")]
    public required TAmb TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe verAplic")]
    public required TVerAplic VerAplic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cOrgao")]
    public required TCOrgaoIBGE COrgao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe cStat")]
    public required TStat CStat { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xMotivo")]
    public required TMotivo XMotivo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe chMDFe,omitempty")]
    public TChMDFe? ChMDFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpEvento,omitempty")]
    public string? TpEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xEvento,omitempty")]
    public string? XEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nSeqEvento,omitempty")]
    public string? NSeqEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe dhRegEvento,omitempty")]
    public TDateTimeUTC? DhRegEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nProt,omitempty")]
    public TProt? NProt { get; init; }
}
public sealed class TRetEvento {
    [FiscalTributarioBrasil.XmlField("versao,attr")]
    public required TVerEvento Versao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infEvento")]
    public required TRetEventoInfEvento InfEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature,omitempty")]
    public SignatureType? Signature { get; init; }
}
public readonly record struct TSegCodBarra(string Value);
public readonly record struct TSerie(string Value);
public readonly record struct TServ(string Value);
public readonly record struct TStat(string Value);
public readonly record struct TString(string Value);
public readonly record struct TTransp(string Value);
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
public sealed class EvPagtoOperMDFeContentInfViagens {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe qtdViagens")]
    public required string QtdViagens { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nroViagem")]
    public required string NroViagem { get; init; }
}
public sealed class EvPagtoOperMDFeContentInfPagComp {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpComp")]
    public required string TpComp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe vComp")]
    public required TDec1302 VComp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xComp,omitempty")]
    public string? XComp { get; init; }
}
public sealed class EvPagtoOperMDFeContentInfPagInfPrazo {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nParcela")]
    public required string NParcela { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe dVenc")]
    public required TData DVenc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe vParcela")]
    public required TDec1302Opc VParcela { get; init; }
}
public sealed class EvPagtoOperMDFeContentInfPagInfBanc {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe codBanco,omitempty")]
    public string? CodBanco { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe codAgencia,omitempty")]
    public string? CodAgencia { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJIPEF,omitempty")]
    public TCNPJOpc? CNPJIPEF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe PIX,omitempty")]
    public string? PIX { get; init; }
}
public sealed class EvPagtoOperMDFeContentInfPag {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe xNome,omitempty")]
    public string? XNome { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CPF,omitempty")]
    public TCPF? CPF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe CNPJ,omitempty")]
    public TCNPJOpc? CNPJ { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe idEstrangeiro,omitempty")]
    public string? IDEstrangeiro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe Comp,omitempty")]
    public required EvPagtoOperMDFeContentInfPagComp[] Comp { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe vContrato")]
    public required TDec1302 VContrato { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe indPag")]
    public required string IndPag { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe vAdiant,omitempty")]
    public TDec1302? VAdiant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe indAntecipaAdiant,omitempty")]
    public string? IndAntecipaAdiant { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infPrazo,omitempty")]
    public required EvPagtoOperMDFeContentInfPagInfPrazo[] InfPrazo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe tpAntecip,omitempty")]
    public string? TpAntecip { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infBanc")]
    public required EvPagtoOperMDFeContentInfPagInfBanc InfBanc { get; init; }
}
public sealed class EvPagtoOperMDFeContent {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe descEvento")]
    public required string DescEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe nProt")]
    public required TProt NProt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infViagens")]
    public required EvPagtoOperMDFeContentInfViagens InfViagens { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe infPag,omitempty")]
    public required EvPagtoOperMDFeContentInfPag[] InfPag { get; init; }
}
public sealed class EvPagtoOperMDFe {
    [FiscalTributarioBrasil.XmlField("http://www.portalfiscal.inf.br/mdfe evPagtoOperMDFe")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required EvPagtoOperMDFeContent Content { get; init; }
}
public sealed class Signature {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureType Content { get; init; }
}
