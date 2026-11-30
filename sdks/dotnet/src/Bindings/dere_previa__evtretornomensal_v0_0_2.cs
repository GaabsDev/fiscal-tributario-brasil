#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_dere_previa__evtretornomensal_v0_0_2;
public sealed record RawElement(string XmlName, System.Xml.XmlAttribute[] Attrs, string InnerXML);
public sealed class CanonicalizationMethodType {
    [FiscalTributarioBrasil.XmlField("Algorithm,attr")]
    public required AnyURI Algorithm { get; init; }
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public readonly record struct CryptoBinary(string Value);
public sealed class DSAKeyValueType {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# P,omitempty")]
    public CryptoBinary? P { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Q,omitempty")]
    public CryptoBinary? Q { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# G,omitempty")]
    public CryptoBinary? G { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Y")]
    public required CryptoBinary Y { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# J,omitempty")]
    public CryptoBinary? J { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Seed,omitempty")]
    public CryptoBinary? Seed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# PgenCounter,omitempty")]
    public CryptoBinary? PgenCounter { get; init; }
}
public sealed class DigestMethodType {
    [FiscalTributarioBrasil.XmlField("Algorithm,attr")]
    public required AnyURI Algorithm { get; init; }
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public readonly record struct DigestValueType(string Value);
public readonly record struct HMACOutputLengthType(string Value);
public sealed class KeyInfoType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class KeyValueType {
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class ManifestType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Reference,omitempty")]
    public required ReferenceType[] Reference { get; init; }
}
public sealed class ObjectType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("MimeType,attr,omitempty")]
    public String? MimeType { get; init; }
    [FiscalTributarioBrasil.XmlField("Encoding,attr,omitempty")]
    public AnyURI? Encoding { get; init; }
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class PGPDataType {
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class RSAKeyValueType {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Modulus")]
    public required CryptoBinary Modulus { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Exponent")]
    public required CryptoBinary Exponent { get; init; }
}
public sealed class ReferenceType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("URI,attr,omitempty")]
    public AnyURI? URI { get; init; }
    [FiscalTributarioBrasil.XmlField("Type,attr,omitempty")]
    public AnyURI? TypeField { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Transforms,omitempty")]
    public TransformsType? Transforms { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# DigestMethod")]
    public required DigestMethodType DigestMethod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# DigestValue")]
    public required DigestValueType DigestValue { get; init; }
}
public sealed class RetrievalMethodType {
    [FiscalTributarioBrasil.XmlField("URI,attr,omitempty")]
    public AnyURI? URI { get; init; }
    [FiscalTributarioBrasil.XmlField("Type,attr,omitempty")]
    public AnyURI? TypeField { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Transforms,omitempty")]
    public TransformsType? Transforms { get; init; }
}
public sealed class SPKIDataType {
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class SignatureMethodType {
    [FiscalTributarioBrasil.XmlField("Algorithm,attr")]
    public required AnyURI Algorithm { get; init; }
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class SignaturePropertiesType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignatureProperty,omitempty")]
    public required SignaturePropertyType[] SignatureProperty { get; init; }
}
public sealed class SignaturePropertyType {
    [FiscalTributarioBrasil.XmlField("Target,attr")]
    public required AnyURI Target { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class SignatureType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignedInfo")]
    public required SignedInfoType SignedInfo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignatureValue")]
    public required SignatureValueType SignatureValue { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# KeyInfo,omitempty")]
    public KeyInfoType? KeyInfo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Object,omitempty")]
    public required ObjectType[] Object { get; init; }
}
public sealed class SignatureValueType {
    [FiscalTributarioBrasil.XmlField(",chardata")]
    public required Base64Binary Value { get; init; }
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
}
public sealed class SignedInfoType {
    [FiscalTributarioBrasil.XmlField("Id,attr,omitempty")]
    public ID? ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod")]
    public required CanonicalizationMethodType CanonicalizationMethod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignatureMethod")]
    public required SignatureMethodType SignatureMethod { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Reference,omitempty")]
    public required ReferenceType[] Reference { get; init; }
}
public sealed class TransformType {
    [FiscalTributarioBrasil.XmlField("Algorithm,attr")]
    public required AnyURI Algorithm { get; init; }
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class TransformsType {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Transform,omitempty")]
    public required TransformType[] Transform { get; init; }
}
public sealed class X509DataType {
    [FiscalTributarioBrasil.XmlField(",innerxml")]
    public required string InnerXML { get; init; }
}
public sealed class X509IssuerSerialType {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# X509IssuerName")]
    public required String X509IssuerName { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# X509SerialNumber")]
    public required Integer X509SerialNumber { get; init; }
}
public readonly record struct ID(string Value);
public readonly record struct AnyURI(string Value);
public readonly record struct Base64Binary(string Value);
public readonly record struct Integer(string Value);
public readonly record struct String(string Value);
public sealed class DeREContentEvtRetornoMensalIdeContrib {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrInsc")]
    public required string NrInsc { get; init; }
}
public sealed class DeREContentEvtRetornoMensalIdeStatusOcorrencias {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codigo")]
    public required string Codigo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 descricao")]
    public required string Descricao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 tipo")]
    public required string Tipo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 localizacao,omitempty")]
    public string? Localizacao { get; init; }
}
public sealed class DeREContentEvtRetornoMensalIdeStatus {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 cdRetorno")]
    public required string CdRetorno { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 descRetorno")]
    public required string DescRetorno { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 ocorrencias,omitempty")]
    public required DeREContentEvtRetornoMensalIdeStatusOcorrencias[] Ocorrencias { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoRecEv {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrRecibo,omitempty")]
    public string? NrRecibo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 seqEvento,omitempty")]
    public string? SeqEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 protocoloLote,omitempty")]
    public string? ProtocoloLote { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 dhRecepcao")]
    public required string DhRecepcao { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 dhProcess")]
    public required string DhProcess { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 tpEv")]
    public required string TpEv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 hash")]
    public required string Hash { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoIdePeriodo {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perApur")]
    public required string PerApur { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoAdic {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrReciboBalancete")]
    public required string NrReciboBalancete { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrReciboAplicFin,omitempty")]
    public string? NrReciboAplicFin { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrReciboRelDedu,omitempty")]
    public required string[] NrReciboRelDedu { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 nrReciboOperTitPub,omitempty")]
    public string? NrReciboOperTitPub { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGCoeficientes {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pRateioDespCapt,omitempty")]
    public string? PRateioDespCapt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pRevDedAtoCoop,omitempty")]
    public string? PRevDedAtoCoop { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportIaV,omitempty")]
    public string? PExportIaV { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportVI,omitempty")]
    public string? PExportVI { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportIX,omitempty")]
    public string? PExportIX { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportXI,omitempty")]
    public string? PExportXI { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportXIII,omitempty")]
    public string? PExportXIII { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportXIV,omitempty")]
    public string? PExportXIV { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCIBS {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCIBS")]
    public required string VBCIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNIBS,omitempty")]
    public string? VBCNIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty")]
    public string? VDedBCN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurIBS")]
    public required string VBCApurIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSMun")]
    public required string PIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun")]
    public required string VIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSUF")]
    public required string PIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF")]
    public required string VIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBS")]
    public required string PIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot")]
    public required string VIBSTot { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCCBS {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCCBS")]
    public required string VBCCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNCBS,omitempty")]
    public string? VBCNCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty")]
    public string? VDedBCN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurCBS")]
    public required string VBCApurCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pCBS")]
    public required string PCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS")]
    public required string VCBS { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBSDetBCN {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN")]
    public required string CodBCN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem")]
    public required string PerOrigem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni")]
    public required string VOrigemIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt")]
    public required string VSaldoAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer")]
    public required string VUtilPer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal")]
    public required string VSaldoFinal { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBS {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz")]
    public required string CodBCNRaiz { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt")]
    public required string VSaldoAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer")]
    public required string VUtilPer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal")]
    public required string VSaldoFinal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens")]
    public required string QtdOrigens { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBSDetBCN[] DetBCN { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBSDetBCN {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN")]
    public required string CodBCN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem")]
    public required string PerOrigem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni")]
    public required string VOrigemIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt")]
    public required string VSaldoAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer")]
    public required string VUtilPer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal")]
    public required string VSaldoFinal { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBS {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz")]
    public required string CodBCNRaiz { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt")]
    public required string VSaldoAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer")]
    public required string VUtilPer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal")]
    public required string VSaldoFinal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens")]
    public required string QtdOrigens { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBSDetBCN[] DetBCN { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCN {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNIBS")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNIBS GBCNIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNCBS")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCNGBCNCBS GBCNCBS { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBC {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBC")]
    public required string CodBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 xDetBC")]
    public required string XDetBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gCoeficientes,omitempty")]
    public DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGCoeficientes? GCoeficientes { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 memoriaCalculo")]
    public required string MemoriaCalculo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCIBS")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCIBS GBCIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCCBS")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCGBCCBS GBCCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoBCN,omitempty")]
    public DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBCInfoBCN? InfoBCN { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroTotalTributos {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun")]
    public required string VIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF")]
    public required string VIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot")]
    public required string VIBSTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS")]
    public required string VCBS { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiro {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBC,omitempty")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroDetBC[] DetBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 totalTributos")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiroTotalTributos TotalTributos { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCIBS {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCIBS")]
    public required string VBCIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNIBS,omitempty")]
    public string? VBCNIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty")]
    public string? VDedBCN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurIBS")]
    public required string VBCApurIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSMun")]
    public required string PIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun")]
    public required string VIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSUF")]
    public required string PIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF")]
    public required string VIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBS")]
    public required string PIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot")]
    public required string VIBSTot { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCCBS {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCCBS")]
    public required string VBCCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNCBS,omitempty")]
    public string? VBCNCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty")]
    public string? VDedBCN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurCBS")]
    public required string VBCApurCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pCBS")]
    public required string PCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS")]
    public required string VCBS { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBSDetBCN {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN")]
    public required string CodBCN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem")]
    public required string PerOrigem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni")]
    public required string VOrigemIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt")]
    public required string VSaldoAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer")]
    public required string VUtilPer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal")]
    public required string VSaldoFinal { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBS {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz")]
    public required string CodBCNRaiz { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt")]
    public required string VSaldoAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer")]
    public required string VUtilPer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal")]
    public required string VSaldoFinal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens")]
    public required string QtdOrigens { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBSDetBCN[] DetBCN { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBSDetBCN {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN")]
    public required string CodBCN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem")]
    public required string PerOrigem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni")]
    public required string VOrigemIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt")]
    public required string VSaldoAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer")]
    public required string VUtilPer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal")]
    public required string VSaldoFinal { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBS {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz")]
    public required string CodBCNRaiz { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt")]
    public required string VSaldoAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer")]
    public required string VUtilPer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal")]
    public required string VSaldoFinal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens")]
    public required string QtdOrigens { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBSDetBCN[] DetBCN { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCN {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNIBS")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNIBS GBCNIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNCBS")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCNGBCNCBS GBCNCBS { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBC {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBC")]
    public required string CodBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 xDetBC")]
    public required string XDetBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 memoriaCalculo")]
    public required string MemoriaCalculo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCIBS")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCIBS GBCIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCCBS")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCGBCCBS GBCCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoBCN,omitempty")]
    public DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBCInfoBCN? InfoBCN { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeTotalTributos {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun")]
    public required string VIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF")]
    public required string VIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot")]
    public required string VIBSTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS")]
    public required string VCBS { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotSaude {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBC,omitempty")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeDetBC[] DetBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 totalTributos")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotSaudeTotalTributos TotalTributos { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGCoeficientes {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pExportProg,omitempty")]
    public string? PExportProg { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIBS {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCIBS")]
    public required string VBCIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNIBS,omitempty")]
    public string? VBCNIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty")]
    public string? VDedBCN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurIBS")]
    public required string VBCApurIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSMun")]
    public required string PIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun")]
    public required string VIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBSUF")]
    public required string PIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF")]
    public required string VIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIBS")]
    public required string PIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot")]
    public required string VIBSTot { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCCBS {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCCBS")]
    public required string VBCCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCNCBS,omitempty")]
    public string? VBCNCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vDedBCN,omitempty")]
    public string? VDedBCN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurCBS")]
    public required string VBCApurCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pCBS")]
    public required string PCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS")]
    public required string VCBS { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIS {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCIS")]
    public required string VBCIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vBCApurIS")]
    public required string VBCApurIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 pIS")]
    public required string PIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIS")]
    public required string VIS { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBSDetBCN {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN")]
    public required string CodBCN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem")]
    public required string PerOrigem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni")]
    public required string VOrigemIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt")]
    public required string VSaldoAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer")]
    public required string VUtilPer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal")]
    public required string VSaldoFinal { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBS {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz")]
    public required string CodBCNRaiz { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt")]
    public required string VSaldoAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer")]
    public required string VUtilPer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal")]
    public required string VSaldoFinal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens")]
    public required string QtdOrigens { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBSDetBCN[] DetBCN { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBSDetBCN {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCN")]
    public required string CodBCN { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 perOrigem")]
    public required string PerOrigem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vOrigemIni")]
    public required string VOrigemIni { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt")]
    public required string VSaldoAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer")]
    public required string VUtilPer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal")]
    public required string VSaldoFinal { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBS {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBCNRaiz")]
    public required string CodBCNRaiz { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoAnt")]
    public required string VSaldoAnt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vUtilPer")]
    public required string VUtilPer { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vSaldoFinal")]
    public required string VSaldoFinal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 qtdOrigens")]
    public required string QtdOrigens { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBCN,omitempty")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBSDetBCN[] DetBCN { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCN {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNIBS")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNIBS GBCNIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCNCBS")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCNGBCNCBS GBCNCBS { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBC {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 codBC")]
    public required string CodBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 xDetBC")]
    public required string XDetBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gCoeficientes,omitempty")]
    public DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGCoeficientes? GCoeficientes { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 memoriaCalculo")]
    public required string MemoriaCalculo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCIBS")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIBS GBCIBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCCBS")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCCBS GBCCBS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 gBCIS")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCGBCIS GBCIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoBCN,omitempty")]
    public DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBCInfoBCN? InfoBCN { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotProgTotalTributos {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIS")]
    public required string VIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun")]
    public required string VIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF")]
    public required string VIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot")]
    public required string VIBSTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS")]
    public required string VCBS { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoInfoTotProg {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 detBC,omitempty")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotProgDetBC[] DetBC { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 totalTributos")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoTotProgTotalTributos TotalTributos { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEventoTotalTributosGeral {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIS,omitempty")]
    public string? VIS { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSMun")]
    public required string VIBSMun { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSUF")]
    public required string VIBSUF { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vIBSTot")]
    public required string VIBSTot { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 vCBS")]
    public required string VCBS { get; init; }
}
public sealed class DeREContentEvtRetornoMensalInfoEvento {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 idePeriodo")]
    public required DeREContentEvtRetornoMensalInfoEventoIdePeriodo IdePeriodo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoAdic")]
    public required DeREContentEvtRetornoMensalInfoEventoInfoAdic InfoAdic { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoTotFinanceiro,omitempty")]
    public DeREContentEvtRetornoMensalInfoEventoInfoTotFinanceiro? InfoTotFinanceiro { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoTotSaude,omitempty")]
    public DeREContentEvtRetornoMensalInfoEventoInfoTotSaude? InfoTotSaude { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoTotProg,omitempty")]
    public DeREContentEvtRetornoMensalInfoEventoInfoTotProg? InfoTotProg { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 totalTributosGeral")]
    public required DeREContentEvtRetornoMensalInfoEventoTotalTributosGeral TotalTributosGeral { get; init; }
}
public sealed class DeREContentEvtRetornoMensal {
    [FiscalTributarioBrasil.XmlField("id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 ideContrib")]
    public required DeREContentEvtRetornoMensalIdeContrib IdeContrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 ideStatus")]
    public required DeREContentEvtRetornoMensalIdeStatus IdeStatus { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoRecEv")]
    public required DeREContentEvtRetornoMensalInfoRecEv InfoRecEv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 infoEvento,omitempty")]
    public DeREContentEvtRetornoMensalInfoEvento? InfoEvento { get; init; }
}
public sealed class DeREContent {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 evtRetornoMensal")]
    public required DeREContentEvtRetornoMensal EvtRetornoMensal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public sealed class DeRE {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRetornoMensal/v0_0_2 DeRE")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required DeREContent Content { get; init; }
}
public sealed class CanonicalizationMethod {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# CanonicalizationMethod")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required CanonicalizationMethodType Content { get; init; }
}
public sealed class DSAKeyValue {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# DSAKeyValue")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required DSAKeyValueType Content { get; init; }
}
public sealed class DigestMethod {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# DigestMethod")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required DigestMethodType Content { get; init; }
}
public sealed class DigestValue {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# DigestValue")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField(",chardata")]
    public required DigestValueType Value { get; init; }
}
public sealed class KeyInfo {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# KeyInfo")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required KeyInfoType Content { get; init; }
}
public sealed class KeyName {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# KeyName")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField(",chardata")]
    public required String Value { get; init; }
}
public sealed class KeyValue {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# KeyValue")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required KeyValueType Content { get; init; }
}
public sealed class Manifest {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Manifest")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required ManifestType Content { get; init; }
}
public sealed class MgmtData {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# MgmtData")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField(",chardata")]
    public required String Value { get; init; }
}
public sealed class Object {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Object")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required ObjectType Content { get; init; }
}
public sealed class PGPData {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# PGPData")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required PGPDataType Content { get; init; }
}
public sealed class RSAKeyValue {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# RSAKeyValue")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required RSAKeyValueType Content { get; init; }
}
public sealed class Reference {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Reference")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required ReferenceType Content { get; init; }
}
public sealed class RetrievalMethod {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# RetrievalMethod")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required RetrievalMethodType Content { get; init; }
}
public sealed class SPKIData {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SPKIData")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SPKIDataType Content { get; init; }
}
public sealed class Signature {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureType Content { get; init; }
}
public sealed class SignatureMethod {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignatureMethod")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureMethodType Content { get; init; }
}
public sealed class SignatureProperties {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignatureProperties")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignaturePropertiesType Content { get; init; }
}
public sealed class SignatureProperty {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignatureProperty")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignaturePropertyType Content { get; init; }
}
public sealed class SignatureValue {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignatureValue")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignatureValueType Content { get; init; }
}
public sealed class SignedInfo {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# SignedInfo")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required SignedInfoType Content { get; init; }
}
public sealed class Transform {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Transform")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required TransformType Content { get; init; }
}
public sealed class Transforms {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Transforms")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required TransformsType Content { get; init; }
}
public sealed class X509Data {
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# X509Data")]
    public required string XMLName { get; init; }
    [FiscalTributarioBrasil.XmlField("")]
    public required X509DataType Content { get; init; }
}
