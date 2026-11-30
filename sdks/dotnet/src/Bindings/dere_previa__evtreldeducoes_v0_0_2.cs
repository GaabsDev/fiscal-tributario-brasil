#nullable enable
namespace FiscalTributarioBrasil.Bindings.Schema_dere_previa__evtreldeducoes_v0_0_2;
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
public sealed class DeREContentEvtRelDeducoesIdeEvento {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 tpOper")]
    public required string TpOper { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 motExcl,omitempty")]
    public string? MotExcl { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 nrProc,omitempty")]
    public string? NrProc { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 nrRecibo,omitempty")]
    public string? NrRecibo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 tpAmb")]
    public required string TpAmb { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 aplicEmi")]
    public required string AplicEmi { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 verAplic")]
    public required string VerAplic { get; init; }
}
public sealed class DeREContentEvtRelDeducoesIdeContrib {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 nrInsc")]
    public required string NrInsc { get; init; }
}
public sealed class DeREContentEvtRelDeducoesIdePeriodo {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 perApur")]
    public required string PerApur { get; init; }
}
public sealed class DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoInfoDFe {
    [FiscalTributarioBrasil.XmlField("chDFe,attr,omitempty")]
    public string? ChDFe { get; init; }
    [FiscalTributarioBrasil.XmlField("chDFeRetif,attr,omitempty")]
    public string? ChDFeRetif { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 tpDFe,omitempty")]
    public string? TpDFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 dtEmi,omitempty")]
    public string? DtEmi { get; init; }
}
public sealed class DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoInfoImovel {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 CPFAlien")]
    public required string CPFAlien { get; init; }
}
public sealed class DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoDetDeducaoDesdobDeducaoItemDFe {
    [FiscalTributarioBrasil.XmlField("nItem,attr")]
    public required string NItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 vItem")]
    public required string VItem { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 vItemDedTotal,omitempty")]
    public string? VItemDedTotal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 vItemDed")]
    public required string VItemDed { get; init; }
}
public sealed class DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoDetDeducaoDesdobDeducao {
    [FiscalTributarioBrasil.XmlField("tpAtiv,attr")]
    public required string TpAtiv { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 cCta")]
    public required string CCta { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 vDedTotal,omitempty")]
    public string? VDedTotal { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 vDed")]
    public required string VDed { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 itemDFe,omitempty")]
    public required DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoDetDeducaoDesdobDeducaoItemDFe[] ItemDFe { get; init; }
}
public sealed class DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoDetDeducao {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 vOper")]
    public required string VOper { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 desdobDeducao,omitempty")]
    public required DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoDetDeducaoDesdobDeducao[] DesdobDeducao { get; init; }
}
public sealed class DeREContentEvtRelDeducoesInfoDeducoesInfoDeducao {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 infoDFe,omitempty")]
    public DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoInfoDFe? InfoDFe { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 infoImovel,omitempty")]
    public DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoInfoImovel? InfoImovel { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 detDeducao,omitempty")]
    public DeREContentEvtRelDeducoesInfoDeducoesInfoDeducaoDetDeducao? DetDeducao { get; init; }
}
public sealed class DeREContentEvtRelDeducoesInfoDeducoes {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 finEvt,omitempty")]
    public string? FinEvt { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 infoDeducao,omitempty")]
    public required DeREContentEvtRelDeducoesInfoDeducoesInfoDeducao[] InfoDeducao { get; init; }
}
public sealed class DeREContentEvtRelDeducoes {
    [FiscalTributarioBrasil.XmlField("id,attr")]
    public required string ID { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 ideEvento")]
    public required DeREContentEvtRelDeducoesIdeEvento IdeEvento { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 ideContrib")]
    public required DeREContentEvtRelDeducoesIdeContrib IdeContrib { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 idePeriodo")]
    public required DeREContentEvtRelDeducoesIdePeriodo IdePeriodo { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 infoDeducoes,omitempty")]
    public DeREContentEvtRelDeducoesInfoDeducoes? InfoDeducoes { get; init; }
}
public sealed class DeREContent {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 evtRelDeducoes")]
    public required DeREContentEvtRelDeducoes EvtRelDeducoes { get; init; }
    [FiscalTributarioBrasil.XmlField("http://www.w3.org/2000/09/xmldsig# Signature")]
    public required SignatureType Signature { get; init; }
}
public sealed class DeRE {
    [FiscalTributarioBrasil.XmlField("http://www.dere.gov.br/schemas/evtRelDeducoes/v0_0_2 DeRE")]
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
